//! Horizontal surfaces drawn per pixel, lit as Boxing's canvas is (`PictureCtx::canvas`), with the spot's shadow
//! mask on each (`PictureCtx::canvas_shadows`).

use std::sync::OnceLock;

use bf_core::dmath;

use super::floor::plane_hit;
use super::{Hooks, Rig, View};
use crate::camera::V3;
use crate::config::{H, W};
use crate::img::Img;
use crate::lighting::Lights;
use crate::np;
use crate::ring::bayer;
use crate::scene;
use crate::shadows::{MaskGrid, proj_point};
use crate::v3;

/// A horizontal surface drawn per pixel: the floor's top, or any other level (a lower ground, a bar top). Its colour
/// comes from the game (`Hooks::surface`), its light from the rig with real shadows, dithered as Boxing's canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    /// The game's own key, handed back to `Hooks::surface`.
    pub key: u32,
    /// Its height, floor units (0: the floor's top).
    pub h: f64,
    /// Its rectangle (x0, y0, x1, y1), floor units, or `None` for as far as the eye sees. An endless surface hides
    /// the backdrop under Boxing's pitch (every pixel's ray meets it): a field in front of `fx::sky_wall` needs a
    /// rectangle ending at the wall.
    pub rect: Option<(f64, f64, f64, f64)>,
    /// The dither step (Boxing: 5 on the canvas, 6 on the arena floor).
    pub step: f64,
}

/// A surface's pixels this frame: their floor point and screen pixel, in rows. Boxing's `CanvasCtx`.
pub struct SurfacePx<'a> {
    pub t: f64,
    pub x: &'a [f64],
    pub y: &'a [f64],
    pub sx: &'a [usize],
    pub sy: &'a [usize],
}

/// The albedo a surface pixel has before `Hooks::surface` paints it: Boxing's canvas.
pub const ALBEDO: V3 = scene::CANVAS;

/// The shadow mask's cell, world units (Boxing's `CANVAS_GRID`).
const CELL: f64 = 0.03;
/// The most cells a shadow mask has along either side (72 world units): a mask is cut to the spot's cone and to
/// what is seen of its surface, and to this.
const MAX_CELLS: f64 = 2400.0;

/// Every pixel's column and row, row by row (`YY_, XX_ = np.mgrid[0:H, 0:W]`, as the canvas pass reads them).
fn pixels() -> &'static (Vec<f64>, Vec<f64>) {
    static PX: OnceLock<(Vec<f64>, Vec<f64>)> = OnceLock::new();
    PX.get_or_init(|| {
        let (mut xs, mut ys) = (Vec::with_capacity(W * H), Vec::with_capacity(W * H));
        for y in 0..H {
            for x in 0..W {
                xs.push(x as f64);
                ys.push(y as f64);
            }
        }
        (xs, ys)
    })
}

/// The part of a world polygon at or above `y0` (Sutherland-Hodgman against the plane), so what stands below a
/// surface casts nothing on it. `None` when fewer than three corners are left above it.
fn above(q: &[V3], y0: f64) -> Option<Vec<V3>> {
    let eps = 1e-9 * (1.0 + y0.abs());
    let inside = |p: &V3| p[1] > y0 + eps;
    if q.iter().all(inside) {
        return Some(q.to_vec());
    }
    let n = q.len();
    let mut out = Vec::with_capacity(n + 2);
    for k in 0..n {
        let (a, b) = (q[k], q[(k + 1) % n]);
        let (ia, ib) = (inside(&a), inside(&b));
        if ia {
            out.push(a);
        }
        if ia != ib {
            let u = (y0 - a[1]) / (b[1] - a[1]);
            out.push(v3::add(a, v3::scale(v3::sub(b, a), u)));
        }
    }
    (out.len() >= 3).then_some(out)
}

/// The world (x, z) box the spot's outer cone lights on the plane `y = y0`, or `None` when the cone reaches the
/// horizon (it is then not bounded on the plane).
fn cone_box(rig: &Rig, y0: f64) -> Option<[f64; 4]> {
    let axis = rig.spot.axis();
    let (c0, s0) = (rig.spot.cos.0, (1.0 - rig.spot.cos.0 * rig.spot.cos.0).max(0.0).sqrt());
    let side = if axis[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = v3::cross(axis, side);
    let u = v3::div(u, v3::norm(u));
    let v = v3::cross(axis, u);
    let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for k in 0..32 {
        let a = 2.0 * dmath::PI * k as f64 / 32.0;
        let (ca, sa) = (dmath::cos(a), dmath::sin(a));
        let d: V3 = std::array::from_fn(|c| axis[c] * c0 + (u[c] * ca + v[c] * sa) * s0);
        if d[1] >= -1e-6 {
            return None;
        }
        let t = (y0 - rig.spot.pos[1]) / d[1];
        if t <= 0.0 {
            return None;
        }
        let (x, z) = (rig.spot.pos[0] + t * d[0], rig.spot.pos[2] + t * d[2]);
        b = [b[0].min(x), b[1].max(x), b[2].min(z), b[3].max(z)];
    }
    Some(b)
}

/// One surface's pixels: index into the frame, world x and z, camera depth.
#[derive(Default)]
struct Hits {
    idx: Vec<usize>,
    wx: Vec<f64>,
    wz: Vec<f64>,
    depth: Vec<f64>,
}

/// The surface pass, modelled line for line on Boxing's canvas pass: each pixel's ray ([`View::rays`]) is tested
/// against every surface (its plane, inside its rectangle, in front of the camera) and the nearest hit kept; then per
/// surface the hooks' albedo and emission, the shadow mask, the light (ambient x 0.75, the spot's cone x lambert x
/// `(1 - 0.85 shadow)` x 0.86, the points `h / d / (1 + (d / r)^2)` x 0.8), the hooks' `surface_light`,
/// `alb * light + emit` dithered `floor(v / step + bayer) * step`, and the depth. A surface covers the backdrop
/// wherever it is hit.
///
/// `casters` are world polygons (the solids' faces, the hooks' casters): on each surface the part of each above
/// it is projected from the spot onto its plane (`proj_point(.., 0.93)` with the caster and the spot moved down by
/// the surface's height), rasterised at Boxing's 0.03 world units a cell and blurred 0.7 px.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    view: &View,
    rig: &Rig,
    l: &Lights,
    t: f64,
    surfaces: &[Surface],
    casters: &[Vec<V3>],
    hooks: &dyn Hooks,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
) {
    if surfaces.is_empty() {
        return;
    }
    let floor = view.floor();
    let s = floor.scale();
    let near = view.near();
    let (xs, ys) = pixels();
    let rays = view.rays(xs, ys);
    // the nearest surface hit of every pixel
    let mut best: Vec<(usize, f64, V3)> = vec![(usize::MAX, f64::INFINITY, [0.0; 3]); W * H];
    for (si, surf) in surfaces.iter().enumerate() {
        let y0 = surf.h * s;
        for (i, &(o, dw)) in rays.iter().enumerate() {
            let Some((w, d)) = plane_hit(o, dw, y0, near) else {
                continue;
            };
            if d >= best[i].1 {
                continue;
            }
            if let Some((x0, y0r, x1, y1)) = surf.rect {
                let (fx, fy, _) = floor.from_world(w);
                if !(x0 <= fx && fx <= x1 && y0r <= fy && fy <= y1) {
                    continue;
                }
            }
            best[i] = (si, d, w);
        }
    }
    let mut hits: Vec<Hits> = (0..surfaces.len()).map(|_| Hits::default()).collect();
    for (i, &(si, d, w)) in best.iter().enumerate() {
        if si != usize::MAX {
            let h = &mut hits[si];
            h.idx.push(i);
            h.wx.push(w[0]);
            h.wz.push(w[2]);
            h.depth.push(d);
        }
    }
    drop(best);
    let spot = rig.spot.pos;
    let axis = rig.spot.axis();
    let (cos0, cos1) = rig.spot.cos;
    // Boxing's canvas takes the spot as [1.0, 0.98, 0.95]; a rig's other spot colour scales it
    let spot_col: V3 = std::array::from_fn(|c| [1.0, 0.98, 0.95][c] * (rig.spot.rgb[c] / super::rig::SPOT_RGB[c]));
    let amb = l.amb.map(|c| c * 0.75);
    for (surf, hit) in surfaces.iter().zip(&hits) {
        let n = hit.idx.len();
        if n == 0 {
            continue;
        }
        let y0 = surf.h * s;
        let (mut fx, mut fy, mut sx, mut sy) = (
            Vec::with_capacity(n),
            Vec::with_capacity(n),
            Vec::with_capacity(n),
            Vec::with_capacity(n),
        );
        for j in 0..n {
            let (x, y, _) = floor.from_world([hit.wx[j], y0, hit.wz[j]]);
            fx.push(x);
            fy.push(y);
            sx.push(hit.idx[j] % W);
            sy.push(hit.idx[j] / W);
        }
        let px = SurfacePx {
            t,
            x: &fx,
            y: &fy,
            sx: &sx,
            sy: &sy,
        };
        let mut alb = vec![ALBEDO; n];
        let mut emit = vec![[0.0; 3]; n];
        hooks.surface(surf.key, &px, &mut alb, &mut emit);
        let sh = shadow_mask(rig, casters, y0, hit);
        let mut light: Vec<V3> = Vec::with_capacity(n);
        for (j, &shj) in sh.iter().enumerate() {
            let (x, z) = (hit.wx[j], hit.wz[j]);
            // v = [Xp - spot[0], y0 - spot[1], Zp - spot[2]]
            let v = [x - spot[0], y0 - spot[1], z - spot[2]];
            let dist = v3::norm(v);
            let cosang = v3::dot(v, axis) / dist;
            let cone = np::clip((cosang - cos0) / (cos1 - cos0), 0.0, 1.0);
            let lam = np::maximum((spot[1] - y0) / dist, 0.0);
            // (1 - 0.85 * sh): sh is float32, and so is this
            let open = f64::from(1.0f32 - 0.85f32 * shj);
            let k = open * cone * lam * 0.86;
            let mut lt = [
                amb[0] + k * spot_col[0],
                amb[1] + k * spot_col[1],
                amb[2] + k * spot_col[2],
            ];
            for (lp, lc, r_) in &l.points {
                let hh = lp[1] - y0;
                let dl = ((lp[0] - x) * (lp[0] - x) + hh * hh + (lp[2] - z) * (lp[2] - z)).sqrt();
                let q = dl / r_;
                let w = np::maximum(hh / dl / (1.0 + q * q), 0.0);
                for c in 0..3 {
                    lt[c] += w * lc[c] * 0.8;
                }
            }
            light.push(lt);
        }
        hooks.surface_light(surf.key, &px, &mut light);
        for j in 0..n {
            let i = hit.idx[j];
            let b = bayer(sx[j], sy[j]);
            for c in 0..3 {
                let v = alb[j][c] * light[j][c] + emit[j][c];
                // np.floor(col / step + BAYER_FULL) * step (a step of 0 or less: no dither)
                let v = if surf.step > 0.0 {
                    (v / surf.step + b).floor() * surf.step
                } else {
                    v
                };
                arr.data[i * 3 + c] = v as f32;
            }
            depth.data[i] = hit.depth[j] as f32;
        }
    }
}

/// The shadow mask's value under each of a surface's pixels: the casters' parts above the plane `y = y0`
/// projected from the spot (Boxing's `canvas_shadows`), on a grid of Boxing's cell over what is seen of the
/// surface and lit by the spot's cone (outside the cone the mask is not read: the shadow only dims the spot),
/// aligned to world multiples of the cell so it does not crawl as the camera moves.
fn shadow_mask(rig: &Rig, casters: &[Vec<V3>], y0: f64, hit: &Hits) -> Vec<f32> {
    let n = hit.idx.len();
    let fold = |v: &[f64]| {
        v.iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)))
    };
    let (mut x0, mut x1) = fold(&hit.wx);
    let (mut z0, mut z1) = fold(&hit.wz);
    if let Some(c) = cone_box(rig, y0) {
        (x0, x1, z0, z1) = (x0.max(c[0]), x1.min(c[1]), z0.max(c[2]), z1.min(c[3]));
    }
    if !(x0 < x1 && z0 < z1) || casters.is_empty() {
        return vec![0.0; n];
    }
    // held to MAX_CELLS about the box's middle
    let half = MAX_CELLS * CELL / 2.0;
    let (mx, mz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    (x0, x1, z0, z1) = (
        x0.max(mx - half),
        x1.min(mx + half),
        z0.max(mz - half),
        z1.min(mz + half),
    );
    let snap = |v: f64, up: bool| {
        let k = v / CELL;
        (if up { k.ceil() + 2.0 } else { k.floor() - 2.0 }) * CELL
    };
    let grid = MaskGrid::new([snap(x0, false), snap(x1, true), snap(z0, false), snap(z1, true), CELL]);
    let lp = [rig.spot.pos[0], rig.spot.pos[1] - y0, rig.spot.pos[2]];
    if lp[1] <= 0.0 {
        return vec![0.0; n];
    }
    let polys: Vec<Vec<(f64, f64)>> = casters
        .iter()
        .filter_map(|q| above(q, y0))
        .map(|q| {
            let down: Vec<V3> = q.iter().map(|p| [p[0], p[1] - y0, p[2]]).collect();
            proj_point(&down, lp, 0.93)
        })
        .filter(|q| q.len() >= 2)
        .collect();
    if polys.is_empty() {
        return vec![0.0; n];
    }
    let mask = grid.raster(&polys, 0.7);
    grid.sample(&mask, &hit.wx, &hit.wz)
}

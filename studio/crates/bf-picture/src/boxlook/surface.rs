//! Horizontal surfaces drawn per pixel, lit as Boxing's canvas is (`PictureCtx::canvas`), with the spot's shadow
//! mask on each (`PictureCtx::canvas_shadows`): the solids', the game's casters' and the balls', each with its own
//! soft edge, and the balls' contact shadows. A game may give each pixel a normal, a gloss, an occlusion and a
//! self-shadow ([`SurfaceOut`]); with the defaults a surface is lit exactly as Boxing's canvas.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath;

use super::floor::plane_hit;
use super::{Hooks, Rig, Thing, View};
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

/// What a game says about each of a surface's pixels ([`super::Hooks::surface`]). Every slice is as long as the
/// pixel rows and starts at the defaults; with the defaults the surface is lit exactly as Boxing's canvas.
pub struct SurfaceOut<'a> {
    /// Albedo, 0-255 (default `scene::CANVAS`).
    pub alb: &'a mut [V3],
    /// Own light, 0-255, added after lighting (default 0).
    pub emit: &'a mut [V3],
    /// The pixel's normal in floor axes (x, y, h), unit (default up: a flat surface). A game lights a bevel, raised
    /// ink, a heightfield, from its own heights.
    pub normal: &'a mut [[f64; 3]],
    /// Gloss: the spot's and the points' highlight toward the camera, Blinn-Phong, `spec` (0: matte, the default)
    /// and `exponent` (default 32). The highlight is the light's own colour, added after the albedo (a clear coat).
    pub spec: &'a mut [f64],
    pub exponent: &'a mut [f64],
    /// Ambient occlusion, 0..1, multiplying the ambient light (default 1: open). AO at a heightfield's foot.
    /// (Boxing's canvas has no sky term: a surface's ambient is the rig's ambient x 0.75.)
    pub occlusion: &'a mut [f64],
    /// Self-shadow, 0..1, multiplying the spot (default 1: lit). A heightfield's own short shadow.
    pub shade: &'a mut [f64],
}

/// A game's shadow caster: a world polygon and its soft edge in floor units (0: Boxing's crisp 0.7 px).
#[derive(Clone, Debug, PartialEq)]
pub struct Caster {
    pub pts: Vec<V3>,
    /// The width of its shadow's soft edge on a surface, floor units: the mask is blurred by a Gaussian of a
    /// quarter of it (so the edge runs from about 2 % to 98 % over `soft`). 0, or anything under Boxing's 0.7 mask
    /// cells: Boxing's crisp edge (`canvas_shadows`' 0.7 px blur).
    pub soft: f64,
}

/// A ball as the surfaces see it (built by `Kit::draw` from a drawn [`super::Ball`]): its centre in the world, its
/// radius in world units (`R_BALL x scale`), whether it casts the spot's shadow and a contact shadow.
#[derive(Clone, Copy, Debug)]
pub(super) struct BallShade {
    pub c: V3,
    pub r: f64,
    pub spot: bool,
    pub contact: bool,
}

/// The albedo a surface pixel has before `Hooks::surface` paints it: Boxing's canvas.
pub const ALBEDO: V3 = scene::CANVAS;

/// A surface pixel's normal before `Hooks::surface` sets it: up.
const UP: [f64; 3] = [0.0, 0.0, 1.0];
/// The gloss exponent before `Hooks::surface` sets it.
const EXPONENT: f64 = 32.0;
/// Boxing's shadow-mask blur (`canvas_shadows`' `raster(.., 0.7)`), mask cells: a caster's edge is never crisper.
const CRISP: f64 = 0.7;
/// A high ball's shadow edge, as parts of its radius on the surface (Bar Fight's look spike 2:
/// `1 - smoothstep(0.45 rs, 1.3 rs, d)`).
const EDGE: (f64, f64) = (0.45, 1.3);
/// The clearance (gap under the ball over the surface), in ball radii, at which a ball's shadow has its full soft
/// edge ([`EDGE`]): the look spike's floating balls (centre 38 over the page, radius 22: 0.73 radii clear).
const SOFT_FULL: f64 = 0.7;
/// The contact shadow's reach, in ball radii from the point under the ball's centre: `1 - smoothstep(0.1 r,
/// 1.9 r, d)` (the look spike's contact darkening).
const CONTACT_REACH: (f64, f64) = (0.1, 1.9);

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
    /// Its ray's direction.
    dir: Vec<V3>,
    idx: Vec<usize>,
    wx: Vec<f64>,
    wz: Vec<f64>,
    depth: Vec<f64>,
}

/// `smoothstep(e0, e1, x)`: 0 at `e0`, 1 at `e1`, `t^2 (3 - 2 t)` between.
fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = np::clip((x - e0) / (e1 - e0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A floor-axes normal (x, y, h) in the world's axes (x, h, y), made unit (up when it has no length).
fn world_normal(n: [f64; 3]) -> V3 {
    let w = [n[0], n[2], n[1]];
    let len = v3::norm(w);
    if len > 0.0 && len.is_finite() {
        v3::div(w, len)
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// The surface pass, modelled line for line on Boxing's canvas pass: each pixel's ray ([`View::rays`]) is tested
/// against every surface (its plane, inside its rectangle, in front of the camera) and the nearest hit kept; then per
/// surface the hooks' [`SurfaceOut`], the shadow mask, the light (ambient x 0.75 x occlusion, the spot's cone x
/// lambert x `(1 - 0.85 shadow)` x 0.86 x shade, the points `n.l / d / (1 + (d / r)^2)` x 0.8, the lamberts on
/// the pixel's normal), the hooks' `surface_light`, the balls' contact shadows, `alb * light + emit` plus the gloss's
/// highlight, dithered `floor(v / step + bayer) * step`, and the depth. A surface covers the backdrop wherever it is
/// hit. With [`SurfaceOut`]'s defaults (a flat matte open lit pixel) the light is Boxing's canvas light to the bit.
///
/// `casters` are world polygons (the solids' faces, the hooks' casters) and `balls` the balls: on each surface the
/// part of each above it is projected from the spot onto its plane (`proj_point(.., 0.93)` with the caster and the
/// spot moved down by the surface's height; a ball as Boxing's 12-point circle round its radius at its centre's
/// height), rasterised at Boxing's 0.03 world units a cell, the casters grouped by their soft edge, each group's
/// mask blurred by its own edge (Boxing's 0.7 cells for a crisp one), and the groups combined by their maximum.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    view: &View,
    rig: &Rig,
    l: &Lights,
    t: f64,
    surfaces: &[Surface],
    casters: &[Caster],
    balls: &[BallShade],
    contact_fade: f64,
    hooks: &dyn Hooks,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
    lap: &mut dyn FnMut(&'static str),
) {
    if surfaces.is_empty() {
        return;
    }
    let floor = view.floor();
    let s = floor.scale();
    let near = view.near();
    let (xs, ys) = pixels();
    // the nearest surface hit of every pixel, row by row
    let mut hits: Vec<Hits> = (0..surfaces.len()).map(|_| Hits::default()).collect();
    // (the surfaces that are seen through a view of their own)
    let own: Vec<Option<&View>> = (0..surfaces.len()).map(|i| hooks.seen(Thing::Surface(i))).collect();
    for y in 0..H {
        let row = y * W..(y + 1) * W;
        let moved: Vec<Option<Vec<(V3, V3)>>> = own
            .iter()
            .map(|v| v.map(|v| v.rays(&xs[row.clone()], &ys[row.clone()])))
            .collect();
        for (x, (o, dw)) in view.rays(&xs[row.clone()], &ys[row]).into_iter().enumerate() {
            let mut best: Option<(usize, f64, V3)> = None;
            let mut from = dw;
            for (si, surf) in surfaces.iter().enumerate() {
                let (o, dw) = moved[si].as_ref().map_or((o, dw), |rays| rays[x]);
                let Some((w, d)) = plane_hit(o, dw, surf.h * s, near) else {
                    continue;
                };
                if best.is_some_and(|b| d >= b.1) {
                    continue;
                }
                if let Some((x0, y0r, x1, y1)) = surf.rect {
                    let (fx, fy, _) = floor.from_world(w);
                    if !(x0 <= fx && fx <= x1 && y0r <= fy && fy <= y1) {
                        continue;
                    }
                }
                best = Some((si, d, w));
                from = dw;
            }
            if let Some((si, d, w)) = best {
                let h = &mut hits[si];
                h.dir.push(from);
                h.idx.push(y * W + x);
                h.wx.push(w[0]);
                h.wz.push(w[2]);
                h.depth.push(d);
            }
        }
    }
    lap("surface rays");
    let axis = rig.spot.axis();
    // Boxing's canvas takes the spot as [1.0, 0.98, 0.95]; a rig's other spot colour scales it
    let spot_col: V3 = std::array::from_fn(|c| [1.0, 0.98, 0.95][c] * (rig.spot.rgb[c] / super::rig::SPOT_RGB[c]));
    let amb = l.amb.map(|c| c * 0.75);
    // (one that is out adds nothing)
    let points: Vec<_> = l.points.iter().filter(|p| p.1 != [0.0; 3]).collect();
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
        let mut normal = vec![UP; n];
        let mut spec = vec![0.0; n];
        let mut exponent = vec![EXPONENT; n];
        let mut occlusion = vec![1.0; n];
        let mut shade = vec![1.0; n];
        hooks.surface(
            surf.key,
            &px,
            &mut SurfaceOut {
                alb: &mut alb,
                emit: &mut emit,
                normal: &mut normal,
                spec: &mut spec,
                exponent: &mut exponent,
                occlusion: &mut occlusion,
                shade: &mut shade,
            },
        );
        lap("surface hooks");
        let sh = shadow_mask(rig, casters, balls, y0, s, hit);
        lap("shadow masks");
        let glossy = spec.iter().any(|&g| g != 0.0);
        let mut light: Vec<V3> = vec![[0.0; 3]; n];
        let mut gloss: Vec<V3> = vec![[0.0; 3]; if glossy { n } else { 0 }];
        for from in (0..n).step_by(BLOCK) {
            let past = (from + BLOCK).min(n);
            let here = Lit {
                x: &hit.wx[from..past],
                z: &hit.wz[from..past],
                y0,
                dir: &hit.dir[from..past],
                normal: &normal[from..past],
                spec: &spec[from..past],
                exponent: &exponent[from..past],
                occlusion: &occlusion[from..past],
                shade: &shade[from..past],
                shadow: &sh[from..past],
            };
            let gloss = if glossy { &mut gloss[from..past] } else { &mut [] };
            here.light(rig, axis, spot_col, amb, &points, &mut light[from..past], gloss);
        }
        lap("surface light");
        hooks.surface_light(surf.key, &px, rig, &mut light);
        contact_shadows(balls, contact_fade, y0, hit, &mut light);
        for j in 0..n {
            let i = hit.idx[j];
            let b = bayer(sx[j], sy[j]);
            for c in 0..3 {
                let mut v = alb[j][c] * light[j][c] + emit[j][c];
                if glossy {
                    v += 255.0 * gloss[j][c];
                }
                // np.floor(col / step + BAYER_FULL) * step (a step of 0 or less: no dither)
                let v = if surf.step > 0.0 {
                    floor_of(v / surf.step + b) * surf.step
                } else {
                    v
                };
                arr.data[i * 3 + c] = v as f32;
            }
            depth.data[i] = hit.depth[j] as f32;
        }
        lap("surface dither");
    }
}

/// `x.floor()`, without the call it is on a processor that cannot be counted on for more.
fn floor_of(x: f64) -> f64 {
    if x.abs() < 1e9 {
        let whole = f64::from(x as i32);
        if whole > x { whole - 1.0 } else { whole }
    } else {
        x.floor()
    }
}

/// How many pixels are lit at a time.
const BLOCK: usize = 128;

/// Some pixels of a surface to light, side by side, so that each step of the sum runs over all of them.
struct Lit<'a> {
    x: &'a [f64],
    z: &'a [f64],
    /// The surface's height in the world.
    y0: f64,
    dir: &'a [V3],
    normal: &'a [[f64; 3]],
    spec: &'a [f64],
    exponent: &'a [f64],
    occlusion: &'a [f64],
    shade: &'a [f64],
    shadow: &'a [f32],
}

impl Lit<'_> {
    /// The pixels' `light` and, where there is a slice for it, their `gloss`: the light [`draw`] says.
    #[allow(clippy::too_many_arguments)]
    fn light(
        &self,
        rig: &Rig,
        axis: V3,
        spot_col: V3,
        amb: V3,
        points: &[&(V3, V3, f64)],
        light: &mut [V3],
        gloss: &mut [V3],
    ) {
        let n = self.x.len();
        let (spot, (cos0, cos1)) = (rig.spot.pos, rig.spot.cos);
        let mut nw = [[0.0, 1.0, 0.0]; BLOCK];
        for (w, normal) in nw.iter_mut().zip(self.normal) {
            if normal[2] != UP[2] || normal[0] != UP[0] || normal[1] != UP[1] {
                *w = world_normal(*normal);
            }
        }
        // the way back to the eye, for the half vectors of the gloss
        let shiny = !gloss.is_empty() && self.spec.iter().any(|&g| g != 0.0);
        let mut eye = [[0.0; 3]; BLOCK];
        if shiny {
            for (e, &d) in eye.iter_mut().zip(self.dir) {
                *e = v3::div(d, -v3::norm(d));
            }
        }
        // how much of a light at `to` from each pixel, `len` away, glints to the eye
        let whole = self.exponent[0].round();
        let even = (1.0..=256.0).contains(&whole) && self.exponent.iter().all(|e| (e - whole).abs() <= 1e-9);
        let glint = |to: &[V3; BLOCK], len: &[f64; BLOCK], out: &mut [f64; BLOCK]| {
            for j in 0..n {
                let by = 1.0 / len[j];
                let h: V3 = [
                    to[j][0] * by + eye[j][0],
                    to[j][1] * by + eye[j][1],
                    to[j][2] * by + eye[j][2],
                ];
                let nh = v3::dot(nw[j], h) / v3::norm(h);
                out[j] = if nh > 0.0 { nh } else { 0.0 };
            }
            if even {
                let (mut left, mut square) = (whole as u32, *out);
                *out = [1.0; BLOCK];
                while left > 0 {
                    if left & 1 == 1 {
                        out.iter_mut().zip(&square).for_each(|(o, s)| *o *= s);
                    }
                    square.iter_mut().for_each(|s| *s *= *s);
                    left >>= 1;
                }
            } else {
                out[..n]
                    .iter_mut()
                    .zip(self.exponent)
                    .for_each(|(o, &e)| *o = power(*o, e));
            }
            out[..n].iter_mut().zip(self.spec).for_each(|(o, s)| *o *= s);
        };
        let (mut to, mut len, mut shine) = ([[0.0; 3]; BLOCK], [1.0; BLOCK], [0.0; BLOCK]);
        // the spot
        let (mut k, mut facing) = ([0.0; BLOCK], [0.0; BLOCK]);
        for j in 0..n {
            // v = [Xp - spot[0], y0 - spot[1], Zp - spot[2]]
            let v = [self.x[j] - spot[0], self.y0 - spot[1], self.z[j] - spot[2]];
            let dist = v3::norm(v);
            let cone = np::clip((v3::dot(v, axis) / dist - cos0) / (cos1 - cos0), 0.0, 1.0);
            let lam = np::maximum(-v3::dot(nw[j], v) / dist, 0.0);
            // (1 - 0.85 * sh): sh is float32, and so is this
            let open = f64::from(1.0f32 - 0.85f32 * self.shadow[j]);
            k[j] = open * cone * lam * 0.86 * self.shade[j];
            facing[j] = if lam > 0.0 {
                open * cone * 0.86 * self.shade[j]
            } else {
                0.0
            };
            (to[j], len[j]) = ([-v[0], -v[1], -v[2]], dist);
        }
        for j in 0..n {
            for c in 0..3 {
                light[j][c] = amb[c] * self.occlusion[j] + k[j] * spot_col[c];
            }
        }
        if shiny {
            glint(&to, &len, &mut shine);
            for j in 0..n {
                let g = shine[j] * facing[j];
                for c in 0..3 {
                    gloss[j][c] = g * spot_col[c];
                }
            }
        }
        for (lp, lc, r) in points.iter().copied() {
            for j in 0..n {
                let d = [lp[0] - self.x[j], lp[1] - self.y0, lp[2] - self.z[j]];
                let dl = v3::norm(d);
                let q = dl / r;
                let up = v3::dot(nw[j], d);
                k[j] = np::maximum(up / dl / (1.0 + q * q), 0.0);
                facing[j] = if up > 0.0 { 0.8 / (1.0 + q * q) } else { 0.0 };
                (to[j], len[j]) = (d, dl);
            }
            for j in 0..n {
                for c in 0..3 {
                    light[j][c] += k[j] * lc[c] * 0.8;
                }
            }
            if shiny {
                glint(&to, &len, &mut shine);
                for j in 0..n {
                    let g = shine[j] * facing[j];
                    for c in 0..3 {
                        gloss[j][c] += g * lc[c];
                    }
                }
            }
        }
    }
}

/// `x` to the power `e`, for `x` from 0 to 1: a whole power by multiplying (most gloss has one; `pow` is a tenth of a
/// glossy stage's frame), any other as `pow` has it.
fn power(x: f64, e: f64) -> f64 {
    let whole = e.round();
    if (e - whole).abs() > 1e-9 || !(1.0..=256.0).contains(&whole) {
        return dmath::pow(x, e);
    }
    let (mut left, mut square, mut out) = (whole as u32, x, 1.0);
    while left > 0 {
        if left & 1 == 1 {
            out *= square;
        }
        square *= square;
        left >>= 1;
    }
    out
}

/// The balls' contact shadows on one surface (at world height `y0`): each ball whose centre is over the surface
/// darkens the light round the point under its centre by `0.5 x (1 - g / (contact_fade r))` (`g` the gap under the
/// ball, in world units; held to 0..0.5), times `1 - smoothstep(0.1 r, 1.9 r, d)` of the distance `d` from that
/// point; the darkest ball wins a pixel. A ball resting on the surface darkens it by half right under it; one
/// `contact_fade` radii clear of it, not at all.
fn contact_shadows(balls: &[BallShade], contact_fade: f64, y0: f64, hit: &Hits, light: &mut [V3]) {
    if contact_fade.is_nan() || contact_fade <= 0.0 {
        return;
    }
    let near: Vec<(f64, f64, f64, f64)> = balls
        .iter()
        .filter(|b| b.contact && b.c[1] > y0)
        .filter_map(|b| {
            let gap = b.c[1] - y0 - b.r;
            let k = 0.5 * np::clip(1.0 - gap / (contact_fade * b.r), 0.0, 1.0);
            (k > 0.0).then_some((b.c[0], b.c[2], b.r, k))
        })
        .collect();
    if near.is_empty() {
        return;
    }
    for (j, lt) in light.iter_mut().enumerate() {
        let (x, z) = (hit.wx[j], hit.wz[j]);
        let mut dark = 0.0f64;
        for &(bx, bz, r, k) in &near {
            let (dx, dz) = (x - bx, z - bz);
            let reach = CONTACT_REACH.1 * r;
            if dx.abs() >= reach || dz.abs() >= reach {
                continue;
            }
            let d = (dx * dx + dz * dz).sqrt();
            dark = dark.max(k * (1.0 - smoothstep(CONTACT_REACH.0 * r, reach, d)));
        }
        if dark > 0.0 {
            for c in lt.iter_mut() {
                *c *= 1.0 - dark;
            }
        }
    }
}

/// The shadow mask's value under each of a surface's pixels: the casters' and the balls' parts above the plane
/// `y = y0` projected from the spot (Boxing's `canvas_shadows`), on a grid of Boxing's cell over what is seen of the
/// surface and lit by the spot's cone (outside the cone the mask is not read: the shadow only dims the spot),
/// aligned to world multiples of the cell so it does not crawl as the camera moves.
///
/// The casters are grouped by their blur: Boxing's crisp 0.7 cells for a [`Caster::soft`] of 0 (and a ball resting
/// on the surface), a quarter of the soft edge for a soft one. A ball's shadow softens with its gap over the
/// surface (see [`EDGE`], [`SOFT_FULL`]): its disc shrinks toward the middle of the look spike's edge and its blur
/// widens, so a high ball's shadow fades from 0.45 to 1.3 of its radius `rs` on the surface (`r (kz - z) / (kz -
/// h)`, the projection's own). The crisp group is rasterised over the whole grid (as before); each soft group over
/// the part of the grid round it, wide enough for its blur, then laid into the mask by the maximum.
fn shadow_mask(rig: &Rig, casters: &[Caster], balls: &[BallShade], y0: f64, scale: f64, hit: &Hits) -> Vec<f32> {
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
    if !(x0 < x1 && z0 < z1) || (casters.is_empty() && !balls.iter().any(|b| b.spot)) {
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
    let project = |q: &[V3]| -> Option<Vec<(f64, f64)>> {
        let q = above(q, y0)?;
        let down: Vec<V3> = q.iter().map(|p| [p[0], p[1] - y0, p[2]]).collect();
        let p = proj_point(&down, lp, 0.93);
        (p.len() >= 2).then_some(p)
    };
    // the polygons by their blur in mask cells (its bits: a total order on blurs above 0)
    let mut groups: BTreeMap<u64, Vec<Vec<(f64, f64)>>> = BTreeMap::new();
    let blur_of = |sigma_world: f64| {
        let b = sigma_world / CELL;
        if b > CRISP { b } else { CRISP }
    };
    for c in casters {
        if let Some(p) = project(&c.pts) {
            groups
                .entry(blur_of(c.soft * scale / 4.0).to_bits())
                .or_default()
                .push(p);
        }
    }
    let step = (2.0 * dmath::PI - 0.0) / 12.0;
    for b in balls.iter().filter(|b| b.spot) {
        let hc = b.c[1] - y0;
        if hc.is_nan() || hc <= 0.0 {
            continue;
        }
        // 0 resting on the surface (or sunk into it), 1 once SOFT_FULL radii clear of it
        let k = np::clip((hc - b.r) / (SOFT_FULL * b.r), 0.0, 1.0);
        let mid = (EDGE.0 + EDGE.1) / 2.0;
        let rc = b.r * (1.0 - (1.0 - mid) * k);
        let circ: Vec<V3> = (0..12)
            .map(|i| {
                let u = i as f64 * step + 0.0;
                [b.c[0] + rc * dmath::cos(u), b.c[1], b.c[2] + rc * dmath::sin(u)]
            })
            .collect();
        let Some(p) = project(&circ) else {
            continue;
        };
        // the shadow's radius on the surface, and its edge's width there
        let rs = b.r * lp[1] / (lp[1] - np::minimum(hc, lp[1] * 0.93));
        let sigma = (EDGE.1 - EDGE.0) * rs * k / 4.0;
        groups.entry(blur_of(sigma).to_bits()).or_default().push(p);
    }
    if groups.is_empty() {
        return vec![0.0; n];
    }
    let crisp = groups.remove(&CRISP.to_bits());
    let mut mask = match crisp {
        Some(polys) => grid.raster(&polys, CRISP),
        None => Img::new(grid.w, grid.h, 1),
    };
    for (bits, polys) in &groups {
        let blur = f64::from_bits(*bits);
        soft_into(&grid, &mut mask, polys, blur);
    }
    grid.sample(&mask, &hit.wx, &hit.wz)
}

/// Rasterises `polys` blurred by `blur` cells over the part of `grid` round them (wide enough for the blur), and
/// lays the result into `mask` (the whole grid's) by the maximum.
fn soft_into(grid: &MaskGrid, mask: &mut Img<f32>, polys: &[Vec<(f64, f64)>], blur: f64) {
    let [gx0, _, gz0, _, cell] = grid.ext;
    let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for &(x, z) in polys.iter().flatten() {
        b = [b[0].min(x), b[1].max(x), b[2].min(z), b[3].max(z)];
    }
    if !b.iter().all(|v| v.is_finite()) {
        return;
    }
    let margin = (4.0 * blur).ceil() + 3.0;
    let cells = |lo: f64, hi: f64, o: f64, n: usize| -> (usize, usize) {
        let a = ((lo - o) / cell).floor() - margin;
        let z = ((hi - o) / cell).ceil() + margin;
        let n = n as f64;
        (a.clamp(0.0, n) as usize, z.clamp(0.0, n) as usize)
    };
    let (i0, i1) = cells(b[0], b[1], gx0, grid.w);
    let (j0, j1) = cells(b[2], b[3], gz0, grid.h);
    if i1 <= i0 || j1 <= j0 {
        return;
    }
    let sub = MaskGrid {
        ext: [
            gx0 + i0 as f64 * cell,
            gx0 + i1 as f64 * cell,
            gz0 + j0 as f64 * cell,
            gz0 + j1 as f64 * cell,
            cell,
        ],
        w: i1 - i0,
        h: j1 - j0,
    };
    let m = sub.raster(polys, blur);
    for row in 0..sub.h {
        let dst = &mut mask.data[(j0 + row) * grid.w + i0..(j0 + row) * grid.w + i1];
        for (d, &v) in dst.iter_mut().zip(&m.data[row * sub.w..(row + 1) * sub.w]) {
            if v > *d {
                *d = v;
            }
        }
    }
}

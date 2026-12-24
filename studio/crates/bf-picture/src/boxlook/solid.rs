//! Solids: flat-shaded faces lit by the rig, as Boxing's posts and skirt are (`PictureCtx::draw_post`,
//! `PictureCtx::skirt`), casting the spot's shadow on the surfaces.

use super::{Floor, View};
use crate::camera::{V3, clip_near};
use crate::config::{H, W};
use crate::lighting::{Lights, shade};
use crate::raster::Frame;
use crate::{np, v3};

/// How much nearer than what the frame holds a solid's pixel must be to be drawn, as a part of the held depth: a
/// face level with a surface (a stage body's top under the stage's own surface) leaves the surface's pixels as they
/// were. The surface pass and the face reach the same plane by different sums, which differ by far less.
const TIE: f32 = 1e-5;

/// Boxing's skirt rim term, the default of [`Solid::block`] and [`Solid::panel`].
const RIMK: f64 = 0.3;

/// A solid: flat-shaded faces lit by the rig (`lighting::shade` with the spot as key, as Boxing's posts and skirt),
/// with light of its own added after shading (an LED face, a lamp), casting the spot's shadow on the surfaces.
/// Its faces are drawn in the painter, each sorted at its centre's depth and depth-tested per pixel against what the
/// frame holds (a nearer surface's edge hides it; a surface wins a tie).
#[derive(Clone, Debug, PartialEq)]
pub struct Solid {
    /// Faces in floor units: corners (x, y, h) and the outward normal in floor axes (x, y, h).
    #[allow(clippy::type_complexity)] // the interface's own type
    pub faces: Vec<(Vec<(f64, f64, f64)>, [f64; 3])>,
    pub albedo: [f64; 3],
    /// Light it gives off (0-255 per channel), added after shading.
    pub emit: [f64; 3],
    /// Boxing's rim term (posts 0.6, skirt 0.3).
    pub rimk: f64,
    pub shadow: bool,
    /// Its shadow's soft edge on the surfaces, floor units (0: Boxing's crisp 0.7 px; a page lying on a desk:
    /// about 26). See [`super::Caster::soft`].
    pub soft: f64,
}

impl Solid {
    /// A box from (x0, y0) to (x1, y1), from height `h0` to `h1` (a wall, a speaker, a truss beam, a stage's body).
    /// Six faces; rim 0.3 (Boxing's skirt); casts a crisp shadow.
    pub fn block(x0: f64, y0: f64, x1: f64, y1: f64, h0: f64, h1: f64, albedo: [f64; 3]) -> Solid {
        let faces = vec![
            (
                vec![(x0, y0, h1), (x1, y0, h1), (x1, y1, h1), (x0, y1, h1)],
                [0.0, 0.0, 1.0],
            ),
            (
                vec![(x0, y0, h0), (x0, y1, h0), (x1, y1, h0), (x1, y0, h0)],
                [0.0, 0.0, -1.0],
            ),
            (
                vec![(x0, y1, h0), (x0, y1, h1), (x1, y1, h1), (x1, y1, h0)],
                [0.0, 1.0, 0.0],
            ),
            (
                vec![(x0, y0, h0), (x1, y0, h0), (x1, y0, h1), (x0, y0, h1)],
                [0.0, -1.0, 0.0],
            ),
            (
                vec![(x0, y0, h0), (x0, y0, h1), (x0, y1, h1), (x0, y1, h0)],
                [-1.0, 0.0, 0.0],
            ),
            (
                vec![(x1, y0, h0), (x1, y1, h0), (x1, y1, h1), (x1, y0, h1)],
                [1.0, 0.0, 0.0],
            ),
        ];
        Solid {
            faces,
            albedo,
            emit: [0.0; 3],
            rimk: RIMK,
            shadow: true,
            soft: 0.0,
        }
    }

    /// A thin upright panel from (x0, y0) to (x1, y1), from `h0` to `h1`, both faces (an LED wall, a sign). Rim 0.3;
    /// casts a crisp shadow.
    pub fn panel(x0: f64, y0: f64, x1: f64, y1: f64, h0: f64, h1: f64, albedo: [f64; 3]) -> Solid {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = bf_core::dmath::hypot(dx, dy).max(1e-12);
        let n = [dy / len, -dx / len, 0.0];
        let quad = vec![(x0, y0, h0), (x1, y1, h0), (x1, y1, h1), (x0, y0, h1)];
        Solid {
            faces: vec![(quad.clone(), n), (quad, n.map(|c| -c))],
            albedo,
            emit: [0.0; 3],
            rimk: RIMK,
            shadow: true,
            soft: 0.0,
        }
    }

    /// The same solid giving off `emit`.
    pub fn glowing(self, emit: [f64; 3]) -> Solid {
        Solid { emit, ..self }
    }
}

/// One face of a solid in the world: its corners, unit normal and centre.
pub(super) struct WorldFace {
    pub q: Vec<V3>,
    pub n: V3,
    pub ctr: V3,
}

/// Face `i` of `solid` in the world: corners through [`Floor::to_world`], the normal's floor axes (x, y, h) mapped
/// to the world's (x, z, y) and made unit.
pub(super) fn world_face(floor: &Floor, solid: &Solid, i: usize) -> WorldFace {
    let (corners, n) = &solid.faces[i];
    let q: Vec<V3> = corners.iter().map(|&(x, y, h)| floor.to_world(x, y, h)).collect();
    let nw = [n[0], n[2], n[1]];
    let len = v3::norm(nw);
    let n = if len > 0.0 { v3::div(nw, len) } else { nw };
    let ctr = v3::mean(&q);
    WorldFace { q, n, ctr }
}

/// Whether a face looks at the camera (`dot(n, cam.pos - ctr) > 0`, as Boxing's skirt and posts test; for an ortho
/// view, whether it faces up).
pub(super) fn faces_camera(view: &View, f: &WorldFace) -> bool {
    !f.q.is_empty() && v3::dot(f.n, view.toward(f.ctr)) > 0.0
}

/// Draws one face: `shade(l, n, ctr, albedo, None, rimk, 0.0, 5.0)` as Boxing's skirt and posts, plus `emit`,
/// clipped to 0..255, filled with a per-pixel depth test ([`fill_tested`]).
pub(super) fn draw_face(fr: &mut Frame, view: &View, l: &Lights, solid: &Solid, f: &WorldFace) {
    let cc = shade(l, &[f.n], &[f.ctr], &[solid.albedo], None, solid.rimk, 0.0, 5.0)[0];
    let col = std::array::from_fn(|c| np::clip(cc[c] + solid.emit[c], 0.0, 255.0));
    fill_tested(fr, view, f, col, TIE);
}

/// Fills a flat polygon of floor points `pts` (x, y, h; at least three, all in one plane: a game's item in the painter,
/// a prop, a hand, a sign's board) in colour `col` (0-255 per channel, inked as `int(c)` as `Frame::poly` inks), with
/// the solids' per-pixel depth test (Ruling K3): each pixel is drawn only where the polygon is nearer than what the
/// frame holds there (the surfaces, the backdrop, the solids' faces and the items drawn before it), and writes its
/// depth for what comes later, so an item behind a nearer solid or surface is hidden where they cover it and a ball
/// in front of it hides it. A surface wins a tie: a polygon lying flat on a surface is not drawn there (lift it by a
/// hair). The colour is not lit: [`super::Hooks::draw_item`] has the frame's rig for that. A polygon with no area
/// (fewer than three points, or all in a line) or with a point that is not a number draws nothing. The fill of
/// [`Solid`]'s faces: a pixel is the polygon's when its centre is inside it on the screen (clipped at the near plane),
/// its depth where the pixel's ray meets the polygon's plane.
pub fn fill_poly(fr: &mut Frame, view: &View, pts: &[(f64, f64, f64)], col: [f64; 3]) {
    fill_poly_lead(fr, view, pts, col, TIE);
}

/// [`fill_poly`] drawn where it is nearer than the frame's depth by more than `tie` of it (`TIE` for an item; less
/// than 0 to win a tie, as an LED face's cells on their own panel).
pub(super) fn fill_poly_lead(fr: &mut Frame, view: &View, pts: &[(f64, f64, f64)], col: [f64; 3], tie: f32) {
    let floor = view.floor();
    let q: Vec<V3> = pts.iter().map(|&(x, y, h)| floor.to_world(x, y, h)).collect();
    if q.len() < 3 || q.iter().flatten().any(|v| !v.is_finite()) {
        return;
    }
    // the plane's normal by Newell's sum (any winding, any number of corners)
    let mut nw = [0.0; 3];
    for (a, b) in q.iter().zip(q.iter().cycle().skip(1)) {
        nw[0] += (a[1] - b[1]) * (a[2] + b[2]);
        nw[1] += (a[2] - b[2]) * (a[0] + b[0]);
        nw[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let len = v3::norm(nw);
    if !len.is_finite() || len <= 0.0 {
        return;
    }
    let ctr = v3::mean(&q);
    fill_tested(
        fr,
        view,
        &WorldFace {
            q,
            n: v3::div(nw, len),
            ctr,
        },
        col,
        tie,
    );
}

/// Fills a face where it is nearer than what the frame already holds (the surfaces, the backdrop, faces and items
/// drawn before it), writing its depth there for what comes later (the balls test against it).
///
/// A pixel is the face's when its centre is inside the face clipped at the near plane and put on the screen
/// (`View::proj`), by the even-odd crossing rule with half-open edges (two faces sharing an edge share no pixel and
/// leave no gap) — the surface pass's own rule: a pixel is a surface's when its ray meets it. Its depth is exact: where
/// the pixel's ray (`View::rays`' ray, the one the surface pass casts, camera-z 1) meets the face's plane
/// ([`View::plane_depth`]), held to the face's corner depths. It is drawn (colour `int(c)` per channel, as
/// `Frame::poly` inks) when that depth is nearer than the frame's by more than `tie` of it ([`TIE`] for faces and items,
/// so a surface wins a tie). Kit-only: `raster::Frame` is not touched.
fn fill_tested(fr: &mut Frame, view: &View, f: &WorldFace, col: [f64; 3], tie: f32) {
    let near = view.near();
    let mut pc = view.to_cam(&f.q);
    if pc.iter().any(|q| q[2] < near) {
        if pc.iter().all(|q| q[2] < near) {
            return;
        }
        let Some(clipped) = clip_near(&pc, near) else {
            return;
        };
        pc = clipped;
    }
    let pts = view.proj(&pc);
    let fold = |a: (f64, f64), v: f64| (a.0.min(v), a.1.max(v));
    let (x0, x1) = pts.iter().map(|p| p.0).fold((f64::INFINITY, f64::NEG_INFINITY), fold);
    let (y0, y1) = pts.iter().map(|p| p.1).fold((f64::INFINITY, f64::NEG_INFINITY), fold);
    let span = |a: f64, b: f64, n: usize| -> Option<(usize, usize)> {
        let (lo, hi) = (a.ceil().max(0.0), b.floor().min((n - 1) as f64));
        (lo <= hi).then_some((lo as usize, hi as usize))
    };
    let (Some((cx0, cx1)), Some((cy0, cy1))) = (span(x0, x1, W), span(y0, y1, H)) else {
        return;
    };
    // the face's plane: dot(n, p) = dot(n, ctr), met by the ray pos + z dw at camera depth z
    let (zmin, zmax) = pc.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, q| fold(a, q[2]));
    let k = v3::dot(f.n, v3::sub(f.ctr, view.eye()));
    // the normal in camera axes: dot(n, dw) for the world ray dw = M^T [(x - cx) / f, -(y - cy) / f, 1]
    let m = view.axes();
    let nc: V3 = std::array::from_fn(|r| v3::dot(f.n, m[r]));
    let ink = col.map(|c| c as u8);
    let mut cuts: Vec<f64> = Vec::with_capacity(8);
    for y in cy0..=cy1 {
        let py = y as f64;
        // where the outline crosses the row: a pixel is inside when an odd number of crossings lie past its centre
        cuts.clear();
        let mut q = pts[pts.len() - 1];
        for &p in &pts {
            if (p.1 > py) != (q.1 > py) {
                cuts.push((q.0 - p.0) * (py - p.1) / (q.1 - p.1) + p.0);
            }
            q = p;
        }
        cuts.sort_by(f64::total_cmp);
        let column = |x: f64| x.ceil().clamp(cx0 as f64, (cx1 + 1) as f64) as usize;
        for x in cuts.as_chunks::<2>().0.iter().flat_map(|c| column(c[0])..column(c[1])) {
            let z = view.plane_depth(nc, k, x as f64, py);
            let z = if z.is_nan() { zmax } else { z.clamp(zmin, zmax) } as f32;
            let i = y * W + x;
            let held = fr.dep.data[i];
            if z < held - tie * held.abs() {
                fr.pil.data[i * 3..i * 3 + 3].copy_from_slice(&ink);
                fr.dep.data[i] = z;
            }
        }
    }
}

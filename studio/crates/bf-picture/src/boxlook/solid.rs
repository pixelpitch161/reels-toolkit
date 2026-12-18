//! Solids: flat-shaded faces lit by the rig, as Boxing's posts and skirt are (`PictureCtx::draw_post`,
//! `PictureCtx::skirt`), casting the spot's shadow on the surfaces.

use super::Floor;
use crate::camera::{Cam, V3};
use crate::lighting::{Lights, shade};
use crate::np;
use crate::raster::Frame;
use crate::v3;

/// Boxing's skirt rim term, the default of [`Solid::block`] and [`Solid::panel`].
const RIMK: f64 = 0.3;

/// A solid: flat-shaded faces lit by the rig (`lighting::shade` with the spot as key, as Boxing's posts and skirt),
/// with light of its own added after shading (an LED face, a lamp), casting the spot's shadow on the surfaces.
/// Its faces are drawn in the painter, each at its own depth.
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
}

impl Solid {
    /// A box from (x0, y0) to (x1, y1), from height `h0` to `h1` (a wall, a speaker, a truss beam, a stage's body).
    /// Six faces; rim 0.3 (Boxing's skirt); casts a shadow.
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
        }
    }

    /// A thin upright panel from (x0, y0) to (x1, y1), from `h0` to `h1`, both faces (an LED wall, a sign). Rim 0.3;
    /// casts a shadow.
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

/// Whether a face looks at the camera (`dot(n, cam.pos - ctr) > 0`, as Boxing's skirt and posts test).
pub(super) fn faces_camera(cam: &Cam, f: &WorldFace) -> bool {
    !f.q.is_empty() && v3::dot(f.n, v3::sub(cam.pos, f.ctr)) > 0.0
}

/// Draws one face: `shade(l, n, ctr, albedo, None, rimk, 0.0, 5.0)` as Boxing's skirt and posts, plus `emit`,
/// clipped to 0..255, filled with its depth (`Frame::poly(.., true)`).
pub(super) fn draw_face(fr: &mut Frame, cam: &Cam, l: &Lights, solid: &Solid, f: &WorldFace) {
    let cc = shade(l, &[f.n], &[f.ctr], &[solid.albedo], None, solid.rimk, 0.0, 5.0)[0];
    let col = std::array::from_fn(|c| np::clip(cc[c] + solid.emit[c], 0.0, 255.0));
    fr.poly(cam, &f.q, col, true);
}

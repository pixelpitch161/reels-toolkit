//! The frame's light rig: [`Rig`], [`Spot`] and [`Kit::rig`], Boxing's `PictureCtx::lights_base` fitted to the
//! game's floor.

use super::{Floor, Kit, View};
use crate::camera::V3;
use crate::lighting::Lights;
use crate::scene::{self, CORNERS, POST_H, RED, SPOT};
use crate::v3;

/// Boxing's ambient light (`lights_base`'s `Lights::new`).
pub const AMB: V3 = [0.36, 0.33, 0.44];
/// Boxing's up-facing light.
pub const SKY: V3 = [0.10, 0.08, 0.14];
/// Boxing's spot colour as a key light.
pub const SPOT_RGB: V3 = [1.05, 1.0, 0.96];
/// How much Boxing's spill lights the crowd (`0.48`, up to `0.76` for the winner).
pub const SPILL: f64 = 0.48;
/// The radius of Boxing's corner lights.
const SIDE_R: f64 = 2.6;

/// The frame's light rig: what lights every surface, solid, ball and person. All in world units.
#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    /// Ambient light (Boxing: [0.36, 0.33, 0.44]).
    pub amb: V3,
    /// Up-facing light (Boxing: [0.10, 0.08, 0.14]).
    pub sky: V3,
    /// The spot: surfaces get it as Boxing's canvas does (`cone * lambert * (1 - 0.85 shadow) * 0.86`); solids and
    /// people as Boxing's key light.
    pub spot: Spot,
    /// Point lights: (position, colour, radius). Boxing's two side lights come first.
    pub points: Vec<(V3, V3, f64)>,
    /// How much the spill lights the crowd (Boxing: 0.48, up to 0.76 for the winner).
    pub spill: f64,
    /// Beat glows: (world point, colour 0-255), each a 16 px glow pulsing `0.35 + 0.15 beat_pulse(t, 0.2, 0.12)`
    /// in the glow stage, as Boxing's side lights glow (`Kit::rig` puts its two side lights here, in their
    /// sides' colours).
    pub glows: Vec<(V3, V3)>,
}

/// The spot: where it hangs, where it aims, its cone (cosines of the outer and inner edge, Boxing's
/// `scene::spot_cos`), its colour (Boxing: [1.05, 1.0, 0.96]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub pos: V3,
    pub aim: V3,
    pub cos: (f64, f64),
    pub rgb: V3,
}

impl Spot {
    /// The unit vector from the spot along its beam (Boxing's `axis` in `render`).
    pub fn axis(&self) -> V3 {
        let to_aim = v3::sub(self.aim, self.pos);
        v3::div(to_aim, v3::norm(to_aim))
    }
}

impl Rig {
    /// Adds a point light at floor point (x, y, h) with radius `r` floor units.
    pub fn point(&mut self, floor: &Floor, at: (f64, f64, f64), rgb: V3, r: f64) {
        self.points
            .push((floor.to_world(at.0, at.1, at.2), rgb, r * floor.scale()));
    }

    /// Moves the spot's aim toward floor point `at` (on the floor's top) by `share` (0: stays, 1: aims there), e.g.
    /// following the camera's middle so the pool of light travels with the view. The spot itself stays.
    pub fn aim_share(&mut self, floor: &Floor, at: (f64, f64), share: f64) {
        let to = floor.to_world(at.0, at.1, 0.0);
        let aim = self.spot.aim;
        self.spot.aim = std::array::from_fn(|c| aim[c] + (to[c] - aim[c]) * share);
    }

    /// The rig as `lighting::Lights` for `lighting::shade` (the spot as the "spot" key light, from the aim toward
    /// the spot, as `lights_base`), with the view set.
    pub fn lights(&self, view: &View) -> Lights {
        let mut l = Lights::new(self.amb, self.sky);
        l.view = view.toward_eye();
        let d = v3::sub(self.spot.pos, self.spot.aim);
        l.key("spot", v3::div(d, v3::norm(d)), self.spot.rgb);
        for &(pos, rgb, r) in &self.points {
            l.point(pos, rgb, r);
        }
        l
    }
}

impl Kit {
    /// Boxing's light rig for this floor at time `t`: `lights_base`'s ambient and sky; the spot at `scene::SPOT`
    /// aimed at the floor's middle; the two side lights at Boxing's red and blue corner lights' places (left and
    /// right of the middle at post height and 0.35 more, radius 2.6), coloured `side / max(side)` x 1.1 and
    /// pulsing `1 + 0.25 beat_pulse(t, 0.2, 0.12)` as Boxing's do (`sides[0]` on the left), each with Boxing's
    /// beat glow in its side's colour ([`Rig::glows`]). On a floor whose
    /// half-diagonal is larger than the ring's (`AP * sqrt 2`, 5.12), the spot and the side lights (their places
    /// and radii) are moved out by the ratio, so the cone still covers the floor and the lights fall off the same
    /// way.
    pub fn rig(&self, sides: [[u8; 3]; 2], t: f64) -> Rig {
        let (w, d) = self.floor().size();
        let s = self.floor().scale();
        let half_diag = bf_core::dmath::hypot(w * s / 2.0, d * s / 2.0);
        let m = (half_diag / (scene::AP * scene::S2)).max(1.0);
        let rk = 1.0 + 0.25 * self.grid.beat_pulse(t, 0.2, 0.12);
        let corner = scene::to_world(CORNERS[RED][0], CORNERS[RED][1], POST_H + 0.35);
        let points: Vec<(V3, V3, f64)> = sides
            .iter()
            .zip([-1.0, 1.0])
            .map(|(side, lr)| {
                let col = side.map(f64::from);
                let top = col[0].max(col[1]).max(col[2]).max(1.0);
                let rgb = col.map(|c| c / top * 1.1 * rk);
                let pos = [lr * corner[0].abs() * m, corner[1] * m, corner[2] * m];
                (pos, rgb, SIDE_R * m)
            })
            .collect();
        Rig {
            amb: AMB,
            sky: SKY,
            spot: Spot {
                pos: SPOT.map(|c| c * m),
                aim: [0.0; 3],
                cos: scene::spot_cos(),
                rgb: SPOT_RGB,
            },
            glows: points
                .iter()
                .zip(sides)
                .map(|(p, side)| (p.0, side.map(f64::from)))
                .collect(),
            points,
            spill: SPILL,
        }
    }
}

//! The show's lights this frame ([`ShowNow`]): the kit's rig over the stage in the festival's evening, the LED wall's
//! light on the back squares, and the truss's lamps sweeping in the sides' colours. A strike adds its own light with
//! [`ShowNow::lit`].

use bf_core::dmath;
use bf_stagedive::time::VIDEO;

use super::geo::Geo;
use crate::boxlook::{Floor, Kit, Rig};
use crate::camera::V3;

/// The follow spot's colour.
const WARM: V3 = [255.0, 236.0, 206.0];
/// How many times the lamps sweep over the stage and back in the whole video.
const SWEEPS: f64 = 7.0;
/// The lamps on the truss.
pub(super) const LAMPS: usize = 6;

/// The line the truss's front stands on, on a stage of 7 squares: the lenses hang just before it.
pub(super) const LENS: f64 = -16.0;

/// One lamp of the truss.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    /// Its lens, a floor point.
    pub at: (f64, f64, f64),
    /// The floor point its beam falls on.
    pub aim: (f64, f64),
    /// Its colour, 0 to 255.
    pub rgb: V3,
    /// How bright it is, 0 to 1.
    pub k: f64,
}

/// The lights this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ShowNow {
    /// The kit's rig: what lights every surface, ball and person.
    pub rig: Rig,
    /// The LED wall's mean colour, 0 to 255.
    pub wall: V3,
    /// The truss's lamps.
    pub lamps: Vec<Lamp>,
    floor: Floor,
}

impl ShowNow {
    /// The lights at time `t` on the beat of `beat` seconds: `sides` the two sides' ring colours (left, right), `wall`
    /// the LED wall's mean colour, `play` the floor point the play is at.
    pub fn new(kit: &Kit, geo: &Geo, sides: [[u8; 3]; 2], t: f64, beat: f64, wall: V3, play: (f64, f64)) -> ShowNow {
        let floor = *kit.floor();
        let mut rig = kit.rig(sides, t);
        // dusk: a little violet in the shadows
        rig.amb = [0.34, 0.28, 0.48];
        rig.sky = [0.13, 0.08, 0.17];
        rig.spill = 0.42;
        rig.aim_share(&floor, play, 0.5);
        let w = geo.side();
        // the sides' lamps stand further out and lower than Boxing's corner lights, and are stronger: each side's third
        // of the stage is in its colour
        for (p, x) in rig.points.iter_mut().zip([-0.08 * w, 1.08 * w]) {
            p.0 = floor.to_world(x, 0.52 * w, 0.30 * w);
            p.1 = p.1.map(|c| c * 2.3);
            p.2 = 0.42 * w * floor.scale();
        }
        rig.glows.clear();
        let mut now = ShowNow {
            rig,
            wall,
            lamps: lamps(geo, sides, t, beat),
            floor,
        };
        let top = wall[0].max(wall[1]).max(wall[2]).max(1.0);
        let k = (top / 150.0).min(1.3);
        // (two lamps along it, so that it lights the back row out to its corners)
        for x in [0.16, 0.84] {
            now.lit((x * w, 10.0, 0.2 * w), wall, 0.74 * k, 0.34 * w);
        }
        now
    }

    /// Adds a light at floor point `at` in colour `rgb` (0 to 255), `k` strong (Boxing's side lights: 1.1), reaching
    /// about `r` floor units.
    pub fn lit(&mut self, at: (f64, f64, f64), rgb: V3, k: f64, r: f64) {
        let top = rgb[0].max(rgb[1]).max(rgb[2]).max(1.0);
        self.rig.point(&self.floor, at, rgb.map(|c| c / top * k), r);
    }

    /// The follow spot on the mover over floor point `at`, `k` bright (0 to 1).
    pub fn follow(&mut self, at: (f64, f64), k: f64) {
        self.lit((at.0, at.1 + 30.0, 190.0), WARM, 0.75 * k, 95.0);
    }
}

/// The truss's lamps: the left ones in the first side's colour, the right ones in the second's, sweeping over the stage
/// a whole number of times in the video and brighter on the beat.
fn lamps(geo: &Geo, sides: [[u8; 3]; 2], t: f64, beat: f64) -> Vec<Lamp> {
    let w = geo.side();
    let on_beat = dmath::exp(-(t / beat - (t / beat).floor()) * 3.0);
    (0..LAMPS)
        .map(|i| {
            let u = (i as f64 + 0.5) / LAMPS as f64;
            let turn = dmath::TAU * (SWEEPS * t / VIDEO + 0.13 * i as f64);
            let x = w * (0.06 + 0.88 * u);
            let left = i < LAMPS / 2;
            Lamp {
                at: (x, LENS * w / 700.0 + 2.6, 0.70 * w),
                aim: (
                    w * (0.10 + 0.80 * u + 0.17 * dmath::sin(turn)),
                    w * (0.44 + 0.22 * dmath::cos(turn * 2.0 + u)),
                ),
                rgb: sides[usize::from(!left)].map(f64::from),
                k: 0.8 + 0.2 * on_beat,
            }
        })
        .collect()
}

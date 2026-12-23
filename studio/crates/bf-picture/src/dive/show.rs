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
/// The most the lamps' beams add over the stage and the balls (0 to 255): more bleaches a pale ball and its ring...
const BEAMS: f64 = 18.0;
/// ...and as they cross on the winners, on a darker stage.
const BEAMS_WON: f64 = 88.0;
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
    /// How wide its beam opens (1: as over the fight), and how much it thins on its way down (1 there; 0: not at all).
    pub wide: f64,
    pub thin: f64,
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
    /// How bright the beams together may be over the stage, 0 to 255.
    pub beams: f64,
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
        let (w, d) = (geo.side(), geo.depth());
        // the sides' lamps stand further out and lower than Boxing's corner lights, and are stronger: each side's third
        // of the stage is in its colour
        for (p, x) in rig.points.iter_mut().zip([-0.08 * w, 1.08 * w]) {
            p.0 = floor.to_world(x, 0.52 * d, 0.30 * w);
            p.1 = p.1.map(|c| c * 2.3);
            p.2 = 0.42 * w.max(d) * floor.scale();
        }
        rig.glows.clear();
        let mut now = ShowNow {
            rig,
            wall,
            lamps: lamps(geo, sides, t, beat),
            beams: BEAMS,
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

/// What the show does for a special at this moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cue {
    /// The mover, by its number.
    pub who: usize,
    /// How far the show has turned to it, 0 to 1.
    pub k: f64,
    /// How bright the lamps flash with its strikes, 0 to 1.
    pub flash: f64,
}

impl Cue {
    /// The cue `t` of a special that strikes at `strikes` (in time order): the lamps swing to its mover as it gathers and go back
    /// a moment after its last strike, gently, flashing at each.
    pub fn new(who: usize, strikes: &[f64], t: f64) -> Option<Cue> {
        let (&first, &last) = (strikes.first()?, strikes.last()?);
        let soft = |a: f64, b: f64| {
            let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let k = soft(first - 0.95, first - 0.35) * (1.0 - soft(last + 0.45, last + 1.15));
        let flash = strikes
            .iter()
            .filter(|&&s| t >= s - 1e-6)
            .map(|&s| dmath::exp(-(t - s).max(0.0) * 7.0))
            .fold(0.0, f64::max);
        (k > 0.0).then_some(Cue { who, k, flash })
    }
}

impl ShowNow {
    /// The show answers a special in `rgb` by the mover over floor point `at`: every lamp of the truss turns to its colour
    /// and swings its beam onto it, flashing as it strikes, and the other light sinks by a fifth so its own tells.
    pub(super) fn answer(&mut self, at: (f64, f64), rgb: V3, cue: Cue) {
        let k = cue.k;
        let sunk = 1.0 - 0.22 * k;
        self.rig.amb = self.rig.amb.map(|c| c * sunk);
        self.rig.sky = self.rig.sky.map(|c| c * sunk);
        self.rig.spot.rgb = self.rig.spot.rgb.map(|c| c * sunk);
        for p in &mut self.rig.points {
            p.1 = p.1.map(|c| c * sunk);
        }
        let mid = (LAMPS as f64 - 1.0) / 2.0;
        for (i, l) in self.lamps.iter_mut().enumerate() {
            // (their pools lie side by side on it, not all on one point)
            let to = (at.0 + 13.0 * (i as f64 - mid), at.1 + 8.0);
            l.aim = (l.aim.0 + (to.0 - l.aim.0) * k, l.aim.1 + (to.1 - l.aim.1) * k);
            for (c, v) in l.rgb.iter_mut().zip(rgb) {
                *c += (v - *c) * k;
            }
            l.k = l.k * (1.0 - 0.15 * k) + 0.55 * cue.flash * k;
        }
        self.lit((at.0, at.1 + 20.0, 170.0), rgb, k * (0.8 + 0.7 * cue.flash), 120.0);
    }
}

impl ShowNow {
    /// Spotlight `i` of the fight on floor point `to` in `rgb`, `k` bright (0 to 1) and `r` wide (1: a square and a bit): two
    /// lamps of the truss leave the show, swing onto it from both sides and cross there.
    pub(super) fn spot(&mut self, i: usize, to: (f64, f64), rgb: V3, k: f64, r: f64) {
        let there = (3.0 * k).min(1.0);
        let blend = |a: f64, b: f64| a + (b - a) * there;
        for j in [i % LAMPS, LAMPS - 1 - i % LAMPS] {
            let l = &mut self.lamps[j];
            l.aim = (blend(l.aim.0, to.0), blend(l.aim.1, to.1));
            l.rgb = std::array::from_fn(|c| blend(l.rgb[c], rgb[c]));
            l.k = blend(l.k, 1.5 * k);
            l.wide = blend(l.wide, 0.95 * r);
            l.thin = blend(l.thin, 0.12);
        }
        self.beams = self.beams.max(18.0 + 60.0 * k);
    }

    /// The show turns to the winners standing `at` as `k` goes from 0 to 1: every lamp swings its beam onto one of them, so
    /// that the beams cross, and sweeps there slowly, their ring's colour `rgb` and warm white in turn; a strong light
    /// stands over them, and the rest of the stage goes dark.
    pub(super) fn win(&mut self, at: &[(f64, f64)], rgb: V3, k: f64, t: f64) {
        if k <= 0.0 || at.is_empty() {
            return;
        }
        let n = at.len() as f64;
        let mid = (
            at.iter().map(|p| p.0).sum::<f64>() / n,
            at.iter().map(|p| p.1).sum::<f64>() / n,
        );
        let sunk = |left: f64| 1.0 - (1.0 - left) * k;
        self.rig.amb = self.rig.amb.map(|c| c * sunk(0.62));
        self.rig.sky = self.rig.sky.map(|c| c * sunk(0.5));
        self.rig.spot.rgb = self.rig.spot.rgb.map(|c| c * sunk(0.30));
        for p in &mut self.rig.points {
            p.1 = p.1.map(|c| c * sunk(0.22));
        }
        for (i, l) in self.lamps.iter_mut().enumerate() {
            // (from the far side: the beams cross over them)
            let on = at[(LAMPS - 1 - i) % at.len()];
            let turn = dmath::TAU * (t / 5.5 + i as f64 / LAMPS as f64);
            let to = (on.0 + 34.0 * dmath::sin(turn), on.1 + 14.0 * dmath::cos(turn) + 6.0);
            l.aim = (l.aim.0 + (to.0 - l.aim.0) * k, l.aim.1 + (to.1 - l.aim.1) * k);
            let col = if i % 2 == 0 { rgb } else { WARM };
            for (c, v) in l.rgb.iter_mut().zip(col) {
                *c += (v - *c) * k;
            }
            l.k *= 1.0 + 0.9 * k;
            l.wide = 1.0 - 0.35 * k;
            l.thin = 1.0 - 0.8 * k;
        }
        self.beams += (BEAMS_WON - self.beams) * k;
        self.lit((mid.0, mid.1 + 40.0, 200.0), rgb, 2.2 * k, 128.0);
        for &p in at {
            self.lit((p.0, p.1 + 34.0, 170.0), WARM, 1.1 * k, 95.0);
        }
    }
}

/// The truss's lamps: the left ones in the first side's colour, the right ones in the second's, sweeping over the stage
/// a whole number of times in the video and brighter on the beat.
fn lamps(geo: &Geo, sides: [[u8; 3]; 2], t: f64, beat: f64) -> Vec<Lamp> {
    let (w, d) = (geo.side(), geo.depth());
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
                    d * (0.44 + 0.22 * dmath::cos(turn * 2.0 + u)),
                ),
                rgb: sides[usize::from(!left)].map(f64::from),
                k: 0.8 + 0.2 * on_beat,
                wide: 1.0,
                thin: 1.0,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The show turns to a special as it gathers, flashes at each strike and goes back after the last, with no jump.
    #[test]
    fn the_show_turns_to_a_special_and_back() {
        let strikes = [10.0, 10.5];
        let k = |t: f64| Cue::new(0, &strikes, t).map_or(0.0, |c| c.k);
        assert_eq!(k(9.0), 0.0);
        assert_eq!((k(9.8), k(10.9)), (1.0, 1.0));
        assert_eq!(k(11.7), 0.0);
        for i in 0..100 {
            let t = 8.9 + 0.03 * f64::from(i);
            assert!((k(t + 1.0 / 30.0) - k(t)).abs() < 0.1, "a jump at {t:.2}");
        }
        let flash = |t: f64| Cue::new(0, &strikes, t).map_or(0.0, |c| c.flash);
        assert!(flash(9.99) == 0.0 && flash(10.0) == 1.0 && flash(10.4) < 0.1 && flash(10.5) == 1.0);
        assert_eq!(Cue::new(0, &[], 1.0), None);
    }
}

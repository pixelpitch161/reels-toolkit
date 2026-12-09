//! The ring reacts, the momentum bar and the final stretch (the owner's picks F13, F25 and F30 of 2026-12-09 from
//! the growth idea page, design `docs/studio/2026-12-09-ring-reacts-design.md`). They draw with the bold hit
//! effects ([`super::hits::HitFx::on`]: the bold effects and `picture.hit_fx` not false):
//!
//! - F13 the momentum bar: a thin tug-of-war bar over the HUD that leans toward whoever dealt more damage lately.
//! - F25 the ring reacts: on a shock (a heavy hit or a rope slam) the corner posts shake and the LED boards buckle,
//!   the buckle running outward along the boards; the front rows duck while a ball is close to the ropes on their
//!   side.
//! - F30 the final stretch: for the last [`FINAL_BARS`] bars before the K.O. (the music's final exchange, when every
//!   layer comes in) the whole crowd jumps on the beat with arms up and the LED chase runs twice as fast.
//!
//! Picture only: nothing here touches the fight or its sound. All times are in seconds, so 60 fps matches.

use bf_core::dmath;
use bf_core::py::fmod_py;

use super::shared::HitSize;
use crate::camera::V3;
use crate::img::Rgb8;
use crate::ring::PictureCtx;
use crate::scene::{self, CORNERS};
use crate::ui;
use crate::ui::hud::Hud;

/// Hits count toward the momentum for this many seconds, less as they age (F13).
pub const MOMENTUM_S: f64 = 3.5;
/// The bar's lean is the mean of this many seconds of momentum, so it slides instead of jumping.
const SMOOTH_S: f64 = 0.33;
/// HP each side counts as having dealt before any hit, so one tap does not swing the bar all the way.
const EVEN: f64 = 1.0;
/// The lean from which the leader's half of the bar lights up.
const LEAD_LIT: f64 = 0.35;
/// How long a corner post shakes after a shock (F25).
const POST_S: f64 = 0.45;
/// How far a post shakes at most, in world units (a ball is 0.6 across its radius, about 20 px).
const POST_AMP: f64 = 0.065;
/// How fast a buckle runs along the LED boards, in radians a second, and how far it reaches.
const DENT_SPEED: f64 = 4.0;
const DENT_REACH: f64 = 1.8;
/// How long one board stays buckled, then flickers back.
const DENT_HOLD: f64 = 0.32;
const DENT_FLICKER: f64 = 0.16;
/// A person of the front rows ducks fully with a ball this close (world units, on the floor) and not at all from
/// [`DUCK_FAR`].
const DUCK_NEAR: f64 = 3.4;
const DUCK_FAR: f64 = 4.3;
/// The rows that duck (0 is the front row).
const DUCK_ROWS: usize = 2;
/// The final stretch: this many bars before the K.O. (the music's final exchange, `bf-sound` `signal.rs`).
pub const FINAL_BARS: f64 = 2.0;

/// Something that shakes the ring: where (ring frame), when, who did it and how hard (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shock {
    pub t: f64,
    pub att: usize,
    pub x: f64,
    pub z: f64,
    pub k: f64,
}

/// Everything the three need, worked out once from the recording.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaFx {
    /// Whether they are drawn (the bold hit effects are on).
    pub on: bool,
    /// Every hit that did damage up to the K.O.: `(time, hitter, damage)`, in time order.
    pub hits: Vec<(f64, usize, f64)>,
    /// The shocks, in time order.
    pub shocks: Vec<Shock>,
    /// When the bar shows (FIGHT! is off the balls) and when it goes (the K.O.).
    pub t_show: f64,
    pub t_ko: f64,
    /// When the final stretch starts, and one beat (its ramp).
    pub t_final: f64,
    pub beat: f64,
}

impl ArenaFx {
    /// From the recording, the shared bold effects and the bold hit effects (call after both).
    pub fn new(p: &PictureCtx) -> ArenaFx {
        let g = &p.show.grid;
        let hits = p
            .hit_fx
            .hits
            .iter()
            .filter(|h| h.dmg > 0.0 && h.t <= p.t_ko + 1e-6)
            .map(|h| (h.t, h.att, h.dmg))
            .collect();
        let mut shocks: Vec<Shock> = p
            .bold_fx
            .pops
            .iter()
            .filter(|h| h.size == HitSize::Heavy)
            .map(|h| Shock {
                t: h.t,
                att: h.att,
                x: h.x,
                z: h.z,
                k: 1.0,
            })
            .collect();
        for e in &p.rec.events {
            if e.kind == "rope_slam"
                && e.t <= p.t_ko + 1e-6
                && let Some(vic) = e.who().filter(|&k| k < 2)
            {
                shocks.push(Shock {
                    t: e.t,
                    att: 1 - vic,
                    x: e.f(3),
                    z: e.f(4),
                    k: 0.8,
                });
            }
        }
        shocks.sort_by(|a, b| a.t.total_cmp(&b.t));
        ArenaFx {
            on: true,
            hits,
            shocks,
            t_show: g.t_fight + 0.85,
            t_ko: p.t_ko,
            t_final: p.t_ko - FINAL_BARS * g.bar,
            beat: g.beat,
        }
    }

    /// The momentum at `t` before smoothing: -1 (the right fighter has dealt everything lately) to 1 (the left).
    fn raw(&self, t: f64) -> f64 {
        let i0 = self.hits.partition_point(|h| h.0 <= t - MOMENTUM_S);
        let i1 = self.hits.partition_point(|h| h.0 <= t);
        let mut d = [0.0f64; 2];
        for &(th, att, dmg) in &self.hits[i0..i1.max(i0)] {
            d[att.min(1)] += dmg * (1.0 - (t - th) / MOMENTUM_S);
        }
        (d[0] - d[1]) / (d[0] + d[1] + EVEN)
    }

    /// F13: the bar's lean at `t`, -1 to 1 (positive: toward the left fighter's side).
    pub fn momentum(&self, t: f64) -> f64 {
        let n = 6;
        let sum: f64 = (0..n)
            .map(|j| self.raw(t - SMOOTH_S * f64::from(j) / f64::from(n - 1)))
            .sum();
        // a little stronger than the share itself, so an even trade still shows who is on top
        let m = (sum / f64::from(n)).clamp(-1.0, 1.0);
        m.signum() * dmath::pow(m.abs(), 0.75)
    }

    /// The shocks that may still show at `t`, given how long they last.
    fn shocks_at(&self, t: f64, life: f64) -> &[Shock] {
        let i0 = self.shocks.partition_point(|s| s.t < t - life);
        let i1 = self.shocks.partition_point(|s| s.t <= t);
        &self.shocks[i0..i1.max(i0)]
    }

    /// F25: how far corner post `corner` (an index into [`CORNERS`]) is shaken off its place at `t`, world units.
    pub fn post_shift(&self, corner: usize, t: f64) -> V3 {
        let mut dx = 0.0;
        let c = CORNERS[corner];
        for s in self.shocks_at(t, POST_S) {
            let dt = t - s.t;
            let (ex, ez) = (s.x - c[0], s.z - c[1]);
            let dist = (ex * ex + ez * ez).sqrt();
            // the nearest post shakes most, the far one still a little
            let near = (1.35 - dist / 6.0).clamp(0.35, 1.0);
            dx += POST_AMP * s.k * near * dmath::exp(-dt / 0.13) * dmath::sin(2.0 * dmath::PI * 13.0 * dt);
        }
        [dx, 0.0, dx * 0.3]
    }

    /// F25: how buckled the LED board at angle `am` is at `t` (0 to 1) and by whose hit; `None` when it is not.
    pub fn dent(&self, am: f64, t: f64) -> Option<(f64, usize)> {
        let life = DENT_REACH / DENT_SPEED + DENT_HOLD + DENT_FLICKER;
        let mut best: Option<(f64, usize)> = None;
        for s in self.shocks_at(t, life) {
            let w = scene::to_world(s.x, s.z, 0.0);
            let a = dmath::atan2(w[0], -w[2]);
            let d = (fmod_py(am - a + dmath::PI, 2.0 * dmath::PI) - dmath::PI).abs();
            if d > DENT_REACH {
                continue;
            }
            let age = t - s.t - d / DENT_SPEED;
            if age < 0.0 {
                continue;
            }
            let k = s.k * (1.0 - 0.6 * d / DENT_REACH);
            let v = if age < DENT_HOLD {
                k * (1.0 - 0.4 * age / DENT_HOLD)
            } else if age < DENT_HOLD + DENT_FLICKER {
                // flickers back: on and off every other 1/30 s
                if (age * 30.0) as i64 % 2 == 0 { k * 0.5 } else { 0.0 }
            } else {
                0.0
            };
            if v > best.map_or(0.0, |b| b.0) {
                best = Some((v, s.att));
            }
        }
        best
    }

    /// F25: how far a person of crowd row `row`, feet at the world point `p`, ducks at `t` (0 to 1), with the
    /// balls at the ring-frame points `balls`.
    pub fn duck(&self, row: usize, p: V3, balls: &[Option<[f64; 2]>; 2], t: f64) -> f64 {
        if row >= DUCK_ROWS || t < self.t_show - 0.85 || t >= self.t_ko {
            return 0.0;
        }
        let mut out = 0.0f64;
        for b in balls.iter().flatten() {
            let w = scene::to_world(b[0], b[1], 0.0);
            let (ex, ez) = (p[0] - w[0], p[2] - w[2]);
            let d = (ex * ex + ez * ez).sqrt();
            out = out.max(((DUCK_FAR - d) / (DUCK_FAR - DUCK_NEAR)).clamp(0.0, 1.0));
        }
        out
    }

    /// F30: how far into the final stretch `t` is, 0 to 1 (it ramps in over a beat and ends at the K.O.).
    pub fn fin(&self, t: f64) -> f64 {
        if !self.on || t < self.t_final || t >= self.t_ko || self.beat <= 0.0 {
            return 0.0;
        }
        ((t - self.t_final) / self.beat).clamp(0.0, 1.0)
    }
}

impl PictureCtx {
    /// F13: the momentum bar, over the HUD that was just drawn.
    pub(crate) fn bold_momentum(&self, img: &mut Rgb8, hud: &Hud, t: f64) {
        let a = &self.arena_fx;
        if !a.on || t < a.t_show || t >= a.t_ko {
            return;
        }
        let m = a.momentum(t);
        let (x0, x1) = (hud.bars[0].0, hud.bars[1].1);
        let (y0, y1) = (hud.top - 8, hud.top - 4);
        if x1 - x0 < 20 || y0 < 1 {
            return;
        }
        let w = img.w as i32;
        let mid = f64::from(x0 + x1) / 2.0;
        let half = f64::from(x1 - x0) / 2.0;
        let split = (mid + m * half * 0.92).round() as i32;
        let lead = if m.abs() >= LEAD_LIT {
            Some(usize::from(m < 0.0))
        } else {
            None
        };
        let pulse = self.show.grid.beat_pulse(t, 0.18, 0.1);
        let side_col = |k: usize| -> [u8; 3] {
            let lit = if lead == Some(k) { 0.95 + 0.25 * pulse } else { 0.8 };
            self.col[k].map(|c| ((c * 0.85 + 34.0) * lit).clamp(0.0, 255.0) as u8)
        };
        let (cl, cr) = (side_col(0), side_col(1));
        let mut put = |x: i32, y: i32, c: [u8; 3]| {
            if (0..w).contains(&x) && y >= 0 && (y as usize) < img.h {
                img.px_mut(x as usize, y as usize).copy_from_slice(&c);
            }
        };
        // the outline, then the two halves, then the marker
        for x in (x0 - 1)..=x1 {
            put(x, y0 - 1, ui::INK);
            put(x, y1, ui::INK);
        }
        for y in (y0 - 1)..=y1 {
            put(x0 - 1, y, ui::INK);
            put(x1, y, ui::INK);
        }
        for y in y0..y1 {
            for x in x0..x1 {
                put(x, y, if x < split { cl } else { cr });
            }
        }
        for y in (y0 - 2)..=(y1 + 1) {
            put(split - 1, y, ui::INK);
            put(split + 1, y, ui::INK);
            put(split, y, [255, 250, 236]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fx(hits: Vec<(f64, usize, f64)>, shocks: Vec<Shock>) -> ArenaFx {
        ArenaFx {
            on: true,
            hits,
            shocks,
            t_show: 5.0,
            t_ko: 50.0,
            t_final: 46.0,
            beat: 0.5,
        }
    }

    #[test]
    fn momentum_leans_toward_the_hitter_and_fades_back() {
        let a = fx(vec![(10.0, 0, 8.0), (10.2, 0, 8.0)], vec![]);
        assert_eq!(a.momentum(9.0), 0.0);
        let now = a.momentum(10.6);
        assert!(now > 0.6, "{now}");
        let later = a.momentum(13.0);
        assert!(later > 0.0 && later < now, "{later}");
        assert_eq!(a.momentum(14.5), 0.0);
        let b = fx(vec![(10.0, 1, 8.0)], vec![]);
        assert!(b.momentum(10.6) < -0.5);
    }

    #[test]
    fn momentum_slides_instead_of_jumping() {
        let a = fx(vec![(10.0, 0, 20.0)], vec![]);
        let (before, at, after) = (a.momentum(9.99), a.momentum(10.0), a.momentum(10.4));
        assert_eq!(before, 0.0);
        assert!(at < after, "{at} {after}");
        assert!(at < 0.3, "the first frame after a hit only starts the slide: {at}");
    }

    #[test]
    fn a_shock_shakes_the_nearest_post_most_and_then_stops() {
        let c = CORNERS[0];
        let a = fx(
            vec![],
            vec![Shock {
                t: 10.0,
                att: 0,
                x: c[0],
                z: c[1],
                k: 1.0,
            }],
        );
        let peak = |k: usize| {
            (0..12)
                .map(|j| a.post_shift(k, 10.0 + j as f64 / 60.0)[0].abs())
                .fold(0.0, f64::max)
        };
        assert!(peak(0) > peak(1), "{} {}", peak(0), peak(1));
        assert!(peak(1) > 0.0);
        assert_eq!(a.post_shift(0, 9.9), [0.0, 0.0, 0.0]);
        assert_eq!(a.post_shift(0, 10.0 + POST_S + 0.01), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn a_buckle_runs_outward_along_the_boards() {
        let a = fx(
            vec![],
            vec![Shock {
                t: 10.0,
                att: 1,
                x: 3.0,
                z: 3.0,
                k: 1.0,
            }],
        );
        let w = scene::to_world(3.0, 3.0, 0.0);
        let am = dmath::atan2(w[0], -w[2]);
        assert_eq!(a.dent(am, 10.01).map(|d| d.1), Some(1));
        // a board further along buckles later, and less
        assert!(a.dent(am + 0.5, 10.01).is_none());
        let far = a.dent(am + 0.5, 10.25).expect("the buckle reached it");
        assert!(far.0 < a.dent(am, 10.02).unwrap().0);
        assert!(a.dent(am + 2.0, 10.6).is_none(), "out of reach");
        assert!(a.dent(am, 11.5).is_none(), "over");
    }

    #[test]
    fn only_the_front_rows_duck_and_only_near_a_ball() {
        let a = fx(vec![], vec![]);
        let person = [0.0, -1.15, -6.4];
        // a ball against the far rope, right in front of them
        let near = [Some([-2.26, -2.26]), None];
        assert!(a.duck(0, person, &near, 20.0) > 0.9);
        assert_eq!(a.duck(DUCK_ROWS, person, &near, 20.0), 0.0);
        assert_eq!(a.duck(0, person, &[Some([0.0, 0.0]), None], 20.0), 0.0);
        assert_eq!(a.duck(0, person, &near, 2.0), 0.0, "not before FIGHT!");
    }

    #[test]
    fn the_final_stretch_ramps_in_and_ends_at_the_ko() {
        let a = fx(vec![], vec![]);
        assert_eq!(a.fin(45.9), 0.0);
        assert!(a.fin(46.25) > 0.4 && a.fin(46.25) < 0.6);
        assert_eq!(a.fin(48.0), 1.0);
        assert_eq!(a.fin(50.0), 0.0);
        assert_eq!(ArenaFx::default().fin(48.0), 0.0);
    }
}

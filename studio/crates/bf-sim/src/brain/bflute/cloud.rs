//! BASS FLUTE's level 2 special, JUST YOU: it breathes in and puffs a little raincloud out of its lip plate; the cloud
//! follows the enemy and rains on nobody else ([`RAIN`] to [`LEND`]), leaving puddles; then its umbrella sails over and
//! opens above the enemy, which stands there, saved; the umbrella goes home; the cloud wrings itself out like a towel,
//! and one drop as big as a ball comes down. The hook rests; the flute walks up to the enemy while its umbrella is away,
//! so its next pop sends the soaked enemy sliding.
//!
//! Events: `bf_cloud` (x, y, the beat); `bf_cloud_at` (x, y, every quarter beat); `bf_rain` (x, y, 1 when it wets the
//! enemy); `bf_lend` (from x, y); `bf_saved` (x, y); `bf_home` (x, y); `bf_wring` (x, y, seconds until the drop lands);
//! `bf_splash` (x, y, 1 when it hit); `bf_cloud_end`. Hits: `rain`, `splash`.

use bf_core::event::Value;

use super::super::tells::{self, Shape};
use super::super::unit;
use super::{EARLY, TUNE, free, fv, inside, iv, puddle};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from its start: the cloud leaves for the enemy, the rain starts, the umbrella leaves the flute, is open above
/// the enemy, goes home, is back, the cloud stands still and wrings, the drop lands, and it is over.
pub const LEAVE: f64 = 1.25;
pub const RAIN: f64 = 2.0;
pub const LEND: f64 = 4.25;
pub const SAVED: f64 = 4.75;
pub const HOME: f64 = 6.25;
pub const BACK: f64 = 6.75;
pub const WRING: f64 = 6.25;
pub const SPLASH: f64 = 7.0;
/// Until when an enemy that was lent the umbrella stands there looking up: until the drop is on it.
const LOOKS: f64 = SPLASH + 0.05;
pub const END: f64 = 8.0;
/// Beats between two wettings.
const EVERY: f64 = 0.5;
/// How fast the cloud follows (ring units a second), and on its way over; how near it must be to rain on the enemy.
const FOLLOW: f64 = 3.4;
const OVER: f64 = 8.0;
const UNDER: f64 = 0.8;
/// How near the big drop must come down, centre to centre.
const NEAR: f64 = 1.1;
/// Damage: a wetting, and the drop.
const DMG_RAIN: f64 = 0.3 * TUNE;
const DMG_SPLASH: f64 = 6.0 * TUNE;

/// A cloud under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Cloud {
    t0: f64,
    beat: f64,
    /// Where it is, and the quarter beats handled.
    p: V2,
    quarter: i64,
}

impl Cloud {
    /// Whether the flute walks up to the enemy now: from when its umbrella leaves it.
    pub fn walks_up(&self, t: f64) -> bool {
        t >= self.t0 + (LEND - 0.5) * self.beat
    }

    /// Whether the big drop has come down.
    pub fn wrung(&self, t: f64) -> bool {
        t >= self.t0 + SPLASH * self.beat
    }
}

/// Starts it: the flute breathes in, and the first puff leaves its lip plate.
pub fn start(f: &mut Fight, k: usize) {
    let me = f.balls[k].p;
    let beat = f.rules.beat;
    f.brain.bflute[k].cloud = Some(Cloud {
        t0: f.t,
        beat,
        p: me,
        quarter: 0,
    });
    f.ev("bf_cloud", k as i64, vec![fv(me[0]), fv(me[1]), fv(beat)]);
}

/// The fight is over, or it is: the cloud is gone.
pub fn over(f: &mut Fight, k: usize) {
    if f.brain.bflute[k].cloud.take().is_some() {
        f.ev("bf_cloud_end", k as i64, Vec::<Value>::new());
    }
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut c) = f.brain.bflute[k].cloud.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, c.beat);
    let into = (t - c.t0) / beat + 1e-6;
    // after the enemy, until it stands still to wring itself out
    if (LEAVE..WRING).contains(&into) {
        let to = geom::sub(f.balls[o].p, c.p);
        let far = geom::norm(to);
        let most = if into < RAIN { OVER } else { FOLLOW } * dt;
        c.p = if far <= most {
            f.balls[o].p
        } else {
            geom::add(c.p, geom::scale(unit(to), most))
        };
    }
    let now = (into * 4.0).floor() as i64;
    let q = |b: f64| (b * 4.0) as i64;
    while c.quarter < now {
        c.quarter += 1;
        let m = c.quarter;
        let p = c.p;
        if m <= q(SPLASH) {
            f.ev("bf_cloud_at", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        let raining = (q(RAIN)..q(SAVED)).contains(&m);
        if raining && (m - q(RAIN)) % q(EVERY) == 0 {
            let wet = geom::norm(geom::sub(f.balls[o].p, p)) < UNDER && !f.balls[o].air;
            let at = f.balls[o].p;
            let hit = wet && f.damage(k, o, DMG_RAIN, "rain", at, 0);
            f.ev("bf_rain", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(hit))]);
            if [2.5, 3.5, 4.5].iter().any(|&b| q(b) == m) {
                let lim = f.rules.a - 0.5;
                puddle(f, k, inside(p, lim), super::PUDDLE_R);
            }
        }
        if m == q(LEND) {
            f.brain.bflute[k].open = false;
            let me = f.balls[k].p;
            f.ev("bf_lend", k as i64, vec![fv(me[0]), fv(me[1])]);
        } else if m == q(SAVED) {
            // the rain has stopped for it: it stands and looks up
            if free(f, o) {
                let b = &mut f.balls[o];
                b.stun = b.stun.max((LOOKS - SAVED) * beat);
                b.boost = 0.0;
            }
            let at = f.balls[o].p;
            f.ev("bf_saved", k as i64, vec![fv(at[0]), fv(at[1])]);
        }
        if m == q(HOME) {
            f.ev("bf_home", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        if m == q(WRING) {
            let secs = (SPLASH - WRING) * beat;
            f.ev("bf_wring", k as i64, vec![fv(p[0]), fv(p[1]), fv(secs)]);
            tells::publish(f, k, Shape::Circle { c: p, r: NEAR - 0.55 }, t + secs);
        } else if m == q(SPLASH) {
            splash(f, k, p, beat);
        }
    }
    if into >= END - EARLY || f.winner.is_some() {
        f.ev("bf_cloud_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.bflute[k].cloud = Some(c);
}

/// The big drop lands: whoever is under it is flattened, soaked, and stands there until the next beat's pop.
fn splash(f: &mut Fight, k: usize, p: V2, beat: f64) {
    let o = 1 - k;
    let near = geom::norm(geom::sub(f.balls[o].p, p)) < NEAR && free(f, o);
    let at = geom::sub(f.balls[o].p, [0.0, 0.0]);
    // (a hit this big would send it flying; it is the pop that does)
    let flown = f.brain.pacing.t_flown[o];
    let hit = near && f.damage(k, o, DMG_SPLASH, "splash", at, 0);
    f.ev("bf_splash", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(hit))]);
    if hit {
        f.brain.pacing.t_flown[o] = flown;
        let b = &mut f.balls[o];
        b.boost = 0.0;
        b.stun = b.stun.max((END - SPLASH + 0.1) * beat);
    }
    let lim = f.rules.a - radius(f, o);
    puddle(f, k, inside(p, lim), 1.5 * super::PUDDLE_R);
}

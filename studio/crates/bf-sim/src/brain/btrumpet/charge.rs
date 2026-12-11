//! The BASS TRUMPET's level 3 special on the try-out workbench, SHIELD CHARGE (try-out SL2, "one big charge", a
//! variation on SH18 shield wall): four shields whirl up round the horn into a glowing blur while it backs away
//! from the enemy toward the ropes for a long run ([`WIND`] beats), and an enemy that comes up against the whirl
//! is batted away (a little damage and a knock that makes room for the run); then they swing round and lock in front of it,
//! and it aims, turning to face them ([`LOCK`] beats, a tell on the line it will take); then it charges once, [`SPEED`] times the shared
//! speed, turning a little after them ([`TRACK`]), rope to rope. If it meets them, it is its biggest hit: the shields
//! (in front of it) slam them on along its way, always hard enough to send them flying (so a rope they reach is a slam). It stops at
//! the hit, at the rope, or after [`GO_MAX`] seconds. While it charges, the blade neither throws nor cuts.
//!
//! Events: `bs_wind` (theme, seconds it winds up) when it starts; `bs_bat` (x, z, way x, z, theme) where a shield
//! bats them away; `bs_lock` (x, z, aim x, z, seconds until it goes,
//! theme); `bs_go` (x, z, way x, z, speed, theme); `bs_hit` (x, z, way x, z, theme); `bs_stop` (x, z, how: 0 it hit
//! them, 1 a rope, 2 it ran out of time, theme); `bs_end`. Hits: `charge`, `shield` (the bat). The theme is the picture's only (0 ember,
//! 1 gold, 2 storm, 3 black iron), from the pair rule `lab` (`SL2E`, `SL2G`, `SL2S`, `SL2I`; ember when none).

use bf_core::dmath;

use super::super::tells::{self, Shape};
use super::super::{clamp, unit};
use super::{State, fv, iv};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 2.
pub const NAME: &str = "SHIELD CHARGE";
/// Beats the shields take to whirl up, and beats they take to lock in front while it aims.
pub const WIND: f64 = 4.0;
pub const LOCK: f64 = 0.75;
/// The charge's speed, as a multiple of the shared speed; how fast it turns after them (radians a second); the
/// longest it runs (seconds).
pub const SPEED: f64 = 3.0;
const TRACK: f64 = 0.9;
const GO_MAX: f64 = 1.1;
/// The hit, and its knock.
const DMG: f64 = 16.0;
const KNOCK: f64 = 1.8;
/// How far behind it, from the enemy, it backs off to wind up.
const BACK: f64 = 6.0;
/// How far from its centre the shields whirl, and their radius (the picture's too).
pub const ORBIT: f64 = 1.35;
pub const SHIELD_R: f64 = 0.46;
/// The whirl's bat: its damage, the knock's way and speed boost (they fly off, but it starts no exchange and arms
/// no slam), and the least seconds between two bats.
const DMG_BAT: f64 = 1.0;
const BAT_BOOST: f64 = 1.8;
const BAT_GAP: f64 = 0.3;

/// Where the charge is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Phase {
    #[default]
    Wind,
    Lock,
    Go,
}

/// A charge under way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Charge {
    phase: Phase,
    /// When this phase began.
    t0: f64,
    /// Its way: aimed at the lock, turned after them while it runs.
    u: V2,
    theme: i64,
    /// When the whirl last batted them.
    t_bat: f64,
}

/// The picture's theme for the charge, from the pair rule `lab`.
fn theme(f: &Fight) -> i64 {
    let has = |c: &str| super::super::lab::has(f, c);
    if has("SL2G") {
        1
    } else if has("SL2S") {
        2
    } else if has("SL2I") {
        3
    } else {
        0
    }
}

/// Starts the charge: the shields whirl up.
pub fn start(f: &mut Fight, k: usize) {
    let th = theme(f);
    let wind = WIND * f.rules.beat;
    f.brain.btrumpet[k].charge = Some(Charge {
        phase: Phase::Wind,
        t0: f.t,
        u: [1.0, 0.0],
        theme: th,
        t_bat: f64::NEG_INFINITY,
    });
    f.ev("bs_wind", k as i64, vec![iv(th), fv(wind)]);
}

/// Whether a charge is under way (the blade neither throws nor cuts).
pub fn busy(s: &State) -> bool {
    s.charge.is_some()
}

/// How far from `p` along `u` the square of half-size `lim` is (`p` inside it).
fn to_rope(p: V2, u: V2, lim: f64) -> f64 {
    let mut s = f64::INFINITY;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            let wall = if u[ax] > 0.0 { lim } else { -lim };
            s = s.min((wall - p[ax]) / u[ax]);
        }
    }
    s.max(0.0)
}

/// The whirl bats them away along `u` (from its centre to theirs).
fn bat(f: &mut Fight, k: usize, ch: &Charge, u: V2) {
    let o = 1 - k;
    let at = geom::add(f.balls[k].p, geom::scale(u, ORBIT));
    f.ev(
        "bs_bat",
        k as i64,
        vec![fv(at[0]), fv(at[1]), fv(u[0]), fv(u[1]), iv(ch.theme)],
    );
    let dmg = DMG_BAT * f.brain.btrumpet[k].dmg_x;
    if f.damage(k, o, dmg, "shield", at, 0) {
        let v = &f.balls[o];
        if v.walking || v.swan.is_some() || v.strut.is_some() || v.dive.is_some() {
            return;
        }
        // a light knock (no exchange, no slam), then the boost that makes room
        f.knock(o, u, 0.5);
        let b = &mut f.balls[o];
        b.boost = b.boost.max(BAT_BOOST);
    }
}

/// Ends the charge's run: its speed back to its own, and why it stopped.
fn stop(f: &mut Fight, k: usize, ch: &Charge, how: i64) {
    f.balls[k].vmul = None;
    let p = f.balls[k].p;
    f.ev("bs_stop", k as i64, vec![fv(p[0]), fv(p[1]), iv(how), iv(ch.theme)]);
    f.ev("bs_end", k as i64, vec![]);
    f.brain.btrumpet[k].charge = None;
}

/// The charge's step: wind up, lock and aim, run; the hit, and where the run ends.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut ch) = f.brain.btrumpet[k].charge else {
        return;
    };
    let o = 1 - k;
    let t = f.t;
    let beat = f.rules.beat;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let (r_k, r_o) = (radius(f, k), radius(f, o));
    let lim = f.rules.a - r_k;
    // winding up and aiming, the whirl bats away an enemy that comes up against it
    let to = geom::sub(foe, me);
    let d = geom::norm(to);
    if ch.phase != Phase::Go && d < ORBIT + SHIELD_R + r_o - 0.1 && t - ch.t_bat > BAT_GAP && !f.balls[o].held {
        ch.t_bat = t;
        bat(f, k, &ch, unit(to));
    }
    match ch.phase {
        Phase::Wind => {
            if t - ch.t0 >= WIND * beat - 1e-9 {
                // the shields lock in front; it aims at where they stand
                ch.phase = Phase::Lock;
                ch.t0 = t;
                ch.u = unit(geom::sub(foe, me));
                let lock = LOCK * beat;
                let data = vec![fv(me[0]), fv(me[1]), fv(ch.u[0]), fv(ch.u[1]), fv(lock), iv(ch.theme)];
                f.ev("bs_lock", k as i64, data);
                let len = to_rope(me, ch.u, lim);
                let run = len / (SPEED * f.rules.v);
                let shape = Shape::Line {
                    p0: me,
                    u: ch.u,
                    len,
                    half: r_k + 0.15,
                };
                tells::publish(f, k, shape, t + lock + run);
            }
        }
        Phase::Lock => {
            // the wall keeps turning to face them until it goes
            ch.u = unit(geom::sub(foe, me));
            if t - ch.t0 >= LOCK * beat - 1e-9 {
                ch.phase = Phase::Go;
                ch.t0 = t;
                let v = f.rules.v;
                let b = &mut f.balls[k];
                b.v = geom::scale(ch.u, v);
                b.vmul = Some(SPEED);
                let data = vec![fv(me[0]), fv(me[1]), fv(ch.u[0]), fv(ch.u[1]), fv(SPEED), iv(ch.theme)];
                f.ev("bs_go", k as i64, data);
            }
        }
        Phase::Go => {
            let spd = f.rules.v * (1.0 + f.balls[k].boost) * SPEED;
            let held = f.balls[o].held;
            // it meets them with its wall of shields: its biggest hit, and they fly
            let ahead = d > 1e-6 && geom::dot(ch.u, geom::scale(to, 1.0 / d)) > 0.35;
            if d < r_k + r_o + spd * dt + 0.02 && ahead && !held {
                let at = geom::add(me, geom::scale(unit(to), r_k));
                let data = vec![fv(at[0]), fv(at[1]), fv(ch.u[0]), fv(ch.u[1]), iv(ch.theme)];
                f.ev("bs_hit", k as i64, data);
                let dmg = DMG * f.brain.btrumpet[k].dmg_x;
                if f.damage(k, o, dmg, "charge", at, 0) {
                    // the charge always sends them flying, so a rope they reach is a slam
                    f.brain.pacing.t_flown[o] = f64::NEG_INFINITY;
                    let away = geom::add(ch.u, geom::scale(unit(to), 0.5));
                    f.knock(o, away, KNOCK);
                }
                // it pulls up behind its shields
                f.balls[k].v = geom::scale(ch.u, -f.rules.v);
                stop(f, k, &ch, 0);
                return;
            }
            // the rope ahead
            let next = geom::add(me, geom::scale(ch.u, spd * dt * 1.5));
            if next[0].abs() > lim || next[1].abs() > lim {
                stop(f, k, &ch, 1);
                return;
            }
            if t - ch.t0 > GO_MAX {
                stop(f, k, &ch, 2);
                return;
            }
            // it turns a little after them while they are ahead
            if d > 1e-6 && geom::dot(ch.u, geom::scale(to, 1.0 / d)) > 0.2 {
                let off = geom::wrap(dmath::atan2(to[1], to[0]) - dmath::atan2(ch.u[1], ch.u[0]));
                let turn = clamp(off, -TRACK * dt, TRACK * dt);
                let (c, s) = (dmath::cos(turn), dmath::sin(turn));
                ch.u = [c * ch.u[0] - s * ch.u[1], s * ch.u[0] + c * ch.u[1]];
            }
            let v = f.rules.v;
            f.balls[k].v = geom::scale(ch.u, v);
        }
    }
    f.brain.btrumpet[k].charge = Some(ch);
}

/// While it winds up and aims: where it wants to go (`None`: no charge, or it is running). Winding up, it backs
/// away from them toward the ropes for a long run; aiming, it stands and faces them.
pub fn want_dir(s: &State, me: V2, foe: V2, lim: f64) -> Option<(V2, f64)> {
    let ch = s.charge.as_ref()?;
    match ch.phase {
        Phase::Wind => {
            let away = unit(geom::sub(me, foe));
            let raw = geom::add(foe, geom::scale(away, BACK));
            let spot = [clamp(raw[0], -lim, lim), clamp(raw[1], -lim, lim)];
            let to = geom::sub(spot, me);
            let gap = geom::norm(to);
            if gap > 0.1 {
                Some((unit(to), clamp(0.5 + gap, 0.5, 1.4)))
            } else {
                Some((unit(geom::sub(foe, me)), 0.1))
            }
        }
        Phase::Lock => Some((unit(geom::sub(foe, me)), 0.1)),
        Phase::Go => None,
    }
}

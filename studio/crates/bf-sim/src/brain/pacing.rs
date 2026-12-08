//! The pacing rules: what gives a fight its shape, the same for every fighter (the design's GP rules).
//!
//! - **Exchanges (GP1).** After a heavy hit the attacker backs off for [`REST_BEATS`] beats.
//! - **Heavy hits send them flying (GP2).** A knock of [`KNOCK_HEAVY`] or more is multiplied by [`KNOCK_X`], which
//!   also staggers its victim for longer ([`super::STAGGER`]).
//! - **Rope slams (GP3).** A fighter still flying fast from a heavy knock when it reaches a rope takes
//!   [`SLAM_DMG`] more and is thrown back toward the middle.
//! - **Follow-ups (GP4).** While its victim is flying, the attacker may go after it for one more strike.
//! - **The fight heats up (GP5).** Each level makes a fighter [`HEAT`] quicker and shortens its rests; under a
//!   quarter of its HP it never rests.
//! - **No dead air (GP6).** [`DEAD_AIR_BEATS`] beats without a hit: both fighters commit to a charge.
//! - **Specials get set up (GP7).** A special that lands near its fighter waits, at most [`SETUP_BEATS`] beats,
//!   until the enemy is in reach, and is announced when the wait starts (event `setup`).

use bf_core::event::Value;
use bf_core::roster::AbilityKind;

use super::{STAGGER, unit};
use crate::ball::Slot;
use crate::fight::Fight;
use crate::geom;

/// A knock of this strength or more is heavy.
pub const KNOCK_HEAVY: f64 = 0.8;
/// What a heavy knock is multiplied by.
pub const KNOCK_X: f64 = 2.0;
/// A hit that takes this share of full HP or more is heavy too, whatever its knock.
pub const HEAVY_HP: f64 = 0.04;
/// Beats an attacker backs off after a heavy hit, by its level.
pub const REST_BEATS: [f64; 3] = [2.0, 1.5, 1.0];
/// How much quicker each level makes a fighter.
pub const HEAT: f64 = 0.12;
/// The share of full HP under which a fighter never backs off.
pub const DESPERATE: f64 = 0.25;
/// What a rope slam takes, in HP before the fight's damage scales.
pub const SLAM_DMG: f64 = 3.0;
/// The knockback boost a fighter must still have at the rope for a slam.
pub const SLAM_BOOST: f64 = 1.6;
/// The least time between two slams of one fighter, in seconds.
pub const SLAM_GAP: f64 = 0.9;
/// Beats without a hit before both fighters commit to a charge.
pub const DEAD_AIR_BEATS: f64 = 8.0;
/// The longest a special waits for its set-up, in beats.
pub const SETUP_BEATS: f64 = 8.0;
/// How near the enemy must be for a special that lands near its fighter.
pub const SETUP_REACH: f64 = 2.0;
/// Two hits less than this apart, in seconds, are one strike.
const ONE_STRIKE: f64 = 0.05;

/// A special that is waiting for its set-up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup {
    /// Its slot.
    pub slot: Slot,
    /// When it must fire at the latest.
    pub deadline: f64,
}

/// The pacing rules' state.
#[derive(Clone, Debug)]
pub struct Pacing {
    /// When each fighter's heavy hit landed that its exchange counts from.
    pub t_heavy: [f64; 2],
    /// Until when each fighter rests.
    pub rest_until: [f64; 2],
    /// Whether each fighter has had its follow-up in this exchange.
    pub followed: [bool; 2],
    /// When the last hit landed.
    pub t_last_hit: Option<f64>,
    /// When each fighter was last slammed.
    pub t_slam: [f64; 2],
    /// Whether a heavy knock has made each fighter's next rope a slam.
    pub slam_armed: [bool; 2],
    /// Each fighter's special that waits for its set-up.
    pub setup: [Option<Setup>; 2],
}

impl Pacing {
    /// Nothing has happened yet.
    pub fn new() -> Pacing {
        Pacing {
            t_heavy: [f64::NEG_INFINITY; 2],
            rest_until: [f64::NEG_INFINITY; 2],
            followed: [false; 2],
            t_last_hit: None,
            t_slam: [f64::NEG_INFINITY; 2],
            slam_armed: [false; 2],
            setup: [None; 2],
        }
    }
}

impl Default for Pacing {
    fn default() -> Pacing {
        Pacing::new()
    }
}

/// A heavy hit by `att` lands: its exchange starts, or, when one is resting, this was its follow-up.
fn heavy(f: &mut Fight, att: usize) {
    let t = f.t;
    let level = f.balls[att].level.clamp(1, 3) as usize;
    let rest = REST_BEATS[level - 1] * f.rules.beat;
    let p = &mut f.brain.pacing;
    if t - p.t_heavy[att] <= ONE_STRIKE {
        return;
    }
    p.followed[att] = t < p.rest_until[att];
    p.t_heavy[att] = t;
    p.rest_until[att] = t + rest;
}

/// [`Fight::knock`] asks what knock to give `vic` for a knock of strength `k`. A heavy one is multiplied (GP2),
/// starts the other fighter's exchange (GP1) and arms a rope slam (GP3).
pub fn on_knock(f: &mut Fight, vic: usize, k: f64) -> f64 {
    if !f.brain.on || k < KNOCK_HEAVY {
        return k;
    }
    heavy(f, 1 - vic);
    f.brain.pacing.slam_armed[vic] = true;
    k * KNOCK_X
}

/// [`Fight::damage`] tells of a landed hit of `d` HP by `att`, of kind `kind`.
pub fn on_hit(f: &mut Fight, att: usize, d: f64, kind: &str) {
    if !f.brain.on {
        return;
    }
    let t = f.t;
    f.brain.pacing.t_last_hit = Some(t);
    if kind == "slam" {
        return;
    }
    if d >= HEAVY_HP * f.rules.hp {
        heavy(f, att);
    } else {
        let p = &mut f.brain.pacing;
        if t < p.rest_until[att] && t - p.t_heavy[att] > ONE_STRIKE {
            // a lighter hit while its exchange rests: that was the follow-up
            p.followed[att] = true;
        }
    }
}

/// A flying ball `k` bounces off a rope with knockback boost `boost`: the rope slam (GP3). The slam is a hit of
/// kind `slam` by the other fighter (through [`Fight::damage`], so a shield blocks it and it can knock out), event
/// `slam` (the victim, where), and the victim is thrown back toward the middle of the ring.
pub fn on_rope(f: &mut Fight, k: usize, boost: f64) {
    if !f.brain.on {
        return;
    }
    let t = f.t;
    let p = &mut f.brain.pacing;
    if !p.slam_armed[k] || boost < SLAM_BOOST || t - p.t_slam[k] < SLAM_GAP {
        return;
    }
    p.slam_armed[k] = false;
    p.t_slam[k] = t;
    let at = f.balls[k].p;
    if f.damage(1 - k, k, SLAM_DMG, "slam", at, 0) {
        f.ev("slam", k as i64, vec![Value::Float(at[0]), Value::Float(at[1])]);
        let speed = geom::norm(f.balls[k].v);
        let back = unit(geom::scale(at, -1.0));
        if geom::norm(back) > 0.5 {
            f.balls[k].v = geom::scale(back, speed);
        }
    }
}

/// Whether fighter `k` may go in to attack (GP1, GP4, GP5): not while its exchange rests, unless its victim is
/// still flying and it has not had its follow-up, or it is under a quarter of its HP.
pub fn may_engage(f: &Fight, k: usize) -> bool {
    let p = &f.brain.pacing;
    if f.t >= p.rest_until[k] || f.balls[k].hp < DESPERATE * f.rules.hp {
        return true;
    }
    may_follow(f, k)
}

/// Whether fighter `k` may sprint after its flying victim now (GP4).
pub fn may_follow(f: &Fight, k: usize) -> bool {
    let p = &f.brain.pacing;
    f.t < p.rest_until[k] && !p.followed[k] && f.balls[1 - k].boost > STAGGER
}

/// Fighter `k`'s pace multiplier (GP5): [`HEAT`] more for each level above the first.
pub fn heat(f: &Fight, k: usize) -> f64 {
    1.0 + HEAT * (f.balls[k].level - 1) as f64
}

/// Whether [`DEAD_AIR_BEATS`] beats have passed without a hit (GP6). The count starts again when this says yes.
pub fn dead_air(f: &mut Fight) -> bool {
    let since = f.brain.pacing.t_last_hit.unwrap_or(f.rules.t_fight);
    if f.t - since < DEAD_AIR_BEATS * f.rules.beat {
        return false;
    }
    f.brain.pacing.t_last_hit = Some(f.t);
    true
}

/// Whether an ability of this kind lands near its fighter, so that its brain sets it up (GP7).
fn lands_near(kind: &AbilityKind) -> bool {
    matches!(
        kind,
        AbilityKind::Shockwave
            | AbilityKind::Slam
            | AbilityKind::Smash
            | AbilityKind::Stampede
            | AbilityKind::Stun
            | AbilityKind::Clamp
            | AbilityKind::Snap
            | AbilityKind::Lash
            | AbilityKind::Flick
            | AbilityKind::Whip
            | AbilityKind::Sweep
    )
}

/// [`Fight::abilities_step`] asks, on a beat, whether fighter `k`'s special in `slot`, which is due, must still
/// wait for its set-up (GP7). Only a steering fighter's special that lands near it waits: until the enemy is
/// within [`SETUP_REACH`], or [`SETUP_BEATS`] beats have passed. The wait is announced once (event `setup`: the
/// special's name and the longest wait in seconds).
pub fn holds_special(f: &mut Fight, k: usize, slot: Slot) -> bool {
    if !f.brain.on || !f.brain.minds[k].row.plan.steers() {
        return false;
    }
    let ab = slot.of(f.balls[k].cfg);
    if !lands_near(&ab.kind) {
        return false;
    }
    let t = f.t;
    let dist = geom::norm(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    match f.brain.pacing.setup[k] {
        Some(s) if s.slot == slot => {
            if dist <= SETUP_REACH || t >= s.deadline - 1e-6 {
                f.brain.pacing.setup[k] = None;
                false
            } else {
                true
            }
        }
        _ => {
            if dist <= SETUP_REACH {
                return false;
            }
            let wait = SETUP_BEATS * f.rules.beat;
            f.brain.pacing.setup[k] = Some(Setup {
                slot,
                deadline: t + wait,
            });
            let name = ab.name.clone();
            f.ev("setup", k as i64, vec![Value::Str(name), Value::Float(wait)]);
            true
        }
    }
}

//! ROYAL FLUSH, the plumber's last resort (once, below a quarter of its health; form 1's FIVE AND A HALF METRES): the
//! chain with the sign DO NOT PULL that has hung there since the fight began. It jumps up to it (beat 0) and pulls: nothing
//! (1). It pulls again: CLACK (3). The ring is a toilet (4): seat, cistern, roll. The enemy goes round in its water, three
//! laps, faster and nearer the middle (5 to 11), GLUG. Only the duck is left, turning. The plumber leans over the hole; a
//! shadow grows round it; it steps aside; and the enemy comes down from the top of the video (13). Every leak in the
//! ring has run into the bowl, and each has made it worse.
//!
//! While it goes round the enemy keeps its own attacks.
//!
//! Events (all of fighter `k`): `cfc_start` (x, y); `cfc_pull` (0 nothing, 1 CLACK); `cfc_seat` (how many leaks ran in,
//! 1 with the enemy in it); `cfc_wait` (the seat's new time); `cfc_lap` (which); `cfc_glug` (when it comes down);
//! `cfc_shade` (x, y); `cfc_splash` (x, y, 1 on the enemy); `cfc_duck`; `cfc_end`.
//!
//! Hits: `swirl`, `splash`.

use super::{
    Does, HURRY, Is, NEAR, STROLL, aloft, ang, between, carry, clamp, dirv, dist, done, from_screen, fv, go, hindered,
    iv, jaws, leaks, now, point, rolled, seize, smooth, takeable, throw, when,
};
use crate::brain::{contralto, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Where the chain hangs, across and down the screen.
pub const CHAIN: [f64; 2] = [0.0, -3.3];
/// The beats: up on the chain, the first pull, the second, the seat, the laps, GLUG, it leans over the hole, it steps
/// aside, the SPLASH, the enemy is up again, the duck, the end.
const UP: f64 = 0.8;
const PULL: f64 = 1.0;
const CLACK: f64 = 3.0;
const SEAT: f64 = 4.0;
const LAPS: f64 = 5.0;
const LAP: f64 = 2.0;
const GLUG: f64 = LAPS + 3.0 * LAP;
const LEAN: f64 = 11.6;
const ASIDE: f64 = 12.6;
const SPLASH: f64 = 13.0;
const RISE: f64 = 14.0;
const DUCK: f64 = 15.0;
const LONG: f64 = 16.0;
/// The seat waits this many beats at the most for an enemy that something else has.
const WAITS: i64 = 6;
/// How far from the middle the enemy goes round, at the start of each lap and at the end.
const RADII: [f64; 4] = [2.15, 1.55, 0.95, 0.25];
/// How high the enemy falls from, and how long that takes (beats).
pub const HIGH: f64 = 11.0;
const FALL: f64 = 0.55;

const DMG_SWIRL: f64 = 0.8 * super::TUNE;
const DMG_SPLASH: f64 = 6.5 * super::TUNE;
const DMG_LEAK: f64 = 1.5 * super::TUNE;

/// One under way.
#[derive(Clone, Debug)]
pub(super) struct Flush {
    x0: f64,
    /// How far it has got (the beats above that are over).
    done: usize,
    waited: i64,
    leaks: usize,
    /// The enemy is in the bowl; where it was taken, and at what angle round the middle.
    has: bool,
    from: V2,
    th: f64,
    way: f64,
    laps: i64,
    /// Where the plumber jumped from.
    foot: V2,
}

/// It begins, on a bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let x0 = now(f, k).round();
    let foot = f.balls[k].p;
    f.brain.cfagott[k].flush = Some(Flush {
        x0,
        done: 0,
        waited: 0,
        leaks: 0,
        has: false,
        from: [0.0; 2],
        th: 0.0,
        way: 1.0,
        laps: 0,
        foot,
    });
    f.ev("cfc_start", k as i64, vec![fv(foot[0]), fv(foot[1])]);
}

/// The way round: how far (in turns) and how far from the middle on beat `s`.
fn swirl(s: f64) -> (f64, f64) {
    let u = clamp((s - LAPS) / LAP, 0.0, 3.0);
    // slow at first, faster and faster
    let turns = u * (0.7 + 0.1 * u);
    let i = (u as usize).min(2);
    let r = RADII[i] + (RADII[i + 1] - RADII[i]) * smooth(u - i as f64);
    (turns, r)
}

/// The fighter's step while it lasts.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut b) = f.brain.cfagott[k].flush.take() else {
        return;
    };
    let s = now(f, k) - b.x0;
    enemy(f, k, &mut b, s, dt);
    plumber(f, k, &b, s, dt);
    let s = now(f, k) - b.x0;
    marks(f, k, &mut b, s);
    let (over, x) = (s >= LONG - 1e-6, b.x0 + LONG);
    f.brain.cfagott[k].flush = Some(b);
    if over {
        f.brain.cfagott[k].flush = None;
        f.ev("cfc_end", k as i64, vec![]);
        done(f, k, x.round() as i64);
    }
}

/// What happens once each, on its beat.
fn marks(f: &mut Fight, k: usize, b: &mut Flush, s: f64) {
    let o = 1 - k;
    const ON: [f64; 7] = [PULL, CLACK, SEAT, GLUG, ASIDE - 0.3, SPLASH, DUCK];
    while b.done < ON.len() && s >= ON[b.done] - 1e-6 {
        match b.done {
            0 => f.ev("cfc_pull", k as i64, vec![iv(0)]),
            1 => f.ev("cfc_pull", k as i64, vec![iv(1)]),
            2 => {
                // (a CONTRA-ALTO CLARINET that sits on its chain waits for this fighter to run, up here on its own)
                let free = (takeable(f, o) || contralto::sits(f, o)) && !aloft(f, k);
                if !free && b.waited < WAITS {
                    // something else has it: the seat hangs there a beat longer
                    b.waited += 1;
                    b.x0 += 1.0;
                    let t = when(f, k, b.x0 + SEAT);
                    f.ev("cfc_wait", k as i64, vec![fv(t)]);
                    return;
                }
                b.leaks = leaks::drain(f, k);
                b.has = free;
                let p = f.balls[o].p;
                b.from = p;
                b.th = ang(p);
                // the way it is going already
                let v = f.balls[o].v;
                b.way = if p[0] * v[1] - p[1] * v[0] >= 0.0 { 1.0 } else { -1.0 };
                if free {
                    seize(f, o);
                    let st = &mut f.brain.cfagott[k];
                    st.foe_is = Is::Circles;
                    st.flight = None;
                }
                f.ev(
                    "cfc_seat",
                    k as i64,
                    vec![iv(b.leaks as i64), iv(i64::from(free)), fv(b.way)],
                );
            }
            3 => {
                let t = when(f, k, b.x0 + SPLASH);
                if b.has {
                    f.brain.cfagott[k].foe_is = Is::Gone;
                }
                f.ev("cfc_glug", k as i64, vec![fv(t), iv(i64::from(b.has))]);
            }
            4 => {
                let p = if b.has { [0.0; 2] } else { f.balls[o].p };
                b.from = p;
                f.ev("cfc_shade", k as i64, vec![fv(p[0]), fv(p[1])]);
            }
            5 => {
                // what went down comes down: the enemy, or, if it never went, all the water on its head
                let p = b.from;
                let dmg = DMG_SPLASH + DMG_LEAK * b.leaks as f64;
                let dmg = rolled(f, dmg);
                let on = b.has || dist(f.balls[o].p, p) < 1.3;
                if on {
                    f.damage(k, o, dmg, "splash", p, b.leaks as i64);
                    if b.has {
                        f.balls[o].boost = 0.0;
                    }
                }
                f.ev(
                    "cfc_splash",
                    k as i64,
                    vec![fv(p[0]), fv(p[1]), iv(i64::from(on)), iv(i64::from(b.has))],
                );
            }
            _ => f.ev("cfc_duck", k as i64, vec![]),
        }
        b.done += 1;
    }
}

/// Where the enemy is.
fn enemy(f: &mut Fight, k: usize, b: &mut Flush, s: f64, dt: f64) {
    let o = 1 - k;
    if !b.has {
        return;
    }
    if !f.balls[o].held || f.balls[o].grabbed || f.balls[o].smashed > 0.0 {
        b.has = false;
        f.brain.cfagott[k].foe_is = Is::Free;
        f.brain.cfagott[k].foe_up = 0.0;
        return;
    }
    if s < GLUG {
        let (turns, r) = swirl(s);
        let a = b.th + b.way * turns * std::f64::consts::TAU;
        let p = geom::scale(dirv(a), r);
        // the water takes it from where it stood
        let p = between(b.from, p, smooth((s - SEAT) / 1.3));
        carry(f, o, p, false);
        f.balls[o].boost = 0.0;
        f.brain.cfagott[k].foe_is = Is::Circles;
        f.brain.cfagott[k].foe_turn += dt / f.rules.beat * b.way * (1.5 + 3.0 * clamp((s - LAPS) / 6.0, 0.0, 1.0));
        let lap = ((s - LAPS) / LAP).floor() as i64;
        if lap >= b.laps && s >= LAPS {
            b.laps = lap + 1;
            f.ev("cfc_lap", k as i64, vec![iv(lap)]);
            f.damage(k, o, DMG_SWIRL, "swirl", p, lap);
            carry(f, o, p, false);
        }
        return;
    }
    if s < SPLASH {
        carry(f, o, [0.0; 2], true);
        let st = &mut f.brain.cfagott[k];
        st.foe_is = if s < SPLASH - FALL { Is::Gone } else { Is::Falls };
        let u = clamp((s - (SPLASH - FALL)) / FALL, 0.0, 1.0);
        st.foe_up = HIGH * (1.0 - u * u);
        return;
    }
    f.brain.cfagott[k].foe_up = 0.0;
    if s < RISE {
        // flat on the floor
        carry(f, o, [0.0; 2], true);
        f.brain.cfagott[k].foe_is = Is::Falls;
        return;
    }
    b.has = false;
    f.brain.cfagott[k].foe_is = Is::Free;
    let away = unit(geom::scale(f.balls[k].p, -1.0));
    throw(f, k, away, 1.2 * f.rules.v, 0.0, 0.4, 0.6, -1, false);
}

/// Where the plumber is, and what it does: it keeps its own feet on their spots.
fn plumber(f: &mut Fight, k: usize, b: &Flush, s: f64, dt: f64) {
    if super::snatched(f, k) {
        return;
    }
    let chain = super::inside(f, from_screen(CHAIN[0], CHAIN[1]), radius(f, k) + 0.02);
    let down = from_screen(0.0, 1.0);
    if s < SEAT + 0.6 {
        // up on the chain it hangs, and goes down with it at the pulls
        let u = clamp(s / UP, 0.0, 1.0);
        let pull = |x: f64, deep: f64| deep * smooth((s - x + 0.12) / 0.12) * (1.0 - smooth((s - x - 0.35) / 0.5));
        f.balls[k].air = true;
        f.balls[k].boost = 0.0;
        f.balls[k].p = between(b.foot, chain, smooth(u));
        let st = &mut f.brain.cfagott[k];
        let high = 1.5;
        st.up = (1.6 * 4.0 * u * (1.0 - u) + high * u - pull(PULL, 0.7) - pull(CLACK, 1.1)).max(0.0);
        let off = clamp((s - SEAT) / 0.6, 0.0, 1.0);
        st.up *= 1.0 - off * off;
        st.does = if u < 1.0 { Does::Leaps } else { Does::Hangs };
        st.th = std::f64::consts::FRAC_PI_4;
        return;
    }
    f.balls[k].air = false;
    f.brain.cfagott[k].up = 0.0;
    if hindered(f, k) {
        return;
    }
    let foe = f.balls[1 - k].p;
    let hole = if b.has || s < ASIDE { [0.0; 2] } else { b.from };
    let rim = geom::scale(down, -1.25);
    if s < GLUG - 0.4 {
        // it watches from the edge, out of the water's way
        go(f, k, geom::scale(down, -3.1), HURRY, dt);
        f.brain.cfagott[k].does = Does::Peers;
        let q = geom::sub(foe, f.balls[k].p);
        point(f, k, ang(q), 6.0, dt);
    } else if s < ASIDE {
        let left = go(f, k, rim, 3.4, dt);
        f.brain.cfagott[k].does = if s >= LEAN || left < 0.2 {
            Does::Leans
        } else {
            Does::Walks
        };
        let me = f.balls[k].p;
        point(f, k, ang(geom::sub(hole, me)), 8.0, dt);
    } else if s < RISE {
        let side = from_screen(1.9, -1.0);
        go(f, k, side, 5.0, dt);
        f.brain.cfagott[k].does = Does::Shrugs;
        let me = f.balls[k].p;
        point(f, k, ang(geom::sub(hole, me)), 8.0, dt);
    } else {
        f.brain.cfagott[k].does = Does::Walks;
        let me = f.balls[k].p;
        go(f, k, between(me, foe, 0.2), STROLL * 0.6, dt);
    }
    jaws(f, k, 0.5, NEAR, dt);
}

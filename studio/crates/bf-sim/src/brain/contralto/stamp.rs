//! Its level 2 special, TAKE A NUMBER: a paper ticket, No. 2, slaps onto the enemy, and a rubber stamp bigger than a
//! ball hangs over it, its shadow following it about. On beat 2 it comes down: **No. 1**. On beat 4: **No. 3**. On beat 6:
//! **DENIED**. The shadow stops ([`LOCK`]) before each blow, so an enemy that reads it can run out from under it; one
//! that was hit is dazed, and the next blow finds it. Whoever is under it is hammered flat, for a beat after DENIED;
//! then it pops up and rolls away, and the next attack it tries is refused ([`REFUSED`]).
//!
//! Events: `cs_start` (when, the beat); `cs_lock` (which, x, y); `cs_stamp` (which, x, y, 1 if it hit); `cs_refuse`
//! (x, y); `cs_end`. Hits: `stamp` (No. 1 and No. 3), `denied`.

use bf_core::event::Value;

use super::{D2, State, TUNE, U2, bv, clamp, driven, fv, inside, iv, lost, unit};
use crate::brain::Want;
use crate::brain::blocks::View;
use crate::brain::tells::{self, Shape};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from the start to each blow, and to the end.
pub const AT: [f64; 3] = [2.0, 4.0, 6.0];
pub const END: f64 = 8.0;
/// Seconds before a blow that the shadow stops; for a dazed enemy.
const LOCK: f64 = 0.34;
const LOCK_DAZED: f64 = 0.2;
/// The stamp's half sizes on the floor: how far off its middle an enemy is still under it (across, toward the camera).
pub const HALF_U: f64 = 1.05;
pub const HALF_D: f64 = 0.85;
/// Damage, and the beats each blow leaves the enemy flat.
const DMG: [f64; 3] = [3.0, 3.0, 11.0];
pub const FLAT: [f64; 3] = [0.75, 0.75, 1.0];
/// Beats after DENIED that the refused attack drops out.
pub const REFUSED: f64 = 2.0;
/// Where the fighter stands meanwhile: this far beside the stamp, and a little nearer to the camera, so that the block
/// never hides it.
const BESIDE: f64 = 2.35;
const NEARER: f64 = 0.45;

/// A TAKE A NUMBER under way.
#[derive(Clone, Debug)]
pub struct Stamp {
    t0: f64,
    /// Where each blow comes down, once its shadow has stopped.
    lock: [Option<V2>; 3],
    done: usize,
    /// Which blows hit.
    hit: [bool; 3],
    refused: bool,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    f.brain.contralto[k].stamp = Some(Stamp {
        t0: t,
        lock: [None; 3],
        done: 0,
        hit: [false; 3],
        refused: false,
    });
    f.ev("cs_start", k as i64, vec![fv(t), fv(beat)]);
}

/// Its footwork: beside the stamp, on its own side of the enemy, or on the one with more room.
pub(super) fn want(s: &State, v: &View) -> Option<Want> {
    s.stamp.as_ref()?;
    let (foe, me) = (geom::dot(v.foe, U2), geom::dot(v.me, U2));
    let side = if foe.abs() > 0.8 { -foe } else { me - foe };
    let off = geom::add(geom::scale(U2, BESIDE.copysign(side)), geom::scale(D2, NEARER));
    let to = geom::sub(inside(geom::add(v.foe, off), v.lim), v.me);
    let gap = geom::norm(to);
    Some(Want {
        dir: if gap > 0.05 { unit(to) } else { v.tg },
        pace: clamp(gap / 0.6, 0.15, 1.3),
        turn: 720.0,
        accel: 12.0,
        ropes: true,
    })
}

/// Whether a ball at `p` is under a stamp that comes down at `c`.
pub fn under(p: V2, c: V2) -> bool {
    let q = geom::sub(p, c);
    geom::dot(q, U2).abs() < HALF_U && geom::dot(q, D2).abs() < HALF_D
}

/// Its step: the shadow stops, the blows on their beats, the refused attack, the end.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut s) = f.brain.contralto[k].stamp.take() else {
        return;
    };
    if f.winner.is_some() || lost(f, k) {
        f.ev("cs_end", k as i64, Vec::<Value>::new());
        if s.done == 0 {
            super::put_off(f, k, super::Special::Stamp);
        }
        return;
    }
    let i = s.done;
    if i < AT.len() {
        let tb = s.t0 + AT[i] * beat;
        let dazed = i > 0 && s.hit[i - 1];
        let lock = if dazed { LOCK_DAZED } else { LOCK };
        if s.lock[i].is_none() && t + 1e-9 >= tb - lock {
            let b = &f.balls[o];
            // a moment ahead of it, so one that runs straight on is caught
            let moving = b.stun <= 0.0 && !b.held && !b.hopper && !b.walker;
            let ahead = if moving {
                geom::scale(b.v, 0.45 * lock)
            } else {
                [0.0, 0.0]
            };
            let c = inside(geom::add(b.p, ahead), f.rules.a - radius(f, o) + 0.1);
            s.lock[i] = Some(c);
            tells::publish(f, k, Shape::Circle { c, r: 0.95 }, tb);
            f.ev("cs_lock", k as i64, vec![iv(i as i64), fv(c[0]), fv(c[1])]);
        }
        if t + 1e-9 >= tb
            && let Some(c) = s.lock[i]
        {
            s.done += 1;
            let p = f.balls[o].p;
            let reach = under(p, c) && !driven(f, o) && !f.balls[o].held;
            let hit = reach && f.damage(k, o, DMG[i] * TUNE, if i == 2 { "denied" } else { "stamp" }, p, 0);
            if hit {
                let b = &mut f.balls[o];
                b.stun = b.stun.max(FLAT[i] * beat);
                if i == 2 {
                    b.muffle = b.muffle.max((REFUSED + 0.1) * beat);
                }
            }
            s.hit[i] = hit;
            f.ev("cs_stamp", k as i64, vec![iv(i as i64), fv(c[0]), fv(c[1]), bv(hit)]);
        }
    }
    if s.hit[2] && !s.refused && t + 1e-9 >= s.t0 + (AT[2] + REFUSED) * beat - 1e-6 {
        s.refused = true;
        let p = f.balls[o].p;
        f.ev("cs_refuse", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if t + 1e-9 >= s.t0 + END * beat {
        f.ev("cs_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.contralto[k].stamp = Some(s);
}

//! TAKE A BOW, the Cello's level 3 special. It throws its bow up out of the picture, and tips over, a bow. The whole crowd
//! bows, and stays down. The enemy does not. The bow comes back wider than the ring and sweeps across it, down-bow and
//! up-bow, and rolls the enemy into the corners like dough, until it has learned ([`Bow::n`] strokes, by its dice): then
//! it bows too, and the bow passes over its head. It stands up again, proud. Nobody else does. The bow comes back.
//!
//! An enemy that cannot be held when the first stroke comes is not hit; the Cello stands up to see why, and that is what
//! the way back is for.
//!
//! The bow lies up and down the picture and moves across it: [`bar`].
//!
//! Events: `ceb_start` (when, how many strokes it takes, from which side the first comes: -1 the left, 1 the right);
//! `ceb_call` (which call to bow); `ceb_touch` (which stroke, x, y); `ceb_rope` (which stroke, x, y); `ceb_over` (the enemy
//! bows, x, y); `ceb_proud` (it stands up, x, y); `ceb_whack` (on whom: 0 the enemy, 1 the Cello, x, y, to x, y, when);
//! `ceb_end`. Hits: `bow`, `bow_rope`, `whack`, `whack_rope`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{D2, Foe, U2, carry_me, clamp, fv, iv, over, release, set_down, smooth, take_whole};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beat of the bar it starts on.
pub const STARTS: [i64; 1] = [0];
/// Beats from the start: the first call to bow, the first stroke comes in.
pub const CALL: f64 = 2.0;
pub const STROKE: f64 = 3.0;
/// Where a stroke starts and ends, across the picture (ring units, for one that goes right).
pub const FROM: f64 = -5.2;
pub const TO: f64 = 2.75;
/// Half the bow's thickness and a ball's radius: how far in front of its middle the enemy rolls.
pub const FRONT: f64 = 0.62;
/// Beats the enemy flies after the last blow.
const FLIGHT: f64 = 0.6;

const DMG_TOUCH: f64 = 1.0;
const DMG_ROPE: f64 = 3.5;
/// The last blow, by the strokes before it: the longer the lesson, the softer.
const DMG_WHACK: [f64; 3] = [11.0, 9.0, 7.0];
const DMG_LAST: f64 = 2.5;

/// One under way.
#[derive(Clone, Debug)]
pub struct Bow {
    t0: f64,
    /// Strokes until the enemy has learned to bow.
    n: i64,
    /// Which way the first stroke goes: 1 to the right.
    dir: f64,
    me: V2,
    done: i64,
    /// Which stroke has the enemy, where it is across and along the picture.
    touched: i64,
    at: V2,
    /// The enemy slipped the first stroke: the lesson is the Cello's.
    slipped: bool,
    whacked: Option<(V2, V2, f64)>,
}

/// Which way stroke `i` goes.
fn way(b: &Bow, i: i64) -> f64 {
    if i % 2 == 0 { b.dir } else { -b.dir }
}

/// Where the bow is across the picture `u` of the way through a stroke that goes `dir`.
pub fn bar(dir: f64, u: f64) -> f64 {
    dir * (FROM + (TO - FROM) * u)
}

/// The ring's place `s` across the picture and `d` down it, inside the ropes.
fn place(lim: f64, s: f64, d: f64) -> V2 {
    let corner = lim * std::f64::consts::SQRT_2;
    let s = clamp(s, -corner, corner);
    let room = corner - s.abs();
    let d = clamp(d, -room, room);
    geom::add(geom::scale(U2, s), geom::scale(D2, d))
}

/// Starts it: the first stroke comes from the side the enemy is further from, so that it has some way to roll.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = super::on_beat(f, k);
    let foe = f.balls[1 - k].p;
    let roll = f.rng.uniform(0.0, 1.0);
    let n = if roll < 0.25 {
        1
    } else if roll < 0.8 {
        2
    } else {
        3
    };
    let dir = if geom::dot(foe, U2) > 0.6 { -1.0 } else { 1.0 };
    f.brain.cello[k].bow = Some(Bow {
        t0,
        n,
        dir,
        me: f.balls[k].p,
        done: 0,
        touched: -1,
        at: [0.0; 2],
        slipped: false,
        whacked: None,
    });
    f.ev("ceb_start", k as i64, vec![fv(t0), iv(n), fv(-dir)]);
}

fn end(f: &mut Fight, k: usize, way: V2, boost: f64) {
    release(f, k, way, boost);
    set_down(f, k);
    f.brain.cello[k].bow = None;
    over(f, k, 0.9);
    f.ev("ceb_end", k as i64, Vec::<Value>::new());
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut b) = f.brain.cello[k].bow.clone() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let s = (t - b.t0) / beat;
    let lim = f.rules.a - radius(f, o);
    let has = f.brain.cello[k].foe.is_some();
    if super::lost(f, k) || (has && super::gripped(f, o)) {
        end(f, k, geom::scale(f.balls[o].p, -1.0), 0.0);
        return;
    }
    // the last call is the one the enemy obeys; the blow comes three beats after it
    let strokes = if b.slipped { 1 } else { b.n };
    let obeys = STROKE + 2.0 * strokes as f64;
    let whack = obeys + 2.0;
    // it hops to the near corner, clear of the roll, and tips over
    let corner = place(f.rules.a - radius(f, k), 0.0, 9.0);
    let q = smooth(s / 1.5);
    f.brain.cello[k].me_z = if s < 1.5 {
        0.8 * dmath::sin(PI * clamp(s / 1.5, 0.0, 1.0))
    } else {
        0.0
    };
    f.brain.cello[k].open = 0.0;
    f.brain.cello[k].arrow.0 = 0;
    if b.whacked.is_none_or(|_| !b.slipped) {
        carry_me(f, k, super::lerp(b.me, corner, q));
    }
    // the calls
    let calls = [CALL, CALL + 2.0, CALL + 4.0, CALL + 6.0];
    while (b.done as usize) < calls.len() && b.done <= strokes && s + 1e-9 >= calls[b.done as usize] {
        f.ev("ceb_call", k as i64, vec![iv(b.done)]);
        b.done += 1;
    }
    // the strokes
    let i = ((s - STROKE) / 2.0).floor() as i64;
    let u = (s - STROKE - 2.0 * i.max(0) as f64).max(0.0);
    if s >= STROKE && i < strokes && !b.slipped {
        let dir = way(&b, i);
        let x = bar(dir, u.min(1.0));
        if b.touched < i {
            let foe = f.balls[o].p;
            let (fs, fd) = (geom::dot(foe, U2), geom::dot(foe, D2));
            if (x - fs) * dir + FRONT >= 0.0 && u <= 1.0 {
                if super::free(f, k) {
                    super::hands_off(f, o);
                    f.balls[o].boost = 0.0;
                    b.touched = i;
                    b.at = [fs, fd];
                    take_whole(f, k, foe);
                    f.ev("ceb_touch", k as i64, vec![iv(i), fv(foe[0]), fv(foe[1])]);
                    super::blow(f, k, DMG_TOUCH, "bow", foe, true);
                } else {
                    b.slipped = true;
                }
            }
        }
        if b.touched == i {
            let to = if u < 1.0 { x + FRONT * dir } else { dir * 9.0 };
            let sx = if (to - b.at[0]) * dir > 0.0 { to } else { b.at[0] };
            // rolled along, it works its way to the middle of the bow
            let d = b.at[1] * (1.0 - 0.8 * smooth(u));
            let p = place(lim, sx, d);
            f.brain.cello[k].foe_does = Foe::Flat;
            f.brain.cello[k].foe_z = 0.0;
            take_whole(f, k, p);
            b.at = [geom::dot(p, U2), geom::dot(p, D2)];
            if u >= 1.0 && b.touched >= 0 && !marked(f, k, b.t0 + (STROKE + 1.0 + 2.0 * i as f64) * beat) {
                f.ev("ceb_rope", k as i64, vec![iv(i), fv(p[0]), fv(p[1])]);
                super::blow(f, k, DMG_ROPE, "bow_rope", p, true);
            }
        }
    }
    if b.slipped {
        slipped(f, k, &mut b, s, whack);
        return;
    }
    if s >= obeys - 1.0 && b.touched >= 0 && b.whacked.is_none() {
        // it rolls out of the corner, bows as the bow passes over it, and stands up
        let last = way(&b, strokes - 1);
        let from = last * lim * std::f64::consts::SQRT_2;
        let to = last * 0.7;
        let out = smooth(clamp((s - obeys + 0.9) / 0.8, 0.0, 1.0));
        let p = place(lim, from + (to - from) * out, 0.0);
        let does = if s < obeys - 0.1 {
            Foe::Flat
        } else if s < obeys + 1.0 {
            Foe::Bows
        } else {
            Foe::Proud
        };
        let was = f.brain.cello[k].foe_does;
        if was != does && does == Foe::Bows {
            f.ev("ceb_over", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        if was != does && does == Foe::Proud {
            f.ev("ceb_proud", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        f.brain.cello[k].foe_does = does;
        take_whole(f, k, p);
        if s + 1e-9 >= whack {
            // the way back: the bow has passed over it, so it comes from the other side
            let dir = way(&b, strokes + 1);
            let to = place(lim, dir * 9.0, 0.0);
            let t1 = b.t0 + (whack + FLIGHT) * beat;
            b.whacked = Some((p, to, t1));
            f.ev(
                "ceb_whack",
                k as i64,
                vec![iv(0), fv(p[0]), fv(p[1]), fv(to[0]), fv(to[1]), fv(t1)],
            );
            let dmg = DMG_WHACK[(strokes.clamp(1, 3) - 1) as usize] * super::sway(f, 0.25);
            super::blow(f, k, dmg, "whack", p, false);
        }
    } else if let Some((from, to, t1)) = b.whacked {
        let t0 = b.t0 + whack * beat;
        let q = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
        f.brain.cello[k].foe_does = Foe::Thrown;
        f.brain.cello[k].foe_z = 0.5 * dmath::sin(PI * q);
        take_whole(f, k, super::lerp(from, to, q * (1.3 - 0.3 * q)));
        if q >= 1.0 {
            super::blow(f, k, DMG_LAST, "whack_rope", to, false);
            f.ev("ceb_rope", k as i64, vec![iv(9), fv(to[0]), fv(to[1])]);
            f.brain.cello[k].bow = Some(b);
            end(f, k, geom::scale(to, -1.0), 0.5);
            return;
        }
    }
    f.brain.cello[k].bow = Some(b);
}

/// Whether the rope blow of the stroke that ended at `at` has been struck.
fn marked(f: &Fight, k: usize, at: f64) -> bool {
    f.events
        .iter()
        .rev()
        .take_while(|e| e.t >= at - 1e-4)
        .any(|e| e.kind == "ceb_rope" && e.who() == Some(k as i64 as usize))
}

/// The enemy was not to be had: the Cello stands up, and the bow comes back for it.
fn slipped(f: &mut Fight, k: usize, b: &mut Bow, s: f64, whack: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let lim = f.rules.a - radius(f, k);
    if b.whacked.is_none() && s + 1e-9 >= whack {
        let me = f.balls[k].p;
        let dir = way(b, 1);
        let to = place(lim, dir * 1.9, 9.0);
        let t1 = b.t0 + (whack + FLIGHT) * beat;
        b.whacked = Some((me, to, t1));
        f.ev(
            "ceb_whack",
            k as i64,
            vec![iv(1), fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(t1)],
        );
    }
    if let Some((from, to, t1)) = b.whacked {
        let t0 = b.t0 + whack * beat;
        let q = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
        f.brain.cello[k].me_z = 0.6 * dmath::sin(PI * q);
        carry_me(f, k, super::lerp(from, to, q));
        if q >= 1.0 {
            f.brain.cello[k].bow = Some(b.clone());
            let foe = f.balls[1 - k].p;
            end(f, k, foe, 0.0);
            let me = &mut f.balls[k];
            me.stun = me.stun.max(0.6 * beat);
            return;
        }
    }
    f.brain.cello[k].bow = Some(b.clone());
}

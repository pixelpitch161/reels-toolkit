//! What flies: the felt hammers of a grand piano, as big as a ball, head over heels down the lane of the key that threw
//! them. A hammer picks its pace so that it lands on an eighth of the band's.
//!
//! Events: `pn_ham` (its number, the row (2 more: from the road), the key, what it is ([`Kind`]), from x, y, the way x, y); `pn_end` (its number, x,
//! y, how: 0 it ran out over the ropes, 1 it hit, 2 it only caught them with the handle, 3 it broke on a shield). Hits:
//! `key` (the key), `sour`.

use super::{
    DMG_ROPE, End, Is, Leg, TUNE, along, clamp, dist, eighth, free, fv, guess, iv, lane, over, place, right, take,
    to_ropes,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Units a second: with nobody in its way, and the least and the most when it wants to land on time.
const CRUISE: f64 = 8.2;
const SLOWEST: f64 = 3.6;
const FASTEST: f64 = 10.8;
/// How far in front of the enemy's edge its middle is as it lands.
const TOUCH: f64 = 0.14;
/// In its first unit it is only the handle that catches them.
const HANDLE: f64 = 1.0;
/// Where it starts, from the rope line.
const START: f64 = 1.2;
/// The row of a hammer from the road is this much more.
const ROAD: i64 = 2;
/// The knocks down the lane.
const KNOCK: f64 = 0.5;
const NUDGE: f64 = 0.35;
/// The fastest it throws somebody down a lane, units a second.
const FLING: f64 = 9.5;

/// What a hammer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One note of the tune.
    Small = 0,
    /// The wrong note: twice the size.
    Sour = 1,
    /// The C of RIGHT NOTE, that nobody gets out of the way of.
    Seek = 2,
    /// The A, once it is no longer afraid of it: out of the corner, down the ring's long diagonal.
    Brave = 3,
}

/// A hammer in the air.
#[derive(Clone, Debug)]
pub struct Hammer {
    id: i64,
    kind: Kind,
    key: i64,
    from: V2,
    p: V2,
    /// The way it goes, and the way of its lane, which it leaves by this much at most (radians).
    u: V2,
    base: V2,
    steer: f64,
    dmg: f64,
    half: f64,
}

/// Key `key` of row `row` throws one down its lane.
pub(super) fn from_key(f: &mut Fight, k: usize, row: usize, key: i64, kind: Kind, dmg: f64) {
    let a = f.rules.a;
    let (p, base) = if kind == Kind::Brave {
        (geom::scale(super::Z, -a * std::f64::consts::SQRT_2 + 0.9), super::Z)
    } else {
        (place(a, row, along(key), START), lane(row))
    };
    throw(f, k, row as i64, key, kind, dmg, p, base);
}

/// The key under its foot throws one at the enemy.
pub(super) fn from_road(f: &mut Fight, k: usize, key: i64, kind: Kind, dmg: f64) {
    let me = f.balls[k].p;
    let to = geom::sub(guess(f, 1 - k, 0.22), me);
    let base = if geom::norm(to) > 0.1 {
        super::unit(to)
    } else {
        super::Z
    };
    let row = f.brain.piano[k].row as i64;
    throw(
        f,
        k,
        ROAD + row,
        key,
        kind,
        dmg,
        geom::add(me, geom::scale(base, 0.5)),
        base,
    );
}

/// One flies off from `p`, along `base`.
#[allow(clippy::too_many_arguments)]
fn throw(f: &mut Fight, k: usize, row: i64, key: i64, kind: Kind, dmg: f64, p: V2, base: V2) {
    let (half, steer) = match kind {
        Kind::Small => (0.55, 0.45),
        Kind::Sour => (0.85, 0.3),
        Kind::Seek => (0.9, 9.0),
        Kind::Brave => (0.95, 0.6),
    };
    let s = &mut f.brain.piano[k];
    s.ids += 1;
    let id = s.ids;
    s.hammers.push(Hammer {
        id,
        kind,
        key,
        from: p,
        p,
        u: base,
        base,
        steer,
        dmg,
        half,
    });
    f.ev(
        "pn_ham",
        k as i64,
        vec![
            iv(id),
            iv(row),
            iv(key),
            iv(kind as i64),
            fv(p[0]),
            fv(p[1]),
            fv(base[0]),
            fv(base[1]),
        ],
    );
}

/// `v` turned by `x` radians.
fn turned(v: V2, x: f64) -> V2 {
    let (c, s) = (bf_core::dmath::cos(x), bf_core::dmath::sin(x));
    [c * v[0] - s * v[1], s * v[0] + c * v[1]]
}

/// Every hammer's step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let all = std::mem::take(&mut f.brain.piano[k].hammers);
    let mut left = Vec::with_capacity(all.len());
    for h in all {
        if let Some(h) = fly(f, k, h, dt) {
            left.push(h);
        }
    }
    // (a hammer that lands can throw no other)
    left.append(&mut f.brain.piano[k].hammers);
    f.brain.piano[k].hammers = left;
}

fn end(f: &mut Fight, k: usize, h: &Hammer, how: i64) {
    f.ev("pn_end", k as i64, vec![iv(h.id), fv(h.p[0]), fv(h.p[1]), iv(how)]);
}

fn fly(f: &mut Fight, k: usize, mut h: Hammer, dt: f64) -> Option<Hammer> {
    let o = 1 - k;
    let foe = f.balls[o].p;
    // the enemy it has in its hands (or that is on its way into the ropes) is not hit again
    let there = !over(f) && f.brain.piano[k].foe.is_none();
    let mut pace = CRUISE;
    let mut gap = f64::INFINITY;
    if there {
        let to = geom::sub(guess(f, o, 0.1), h.p);
        if geom::norm(to) > 0.3 && geom::dot(to, h.base) > 0.0 || h.kind == Kind::Seek {
            let ang = bf_core::dmath::atan2(
                h.base[0] * to[1] - h.base[1] * to[0],
                h.base[0] * to[0] + h.base[1] * to[1],
            );
            h.u = turned(h.base, clamp(ang, -h.steer, h.steer));
        }
        let rel = geom::sub(foe, h.p);
        let ahead = geom::dot(rel, h.u);
        let side = (rel[0] * h.u[1] - rel[1] * h.u[0]).abs();
        let r = radius(f, o);
        if side <= h.half + 0.9 * r && ahead > -0.3 {
            gap = (ahead - r - TOUCH).max(0.0);
            // so that it lands on an eighth
            let mut secs = eighth(f, k, 0.0) - f.t;
            let half = f.rules.beat / 2.0;
            while gap / secs.max(1e-3) > FASTEST {
                secs += half;
            }
            pace = clamp(gap / secs.max(1e-3), SLOWEST, FASTEST);
        }
    }
    let far = (pace * dt).min(gap);
    h.p = geom::add(h.p, geom::scale(h.u, far));
    if gap - far <= 1e-6 {
        let how = strike(f, k, &h);
        end(f, k, &h, how);
        return None;
    }
    let out = f.rules.a + 0.15;
    if h.p[0].abs() > out || h.p[1].abs() > out {
        end(f, k, &h, 0);
        return None;
    }
    Some(h)
}

/// It lands on the enemy: how it ends.
fn strike(f: &mut Fight, k: usize, h: &Hammer) -> i64 {
    let o = 1 - k;
    let at = geom::sub(f.balls[o].p, geom::scale(h.u, radius(f, o)));
    match h.kind {
        Kind::Small => {
            let handle = dist(h.from, h.p) < HANDLE;
            let (dmg, knock) = if handle { (0.5 * h.dmg, NUDGE) } else { (h.dmg, KNOCK) };
            if !f.damage(k, o, dmg, "key", at, h.key) {
                return 3;
            }
            f.knock(o, h.u, knock);
            if handle { 2 } else { 1 }
        }
        Kind::Seek => right::thrown(f, k, h.dmg, at),
        Kind::Sour | Kind::Brave => {
            let able = free(f, o);
            if !f.damage(k, o, h.dmg, "sour", at, h.key) {
                return 3;
            }
            if able && !over(f) {
                fling(f, k, h.u);
            }
            1
        }
    }
}

/// The enemy goes down the lane into the ropes.
fn fling(f: &mut Fight, k: usize, u: V2) {
    let o = 1 - k;
    let p = f.balls[o].p;
    let (b, far) = to_ropes(f, o, p, u);
    let half = f.rules.beat / 2.0;
    let mut t1 = eighth(f, k, 0.4);
    while far / (t1 - f.t).max(1e-3) > FLING {
        t1 += half;
    }
    let leg = Leg {
        a: p,
        b,
        t0: f.t,
        t1,
        z0: 0.0,
        z1: 0.0,
        h: 0.12 * far,
    };
    take(f, k, leg, false, Is::Flies, End::Ropes(DMG_ROPE));
}

/// Damage of the wrong note.
pub(super) const DMG_SOUR: f64 = 4.0 * TUNE;

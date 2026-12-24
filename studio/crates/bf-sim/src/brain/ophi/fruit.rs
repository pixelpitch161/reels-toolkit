//! FORBIDDEN FRUIT, its level 2 special. The first time, ten beats: a tree stands in the back half of the ring, the snake
//! round its trunk, an apple hanging from its mouth. The enemy is drawn to it and bites. Nothing happens. A cloud slides
//! in over the snake, which points at the enemy; the cloud moves over, its shadow locks, and the bolt strikes: one of the
//! ropes, end first. An enemy that did not come gets the apple thrown at it, bite mark and all, and the blame for it.
//!
//! Every later time, six beats: the snake cannot resist, bites the apple itself, and shoves the rest over to the enemy.
//!
//! Events: `opa_start` (t0, 1 the first or 2 a later one, the tree's foot x, y, where the apple hangs x, y, the ball's
//! place x, y, the side: 1 if the tree is left of the apple), `opa_crime` (1 it bit, 2 the snake did, 3 thrown at it; the
//! enemy x, y; when), `opa_point` (when the snake points, when the cloud has the enemy, when the bolt falls), `opa_bolt`
//! (x, y, way x, y, 1 if it hit, when the ropes slam it), `opa_end` (1 if it ran to its end). Hits: `bolt`.

use super::{
    astray, between, bv, clamp, dist, done, free, from_screen, fv, gone, hit, inside, iv, on_screen, put_down, shift,
    smooth, stand, take, throw, unit,
};
use crate::ball::Slot;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats of one of them.
#[derive(Clone, Copy, Debug)]
struct Beats {
    /// From when to when the enemy is drawn to the apple; it bites (or does not); until when it is held.
    drawn: (f64, f64),
    crime: f64,
    held: f64,
    /// The snake points; the shadow locks; the bolt; the end.
    points: f64,
    locks: f64,
    bolt: f64,
    ends: f64,
}

const FIRST: Beats = Beats {
    drawn: (1.0, 2.8),
    crime: 3.0,
    held: 4.0,
    points: 6.0,
    locks: 7.0,
    bolt: 8.0,
    ends: 10.0,
};
const LATER: Beats = Beats {
    drawn: (0.0, 0.0),
    crime: 1.5,
    held: 1.5,
    points: 3.5,
    locks: 4.0,
    bolt: 5.0,
    ends: 6.0,
};
/// When a thrown apple lands on an enemy that did not come.
const THROWN: f64 = 3.5;
/// How fast the apple draws it (units a second), and how near it must be to bite.
const DRAWS: f64 = 5.0;
const BITES: f64 = 0.9;
/// So much on its ball while the apple hangs (hit points) and it drops it.
const DROPS: f64 = 8.0;
/// How wide the trunk is that nobody walks through, and how far whoever stands there is pushed off it.
const TRUNK: f64 = 0.45;
/// Where the apple hangs, from the foot of the tree, across the screen and toward the camera; and the ball lies.
const APPLE: (f64, f64) = (2.6, 0.5);
const LIES: (f64, f64) = (-1.2, 0.2);
/// Beats until its ball is at the trunk.
const REELED: f64 = 0.5;
/// How wild the bolt throws the enemy (radians).
const WILD: f64 = 0.35;
/// How much of a hit lands on it, round its tree.
pub(super) const GUARD: f64 = 0.7;
/// Damage, of 100 HP.
const DMG_BOLT: f64 = 12.0;
/// Beats from its start to the next one.
const AGAIN: f64 = 24.0;

/// The special under way.
#[derive(Clone, Debug)]
pub struct Fruit {
    pub(super) t0: f64,
    beats: Beats,
    first: bool,
    /// Where its ball set out from, its place, the foot of the tree, the apple.
    from: V2,
    ball: V2,
    foot: V2,
    apple: V2,
    /// What its ball has lost since it began.
    hurt: f64,
    /// Whether the crime has been done, where the enemy was when it was taken, and whether it has pointed.
    crime: bool,
    at: V2,
    points: bool,
    struck: bool,
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Fruit {
    let foe = f.balls[1 - k].p;
    let (a, b) = on_screen(foe);
    let side = if a >= 0.0 { 1.0 } else { -1.0 };
    // the tree stands toward the middle from the enemy, and a little behind it
    let fa = side * clamp(a.abs() - 2.6, -1.2, -0.3);
    let fb = clamp(b - 0.5, -1.0, -0.1);
    let place = |(x, y): (f64, f64)| from_screen(fa + side * x, fb + y);
    let foot = from_screen(fa, fb);
    let apple = inside(f, place(APPLE), radius(f, 1 - k));
    let ball = inside(f, place(LIES), radius(f, k));
    let s = &mut f.brain.ophi[k];
    s.apples += 1;
    let first = s.apples == 1;
    let data = vec![
        fv(t0),
        iv(if first { 1 } else { 2 }),
        fv(foot[0]),
        fv(foot[1]),
        fv(apple[0]),
        fv(apple[1]),
        fv(ball[0]),
        fv(ball[1]),
        iv(side as i64),
    ];
    f.ev("opa_start", k as i64, data);
    Fruit {
        t0,
        beats: if first { FIRST } else { LATER },
        first,
        from: f.balls[k].p,
        ball,
        foot,
        apple,
        hurt: 0.0,
        crime: false,
        at: foe,
        points: false,
        struck: false,
    }
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Fruit) -> Option<Fruit> {
    let beat = f.rules.beat;
    let x = (f.t - s.t0) / beat + 1e-9;
    s.hurt += f.brain.ophi[k].lost;
    let (from, ball) = (s.from, s.ball);
    stand(f, k, between(from, ball, smooth(x / REELED)));
    if !s.crime && x >= s.beats.crime {
        s.crime = true;
        crime(f, k, &mut s);
    }
    if s.first && f.brain.ophi[k].hand.is_some() && x < s.beats.locks {
        if x < s.beats.held {
            // it has its mouth full
            take(f, k, between(s.at, s.apple, smooth((x - s.beats.crime) / 0.4)));
            f.brain.ophi[k].foe = 4;
        } else {
            let way = geom::sub(s.apple, s.foot);
            put_down(f, k, way);
        }
    }
    if !s.points && x >= s.beats.points {
        s.points = true;
        let t = |x: f64| fv(s.t0 + x * beat);
        let data = vec![t(s.beats.points), t(s.beats.locks), t(s.beats.bolt)];
        f.ev("opa_point", k as i64, data);
    }
    if !s.struck && x >= s.beats.locks {
        lock(f, k);
        if x >= s.beats.bolt {
            s.struck = true;
            bolt(f, k, &s);
        }
    }
    if x >= s.beats.ends {
        done(f, k, s.t0, Slot::Unlock1, AGAIN);
        f.ev("opa_end", k as i64, vec![iv(1)]);
        return None;
    }
    Some(s)
}

/// Somebody bites into the apple: the enemy, if it is there, or the snake; or it flies at the enemy.
fn crime(f: &mut Fight, k: usize, s: &mut Fruit) {
    let foe = f.balls[1 - k].p;
    let (how, x) = if !s.first {
        (2, s.beats.crime)
    } else if free(f, 1 - k) && s.hurt < DROPS && dist(foe, s.apple) <= BITES {
        s.at = foe;
        take(f, k, foe);
        (1, s.beats.crime)
    } else {
        (3, THROWN)
    };
    let t = s.t0 + x * f.rules.beat;
    f.ev("opa_crime", k as i64, vec![iv(how), fv(foe[0]), fv(foe[1]), fv(t)]);
}

/// The cloud's shadow has the enemy, where it stands (or as soon as it can be taken).
fn lock(f: &mut Fight, k: usize) {
    if f.brain.ophi[k].hand.is_none() && !free(f, 1 - k) {
        return;
    }
    let p = f.brain.ophi[k].hand.unwrap_or(f.balls[1 - k].p);
    take(f, k, p);
    f.brain.ophi[k].foe = 5;
}

/// The bolt.
fn bolt(f: &mut Fight, k: usize, s: &Fruit) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let out = geom::sub(foe, s.foot);
    let out = if geom::norm(out) > 0.1 { unit(out) } else { super::D };
    let way = astray(f, out, WILD);
    let landed = !gone(f, o) && hit(f, k, DMG_BOLT, "bolt", foe, true);
    let slam = if landed {
        throw(f, k, way, s.t0 + s.beats.bolt * f.rules.beat)
    } else {
        None
    };
    if !landed {
        put_down(f, k, way);
    }
    let data = vec![
        fv(foe[0]),
        fv(foe[1]),
        fv(way[0]),
        fv(way[1]),
        bv(landed),
        fv(slam.unwrap_or(0.0)),
    ];
    f.ev("opa_bolt", k as i64, data);
}

/// The end of a step: the apple draws the enemy, and nobody walks through the trunk.
pub(super) fn keep(f: &mut Fight, k: usize, s: &mut Fruit, dt: f64) {
    let o = 1 - k;
    if f.brain.ophi[k].hand.is_some() || f.balls[o].held || f.balls[o].carried || gone(f, o) {
        return;
    }
    let beat = f.rules.beat;
    let x = (f.t - s.t0) / beat;
    let (from, to) = s.beats.drawn;
    if s.first && x >= from && x < to && s.hurt < DROPS && free(f, o) {
        let way = geom::sub(s.apple, f.balls[o].p);
        let left = geom::norm(way);
        if left > 0.15 {
            // so that it is there in time, whatever its own feet do meanwhile
            let pace = (left / ((to - x) * beat).max(dt)).min(DRAWS);
            shift(f, k, geom::scale(way, pace * dt / left));
            let v = geom::norm(f.balls[o].v);
            f.balls[o].v = geom::scale(way, v / left);
        }
    }
    if x > REELED {
        let away = geom::sub(f.balls[o].p, s.foot);
        let (d, wide) = (geom::norm(away), TRUNK + radius(f, o));
        if d < wide {
            let out = if d > 0.05 {
                unit(away)
            } else {
                unit(geom::sub(s.apple, s.foot))
            };
            // (round it, not to and fro in front of it)
            let round = unit(geom::sub(s.apple, f.balls[o].p));
            let pushed = geom::add(geom::scale(out, wide - d), geom::scale(round, 0.4 * dt));
            shift(f, k, pushed);
        }
    }
}

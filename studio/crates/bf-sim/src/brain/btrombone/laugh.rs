//! BASS TROMBONE's low-HP special, LAST LAUGH!, once a fight: two rows of gravestones outside the far ropes wake the
//! Stone Guest. The music stops; the stones still missing shoot up ([`RAISE`]) and a hooded giant rises behind the far
//! corner. The ball glides to the left corner and on beat [`ROW1`] taps the left row: seven stones, the last one silent,
//! fall against the giant, which rocks on beat [`ROCK`] (the ring shudders, a small hit) and holds. The enemy laughs. The
//! ball glides across to the right corner and on beat [`ROW2`] taps the other row, twice as fast. On beat [`NOD`] the giant
//! looks at the enemy and nods, which fixes the spot, and on beat [`SLAM`], a bar line, its hand comes down there.
//!
//! The giant, the stones and the hand are the picture's; the engine keeps the times, moves the ball, shudders the ring
//! and lands the hand. Until the slam the fighter is marble: a quarter of any damage, no knock at all. Whatever happens
//! to the ball, the rows run on and the hand comes down.
//!
//! Events: `gs_laugh` (the start, the beat, how many stones already stand, where the ball stood x, y); `gs_row` (1 or 2);
//! `gs_rock` (1 if it hurt); `gs_nod` (x, y); `gs_slam` (x, y, 2 under the hand 1 its edge 0 not reached); `gs_ldone`.
//! Hits: `rock`, `last_laugh`.

use bf_core::event::Value;

use super::{D, FRAIL, TUNE, U, clamp, fv, held, iv, reachable, unit};
use crate::fight::Fight;
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to the low slot.
pub const NAME: &str = "LAST LAUGH!";
/// Beats from the start: the stones up, the first row's tap, the rock, the second row's tap, the nod, the slam, the end.
pub const RAISE: f64 = 1.0;
pub const ROW1: f64 = 2.0;
pub const ROCK: f64 = 4.0;
pub const ROW2: f64 = 6.0;
pub const NOD: f64 = 7.5;
pub const SLAM: f64 = 8.0;
pub const END: f64 = 10.0;
/// Beats at which it leaves for the right corner, and gets there.
pub const GLISS: (f64, f64) = (4.6, 5.6);
/// How far from the ropes' corner it stands at either end.
const IN: f64 = 1.05;
/// The hand: under it, at its edge, and the shudder's reach.
pub const HAND: f64 = 1.25;
const EDGE: f64 = 2.4;
/// Damage: the rock, under the hand, at its edge; the slam's knock.
const DMG_ROCK: f64 = 3.0;
const DMG_HAND: f64 = 36.0;
const DMG_EDGE: f64 = 20.0;
const KNOCK_HAND: f64 = 1.3;
/// What a hit on the marble counts.
const MARBLE: f64 = 0.25;

/// A LAST LAUGH! under way.
#[derive(Clone, Debug)]
pub struct Laugh {
    t0: f64,
    beat: f64,
    me: V2,
    told: usize,
    at: V2,
    done: bool,
}

/// What comes on its beat, in order.
const PLAN: [f64; 5] = [ROW1, ROCK, ROW2, NOD, SLAM];

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let s = &mut f.brain.btrombone[k];
    let stones = s.hits.min(14);
    s.laugh = Some(Laugh {
        t0: t,
        beat,
        me,
        told: 0,
        at: [0.0, 0.0],
        done: false,
    });
    f.ev(
        "gs_laugh",
        k as i64,
        vec![fv(t), fv(beat), iv(stones as i64), fv(me[0]), fv(me[1])],
    );
}

fn ease(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where the ball is `b` beats after the start, from `me`, in a ring `a` wide: at the left corner for the first row, across
/// to the right one for the second.
fn ball(b: f64, me: V2, a: f64) -> V2 {
    let far = std::f64::consts::SQRT_2 * a - IN;
    let up = geom::scale(D, -0.35);
    let left = geom::add(geom::scale(U, -far), up);
    let right = geom::add(geom::scale(U, far), up);
    let mix = |p: V2, q: V2, u: f64| geom::add(p, geom::scale(geom::sub(q, p), u));
    if b < GLISS.0 {
        mix(me, left, ease(b / (ROW1 - 0.2)))
    } else {
        // across the middle it dips toward us a little, so it does not run through the giant's shadow
        let u = ease((b - GLISS.0) / (GLISS.1 - GLISS.0));
        geom::add(mix(left, right, u), geom::scale(D, 1.2 * 4.0 * u * (1.0 - u) * 0.5))
    }
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, _dt: f64) {
    let Some(mut l) = f.brain.btrombone[k].laugh.take() else {
        return;
    };
    let o = 1 - k;
    let (t, a) = (f.t, f.rules.a);
    if f.winner.is_some() {
        return;
    }
    let b = (t + 1e-9 - l.t0) / l.beat;
    if b < SLAM {
        f.brain.btrombone[k].steady = Some(0.0);
        f.balls[k].guard = MARBLE * FRAIL;
        if !held(f, k) {
            let lim = a - crate::fight::radius(f, k);
            let p = ball(b, l.me, a);
            let me = &mut f.balls[k];
            me.air = true;
            me.boost = 0.0;
            me.p = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
        }
    }
    while l.told < PLAN.len() && b >= PLAN[l.told] {
        let i = l.told;
        l.told += 1;
        let foe = f.balls[o].p;
        match i {
            0 | 2 => f.ev("gs_row", k as i64, vec![iv(if i == 0 { 1 } else { 2 })]),
            1 => {
                let hurt = reachable(f, o) && f.damage(k, o, DMG_ROCK * TUNE, "rock", foe, 0);
                f.ev("gs_rock", k as i64, vec![iv(i64::from(hurt))]);
            }
            3 => {
                let lim = a - 0.4;
                let aim = geom::add(foe, geom::scale(f.balls[o].v, 0.25 * (SLAM - NOD) * l.beat));
                l.at = [clamp(aim[0], -lim, lim), clamp(aim[1], -lim, lim)];
                f.ev("gs_nod", k as i64, vec![fv(l.at[0]), fv(l.at[1])]);
            }
            _ => slam(f, k, &l),
        }
        if f.winner.is_some() {
            return;
        }
    }
    if b >= SLAM && !l.done {
        l.done = true;
        f.balls[k].air = false;
        let v = f.rules.v;
        f.balls[k].v = geom::scale(U, -v);
    }
    if b >= END {
        f.ev("gs_ldone", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.btrombone[k].laugh = Some(l);
}

/// The hand comes down.
fn slam(f: &mut Fight, k: usize, l: &Laugh) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let q = geom::sub(foe, l.at);
    let d = geom::norm(q);
    let how = if !reachable(f, o) || d >= EDGE {
        0
    } else if d < HAND {
        2
    } else {
        1
    };
    if how > 0 {
        let dmg = if how == 2 { DMG_HAND } else { DMG_EDGE };
        if f.damage(k, o, dmg * TUNE, "last_laugh", foe, 0) {
            // out from under the palm, away from the giant
            let away = if d > 0.15 { unit(q) } else { D };
            f.knock(o, away, KNOCK_HAND);
        }
    }
    f.ev("gs_slam", k as i64, vec![fv(l.at[0]), fv(l.at[1]), iv(how)]);
}

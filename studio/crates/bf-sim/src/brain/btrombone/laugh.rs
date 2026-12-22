//! BASS TROMBONE's low-HP special, LAST LAUGH!, once a fight: two rows of gravestones outside the far ropes wake the
//! Stone Guest. The music stops; the stones still missing shoot up ([`RAISE`]) and a hooded giant rises behind the far
//! corner. The ball glides to the left corner and on beat [`ROW1`] taps the left row: seven stones, the last one silent,
//! fall against the giant, which rocks on beat [`ROCK`] (the ring shudders, a small hit) and holds. The enemy laughs. The
//! ball glides across to the right corner and on beat [`ROW2`] taps the other row, twice as fast. That wakes the giant: its
//! hand rises and hangs over the enemy, following it, while the ball keeps well away ([`clear`]). On beat [`NOD`] the giant
//! nods, which fixes the spot, and the enemy, who has seen it by now ([`SEEN`]), freezes; on beat [`SLAM`], a bar line,
//! the hand comes down there, and lies on it for a beat.
//!
//! The giant, the stones and the hand are the picture's; the engine keeps the times, moves the ball, shudders the ring
//! and lands the hand. Until the slam the fighter is marble: a quarter of any damage, no knock at all. Whatever happens
//! to the ball, the rows run on and the hand comes down.
//!
//! Events: `gs_laugh` (the start, the beat, how many stones already stand, where the ball stood x, y); `gs_row` (1 or 2);
//! `gs_rock` (1 if it hurt); `gs_nod` (x, y); `gs_slam` (x, y, 2 under the hand 1 its edge 0 not reached,
//! 1 if the enemy stays under it for [`FLAT`] beats); `gs_ldone`.
//! Hits: `rock`, `last_laugh`.

use bf_core::event::Value;

use super::{D, FRAIL, TUNE, U, clamp, free, fv, held, iv, reachable, unit};
use crate::fight::Fight;
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to the low slot.
pub const NAME: &str = "LAST LAUGH!";
/// Beats from the start: the stones up, the first row's tap, the rock, the second row's tap, the nod, the slam, the end.
pub const RAISE: f64 = 1.0;
pub const ROW1: f64 = 2.0;
pub const ROCK: f64 = 4.0;
pub const ROW2: f64 = 5.0;
pub const NOD: f64 = 7.25;
pub const SLAM: f64 = 8.0;
pub const END: f64 = 10.5;
/// Beats at which it leaves for the right corner, and gets there.
pub const GLISS: (f64, f64) = (4.1, 4.9);
/// Beats after its second tap that it minds where the enemy is, how near it lets it come, and how fast it goes (a second).
const MIND: f64 = 0.3;
const CLEAR: f64 = 2.9;
const CLEAR_V: f64 = 7.0;
/// How far down the screen from its palm the hand's fingers and their dust reach.
const REACH: f64 = 3.6;
/// The enemy looks up at the hand from this beat on, and slows down; when the giant nods it freezes. How fast it still is.
const SEEN: f64 = 6.5;
const SLOW: f64 = 0.4;
const FROZEN: f64 = 0.08;
/// Beats that the hand lies on an enemy that is right under it.
pub const FLAT: f64 = 1.25;
/// How far from the ropes' corner it stands at either end.
const IN: f64 = 1.05;
/// The hand: under it, at its edge, and the shudder's reach.
pub const HAND: f64 = 1.25;
const EDGE: f64 = 2.4;
/// Damage: the rock, under the hand, at its edge; the slam's knock.
const DMG_ROCK: f64 = 3.0;
const DMG_HAND: f64 = 34.0;
const DMG_EDGE: f64 = 17.0;
const KNOCK_HAND: f64 = 1.3;
/// What a hit on the marble counts.
const MARBLE: f64 = 0.25;

/// A LAST LAUGH! under way.
#[derive(Clone, Debug)]
pub struct Laugh {
    t0: f64,
    beat: f64,
    me: V2,
    /// Where the ball goes to keep away from the hand.
    away: Option<V2>,
    told: usize,
    at: V2,
    done: bool,
    /// The enemy is under the hand.
    flat: bool,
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
        away: None,
        told: 0,
        at: [0.0, 0.0],
        done: false,
        flat: false,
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

/// Whether the enemy of fighter `k` can start nothing now: it stares at the hand, or lies under it.
pub(super) fn holds(f: &Fight, k: usize) -> bool {
    f.brain.btrombone[k].laugh.as_ref().is_some_and(|l| {
        let b = (f.t + 1e-9 - l.t0) / l.beat;
        (SEEN..SLAM).contains(&b) || l.flat
    })
}

/// The corner to go to from `me`, away from the enemy at `foe`: the farthest from it that is not behind it.
fn clear(me: V2, foe: V2, a: f64) -> V2 {
    let far = std::f64::consts::SQRT_2 * a - IN;
    let mut best = me;
    let mut most = f64::MIN;
    for way in [U, geom::scale(U, -1.0), D] {
        let q = geom::scale(way, far);
        let go = geom::sub(q, me);
        let u = clamp(
            geom::dot(geom::sub(foe, me), go) / geom::dot(go, go).max(1e-9),
            0.0,
            1.0,
        );
        let pass = geom::norm(geom::sub(geom::add(me, geom::scale(go, u)), foe));
        // (its fingers reach down the screen)
        let far = geom::norm(geom::sub(q, foe));
        let under = if way == D && far < REACH { 2.0 } else { 0.0 };
        let score = far + 6.0 * pass.min(1.6) - under;
        if score > most {
            (best, most) = (q, score);
        }
    }
    best
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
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
            let (now, foe) = (f.balls[k].p, f.balls[o].p);
            let p = if b < ROW2 + MIND {
                ball(b, l.me, a)
            } else {
                if l.away.is_none() && geom::norm(geom::sub(foe, now)) < CLEAR {
                    l.away = Some(clear(now, foe, a));
                }
                match l.away {
                    Some(to) => {
                        let q = geom::sub(to, now);
                        let d = geom::norm(q);
                        if d < 0.1 {
                            l.away = None;
                        }
                        geom::add(now, geom::scale(q, (CLEAR_V * dt / d.max(1e-9)).min(1.0)))
                    }
                    None => now,
                }
            };
            let me = &mut f.balls[k];
            me.air = true;
            me.boost = 0.0;
            me.p = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
        }
    }
    if (SEEN..SLAM).contains(&b) && free(f, o) {
        let slow = if b < NOD { SLOW } else { FROZEN };
        let foe = &mut f.balls[o];
        if foe.slow <= 0.05 || foe.slow_mult > slow {
            foe.slow = 0.05;
            foe.slow_mult = slow;
        }
        foe.boost = foe.boost.min(0.2);
        if b >= NOD {
            foe.stun = foe.stun.max(0.05);
        }
    }
    if l.flat {
        flat(f, k, &mut l, b);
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
                // (an enemy that freezes is where it is; one that something else drives may get away)
                let ahead = if free(f, o) { 0.0 } else { 0.25 * (SLAM - NOD) * l.beat };
                let aim = geom::add(foe, geom::scale(f.balls[o].v, ahead));
                l.at = [clamp(aim[0], -lim, lim), clamp(aim[1], -lim, lim)];
                f.ev("gs_nod", k as i64, vec![fv(l.at[0]), fv(l.at[1])]);
            }
            _ => l.flat = slam(f, k, &l),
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

/// The enemy under the hand lies still until it lifts, and then gets away from it.
fn flat(f: &mut Fight, k: usize, l: &mut Laugh, b: f64) {
    let o = 1 - k;
    if !free(f, o) {
        l.flat = false;
        return;
    }
    if b < SLAM + FLAT {
        let foe = &mut f.balls[o];
        foe.p = l.at;
        foe.boost = 0.0;
        foe.stun = foe.stun.max(0.05);
        return;
    }
    l.flat = false;
    f.knock(o, D, KNOCK_HAND);
}

/// The hand comes down; says whether the enemy stays under it.
fn slam(f: &mut Fight, k: usize, l: &Laugh) -> bool {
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
    let stays = how == 2 && free(f, o);
    if how > 0 {
        let dmg = if how == 2 { DMG_HAND } else { DMG_EDGE };
        if f.damage(k, o, dmg * TUNE, "last_laugh", foe, 0) && !stays {
            // out from under the palm, away from the giant
            let away = if d > 0.15 { unit(q) } else { D };
            f.knock(o, away, KNOCK_HAND);
        }
    }
    f.ev(
        "gs_slam",
        k as i64,
        vec![fv(l.at[0]), fv(l.at[1]), iv(how), iv(i64::from(stays))],
    );
    stays
}

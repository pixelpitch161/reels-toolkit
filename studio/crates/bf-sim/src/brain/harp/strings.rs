//! HARP SEAL, its level 2 special, 8 beats: it bends into a C, five strings snap in from nose to tail, and it slides at
//! the enemy, open side first, and scoops it into them. On the ring's left-right diagonal it plucks it twice, and then
//! fires it across the ring into the corner post, which sends it back into the strings, and once more; the third time the
//! seal is no harp any more, and the enemy sails past it into the opposite post. That one can end the fight.
//!
//! A scoop that catches nothing (it goes on trying for the best part of a beat): it twangs at nothing, is over on beat 5, and comes
//! back [`super::SOON`] beats after it began.
//!
//! Events: `hpb_bend` (t0, side its strings look to), `hpb_scoop` (from x, y, to x, y, t0, t1), `hpb_catch` (1 if it has
//! it, x, y, the harp's place x, y, when it is there), `hpb_pluck` (which), `hpb_twang` (which, 2 at nothing; from x, y, to
//! x, y, when it is there), `hpb_post` (which, 2 the last; x, y), `hpb_past` (from x, y, to x, y, when it is there),
//! `hpb_end`. Hits: `strings`, `post`.

use super::{
    AGAIN, D, LEFT, SOON, U, ang, astray, between, clamp, dist, done, ease_out, free, fv, hit, inside, iv, pay,
    put_down, smooth, stand, stares, stopped, take,
};
use crate::ball::Slot;
use crate::brain::{lead, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The scoop, beats: the enemy begins to stare, it sets out, steers, is there, gives up; how far it goes, how near the enemy must be.
const STARES: f64 = 1.7;
const SCOOP: f64 = 2.0;
const STEER: f64 = 2.4;
const THERE: f64 = 2.5;
const GIVES_UP: f64 = 3.4;
const FAR: f64 = 3.5;
const CATCH: f64 = 1.3;
/// Units a second it goes on after an enemy that has slipped away.
const AFTER: f64 = 5.0;
/// When it is in its place, which is this far from the middle, on the side away from where it fires.
const PLACED: f64 = 3.5;
const PLACE: f64 = 0.9;
/// Where the enemy sits, in front of the harp's middle.
const SITS: f64 = 0.45;
/// Damage, of 100 HP: a pluck, a twang, the post, the last post.
const DMG_PLUCK: f64 = 1.0;
const DMG_TWANG: f64 = 3.0;
const DMG_POST: f64 = 1.5;
const DMG_LAST: f64 = 6.0;
const KNOCK_LAST: f64 = 1.2;

/// The beat it is in its place, with an enemy caught on beat `x1`.
fn placed(x1: f64) -> f64 {
    PLACED.max(x1 + 0.4)
}

/// How far it has got.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Bends,
    Scoops,
    /// It has the enemy: which of [`SCORE`] comes next.
    Plays(usize),
    /// It has nothing: whether it has twanged.
    Empty(bool),
}

/// What happens to an enemy in the strings, and on which beat.
#[derive(Clone, Copy, Debug)]
enum Note {
    Pluck(i64),
    Twang(i64),
    Post(i64),
    /// Past the seal into the other post.
    Last,
    End,
}

const SCORE: [(f64, Note); 8] = [
    (4.0, Note::Pluck(0)),
    (4.5, Note::Pluck(1)),
    (5.0, Note::Twang(0)),
    (5.5, Note::Post(0)),
    (6.0, Note::Twang(1)),
    (6.5, Note::Post(1)),
    (7.5, Note::Last),
    (8.0, Note::End),
];

/// The special under way.
#[derive(Clone, Debug)]
pub struct Strings {
    t0: f64,
    /// Which side its strings look to: 1 the right of the picture, -1 the left.
    side: f64,
    stage: Stage,
    /// Its own way: from, to.
    from: V2,
    to: V2,
    /// Where the enemy was caught, and on which beat.
    caught: V2,
    x1: f64,
    /// Its flight: from, to, beats.
    fly: Option<(V2, V2, f64, f64)>,
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Strings {
    let me = f.balls[k].p;
    let to = geom::sub(f.balls[1 - k].p, me);
    let side = if geom::dot(to, U) >= 0.0 { 1.0 } else { -1.0 };
    f.ev("hpb_bend", k as i64, vec![fv(t0), iv(side as i64)]);
    Strings {
        t0,
        side,
        stage: Stage::Bends,
        from: me,
        to: me,
        caught: me,
        x1: 0.0,
        fly: None,
    }
}

/// Where the scoop goes: over the enemy, where it will be.
fn aim(f: &Fight, k: usize, from: V2, secs: f64) -> V2 {
    let o = 1 - k;
    let foe = inside(
        f,
        geom::add(f.balls[o].p, geom::scale(lead(f, from, o, secs), 0.85)),
        radius(f, o),
    );
    let to = geom::sub(foe, from);
    let d = geom::norm(to).min(FAR);
    geom::add(from, geom::scale(unit(to), d))
}

/// The corner post on side `side`, for a ball's middle.
fn post(f: &Fight, o: usize, side: f64) -> V2 {
    let lim = f.rules.a - radius(f, o);
    [lim * side, -lim * side]
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Strings, dt: f64, torn: bool) -> Option<Strings> {
    let (o, beat) = (1 - k, f.rules.beat);
    let x = (f.t - s.t0) / beat + 1e-9;
    // (its ball may be in somebody else's hands while it bends, but not when it sets out)
    if torn || x >= SCOOP && stopped(f, k) {
        return over(f, k, &s, SOON);
    }
    let at = |x: f64| s.t0 + x * beat;
    match s.stage {
        Stage::Bends => {
            let from = s.from;
            stand(f, k, from);
            if x >= STARES {
                stares(f, o);
            }
            if x >= SCOOP {
                s.to = aim(f, k, from, (THERE - SCOOP) * beat);
                s.stage = Stage::Scoops;
                let data = vec![
                    fv(from[0]),
                    fv(from[1]),
                    fv(s.to[0]),
                    fv(s.to[1]),
                    fv(at(SCOOP)),
                    fv(at(THERE)),
                ];
                f.ev("hpb_scoop", k as i64, data);
            }
        }
        Stage::Scoops => {
            let foe = f.balls[o].p;
            stares(f, o);
            if x < STEER {
                s.to = aim(f, k, s.from, (THERE - x) * beat);
            }
            let me = f.balls[k].p;
            let p = if x < THERE {
                between(s.from, s.to, ease_out((x - SCOOP) / (THERE - SCOOP)))
            } else {
                let to = geom::sub(foe, me);
                geom::add(me, geom::scale(unit(to), geom::norm(to).min(AFTER * dt)))
            };
            stand(f, k, p);
            let p = f.balls[k].p;
            if x >= SCOOP + 0.05 && dist(p, foe) < CATCH && free(f, o) {
                s.stage = Stage::Plays(0);
                (s.from, s.caught, s.x1) = (p, foe, x);
                s.to = geom::scale(U, -s.side * PLACE);
                take(f, k, foe);
                f.brain.harp[k].foe = 2;
                caught(f, k, &s, true, at(placed(x)));
            } else if x >= GIVES_UP {
                s.stage = Stage::Empty(false);
                s.from = p;
                (s.to, s.caught) = (p, p);
                caught(f, k, &s, false, at(GIVES_UP));
            }
        }
        Stage::Plays(n) => return play(f, k, s, n, x),
        Stage::Empty(twanged) => {
            let p = s.from;
            stand(f, k, p);
            if !twanged && x >= 4.0 {
                s.stage = Stage::Empty(true);
                let to = inside(f, geom::add(p, geom::scale(U, 2.0 * s.side)), 0.6);
                twang(f, k, 2, p, to, at(4.5));
            }
            if x >= 5.0 {
                // it goes straight back to work
                let bar = super::now(f, k).map(|n| (n / 4.0).floor() as i64);
                f.brain.harp[k].missed = bar;
                return over(f, k, &s, SOON);
            }
        }
    }
    let side = s.side;
    f.brain.harp[k].look = Some(ang(geom::scale(U, side)));
    Some(s)
}

fn caught(f: &mut Fight, k: usize, s: &Strings, has: bool, when: f64) {
    let data = vec![
        iv(i64::from(has)),
        fv(s.caught[0]),
        fv(s.caught[1]),
        fv(s.to[0]),
        fv(s.to[1]),
        fv(when),
    ];
    f.ev("hpb_catch", k as i64, data);
}

fn twang(f: &mut Fight, k: usize, which: i64, from: V2, to: V2, when: f64) {
    let data = vec![iv(which), fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(when)];
    f.ev("hpb_twang", k as i64, data);
}

/// With the enemy in its strings.
fn play(f: &mut Fight, k: usize, mut s: Strings, mut n: usize, x: f64) -> Option<Strings> {
    let (o, beat) = (1 - k, f.rules.beat);
    let at = |x: f64| s.t0 + x * beat;
    let go = smooth((x - s.x1) / (placed(s.x1) - s.x1));
    let me = between(s.from, s.to, go);
    stand(f, k, me);
    let sits = geom::add(me, geom::scale(U, s.side * SITS));
    // where the enemy is: carried to its place in the strings, or on its flights
    let foe = match s.fly {
        Some((from, to, x0, x1)) => {
            let u = clamp((x - x0) / (x1 - x0), 0.0, 1.0);
            // off the strings and off the post it is quickest at first; past the seal it does not slow down
            let e = if x1 - x0 > 0.75 {
                u
            } else {
                ease_out(0.7 * u) / ease_out(0.7)
            };
            between(from, to, e)
        }
        None => between(s.caught, sits, smooth((x - s.x1) / 0.4)),
    };
    let held = n < SCORE.len() - 1;
    if held {
        take(f, k, foe);
        f.brain.harp[k].foe = if s.fly.is_some() { 3 } else { 2 };
    }
    while let Some(&(_, note)) = SCORE.get(n).filter(|&&(when, _)| x >= when) {
        n += 1;
        s.stage = Stage::Plays(n);
        let (near, far) = (post(f, o, s.side), post(f, o, -s.side));
        match note {
            Note::Pluck(i) => {
                f.ev("hpb_pluck", k as i64, vec![iv(i)]);
                hit(f, k, DMG_PLUCK, "strings", sits, false);
            }
            Note::Twang(i) => {
                let x0 = 5.0 + i as f64;
                s.fly = Some((sits, near, x0, x0 + 0.5));
                twang(f, k, i, sits, near, at(x0 + 0.5));
                hit(f, k, DMG_TWANG, "strings", sits, false);
                if i == 1 {
                    pay(f, k, at(7.0));
                }
            }
            Note::Post(i) => {
                hit_post(f, k, i, near, DMG_POST, false);
                if i == 0 {
                    s.fly = Some((near, sits, 5.5, 6.0));
                } else {
                    // no harp there any more
                    s.fly = Some((near, far, 6.5, 7.5));
                    let data = vec![fv(near[0]), fv(near[1]), fv(far[0]), fv(far[1]), fv(at(7.5))];
                    f.ev("hpb_past", k as i64, data);
                }
            }
            Note::Last => {
                take(f, k, far);
                hit_post(f, k, 2, far, DMG_LAST, true);
                let way = astray(f, geom::add(geom::scale(U, s.side), geom::scale(D, 0.05)), 0.4);
                put_down(f, k, way, KNOCK_LAST);
            }
            Note::End => {
                return over(f, k, &s, AGAIN[0]);
            }
        }
        if f.winner.is_some() || f.balls[o].hp < 0.5 * LEFT {
            break;
        }
    }
    f.brain.harp[k].look = (x < 7.0).then(|| ang(geom::scale(U, s.side)));
    Some(s)
}

/// The enemy meets a corner post.
fn hit_post(f: &mut Fight, k: usize, which: i64, at: V2, dmg: f64, last: bool) {
    f.ev("hpb_post", k as i64, vec![iv(which), fv(at[0]), fv(at[1])]);
    hit(f, k, dmg, "post", at, last);
}

fn over(f: &mut Fight, k: usize, s: &Strings, after: f64) -> Option<Strings> {
    done(f, k, s.t0, Slot::Unlock1, after);
    f.ev("hpb_end", k as i64, vec![]);
    None
}

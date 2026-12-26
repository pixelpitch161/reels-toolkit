//! OH BUOY, the CONTRABASS CLARINET's first special in form 2 (in the place of the roster's FOG BANK).
//!
//! It heaves at its rope, and down the rope comes a jolly buoy with a bell. Its tyre bumps it, the cap flies off, and it is a
//! sea mine with a lamp of four quarters. Every touch lights one, whoever it is: tug, enemy, tug, enemy, a beat each; on the
//! fourth it goes up, with whoever touched it. Now and then the enemy hits it back so hard that it counts for two, and then
//! it is the tug that has it. One that passes the enemy comes back off the ropes, to the tug. The second one of a fight
//! comes with two quarters lit, every later one with three, straight at the enemy.
//!
//! The mine goes where the events say: `kcm_glide` is a straight line from here to there in that time, and whenever it
//! bends after somebody there is another one.
//!
//! Events: `kcm_start` (when, which visit, quarters lit), `kcm_glide` (from, to, when, until, who sent it: 0 the rope, 1 the
//! tug, 2 the enemy, 3 the ropes), `kcm_touch` (where, by whom: 1 the tug, 2 the enemy, 3 the enemy, hard; quarters lit),
//! `kcm_boom` (where, whom it has: 1 the tug, 2 the enemy, 3 both, 0 nobody; when they are down again), `kcm_end`.

use super::*;
use crate::brain::{lead, pacing, tells};

/// The rope brings it: from beat, to beat; and the beat of the tug's touch.
const COMES: (f64, f64) = (1.5, 3.0);
const BUMP: f64 = 4.0;
/// A late one flies straight at the enemy: from beat (it arrives on [`BUMP`]).
const THROWN: f64 = 2.4;
/// Beats a leg takes, and one that has missed takes to the ropes; when (of a leg) it bends after the enemy.
const LEG: f64 = 1.0;
const STRAY: f64 = 0.5;
const BENDS: [f64; 3] = [0.3, 0.55, 0.75];
/// The mine's radius, and how much further its horns reach.
const ROUND: f64 = 0.45;
const HORNS: f64 = 0.35;
/// How often the enemy hits it back hard.
const BACK_HARD: f64 = 0.2;
/// How much further than its tyre reaches the tug still gets it.
const FETCH: f64 = 0.6;
/// It goes up by itself after this many beats.
const FUSE: f64 = 16.0;
/// How far a BOOM reaches, how far the tug backs off before it, and how far to the side it goes between two touches.
const WIDE: f64 = 1.45;
const BACKS: f64 = 1.3;
const ASIDE: f64 = 1.3;
/// How far from the enemy it would like to be for a throw.
const THROW: f64 = 3.3;
/// Up and down again: beats, how high, how far; and beats from the BOOM to the end.
const AIR: f64 = 1.4;
const HIGH: f64 = 3.0;
const FAR: f64 = 1.6;
const AFTER: f64 = 2.0;
/// Damage, of 100 HP.
const DMG_TOUCH: f64 = 2.0;
const DMG_BOOM: f64 = 9.5;
const DMG_SELF: f64 = 6.0;
const KNOCK: f64 = 0.7;
/// How much of a hit lands on the tug meanwhile.
pub(super) const GUARD: f64 = 0.7 * FRAIL;

/// Who is to touch the mine next.
#[derive(Clone, Copy, Debug, PartialEq)]
enum To {
    /// Nobody yet: it lies before the tug's tyre.
    Rest,
    Tug,
    Enemy,
    Ropes,
}

/// The special under way.
#[derive(Clone, Debug)]
pub struct Mine {
    t0: f64,
    from: V2,
    base: V2,
    visit: i64,
    lit: i64,
    sent: bool,
    /// Where the mine is, whom it goes to, and the straight line it is on: from, to, from beat, to beat.
    at: V2,
    to: To,
    line: (V2, V2, f64, f64),
    /// Who sent it, the leg's first beat, and how often it has bent.
    by: i64,
    x0: f64,
    bends: usize,
    /// Where the tug means to be, since when, from where; the beat of its last bump.
    spot: V2,
    was: V2,
    moved: f64,
    bump: f64,
    side: f64,
    boom: Option<f64>,
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Mine {
    let visit = f.brain.cbclar[k].came[0].min(2);
    let lit = [0, 2, 3][visit as usize];
    let (me, base) = (f.balls[k].p, hauling(f, k));
    let spot = heaved(f, base);
    let side = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    f.ev("kcm_start", k as i64, vec![fv(t0), iv(visit), iv(lit)]);
    let p = post(f);
    Mine {
        t0,
        from: me,
        base,
        visit,
        lit,
        sent: false,
        at: p,
        to: To::Rest,
        line: (p, p, 0.0, 0.0),
        by: 0,
        x0: 0.0,
        bends: 0,
        spot,
        was: spot,
        moved: 0.0,
        bump: f64::NEG_INFINITY,
        side,
        boom: None,
    }
}

/// The mine sets off from where it is to `to`, there on beat `x1`.
fn glide(f: &mut Fight, k: usize, s: &mut Mine, to: V2, x: f64, x1: f64) {
    let beat = f.rules.beat;
    s.line = (s.at, to, x, x1);
    let data = vec![
        fv(s.at[0]),
        fv(s.at[1]),
        fv(to[0]),
        fv(to[1]),
        fv(s.t0 + x * beat),
        fv(s.t0 + x1 * beat),
        iv(s.by),
    ];
    f.ev("kcm_glide", k as i64, data);
}

/// Where the mine meets the enemy, `beats` from now.
fn meets(f: &Fight, k: usize, s: &Mine, beats: f64) -> V2 {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let ahead = lead(f, s.at, o, beats.max(0.0) * f.rules.beat);
    let foe = inside(f, geom::add(foe, geom::scale(ahead, 0.9)), radius(f, o));
    let gap = geom::sub(foe, s.at);
    let far = (geom::norm(gap) - ROUND - 0.5 * radius(f, o)).max(0.0);
    geom::add(s.at, geom::scale(unit(gap), far))
}

/// A new leg: to the enemy or the tug.
fn send(f: &mut Fight, k: usize, s: &mut Mine, to: To, by: i64, x: f64) {
    (s.to, s.by, s.x0, s.bends) = (to, by, x, 0);
    let x1 = x + LEG;
    let q = if to == To::Enemy {
        meets(f, k, s, LEG)
    } else {
        // (to where its ball is, if somebody has carried that off)
        let tug = if stopped(f, k) { f.balls[k].p } else { s.spot };
        geom::add(tug, geom::scale(unit(geom::sub(s.at, tug)), BOW + ROUND))
    };
    // three toots: it is going to be loud
    if s.lit == 3 && to == To::Enemy {
        toot(f, k, 3, s.t0 + x * f.rules.beat);
        let away = unit(geom::sub(s.spot, f.balls[1 - k].p));
        // astern, or past it where the ropes are near
        let to = geom::add(s.spot, geom::scale(away, BACKS));
        move_to(f, k, s, to, x);
    }
    glide(f, k, s, q, x, x1);
}

/// The tug goes to another place (a beat's way at most).
fn move_to(f: &Fight, k: usize, s: &mut Mine, to: V2, x: f64) {
    s.was = tug_at(s, x);
    s.spot = inside(f, to, radius(f, k) + 0.35);
    s.moved = x;
}

/// Where the tug is on beat `x`, without its bumps.
fn tug_at(s: &Mine, x: f64) -> V2 {
    between(s.was, s.spot, smooth((x - s.moved) / 0.85))
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Mine, _dt: f64, torn: bool) -> Option<Mine> {
    let (o, beat) = (1 - k, f.rules.beat);
    let x = (f.t - s.t0) / beat + 1e-9;
    place(f, k, &s, x);
    if let Some(x1) = s.boom {
        let down = torn || x >= x1 + AFTER;
        return if down && f.brain.cbclar[k].flight.is_none() {
            done(f, k, s.t0, Slot::Unlock1, AGAIN[0]);
            f.ev("kcm_end", k as i64, vec![]);
            None
        } else {
            Some(s)
        };
    }
    if !s.sent && s.visit < 2 && x >= COMES.0 {
        s.sent = true;
        let to = geom::add(s.spot, geom::scale(unit(geom::sub(f.balls[o].p, s.spot)), BOW + ROUND));
        let to = inside(f, to, ROUND);
        glide(f, k, &mut s, to, COMES.0, COMES.1);
    }
    if !s.sent && x >= THROWN {
        s.sent = true;
        s.lit = 3;
        send(f, k, &mut s, To::Enemy, 0, BUMP - LEG);
        // (it comes off the rope a little early: it has further to go)
        s.x0 = THROWN;
        let q = s.line.1;
        glide(f, k, &mut s, q, THROWN, BUMP);
    }
    if s.sent {
        let (a, b, x0, x1) = s.line;
        s.at = between(a, b, clamp((x - x0) / (x1 - x0).max(1e-6), 0.0, 1.0));
    }
    if s.sent && s.to == To::Rest && x >= BUMP {
        touch(f, k, &mut s, BUMP, 1);
        return Some(s);
    }
    if s.to == To::Enemy && s.bends < BENDS.len() {
        let (x0, x1) = (s.x0, s.line.3);
        if x >= x0 + BENDS[s.bends] * (x1 - x0) {
            s.bends += 1;
            let q = meets(f, k, &s, x1 - x);
            glide(f, k, &mut s, q, x, x1);
            if s.lit == 3 && s.bends == BENDS.len() {
                tells::publish(f, k, tells::Shape::Circle { c: q, r: 0.6 }, s.t0 + x1 * beat);
            }
        }
    }
    if s.sent && s.to != To::Rest && x >= s.line.3 {
        let x1 = s.line.3;
        match s.to {
            To::Tug if dist(f.balls[k].p, s.at) < BOW + ROUND + FETCH => touch(f, k, &mut s, x1, 1),
            To::Tug if x1 >= FUSE => boom(f, k, &mut s, x1, 0),
            To::Tug => {
                // it is not where it was: after it
                let by = s.by;
                send(f, k, &mut s, To::Tug, by, x1);
            }
            To::Enemy if near(f, k, &s) => {
                let hard = s.lit < 3 && f.rng.random() < BACK_HARD;
                touch(f, k, &mut s, x1, if hard { 3 } else { 2 });
            }
            To::Enemy => {
                // past it, on to the ropes
                let (a, b, ..) = s.line;
                let way = if dist(a, b) > 0.05 { unit(geom::sub(b, a)) } else { D };
                let room = to_rope(f, s.at, way, ROUND);
                let to = geom::add(s.at, geom::scale(way, room.min(3.0)));
                s.to = To::Ropes;
                glide(f, k, &mut s, to, x1, x1 + STRAY);
            }
            _ => {
                if x1 >= FUSE {
                    boom(f, k, &mut s, x1, 0);
                } else {
                    send(f, k, &mut s, To::Tug, 3, x1);
                }
            }
        }
    }
    Some(s)
}

/// Whether the mine touches the enemy where they are.
fn near(f: &Fight, k: usize, s: &Mine) -> bool {
    let o = 1 - k;
    let b = &f.balls[o];
    !(b.held || b.carried || gone(f, o)) && dist(b.p, s.at) < ROUND + radius(f, o) + HORNS
}

/// Where the tug waits for it to come back: a little to one side, and as far from the enemy as a throw should be.
fn aside(f: &mut Fight, k: usize, s: &mut Mine) -> V2 {
    s.side = -s.side;
    let foe = f.balls[1 - k].p;
    let line = unit(geom::sub(s.spot, foe));
    let p = post(f);
    let good = |q: V2| dist(q, foe).min(THROW) + 0.5 * dist(q, p).min(1.6);
    let mut best = (f64::MIN, s.spot);
    for a in [1.3, 0.8, 0.4, 0.0, -0.4, -0.8, -1.3, -2.0] {
        let q = geom::add(s.spot, geom::scale(rot(line, s.side * a), ASIDE));
        let q = inside(f, q, radius(f, k) + 0.35);
        let g = good(q);
        if g > best.0 + 0.05 {
            best = (g, q);
        }
    }
    best.1
}

/// Somebody touches it on beat `x`: 1 the tug, 2 the enemy, 3 the enemy, hard.
fn touch(f: &mut Fight, k: usize, s: &mut Mine, x: f64, by: i64) {
    let o = 1 - k;
    s.lit = (s.lit + if by == 3 { 2 } else { 1 }).min(4);
    let at = s.at;
    f.ev("kcm_touch", k as i64, vec![fv(at[0]), fv(at[1]), iv(by), iv(s.lit)]);
    if by == 1 {
        s.bump = x;
    }
    if s.lit >= 4 {
        boom(f, k, s, x, if by == 1 { 1 } else { 2 });
        return;
    }
    if by == 1 {
        // on to the enemy, and the tug makes room for the way back
        let to = aside(f, k, s);
        move_to(f, k, s, to, x + 0.2);
        send(f, k, s, To::Enemy, 1, x);
    } else {
        let foe = f.balls[o].p;
        hit(f, k, DMG_TOUCH, "mine_touch", foe, false);
        send(f, k, s, To::Tug, 2, x);
    }
}

/// It goes up: with the tug (1), the enemy (2), nobody (0), and whoever else is too near.
fn boom(f: &mut Fight, k: usize, s: &mut Mine, x: f64, on: i64) {
    let (o, beat) = (1 - k, f.rules.beat);
    let at = s.at;
    let whole = |f: &Fight, i: usize| {
        let b = &f.balls[i];
        !(b.held || b.carried || gone(f, i))
    };
    let mine = on == 1 || on != 2 && dist(f.balls[k].p, at) < WIDE || on == 2 && dist(f.balls[k].p, at) < 1.0;
    let theirs = whole(f, o) && (on == 2 || dist(f.balls[o].p, at) < WIDE);
    let down = f.t + AIR * beat;
    let who = i64::from(mine) + 2 * i64::from(theirs);
    s.boom = Some(x);
    f.ev("kcm_boom", k as i64, vec![fv(at[0]), fv(at[1]), iv(who), fv(down)]);
    if theirs {
        let foe = f.balls[o].p;
        let takes = free(f, o);
        let out = geom::sub(foe, at);
        let out = if geom::norm(out) > 0.05 {
            unit(out)
        } else {
            unit(geom::sub(foe, s.spot))
        };
        // away from the column, but not only along the ropes
        let way = if to_rope(f, foe, out, radius(f, o)) > 1.0 {
            out
        } else {
            unit(geom::scale(foe, -1.0))
        };
        let way = astray(f, way, 0.5);
        if hit(f, k, DMG_BOOM, "mine", foe, true) && f.winner.is_none() {
            pacing::flung(f, o);
            if takes {
                take(f, k, foe, 6, 0.0);
                let far = to_rope(f, foe, way, radius(f, o)).min(FAR);
                let to = geom::add(foe, geom::scale(way, far));
                launch(f, k, to, AIR * beat, HIGH, 6, 1.0, 0.0, KNOCK);
            } else {
                f.knock(o, way, 1.5);
            }
        }
    }
    if mine && f.winner.is_none() {
        let me = f.balls[k].p;
        let dmg = DMG_SELF * f.rng.uniform(1.0 - TAME, 1.0 + TAME);
        f.damage(o, k, dmg, "mine", me, 0);
        let back = unit(geom::sub(me, at));
        let to = geom::add(s.spot, geom::scale(back, 0.8));
        move_to(f, k, s, to, x);
    }
}

/// The tug heaves, bumps, backs off; its bow follows the mine.
fn place(f: &mut Fight, k: usize, s: &Mine, x: f64) {
    if x < HEAVES {
        heave(f, k, x, s.from, s.base);
        return;
    }
    let look = if x < COMES.1 - 0.4 || s.boom.is_some() {
        f.balls[1 - k].p
    } else {
        s.at
    };
    let p = tug_at(s, x);
    // a bump: a short run up, and back
    let next = if s.to == To::Rest { BUMP } else { s.line.3 };
    let mine = s.sent && s.boom.is_none() && matches!(s.to, To::Rest | To::Tug);
    let run = if mine { smooth((x - next + 0.3) / 0.3) } else { 0.0 };
    let back = 1.0 - smooth((x - s.bump) / 0.45);
    let way = unit(geom::sub(look, p));
    stand(f, k, geom::add(p, geom::scale(way, 0.3 * run.max(back) - 0.1 * run)));
    let st = &mut f.brain.cbclar[k];
    st.look = Some(ang(way));
    st.slack += (0.7 - st.slack) * 0.02;
}

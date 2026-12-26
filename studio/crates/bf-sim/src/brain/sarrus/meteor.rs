//! SARRUSOPHONE's low special, **METEOR SNACK**: the rock that ended the dinosaurs comes back for this one. A whistle,
//! a strip of shadow; the T. rex stomps in between the rock and the enemy, plants its feet, opens its jaws as wide as
//! they go and CATCHES it. The rock ploughs it back across the ring, the enemy swept along into the ropes. Dust; and
//! when it clears, a T. rex with a burning meteor in its teeth. CRUNCH (a ring of embers), GULP, and at each THUMP of a
//! heart it has not had for sixty-six million years it grows back: hips and ribs, legs and tail, neck and skull, and
//! last of all its tiny arms. It opens an eye and ROARS. From then on it is alive ([`State::alive`](super::State)).
//!
//! While it lasts the T. rex cannot be moved or stunned, takes a third of every hit and cannot be knocked out.
//!
//! Events: `sx_whistle` (the way the rock comes x, y, where it is caught x, y, when), `sx_plant` (when it is caught),
//! `sx_catch` (from x, y, to x, y, until when it is pushed), `sx_sweep` (x, y: the enemy caught up in it), `sx_still`
//! (the dust: until when), `sx_crunch` (x, y, its turn), `sx_ember` (x, y: one hit), `sx_gulp` (when it is down),
//! `sx_thump` (which, 0 to 3), `sx_eye`, `sx_alive`, `sx_roar`. Hits: `meteor`, `ember`.

use bf_core::dmath;

use super::{TUNE, U, ang, between, dirv, face, fling, fv, inside, iv, tells, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from the start: its two strides land, it plants its feet, the catch, the end of the push, the dust clears,
/// the crunch, the gulp, the four heartbeats, the eye, the roar, the end.
const WALK: [f64; 2] = [1.0, 2.0];
const CATCH: f64 = 3.0;
const HALT: f64 = 4.25;
const CLEAR: f64 = 6.0;
const CRUNCH: f64 = 8.0;
const GULP: f64 = 9.0;
const THUMP: [f64; 4] = [10.0, 11.0, 12.0, 12.75];
const EYE: f64 = 13.0;
const ROAR: f64 = 13.5;
const END: f64 = 15.0;
/// How long the catch hangs still before it is pushed (beats).
const FREEZE: f64 = 0.3;
/// How far it is pushed back at most, and how near its path the enemy is swept along.
const SHOVE: f64 = 2.6;
const SWEEP: f64 = 1.25;
/// How far in front of the enemy it plants itself.
const GUARD: f64 = 1.7;
/// How much of a hit counts while it lasts, and the biggest hit it must survive (of 100, before the fight's scale).
const TOUGH: f64 = 0.33;
const BIGGEST: f64 = 45.0;
/// Embers of the crunch, how fast they fly and how long (units a second, beats).
pub const EMBERS: usize = 10;
pub const EMBER_V: f64 = 5.0;
pub const EMBER_BEATS: f64 = 1.3;
const DMG_SHOVE: f64 = 12.0 * TUNE;
const KNOCK_SHOVE: f64 = 1.4;
const DMG_EMBER: f64 = 2.0 * TUNE;

/// The meteor.
#[derive(Clone, Debug)]
pub struct Meteor {
    t0: f64,
    /// The way the rock flies, where it is caught, where the push ends.
    way: V2,
    at: V2,
    to: V2,
    walked: usize,
    caught: bool,
    swept: bool,
    halted: bool,
    /// The embers: from where, turned how far, how many have hit.
    crunch: Option<(V2, f64, usize)>,
    gulped: bool,
    thumps: usize,
    eye: bool,
    roared: bool,
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    super::stop(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    // across the screen, from its own side to the enemy's, with room to be pushed
    let across = geom::dot(geom::sub(foe, me), U);
    let lim = f.rules.a - 0.7;
    let score = |w: V2, bias: f64| {
        let at = inside(f, geom::sub(foe, geom::scale(w, GUARD)), 0.7);
        let to = inside(f, geom::add(at, geom::scale(w, SHOVE)), 0.7);
        geom::norm(geom::sub(to, at)) + bias
    };
    let right = U;
    let left = geom::scale(U, -1.0);
    let way = if score(right, 0.5 * across.signum()) >= score(left, -0.5 * across.signum()) {
        right
    } else {
        left
    };
    let mut at = inside(f, geom::sub(foe, geom::scale(way, GUARD)), 0.7);
    // no further than two strides go
    let q = geom::sub(at, me);
    let d = geom::norm(q);
    if d > 3.2 {
        at = geom::add(me, geom::scale(q, 3.2 / d));
    }
    let mut to = geom::add(at, geom::scale(way, SHOVE));
    // it stops at the ropes, on its line
    for ax in 0..2 {
        if to[ax].abs() > lim {
            let over = (to[ax].abs() - lim) / way[ax].abs().max(1e-6);
            to = geom::sub(to, geom::scale(way, over));
        }
    }
    f.brain.sarrus[k].meteor = Some(Meteor {
        t0: t,
        way,
        at,
        to,
        walked: 0,
        caught: false,
        swept: false,
        halted: false,
        crunch: None,
        gulped: false,
        thumps: 0,
        eye: false,
        roared: false,
    });
    let t1 = t + CATCH * beat;
    f.ev(
        "sx_whistle",
        k as i64,
        vec![fv(way[0]), fv(way[1]), fv(at[0]), fv(at[1]), fv(t1)],
    );
    let from = geom::sub(at, geom::scale(way, 3.0));
    let shape = tells::Shape::Line {
        p0: from,
        u: way,
        len: 3.0 + SHOVE,
        half: 0.6,
    };
    tells::publish(f, k, shape, t1);
}

/// Where ember `i` of a crunch at `from`, turned by `a0`, is after `secs`.
pub fn ember(from: V2, a0: f64, i: usize, secs: f64) -> V2 {
    let a = a0 + dmath::TAU * i as f64 / EMBERS as f64;
    geom::add(from, geom::scale(dirv(a), 0.5 + EMBER_V * secs))
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut s) = f.brain.sarrus[k].meteor.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let x = (t - s.t0) / beat + 1e-9;
    // nothing moves it, stuns it or knocks it out
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |d| d[o]);
    let b = &mut f.balls[k];
    b.stun = 0.0;
    b.boost = 0.0;
    b.slow = 0.0;
    b.walking = true;
    b.guard = (b.guard * TOUGH).min(((b.hp - 1.0) / (BIGGEST * scale).max(1e-6)).max(0.0));
    let me = b.p;
    let up = geom::scale(s.way, -1.0);
    super::tread(f, k);
    // between the rock and the enemy, facing the rock
    if s.walked < 2 && x >= s.walked as f64 {
        let to = if s.walked == 0 { between(me, s.at, 0.5) } else { s.at };
        super::set_out(f, k, to, s.t0 + WALK[s.walked] * beat, false);
        s.walked += 1;
        if s.walked == 2 {
            f.ev("sx_plant", k as i64, vec![fv(s.t0 + CATCH * beat)]);
        }
    }
    if x < CLEAR || !s.gulped {
        face(f, k, ang(up), 8.0, dt);
    }
    if !s.caught && x >= CATCH {
        s.caught = true;
        f.balls[k].p = s.at;
        f.ev(
            "sx_catch",
            k as i64,
            vec![
                fv(s.at[0]),
                fv(s.at[1]),
                fv(s.to[0]),
                fv(s.to[1]),
                fv(s.t0 + HALT * beat),
            ],
        );
    }
    if s.caught && !s.halted {
        // pushed back, its feet ploughing
        let u = ((x - CATCH - FREEZE) / (HALT - CATCH - FREEZE)).clamp(0.0, 1.0);
        let p = between(s.at, s.to, 1.0 - (1.0 - u) * (1.0 - u));
        f.balls[k].p = p;
        let foe = f.balls[o].p;
        let q = geom::sub(foe, p);
        let on = !s.swept && u > 0.0 && geom::norm(q) < SWEEP + radius(f, o) - 0.1 && geom::dot(q, s.way) > -0.3;
        if on && !f.balls[o].held {
            s.swept = true;
            let at = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
            f.ev("sx_sweep", k as i64, vec![fv(at[0]), fv(at[1])]);
            let w = unit(geom::add(s.way, geom::scale(unit(q), 0.35)));
            if f.damage(k, o, DMG_SHOVE, "meteor", at, 0) {
                fling(f, o, w, KNOCK_SHOVE);
            }
        }
        if u >= 1.0 {
            s.halted = true;
            f.ev("sx_still", k as i64, vec![fv(s.t0 + CLEAR * beat)]);
        }
    }
    // its feet are planted: an enemy that gives no way either (a dash, a rolling drum) does not press it out through the
    // ropes. Something that holds it carries it, and it stands where it was let go.
    if x >= WALK[1] && (s.halted || !s.caught) && f.brain.sarrus[k].stride.is_none() {
        let feet = if s.halted { &mut s.to } else { &mut s.at };
        if super::stopped(f, k) {
            *feet = inside(f, f.balls[k].p, 0.7);
        } else {
            f.balls[k].p = *feet;
        }
    }
    if s.crunch.is_none() && x >= CRUNCH {
        let from = geom::add(f.balls[k].p, geom::scale(up, 1.0));
        // one of them straight at the enemy
        let a0 = ang(geom::sub(f.balls[o].p, from));
        s.crunch = Some((from, a0, 0));
        f.ev("sx_crunch", k as i64, vec![fv(from[0]), fv(from[1]), fv(a0)]);
    }
    if let Some((from, a0, hits)) = s.crunch
        && hits < 1
        && x < CRUNCH + EMBER_BEATS
    {
        let secs = t - (s.t0 + CRUNCH * beat);
        let foe = f.balls[o].p;
        let near = (0..EMBERS).find(|&i| geom::norm(geom::sub(ember(from, a0, i, secs), foe)) < radius(f, o) + 0.1);
        if let Some(i) = near
            && !f.balls[o].held
        {
            let at = ember(from, a0, i, secs);
            if f.damage(k, o, DMG_EMBER, "ember", at, 0) {
                f.ev("sx_ember", k as i64, vec![fv(at[0]), fv(at[1])]);
                f.knock(o, dirv(a0 + dmath::TAU * i as f64 / EMBERS as f64), 0.5);
            }
            s.crunch = Some((from, a0, hits + 1));
        }
    }
    if !s.gulped && x >= GULP {
        s.gulped = true;
        f.ev("sx_gulp", k as i64, vec![fv(s.t0 + THUMP[0] * beat)]);
    }
    while s.thumps < 4 && x >= THUMP[s.thumps] {
        f.ev("sx_thump", k as i64, vec![iv(s.thumps as i64)]);
        s.thumps += 1;
        if s.thumps == 2 {
            super::bones(f, k, super::MOST);
        }
    }
    if !s.eye && x >= EYE {
        s.eye = true;
        f.ev("sx_eye", k as i64, Vec::new());
    }
    if s.gulped && x >= THUMP[3] {
        face(f, k, ang(geom::sub(f.balls[o].p, f.balls[k].p)), 9.0, dt);
    }
    if !s.roared && x >= ROAR {
        s.roared = true;
        f.brain.sarrus[k].alive = true;
        f.brain.sarrus[k].crit = true;
        f.ev("sx_alive", k as i64, Vec::new());
        f.ev("sx_roar", k as i64, Vec::new());
    }
    if x >= END {
        f.balls[k].walking = false;
        let s = &mut f.brain.sarrus[k];
        s.t_done = t;
        s.hp = f.balls[k].hp;
        return;
    }
    f.brain.sarrus[k].meteor = Some(s);
}

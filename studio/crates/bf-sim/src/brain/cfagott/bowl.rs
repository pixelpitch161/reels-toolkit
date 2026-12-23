//! FISHBOWL, the plumber's level-2 special (form 1's WATER KEY): every fighter is a glass ball, so the plumber fills the
//! enemy up. Three taps of the crook over it (beats 0, 1, 2), a goldfish (3); the enemy swims on, slow, and slops from
//! side to side, and whoever keeps a fish gets the glass tapped (5, 6). Then the wrench: CLONK (8, or one of the
//! two beats after it), a hole in the glass, and the water leaves by one side and drives it round the ring off two
//! ropes. If the wrench never finds it, it slops empty by itself (11).
//!
//! The enemy keeps its own will until the CLONK: nothing here holds it before.
//!
//! Events (all of fighter `k`): `cfa_start` (x, y); `cfa_tap` (which, x, y): a third of it is full; `cfa_fish` (x, y);
//! `cfa_tink` (which, 1 if it hit, x, y); `cfa_wind` (when the blow falls); `cfa_clonk` (1 if it hit, x, y, the hole's
//! way x, y); `cfa_bump` (which, x, y, the rope's way x, y); `cfa_out` (x, y, 1 driven round, 0 slopped empty); `cfa_end`.
//!
//! Hits: `tink`, `clonk`, `bump`, `slop`.

use super::{
    Does, FAR, HOLD, Is, NEAR, STROLL, aloft, ang, between, carry, clamp, dirv, dist, done, fv, go, guess, hindered,
    inside, iv, jaws, now, point, rolled, seize, takeable, throw, when, width,
};
use crate::brain::{tells, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// How near it must be to fill the enemy, how near it goes, how fast it runs beside it.
const POURS: f64 = 3.6;
const BESIDE: f64 = 1.95;
const TRACK: f64 = 4.8;
/// It never stands still beside its fishbowl: it strolls round it, always so far ahead (radians), at this pace.
const AHEAD: f64 = 0.45;
const ROUNDS: f64 = 1.9;
/// How slow a third of the water makes the enemy, two thirds, all of it.
const SLOW: [f64; 3] = [0.82, 0.7, 0.58];
/// How hard the water in it pushes it from side to side (units a second), and how often (a beat).
const LURCH: f64 = 0.9;
const SWING: f64 = 0.5;
/// The beats of the taps on the glass, and how near it must be.
const TINKS: [f64; 2] = [5.0, 6.0];
const TINK: f64 = 2.35;
/// The beat of the CLONK, how many more it has, and the beat on which the water goes by itself.
const CLONK: f64 = 8.0;
const TRIES: i64 = 3;
const DRY: f64 = 11.0;
/// The way round: how long (beats), how fast at first and at last (units a second), how much it curves (radians a beat).
const ROUND: f64 = 1.8;
const V0: f64 = 9.5;
const V1: f64 = 6.5;
const CURVE: f64 = 1.5;
/// The phrases go on this many beats after it began.
const LONG: i64 = 12;

const DMG_TINK: f64 = 0.8 * super::TUNE;
const DMG_CLONK: f64 = 7.0 * super::TUNE;
const DMG_BUMP: f64 = 1.6 * super::TUNE;
const DMG_SLOP: f64 = 3.0 * super::TUNE;

/// The round trip.
#[derive(Clone, Copy, Debug)]
struct Trip {
    /// The beat it began on, the way it flies, which way it curves, ropes so far.
    x0: f64,
    th: f64,
    bend: f64,
    ropes: i64,
}

/// A FISHBOWL under way.
#[derive(Clone, Debug)]
pub(super) struct Bowl {
    x0: f64,
    /// Thirds full, whether the fish is in, how many times it has tapped the glass and swung.
    full: usize,
    fish: bool,
    tinks: usize,
    tries: i64,
    trip: Option<Trip>,
    /// Which way it strolls round the bowl.
    way: f64,
    /// The water is out.
    dry: bool,
}

impl Bowl {
    /// Whether there is water in the enemy.
    pub(super) fn wet(&self) -> bool {
        self.full > 0 && !self.dry
    }
}

/// It begins, on a bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let x0 = now(f, k).round();
    // round the enemy by the way that leads to the middle
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let q = geom::sub(foe, me);
    let way = if q[0] * me[1] - q[1] * me[0] > 0.0 { -1.0 } else { 1.0 };
    f.brain.cfagott[k].bowl = Some(Bowl {
        x0,
        full: 0,
        fish: false,
        tinks: 0,
        tries: 0,
        trip: None,
        way,
        dry: false,
    });
    f.ev("cfa_start", k as i64, vec![fv(foe[0]), fv(foe[1])]);
}

fn end(f: &mut Fight, k: usize, x0: f64) {
    let s = &mut f.brain.cfagott[k];
    s.bowl = None;
    if s.foe_is == Is::Bowl {
        s.foe_is = Is::Free;
    }
    f.ev("cfa_end", k as i64, vec![]);
    done(f, k, x0 as i64 + LONG);
}

/// The enemy had it before there was a drop in the glass (both their specials can start on one beat): it is over at once, and
/// comes again as soon as it can, once.
fn put_off(f: &mut Fight, k: usize, x0: f64) {
    end(f, k, x0 + 4.0 - LONG as f64);
    if !std::mem::replace(&mut f.brain.cfagott[k].again, true) {
        f.brain.cfagott[k].t_done = f64::NEG_INFINITY;
        f.balls[k].ready[0] = Some(f.t);
    }
}

/// The fighter's step while it lasts.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut b) = f.brain.cfagott[k].bowl.take() else {
        return;
    };
    let s = now(f, k) - b.x0;
    if b.wet() && b.trip.is_none() {
        slosh(f, k, &b, s);
    }
    if b.trip.is_some() {
        round(f, k, &mut b, s, dt);
    } else if s < 3.0 {
        pour(f, k, &mut b, s, dt);
    } else if !b.dry {
        after(f, k, &mut b, s, dt);
    } else if !hindered(f, k) {
        f.brain.cfagott[k].does = Does::Shrugs;
        let (w, me, foe) = (width(f, k), f.balls[k].p, f.balls[1 - k].p);
        jaws(f, k, w, NEAR, dt);
        go(f, k, between(me, foe, 0.3), STROLL * 0.6, dt);
    }
    let over = b.dry && b.trip.is_none() && s >= CLONK + 3.0;
    let (x0, nothing) = (b.x0, b.dry && b.full == 0);
    f.brain.cfagott[k].bowl = Some(b);
    if nothing {
        put_off(f, k, x0);
    } else if over {
        end(f, k, x0);
    }
}

/// The water in the enemy: it is slow, and the water's weight pushes it from one side to the other.
fn slosh(f: &mut Fight, k: usize, b: &Bowl, s: f64) {
    let o = 1 - k;
    if f.brain.cfagott[k].foe_is == Is::Free {
        f.brain.cfagott[k].foe_is = Is::Bowl;
    }
    let mult = SLOW[b.full.clamp(1, 3) - 1];
    let ball = &mut f.balls[o];
    if ball.slow <= 0.05 || ball.slow_mult > mult {
        ball.slow = ball.slow.max(0.1);
        ball.slow_mult = mult;
    }
    let free = !(ball.held || ball.grabbed || ball.air || ball.walking || ball.hopper || ball.anc.is_some());
    if free && geom::norm(ball.v) > 1e-9 {
        let u = unit(ball.v);
        let side = [-u[1], u[0]];
        let push = LURCH * bf_core::dmath::sin(s * SWING * std::f64::consts::TAU) * b.full as f64 / 3.0;
        let p = geom::add(ball.p, geom::scale(side, push * f.rules.dt));
        f.balls[o].p = inside(f, p, radius(f, o));
    }
}

/// Where it goes to stay `far` from the bowl, which is at `to`: a little further round it, and back the other way when it
/// comes to the ropes.
fn stroll(f: &Fight, k: usize, b: &mut Bowl, to: V2, far: f64) -> V2 {
    let a = ang(geom::sub(f.balls[k].p, to));
    let spot = |way: f64| geom::add(to, geom::scale(dirv(a + way * AHEAD), far));
    let lim = f.rules.a - radius(f, k) - 0.03;
    let off = |p: V2| p[0].abs() > lim || p[1].abs() > lim;
    if off(spot(b.way)) && !off(spot(-b.way)) {
        b.way = -b.way;
    }
    spot(b.way)
}

/// Beats 0 to 3: it runs beside the enemy and holds its crook over it.
fn pour(f: &mut Fight, k: usize, b: &mut Bowl, s: f64, dt: f64) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    if !hindered(f, k) {
        let me = f.balls[k].p;
        let to = guess(f, o, 0.2);
        let spot = stroll(f, k, b, to, BESIDE);
        let pace = if dist(me, to) < BESIDE + 0.5 { ROUNDS } else { TRACK };
        go(f, k, spot, pace, dt);
        point(f, k, ang(geom::sub(foe, me)), 12.0, dt);
        jaws(f, k, 0.4, NEAR, dt);
        f.brain.cfagott[k].does = Does::Fills;
    }
    let due = b.full as f64;
    // (a tap that could not reach it comes as soon as it can)
    if b.full < 3 && s >= due - 1e-6 && dist(f.balls[k].p, foe) < POURS && !hindered(f, k) {
        b.full += 1;
        f.ev("cfa_tap", k as i64, vec![iv(b.full as i64), fv(foe[0]), fv(foe[1])]);
    }
}

/// The fish is in; it swims about, the glass gets tapped, and the wrench comes.
fn after(f: &mut Fight, k: usize, b: &mut Bowl, s: f64, dt: f64) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if b.full == 0 {
        // it never got near enough: there is nothing to empty
        b.dry = true;
        f.ev("cfa_out", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(0)]);
        return;
    }
    if !b.fish {
        b.fish = true;
        b.full = 3;
        f.ev("cfa_fish", k as i64, vec![fv(foe[0]), fv(foe[1])]);
    }
    if s >= DRY {
        b.dry = true;
        f.brain.cfagott[k].foe_is = Is::Free;
        let dmg = rolled(f, DMG_SLOP);
        f.damage(k, o, dmg, "slop", foe, 0);
        f.ev("cfa_out", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(0)]);
        return;
    }
    let able = !hindered(f, k);
    let next = CLONK + b.tries as f64;
    let q = geom::sub(foe, me);
    let d = geom::norm(q);
    if s < CLONK - 1.4 {
        let tap = TINKS.get(b.tinks).copied().unwrap_or(f64::MAX);
        if s >= tap - 1e-6 {
            let edge = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
            let hit = able && d < TINK && f.damage(k, o, DMG_TINK, "tink", edge, b.tinks as i64);
            f.ev(
                "cfa_tink",
                k as i64,
                vec![iv(b.tinks as i64), iv(i64::from(hit)), fv(edge[0]), fv(edge[1])],
            );
            b.tinks += 1;
        }
        if able {
            let near = tap - s < 1.2 || s - (tap - 1.0) < 0.35;
            f.brain.cfagott[k].does = if near { Does::Peers } else { Does::Walks };
            let to = guess(f, o, 0.15);
            let far = if near { 1.75 } else { 2.5 };
            let spot = stroll(f, k, b, to, far);
            let pace = match near {
                true if dist(me, to) < far + 0.4 => ROUNDS,
                true => 3.4,
                false => STROLL,
            };
            go(f, k, spot, pace, dt);
            point(f, k, ang(q), 10.0, dt);
            jaws(f, k, 0.4, NEAR, dt);
        }
        return;
    }
    if b.tries >= TRIES {
        // it has swung itself tired
        if able {
            f.brain.cfagott[k].does = Does::Shrugs;
        }
        return;
    }
    let left = (next - s) * f.rules.beat;
    if left > 1e-6 {
        if !able {
            return;
        }
        let was = s - dt / f.rules.beat;
        if was < next - 0.7 && s >= next - 0.7 {
            let t = when(f, k, b.x0 + next);
            f.ev("cfa_wind", k as i64, vec![fv(t)]);
            let c = guess(f, o, left);
            tells::publish(f, k, tells::Shape::Circle { c, r: 0.6 }, t);
        }
        let to = guess(f, o, left.min(0.25));
        let u = unit(geom::sub(me, to));
        go(f, k, geom::add(to, geom::scale(u, HOLD)), 5.2, dt);
        point(f, k, ang(geom::sub(to, me)), 14.0, dt);
        jaws(f, k, 0.5, clamp(d, NEAR, FAR), dt);
        f.brain.cfagott[k].does = if next - s > 0.16 { Does::Winds } else { Does::Swings };
        return;
    }
    b.tries += 1;
    let edge = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
    let free = takeable(f, o) && !aloft(f, k);
    let near = able && d < FAR + 0.45;
    let dmg = rolled(f, DMG_CLONK);
    let hit = near && f.damage(k, o, dmg, "clonk", edge, 0);
    // the hole is on the plumber's side: the water shoots at it, and the enemy goes the other way
    let hole = geom::scale(unit(q), -1.0);
    f.ev(
        "cfa_clonk",
        k as i64,
        vec![iv(i64::from(hit)), fv(edge[0]), fv(edge[1]), fv(hole[0]), fv(hole[1])],
    );
    if !hit {
        return;
    }
    if !free {
        // nothing can drive this one round: it just runs dry
        b.dry = true;
        f.brain.cfagott[k].foe_is = Is::Free;
        f.ev("cfa_out", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(0)]);
        return;
    }
    seize(f, o);
    f.brain.cfagott[k].foe_is = Is::Round;
    f.brain.cfagott[k].flight = None;
    let bend = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    b.trip = Some(Trip {
        x0: b.x0 + s,
        th: ang(q) + f.rng.uniform(-0.45, 0.45),
        bend: bend * f.rng.uniform(0.6, 1.3),
        ropes: 0,
    });
}

/// Its own water drives the enemy round the ring.
fn round(f: &mut Fight, k: usize, b: &mut Bowl, s: f64, dt: f64) {
    let o = 1 - k;
    let Some(mut t) = b.trip else { return };
    if !hindered(f, k) {
        f.brain.cfagott[k].does = Does::Peers;
        let q = geom::sub(f.balls[o].p, f.balls[k].p);
        point(f, k, ang(q), 6.0, dt);
    }
    let u = (b.x0 + s - t.x0) / ROUND;
    let lost = !f.balls[o].held || f.balls[o].grabbed || f.balls[o].smashed > 0.0;
    let v = V0 + (V1 - V0) * clamp(u, 0.0, 1.0);
    if u >= 1.0 || lost {
        b.trip = None;
        b.dry = true;
        let p = f.balls[o].p;
        f.brain.cfagott[k].foe_is = Is::Free;
        if !lost {
            throw(f, k, dirv(t.th), v * 0.8, 0.0, 0.0, 0.4, -1, false);
        }
        f.ev("cfa_out", k as i64, vec![fv(p[0]), fv(p[1]), iv(1)]);
        return;
    }
    t.th += t.bend * CURVE * dt / f.rules.beat;
    let lim = f.rules.a - radius(f, o);
    let mut w = dirv(t.th);
    let mut p = geom::add(f.balls[o].p, geom::scale(w, v * dt));
    // round the plumber, not through it
    let me = f.balls[k].p;
    let gap = geom::sub(p, me);
    let room = radius(f, o) + radius(f, k) + 0.05;
    if geom::norm(gap) < room {
        p = geom::add(me, geom::scale(unit(gap), room));
    }
    for c in 0..2 {
        if p[c].abs() > lim && p[c] * w[c] > 0.0 {
            p[c] = clamp(p[c], -lim, lim);
            w[c] = -w[c];
            t.th = ang(w) + f.rng.uniform(-0.25, 0.25);
            let mut n: V2 = [0.0; 2];
            n[c] = p[c].signum();
            t.ropes += 1;
            f.ev(
                "cfa_bump",
                k as i64,
                vec![iv(t.ropes), fv(p[0]), fv(p[1]), fv(n[0]), fv(n[1])],
            );
            if t.ropes <= 3 {
                f.damage(
                    k,
                    o,
                    DMG_BUMP,
                    "bump",
                    geom::add(p, geom::scale(n, radius(f, o))),
                    t.ropes,
                );
            }
        }
    }
    carry(f, o, p, true);
    f.balls[o].boost = 0.0;
    f.brain.cfagott[k].foe_turn += dt * 9.0 * t.bend.signum();
    b.trip = Some(t);
}

//! TENOR SAX, second form, level 2: **MY KIDS!** Three goslings march out from behind it, see the enemy and fall in love:
//! they follow it in a line, on its exact path. The goose fights on. Then it has counted its children: "!", everything
//! holds for half a beat, both wings go up, and it charges once from rope to rope, right through the enemy ([`RAM`]). If it
//! misses, the ropes throw it back for a second pass. An enemy that runs into a gosling on the way brings her at once.
//! The second time there are five, then eight; and from the second time on one of them stays with the enemy for good.
//!
//! Events: `tn_kids`, `tn_peep`, `tn_bang`, `tn_charge`, `tn_ram`, `tn_home`. Hit: `ram`.

use super::{
    State, TUNE, ang, clamp, dirv, fling, fv, halt, inside, iv, next, on_beat, room, stopped, stow, unit, when,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from the start: a gosling can be bumped into, the "!", from the "!" to the charge.
const TOUCHY: f64 = 2.5;
const COUNTED: f64 = 4.0;
const WINGS: f64 = 1.0;
/// Beats the enemy stands and stares at the wings.
const FROZEN: f64 = 0.5;
/// The charge: units a second, how fast it bends after them (radians a second), how near is through them, and how many
/// passes it has.
const FAST: f64 = 7.5;
const BEND: f64 = 1.6;
pub const RAM: f64 = 1.45;
const PASSES: usize = 2;
/// Beats it turns round at the ropes.
const TURN: f64 = 0.5;
const DMG_RAM: f64 = 24.4 * TUNE;
const KNOCK_RAM: f64 = 1.3;
/// How many goslings there are the first, the second and every later time, and the most that stay.
const BROOD: [i64; 3] = [3, 5, 8];
const STAY: i64 = 1;
/// The line of goslings: the first one's distance behind the enemy on its path, and from one to the next (ring units; the
/// picture draws them there), and how near the enemy's middle is a bump.
pub const FIRST: f64 = 1.05;
pub const APART: f64 = 0.42;
const BUMP: f64 = 0.72;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// They follow the enemy; it has not noticed.
    Follow,
    /// Wings up; the charge starts at `t1`.
    Wings { t1: f64 },
    /// Through the ring along `way`, until it is at a rope.
    Charge { way: V2 },
    /// Round at the ropes until `t1`.
    Round { t1: f64 },
}

/// The brood.
#[derive(Clone, Debug)]
pub struct Kids {
    n: i64,
    t0: f64,
    stage: Stage,
    pass: usize,
    /// The enemy's path, the newest place last.
    path: Vec<V2>,
    /// One of them has been bumped into.
    peeped: bool,
}

/// Whether it is charging, or about to: it does nothing else.
pub(super) fn charges(s: &State) -> bool {
    s.kids.as_ref().is_some_and(|q| q.stage != Stage::Follow)
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let n = BROOD[(f.brain.tenor[k].broods as usize).min(BROOD.len() - 1)];
    let (t, foe) = (f.t, f.balls[1 - k].p);
    let bang = when(f, next(f, COUNTED - 0.5) as f64);
    let s = &mut f.brain.tenor[k];
    s.broods += 1;
    s.kids = Some(Kids {
        n,
        t0: t,
        stage: Stage::Follow,
        pass: 0,
        path: vec![foe],
        peeped: false,
    });
    f.ev(
        "tn_kids",
        k as i64,
        vec![iv(n), fv(bang), fv(bang + 3.0 * f.rules.beat)],
    );
}

/// Where the gosling `i` of the line is on the enemy's path, if the path is that long yet.
fn place(path: &[V2], i: i64) -> Option<V2> {
    let mut far = FIRST + APART * i as f64;
    let mut at = *path.last()?;
    for &q in path.iter().rev().skip(1) {
        let d = geom::norm(geom::sub(q, at));
        if d >= far {
            return Some(geom::add(at, geom::scale(unit(geom::sub(q, at)), far)));
        }
        far -= d;
        at = q;
    }
    None
}

pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.tenor[k].kids.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if s.path.last().is_none_or(|q| geom::norm(geom::sub(*q, foe)) > 0.05) {
        s.path.push(foe);
        if s.path.len() > 200 {
            s.path.remove(0);
        }
    }
    let blocked = stopped(f, k);
    match s.stage {
        Stage::Follow => {
            let x = (t - s.t0) / beat;
            let bumped = (0..s.n)
                .filter(|_| (TOUCHY..COUNTED - 0.5).contains(&x))
                .filter_map(|i| place(&s.path, i))
                .find(|p| geom::norm(geom::sub(*p, foe)) < BUMP);
            // (only the first bump, also when something keeps the goose from coming at once)
            if let Some(p) = bumped.filter(|_| !s.peeped) {
                s.peeped = true;
                f.ev("tn_peep", k as i64, vec![fv(p[0]), fv(p[1])]);
            }
            let counted = x >= COUNTED - 0.5 && on_beat(f);
            // it lets go of the enemy first
            let pulling = matches!(f.brain.tenor[k].act, super::Act::Bite { .. });
            if (bumped.is_some() || counted || x > COUNTED + 1.5) && !blocked && !pulling {
                halt(f, k);
                stow(f, k);
                let t1 = when(f, next(f, WINGS - 0.4) as f64);
                f.ev("tn_bang", k as i64, vec![fv(t1)]);
                if super::free(f, o) {
                    super::pluck(f, o);
                    let b = &mut f.balls[o];
                    b.stun = b.stun.max(FROZEN * beat);
                }
                s.stage = Stage::Wings { t1 };
            }
        }
        Stage::Wings { t1 } => {
            f.balls[k].boost = 0.0;
            // it backs off, to have a run at them
            let u = unit(geom::sub(foe, me));
            let q = geom::sub(me, geom::scale(u, 1.4 * dt / beat));
            f.balls[k].p = inside(f, q, radius(f, k));
            f.balls[k].th = ang(u);
            if t + 1e-9 >= t1 && !blocked {
                charge(f, k, &mut s);
            }
        }
        Stage::Round { t1 } => {
            f.balls[k].boost = 0.0;
            f.balls[k].th = ang(geom::sub(foe, me));
            if t + 1e-9 >= t1 && !blocked {
                charge(f, k, &mut s);
            }
        }
        Stage::Charge { way } => {
            let q = geom::sub(foe, me);
            let (d, along) = (geom::norm(q), geom::dot(q, way));
            // it bends after them while they are in front
            let way = if along > 0.6 {
                let turn = geom::wrap(ang(q) - ang(way));
                dirv(ang(way) + clamp(turn, -BEND * dt, BEND * dt))
            } else {
                way
            };
            s.stage = Stage::Charge { way };
            let to = geom::add(me, geom::scale(way, FAST * dt));
            let lim = radius(f, k);
            let wall = room(f, to) <= lim;
            let (to, v) = (inside(f, to, lim), geom::scale(way, f.rules.v));
            let b = &mut f.balls[k];
            b.boost = 0.0;
            b.stun = 0.0;
            b.v = v;
            b.th = ang(way);
            b.p = to;
            let gone = super::gone_from(f, o);
            let hit = !gone && d < RAM && along > -0.2;
            if hit {
                let at = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
                f.ev("tn_ram", k as i64, vec![fv(at[0]), fv(at[1])]);
                let dmg = super::dice(f, DMG_RAM);
                if f.damage(k, o, dmg, "ram", at, 0) {
                    // off the wing it hits: forward, and a little to the side it was on
                    let out = unit(geom::add(way, geom::scale(unit(q), 0.6)));
                    fling(f, o, out, KNOCK_RAM);
                }
                home(f, k);
                return;
            }
            if wall || blocked {
                if s.pass >= PASSES || blocked {
                    home(f, k);
                    return;
                }
                let t1 = when(f, next(f, TURN) as f64).min(t + 1.5 * beat);
                s.stage = Stage::Round { t1 };
            }
        }
    }
    // (the goose moves itself from the "!" on)
    let driven = s.stage != Stage::Follow && !blocked;
    if driven || f.balls[k].carried {
        super::moved(f, k, driven);
    }
    f.brain.tenor[k].kids = Some(s);
}

/// Off it goes, at where they will be.
fn charge(f: &mut Fight, k: usize, s: &mut Kids) {
    s.pass += 1;
    let me = f.balls[k].p;
    let d = geom::norm(geom::sub(f.balls[1 - k].p, me));
    let aim = super::guess(f, k, d / FAST);
    let way = unit(geom::sub(aim, me));
    // to the rope behind them
    let lim = f.rules.a - radius(f, k);
    let far = (0..2)
        .filter(|&ax| way[ax].abs() > 1e-6)
        .map(|ax| (lim * way[ax].signum() - me[ax]) / way[ax])
        .fold(8.0, f64::min)
        .max(0.0);
    let to = geom::add(me, geom::scale(way, far));
    let t1 = f.t + far / FAST;
    s.stage = Stage::Charge { way };
    f.ev(
        "tn_charge",
        k as i64,
        vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(t1), iv(s.pass as i64)],
    );
    super::tells::publish(
        f,
        k,
        super::tells::Shape::Line {
            p0: me,
            u: way,
            len: far,
            half: 0.9,
        },
        t1,
    );
}

/// They all go home, but one that will not.
fn home(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    super::moved(f, k, false);
    let s = &mut f.brain.tenor[k];
    s.kids = None;
    s.t_done = t;
    if s.broods >= 2 {
        s.strays = STAY;
    }
    let left = s.strays;
    s.act = super::Act::After { t1: t + 0.6 * beat };
    f.ev("tn_home", k as i64, vec![fv(t + 1.5 * beat), iv(left)]);
}

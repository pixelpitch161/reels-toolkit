//! The kit of moves a brain is made of (the design's GM blocks). Each gives what the fighter wants this step.
//!
//! The numbers a block takes are the fighter's own (its starter row, later its rework). Distances are in ring
//! units, paces are multiples of the shared speed, times are in beats.

use bf_core::event::Value;

use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, mass, radius};
use crate::geom::{self, V2};

/// What a fighter sees this step.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Where it is.
    pub me: V2,
    /// Where the enemy is, and how it moves.
    pub foe: V2,
    /// The enemy's velocity.
    pub foe_v: V2,
    /// The distance between the two.
    pub dist: f64,
    /// The unit vector toward the enemy.
    pub u: V2,
    /// The unit vector along its strafing hand.
    pub tg: V2,
    /// How far from the middle its centre may go, on either axis.
    pub lim: f64,
    /// The same for the enemy.
    pub foe_lim: f64,
    /// Beats since the fight started.
    pub cyc: f64,
    /// The shared speed.
    pub v: f64,
    /// A beat, in seconds.
    pub beat: f64,
}

impl View {
    /// What fighter `k` sees. Near a rope it changes its strafing hand (at most every 0.6 s).
    pub fn of(f: &mut Fight, k: usize) -> View {
        let me = f.balls[k].p;
        let foe = f.balls[1 - k].p;
        let d = geom::sub(foe, me);
        let u = unit(d);
        let lim = f.rules.a - radius(f, k);
        let t = f.t;
        let mind = &mut f.brain.minds[k];
        let ahead = geom::add(me, geom::scale(perp(u), 0.7 * mind.side));
        if (ahead[0].abs() > lim || ahead[1].abs() > lim) && t - mind.t_flip > 0.6 {
            mind.side = -mind.side;
            mind.t_flip = t;
        }
        View {
            me,
            foe,
            foe_v: f.balls[1 - k].v,
            dist: geom::norm(d),
            u,
            tg: geom::scale(perp(u), mind.side),
            lim,
            foe_lim: f.rules.a - radius(f, 1 - k),
            cyc: (t - f.rules.t_fight) / f.rules.beat,
            v: f.rules.v,
            beat: f.rules.beat,
        }
    }
}

/// Where a ball that flies straight from `p` with velocity `v` is after `t` seconds, bouncing off the ropes at
/// `lim`.
pub fn fly(p: V2, v: V2, t: f64, lim: f64) -> V2 {
    let mut out = [0.0; 2];
    for ax in 0..2 {
        let mut x = p[ax] + v[ax] * t;
        for _ in 0..4 {
            if x > lim {
                x = 2.0 * lim - x;
            } else if x < -lim {
                x = -2.0 * lim - x;
            }
        }
        out[ax] = x;
    }
    out
}

/// `x` modulo `m`, never negative.
fn modulo(x: f64, m: f64) -> f64 {
    let r = x - m * (x / m).floor();
    if r < 0.0 { r + m } else { r }
}

/// Backing off to `out` from the enemy, strafing: what a fighter does between its strikes and while an exchange
/// rests.
pub fn back_off(v: &View, out: f64) -> Want {
    let rad = clamp((out - v.dist) / 0.8, -1.0, 1.0);
    Want {
        dir: unit(geom::add(geom::scale(v.u, -rad), geom::scale(v.tg, 0.9))),
        pace: 1.1,
        turn: 540.0,
        accel: 10.0,
        ropes: true,
    }
}

/// The numbers of [`hunt`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hunt {
    /// Beats between its strikes.
    pub every: f64,
    /// Beats its strike comes after the bar's own beat (a weapon's `off16 / 4`).
    pub lead: f64,
    /// Beats after the strike it stays in.
    pub win: f64,
    /// Beats before the strike it starts to close at the latest (it starts sooner when it is further away than
    /// it can cover in that time).
    pub appr: f64,
    /// The distance it strikes from.
    pub reach: f64,
    /// The distance it peels away to.
    pub out: f64,
    /// Its fastest pace while closing.
    pub burst: f64,
}

/// GM1, hunt on its beat: close in just before the weapon fires, strike, peel away while it reloads. With
/// `engage` false (an exchange is resting) it only backs off. `closing` is the fighter's own memory of having
/// started to close for the coming strike: once it has, it keeps closing until the strike's window is over.
pub fn hunt(v: &View, p: &Hunt, engage: bool, closing: &mut bool) -> Want {
    let ph = modulo(v.cyc - p.lead, p.every);
    // the time it needs to be in reach: the ground to cover at most of its burst, and a moment to turn round
    let ground = if v.dist > p.reach { v.dist - p.reach } else { 0.0 };
    let need = (ground / (v.v * p.burst * 0.8) + 0.3) / v.beat;
    let appr = if need > p.appr { need } else { p.appr };
    if ph >= p.win && ph < p.every - appr && !(*closing && ph >= p.every * 0.5) {
        *closing = false;
    } else if ph >= p.every - appr {
        *closing = true;
    }
    if engage && (*closing || ph < p.win) {
        approach(v, p.reach, p.burst)
    } else {
        back_off(v, p.out)
    }
}

/// Closing to `reach` from the enemy at up to `burst`.
pub fn approach(v: &View, reach: f64, burst: f64) -> Want {
    let lead = geom::add(v.foe, geom::scale(v.foe_v, 0.12));
    let tgt = geom::sub(lead, geom::scale(unit(geom::sub(lead, v.me)), reach));
    let to = geom::sub(tgt, v.me);
    let near = clamp(1.0 - geom::norm(to), 0.0, 1.0);
    Want {
        dir: unit(geom::add(unit(to), geom::scale(v.tg, 0.25 * near))),
        pace: clamp(geom::norm(to) / (v.v * 0.14), 0.25, burst),
        turn: 520.0,
        accel: 12.0,
        ropes: true,
    }
}

/// GM2, keep its distance: hold `d` from the enemy, backing off and sliding sideways when pressed.
pub fn keep(v: &View, d: f64, pace: f64) -> Want {
    let rad = clamp((v.dist - d) / 0.6, -1.0, 1.0);
    Want {
        dir: unit(geom::add(
            geom::scale(v.u, rad),
            geom::scale(v.tg, 1.0 - 0.65 * rad.abs()),
        )),
        pace: pace + 0.3 * rad.abs(),
        turn: 420.0,
        accel: 8.0,
        ropes: true,
    }
}

/// GM3, circle: orbit the enemy at `d`.
pub fn circle(v: &View, d: f64, pace: f64) -> Want {
    let rad = clamp((v.dist - d) / 0.6, -1.0, 1.0);
    Want {
        dir: unit(geom::add(geom::scale(v.u, rad), v.tg)),
        pace: pace + 0.3 * rad.abs(),
        turn: 420.0,
        accel: 8.0,
        ropes: true,
    }
}

/// GM4, cut off: go to where the enemy is going, rope bounces included, and stop at `reach` from there.
pub fn cut_off(v: &View, reach: f64, pace: f64) -> Want {
    let mut tgt = v.foe;
    for _ in 0..3 {
        let tt = (geom::norm(geom::sub(tgt, v.me)) / (v.v * pace)).min(1.4);
        tgt = fly(v.foe, v.foe_v, tt, v.foe_lim);
    }
    let to = geom::sub(tgt, v.me);
    let left = geom::norm(to) - reach;
    Want {
        dir: unit(to),
        pace: clamp(left / 0.4, 0.3, pace),
        turn: 420.0,
        accel: 8.0,
        ropes: true,
    }
}

/// GM7, walk them to the ropes: stay on the centre side of the enemy, `stand` from it, and press.
pub fn herd(v: &View, stand: f64, burst: f64) -> Want {
    let out = if geom::norm(v.foe) > 0.4 { unit(v.foe) } else { v.u };
    let tgt = geom::sub(geom::add(v.foe, geom::scale(v.foe_v, 0.1)), geom::scale(out, stand));
    let to = geom::sub(tgt, v.me);
    let far = geom::norm(to);
    // it eases into its place (a ball that kept its pace would orbit the spot) and then faces the enemy
    let (dir, pace) = if far > 0.12 {
        (unit(to), clamp(far / 0.5, 0.2, burst))
    } else {
        (v.u, 0.05)
    };
    Want {
        dir,
        pace,
        turn: 520.0,
        accel: 12.0,
        ropes: true,
    }
}

/// The knock a dash gives the enemy it runs into, between two of one weight.
pub const BARGE: f64 = 0.6;
/// The least knock of a barge (a light fighter into a heavy one).
pub const BARGE_MIN: f64 = 0.3;
/// The most (a heavy fighter into a light one).
pub const BARGE_MAX: f64 = 1.2;

/// The least of its wind-up a charge starts with, in beats (from the second edition of the ground rules on). A fighter
/// that was flying over its beat for longer leaves that charge out.
pub const WIND_LEAST: f64 = 0.4;
/// The least of its dash a charge starts with, in beats (from the second edition on). A fighter knocked out of its
/// wind-up for longer calls the charge off.
pub const RUN_LEAST: f64 = 0.4;

/// The numbers of [`charge`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    /// Beats between charges.
    pub every: f64,
    /// Beats it plants and aims.
    pub wind: f64,
    /// Beats the dash lasts.
    pub run: f64,
    /// The dash's pace.
    pub dash: f64,
    /// The distance it waits at between charges.
    pub out: f64,
}

/// GM5, wind up and charge: plant for `wind` beats, aim, then cross the ring in one dash that cannot turn. The
/// wind-up starts on the beat grid and is announced (event `tell`: its seconds); the dash is announced when it
/// starts (event `dash`: its direction and length) and published as a line tell the enemy's brain can read.
///
/// `since` is the beat the charge cycle counts from: `None` for the fighter's own rhythm (every `every` beats), or
/// the time a forced charge started (dead air).
///
/// The first edition of the ground rules had three faults, which the second is without: only a fighter's first forced
/// charge of a fight ever started (every one has the same number, and the number was kept), a forced charge was
/// followed at once by one of the fighter's own, and a wind-up and a dash were announced whole however little of them
/// was left when the fighter came down from a knock.
pub fn charge(f: &mut Fight, k: usize, v: &View, p: &Charge, since: Option<f64>) -> Want {
    let beat = f.rules.beat;
    let second = f.rules.edition() >= 2;
    let (c, ph) = match since {
        // a forced charge starts on the next beat and happens once
        Some(t0) => {
            let from = ((t0 - f.rules.t_fight) / beat).ceil();
            let ph = v.cyc - from;
            (if ph >= 0.0 { i64::MAX - 1 } else { i64::MAX }, ph)
        }
        None => ((v.cyc / p.every).floor() as i64, modulo(v.cyc, p.every)),
    };
    let waiting = since.is_some() && ph < 0.0;
    let t = f.t;
    let mind = &mut f.brain.minds[k];
    if !waiting && c != mind.cycle {
        if !second {
            mind.cycle = c;
            mind.mode = 1;
            f.ev("tell", k as i64, vec![Value::Float(p.wind * beat)]);
        } else if ph <= p.wind - WIND_LEAST {
            mind.cycle = c;
            mind.mode = 1;
            f.ev("tell", k as i64, vec![Value::Float((p.wind - ph) * beat)]);
        } else if since.is_some() {
            // dead air's charge is put off to the next beat
            mind.forced = Some(t);
        } else {
            mind.cycle = c;
        }
    }
    let mind = &mut f.brain.minds[k];
    let left = if second { p.wind + p.run - ph } else { p.run };
    if mind.mode == 1 && second && left < RUN_LEAST {
        charge_over(f, k, v, since);
    } else if mind.mode == 1 && ph >= p.wind {
        mind.mode = 2;
        let secs = left.min(p.run) * beat;
        let tgt = fly(v.foe, v.foe_v, (v.dist / (v.v * p.dash)).min(0.6), v.foe_lim);
        let dir = unit(geom::sub(tgt, v.me));
        mind.dir = dir;
        let len = v.v * p.dash * secs;
        f.ev(
            "dash",
            k as i64,
            vec![Value::Float(dir[0]), Value::Float(dir[1]), Value::Float(len)],
        );
        let half = radius(f, k) + 0.25;
        let t_hit = f.t + secs;
        tells::publish(
            f,
            k,
            Shape::Line {
                p0: v.me,
                u: dir,
                len,
                half,
            },
            t_hit,
        );
    }
    // the dash is over when its time is up, or on contact: it barges the enemy away (harder the heavier it is
    // than the enemy) and does not grind against it
    let touching = v.dist < radius(f, 0) + radius(f, 1) + 0.06;
    if f.brain.minds[k].mode == 2 && touching {
        let o = 1 - k;
        let push = clamp(BARGE * mass(f, k) / mass(f, o), BARGE_MIN, BARGE_MAX);
        let mid = geom::scale(geom::add(v.me, v.foe), 0.5);
        f.ev("barge", k as i64, vec![Value::Float(mid[0]), Value::Float(mid[1])]);
        f.knock(o, v.u, push);
    }
    if f.brain.minds[k].mode == 2 && (ph >= p.wind + p.run || touching) {
        charge_over(f, k, v, since);
    }
    let mind = &f.brain.minds[k];
    match mind.mode {
        1 => Want {
            dir: v.u,
            pace: 0.06,
            turn: 720.0,
            accel: 9.0,
            ropes: true,
        },
        2 => Want {
            dir: mind.dir,
            pace: p.dash,
            turn: 1500.0,
            accel: 60.0,
            ropes: false,
        },
        _ => Want {
            pace: 0.7,
            turn: 240.0,
            ..back_off(v, p.out)
        },
    }
}

/// Fighter `k`'s charge is over (`since` as [`charge`]'s). After a forced one the fighter's own rhythm takes up where it
/// is, and the next dead air's charge is a new one (from the second edition on).
fn charge_over(f: &mut Fight, k: usize, v: &View, since: Option<f64>) {
    let second = f.rules.edition() >= 2;
    let mind = &mut f.brain.minds[k];
    mind.mode = 0;
    mind.forced = None;
    if second && since.is_some() {
        mind.cycle = match mind.row.plan {
            super::starter::Plan::Charge(own) => (v.cyc / own.every).floor() as i64,
            _ => i64::MIN,
        };
    }
}

/// GP4, the follow-up: sprint after an enemy that is flying from a heavy hit.
pub fn follow_up(v: &View, pace: f64) -> Want {
    let tgt = fly(v.foe, v.foe_v, (v.dist / (v.v * pace)).min(0.5), v.foe_lim);
    Want {
        dir: unit(geom::sub(tgt, v.me)),
        pace,
        turn: 700.0,
        accel: 30.0,
        ropes: true,
    }
}

/// How long a fighter takes to react to a danger, in seconds.
pub const REACTION: f64 = 0.18;
/// How often a fighter misreads a danger and stays in it.
pub const MISS: f64 = 0.15;
/// The pace of a sidestep.
pub const DODGE_PACE: f64 = 1.8;

/// GM8, read the enemy: when a danger the enemy announced covers the fighter, step out of it. `w` is what it
/// wanted otherwise. A danger is noticed [`REACTION`] seconds after it appears, and misread [`MISS`] of the time
/// (one draw from the fight's generator per danger). Event `dodge`: the direction, at most every 0.5 s.
pub fn dodge(f: &mut Fight, k: usize, v: &View, w: Want) -> Want {
    let Some(away) = tells::way_out(f, k, v) else {
        let mind = &mut f.brain.minds[k];
        mind.danger_since = None;
        mind.danger_missed = false;
        return w;
    };
    let t = f.t;
    if f.brain.minds[k].danger_since.is_none() {
        let missed = f.rng.random() < MISS;
        let mind = &mut f.brain.minds[k];
        mind.danger_since = Some(t);
        mind.danger_missed = missed;
    }
    let mind = &mut f.brain.minds[k];
    if mind.danger_missed || t - mind.danger_since.unwrap_or(t) < REACTION {
        return w;
    }
    if t - mind.t_dodge > 0.5 {
        mind.t_dodge = t;
        f.ev("dodge", k as i64, vec![Value::Float(away[0]), Value::Float(away[1])]);
    }
    Want {
        dir: away,
        pace: DODGE_PACE,
        turn: 1200.0,
        accel: 40.0,
        ropes: true,
    }
}

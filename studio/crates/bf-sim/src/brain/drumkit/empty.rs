//! HEAD EMPTY, the level 2 special of the wind-up drummer: it lifts its hat, and under it sits a tiny monkey. That runs over, jumps, and is
//! in the enemy's glass, where its instrument was; on top of them now sticks a key. The enemy marches like a toy, a step
//! a beat, the little one clapping in its head, bumps into the ropes, turns, and marches straight into the arms of the big one, who has waited for it with
//! both cymbals open: SNAP. The little one shoots out like a cork and lands on the hat. One time in five it marches past them, a
//! hand's breadth away.
//!
//! Events: `dka_start` (when the little one runs; when it jumps; when it is in); `dka_in` (x, z; when SNAP is; 1 it will march past);
//! `dka_step` (which; the angle it marches; when it is there); `dka_clap` (which; x, z); `dka_bump` (x, z; the angle of the rope);
//! `dka_snap` (x, z between the cymbals; the angle; 1 it has them, 0 not; when the little one is back on the hat); `dka_pop` (x, z);
//! `dka_end`. Hits: `plop`, `tiny`, `bump`, `snap`, `pop`.

use super::{
    D2, How, Leg, MEET, TUNE, U2, angle, clamp, dir, done, flatten, free, fv, go, inside, iv, land, land_light, on_beat,
    release, take, turn,
};
use crate::brain::unit;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats: the little one runs; jumps; is in; the first step; how long a step takes; the clap in it.
pub const RUN: f64 = 1.0;
pub const LEAP: f64 = 2.0;
pub const IN: f64 = 2.5;
pub const MARCH: f64 = 3.0;
pub const STEP: f64 = 0.62;
pub const TINY: f64 = 0.5;
/// How many steps to the arms: the snap is on the first beat of a bar.
const STEPS: [usize; 2] = [5, 9];
/// The best length of a step.
const LONG: f64 = 0.74;
/// How often they march past.
const PAST: f64 = 0.2;
/// Beats after the snap: the cymbals open, the little one is back, over.
const OPENS: f64 = 0.5;
pub const HOME: f64 = 1.5;
/// Damage.
const DMG_PLOP: f64 = 1.0 * TUNE;
const DMG_TINY: f64 = 0.8 * TUNE;
const DMG_BUMP: f64 = 1.2 * TUNE;
const DMG_SNAP: f64 = 5.6 * TUNE;
const DMG_POP: f64 = 2.0 * TUNE;

/// One under way.
#[derive(Clone, Debug)]
pub struct Empty {
    t0: f64,
    /// Where they march: a point a step, and after which of them they are at a rope.
    way: Vec<V2>,
    bump: usize,
    past: bool,
    /// The steps begun, the claps in them, and whether they have bumped.
    steps: usize,
    claps: usize,
    bumped: bool,
    snapped: Option<f64>,
    opened: bool,
}

/// It begins: it lifts its hat.
pub fn start(f: &mut Fight, k: usize) {
    let (t, beat, me) = (on_beat(f), f.rules.beat, f.balls[k].p);
    f.brain.drumkit[k].empty = Some(Empty {
        t0: t,
        way: Vec::new(),
        bump: 0,
        past: false,
        steps: 0,
        claps: 0,
        bumped: false,
        snapped: None,
        opened: false,
    });
    go(f, k, Leg::still(me, t));
    f.ev(
        "dka_start",
        k as i64,
        vec![fv(t + RUN * beat), fv(t + LEAP * beat), fv(t + IN * beat)],
    );
}

/// Where a line from `p` along `u` meets the square of half-size `lim`.
fn to_rope(p: V2, u: V2, lim: f64) -> V2 {
    let mut far = f64::INFINITY;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            far = far.min((lim * u[ax].signum() - p[ax]) / u[ax]);
        }
    }
    inside(geom::add(p, geom::scale(u, far.max(0.0))), lim)
}

/// The way they march: off to a rope, and back into the arms of the big one (or past them). A point a step.
fn plan(f: &mut Fight, k: usize, past: bool) -> (Vec<V2>, usize) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = f.rules.a - radius(f, o) - 0.05;
    let away = unit(geom::sub(foe, me));
    let away = if geom::norm(away) > 0.5 { away } else { U2 };
    let hand = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let mut best: Option<(f64, V2, V2, usize)> = None;
    for _ in 0..14 {
        let u = dir(angle(away) + f.rng.uniform(-1.25, 1.25));
        let rope = to_rope(foe, u, lim);
        let back = unit(geom::sub(rope, me));
        let arms = if past {
            geom::add(me, geom::scale(dir(angle(back) + 0.95 * hand), 1.55))
        } else {
            geom::add(me, geom::scale(back, MEET))
        };
        let arms = inside(arms, lim);
        let len = geom::norm(geom::sub(rope, foe)) + geom::norm(geom::sub(arms, rope));
        // it shows best when the big one looks at us
        let up = geom::dot(back, D2);
        for n in STEPS {
            let one = len / n as f64;
            let cost = (one - LONG).abs() * 3.0 - 0.25 * up
                + if n == STEPS[1] { 0.35 } else { 0.0 }
                + 4.0 * (MEET - 0.35 - geom::norm(geom::sub(rope, me))).max(0.0)
                + 2.0 * (geom::norm(geom::sub(arms, me)) - MEET).abs();
            if best.is_none_or(|(c, ..)| cost < c) {
                best = Some((cost, rope, arms, n));
            }
        }
    }
    let (_, rope, arms, n) = best.unwrap_or((0.0, foe, me, STEPS[0]));
    let (out, back) = (geom::norm(geom::sub(rope, foe)), geom::norm(geom::sub(arms, rope)));
    let first = ((n as f64 * out / (out + back).max(1e-9)).round() as usize).clamp(1, n - 1);
    let mut way = vec![foe];
    for i in 1..=first {
        way.push(lerp(foe, rope, i as f64 / first as f64));
    }
    for i in 1..=(n - first) {
        way.push(lerp(rope, arms, i as f64 / (n - first) as f64));
    }
    if past {
        let on = unit(geom::sub(arms, rope));
        way.push(inside(geom::add(arms, geom::scale(on, 0.9)), lim));
    }
    (way, first)
}

fn lerp(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), clamp(u, 0.0, 1.0)))
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(s) = f.brain.drumkit[k].empty.clone() else {
        return;
    };
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let at = |b: f64| s.t0 + b * beat;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if s.snapped.is_none() {
        turn(f, k, angle(geom::sub(foe, me)), dt, 2.6);
    }
    if s.way.is_empty() {
        if t + 1e-9 < at(IN) {
            return;
        }
        if !free(f, o) {
            // there is nobody to jump into: it looks round, and is back under its hat
            f.ev("dka_end", k as i64, Vec::new());
            done(f, k);
            return;
        }
        let past = f.rng.random() < PAST;
        let (way, bump) = plan(f, k, past);
        let n = way.len() - 1 - usize::from(past);
        take(f, k, Leg::still(foe, t), true);
        f.ev(
            "dka_in",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), fv(at(MARCH + n as f64)), iv(i64::from(past))],
        );
        if let Some(q) = f.brain.drumkit[k].empty.as_mut() {
            (q.way, q.bump, q.past) = (way, bump, past);
        }
        land_light(f, k, DMG_PLOP, "plop", foe);
        return;
    }
    let steps = s.way.len() - 1;
    let to_arms = steps - usize::from(s.past);
    // the next step
    if s.steps < steps && t + 1e-9 >= at(MARCH + s.steps as f64) {
        let i = s.steps;
        let (a, b) = (s.way[i], s.way[i + 1]);
        let t1 = at(MARCH + i as f64 + STEP);
        take(f, k, Leg::floor(a, b, t, t1, How::Ease).over(0.24), true);
        let way = if geom::norm(geom::sub(b, a)) > 0.05 {
            geom::sub(b, a)
        } else {
            geom::sub(me, a)
        };
        f.ev("dka_step", k as i64, vec![iv(i as i64), fv(angle(way)), fv(t1)]);
        if let Some(q) = f.brain.drumkit[k].empty.as_mut() {
            q.steps += 1;
        }
    }
    // the little one claps in it
    if s.claps < steps && t + 1e-9 >= at(MARCH + s.claps as f64 + TINY) {
        if let Some(q) = f.brain.drumkit[k].empty.as_mut() {
            q.claps += 1;
        }
        f.ev("dka_clap", k as i64, vec![iv(s.claps as i64), fv(foe[0]), fv(foe[1])]);
        land_light(f, k, DMG_TINY, "tiny", foe);
    }
    if !s.bumped && t + 1e-9 >= at(MARCH + s.bump as f64 - 1.0 + STEP) {
        if let Some(q) = f.brain.drumkit[k].empty.as_mut() {
            q.bumped = true;
        }
        let rope = if foe[0].abs() > foe[1].abs() {
            [foe[0].signum(), 0.0]
        } else {
            [0.0, foe[1].signum()]
        };
        f.ev(
            "dka_bump",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), fv(angle(rope))],
        );
        land_light(f, k, DMG_BUMP, "bump", geom::add(foe, geom::scale(rope, 0.55)));
    }
    let snap = at(MARCH + to_arms as f64);
    match s.snapped {
        None if t + 1e-9 >= snap => {
            // both arms round them, or thin air
            let ang = if s.past {
                f.brain.drumkit[k].face
            } else {
                angle(geom::sub(foe, me))
            };
            f.brain.drumkit[k].face = ang;
            let spot = geom::add(me, geom::scale(dir(ang), MEET));
            if let Some(q) = f.brain.drumkit[k].empty.as_mut() {
                q.snapped = Some(t);
            }
            f.ev("dk_face", k as i64, vec![fv(ang)]);
            f.ev(
                "dka_snap",
                k as i64,
                vec![
                    fv(spot[0]),
                    fv(spot[1]),
                    fv(ang),
                    iv(i64::from(!s.past)),
                    fv(t + HOME * beat),
                ],
            );
            if !s.past {
                take(f, k, Leg::still(foe, t), true);
                let u = dir(ang);
                let floor = geom::dot(u, U2).abs() > geom::dot(u, D2).abs();
                flatten(f, k, floor, ang, t + (OPENS + 1.6) * beat);
                f.brain.drumkit[k].landed += 1;
                land(f, k, DMG_SNAP, "snap", spot);
            }
        }
        Some(t0) if !s.opened && t + 1e-9 >= t0 + (if s.past { STEP + 0.1 } else { OPENS }) * beat => {
            if let Some(q) = f.brain.drumkit[k].empty.as_mut() {
                q.opened = true;
            }
            f.ev("dka_pop", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            let way = if s.past {
                geom::sub(foe, me)
            } else {
                dir(f.brain.drumkit[k].face)
            };
            release(f, k, way);
            if s.past {
                land(f, k, DMG_POP, "pop", foe);
            }
            f.knock(o, way, if s.past { 0.5 } else { super::KNOCK_COIN });
        }
        Some(t0) if t + 1e-9 >= t0 + HOME * beat => {
            f.ev("dka_end", k as i64, Vec::new());
            done(f, k);
        }
        _ => {}
    }
}

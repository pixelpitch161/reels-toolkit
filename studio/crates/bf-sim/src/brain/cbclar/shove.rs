//! TUG LIFE, the CONTRABASS CLARINET's standard attack in form 2: one bar.
//!
//! On the first beat it toots what it is about to do: once, it will come round to its right; twice, to its left; three
//! times, full astern. On beat 1 it goes full ahead on a curve, on beat 2 the tyre on its bow meets the enemy (BOMP) and
//! pushes it for a beat; on beat 3 its rope is out: it stops dead, and the enemy flies on into the ropes. Then the rope has
//! the tug back. If the enemy is between the tug and the post there is nothing to push it away from: the tug backs up, the
//! slack rope lies round the enemy's feet, and full ahead on beat 2 snaps it straight on beat 3 (three toots).
//!
//! What lands hauls the thing in the fog a step nearer, and the next one's flight ends a little harder for it. A tyre that
//! meets nobody runs on until the rope has it. A hard hit while it sails turns the tug once round: that shove is lost, and
//! for the bar after it digs in.
//!
//! Events: `kc_toot` (how many, when), `kc_sail` (from, until, which way, on which side), `kc_bomp` (where, which way, 1 if
//! it hit), `kc_twang` (where, which way, 1 if somebody flies, the steps after it), `kc_loop` (when it is laid, when it
//! snaps, where: a second time when it lies still), `kc_snap` (where, which way, 1 if it caught somebody), `kc_step` (the
//! steps, when the lights show them), `kc_spin` (from, until), `kc_stop` (broken off).

use std::f64::consts::{PI, TAU};

use super::*;
use crate::brain::{lead, tells};

/// How late (in beats) a shove may still start.
pub(super) const LATE: f64 = 0.9;
/// The beats of a bar: full ahead, the tyre's touch, the rope's end, the tug is its own again.
const SAILS: f64 = 1.0;
const BOMPS: f64 = 2.0;
const TWANGS: f64 = 3.0;
const FREE: f64 = 3.6;
/// Until when the tug steers after the enemy.
const STEERS: f64 = 1.65;
/// How far round to the side it looks for a place to come from, and how far from the enemy it starts its curve.
const FLANK: f64 = 1.2;
const OFF: f64 = 3.0;
/// How far to the side of the way out from the post it shoves (radians): as it would like it, straighter, the other way.
const ASKEW: [f64; 8] = [0.45, 0.3, 0.6, 0.15, 0.0, -0.2, -0.45, -0.7];
/// It shoves only what is not further behind it than this (seen from the post); right after three toots it goes a longer
/// way round rather than toot three times again.
const BEHIND: [f64; 2] = [0.7, 1.6];
/// So far to one side of the enemy it stays on that side.
const SIDED: f64 = 0.8;
/// How near the front of the tyre must come: along, and to the side.
const TOUCH: (f64, f64) = (0.6, 0.72);
/// The longest push, how much way it leaves for the flight, and the flight's speed.
const PUSH: f64 = 1.9;
const FLIGHT: f64 = 0.9;
const FLIES: f64 = 10.5;
/// How far the rope pulls it back, and how far it runs on past nobody.
const YANK: f64 = 1.3;
const RUNS: f64 = 1.1;
/// The loop: how wide it lies, how near the straight rope still trips a ball, how far the tug backs and how far it runs.
const LOOP: f64 = 1.35;
const TRIPS: f64 = 0.6;
const BACKS: f64 = 1.0;
const AHEAD: f64 = 1.7;
/// How fast the loop follows the enemy's feet, and until when.
const LAYS: f64 = 5.0;
const LIES: f64 = 2.45;
/// Damage, of 100 HP; for every step the thing in the fog has come the flight ends harder.
const DMG_BOMP: f64 = 3.0;
const DMG_SLAM: f64 = 3.6;
const DMG_STEP: f64 = 0.2;
const DMG_SNAP: f64 = 6.0;
const DMG_BUMP: f64 = 4.0;
/// Knockback boosts: off the ropes, over the rope, off the tyre of one that cannot be pushed.
const KNOCK_SLAM: f64 = 0.9;
const KNOCK_SNAP: f64 = 0.7;
const KNOCK_BUMP: f64 = 1.2;

/// What it does in the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// It toots and finds its place.
    Toots,
    /// Round the curve at the enemy; or astern (three toots).
    Sails,
    /// The enemy on the tyre; or running on at nothing.
    Pushes,
    Misses,
    /// Full ahead with the loop behind it.
    Ahead,
    /// The rope has it back.
    Yanked,
    /// A hard hit has turned it round.
    Spins,
}

/// A shove under way.
#[derive(Clone, Debug)]
pub struct Shove {
    t0: f64,
    /// 1 round to its right, 2 to its left, 3 astern.
    code: i64,
    part: Part,
    /// When this part began (in beats), and where the tug was then.
    x0: f64,
    from: V2,
    /// Where its bow pointed when it went full ahead, and the way it shoves.
    head: V2,
    way: V2,
    /// Where the enemy will be, as far as it knows (or the middle of the loop).
    aim: V2,
    /// Where the enemy was when the tyre touched it, and how far it is pushed.
    at: V2,
    far: f64,
    /// What has pushed the tug off its course, and where the course had it a step ago.
    off: V2,
    was: V2,
    /// How far the spin has turned it.
    spun: f64,
    laid: bool,
}

impl Shove {
    /// Whether it had not come to the enemy yet.
    pub(super) fn touched_nobody(&self) -> bool {
        matches!(self.part, Part::Toots | Part::Sails | Part::Ahead)
    }

    /// Its number among the tug's modes (`kc_pose`).
    pub(super) fn mode(&self) -> i64 {
        match self.part {
            Part::Toots => 1,
            Part::Sails if self.code == 3 => 5,
            Part::Sails | Part::Misses => 2,
            Part::Pushes => 3,
            Part::Yanked => 4,
            Part::Ahead => 6,
            Part::Spins => 7,
        }
    }
}

/// How far from the middle of its ball an enemy's is that touches the tyre.
fn contact(f: &Fight, k: usize) -> f64 {
    BOW + radius(f, 1 - k)
}

/// The way it would shove an enemy at `foe` from the side `side`: out from the post, a little across; `None` when there is
/// no room for a tug behind it.
fn way_for(f: &Fight, k: usize, foe: V2, side: f64) -> Option<V2> {
    let out = unit(geom::sub(foe, post(f)));
    let m = radius(f, k) + EDGE;
    let lim = f.rules.a - m + 0.05;
    ASKEW.into_iter().find_map(|a| {
        let w = rot(out, -side * a);
        let q = geom::sub(foe, geom::scale(w, contact(f, k)));
        (q[0].abs() <= lim && q[1].abs() <= lim).then_some(w)
    })
}

/// Where the enemy will be in `secs` seconds, as far as anybody can tell.
fn foresee(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    let foe = f.balls[o].p;
    inside(
        f,
        geom::add(foe, geom::scale(lead(f, f.balls[k].p, o, secs), 0.9)),
        radius(f, o),
    )
}

/// The place its curve starts from: on its side of the enemy, seen from the post.
fn flank(f: &Fight, k: usize, foe: V2) -> V2 {
    let back = unit(geom::sub(post(f), foe));
    let side = f.brain.cbclar[k].side;
    let q = geom::add(foe, geom::scale(rot(back, -side * FLANK), OFF));
    inside(f, q, radius(f, k) + 0.35)
}

/// Its step: a bar under way, or the next one's start. `hard` when it has just been hit hard.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, hard: bool) {
    let Some(mut s) = f.brain.cbclar[k].shove.take() else {
        if !begin(f, k, dt) {
            cruise(f, k, 0.0, dt);
        }
        return;
    };
    let beat = f.rules.beat;
    let x = (f.t - s.t0) / beat + 1e-9;
    if hard && s.part == Part::Sails && f.t >= f.brain.cbclar[k].braced {
        spin(f, k, &mut s, x);
    }
    match s.part {
        Part::Toots => {
            aim(f, k, &mut s, x, dt);
            if x >= SAILS {
                full_ahead(f, k, &mut s);
            }
        }
        Part::Sails if s.code == 3 => astern(f, k, &mut s, x, dt),
        Part::Sails => {
            sails(f, k, &mut s, x, dt);
            if x >= BOMPS {
                bomp(f, k, &mut s);
            }
        }
        Part::Pushes => {
            pushes(f, k, &mut s, x);
            if x >= TWANGS {
                twang(f, k, &mut s, x);
            }
        }
        Part::Misses => {
            let to = geom::add(s.from, geom::scale(s.way, s.far));
            let p = between(s.from, to, ease_out((x - s.x0) / 0.6));
            course(f, k, &mut s, p, dt);
            if x >= s.x0 + 0.6 {
                twang(f, k, &mut s, x);
            }
        }
        Part::Ahead => ahead(f, k, &mut s, x, dt),
        Part::Yanked => yanked(f, k, &mut s, x, dt),
        Part::Spins => {
            let turn = TAU * smooth(x - s.x0);
            let st = &mut f.brain.cbclar[k];
            st.th += turn - s.spun;
            st.v = 0.0;
            s.spun = turn;
            // it drifts on the way it was going
            let slow = clamp(1.0 - (x - s.x0), 0.0, 1.0);
            let p = geom::add(f.balls[k].p, geom::scale(s.head, 1.6 * slow * dt));
            f.balls[k].p = inside(f, p, radius(f, k) + EDGE);
        }
    }
    let over = match s.part {
        Part::Spins => x >= s.x0 + 1.0,
        Part::Yanked => x >= s.x0 + FREE - TWANGS,
        _ => false,
    };
    if over {
        f.brain.cbclar[k].look = None;
        // the other side next, more often than not
        if f.rng.random() < 0.65 {
            f.brain.cbclar[k].side *= -1.0;
        }
    } else {
        f.brain.cbclar[k].shove = Some(s);
    }
}

/// The next bar's start: a step after its first beat, so that a special that is due on it goes first, or up to [`LATE`]
/// beats late if something kept it; if it kept it for longer, on the beat after that. Whether it has started.
fn begin(f: &mut Fight, k: usize, dt: f64) -> bool {
    let beat = f.rules.beat;
    let o = 1 - k;
    let st = &f.brain.cbclar[k];
    let (Some(x), Some(zero)) = (now(f, k), st.zero) else {
        return false;
    };
    let bar = (x / 4.0).floor() as i64;
    let first = 4 * bar;
    let mut n = first;
    if st.missed == Some(bar) && x > first as f64 + LATE {
        n = x.floor() as i64;
    }
    let into = x - n as f64;
    if into * beat < 0.5 * dt || into > LATE || st.bar >= bar || st.flight.is_some() {
        return false;
    }
    if gone(f, o) || f.balls[o].held || f.balls[o].carried {
        // nobody there to shove: on the next beat, perhaps
        f.brain.cbclar[k].missed = Some(bar);
        return false;
    }
    let t0 = zero + n as f64 * beat;
    let me = f.balls[k].p;
    let foe = foresee(f, k, (1.5 - into) * beat);
    let out = unit(geom::sub(foe, post(f)));
    let rel = geom::sub(me, foe);
    let over = right_of(out, rel);
    if over.abs() > SIDED {
        f.brain.cbclar[k].side = over.signum();
    }
    let (side, again) = (f.brain.cbclar[k].side, f.brain.cbclar[k].astern);
    let way = way_for(f, k, foe, side).filter(|_| geom::dot(rel, out) < BEHIND[usize::from(again)]);
    let code = match way {
        None => 3,
        // (it will come round toward the way it shoves)
        Some(w) => turn_to(f, k, foe, w),
    };
    let st = &mut f.brain.cbclar[k];
    st.bar = bar;
    st.astern = code == 3;
    toot(f, k, code, t0);
    f.brain.cbclar[k].shove = Some(Shove {
        t0,
        code,
        part: Part::Toots,
        x0: into,
        from: me,
        head: dirv(f.brain.cbclar[k].th),
        way: way.unwrap_or(out),
        aim: foe,
        at: foe,
        far: 0.0,
        off: [0.0, 0.0],
        was: me,
        spun: 0.0,
        laid: false,
    });
    true
}

/// The point its curve bends round: behind the enemy, on the way of the shove.
fn bend(f: &Fight, k: usize, from: V2, foe: V2, way: V2) -> (V2, V2) {
    let q = geom::sub(foe, geom::scale(way, contact(f, k)));
    let d = dist(from, q);
    (geom::sub(q, geom::scale(way, clamp(0.55 * d, 0.3, 1.5))), q)
}

/// Whether it will turn right (1) or left (2) on its way round to `way`.
fn turn_to(f: &Fight, k: usize, foe: V2, way: V2) -> i64 {
    let from = flank(f, k, foe);
    let (c, _) = bend(f, k, from, foe, way);
    let first = unit(geom::sub(c, from));
    if right_of(first, way) >= 0.0 { 1 } else { 2 }
}

/// The bow comes round to where the curve begins, while it still moves to a good place for it.
fn aim(f: &mut Fight, k: usize, s: &mut Shove, x: f64, dt: f64) {
    let me = f.balls[k].p;
    if s.code == 3 {
        // its stern to the enemy, as well as it can
        let away = unit(geom::sub(me, f.balls[1 - k].p));
        f.brain.cbclar[k].look = Some(ang(away));
        let st = &mut f.brain.cbclar[k];
        st.v *= 1.0 - (8.0 * dt).min(1.0);
        let step = geom::scale(dirv(st.th), st.v * dt);
        f.balls[k].p = inside(f, geom::add(me, step), radius(f, k) + EDGE);
        return;
    }
    let foe = foresee(f, k, (BOMPS - x).max(0.0) * f.rules.beat);
    if x < 0.55 {
        cruise(f, k, 1.0, dt);
        return;
    }
    let (c, _) = bend(f, k, me, foe, s.way);
    let st = &mut f.brain.cbclar[k];
    st.look = Some(ang(geom::sub(c, me)));
    st.v += (1.2 - st.v) * (6.0 * dt).min(1.0);
    let step = geom::scale(dirv(st.th), st.v * dt);
    f.balls[k].p = inside(f, geom::add(me, step), radius(f, k) + EDGE);
}

/// Beat 1: the engine roars.
fn full_ahead(f: &mut Fight, k: usize, s: &mut Shove) {
    let beat = f.rules.beat;
    let me = f.balls[k].p;
    let foe = foresee(f, k, beat);
    (s.part, s.x0, s.from, s.was, s.off) = (Part::Sails, SAILS, me, me, [0.0, 0.0]);
    let (t1, t2, t3) = (s.t0 + beat, s.t0 + BOMPS * beat, s.t0 + TWANGS * beat);
    let side = f.brain.cbclar[k].side;
    if s.code == 3 {
        s.aim = f.balls[1 - k].p;
        s.head = dirv(f.brain.cbclar[k].th);
        let data = vec![fv(t1), fv(t2), iv(3), iv(side as i64)];
        f.ev("kc_sail", k as i64, data);
        f.ev("kc_loop", k as i64, vec![fv(t1), fv(t3), fv(s.aim[0]), fv(s.aim[1])]);
        return;
    }
    // it may have to come from the other side after all
    if let Some(w) = way_for(f, k, foe, side) {
        s.way = w;
    }
    s.aim = foe;
    s.head = dirv(f.brain.cbclar[k].th);
    f.ev("kc_sail", k as i64, vec![fv(t1), fv(t2), iv(s.code), iv(side as i64)]);
    tells::publish(f, k, tells::Shape::Circle { c: foe, r: 0.6 }, t2);
}

/// Puts the tug on its course at `p`, but for what has pushed it off, which it makes good.
fn course(f: &mut Fight, k: usize, s: &mut Shove, p: V2, dt: f64) {
    let me = f.balls[k].p;
    let pushed = geom::sub(me, s.was);
    s.off = geom::scale(geom::add(s.off, pushed), 1.0 - (4.0 * dt).min(1.0));
    let q = inside(f, geom::add(p, s.off), radius(f, k) + EDGE);
    let gone = geom::sub(q, me);
    let st = &mut f.brain.cbclar[k];
    st.v = geom::dot(gone, dirv(st.th)) / dt;
    f.balls[k].p = q;
    s.was = q;
    s.off = geom::sub(q, p);
}

/// Round the curve: a bend from where its bow pointed to the way it shoves.
fn sails(f: &mut Fight, k: usize, s: &mut Shove, x: f64, dt: f64) {
    if x < STEERS {
        let want = foresee(f, k, (BOMPS - x) * f.rules.beat);
        let gap = geom::sub(want, s.aim);
        let d = geom::norm(gap);
        s.aim = geom::add(s.aim, geom::scale(gap, (7.0 * dt / d.max(1e-6)).min(1.0)));
    }
    let (c, q) = bend(f, k, s.from, s.aim, s.way);
    let d = dist(s.from, c);
    let b = geom::add(s.from, geom::scale(s.head, 0.4 * d));
    let u = clamp((x - SAILS) / (BOMPS - SAILS), 0.0, 1.0);
    // it takes a moment to gather way
    let u = u * (0.45 + 0.55 * u);
    let v = 1.0 - u;
    let on = |i: usize| v * v * v * s.from[i] + 3.0 * v * v * u * b[i] + 3.0 * v * u * u * c[i] + u * u * u * q[i];
    let slope = |i: usize| v * v * (b[i] - s.from[i]) + 2.0 * v * u * (c[i] - b[i]) + u * u * (q[i] - c[i]);
    let (p, along) = ([on(0), on(1)], [slope(0), slope(1)]);
    if geom::norm(along) > 1e-6 {
        f.brain.cbclar[k].look = Some(ang(along));
    }
    course(f, k, s, p, dt);
}

/// Beat 2: the tyre meets the enemy, or nobody.
fn bomp(f: &mut Fight, k: usize, s: &mut Shove) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let rel = geom::sub(foe, me);
    let along = geom::dot(rel, s.way) - contact(f, k);
    let near = along.abs() < TOUCH.0 && right_of(s.way, rel).abs() < TOUCH.1 || dist(me, foe) < contact(f, k) - 0.2;
    let (w, front) = (s.way, geom::add(me, geom::scale(s.way, BOW)));
    (s.x0, s.from, s.was, s.off) = (BOMPS, me, me, [0.0, 0.0]);
    f.brain.cbclar[k].look = Some(ang(w));
    let bomp = |hit: bool| vec![fv(front[0]), fv(front[1]), fv(w[0]), fv(w[1]), iv(i64::from(hit))];
    let pushable = near && free(f, o);
    if pushable && hit(f, k, DMG_BOMP, "bomp", foe, true) {
        f.ev("kc_bomp", k as i64, bomp(true));
        s.part = Part::Pushes;
        s.at = foe;
        // the enemy as far as the ropes let the tug take it, and a flight at the end
        s.far = clamp(to_rope(f, foe, w, radius(f, o)) - FLIGHT, 0.12, PUSH);
        take(f, k, foe, 1, 0.0);
        return;
    }
    let hurt = near && !pushable && !gone(f, o) && hit(f, k, DMG_BUMP, "bomp", foe, true);
    f.ev("kc_bomp", k as i64, bomp(hurt));
    s.part = Part::Misses;
    s.far = if hurt {
        0.0
    } else {
        to_rope(f, me, w, radius(f, k) + EDGE).min(RUNS)
    };
    if hurt {
        // it does not give way: the tug does
        f.knock(o, w, KNOCK_BUMP * 0.5);
        let v = f.rules.v;
        f.balls[k].v = geom::scale(w, -v);
        f.balls[k].boost = KNOCK_BUMP;
        f.brain.cbclar[k].boost = KNOCK_BUMP;
    }
}

/// The enemy on the tyre.
fn pushes(f: &mut Fight, k: usize, s: &mut Shove, x: f64) {
    let o = 1 - k;
    if gone(f, o) {
        // something has taken it off the tyre
        put_down(f, k, s.way, 0.0);
        s.part = Part::Misses;
        (s.x0, s.from, s.was, s.off, s.far) = (x, f.balls[k].p, f.balls[k].p, [0.0, 0.0], 0.3);
        return;
    }
    let u = clamp((x - BOMPS) / (TWANGS - BOMPS), 0.0, 1.0);
    // hard at first, then as hard as it can
    let e = 0.55 * ease_out(u) + 0.45 * u;
    // where it would be if the tyre had met it in the middle
    let line = geom::add(s.from, geom::scale(s.way, contact(f, k)));
    let base = between(s.at, line, smooth(u / 0.35));
    let foe = geom::add(base, geom::scale(s.way, s.far * e));
    take(f, k, foe, 1, 0.0);
    let me = geom::add(s.from, geom::scale(s.way, s.far * e));
    let q = inside(f, me, radius(f, k) + EDGE);
    f.brain.cbclar[k].v = geom::dot(geom::sub(q, f.balls[k].p), s.way) / f.rules.dt;
    f.brain.cbclar[k].slack = (1.0 - u) * 0.5;
    f.balls[k].p = q;
    s.was = q;
}

/// Beat 3: the rope is out.
fn twang(f: &mut Fight, k: usize, s: &mut Shove, x: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let caught = s.part == Part::Pushes && f.brain.cbclar[k].hand.is_some();
    let me = f.balls[k].p;
    if caught {
        haul(f, k, 1, s.t0 + 4.0 * beat);
        let foe = f.balls[o].p;
        let way = astray(f, s.way, 0.12);
        let room = to_rope(f, foe, way, radius(f, o));
        let steps = f.brain.cbclar[k].steps;
        let to = geom::add(foe, geom::scale(way, room));
        let high = 0.25 + 0.2 * room;
        let slam = DMG_SLAM + DMG_STEP * steps as f64;
        launch(
            f,
            k,
            to,
            (room / FLIES).max(0.05),
            high,
            2,
            0.5 * room,
            slam,
            KNOCK_SLAM,
        );
    }
    let steps = f.brain.cbclar[k].steps;
    let data = vec![
        fv(me[0]),
        fv(me[1]),
        fv(s.way[0]),
        fv(s.way[1]),
        iv(i64::from(caught)),
        iv(steps),
    ];
    f.ev("kc_twang", k as i64, data);
    (s.part, s.x0, s.from, s.was, s.off) = (Part::Yanked, x, me, me, [0.0, 0.0]);
    // how far the rope has it back: not into the enemy, nor over the post
    s.far = (dist(me, post(f)) - 1.6).clamp(0.0, YANK);
    let st = &mut f.brain.cbclar[k];
    (st.v, st.slack) = (0.0, 0.0);
}

/// The rope has it back, stern first.
fn yanked(f: &mut Fight, k: usize, s: &mut Shove, x: f64, dt: f64) {
    let home = unit(geom::sub(post(f), s.from));
    let to = geom::add(s.from, geom::scale(home, s.far));
    let u = (x - s.x0 - 0.08) / 0.45;
    course(f, k, s, between(s.from, to, ease_out(u)), dt);
    let st = &mut f.brain.cbclar[k];
    // its stern swings round to the post
    let turn = geom::wrap(ang(home) + PI - st.th);
    st.look = Some(st.th + clamp(turn, -0.05, 0.05));
    st.slack = 0.8 * smooth((u - 0.6) / 0.5);
}

/// Three toots, beat 1: astern, and the slack rope falls round the enemy's feet.
fn astern(f: &mut Fight, k: usize, s: &mut Shove, x: f64, dt: f64) {
    let o = 1 - k;
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let u = clamp(x - SAILS, 0.0, 1.0);
    follow(f, k, s, dt);
    // not into the enemy
    let room = (dist(s.from, foe) - STERN - radius(f, o) - 0.15).clamp(0.0, BACKS);
    let head = dirv(f.brain.cbclar[k].th);
    let left = clamp(room - dist(s.from, me), 0.0, BACKS);
    let step = geom::scale(head, -(left.min(2.6 * dt)));
    f.balls[k].p = inside(f, geom::add(me, step), radius(f, k) + EDGE);
    let st = &mut f.brain.cbclar[k];
    st.look = Some(ang(geom::sub(me, foe)));
    st.v = -if left > 0.0 { 2.6 } else { 0.0 };
    st.slack = 0.5 + 0.5 * u;
    if x >= BOMPS {
        let me = f.balls[k].p;
        (s.part, s.x0, s.from, s.was, s.off) = (Part::Ahead, BOMPS, me, me, [0.0, 0.0]);
        // ahead: away from the enemy, where there is room to run
        let away = unit(geom::sub(me, foe));
        s.way = [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5]
            .into_iter()
            .map(|a| rot(away, a))
            .find(|&w| to_rope(f, me, w, radius(f, k) + EDGE) >= 0.9)
            .unwrap_or(away);
        s.far = to_rope(f, me, s.way, radius(f, k) + EDGE).min(AHEAD);
    }
}

/// The loop is dragged to where the enemy's feet will be when it snaps.
fn follow(f: &Fight, k: usize, s: &mut Shove, dt: f64) {
    let secs = s.t0 + TWANGS * f.rules.beat - f.t;
    let gap = geom::sub(foresee(f, k, 0.8 * secs), s.aim);
    let d = geom::norm(gap);
    s.aim = geom::add(s.aim, geom::scale(gap, (LAYS * dt / d.max(1e-6)).min(1.0)));
}

/// Three toots, beat 2: full ahead until the loop snaps straight.
fn ahead(f: &mut Fight, k: usize, s: &mut Shove, x: f64, dt: f64) {
    let u = clamp(x - BOMPS, 0.0, 1.0);
    if x < LIES {
        follow(f, k, s, dt);
    } else if !s.laid {
        s.laid = true;
        let (t, t3) = (f.t, s.t0 + TWANGS * f.rules.beat);
        f.ev("kc_loop", k as i64, vec![fv(t), fv(t3), fv(s.aim[0]), fv(s.aim[1])]);
        tells::publish(f, k, tells::Shape::Circle { c: s.aim, r: 0.5 }, t3);
    }
    f.brain.cbclar[k].look = Some(ang(s.way));
    f.brain.cbclar[k].slack = 1.0 - 0.8 * u;
    let p = geom::add(s.from, geom::scale(s.way, s.far * u * (0.4 + 0.6 * u)));
    course(f, k, s, p, dt);
    if x >= TWANGS {
        snap(f, k, s);
    }
}

/// How far `p` is from the line between `a` and `b`.
fn off_line(p: V2, a: V2, b: V2) -> f64 {
    let ab = geom::sub(b, a);
    let u = geom::dot(geom::sub(p, a), ab) / geom::dot(ab, ab).max(1e-9);
    dist(p, between(a, b, clamp(u, 0.0, 1.0)))
}

/// Three toots, beat 3: the rope is straight, and whoever stood in it is not standing any more.
fn snap(f: &mut Fight, k: usize, s: &mut Shove) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let p = post(f);
    let caught = dist(foe, s.aim) < LOOP || off_line(foe, p, me) < TRIPS;
    // the rope lifts it over to the side it is on
    let line = unit(geom::sub(me, p));
    let side = right_of(line, geom::sub(foe, p));
    let across = rot(line, if side >= 0.0 { 1.2 } else { -1.2 });
    let way = if to_rope(f, foe, across, radius(f, o)) >= 1.0 {
        across
    } else {
        unit(geom::scale(foe, -1.0))
    };
    let way = astray(f, way, 0.3);
    let pushable = caught && free(f, o);
    let hurt = caught && !gone(f, o) && !f.balls[o].held && hit(f, k, DMG_SNAP, "rope_trip", foe, true);
    if hurt {
        haul(f, k, 1, s.t0 + 4.0 * f.rules.beat);
        if pushable && f.winner.is_none() {
            take(f, k, foe, 3, 0.0);
            let far = to_rope(f, foe, way, radius(f, o)).min(1.7);
            let to = geom::add(foe, geom::scale(way, far));
            launch(f, k, to, 0.42, 1.5, 3, 1.0, 0.0, KNOCK_SNAP);
        }
    }
    let data = vec![fv(foe[0]), fv(foe[1]), fv(way[0]), fv(way[1]), iv(i64::from(hurt))];
    f.ev("kc_snap", k as i64, data);
    (s.part, s.x0, s.from, s.was, s.off) = (Part::Yanked, TWANGS, me, me, [0.0, 0.0]);
    s.far = (dist(me, p) - 1.6).clamp(0.0, 0.5);
    let st = &mut f.brain.cbclar[k];
    (st.v, st.slack) = (0.0, 0.0);
}

/// A hard hit: once round, and the shove is lost. In the bar after it nothing turns it.
fn spin(f: &mut Fight, k: usize, s: &mut Shove, x: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    (s.part, s.x0, s.spun) = (Part::Spins, x, 0.0);
    s.head = dirv(f.brain.cbclar[k].th);
    let st = &mut f.brain.cbclar[k];
    st.braced = s.t0 + 8.0 * beat;
    st.look = None;
    f.ev("kc_spin", k as i64, vec![fv(t), fv(t + beat)]);
}

/// Between two shoves it steams round to where the next one starts from (`hurry` 0..1).
fn cruise(f: &mut Fight, k: usize, hurry: f64, dt: f64) {
    f.brain.cbclar[k].look = None;
    let foe = foresee(f, k, 0.4);
    let to = flank(f, k, foe);
    sail(f, k, to, CRUISE + 1.2 * hurry, dt);
    let s = &mut f.brain.cbclar[k];
    s.slack += (0.6 - s.slack) * (4.0 * dt).min(1.0);
}

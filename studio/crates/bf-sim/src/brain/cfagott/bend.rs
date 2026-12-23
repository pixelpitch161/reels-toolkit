//! THERE'S YOUR PROBLEM, the plumber's level-3 special (form 1's HOT PIPES): the instrument is five and a half metres of
//! pipe folded up, and here is a bigger one. It unfolds across the ring (beat 0), the wrench knocks the enemy into its mouth
//! (1, or up to three beats later), and a bulge goes round the bends (2, 2½, 3), and sticks. The pipe swells and turns red.
//! The plumber looks into the bell. A duck falls out of it (4). It turns its back (5). BANG (6): the enemy flies out of
//! the bell across the whole ring.
//!
//! The pipe lies as seen on the screen, mirrored by `m` (+1 or -1), whichever mouth is nearer the enemy: [`path`] gives
//! it in units across and down the screen.
//!
//! Events (all of fighter `k`): `cfb_start` (`m`, when the first blow falls); `cfb_swing` (1 if it hit, x, y); `cfb_wait`
//! (the new beat's time): the blow missed, the next one is a beat later; `cfb_in` (when it is in the mouth); `cfb_bend`
//! (which, x, y); `cfb_stuck` (x, y, when it bursts); `cfb_duck`; `cfb_turn`; `cfb_bang` (x, y, the way x, y, 1 with the
//! enemy in it); `cfb_end`.
//!
//! Hits: `shove`, `bend`, `bang`.

use super::{
    Does, FAR, HOLD, Is, NEAR, STROLL, aloft, ang, between, carry, clamp, dist, done, from_screen, fv, go, guess,
    hindered, iv, jaws, now, point, rolled, seize, takeable, throw, when,
};
use crate::brain::{tells, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The pipe's corners, across and down the screen, for `m` = 1: the mouth, three runs, the bell.
pub const PATH: [[f64; 2]; 8] = [
    [2.2, -1.15],
    [-2.0, -1.15],
    [-2.0, -0.4],
    [2.0, -0.4],
    [2.0, 0.35],
    [-2.0, 0.35],
    [-2.0, 1.1],
    [-0.9, 1.1],
];
/// How much of the way each bend is at (its corners are the path's), when the bulge gets there.
const BENDS: [(usize, f64); 3] = [(2, 2.0), (4, 2.5), (6, 3.0)];
/// The beats: the blow, in the mouth, stuck, the duck, it turns its back, FIXED., the BANG, the end.
const BLOW: f64 = 1.0;
const IN: f64 = 1.55;
const DUCK: f64 = 4.0;
const BACK: f64 = 5.0;
const SAYS: f64 = 5.4;
const BANG: f64 = 6.0;
const LONG: f64 = 8.0;
/// How often the blow may miss before the pipe goes off without anybody in it.
const TRIES: i64 = 4;
const RUN: f64 = 6.0;
const FLUNG: f64 = 10.5;

const DMG_SHOVE: f64 = 2.0 * super::TUNE;
const DMG_BEND: f64 = 1.0 * super::TUNE;
const DMG_BANG: f64 = 11.0 * super::TUNE;
/// Nobody in it: what it does to an enemy this near the bell's line.
const DMG_NEAR: f64 = 5.0 * super::TUNE;
const SIDE: f64 = 1.1;

/// One under way.
#[derive(Clone, Debug)]
pub(super) struct Bend {
    x0: f64,
    m: f64,
    tries: i64,
    /// Where the blow took the enemy.
    from: V2,
    inside: bool,
    bends: usize,
    /// The pipe is shut and under pressure (with the enemy in it or not); it has burst.
    shut: bool,
    banged: bool,
    /// How much it has shown of the wait: the duck, the turned back, FIXED.
    shown: usize,
}

/// A point of the pipe: `u` along the straight from corner `i` to the next.
fn at(m: f64, i: usize, u: f64) -> V2 {
    let (a, b) = (PATH[i], PATH[(i + 1).min(PATH.len() - 1)]);
    from_screen(m * (a[0] + (b[0] - a[0]) * u), a[1] + (b[1] - a[1]) * u)
}

/// Where the bulge is on beat `s` (from [`IN`] to the third bend).
fn bulge(m: f64, s: f64) -> V2 {
    let mut from = (0usize, IN);
    for (corner, x) in BENDS {
        if s < x {
            // from corner `from.0` to `corner` in even speed over the straights between
            let legs: Vec<f64> = (from.0..corner).map(|i| dist(at(m, i, 0.0), at(m, i, 1.0))).collect();
            let all: f64 = legs.iter().sum();
            let mut way = all * clamp((s - from.1) / (x - from.1), 0.0, 1.0);
            for (n, l) in legs.iter().enumerate() {
                if way <= *l {
                    return at(m, from.0 + n, way / l.max(1e-9));
                }
                way -= l;
            }
            return at(m, corner, 0.0);
        }
        from = (corner, x);
    }
    at(m, 6, 0.0)
}

/// It begins, on a bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let x0 = now(f, k).round();
    let foe = guess(f, 1 - k, f.rules.beat);
    let me = f.balls[k].p;
    // the mouth nearer the enemy, unless the plumber stands on that side of it
    let cost = |m: f64| {
        let mouth = at(m, 0, 0.0);
        dist(mouth, foe) + 0.4 * dist(behind(foe, mouth), me)
    };
    let m = if cost(1.0) <= cost(-1.0) { 1.0 } else { -1.0 };
    f.brain.cfagott[k].bend = Some(Bend {
        x0,
        m,
        tries: 0,
        from: foe,
        inside: false,
        bends: 0,
        shut: false,
        banged: false,
        shown: 0,
    });
    let t = when(f, k, x0 + BLOW);
    f.ev("cfb_start", k as i64, vec![fv(m), fv(t)]);
}

/// Where it stands to knock an enemy at `foe` into the mouth.
fn behind(foe: V2, mouth: V2) -> V2 {
    geom::add(foe, geom::scale(unit(geom::sub(foe, mouth)), HOLD - 0.3))
}

fn end(f: &mut Fight, k: usize, x: f64) {
    f.brain.cfagott[k].bend = None;
    f.ev("cfb_end", k as i64, vec![]);
    done(f, k, x.round() as i64);
}

/// The fighter's step while it lasts.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut b) = f.brain.cfagott[k].bend.take() else {
        return;
    };
    let s = now(f, k) - b.x0;
    if b.shut {
        pressure(f, k, &mut b, s, dt);
    } else {
        shove(f, k, &mut b, s, dt);
    }
    let (over, x) = (b.banged && s >= LONG - 1e-6, b.x0 + LONG);
    f.brain.cfagott[k].bend = Some(b);
    if over {
        end(f, k, x);
    }
}

/// Beat 0 to the blow: it runs round behind the enemy.
fn shove(f: &mut Fight, k: usize, b: &mut Bend, s: f64, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let able = !hindered(f, k);
    let left = (BLOW - s) * beat;
    let (me, mouth) = (f.balls[k].p, at(b.m, 0, 0.0));
    if left > 1e-6 {
        if able {
            let to = guess(f, o, left);
            let spot = behind(to, mouth);
            // where there is no room behind it, from the side will do
            let spot = super::inside(f, spot, radius(f, k) + 0.03);
            let speed = clamp(1.3 * dist(spot, me) / left.max(0.05), 3.0, RUN);
            go(f, k, spot, speed, dt);
            let q = geom::sub(to, f.balls[k].p);
            point(f, k, ang(q), 14.0, dt);
            jaws(f, k, 0.5, clamp(geom::norm(q), NEAR, FAR), dt);
            f.brain.cfagott[k].does = if left > 0.16 * beat { Does::Winds } else { Does::Swings };
            let was = s - dt / beat;
            if was < BLOW - 0.6 && s >= BLOW - 0.6 {
                let t = when(f, k, b.x0 + BLOW);
                tells::publish(f, k, tells::Shape::Circle { c: to, r: 0.6 }, t);
            }
        }
        return;
    }
    let foe = f.balls[o].p;
    let q = geom::sub(foe, me);
    let near = able && geom::norm(q) < FAR + 0.6 && !aloft(f, k);
    let free = takeable(f, o);
    let edge = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
    let hit = near && f.damage(k, o, DMG_SHOVE, "shove", edge, b.tries);
    b.tries += 1;
    f.ev(
        "cfb_swing",
        k as i64,
        vec![iv(i64::from(hit)), fv(edge[0]), fv(edge[1])],
    );
    if hit && free {
        b.inside = true;
        b.shut = true;
        b.from = foe;
        seize(f, o);
        let st = &mut f.brain.cfagott[k];
        st.foe_is = Is::Held;
        st.flight = None;
        let (t, t1) = (when(f, k, b.x0 + IN), when(f, k, b.x0 + BANG));
        f.ev("cfb_in", k as i64, vec![fv(t), fv(t1)]);
        return;
    }
    if b.tries >= TRIES {
        // nobody goes in: it goes off all the same
        b.shut = true;
        b.x0 -= BANG - BLOW - 1.0;
        b.shown = 2;
        let t = when(f, k, b.x0 + BANG);
        f.ev("cfb_stuck", k as i64, vec![fv(mouth[0]), fv(mouth[1]), fv(t)]);
        return;
    }
    b.x0 += 1.0;
    let t = when(f, k, b.x0 + BLOW);
    f.ev("cfb_wait", k as i64, vec![fv(t)]);
}

/// The enemy is in the pipe, or on its way there.
fn pressure(f: &mut Fight, k: usize, b: &mut Bend, s: f64, dt: f64) {
    let o = 1 - k;
    let bell = at(b.m, 7, 0.0);
    let way = from_screen(b.m, 0.0);
    if b.inside && (!f.balls[o].held || f.balls[o].grabbed || f.balls[o].smashed > 0.0) {
        // something of its own got it out: the pipe goes off without it
        b.inside = false;
        f.brain.cfagott[k].foe_is = Is::Free;
        f.brain.cfagott[k].foe_up = 0.0;
    }
    if b.inside {
        let mouth = at(b.m, 0, 0.0);
        if s < IN {
            let u = clamp((s - BLOW) / (IN - BLOW), 0.0, 1.0);
            carry(f, o, between(b.from, mouth, u), true);
            let st = &mut f.brain.cfagott[k];
            st.foe_up = 1.1 * 4.0 * u * (1.0 - u);
            st.foe_turn += dt * 14.0;
        } else {
            let st = &mut f.brain.cfagott[k];
            st.foe_is = Is::Piped;
            st.foe_up = 0.0;
            carry(f, o, bulge(b.m, s), true);
            while b.bends < BENDS.len() && s >= BENDS[b.bends].1 - 1e-6 {
                let p = f.balls[o].p;
                f.damage(k, o, DMG_BEND, "bend", p, b.bends as i64);
                f.ev("cfb_bend", k as i64, vec![iv(b.bends as i64), fv(p[0]), fv(p[1])]);
                b.bends += 1;
                if b.bends == BENDS.len() {
                    let t = when(f, k, b.x0 + BANG);
                    f.ev("cfb_stuck", k as i64, vec![fv(p[0]), fv(p[1]), fv(t)]);
                }
            }
        }
        f.balls[o].boost = 0.0;
    }
    behave(f, k, b, s, dt);
    if b.banged || s < BANG - 1e-6 {
        return;
    }
    b.banged = true;
    let with = std::mem::take(&mut b.inside);
    f.ev(
        "cfb_bang",
        k as i64,
        vec![fv(bell[0]), fv(bell[1]), fv(way[0]), fv(way[1]), iv(i64::from(with))],
    );
    if with {
        let dmg = rolled(f, DMG_BANG);
        carry(f, o, bell, true);
        f.damage(k, o, dmg, "bang", bell, 0);
        f.balls[o].boost = 0.0;
        // (clean across the ring: it does not skip over the leaks)
        throw(f, k, way, FLUNG, 0.6, 0.6, 1.0, -1, false);
        return;
    }
    let foe = f.balls[o].p;
    let end = geom::add(bell, geom::scale(way, 4.5));
    if dist(geom::seg_pt(foe, bell, end), foe) < SIDE + radius(f, o) {
        let dmg = rolled(f, DMG_NEAR);
        if f.damage(k, o, dmg, "bang", foe, 1) {
            f.knock(o, way, 1.2);
        }
    }
}

/// What the plumber does meanwhile: it walks to the bell, looks in, turns its back, and steps aside just in time.
fn behave(f: &mut Fight, k: usize, b: &mut Bend, s: f64, dt: f64) {
    if hindered(f, k) {
        return;
    }
    let bell = at(b.m, 7, 0.0);
    let way = from_screen(b.m, 0.0);
    let down = from_screen(0.0, 1.0);
    let looks = geom::add(bell, geom::add(geom::scale(way, 1.5), geom::scale(down, 0.35)));
    let clear = geom::add(bell, geom::add(geom::scale(way, 0.9), geom::scale(down, 1.7)));
    let foe = f.balls[1 - k].p;
    if s < 1.6 {
        f.brain.cfagott[k].does = Does::Swings;
    } else if s < BACK {
        let left = go(f, k, looks, 3.4, dt);
        f.brain.cfagott[k].does = if left < 0.4 { Does::Peers } else { Does::Walks };
        let me = f.balls[k].p;
        point(f, k, ang(geom::sub(bell, me)), 8.0, dt);
    } else if s < BANG + 0.5 {
        go(f, k, clear, 3.6, dt);
        f.brain.cfagott[k].does = Does::Leaves;
    } else {
        f.brain.cfagott[k].does = Does::Shrugs;
        let me = f.balls[k].p;
        go(f, k, between(me, foe, 0.2), STROLL * 0.5, dt);
    }
    if s > 1.6 {
        jaws(f, k, 0.5, NEAR, dt);
    }
    let marks = [DUCK, BACK, SAYS];
    while b.shown < marks.len() && s >= marks[b.shown] - 1e-6 {
        match b.shown {
            0 => f.ev("cfb_duck", k as i64, vec![fv(bell[0]), fv(bell[1])]),
            1 => f.ev("cfb_turn", k as i64, vec![]),
            _ => {
                let me = f.balls[k].p;
                f.ev("cf_say", k as i64, vec![iv(0), fv(me[0]), fv(me[1])]);
            }
        }
        b.shown += 1;
    }
}

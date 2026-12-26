//! Its level 3 special, FLOOR IS LAVA (12 beats): the floor cracks, a volcano comes up behind the top post and erupts, the
//! floor sinks and leaves four rocks. The enemy is popped onto the nearest; twice the rock under it sinks. The Ukulele rides
//! a slow fat red wave meanwhile, and its wooden board burns away under it. It looks at the stump. It looks at the enemy. It
//! surfs the ENEMY down the lava, until a blue wave meets the red one: steam, and the enemy is in the ropes.
//!
//! Events: `ukl_start` (when, the beat, the three rocks the enemy will stand on (0 top, 1 right, 2 bottom, 3 left)); `ukl_pop`
//! (which hop, the rock, from x, y, to x, y, when it is there); `ukl_sink` (the rock); `ukl_mount` (x, y, when it is on);
//! `ukl_ride` (from x, y, to x, y, until when); `ukl_carve` (which, x, y); `ukl_hiss` (x, y, way x, y); `ukl_end`. Hits:
//! `lava`, `surf`, `hiss`, `rope_slam`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    Clock, D2, DMG_SLAM, Does, FLOAT, away, clamp, force, free, from_screen, fv, geom, gripped, hands_off, inside, iv,
    lerp, lost, on_beat, on_screen, release, seat, side_of, smooth, sway, take, take_whole, unit,
};
use crate::fight::{Fight, radius};
use crate::geom::V2;

/// Beats from its start: the eruption, the two rocks under the enemy that sink, it looks at the stump, at the enemy, it is
/// on it, the blue wave, the end.
pub const ERUPT: f64 = 2.0;
pub const SINKS: [f64; 2] = [3.0, 4.0];
pub const STUMP: f64 = 5.0;
pub const LOOK: f64 = 6.0;
pub const RIDE: f64 = 7.0;
pub const HISS: f64 = 10.0;
pub const OVER: f64 = 11.6;
/// Beats a hop from rock to rock takes, and how high it goes (ring units).
const HOP: f64 = 0.7;
const HIGH: f64 = 2.2;
/// The rocks' places, and how high their tops are (ring units).
const SPOT: f64 = 1.45;
pub const ROCK: f64 = 0.35;
/// How far up the picture from the enemy the Ukulele stands on its stump.
const ABOVE: f64 = 1.7;
/// How high it stands on the enemy.
pub const ON_IT: f64 = 1.75;
/// How far it surfs the enemy.
const DOWN: f64 = 3.8;
const DMG_LAVA: f64 = 2.5;
const DMG_SURF: f64 = 3.0;
const DMG_HISS: f64 = 8.0;

/// A FLOOR IS LAVA under way.
#[derive(Clone, Copy, Debug)]
pub struct Lava {
    c: Clock,
    /// The rocks the enemy stands on, one after the other, and how many of them have sunk.
    rocks: [usize; 3],
    done: usize,
    /// Its hop: since when, from where, to where.
    hop: Option<(f64, V2, V2)>,
    /// Which side of the enemy the Ukulele circles, and where it was as it mounted.
    side: f64,
    from: V2,
    to: V2,
    carves: usize,
}

/// Where rock `i` is.
pub fn rock(i: usize) -> V2 {
    [[-SPOT, -SPOT], [SPOT, -SPOT], [SPOT, SPOT], [-SPOT, SPOT]][i % 4]
}

/// The three rocks an enemy at `p` that is going along `v` will stand on: the nearest but never the top one, then a
/// neighbour the way it is heading, and last never the bottom one, so that there is somewhere to ride down to.
fn path(p: V2, v: V2) -> [usize; 3] {
    let far = |i: usize| geom::norm(geom::sub(rock(i), p));
    let first = (1..4).min_by(|&a, &b| far(a).total_cmp(&far(b))).unwrap_or(2);
    let next = [(first + 1) % 4, (first + 3) % 4];
    let ahead = |i: usize| geom::dot(unit(geom::sub(rock(i), rock(first))), v);
    let second = if ahead(next[0]) >= ahead(next[1]) {
        next[0]
    } else {
        next[1]
    };
    // (and on round the ring the same way: that is opposite the first, so it is never the bottom one unless the first was the
    // top one, which it never is)
    [first, second, (first + 2) % 4]
}

/// Starts it, on the bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let b = &f.balls[1 - k];
    let rocks = path(b.p, unit(b.v));
    let side = if on_screen(b.p).0 > 0.0 { -1.0 } else { 1.0 };
    f.brain.ukulele[k].lava = Some(Lava {
        c: Clock::new(t0),
        rocks,
        done: 0,
        hop: None,
        side,
        from: [0.0; 2],
        to: [0.0; 2],
        carves: 0,
    });
    let beat = f.rules.beat;
    let mut data = vec![fv(t0), fv(beat)];
    data.extend(rocks.iter().map(|&i| iv(i as i64)));
    f.ev("ukl_start", k as i64, data);
}

/// Where the Ukulele is on its red wave, `since` beats after the start: from the ropes in one long turn round the enemy's
/// rocks, until it is above the last one.
fn round(d: &Lava, since: f64) -> V2 {
    let last = rock(d.rocks[2]);
    let end = geom::add(last, geom::scale(D2, -ABOVE));
    let u = smooth((since - 0.6) / (STUMP - 0.9));
    let (x, y) = on_screen(end);
    let start = from_screen(-d.side * 1.2, -2.9);
    let (sx, sy) = on_screen(start);
    // (a wide S across the upper half of the ring)
    let bend = dmath::sin(PI * u) * dmath::sin(2.0 * PI * u);
    from_screen(
        sx + (x - sx) * u + 2.1 * d.side * bend,
        sy + (y - sy) * u + 0.7 * dmath::sin(PI * u),
    )
}

/// The enemy goes to rock `i`.
fn pop(f: &mut Fight, k: usize, d: &mut Lava, i: usize) {
    let o = 1 - k;
    let from = f.balls[o].p;
    let to = rock(d.rocks[i]);
    let t1 = f.t + HOP * f.rules.beat;
    hands_off(f, o);
    f.balls[o].boost = 0.0;
    f.balls[o].slow = 0.0;
    f.brain.ukulele[k].does = Does::Hops;
    d.hop = Some((f.t, from, to));
    take_whole(f, k, from);
    f.ev(
        "ukl_pop",
        k as i64,
        vec![
            iv(i as i64),
            iv(d.rocks[i] as i64),
            fv(from[0]),
            fv(from[1]),
            fv(to[0]),
            fv(to[1]),
            fv(t1),
        ],
    );
}

/// The enemy where the lava has it this step.
fn hold(f: &mut Fight, k: usize, d: &mut Lava) {
    if f.brain.ukulele[k].foe.is_none() {
        return;
    }
    let Some((t0, from, to)) = d.hop else {
        return;
    };
    let u = clamp((f.t - t0) / (HOP * f.rules.beat), 0.0, 1.0);
    if u < 1.0 {
        f.brain.ukulele[k].foe_z = ROCK * u + HIGH * 4.0 * u * (1.0 - u);
        take_whole(f, k, lerp(from, to, u));
        return;
    }
    if f.brain.ukulele[k].does == Does::Hops {
        // on its feet, and its weapon awake again
        f.brain.ukulele[k].does = Does::Rock;
        f.brain.ukulele[k].foe = None;
        f.brain.ukulele[k].foe_z = ROCK;
    }
    f.balls[1 - k].p = to;
    take(f, k, to);
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut d) = f.brain.ukulele[k].lava else {
        return;
    };
    if lost(f, k) || (f.brain.ukulele[k].foe.is_some() && gripped(f, o)) {
        end(f, k);
        return;
    }
    let since = d.c.since(t, beat);
    let due = |b: f64| since + 1e-9 >= b;
    if d.done < 5 {
        hold(f, k, &mut d);
    }
    let foe = f.balls[o].p;
    if since < RIDE - 0.45 {
        seat(f, k, 40_000, round(&d, since), FLOAT, 1.2, true);
        d.from = f.balls[k].p;
    } else if since < HISS {
        // onto the enemy
        let u = clamp((since - RIDE + 0.45) / 0.45, 0.0, 1.0);
        let z = FLOAT + (ON_IT - FLOAT) * u + 1.3 * 4.0 * u * (1.0 - u);
        seat(f, k, 40_000, lerp(d.from, foe, u), z, 1.2, true);
    } else {
        // off it, up the picture
        let u = clamp((since - HISS) / 0.9, 0.0, 1.0);
        let to = geom::add(d.to, geom::scale(D2, -2.0));
        seat(
            f,
            k,
            40_000,
            lerp(d.to, to, smooth(u)),
            ON_IT + (FLOAT - ON_IT) * u + 1.2 * 4.0 * u * (1.0 - u),
            1.2,
            true,
        );
    }
    match d.done {
        0 if due(ERUPT) => {
            if !free(f, k) {
                if !d.c.wait(f, k, 1) {
                    end(f, k);
                    return;
                }
            } else {
                pop(f, k, &mut d, 0);
                d.done = 1;
            }
        }
        i @ 1..=2 if due(SINKS[i - 1]) => {
            f.ev("ukl_sink", k as i64, vec![iv(d.rocks[i - 1] as i64)]);
            f.damage(k, o, DMG_LAVA * force(f, k), "lava", foe, 0);
            pop(f, k, &mut d, i);
            d.done = i + 1;
        }
        3 if due(RIDE - 0.45) => {
            let at = t + 0.45 * beat;
            f.ev("ukl_mount", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(at)]);
            d.done = 4;
        }
        4 if due(RIDE) => {
            // down the picture, and to the middle if there is no way straight down
            let (x, _) = on_screen(foe);
            let lim = f.rules.a - radius(f, o);
            let way = unit(from_screen(-0.85 * x / DOWN.max(1.0) * 1.6, 1.0));
            d.from = foe;
            d.to = inside(geom::add(foe, geom::scale(way, DOWN)), lim);
            f.brain.ukulele[k].does = Does::Ridden;
            hands_off(f, o);
            let until = d.c.t0 + HISS * beat;
            f.ev(
                "ukl_ride",
                k as i64,
                vec![fv(foe[0]), fv(foe[1]), fv(d.to[0]), fv(d.to[1]), fv(until)],
            );
            d.done = 5;
        }
        _ => {}
    }
    if d.done == 5 {
        let u = clamp((since - RIDE) / (HISS - RIDE), 0.0, 1.0);
        let p = lerp(d.from, d.to, u);
        // (nobody plays with somebody standing on it)
        take_whole(f, k, p);
        f.brain.ukulele[k].foe_z = 0.25;
        while d.carves < 3 && due(RIDE + d.carves as f64) {
            f.ev("ukl_carve", k as i64, vec![iv(d.carves as i64), fv(p[0]), fv(p[1])]);
            f.damage(k, o, DMG_SURF * force(f, k), "surf", p, d.carves as i64);
            d.carves += 1;
        }
        if due(HISS) {
            let x = on_screen(p).0;
            let u = unit(from_screen(if x > 0.0 { 1.0 } else { -1.0 }, 0.35));
            f.ev("ukl_hiss", k as i64, vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1])]);
            let dmg = DMG_HISS * sway(f) * force(f, k);
            f.damage(k, o, dmg, "hiss", p, 0);
            away(f, k, t, 0.8, u, 9.0, 1.2, 380.0, 0.5 * DMG_SLAM, super::Kind::Falls);
            d.done = 7;
        }
    }
    if since >= OVER {
        end(f, k);
        return;
    }
    f.brain.ukulele[k].lava = Some(d);
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    if f.brain.ukulele[k].foe.is_some() && f.brain.ukulele[k].trip.is_none() {
        release(f, k, geom::sub(f.balls[1 - k].p, f.balls[k].p), 0.0);
    }
    let next = f.brain.ukulele[k].waves.rem_euclid(3);
    let side = side_of(f, k, next);
    let s = &mut f.brain.ukulele[k];
    s.lava = None;
    s.side = side;
    f.ev("ukl_end", k as i64, Vec::<Value>::new());
}

//! BAD HAIR DAY, its low special, 14 beats, once in a fight: a blue snake takes ours by the scruff of its neck, ball and
//! all, and is gone with it. Medusa rises behind the ring, asleep, and ours is one of her hairs, its ball the jewel on her
//! brow. Her eyes open; two beams come in from both sides and close on the enemy like pincers, and it is stone. Hair by
//! hair the snakes bite the statue; ours comes last, and bursts it. The beams stand on the clean glass and bounce back into
//! her own eyes.
//!
//! In the engine its ball stands at the back corner of the ring meanwhile, out of everybody's reach
//! ([`State::away`](super::State)); nothing can hurt it there.
//!
//! Events: `opc_start` (t0, the ball x, y), `opc_beams` (30 a second: the two spots x, y, x, y), `opc_stone` (1 half or 2
//! whole; x, y), `opc_hair` (which, x, y, 1 if it hurt), `opc_ours` (x, y, 1 if it hit), `opc_glance` (x, y), `opc_hop`
//! (where the ball lands x, y, when), `opc_end` (1 if it ran to its end). Hits: `stone`, `hair`, `gorgon`.

use super::{
    EDGE, between, bv, clamp, dist, done, free, from_screen, fv, gone, hit, home, iv, leave, on_screen, put_down,
    shift, stand, take, unit,
};
use crate::ball::Slot;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats: the ball is gone; the enemy is nudged to where she can see it, until her eyes open; both beams should have
/// it, and have it whether they do or not; it is stone; ours; the beams bounce; the ball hops out, and lands; the end.
const GONE: f64 = 1.0;
const NUDGED: f64 = 2.0;
const OPEN: f64 = 6.0;
const PINCHED: f64 = 7.5;
const BLINKS: f64 = 8.0;
const STONE: f64 = 8.0;
const OURS: f64 = 11.0;
const GLANCE: f64 = 11.5;
const HOPS: f64 = 13.0;
const LANDS: f64 = 13.5;
const ENDS: f64 = 14.0;
/// The five hairs' bites.
const HAIRS: [f64; 5] = [8.0, 8.5, 9.0, 9.5, 10.0];
/// Where the enemy is wanted: across the screen, and toward the camera from the middle; how fast it is nudged there
/// (units a second).
const WANTED: (f64, f64, f64) = (1.2, 0.0, 1.6);
const NUDGE: f64 = 2.0;
/// The spots: how near one must be to have the enemy, and their pace at least and at most (units a second).
const SPOT: f64 = 0.45;
const PACE: (f64, f64) = (4.0, 9.0);
/// With one spot on it, it is stone to the waist and goes at this share of its pace.
const HEAVY: f64 = 0.5;
/// Beats it takes to turn to stone.
const CLIMBS: f64 = 0.5;
/// How much of a hit lands on its ball while the blue one has it by the neck.
const SCRUFF: f64 = 0.5;
/// Damage, of 100 HP.
const DMG_STONE: f64 = 4.0;
const DMG_HAIR: f64 = 1.0;
const DMG_OURS: f64 = 11.0;

/// The special under way.
#[derive(Clone, Debug)]
pub struct Hair {
    pub(super) t0: f64,
    /// The two spots, and which of them has the enemy.
    spots: Option<[V2; 2]>,
    has: [bool; 2],
    /// The beat on which both had it, and whether it is whole.
    pinned: Option<f64>,
    whole: bool,
    hairs: usize,
    ours: bool,
    glance: bool,
    /// Where the ball comes down again.
    lands: Option<V2>,
    t_beams: f64,
}

/// How much of a hit lands on its ball on beat `x`.
pub(super) fn guard(x: f64) -> f64 {
    if x < LANDS { SCRUFF } else { 1.0 }
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Hair {
    let me = f.balls[k].p;
    f.ev("opc_start", k as i64, vec![fv(t0), fv(me[0]), fv(me[1])]);
    Hair {
        t0,
        spots: None,
        has: [false; 2],
        pinned: None,
        whole: false,
        hairs: 0,
        ours: false,
        glance: false,
        lands: None,
        t_beams: 0.0,
    }
}

/// The back corner of the ring, under her chin: where its ball stands meanwhile.
fn corner(f: &Fight, k: usize) -> V2 {
    let lim = f.rules.a - radius(f, k) - EDGE;
    [-lim, -lim]
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Hair, dt: f64) -> Option<Hair> {
    let (o, beat) = (1 - k, f.rules.beat);
    let x = (f.t - s.t0) / beat + 1e-9;
    place(f, k, &mut s, x);
    if x >= OPEN && !s.whole && s.pinned.is_none() {
        beams(f, k, &mut s, x, dt);
    }
    if let Some(x1) = s.pinned
        && !s.ours
    {
        if f.brain.ophi[k].hand.is_some() || free(f, o) {
            let p = f.brain.ophi[k].hand.unwrap_or(f.balls[o].p);
            take(f, k, p);
        }
        if !s.whole && x >= STONE.max(x1 + CLIMBS) - 1e-6 {
            s.whole = true;
            stone(f, k, 2);
            let p = f.balls[o].p;
            hit(f, k, DMG_STONE, "stone", p, false);
        }
        f.brain.ophi[k].foe = if s.whole { 8 } else { 7 };
    } else if s.has.iter().any(|&h| h) && !s.ours {
        f.brain.ophi[k].foe = 7;
    }
    while s.hairs < HAIRS.len() && x >= HAIRS[s.hairs] {
        s.hairs += 1;
        // (the first pair bites hard glass if it is not stone yet: that hurts nobody but them)
        let p = f.balls[o].p;
        let hurt = s.whole && hit(f, k, DMG_HAIR, "hair", p, false);
        let data = vec![iv(s.hairs as i64), fv(p[0]), fv(p[1]), bv(hurt)];
        f.ev("opc_hair", k as i64, data);
    }
    if !s.ours && x >= OURS {
        s.ours = true;
        let p = f.balls[o].p;
        let landed = !gone(f, o) && hit(f, k, DMG_OURS, "gorgon", p, true);
        // freed, not thrown: the beams still stand on it
        put_down(f, k, super::D);
        f.balls[o].boost = 0.0;
        f.balls[o].slow = 0.0;
        f.ev("opc_ours", k as i64, vec![fv(p[0]), fv(p[1]), bv(landed)]);
    }
    if !s.glance && x >= GLANCE {
        s.glance = true;
        let p = f.balls[o].p;
        f.ev("opc_glance", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if x >= ENDS {
        done(f, k, s.t0, Slot::Low, 0.0);
        f.ev("opc_end", k as i64, vec![iv(1)]);
        return None;
    }
    Some(s)
}

/// Where its ball is: by the scruff of its neck, gone, and back in the ring with a hop.
fn place(f: &mut Fight, k: usize, s: &mut Hair, x: f64) {
    if x < GONE {
        let p = f.balls[k].p;
        stand(f, k, p);
        return;
    }
    let back = corner(f, k);
    if x < HOPS {
        if !super::stopped(f, k) {
            leave(f, k);
        }
        stand(f, k, back);
        return;
    }
    let to = match s.lands {
        Some(to) => to,
        None => {
            let to = clear(f, k);
            s.lands = Some(to);
            let t = s.t0 + LANDS * f.rules.beat;
            f.ev("opc_hop", k as i64, vec![fv(to[0]), fv(to[1]), fv(t)]);
            to
        }
    };
    if x < LANDS {
        stand(f, k, between(back, to, (x - HOPS) / (LANDS - HOPS)));
    } else {
        home(f, k);
        // (its last half beat it is a ball like any other)
        f.brain.ophi[k].stand = None;
    }
}

/// Where there is room to land: in front of her, and not on the enemy.
fn clear(f: &Fight, k: usize) -> V2 {
    let foe = f.balls[1 - k].p;
    let spots = [(0.0, -1.7), (-1.5, -1.0), (1.5, -1.0), (0.0, -0.6)].map(|(a, b)| from_screen(a, b));
    let far = spots.into_iter().find(|&q| dist(q, foe) > 2.0);
    far.unwrap_or(spots[0])
}

/// The two spots come in from the ropes to the left and the right of the enemy, and close on it.
fn beams(f: &mut Fight, k: usize, s: &mut Hair, x: f64, dt: f64) {
    let (o, beat, t) = (1 - k, f.rules.beat, f.t);
    let foe = f.balls[o].p;
    let mut spots = s.spots.unwrap_or_else(|| {
        let (_, b) = on_screen(foe);
        let far = f.rules.a * std::f64::consts::SQRT_2 - b.abs();
        [from_screen(-far, b), from_screen(far, b)]
    });
    let left = ((PINCHED - x) * beat).max(dt);
    for (spot, has) in spots.iter_mut().zip(&mut s.has) {
        let way = geom::sub(foe, *spot);
        let far = geom::norm(way);
        let pace = if *has {
            PACE.1
        } else {
            clamp(far / left, PACE.0, PACE.1)
        };
        *spot = if far <= pace * dt {
            foe
        } else {
            geom::add(*spot, geom::scale(way, pace * dt / far))
        };
        *has = *has || far <= SPOT;
    }
    // (she blinks: when her eyes are open again they are both on it)
    if x >= BLINKS {
        spots = [foe; 2];
        s.has = [true; 2];
    }
    let before = s.spots.is_some();
    s.spots = Some(spots);
    if s.has.iter().any(|&h| h) {
        let b = &mut f.balls[o];
        b.slow = b.slow.max(0.05);
        b.slow_mult = HEAVY;
    }
    if s.has == [true; 2] {
        s.pinned = Some(x);
        stone(f, k, 1);
    }
    if !before || t + 1e-9 >= s.t_beams {
        s.t_beams = t + 1.0 / 30.0 - 1e-6;
        let data = spots.iter().flatten().map(|&c| fv(c)).collect();
        f.ev("opc_beams", k as i64, data);
    }
}

/// The enemy is stone: to the waist, or all of it.
fn stone(f: &mut Fight, k: usize, how: i64) {
    let p = f.balls[1 - k].p;
    f.ev("opc_stone", k as i64, vec![iv(how), fv(p[0]), fv(p[1])]);
}

/// The end of a step: from under her chin the enemy is nudged into the front half of the ring.
pub(super) fn keep(f: &mut Fight, k: usize, s: &mut Hair, dt: f64) {
    let o = 1 - k;
    let x = (f.t - s.t0) / f.rules.beat;
    if !(NUDGED..OPEN).contains(&x) || f.brain.ophi[k].hand.is_some() || !free(f, o) {
        return;
    }
    let (a, b) = on_screen(f.balls[o].p);
    let to = from_screen(clamp(a, -WANTED.0, WANTED.0), clamp(b, WANTED.1, WANTED.2));
    let way = geom::sub(to, f.balls[o].p);
    let far = geom::norm(way);
    if far > 0.02 {
        // against its own feet too, if they carry it the other way
        let own = (-geom::dot(f.brain.ophi[k].foe_v, unit(way))).clamp(0.0, 2.0);
        shift(f, k, geom::scale(way, ((NUDGE + own) * dt / far).min(1.0)));
    }
}

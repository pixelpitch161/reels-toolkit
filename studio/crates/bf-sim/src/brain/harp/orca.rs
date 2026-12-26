//! ORCA-STRA, its low special, once, 16 beats: the ring is light ice, a fin cuts one circle round the seal and stops in
//! front of its nose, and the seal coughs up all its fish into a heap, which is gone in one bite. Then it points at the
//! enemy. The ice bulges under it, the orca comes up through it (BREACH) with the enemy on its nose, holds the seal's own
//! pose beside the seal, tosses the enemy, sinks, and its tail comes out last and slaps it into the ropes: that can end
//! the fight, and it is worth more the more fish were paid. The stands throw everything they have.
//!
//! The enemy fights on until the ice breaks (it stares, for a beat); so the seal, below 250 HP and standing still, takes
//! only part of a hit ([`guard`]). One that cannot be taken when the ice breaks is thrown by the water alone, and the
//! tail comes at once.
//!
//! Events: `hpd_start` (t0, the seal's spot x, y, fish), `hpd_hole` (x, y, t0 of the bulge, 1 if it has the enemy),
//! `hpd_breach` (x, y, 1 if it has the enemy), `hpd_tail` (from x, y, to x, y, when it is there), `hpd_end` (1 if it ran to
//! its end). Hits: `breach`, `tap`, `tail`.

use super::{
    D, EDGE, RALLY, U, ang, astray, between, clear, done, ease_out, free, fv, hit, inside, iv, put_down, smooth, stand,
    stares, take, to_rope,
};
use crate::ball::Slot;
use crate::brain::{pacing, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats: the fin stops and everybody stares; the fish come up; the fin is on its way (it stares
/// again); the bulge; the breach; the taps; the toss; the tail;
/// it is there; the wave; the end.
const STARES: (f64, f64) = (4.0, 5.0);
const COUGHS: (f64, f64) = (5.0, 7.0);
const POINTS: f64 = 8.6;
const BULGES: f64 = 9.0;
const BREACH: f64 = 10.0;
const TAPS: [f64; 2] = [11.0, 12.0];
const TOSS: f64 = 13.0;
const TAIL: f64 = 14.0;
const FLIES: f64 = 0.6;
const WAVE: f64 = 15.0;
const ENDS: f64 = 16.0;
/// Without the enemy: the tail, the end.
const TAIL_SOON: f64 = 11.0;
const ENDS_SOON: f64 = 13.0;
/// How far from the middle the hole can be, and the seal at the start (the fin goes round it); how far beside the hole it
/// stands.
const HOLE: f64 = 1.6;
const SPOT: f64 = 1.5;
const BESIDE: f64 = 2.2;
/// How high the enemy is carried and tossed (ring units), and on the bulge.
const NOSE: f64 = 4.4;
const TOSSED: f64 = 5.6;
const BULGE: f64 = 0.35;
/// Damage, of 100 HP: the breach, the water alone, a tap, the tail, and more for each fish paid.
const DMG_BREACH: f64 = 7.0;
const DMG_WATER: f64 = 4.0;
const DMG_TAP: f64 = 1.5;
const DMG_TAIL: f64 = 11.0;
const DMG_FISH: f64 = 0.5;
const KNOCK_TAIL: f64 = 1.0;
/// How much of a hit lands on the seal, until the ice breaks and after.
const BEFORE: f64 = 0.25;
const AFTER: f64 = 0.1;

/// The special under way.
#[derive(Clone, Debug)]
pub struct Orca {
    t0: f64,
    from: V2,
    spot: V2,
    /// The fish it pays.
    paid: i64,
    /// Where the ice breaks, where the seal stands beside it.
    hole: Option<(V2, V2)>,
    /// Where the enemy was when it was taken, and on which beat (`None`: it is on its own feet).
    has: Option<(V2, f64)>,
    breached: bool,
    taps: usize,
    /// The tail's flight: from, to.
    tail: Option<(V2, V2)>,
    landed: bool,
    waved: bool,
}

/// How much of a hit lands on the seal at `t`.
pub(super) fn guard(s: &Orca, t: f64, beat: f64) -> f64 {
    if (t - s.t0) / beat < BREACH { BEFORE } else { AFTER }
}

/// It begins on the beat `t0`.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Orca {
    let me = f.balls[k].p;
    let lim = SPOT.min(f.rules.a - radius(f, k) - EDGE);
    let spot = [super::clamp(me[0], -lim, lim), super::clamp(me[1], -lim, lim)];
    let paid = f.brain.harp[k].fish;
    f.ev("hpd_start", k as i64, vec![fv(t0), fv(spot[0]), fv(spot[1]), iv(paid)]);
    Orca {
        t0,
        from: me,
        spot,
        paid,
        hole: None,
        has: None,
        breached: false,
        taps: 0,
        tail: None,
        landed: false,
        waved: false,
    }
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Orca, torn: bool) -> Option<Orca> {
    let o = 1 - k;
    let x = (f.t - s.t0) / f.rules.beat + 1e-9;
    if torn {
        return over(f, k, &s, false);
    }
    place(f, k, &s, x);
    fish(f, k, &mut s, x);
    if (STARES.0..STARES.1).contains(&x) || (POINTS..BREACH).contains(&x) && s.has.is_none() {
        stares(f, o);
    }
    if s.hole.is_none() && x >= BULGES {
        bulge(f, k, &mut s, x);
    }
    if s.has.is_none() && !s.breached && x >= BULGES && free(f, o) {
        s.has = Some((f.balls[o].p, x));
    }
    if s.has.is_some() && !s.landed {
        carry(f, k, &s, x);
    }
    if !s.breached && x >= BREACH {
        breach(f, k, &mut s);
    }
    let end = if s.has.is_some() {
        while s.taps < TAPS.len() && x >= TAPS[s.taps] {
            s.taps += 1;
            let at = f.balls[o].p;
            hit(f, k, DMG_TAP, "tap", at, false);
        }
        if s.tail.is_none() && x >= TAIL {
            tail(f, k, &mut s, x);
        }
        if s.tail.is_some() && !s.landed && x >= TAIL + FLIES {
            s.landed = true;
            // back off the ropes, toward the middle
            let way = astray(f, geom::scale(unit(f.balls[o].p), -1.0), 0.5);
            put_down(f, k, way, KNOCK_TAIL);
        }
        ENDS
    } else {
        if s.breached && s.tail.is_none() && x >= TAIL_SOON {
            tail(f, k, &mut s, x);
        }
        if s.breached { ENDS_SOON } else { ENDS }
    };
    if x >= end {
        return over(f, k, &s, true);
    }
    Some(s)
}

/// Where the seal is: where the fin goes round it, then beside the hole.
fn place(f: &mut Fight, k: usize, s: &Orca, x: f64) {
    let p = match s.hole {
        Some((_, beside)) => between(s.spot, beside, smooth((x - BULGES - 0.2) / 0.8)),
        None => between(s.from, s.spot, smooth(x)),
    };
    stand(f, k, p);
    if (TAPS[0] - 0.5..TOSS).contains(&x) && s.has.is_some() {
        // the same pose, side by side, to the camera
        f.brain.harp[k].look = Some(ang(D));
    } else {
        f.brain.harp[k].look = None;
    }
}

/// Its belly: empty by beat 7, and four fish on beat 15.
fn fish(f: &mut Fight, k: usize, s: &mut Orca, x: f64) {
    let st = &mut f.brain.harp[k];
    st.meals.clear();
    if s.waved {
        return;
    }
    let ends = if s.breached && s.has.is_none() {
        ENDS_SOON - 1.0
    } else {
        WAVE
    };
    if x >= ends {
        s.waved = true;
        let (t0, beat, t) = (s.t0, f.rules.beat, f.t);
        st.fish = RALLY;
        f.ev(
            "hp_fish",
            k as i64,
            vec![fv(t), fv(t0 + (ends + 0.5) * beat), iv(RALLY)],
        );
        return;
    }
    let u = super::clamp((x - COUGHS.0) / (COUGHS.1 - COUGHS.0), 0.0, 1.0);
    st.fish = s.paid - (u * s.paid as f64).floor() as i64;
}

/// The ice bulges under the enemy.
fn bulge(f: &mut Fight, k: usize, s: &mut Orca, x: f64) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let hole = inside(f, foe, (f.rules.a - HOLE).max(radius(f, o)));
    // the seal beside it on the screen, on the side it is on already if there is room
    let r = radius(f, k) + EDGE;
    let me = f.balls[k].p;
    let spot = |side: f64| inside(f, geom::add(hole, geom::scale(U, side * BESIDE)), r);
    let cost = |side: f64| {
        let q = spot(side);
        super::dist(q, me) + 4.0 * (BESIDE - 0.4 - super::dist(q, hole)).max(0.0)
    };
    let beside = if cost(1.0) < cost(-1.0) { spot(1.0) } else { spot(-1.0) };
    s.hole = Some((hole, beside));
    let has = free(f, o);
    if has {
        s.has = Some((foe, x));
    }
    let t0 = s.t0 + BULGES * f.rules.beat;
    f.ev(
        "hpd_hole",
        k as i64,
        vec![fv(hole[0]), fv(hole[1]), fv(t0), iv(i64::from(has))],
    );
}

/// The enemy over the hole: on the bulge, on the orca's nose, tossed, off its tail.
fn carry(f: &mut Fight, k: usize, s: &Orca, x: f64) {
    let (Some((hole, _)), Some((from, x_in))) = (s.hole, s.has) else {
        return;
    };
    let (p, foe, z) = if let Some((a, b)) = s.tail {
        let u = super::clamp((x - TAIL) / FLIES, 0.0, 1.0);
        (between(a, b, ease_out(0.7 * u) / ease_out(0.7)), 9, 0.6 * (1.0 - u))
    } else if x < BREACH {
        let u = smooth((x - x_in) / 0.4);
        (between(from, hole, u), 7, BULGE * smooth(x - BULGES))
    } else if x < TOSS {
        (hole, 8, NOSE * ease_out((x - BREACH) / 0.35))
    } else {
        // up, and down onto the tail
        let u = x - TOSS;
        let z = NOSE + 4.0 * (TOSSED - NOSE) * u * (1.0 - u) - (NOSE - 0.6) * u * u * u;
        (hole, 9, z)
    };
    take(f, k, p);
    let st = &mut f.brain.harp[k];
    st.foe = foe;
    st.foe_z = z;
}

fn breach(f: &mut Fight, k: usize, s: &mut Orca) {
    let o = 1 - k;
    s.breached = true;
    let Some((hole, _)) = s.hole else {
        return;
    };
    f.ev(
        "hpd_breach",
        k as i64,
        vec![fv(hole[0]), fv(hole[1]), iv(i64::from(s.has.is_some()))],
    );
    clear(f, k);
    if s.has.is_some() {
        hit(f, k, DMG_BREACH, "breach", hole, false);
    } else {
        let foe = f.balls[o].p;
        if hit(f, k, DMG_WATER, "breach", foe, false) {
            let way = geom::sub(foe, f.balls[k].p);
            f.knock(o, way, 1.5);
        }
    }
}

/// The tail comes out last.
fn tail(f: &mut Fight, k: usize, s: &mut Orca, x: f64) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    // away from the seal, and across the screen if it can
    let away = unit(geom::sub(foe, f.balls[k].p));
    let side = if geom::dot(away, U) >= 0.0 { 1.0 } else { -1.0 };
    let way = astray(f, geom::scale(U, side), 0.5);
    let to = geom::add(foe, geom::scale(way, to_rope(f, foe, way, radius(f, o))));
    s.tail = Some((foe, to));
    let when = s.t0 + (x + FLIES) * f.rules.beat;
    let data = vec![fv(foe[0]), fv(foe[1]), fv(to[0]), fv(to[1]), fv(when)];
    f.ev("hpd_tail", k as i64, data);
    let dmg = DMG_TAIL + DMG_FISH * s.paid as f64;
    let landed = hit(f, k, dmg, "tail", foe, true);
    if s.has.is_none() && landed {
        pacing::flung(f, o);
        f.knock(o, way, 2.4);
        f.brain.harp[k].t_flung = Some(f.t);
    }
}

fn over(f: &mut Fight, k: usize, s: &Orca, whole: bool) -> Option<Orca> {
    done(f, k, s.t0, Slot::Low, 0.0);
    f.ev("hpd_end", k as i64, vec![iv(i64::from(whole))]);
    None
}

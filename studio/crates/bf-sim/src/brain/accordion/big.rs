//! Its low special, THE BIG SQUEEZE (in FULL BELLOWS' place), twelve beats, once: all its air runs out, and it lies
//! there, flat, for three beats ([`FLAT`]). Then two hands come over the two edges of the video ([`HANDS`]), two
//! boards as tall as the phone slide in, and **the video itself is the bellows**: shut to three fifths, open, shut to
//! two fifths, open ([`SQUEEZES`]), and SHUT ([`SHUT`]), a strip as wide as a thumb with the Accordion as its clasp.
//! It rocks, left, right ([`ROCKS`]). Click ([`CLICK`]). It bursts open ([`BURST`]), and he flies out folded, into
//! the ropes.
//!
//! The picture closes; here nobody is held until it is SHUT, so the enemy walks and hits as he likes. While it
//! squeezes the Accordion takes [`GUARD`] of any damage, and shut in, nothing. Only the burst and the rope can take
//! the last of his health.
//!
//! Events: `accd_start` (when, a beat); `accd_flat` (x, y); `accd_hands`; `accd_squeeze` (which, x, y); `accd_open`
//! (which); `accd_shut`; `accd_rock` (which); `accd_click`; `accd_burst` (x, y, way x, y). Hits: `squeeze`, `burst`,
//! `rope_slam`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    D2, DMG_ROPE, Fold, Is, NEAR, U2, V2, after, angle, at, blow, carry_me, curve, dirv, fly, free, fv, gripped, hand,
    iv, lerp, natural, on_beat, reach, release, seen_at, set_down, smooth, soft_blow, sway, take, to_rope,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start.
pub const FLAT: f64 = 1.0;
pub const HANDS: f64 = 3.0;
pub const SQUEEZES: [f64; 2] = [4.0, 6.0];
pub const OPENS: [f64; 2] = [5.0, 7.0];
pub const SHUT: f64 = 8.0;
pub const ROCKS: [f64; 2] = [9.0, 9.5];
pub const CLICK: f64 = 10.25;
pub const BURST: f64 = 11.0;
const DONE: f64 = 12.0;
/// The share of any damage it takes while it squeezes.
const GUARD: f64 = 0.25;
/// Where it is as the clasp, and where he is shut in: toward us from the middle.
const CLASP: f64 = 0.2;

const DMG: [f64; 2] = [2.4, 3.2];
const DMG_SHUT: f64 = 3.8;
const DMG_BURST: f64 = 5.6;

/// THE BIG SQUEEZE under way.
#[derive(Clone, Copy, Debug)]
pub struct Big {
    pub(super) t0: f64,
    from: V2,
    foe: V2,
    flat: bool,
    hands: bool,
    squeezes: usize,
    opens: usize,
    shut: bool,
    /// He is shut in.
    has: bool,
    rocks: usize,
    click: bool,
}

/// The share of any damage ACCORDION `k` takes now, on top of its usual one.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    let Some(c) = &f.brain.accordion[k].big else {
        return 1.0;
    };
    let b = (f.t - c.t0) / f.rules.beat;
    if (SHUT..BURST).contains(&b) { 0.0 } else { GUARD }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let from = f.balls[k].p;
    f.brain.accordion[k].big = Some(Big {
        t0: t,
        from,
        foe: [0.0; 2],
        flat: false,
        hands: false,
        squeezes: 0,
        opens: 0,
        shut: false,
        has: false,
        rocks: 0,
        click: false,
    });
    carry_me(f, k, from);
    f.ev("accd_start", k as i64, vec![fv(t), fv(beat)]);
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut c) = f.brain.accordion[k].big else {
        return;
    };
    let none = Vec::<Value>::new;
    let b = (t - c.t0) / beat;
    if gripped(f, k) && b < HANDS {
        // (somebody has picked it up as it lies there: it goes on, wherever it is)
        f.brain.accordion[k].me = None;
        c.from = f.balls[k].p;
    }
    let lim = f.rules.a - radius(f, o);
    // it lies where it fell, and creeps to the middle while nobody looks at it
    let mid = seen_at(0.0, CLASP);
    let u = smooth((b - 4.0) / 4.0);
    let me = lerp(c.from, mid, u);
    carry_me(f, k, me);
    let sag = if b < BURST {
        // out goes the air: quickly, and then a last little bit
        (0.8 * smooth(b / 1.1) + 0.2 * smooth((b - 1.1) / 1.4)) * (1.0 - smooth((b - SHUT + 0.4) / 0.4))
    } else {
        0.0
    };
    f.brain.accordion[k].sag = sag;
    if b < HANDS {
        // its arms fall down on either side of it
        super::face(f, k, D2, 4.0);
        reach(f, k, 0.25, 1.5 * smooth(b / 1.0).max(0.65), 0.0, 7.0);
    } else {
        // and creep out, over the edges
        let v = smooth((b - HANDS + 0.5) / 0.6);
        let nat = natural(f, k);
        for i in 0..2 {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let far = at(seen_at(side * 5.6, 0.4), 0.6);
            let h = super::mix_at(nat[i].at, far, v);
            hand(f, k, i, h, nat[i].a * (1.0 - v));
        }
    }
    if !c.flat && b + 1e-9 >= FLAT {
        c.flat = true;
        f.ev("accd_flat", k as i64, vec![fv(me[0]), fv(me[1])]);
    }
    if !c.hands && b + 1e-9 >= HANDS {
        c.hands = true;
        f.ev("accd_hands", k as i64, none());
    }
    if c.squeezes < SQUEEZES.len() && b + 1e-9 >= SQUEEZES[c.squeezes] + 0.6 {
        let i = c.squeezes;
        c.squeezes += 1;
        let p = f.balls[o].p;
        let dmg = DMG[i] * sway(f, k);
        soft_blow(f, k, p, dmg, "squeeze");
        f.ev("accd_squeeze", k as i64, vec![iv(i as i64), fv(p[0]), fv(p[1])]);
    }
    if c.opens < OPENS.len() && b + 1e-9 >= OPENS[c.opens] {
        f.ev("accd_open", k as i64, vec![iv(c.opens as i64)]);
        c.opens += 1;
    }
    if b + 1e-9 >= SHUT && b < BURST {
        if !c.has && free(f, o) {
            c.has = true;
            c.foe = f.balls[o].p;
        }
        if c.has {
            if gripped(f, o) {
                c.has = false;
                f.brain.accordion[k].foe = None;
                f.balls[o].carried = false;
            } else {
                let p = lerp(c.foe, mid, smooth((b - SHUT) / 0.45));
                take(f, k, p);
                let s = &mut f.brain.accordion[k];
                s.is = Is::Shut;
                s.foe_z = 0.0;
            }
        }
        // rocking, left and right
        let rock = if b > ROCKS[0] - 0.1 {
            0.3 * dmath::sin(PI * (b - ROCKS[0] + 0.1) / 0.55) * smooth((CLICK - b) / 0.2)
        } else {
            0.0
        };
        let s = &mut f.brain.accordion[k];
        s.me_z = 0.0;
        let p = geom::add(me, geom::scale(U2, 0.35 * rock));
        carry_me(f, k, p);
        if !c.shut && b + 1e-9 >= SHUT + 0.45 {
            c.shut = true;
            let p = f.balls[o].p;
            let dmg = DMG_SHUT * sway(f, k);
            soft_blow(f, k, p, dmg, "squeeze");
            f.ev("accd_shut", k as i64, none());
        }
        if c.rocks < ROCKS.len() && b + 1e-9 >= ROCKS[c.rocks] {
            f.ev("accd_rock", k as i64, vec![iv(c.rocks as i64)]);
            c.rocks += 1;
        }
        if !c.click && b + 1e-9 >= CLICK {
            c.click = true;
            f.ev("accd_click", k as i64, none());
        }
    }
    if b + 1e-9 < BURST {
        f.brain.accordion[k].big = Some(c);
        return;
    }
    // open: he flies out of it, folded
    let p = f.balls[o].p;
    let side = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let way = angle(geom::add(
        geom::scale(U2, side),
        geom::scale(D2, f.rng.uniform(-0.6, 0.35)),
    ));
    let e = dirv(way);
    f.ev("accd_burst", k as i64, vec![fv(p[0]), fv(p[1]), fv(e[0]), fv(e[1])]);
    f.brain.accordion[k].big = None;
    f.brain.accordion[k].sag = 0.0;
    let me = f.balls[k].p;
    carry_me(f, k, geom::sub(me, geom::scale(e, NEAR)));
    set_down(f, k);
    after(f, k, 1.0);
    f.brain.accordion[k].t_free = c.t0 + (DONE + 0.5) * beat;
    let s = &mut f.brain.accordion[k];
    s.fold = Fold::Folded;
    s.t_fold = t;
    // its hands are back at once
    let nat = natural(f, k);
    f.brain.accordion[k].hands = nat;
    if c.has {
        let p = super::inside(p, lim);
        let room = to_rope(p, e, lim);
        let (pts, ropes) = curve(p, way, room + 1.4, lim);
        fly(
            f,
            k,
            pts,
            ropes,
            t + 1.2 * beat,
            2.6,
            1.2 * DMG_ROPE,
            Fold::Folded,
            false,
        );
    } else {
        super::set_fold(f, k, Fold::Folded);
        release(f, k, e, 0.0);
    }
    blow(f, k, p, DMG_BURST, "burst");
}

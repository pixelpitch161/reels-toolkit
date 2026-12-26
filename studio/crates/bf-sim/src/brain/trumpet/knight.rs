//! Its level 2 special, KNIGHTY KNIGHT: a cushion slides under the enemy, which sinks in (it is slow, and fights on). A sword
//! far too long: *ting*, the left side (2), *ting*, the right side (3). Then it goes up, and it is too heavy: the herald reels
//! after the enemy underneath it (to 5). A beat of nothing. BONK, with the flat of the blade (6): the enemy is a pancake, and
//! what pops up again ([`UP`]) wears a knight's helmet. From the second time on there is one polite ting more (5), and the BONK
//! comes a beat later.
//!
//! Events: `tpa_start` (when, when the BONK is due, how many tings); `tpa_cushion` (x, y, 1 if the enemy sits on it; 60 a
//! second); `tpa_ting` (which, x, y, which side, 1 if it touched); `tpa_heave` (when it goes up, until when it reels);
//! `tpa_bonk` (x, y, 1 if it hit); `tpa_up` (x, y); `tpa_end`. Hits: `ting`, `bonk`.

use super::{
    Honour, Mode, V2, Want, bv, clamp, far, free, fv, gripped, honour, inside, iv, on_beat, release, slow, soft_blow,
    sway, take,
};
use crate::brain::blocks::{self, View};
use crate::brain::{perp, unit};
use crate::fight::{Fight, radius};
use crate::geom;
use bf_core::dmath;

/// How far the sword reaches from the herald's middle, and how near its hand it begins to hit.
pub const SWORD: f64 = 4.1;
/// Beats: the two tings, how long it reels, the BONK (a beat later when there is a third ting), how long the enemy is flat,
/// and the end.
pub const TINGS: [f64; 3] = [2.0, 3.0, 5.0];
pub const REELS: f64 = 5.0;
pub const BONK: f64 = 6.0;
pub const UP: f64 = 1.0;
const END: f64 = 1.7;
/// Beats before the BONK at which its place is decided.
const LOCK: f64 = 0.35;
/// How fast the cushion slides (ring units a second), and what it leaves of the enemy's speed.
const SLIDES: f64 = 6.5;
const SOFT: f64 = 0.34;
/// Beats it waits at most when something has hold of the herald.
const WAITS: f64 = 8.0;
/// How far beside the blade's middle it still hits.
const WIDE: f64 = 0.95;

const DMG_TING: f64 = 1.3;
const DMG_BONK: f64 = 8.5;

/// A KNIGHTY KNIGHT under way.
#[derive(Clone, Copy, Debug)]
pub struct Knight {
    pub(super) t0: f64,
    cushion: V2,
    sits: bool,
    tings: usize,
    /// How many tings there will be, and when the BONK is due (beats).
    all: usize,
    bonk: f64,
    heaved: bool,
    /// Where the blade will come down; whether it has; until when the enemy is flat.
    lock: Option<V2>,
    pub(super) flat: Option<(V2, f64)>,
    force: f64,
    t_at: f64,
    /// Beats it has waited.
    waits: f64,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t = on_beat(f, k);
    let force = sway(f, k);
    let me = f.balls[k].p;
    let s = &mut f.brain.trumpet[k];
    s.knights += 1;
    let all = if s.knights > 1 { 3 } else { 2 };
    let bonk = if all > 2 { BONK + 1.0 } else { BONK };
    s.knight = Some(Knight {
        t0: t,
        cushion: me,
        sits: false,
        tings: 0,
        all,
        bonk,
        heaved: false,
        lock: None,
        flat: None,
        force,
        t_at: 0.0,
        waits: 0.0,
    });
    let beat = f.rules.beat;
    f.ev("tpa_start", k as i64, vec![fv(t), fv(t + bonk * beat), iv(all as i64)]);
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let p = f.balls[1 - k].p;
    release(f, k, geom::scale(p, -1.0), 0.0);
    let s = &mut f.brain.trumpet[k];
    s.knight = None;
    s.does = 0;
    s.mode = Mode::Bow { t1: t + beat };
    s.t_free = t + 1.0 * beat;
    f.ev("tpa_end", k as i64, vec![]);
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let Some(mut h) = f.brain.trumpet[k].knight else {
        return;
    };
    let b = (t - h.t0) / beat;
    if h.flat.is_none() && super::lost(f, k) && !super::hugged(f, k) {
        // something has hold of it: the ceremony waits, but not for ever
        h.t0 += dt;
        h.waits += dt / beat;
        if h.waits > WAITS {
            end(f, k);
        } else {
            f.brain.trumpet[k].knight = Some(h);
        }
        return;
    }
    if h.waits.fract() > 1e-9 && h.flat.is_none() {
        // and goes on where it was, on the beat
        let on = h.waits.ceil();
        h.t0 += (on - h.waits) * beat;
        h.waits = on;
        h.lock = None;
        f.brain.trumpet[k].knight = Some(h);
        return;
    }
    if h.flat.is_some() && gripped(f, o) {
        end(f, k);
        return;
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let r = radius(f, o);
    if let Some((p, up)) = h.flat {
        // flat, until it pops up again
        if t < up {
            take(f, k, p);
            f.brain.trumpet[k].does = 5;
        } else if f.brain.trumpet[k].foe.is_some() {
            let away = geom::sub(p, me);
            release(f, k, away, 0.0);
            honour(f, k, Honour::Helmet);
            slow(f, k, 1.2 * beat, 0.45);
            f.ev("tpa_up", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        if t >= up + (END - UP) * beat {
            end(f, k);
            return;
        }
        f.brain.trumpet[k].knight = Some(h);
        return;
    }
    // the cushion slides after the enemy, and then goes where it goes
    let gap = geom::sub(foe, h.cushion);
    let (d, go) = (
        geom::norm(gap),
        SLIDES * dt * if h.sits { 3.0 } else { clamp(b / 0.3, 0.2, 1.0) },
    );
    h.cushion = if d <= go {
        foe
    } else {
        geom::add(h.cushion, geom::scale(gap, go / d))
    };
    if d < 0.35 && !f.balls[o].air {
        h.sits = true;
    }
    if h.sits && !gripped(f, o) {
        slow(f, k, 3.0 * dt, SOFT);
    }
    if t >= h.t_at {
        h.t_at = t + 1.0 / 60.0 - 1e-9;
        f.ev(
            "tpa_cushion",
            k as i64,
            vec![fv(h.cushion[0]), fv(h.cushion[1]), bv(h.sits)],
        );
    }
    if h.tings < h.all && b + 1e-9 >= TINGS[h.tings] {
        let i = h.tings;
        h.tings += 1;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let near = far(me, foe) <= SWORD + r;
        let dmg = DMG_TING * h.force;
        let hit = near && soft_blow(f, k, foe, dmg, "ting");
        f.ev(
            "tpa_ting",
            k as i64,
            vec![iv(i as i64), fv(foe[0]), fv(foe[1]), fv(side), bv(hit)],
        );
    }
    if !h.heaved && b >= TINGS[1] + 0.35 {
        h.heaved = true;
        f.ev("tpa_heave", k as i64, vec![fv(t), fv(h.t0 + (h.bonk - 1.0) * beat)]);
    }
    let t1 = h.t0 + h.bonk * beat;
    if h.lock.is_none() && t >= t1 - LOCK * beat {
        let there = geom::add(foe, crate::brain::lead(f, me, o, LOCK * beat));
        h.lock = Some(inside(there, f.rules.a - r));
    }
    if t + 1e-9 >= t1 {
        let to = h.lock.unwrap_or(foe);
        let u = unit(geom::sub(to, me));
        let rel = geom::sub(foe, me);
        let along = geom::dot(rel, u);
        let side = geom::dot(rel, perp(u)).abs();
        let on = along > 0.0 && along < SWORD + 0.7 * r && side < WIDE;
        super::unhug(f, k);
        let hit = on && f.damage(k, o, DMG_BONK * h.force * super::TUNE, "bonk", foe, 0);
        let at = if hit { foe } else { to };
        f.ev("tpa_bonk", k as i64, vec![fv(at[0]), fv(at[1]), bv(hit)]);
        if hit && free(f, o) {
            take(f, k, foe);
            f.balls[o].boost = 0.0;
            f.brain.trumpet[k].does = 5;
        }
        // (one that something else has hold of, or that got out of the way, is not flat; the herald ends all the same)
        h.flat = Some((at, t1 + UP * beat));
        if !f.brain.trumpet[k].foe.is_some() {
            h.flat = Some((at, t));
            if hit {
                honour(f, k, Honour::Helmet);
            }
        }
    }
    f.brain.trumpet[k].knight = Some(h);
}

/// How it walks: up to the enemy with its sword, and then after it underneath it, reeling.
pub(super) fn want(f: &Fight, k: usize, v: &View) -> Option<Want> {
    let h = f.brain.trumpet[k].knight?;
    let b = (f.t - h.t0) / v.beat;
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    Some(if h.flat.is_some() || b > h.bonk - 0.5 {
        still
    } else if b < TINGS[1] {
        let w = blocks::keep(v, 2.5, 0.35);
        Want {
            pace: w.pace.min(1.3),
            ..w
        }
    } else {
        // this way and that, a beat each
        let side = dmath::sin(bf_core::dmath::PI * (b - 0.25));
        let w = blocks::keep(v, 2.3, 0.0);
        Want {
            dir: unit(geom::add(geom::scale(w.dir, 0.8), geom::scale(perp(v.u), 1.2 * side))),
            pace: 0.75,
            turn: 540.0,
            accel: 9.0,
            ropes: true,
        }
    })
}

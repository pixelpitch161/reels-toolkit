//! CIMBASSO's level 2 special, MIND THE GLASS: two workmen in white carry a big pane of glass across the ring,
//! exactly where they should not, behind the enemy. They stop. They look at the cimbasso. It charges, and the enemy
//! goes through the glass. Two more come with a bigger pane, behind the cimbasso this time: it presses the enemy
//! into the ropes, sees them, steps aside, and the ropes throw the enemy back through that one. Then one man with a
//! tiny pane. He trips.
//!
//! The run is along one of the ropes ([`Glass::w`], away from the camera when that fits), so the pane faces the
//! camera at a slant and the enemy meets the ropes square. The men follow the enemy with small steps
//! ([`SHUFFLE`]) until the crash, and an enemy that backs into their glass is stopped by it. The enemy is free until the
//! cimbasso reaches it ([`HIT`]); from then to [`FREE`] the engine carries it (`Ball::held`). Anything else that takes
//! hold of either of them breaks it off.
//!
//! Events: `cg_start` (the run's way x, y, where the first pane waits: along, across); `cg_dash`; `cg_hit` (x, y);
//! `cg_crash` (1 or 2, x, y where the glass broke, the pane's middle across, 1 if it hurt); `cg_rope` (x, y);
//! `cg_twang`; `cg_tink`; `cg_break`; `cg_end`. The pane's place while the men follow the enemy: `cg_pane` (along,
//! across), a few times a beat. Hits: `ram`, `glass`, `press`.

use super::super::blocks::View;
use super::{across, busy, carry, dash, driven, ease, fv, iv, land, open_side, release, swing, take, taken_hold, ud};
use crate::brain::clamp;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 1.
pub const NAME: &str = "MIND THE GLASS";
/// Beats: the men stand; the cimbasso goes; it meets the enemy; the glass breaks; the ropes; the second pair stands;
/// it steps aside; the second glass breaks; the enemy is let go; the little pane falls; the end.
pub const STAND: f64 = 2.0;
pub const DASH: f64 = 3.0;
pub const HIT: f64 = 3.6;
pub const CRASH: f64 = 4.0;
pub const ROPE: f64 = 4.5;
pub const AGAIN: f64 = 6.0;
pub const ASIDE: f64 = 6.3;
pub const TWANG: f64 = 6.7;
pub const CRASH2: f64 = 7.0;
pub const FREE: f64 = 7.6;
pub const TINK: f64 = 8.5;
pub const END: f64 = 9.0;
/// Half the width of the first pane and of the second.
pub const PANE: f64 = 1.55;
pub const PANE2: f64 = 1.95;
/// How far behind the enemy the men hold the pane, and how fast they shuffle after it.
const BEHIND: f64 = 1.5;
const SHUFFLE: f64 = 3.2;
/// How far from the enemy's centre the cimbasso's is when it pushes it, and where it waits for its run.
const PUSH: f64 = 1.24;
const RUN_UP: f64 = 2.3;
/// Damage: the push, a pane, the press into the ropes; the last knock.
const DMG_RAM: f64 = 4.5;
const DMG_GLASS: f64 = 12.5;
const DMG_PRESS: f64 = 2.5;
const KNOCK_OUT: f64 = 0.7;

/// A MIND THE GLASS under way.
#[derive(Clone, Debug)]
pub struct Glass {
    t0: f64,
    /// The run's way and across it.
    w: V2,
    s: V2,
    /// The pane's middle: along the way, across it.
    pane: V2,
    /// Which of its moments are past.
    at: usize,
    /// Where the cimbasso left from; from the hit on, how far from the enemy it was then.
    from: V2,
    /// Where it met the enemy (along, across).
    foe: V2,
    /// When the pane was last told.
    told: f64,
}

/// Where the first pane is, given the enemy (along, across) and the ropes' limit for its centre.
fn behind(q: V2, lim: f64) -> V2 {
    [
        clamp(q[0] + BEHIND, -1.2, lim - 0.95),
        clamp(q[1], -(lim - 1.25), lim - 1.25),
    ]
}

/// The way of the run: along a rope, with room behind the enemy for the pane and the ropes, the cimbasso on the other
/// side of it if it can be, and away from the camera rather than toward it.
fn way(me: V2, foe: V2, lim: f64) -> V2 {
    let mut best = (f64::INFINITY, [-1.0, 0.0]);
    for w in [[-1.0, 0.0], [0.0, -1.0], [1.0, 0.0], [0.0, 1.0]] {
        let room = lim - geom::dot(foe, w);
        let before = geom::dot(geom::sub(foe, me), w);
        let cost = 3.0 * (2.6 - room).max(0.0) - 0.5 * before + if ud(w)[1] > 0.0 { 1.3 } else { 0.0 };
        if cost < best.0 {
            best = (cost, w);
        }
    }
    best.1
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    super::fold(f, k);
    let o = 1 - k;
    let lim = f.rules.a - radius(f, o);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let w = way(me, foe, lim);
    let s = across(w);
    let q = [geom::dot(foe, w), geom::dot(foe, s)];
    let pane = behind(q, lim);
    let t = f.t;
    f.brain.cimbasso[k].glass = Some(Glass {
        t0: t,
        w,
        s,
        pane,
        at: 0,
        from: me,
        foe: q,
        told: t,
    });
    f.ev("cg_start", k as i64, vec![fv(w[0]), fv(w[1]), fv(pane[0]), fv(pane[1])]);
}

/// Where the cimbasso wants to stand before its run: on the enemy's other side from the pane.
pub fn stand(f: &Fight, k: usize, v: &View) -> Option<V2> {
    let g = f.brain.cimbasso[k].glass.as_ref()?;
    let to = geom::sub(v.foe, geom::scale(g.w, RUN_UP));
    Some([clamp(to[0], -v.lim, v.lim), clamp(to[1], -v.lim, v.lim)])
}

/// The special's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut g) = f.brain.cimbasso[k].glass.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - g.t0) / beat + 1e-9;
    let lim = f.rules.a - radius(f, o);
    let place = |q: V2| geom::add(geom::scale(g.w, q[0]), geom::scale(g.s, q[1]));
    let (w, s) = (g.w, g.s);
    let ours = b >= DASH && g.at >= 1;
    if f.winner.is_some() || taken_hold(f, k) || (g.at >= 2 && g.at < 9 && driven(f, o)) {
        if g.at >= 2 && g.at < 9 {
            release(f, o, geom::scale(w, -1.0));
        }
        if ours {
            land(f, k, w);
        }
        f.ev("cg_break", k as i64, vec![]);
        return;
    }
    let p = f.balls[o].p;
    let q = [geom::dot(p, w), geom::dot(p, s)];
    if g.at < 2 {
        // the men follow the enemy; it cannot back through their glass
        let to = behind(q, lim);
        let step = SHUFFLE * dt;
        for (at, to) in g.pane.iter_mut().zip(to) {
            *at += clamp(to - *at, -step, step);
        }
        let r = radius(f, o);
        let blocked = q[0] > g.pane[0] - r && q[0] < g.pane[0] + r && (q[1] - g.pane[1]).abs() < PANE + 0.5 * r;
        if b > 1.0 && blocked && super::free(f, o) {
            f.balls[o].p = place([g.pane[0] - r, q[1]]);
        }
        if t - g.told > 0.12 * beat {
            g.told = t;
            f.ev("cg_pane", k as i64, vec![fv(g.pane[0]), fv(g.pane[1])]);
        }
    }
    if g.at == 0 && b >= DASH {
        g.at = 1;
        g.from = f.balls[k].p;
        f.ev("cg_dash", k as i64, vec![]);
    }
    if g.at == 1 {
        // it goes round to the enemy's other side and into it (from beside it if that side is out over the ropes)
        let x = clamp((b - DASH) / (HIT - DASH), 0.0, 1.0);
        let c = f.balls[o].p;
        let to = open_side(g.from, c, geom::scale(w, -1.0), PUSH, f.rules.a - radius(f, k));
        dash(f, k, swing(g.from, c, to, PUSH, x * x));
        if b >= HIT {
            if driven(f, o) || f.balls[o].held {
                // it is on a move of its own: the men wait for it
                if b > HIT + 4.0 {
                    land(f, k, w);
                    f.ev("cg_break", k as i64, vec![]);
                    return;
                }
                // (the rest of the special runs that much later)
                g.t0 = t - (HIT - 0.02) * beat;
                f.brain.cimbasso[k].glass = Some(g);
                return;
            }
            g.at = 2;
            g.foe = q;
            g.from = geom::sub(f.balls[k].p, c);
            // the glass is always beyond it
            g.pane[0] = g.pane[0].max(q[0] + 0.75).min(lim - 0.6);
            take(f, o);
            f.ev("cg_hit", k as i64, vec![fv(p[0]), fv(p[1])]);
            f.ev("cg_pane", k as i64, vec![fv(g.pane[0]), fv(g.pane[1])]);
            f.damage(k, o, DMG_RAM, "ram", p, 0);
        }
    }
    // the second pane waits in the open, behind the cimbasso
    let pane2 = [
        lim - PUSH - 1.35,
        clamp(g.pane[1], -(lim - 1.7).max(0.1), (lim - 1.7).max(0.1)),
    ];
    if g.at >= 2 && g.at < 9 {
        // the enemy's road: through the glass, to the ropes, back through the second pane, out on the other side
        let far = -(lim - 0.9);
        let q = if b < CRASH {
            super::mix(g.foe, g.pane, (b - HIT) / (CRASH - HIT))
        } else if b < ROPE {
            let end = [lim, super::mix(g.pane, pane2, 0.6)[1]];
            super::mix(g.pane, end, (b - CRASH) / (ROPE - CRASH))
        } else if b < TWANG {
            [lim, super::mix(g.pane, pane2, 0.6)[1]]
        } else if b < CRASH2 {
            super::mix(
                [lim, super::mix(g.pane, pane2, 0.6)[1]],
                pane2,
                (b - TWANG) / (CRASH2 - TWANG),
            )
        } else {
            super::mix(
                pane2,
                [far, pane2[1]],
                ease(0.5 + 0.5 * (b - CRASH2) / (FREE - CRASH2)) * 2.0 - 1.0,
            )
        };
        carry(f, o, place(q));
        // the cimbasso gets behind it, pushes it all the way to the ropes, leans on it, then rolls aside
        let me = if b < CRASH {
            let c = place(q);
            let x = ease((b - HIT) / (CRASH - HIT));
            swing(geom::add(c, g.from), c, geom::scale(w, -1.0), PUSH, x)
        } else if b < ASIDE {
            place([q[0] - PUSH, q[1]])
        } else {
            let x = ease((b - ASIDE) / (TWANG - ASIDE));
            let side = if pane2[1] > 0.0 { -1.0 } else { 1.0 };
            place([
                lim - PUSH + 0.55 * x,
                q[1].clamp(-lim, lim) * (1.0 - x) + x * side * (lim - 0.3),
            ])
        };
        if g.at < 8 {
            dash(f, k, me);
        }
    }
    let p = f.balls[o].p;
    if g.at == 2 && b >= CRASH {
        g.at = 3;
        let at = place(g.pane);
        let hurt = f.damage(k, o, DMG_GLASS, "glass", at, 0);
        let data = vec![iv(1), fv(at[0]), fv(at[1]), fv(g.pane[1]), iv(i64::from(hurt))];
        f.ev("cg_crash", k as i64, data);
    }
    if g.at == 3 && b >= ROPE {
        g.at = 4;
        f.ev("cg_rope", k as i64, vec![fv(p[0]), fv(p[1])]);
        f.damage(k, o, DMG_PRESS, "press", p, 0);
        f.ev("cg_pane", k as i64, vec![fv(pane2[0]), fv(pane2[1])]);
    }
    if g.at == 4 && b >= AGAIN {
        g.at = 5;
        f.damage(k, o, DMG_PRESS, "press", p, 0);
    }
    if g.at == 5 && b >= TWANG {
        g.at = 6;
        f.ev("cg_twang", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if g.at == 6 && b >= CRASH2 {
        g.at = 8;
        land(f, k, geom::scale(w, -1.0));
        let at = place(pane2);
        let hurt = f.damage(k, o, DMG_GLASS, "glass", at, 0);
        let data = vec![iv(2), fv(at[0]), fv(at[1]), fv(pane2[1]), iv(i64::from(hurt))];
        f.ev("cg_crash", k as i64, data);
    }
    if g.at == 8 && b >= FREE {
        g.at = 9;
        release(f, o, geom::scale(w, -1.0));
        f.knock(o, geom::scale(w, -1.0), KNOCK_OUT);
    }
    if g.at == 9 && b >= TINK {
        g.at = 10;
        f.ev("cg_tink", k as i64, vec![]);
    }
    if b >= END {
        f.ev("cg_end", k as i64, vec![]);
        return;
    }
    f.brain.cimbasso[k].glass = Some(g);
    debug_assert!(busy(f, k));
}

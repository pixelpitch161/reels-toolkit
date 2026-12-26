//! Tells: what a fighter announces before it attacks. One record feeds the picture (through the events the
//! announcing move emits), and the enemy's brain, which may step out of it ([`super::blocks::dodge`]).
//!
//! A tell is published only by the code that then really attacks there, so it cannot lie. Two weapon kinds that
//! already announce their attack are read as dangers too: BASS DRUM's lane while it tips over and rolls, and
//! CLARINET's landing spot once it has locked.

use super::blocks::View;
use super::{perp, unit};
use crate::fight::Fight;
use crate::geom::{self, V2};

/// The floor an announced attack will cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A lane from `p0` along the unit vector `u`, `len` long and `half` to either side.
    Line {
        /// Where it starts.
        p0: V2,
        /// Its direction.
        u: V2,
        /// Its length.
        len: f64,
        /// Its half-width.
        half: f64,
    },
    /// A disc of radius `r` round `c`.
    Circle {
        /// Its centre.
        c: V2,
        /// Its radius.
        r: f64,
    },
}

/// One announced attack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tell {
    /// Who attacks.
    pub who: usize,
    /// The floor it will cover.
    pub shape: Shape,
    /// When it was announced.
    pub t0: f64,
    /// When it is over.
    pub t_hit: f64,
}

/// Fighter `who` announces an attack over `shape` that is over at `t_hit`.
pub fn publish(f: &mut Fight, who: usize, shape: Shape, t_hit: f64) {
    let t0 = f.t;
    f.brain.tells.push(Tell { who, shape, t0, t_hit });
}

/// The side step out of `shape` for a ball at `me` whose centre must stay within `lim`, when the shape (widened
/// by `pad`) covers it.
fn out_of(shape: &Shape, me: V2, lim: f64, pad: f64, fallback: V2) -> Option<V2> {
    match *shape {
        Shape::Line { p0, u, len, half } => {
            let rel = geom::sub(me, p0);
            let along = geom::dot(rel, u);
            let side = geom::dot(rel, perp(u));
            if along < -0.3 || along > len + 0.3 || side.abs() > half + pad {
                return None;
            }
            // the nearer edge, unless the ropes are in the way there
            let n = geom::scale(perp(u), if side >= 0.0 { 1.0 } else { -1.0 });
            let there = geom::add(me, geom::scale(n, 1.2));
            Some(if there[0].abs() > lim || there[1].abs() > lim {
                geom::scale(n, -1.0)
            } else {
                n
            })
        }
        Shape::Circle { c, r } => {
            let rel = geom::sub(me, c);
            let d = geom::norm(rel);
            if d > r + pad {
                return None;
            }
            Some(if d > 0.05 { unit(rel) } else { fallback })
        }
    }
}

/// The way out of the dangers the enemy has announced that cover fighter `k` now, if any: its tells still to land,
/// BASS DRUM's lane and CLARINET's landing spot.
pub fn way_out(f: &Fight, k: usize, v: &View) -> Option<V2> {
    let o = 1 - k;
    let pad = 0.55;
    for tell in &f.brain.tells {
        if tell.who == o
            && f.t < tell.t_hit
            && let Some(n) = out_of(&tell.shape, v.me, v.lim, pad, v.tg)
        {
            return Some(n);
        }
    }
    if let Some(rl) = &f.roll_charge.rl[o]
        && f.t < rl.t1
    {
        let lane = Shape::Line {
            p0: rl.p0,
            u: rl.u,
            len: geom::norm(geom::sub(rl.p1, rl.p0)),
            half: 0.8,
        };
        if let Some(n) = out_of(&lane, v.me, v.lim, pad, v.tg) {
            return Some(n);
        }
    }
    if let Some(c) = f.jump.jump_tgt[o]
        && let Some(n) = out_of(&Shape::Circle { c, r: 1.15 }, v.me, v.lim, pad, v.tg)
    {
        return Some(n);
    }
    None
}

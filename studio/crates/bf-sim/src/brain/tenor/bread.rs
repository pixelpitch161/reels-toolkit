//! TENOR SAX, second form, level 3: **DO NOT FEED**. It throws a slice of bread, which lands on the enemy's head with a flop.
//! A neck comes up behind the ropes and looks at it. Then three, eight, twenty. The goose stands still and stares too.
//! Nothing moves. One crumb falls. And all of them come at once: a heap of white on the enemy, [`PECKS`] pecks in two beats;
//! a HONK, and they are gone; and then one gosling comes back for the last crumb. The second time it is a baguette.
//!
//! While it stands there it takes [`CALM`] of every hit, and nothing breaks this off.
//!
//! Events: `tn_bread`, `tn_crumb`, `tn_flood`, `tn_peck`, `tn_scatter`, `tn_last`. Hits: `peck`, `crumb`.

use bf_core::event::Value;

use super::{State, TUNE, View, Want, dirv, fv, go, halt, iv, next, stow, when};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start: the bread lands, the crumb falls, they come, they go, the last crumb.
const FLOP: f64 = 1.0;
const CRUMB: f64 = 5.5;
const FLOOD: f64 = 6.0;
const SCATTER: f64 = 8.0;
const LAST: f64 = 9.0;
pub const PECKS: usize = 12;
const DMG_PECK: f64 = 2.1 * TUNE;
const DMG_CRUMB: f64 = 0.2;
/// How much of a hit counts while it stands there, and the enemy's speed under the heap.
const CALM: f64 = 0.4;
const HEAPED: f64 = 0.4;

/// The bread.
#[derive(Clone, Debug)]
pub struct Bread {
    t0: f64,
    crumbled: bool,
    pecks: Option<usize>,
    scattered: bool,
}

/// How much of a hit counts just now.
pub(super) fn guard(s: &State) -> f64 {
    if s.bread.is_some() { CALM } else { 1.0 }
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    halt(f, k);
    stow(f, k);
    let t0 = when(f, next(f, 0.0) as f64);
    let me = f.balls[k].p;
    let long = i64::from(f.brain.tenor[k].loaves > 0);
    f.brain.tenor[k].loaves += 1;
    f.brain.tenor[k].bread = Some(Bread {
        t0,
        crumbled: false,
        pecks: None,
        scattered: false,
    });
    let lands = t0 + FLOP * f.rules.beat;
    f.ev(
        "tn_bread",
        k as i64,
        vec![fv(me[0]), fv(me[1]), fv(lands), iv(long), fv(t0)],
    );
}

pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.tenor[k].bread.take() else {
        return;
    };
    let o = 1 - k;
    let beat = f.rules.beat;
    let x = (f.t + 1e-9 - s.t0) / beat;
    let foe = f.balls[o].p;
    f.balls[k].th = super::ang(geom::sub(foe, f.balls[k].p));
    if !s.crumbled && x >= CRUMB {
        s.crumbled = true;
        f.ev("tn_crumb", k as i64, Vec::<Value>::new());
    }
    if s.pecks.is_none() && x >= FLOOD {
        s.pecks = Some(0);
        f.ev("tn_flood", k as i64, vec![fv(s.t0 + SCATTER * beat)]);
    }
    if let Some(n) = s.pecks
        && !s.scattered
    {
        let b = &mut f.balls[o];
        b.slow = b.slow.max(0.1);
        b.slow_mult = HEAPED;
        if n < PECKS && x >= FLOOD + (n as f64 + 0.5) * (SCATTER - FLOOD) / PECKS as f64 {
            s.pecks = Some(n + 1);
            // all round it, never twice in the same place
            let a = n as f64 * 2.4 + f.rng.uniform(-0.4, 0.4);
            let at = geom::add(foe, geom::scale(dirv(a), radius(f, o)));
            f.ev("tn_peck", k as i64, vec![iv(n as i64), fv(at[0]), fv(at[1])]);
            f.damage(k, o, DMG_PECK, "peck", at, n as i64);
        }
        if x >= SCATTER {
            s.scattered = true;
            f.ev("tn_scatter", k as i64, Vec::<Value>::new());
        }
    }
    if x >= LAST {
        // on top of its head, as the picture sees it
        let at = geom::sub(foe, geom::scale(super::super::sarrus::D, radius(f, o)));
        f.ev("tn_last", k as i64, vec![fv(at[0]), fv(at[1])]);
        f.damage(k, o, DMG_CRUMB, "crumb", at, 0);
        let t = f.t;
        let q = &mut f.brain.tenor[k];
        q.t_done = t;
        q.act = super::Act::After { t1: t + 0.3 * beat };
        return;
    }
    f.brain.tenor[k].bread = Some(s);
}

/// It stands still.
pub(super) fn want(s: &State, v: &View) -> Option<Want> {
    s.bread.as_ref().map(|_| go(v, v.me, 0.0))
}

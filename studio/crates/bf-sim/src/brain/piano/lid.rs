//! The keylid: whoever stands on the keys, or clings to it, for half a beat gets it. It trembles, and on the next eighth it
//! snaps shut and throws them back into the ring, down the lane they stand in.
//!
//! Events: `pn_lid` (the row, how far along it, when it snaps); `pn_snap` (the row, how far along, 1 when it got somebody).
//! Hit: `lid`.

use super::{End, Is, Leg, TUNE, clamp, dist, eighth, free, fv, iv, lane, on_row, over, special, take};
use crate::fight::{Fight, radius};
use crate::geom;

/// How deep the lid reaches into the ring, and how far along the row to either side (units).
const DEEP: f64 = 1.45;
const WIDE: f64 = 2.2;
/// Beats somebody has to be there, it trembles, and it rests after a snap.
const PATIENCE: f64 = 0.5;
const TREMBLE: f64 = 0.4;
const REST: f64 = 4.0;
/// Where they land, from the rope line, and how long they fly.
const OUT: f64 = 3.7;
const FLY: f64 = 0.62;
const DMG: f64 = 2.5 * TUNE;

/// What the lid is about.
#[derive(Clone, Debug, Default)]
pub struct Lid {
    /// Since when somebody has been there, when it snaps, and until when it rests.
    since: Option<f64>,
    snap: Option<f64>,
    rest: f64,
}

pub(super) fn step(f: &mut Fight, k: usize) {
    let (t, o, beat, a) = (f.t, 1 - k, f.rules.beat, f.rules.a);
    let row = f.brain.piano[k].row;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let (s0, d0) = on_row(a, row, me);
    let (s, d) = on_row(a, row, foe);
    let unit = a / 3.0;
    let aside = (s - s0).abs() * unit;
    if special(f, k) || over(f) || d0 > 1.5 || f.brain.piano[k].road.is_some() {
        f.brain.piano[k].lid.since = None;
        f.brain.piano[k].lid.snap = None;
        return;
    }
    let touching = dist(me, foe) < radius(f, k) + radius(f, o) + 0.12;
    let there = f.brain.piano[k].foe.is_none() && d < DEEP + 0.4 && (d < DEEP && aside < WIDE || touching);
    let l = &mut f.brain.piano[k].lid;
    if let Some(at) = l.snap {
        if t + 1e-9 < at {
            return;
        }
        l.snap = None;
        l.since = None;
        l.rest = t + REST * beat;
        let hits = f.brain.piano[k].foe.is_none() && d < DEEP + 0.5 && aside < WIDE + 0.4;
        f.ev("pn_snap", k as i64, vec![iv(row as i64), fv(s), iv(i64::from(hits))]);
        if !hits {
            return;
        }
        let able = free(f, o);
        if !f.damage(k, o, DMG, "lid", foe, 0) || !able || over(f) {
            return;
        }
        let lim = a - radius(f, o);
        let b = geom::add(foe, geom::scale(lane(row), (OUT - d).max(0.6)));
        let leg = Leg {
            a: foe,
            b: [clamp(b[0], -lim, lim), clamp(b[1], -lim, lim)],
            t0: t,
            t1: t + FLY * beat,
            z0: 0.0,
            z1: 0.0,
            h: 0.8,
        };
        take(f, k, leg, false, Is::Flies, End::Off);
        return;
    }
    if !there || t < l.rest {
        l.since = None;
        return;
    }
    let since = *l.since.get_or_insert(t);
    if t >= since + PATIENCE * beat {
        let at = eighth(f, k, TREMBLE);
        f.brain.piano[k].lid.snap = Some(at);
        f.ev("pn_lid", k as i64, vec![iv(row as i64), fv(s), fv(at)]);
    }
}

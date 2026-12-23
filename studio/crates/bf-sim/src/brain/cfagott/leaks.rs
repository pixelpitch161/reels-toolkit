//! The leaks: what every job of the plumber's leaves behind. A leak is a stub of pipe in the floor with a head that turns
//! after the enemy. It shoots a jet once a phrase, only on its own drip ([`DRIPS`]): the first two leaks have the *plip*
//! and the *plop*, the next two the second drip of each, so the tune's answer is whole at four; the fifth is one drip too
//! many. There are five at the most, a sixth takes the oldest one's place.
//!
//! Events: `cf_leak` (id, x, y, which drip): a stub breaks out of the floor; `cf_shut` (id, why: 0 a new one took its
//! place, 1 the bowl took it); `cf_drip` (id, which drip, x, y, the jet's end x, y, 1 if it hit); `cf_blast` (id, x, y,
//! the end x, y, 1 if it hit): the LATE job's; `cf_hush` (until when): no water comes out of any of them.
//!
//! Hits: `jet`, `blast`.

use super::{Is, aloft, ang, dirv, dist, fv, inside, iv, now, rolled, takeable, throw};
use crate::brain::clamp;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beat of the phrase each leak's drip falls on, in the order they open. The fifth is the next phrase's.
pub const DRIPS: [f64; 5] = [5.0, 7.0, 5.5, 7.5, 0.5];
/// How many there are at the most, how far from the ring's middle (each way), how far apart.
pub const MOST: usize = 5;
const WITHIN: f64 = 2.0;
const APART: f64 = 1.25;
/// How far a jet reaches from the stub, how near its line the enemy must be, how fast the head turns (radians a second), and
/// how far off it may aim.
pub const REACH: f64 = 2.5;
const WIDE: f64 = 0.34;
const TURN: f64 = 5.5;
const SWAY: f64 = 0.14;
/// The big one: how far it reaches and the speed it throws at.
pub const BLAST: f64 = 3.6;
const BLAST_V: f64 = 8.5;
/// Beats a new leak keeps still.
const FRESH: f64 = 0.9;
const DMG_JET: f64 = 1.0 * super::TUNE;
const DMG_BLAST: f64 = 4.4 * super::TUNE;

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Leak {
    pub(super) id: i64,
    pub(super) at: V2,
    pub(super) drip: usize,
    /// The beat it broke out on, and where its head points.
    pub(super) born: f64,
    th: f64,
    /// The phrase it last shot in.
    shot: i64,
}

/// All of them.
#[derive(Clone, Debug, Default)]
pub(super) struct Leaks {
    pub(super) all: Vec<Leak>,
    next: i64,
    /// The beat until which no water comes.
    hushed: f64,
    /// The LATE job's: which leak shoots the big one, on which beat.
    late: Option<(i64, f64)>,
}

impl Leaks {
    /// The leak nearest `p` within `reach`, but not number `but`.
    pub(super) fn near(&self, p: V2, reach: f64, but: i64) -> Option<(i64, V2)> {
        self.all
            .iter()
            .filter(|l| l.id != but && dist(l.at, p) < reach)
            .min_by(|a, b| dist(a.at, p).total_cmp(&dist(b.at, p)))
            .map(|l| (l.id, l.at))
    }

    pub(super) fn get(&self, id: i64) -> Option<Leak> {
        self.all.iter().find(|l| l.id == id).copied()
    }

    pub(super) fn count(&self) -> usize {
        self.all.len()
    }
}

/// A place for a leak at `p` or as near to it as there is room: not too near the ropes or another leak.
fn place(f: &Fight, k: usize, p: V2) -> V2 {
    let lim = WITHIN.min((f.rules.a - 0.6).max(0.1));
    let clip = |q: V2| [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)];
    let all = &f.brain.cfagott[k].leaks.all;
    let room = |q: V2| all.iter().map(|l| dist(l.at, q)).fold(f64::MAX, f64::min);
    let p = clip(p);
    if room(p) >= APART {
        return p;
    }
    let mut best = (f64::MIN, p);
    for i in 0..12 {
        for far in [0.6, 1.1, 1.6] {
            let q = clip(geom::add(
                p,
                geom::scale(dirv(f64::from(i) * std::f64::consts::PI / 6.0), far),
            ));
            let score = room(q).min(APART) - 0.3 * dist(p, q);
            if score > best.0 {
                best = (score, q);
            }
        }
    }
    best.1
}

/// A leak breaks out at `p` (or beside it). Its number.
pub(super) fn open(f: &mut Fight, k: usize, p: V2) -> i64 {
    if f.brain.cfagott[k].leaks.all.len() >= MOST {
        let old = f.brain.cfagott[k].leaks.all.remove(0);
        f.ev("cf_shut", k as i64, vec![iv(old.id), iv(0)]);
    }
    let at = place(f, k, p);
    let x = now(f, k);
    let from = f.brain.cfagott[k].from as f64;
    let foe = f.balls[1 - k].p;
    let l = &mut f.brain.cfagott[k].leaks;
    let id = l.next;
    l.next += 1;
    let drip = (0..MOST).find(|d| l.all.iter().all(|q| q.drip != *d)).unwrap_or(0);
    l.all.push(Leak {
        id,
        at,
        drip,
        born: x,
        th: ang(geom::sub(foe, at)),
        shot: ((x - from - DRIPS[drip]) / super::PHRASE as f64).floor() as i64,
    });
    f.ev("cf_leak", k as i64, vec![iv(id), fv(at[0]), fv(at[1]), iv(drip as i64)]);
    id
}

/// All of them stop until beat `x`.
pub(super) fn hush(f: &mut Fight, k: usize, x: f64) {
    f.brain.cfagott[k].leaks.hushed = x;
    let t = super::when(f, k, x);
    f.ev("cf_hush", k as i64, vec![fv(t)]);
}

/// Leak `id` shoots the big one on beat `x`.
pub(super) fn late(f: &mut Fight, k: usize, id: i64, x: f64) {
    f.brain.cfagott[k].leaks.late = Some((id, x));
}

/// They run into the bowl: none is left. How many there were.
pub(super) fn drain(f: &mut Fight, k: usize) -> usize {
    let all = std::mem::take(&mut f.brain.cfagott[k].leaks.all);
    f.brain.cfagott[k].leaks.late = None;
    for l in &all {
        f.ev("cf_shut", k as i64, vec![iv(l.id), iv(1)]);
    }
    all.len()
}

/// Whether a jet from `at` along `a` that reaches `far` meets the enemy; and where it ends.
fn meets(f: &Fight, k: usize, at: V2, a: f64, far: f64) -> (bool, V2) {
    let o = 1 - k;
    let end = inside(f, geom::add(at, geom::scale(dirv(a), far)), 0.0);
    let foe = f.balls[o].p;
    let near = geom::seg_pt(foe, at, end);
    let b = &f.balls[o];
    let there = !b.held && !b.grabbed && !b.air && b.smashed <= 0.0 && b.shadow <= 0.0 && !aloft(f, k);
    (there && dist(near, foe) < WIDE + radius(f, o), end)
}

/// They turn after the enemy and shoot on their drips.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let x = now(f, k);
    let foe = f.balls[o].p;
    let from = f.brain.cfagott[k].from as f64;
    let quiet = x < f.brain.cfagott[k].leaks.hushed || f.brain.cfagott[k].bend.is_some();
    let mut shots: Vec<Leak> = Vec::new();
    for l in &mut f.brain.cfagott[k].leaks.all {
        let d = geom::wrap(ang(geom::sub(foe, l.at)) - l.th);
        l.th = geom::wrap(l.th + clamp(d, -TURN * dt, TURN * dt));
        let n = ((x + 1e-6 - from - DRIPS[l.drip]) / super::PHRASE as f64).floor() as i64;
        if n != l.shot {
            l.shot = n;
            if !quiet && x >= l.born + FRESH {
                shots.push(*l);
            }
        }
    }
    for l in shots {
        let a = l.th + f.rng.uniform(-SWAY, SWAY);
        // it only shoots as far as it must to reach someone near
        let far = clamp(dist(foe, l.at) + 0.4, 1.3, REACH);
        let (hit, end) = meets(f, k, l.at, a, far);
        f.ev(
            "cf_drip",
            k as i64,
            vec![
                iv(l.id),
                iv(l.drip as i64),
                fv(l.at[0]),
                fv(l.at[1]),
                fv(end[0]),
                fv(end[1]),
                iv(i64::from(hit)),
            ],
        );
        if hit {
            let at = geom::seg_pt(foe, l.at, end);
            if f.damage(k, o, DMG_JET, "jet", at, l.drip as i64) {
                f.knock(o, dirv(a), 0.45);
            }
        }
    }
    let Some((id, at)) = f.brain.cfagott[k].leaks.late else {
        return;
    };
    if x + 1e-6 < at {
        return;
    }
    f.brain.cfagott[k].leaks.late = None;
    let Some(l) = f.brain.cfagott[k].leaks.get(id) else {
        return;
    };
    // in the back: this one has taken its time to aim
    let a = ang(geom::sub(foe, l.at)) + f.rng.uniform(-0.5, 0.5) * SWAY;
    let (hit, end) = meets(f, k, l.at, a, BLAST);
    f.ev(
        "cf_blast",
        k as i64,
        vec![
            iv(id),
            fv(l.at[0]),
            fv(l.at[1]),
            fv(end[0]),
            fv(end[1]),
            iv(i64::from(hit)),
        ],
    );
    if hit {
        let dmg = rolled(f, DMG_BLAST);
        let at = geom::seg_pt(foe, l.at, end);
        if f.damage(k, o, dmg, "blast", at, 0) && takeable(f, o) && f.brain.cfagott[k].foe_is == Is::Free {
            super::pluck(f, o);
            throw(f, k, dirv(a), BLAST_V, 0.0, 0.5, 0.9, id, true);
        }
    }
}

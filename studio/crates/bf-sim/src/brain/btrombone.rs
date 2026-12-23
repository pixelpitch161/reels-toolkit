//! BASS TROMBONE, a fighter born reworked (design: `docs/studio/2026-12-22-bass-trombone-design.md`): the Stone Guest,
//! the politest fighter in the ring, arranging your funeral while you are still fighting. Everything it uses is one
//! moonlit marble.
//!
//! Its standard attack is **TOMBSTONES**, a bar long. On the bar's first beat the enemy's own grave starts to slide over
//! the floor after it ([`CHASE_V`] a second, from where the last one lay). [`LOCK`] beats later it locks, and a row of
//! gravestones shoots up from the ball to it, small to big, in as much of a curve as leaves room for the whole of it inside
//! the ropes ([`lay`]); the ball hops to its near end and turns to marble (it takes a third of any knock and does not dodge). [`TAP`] beats in, the ball taps the smallest stone, and each falls on the next, until on
//! beat [`HIT`] the biggest comes down on the grave and swats the enemy out ahead of it. An enemy that has come in among the smaller stones is
//! knocked along by each that falls on it, toward the grave ([`Row::next`]). A row that has been tapped falls whatever
//! happens to the ball; before the tap a hard hit cancels it, and a grave that should lock while the ball is being thrown
//! about goes on hunting until it is not ([`WAIT`]). The row grows with the hits it lands ([`size`]),
//! and after a miss the next grave is wider. If the enemy comes close while the grave is still loose, one
//! slab shoots up between them and throws them apart, at most once in three bars, so that there is room for the row (NOT
//! YET.).
//!
//! Its specials: CONDOLENCES. ([`wreath`]), MIND THE STEP. ([`monument`]) and LAST LAUGH! ([`laugh`]). They start on a
//! bar line, one at a time, after a tapped row has fallen ([`taken`]).
//!
//! Every landed row raises a gravestone outside the ropes (the picture's, from [`State::hits`], which `gs_fall` tells).
//!
//! Events: `gs_plot` (when it locks, taps and hits, where the grave starts x, y, its width and length, 1 if it is a
//! wide one, how fast it slides); `gs_door` (the slab's foot x, y, its way x, y, width, height, when it sinks);
//! `gs_lock` (the grave's middle x, y, the row's way x, y, how many stones, the big one's width and height, the first
//! stone's distance back from the big one, when it taps, when it hits, where the ball stood x, y, how far the row bends
//! from its big stone to its first ([`place`])); `gs_wait` (when it
//! locks, taps and hits now); `gs_tap`; `gs_small` (which stone, x, y);
//! `gs_fall` (the big stone's foot x, y, its way x, y, width, height, 0 missed 1 hit 2 blocked, hits landed so far,
//! where the enemy was x, y);
//! `gs_off` (a row cancelled before its tap). Hits: `tombstone`, `doorstep`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius, rewinding};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod laugh;
pub mod monument;
#[cfg(test)]
mod tests;
pub mod wreath;

/// The fighter.
pub const NAME: &str = "BASS TROMBONE";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame).
pub const U: V2 = [S2, -S2];
/// Toward the camera, on the floor.
pub const D: V2 = [S2, S2];

/// Beats from a row's start to the grave's lock, to the tap, and to the big stone's fall.
pub const LOCK: f64 = 1.125;
pub const TAP: f64 = 1.5;
pub const HIT: f64 = 3.0;
/// Seconds into the fight that the first grave waits.
const SIGN: f64 = 0.7;
/// How fast the loose grave slides after the enemy, a second; how near the enemy it may not start, how far from it it
/// starts instead, and how fast it slides then.
pub const CHASE_V: f64 = 4.0;
const HUNT_NEAR: f64 = 2.5;
const HUNT_FAR: f64 = 3.0;
const HUNT_V: f64 = 5.0;
/// How much of the time from the lock to the hit the grave runs ahead of the enemy.
const LEAD: f64 = 0.5;
/// The grave is this much longer than the big stone's foot is from its middle.
pub const GAP: f64 = 0.1;
/// How near the enemy sets off the slab at the door, how far from the ball it stands, the beats it stands, and the beats
/// until there may be another.
const DOOR_NEAR: f64 = 1.75;
const DOOR_OFF: f64 = 0.8;
const DOOR_BEATS: f64 = 0.6;
const DOOR_REST: f64 = 12.0;
/// The slab at the door, wide and tall.
const DOOR_W: f64 = 1.5;
const DOOR_H: f64 = 1.45;
/// How far the big stone may twist toward the enemy as it falls (radians), and how much of a ball's radius counts as
/// under it, to its sides and past its top.
const TWIST: f64 = 0.8;
const BODY: f64 = 0.55;
/// What a wider grave adds, after this many misses in a row.
const WIDER: f64 = 0.5;
const UNLUCKY: usize = 1;
/// How much of a knock a marble ball takes.
const MARBLE: f64 = 0.33;
/// Beats that a grave waits at a time, and at most, before it locks.
const WAIT: f64 = 0.5;
const PATIENCE: f64 = 4.0;
/// A boost above this cancels a row whose stones stand (or are about to).
const THROWN: f64 = 0.9;
/// The knock of the big stone, and what the door's slab gives the enemy and the ball itself.
const KNOCK: f64 = 1.25;
const KNOCK_SMALL: f64 = 0.7;
const KNOCK_DOOR: f64 = 1.0;
const PUSH_DOOR: f64 = 0.55;

/// Balance: every hit of its attacks times this, and what a hit on it counts (through the ball's `guard`).
pub(crate) const TUNE: f64 = 1.3;
const FRAIL: f64 = 1.75;
/// Damage: the row's by its size, the door's slab.
const DMG: [f64; 3] = [6.4, 8.2, 10.4];
const DMG_SMALL: f64 = 2.4;
const DMG_DOOR: f64 = 1.8;

/// The row's size after `hits` landed: which size, the big stone's width and height, how many stones.
pub fn size(hits: usize) -> (usize, f64, f64, usize) {
    match hits {
        0..=2 => (0, 1.6, 1.6, 5),
        3..=6 => (1, 1.8, 1.9, 6),
        _ => (2, 2.1, 2.3, 7),
    }
}

/// How tall stone `i` of a row of `n` is (the last is the big one, `h` tall).
pub fn tall(i: usize, n: usize, h: f64) -> f64 {
    let u = i as f64 / (n - 1).max(1) as f64;
    0.7 + (h - 0.7) * u
}

/// How far back from the big stone stone `i` of a row of `n` stands, for a row `len` long: each gap a little bigger
/// than the last, as the stones are.
pub fn back(i: usize, n: usize, len: f64) -> f64 {
    let g = |j: usize| 1.0 + 0.35 * j as f64;
    let all: f64 = (0..n - 1).map(g).sum();
    let rest: f64 = (i..n - 1).map(g).sum();
    len * rest / all
}

/// How far apart a row's stones stand on average, and the shares of that it makes do with where there is no room.
const APART: f64 = 0.62;
const TIGHT: [f64; 3] = [1.0, 0.85, 0.7];
/// The bends a row may have, big stone to pebble (radians).
const BENDS: [f64; 11] = [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.6, -1.6, 2.0, -2.0];
/// The ways it may fall that are weighed.
const WAYS: usize = 24;
/// What counts against a row: the way to its pebble, a radian of bend, the bend the last one had, and a big
/// stone that falls across the screen.
const HOP: f64 = 0.6;
const BEND: f64 = 0.9;
const SAME: f64 = 1.6;
const ASIDE: f64 = 1.6;

/// Where the stone `b` behind the big one stands, and the way it falls, in a row `len` long whose big stone falls `way`
/// from `foot` and that bends `turn` radians on its way back to the pebble.
pub fn place(foot: V2, way: V2, turn: f64, len: f64, b: f64) -> (V2, V2) {
    let a = turn * b / len.max(1e-9);
    let q = if turn.abs() < 1e-6 {
        geom::scale(way, b)
    } else {
        let r = len / turn;
        geom::add(
            geom::scale(way, r * dmath::sin(a)),
            geom::scale(turned(way, 0.25 * dmath::TAU), r * (1.0 - dmath::cos(a))),
        )
    };
    (geom::sub(foot, q), turned(way, a))
}

/// The share of the time from the tap to the big one's fall that the smaller stones have; the rest of it the big one
/// takes, to think about it and to fall.
pub const CHAIN: f64 = 0.62;

/// When stone `i` of a row of `n` meets the next one, as a share of the time from the tap to the big one's fall: they
/// speed up a little on the way.
pub fn meets(i: usize, n: usize) -> f64 {
    CHAIN * dmath::pow((i + 1) as f64 / (n - 1).max(1) as f64, 0.9)
}

/// How wide stone `i` of a row of `n` is (the last is the big one, `w` wide).
pub fn wide(i: usize, n: usize, w: f64) -> f64 {
    if i + 1 >= n {
        w
    } else {
        0.52 + (0.8 * w - 0.52) * i as f64 / (n - 1) as f64
    }
}

/// How far from the pebble the ball's middle is when it taps it.
const REACH: f64 = 0.86;

/// What a row is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// The grave slides after the enemy.
    Loose,
    /// It has locked, the stones stand, the ball is marble.
    Set,
    /// The pebble has been tapped: the row falls by itself.
    Falling,
}

/// A row of gravestones, from the loose grave to the big stone's fall.
#[derive(Clone, Debug)]
struct Row {
    phase: Phase,
    t_lock: f64,
    t_tap: f64,
    t_hit: f64,
    /// The grave's middle; the big stone's foot and the way it falls (set by the lock).
    plot: V2,
    foot: V2,
    way: V2,
    /// The big stone's width and height, which size it is, how many stones and how far back the pebble stands.
    w: f64,
    h: f64,
    which: usize,
    n: usize,
    len: f64,
    turn: f64,
    /// How fast the loose grave slides, and when it set out.
    v: f64,
    t0: f64,
    /// How many of its smaller stones have fallen.
    next: usize,
}

/// What a BASS TROMBONE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The row under way.
    row: Option<Row>,
    /// Where the last grave lay (the next one starts there), and the side of the enemy its row came from.
    last: Option<V2>,
    came: Option<V2>,
    /// How far the last row bent.
    bent: Option<f64>,
    /// When a slab last shot up at the door.
    door: Option<f64>,
    /// Rows landed, and missed in a row.
    pub(crate) hits: usize,
    misses: usize,
    /// When its beat last came (a stunned fighter gets none), and which.
    t_beat: f64,
    kb: i64,
    /// When a special first had to wait, so it does not wait for a bar line for ever.
    wait: Option<f64>,
    /// How much of a knock it takes now (1 all of it), and what a hit on it counts because of a special.
    steady: Option<f64>,
    /// The specials under way, and how often each has come.
    wreath: Option<wreath::Wreath>,
    monument: Option<monument::Monument>,
    drums: Vec<monument::Drum>,
    laugh: Option<laugh::Laugh>,
    told: [usize; 2],
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a BASS TROMBONE.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// The share of a knock fighter `k` takes: all of it, unless it is a BASS TROMBONE turned to marble.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) {
        f.brain.btrombone[k].steady.unwrap_or(1.0)
    } else {
        1.0
    }
}

/// Whether one of its specials holds fighter `k`'s own body or its grave now.
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.btrombone[k];
    s.monument.is_some() || s.laugh.is_some() || s.wreath.as_ref().is_some_and(|w| w.flying(f.t))
}

/// Whether something else has hold of fighter `k`.
fn held(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || b.swan.is_some() || b.dive.is_some() || rewinding(f, k)
}

/// Whether nothing drives fighter `o` but its own footwork: a special may take hold of it.
fn free(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    !held(f, o) && !b.air && !b.walking && b.anc.is_none() && b.strut.is_none()
}

/// Whether a stone can hurt fighter `o`: not while something else holds it or has taken it out of the world.
fn reachable(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    !(b.held || b.grabbed || b.shadow > 0.0 || rewinding(f, o))
}

/// `fire`'s branch for the BASS TROMBONE; says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    match ab.kind {
        AbilityKind::Wreath | AbilityKind::Monument | AbilityKind::LastLaugh => {}
        _ => return false,
    }
    f.brain.btrombone[k].wait = None;
    drop_row(f, k);
    match ab.kind {
        AbilityKind::Wreath => wreath::start(f, k),
        AbilityKind::Monument => monument::start(f, k),
        _ => laugh::start(f, k),
    }
    true
}

/// Whether fighter `k` has the other one where it can start no special of its own now: before the hand of its LAST LAUGH!
/// and under it.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && laugh::holds(f, k)
}

/// Whether its special `ab` cannot start now: another is under way, a tapped row still falls, it is not a bar line (after
/// a bar of waiting any beat will do), something has hold of it, or, for the monument, of the enemy.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k)
        || !matches!(
            ab.kind,
            AbilityKind::Wreath | AbilityKind::Monument | AbilityKind::LastLaugh
        )
    {
        return false;
    }
    let s = &f.brain.btrombone[k];
    let (t, beat) = (f.t, f.rules.beat);
    let on_bar =
        (t - s.t_beat).abs() < 1e-6 && (s.kb.rem_euclid(4) == 0 || s.wait.is_some_and(|t0| t - t0 > 4.0 * beat));
    let rows = s.row.as_ref().is_some_and(|r| r.phase != Phase::Loose);
    !on_bar
        || rows
        || busy(f, k)
        || s.wreath
            .as_ref()
            .is_some_and(|w| w.closing(t, matches!(ab.kind, AbilityKind::Monument)))
        || held(f, k)
        || (matches!(ab.kind, AbilityKind::Monument) && !free(f, 1 - k))
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.btrombone[k].ready {
        return;
    }
    let s = &mut f.brain.btrombone[k];
    s.ready = true;
    s.t_beat = f64::NEG_INFINITY;
}

/// The loose or standing row goes: the stones sink (a tapped one falls on).
fn drop_row(f: &mut Fight, k: usize) {
    if f.brain.btrombone[k]
        .row
        .as_ref()
        .is_some_and(|r| r.phase != Phase::Falling)
    {
        f.brain.btrombone[k].row = None;
        f.ev("gs_off", k as i64, Vec::<Value>::new());
    }
}

/// The fighter's beat: on a bar's first beat (or the third, after a row that came to nothing) a new grave sets out.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let t = f.t;
    let s = &mut f.brain.btrombone[k];
    s.t_beat = t;
    s.kb = kb;
    due(f, k);
    if kb.rem_euclid(2) != 0 || f.brain.btrombone[k].row.is_some() || busy(f, k) || held(f, k) {
        return;
    }
    // a special that has been waiting for this bar line takes its place; in the middle of a bar, one that will be ready
    // by the next bar line does
    let soon = t + 2.0 * f.rules.beat;
    let special = if kb.rem_euclid(4) == 0 {
        f.brain.btrombone[k].wait.is_some()
    } else {
        f.balls[k].ready.iter().flatten().any(|r| soon >= r - 1e-6)
    };
    // (nor before the FIGHT! sign over the middle of the ring is gone)
    if f.winner.is_some() || special || t < f.rules.t_fight + SIGN {
        return;
    }
    start(f, k);
}

/// Keeps since when a special of its own has been waiting for its moment.
fn due(f: &mut Fight, k: usize) {
    let t = f.t;
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp;
    let due = low || b.ready.iter().flatten().any(|r| t >= r - 1e-6);
    let s = &mut f.brain.btrombone[k];
    s.wait = if due { s.wait.or(Some(t)) } else { None };
}

/// A new grave sets out after the enemy.
fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let s = &f.brain.btrombone[k];
    let (which, w, h, n) = size(s.hits);
    let wide = s.misses >= UNLUCKY;
    let w = if wide { w + WIDER } else { w };
    let from = s.last.unwrap_or_else(|| {
        geom::add(
            f.balls[k].p,
            geom::scale(unit(geom::sub(f.balls[o].p, f.balls[k].p)), 1.0),
        )
    });
    // not from right beside the enemy: it is a hunt, and it has to be seen coming
    let foe = f.balls[o].p;
    let gap = geom::sub(from, foe);
    let (from, v) = if geom::norm(gap) < HUNT_NEAR {
        (far_from(foe, gap, f.rules.a - 0.4), HUNT_V)
    } else {
        (from, CHASE_V)
    };
    let row = Row {
        phase: Phase::Loose,
        t_lock: t + LOCK * beat,
        t_tap: t + TAP * beat,
        t_hit: t + HIT * beat,
        plot: from,
        foot: from,
        way: U,
        w,
        h,
        which,
        n,
        len: 0.0,
        turn: 0.0,
        v,
        t0: t,
        next: 0,
    };
    f.ev(
        "gs_plot",
        k as i64,
        vec![
            fv(row.t_lock),
            fv(row.t_tap),
            fv(row.t_hit),
            fv(from[0]),
            fv(from[1]),
            fv(w),
            fv(h),
            iv(i64::from(wide)),
            fv(v),
        ],
    );
    f.brain.btrombone[k].row = Some(row);
}

/// The place [`HUNT_FAR`] from the enemy at `foe`, inside `lim`, that is nearest the way `gap` from it.
fn far_from(foe: V2, gap: V2, lim: f64) -> V2 {
    let to = if geom::norm(gap) > 0.2 { unit(gap) } else { U };
    let mut best = foe;
    let mut most = f64::MIN;
    for i in 0..16 {
        let u = turned(to, dmath::TAU * f64::from(i) / 16.0);
        let q = geom::add(foe, geom::scale(u, HUNT_FAR));
        let q = [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)];
        let score = geom::norm(geom::sub(q, foe)) + 0.3 * geom::dot(u, to);
        if score > most + 1e-9 {
            (best, most) = (q, score);
        }
    }
    best
}

/// `v` turned by `a` radians.
fn turned(v: V2, a: f64) -> V2 {
    let (s, c) = (dmath::sin(a), dmath::cos(a));
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}

/// How the row `row` lies onto its grave: the way its big stone falls, how far it bends, how long it is. The whole of it
/// is inside the ropes and none of it stands on the enemy; of all such rows it is the one whose near end is nearest the
/// ball at `me`, a gentle one rather than a sharp one, up or down the screen rather than across it, from another side and with
/// another bend than the last.
fn lay(f: &Fight, k: usize, row: &Row, me: V2) -> (V2, f64, f64) {
    let foe = f.balls[1 - k].p;
    let lim = f.rules.a - radius(f, k);
    let (came, bent) = (f.brain.btrombone[k].came, f.brain.btrombone[k].bent);
    let inside = |q: V2, lim: f64| q[0].abs() <= lim && q[1].abs() <= lim;
    let dist = |p: V2, q: V2| geom::norm(geom::sub(p, q));
    for tight in TIGHT {
        let len = APART * tight * (row.n - 1) as f64;
        let mut best: Option<(f64, V2, f64)> = None;
        for i in 0..WAYS {
            let way = turned(U, dmath::TAU * i as f64 / WAYS as f64);
            let foot = geom::sub(row.plot, geom::scale(way, 0.5 * row.h + GAP));
            let again = if came.is_some_and(|c| geom::dot(c, way) < -0.5) {
                0.5
            } else {
                0.0
            };
            // (across the screen we would see its stones edge on)
            let thin = ASIDE * (geom::dot(way, U).abs() - 0.5).max(0.0);
            for turn in BENDS {
                let at = |b: f64| place(foot, way, turn, len, b);
                let (pebble, dir) = at(len);
                let post = geom::sub(pebble, geom::scale(dir, REACH));
                if !inside(post, lim) || dist(post, row.plot) < 1.3 || dist(post, foe) < 1.3 {
                    continue;
                }
                let stones = [0.0, 0.3, 0.6, 0.85, 1.0].map(|u| at(u * len).0);
                if stones.iter().any(|&q| !inside(q, f.rules.a - 0.3)) {
                    continue;
                }
                // (a stone that comes up under the enemy)
                let under = stones[1..].iter().filter(|&&q| dist(q, foe) < 0.75).count() as f64;
                let same = if bent.is_some_and(|b| (b.abs() - turn.abs()).abs() < 0.5) {
                    SAME
                } else {
                    0.0
                };
                let score = HOP * dist(post, me) + BEND * turn.abs() + again + same + thin + 0.8 * under;
                if best.is_none_or(|(b, _, _)| score < b - 1e-9) {
                    best = Some((score, way, turn));
                }
            }
        }
        if let Some((_, way, turn)) = best {
            return (way, turn, len);
        }
    }
    // there is always room for one in the ring there is; this is for a smaller one
    let gap = geom::sub(row.plot, me);
    let way = if geom::norm(gap) > 0.2 { unit(gap) } else { U };
    (way, 0.0, APART * TIGHT[2] * (row.n - 1) as f64)
}

/// Where the ball stands to tap the first stone of `row`, and the way it leans.
fn post(row: &Row) -> (V2, V2) {
    let (pebble, dir) = place(row.foot, row.way, row.turn, row.len, row.len);
    (geom::sub(pebble, geom::scale(dir, REACH)), dir)
}

/// The grave locks and the row stands up.
fn lock(f: &mut Fight, k: usize, row: &mut Row) {
    let lim = f.rules.a - 0.25;
    let me = f.balls[k].p;
    row.plot = [clamp(row.plot[0], -lim, lim), clamp(row.plot[1], -lim, lim)];
    (row.way, row.turn, row.len) = lay(f, k, row, me);
    row.foot = geom::sub(row.plot, geom::scale(row.way, 0.5 * row.h + GAP));
    row.phase = Phase::Set;
    let s = &mut f.brain.btrombone[k];
    s.last = Some(row.plot);
    s.came = Some(geom::scale(row.way, -1.0));
    s.bent = Some(row.turn);
    f.ev(
        "gs_lock",
        k as i64,
        vec![
            fv(row.plot[0]),
            fv(row.plot[1]),
            fv(row.way[0]),
            fv(row.way[1]),
            iv(row.n as i64),
            fv(row.w),
            fv(row.h),
            fv(row.len),
            fv(row.t_tap),
            fv(row.t_hit),
            fv(me[0]),
            fv(me[1]),
            fv(row.turn),
        ],
    );
}

/// The enemy came to the door: one slab shoots up between them and throws them apart, which is all it does.
fn door(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let t = f.t;
    let me = f.balls[k].p;
    let way = unit(geom::sub(f.balls[o].p, me));
    let foot = geom::add(me, geom::scale(way, DOOR_OFF));
    f.brain.btrombone[k].door = Some(t);
    f.ev(
        "gs_door",
        k as i64,
        vec![
            fv(foot[0]),
            fv(foot[1]),
            fv(way[0]),
            fv(way[1]),
            fv(DOOR_W),
            fv(DOOR_H),
            fv(t + DOOR_BEATS * f.rules.beat),
        ],
    );
    if f.damage(k, o, DMG_DOOR * TUNE, "doorstep", foot, 0) {
        f.knock(o, way, KNOCK_DOOR);
    }
    f.knock(k, geom::scale(way, -1.0), PUSH_DOOR);
}

/// Whether the enemy is under a stone that falls from `foot` along `way`, `w` wide and `h` tall.
fn under(f: &Fight, o: usize, foot: V2, way: V2, w: f64, h: f64) -> bool {
    let q = geom::sub(f.balls[o].p, foot);
    let (a, b) = (geom::dot(q, way), geom::dot(q, super::perp(way)));
    let pad = BODY * radius(f, o);
    a > -0.25 && a < h + pad && b.abs() < 0.5 * w + pad
}

/// Stone `i`, not the big one, falls against the next: whoever stands between them is knocked along the row.
fn small(f: &mut Fight, k: usize, row: &Row, i: usize) {
    let o = 1 - k;
    let (foot, way) = place(row.foot, row.way, row.turn, row.len, back(i, row.n, row.len));
    let gap = back(i, row.n, row.len) - back(i + 1, row.n, row.len);
    if !under(f, o, foot, way, wide(i, row.n, row.w), gap) || !reachable(f, o) {
        return;
    }
    let at = f.balls[o].p;
    if f.damage(k, o, DMG_SMALL * TUNE, "tombstone", at, 0) {
        f.knock(o, way, KNOCK_SMALL);
        f.ev("gs_small", k as i64, vec![iv(i as i64), fv(at[0]), fv(at[1])]);
    }
}

/// The big stone comes down.
fn fall(f: &mut Fight, k: usize, row: &Row) {
    let o = 1 - k;
    // it twists a little toward the enemy as it goes
    let q = geom::sub(f.balls[o].p, row.foot);
    let ang = |v: V2| dmath::atan2(v[1], v[0]);
    let turn = if geom::norm(q) > 0.2 {
        clamp(geom::wrap(ang(q) - ang(row.way)), -TWIST, TWIST)
    } else {
        0.0
    };
    let a = ang(row.way) + turn;
    let way = [dmath::cos(a), dmath::sin(a)];
    let hit = under(f, o, row.foot, way, row.w, row.h) && reachable(f, o);
    let mut how = 0;
    if hit {
        let at = geom::sub(f.balls[o].p, geom::scale(way, 0.6 * radius(f, o)));
        how = if f.damage(k, o, DMG[row.which] * TUNE, "tombstone", at, row.which as i64) {
            f.knock(o, way, KNOCK);
            1
        } else {
            2
        };
    }
    let s = &mut f.brain.btrombone[k];
    if how == 1 {
        s.hits += 1;
        s.misses = 0;
    } else {
        s.misses += 1;
    }
    let hits = s.hits as i64;
    f.ev(
        "gs_fall",
        k as i64,
        vec![
            fv(row.foot[0]),
            fv(row.foot[1]),
            fv(way[0]),
            fv(way[1]),
            fv(row.w),
            fv(row.h),
            iv(how),
            iv(hits),
            fv(f.balls[o].p[0]),
            fv(f.balls[o].p[1]),
        ],
    );
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL;
    f.brain.btrombone[k].steady = None;
    wreath::step(f, k, dt);
    monument::step(f, k, dt);
    laugh::step(f, k, dt);
    let Some(mut row) = f.brain.btrombone[k].row.take() else {
        return;
    };
    let o = 1 - k;
    let t = f.t;
    if f.winner.is_some() {
        return;
    }
    // once it has locked a hold or a hard hit ends it, until the tap; the loose grave slides on whatever happens to the
    // ball, and does not lock while it is thrown about
    let thrown = held(f, k) || crate::fight::stunned(f, k) || f.balls[k].boost > THROWN;
    let due = row.phase == Phase::Loose && t + 1e-9 >= row.t_lock;
    let wait = WAIT * f.rules.beat;
    let late = row.t_lock + wait - row.t0 > (LOCK + PATIENCE) * f.rules.beat + 1e-6;
    if thrown && (row.phase == Phase::Set || (due && late)) {
        f.ev("gs_off", k as i64, Vec::<Value>::new());
        return;
    }
    if thrown && due {
        row.t_lock += wait;
        row.t_tap += wait;
        row.t_hit += wait;
        f.ev("gs_wait", k as i64, vec![fv(row.t_lock), fv(row.t_tap), fv(row.t_hit)]);
    }
    if row.phase == Phase::Loose {
        // it slides to where the enemy will be, a good part of the way ahead
        let ahead = super::lead(f, f.balls[k].p, o, LEAD * (HIT - LOCK) * f.rules.beat);
        let lim = f.rules.a - 0.4;
        let to = geom::add(f.balls[o].p, ahead);
        let q = geom::sub([clamp(to[0], -lim, lim), clamp(to[1], -lim, lim)], row.plot);
        let d = geom::norm(q);
        if d > 1e-9 {
            row.plot = geom::add(row.plot, geom::scale(q, (row.v * dt / d).min(1.0)));
        }
        let gap = geom::norm(geom::sub(f.balls[o].p, f.balls[k].p));
        let early = t < row.t_lock - 0.35 * f.rules.beat;
        let rested = f.brain.btrombone[k]
            .door
            .is_none_or(|t0| t - t0 > DOOR_REST * f.rules.beat);
        if gap < DOOR_NEAR && early && rested && reachable(f, o) {
            door(f, k);
        } else if t + 1e-9 >= row.t_lock {
            lock(f, k, &mut row);
        }
        if f.winner.is_some() {
            return;
        }
    }
    if row.phase == Phase::Set {
        // it hops the last bit to the pebble and leans on it
        f.brain.btrombone[k].steady = Some(MARBLE);
        let (spot, _) = post(&row);
        let left = (row.t_tap - t).max(dt);
        let me = f.balls[k].p;
        let lim = f.rules.a - radius(f, k);
        let p = geom::add(me, geom::scale(geom::sub(spot, me), (dt / left).min(1.0)));
        f.balls[k].p = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
        if t + 1e-9 >= row.t_tap {
            row.phase = Phase::Falling;
            f.ev("gs_tap", k as i64, vec![fv(f.balls[k].p[0]), fv(f.balls[k].p[1])]);
            let shape = Shape::Line {
                p0: row.foot,
                u: row.way,
                len: row.h,
                half: 0.5 * row.w,
            };
            tells::publish(f, k, shape, row.t_hit);
        }
    } else if row.phase == Phase::Falling {
        f.brain.btrombone[k].steady = Some(MARBLE);
        while row.next + 1 < row.n && t + 1e-9 >= row.t_tap + meets(row.next, row.n) * (row.t_hit - row.t_tap) {
            small(f, k, &row, row.next);
            row.next += 1;
            if f.winner.is_some() {
                return;
            }
        }
        if t + 1e-9 >= row.t_hit {
            fall(f, k, &row);
            return;
        }
    }
    f.brain.btrombone[k].row = Some(row);
}

/// How far from the enemy it likes to stand when the grave locks: out of its reach, with room for the row.
const STAND: f64 = 3.0;

/// How many spots round the enemy it weighs.
const SPOTS: usize = 24;

/// What a BASS TROMBONE wants for this step (`None`: the fighter is not one): while the grave is loose, a spot the row's
/// length from the enemy, on another side of it than the last time, rather beside it or further up the screen than nearer
/// the camera, inside the ropes and not across it; while its stones stand and fall, nothing: it is marble.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let still = Want {
        dir: v.u,
        pace: 0.02,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    let s = &f.brain.btrombone[k];
    if s.row.as_ref().is_some_and(|r| r.phase != Phase::Loose) || s.monument.is_some() || s.laugh.is_some() {
        return Some(still);
    }
    let (d, came) = (STAND, s.came);
    let me = geom::sub(v.me, v.foe);
    let mut best: Option<(f64, V2)> = None;
    for i in 0..SPOTS {
        let a = dmath::TAU * i as f64 / SPOTS as f64;
        let u = [dmath::cos(a), dmath::sin(a)];
        let raw = geom::add(v.foe, geom::scale(u, d));
        let spot = [clamp(raw[0], -v.lim, v.lim), clamp(raw[1], -v.lim, v.lim)];
        let off = geom::norm(geom::sub(raw, spot));
        // nearer the camera than the enemy its stones would stand in front of it, beside it they would be seen edge on
        let low = geom::dot(u, D).max(0.0) + 0.6 * geom::dot(u, U).abs();
        // from the side the last row came from: the next one comes from another
        let again = if came.is_some_and(|c| geom::dot(c, u) > 0.5) {
            1.0
        } else {
            0.0
        };
        // in a corner there is no way out for it
        let corner = if spot[0].abs() > v.lim - 0.6 && spot[1].abs() > v.lim - 0.6 {
            1.0
        } else {
            0.0
        };
        // the way round to it, and not through the enemy
        let round = geom::norm(geom::sub(spot, v.me));
        let through = (0.4 - geom::dot(unit(me), u)).max(0.0);
        let score = 2.2 * off + 0.8 * low + 0.35 * round + 0.9 * through + 1.5 * again + 0.8 * corner;
        if best.is_none_or(|(b, _)| score < b) {
            best = Some((score, spot));
        }
    }
    let spot = best.map_or(v.me, |(_, q)| q);
    let to = geom::sub(spot, v.me);
    let gap = geom::norm(to);
    let w = Want {
        dir: if gap > 0.05 { unit(to) } else { v.tg },
        pace: clamp(0.25 + 1.3 * gap, 0.25, 2.0),
        turn: 480.0,
        accel: 14.0,
        ropes: true,
    };
    Some(blocks::dodge(f, k, v, w))
}

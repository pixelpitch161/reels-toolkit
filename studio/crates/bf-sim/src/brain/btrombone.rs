//! BASS TROMBONE, a fighter born reworked (design: `docs/studio/2026-12-22-bass-trombone-design.md`): the Stone Guest,
//! the politest fighter in the ring, arranging your funeral while you are still fighting. Everything it uses is one
//! moonlit marble.
//!
//! Its standard attack is **TOMBSTONES**, a bar long. On the bar's first beat the enemy's own grave starts to slide over
//! the floor after it ([`CHASE_V`] a second, from where the last one lay). [`LOCK`] beats later it locks, and a row of
//! gravestones shoots up from the ball to it, small to big; the ball stops and turns to marble (it takes a third of any
//! knock and does not dodge). [`TAP`] beats in, the ball taps the smallest stone, and each falls on the next, until on
//! beat [`HIT`] the biggest comes down on the grave and swats the enemy out ahead of it. A row that has been tapped falls
//! whatever happens to the ball; before the tap a hard hit cancels it. The row grows with the hits it lands ([`size`]),
//! and after two misses in a row the next grave is wider. If the enemy comes close while the grave is still loose, one
//! slab shoots up between them and is shouldered over a beat later.
//!
//! Its specials: CONDOLENCES. ([`wreath`]), MIND THE STEP. ([`monument`]) and LAST LAUGH! ([`laugh`]). They start on a
//! bar line, one at a time, after a tapped row has fallen ([`taken`]).
//!
//! Every landed row raises a gravestone outside the ropes (the picture's, from [`State::hits`], which `gs_fall` tells).
//!
//! Events: `gs_plot` (when it locks, taps and hits, where the grave starts x, y, its width and length, 1 if it is a
//! wide one); `gs_lock` (the grave's middle x, y, the row's way x, y, how many stones, the big one's width and height,
//! the first stone's distance back from the big one, 1 for a slab at the door, when it taps, when it hits); `gs_tap`;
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
pub const LOCK: f64 = 1.5;
pub const TAP: f64 = 2.0;
pub const HIT: f64 = 3.0;
/// How fast the loose grave slides after the enemy, a second.
pub const CHASE_V: f64 = 4.0;
/// How much of the time from the lock to the hit the grave runs ahead of the enemy.
const LEAD: f64 = 0.6;
/// The grave is this much longer than the big stone's foot is from its middle.
pub const GAP: f64 = 0.1;
/// How near the enemy sets off the slab at the door, how far from the ball it stands, and the beats until it falls.
const DOOR_NEAR: f64 = 1.75;
const DOOR_OFF: f64 = 0.8;
const DOOR_BEATS: f64 = 0.6;
/// An enemy that comes past faster than this (times the shared speed) does not stop at the door.
const DOOR_V: f64 = 1.6;
/// The slab at the door, wide and tall.
const DOOR_W: f64 = 1.6;
const DOOR_H: f64 = 1.5;
/// How far the big stone may twist toward the enemy as it falls (radians), and how much of a ball's radius counts as
/// under it, to its sides and past its top.
const TWIST: f64 = 0.26;
const BODY: f64 = 0.55;
/// What a wider grave adds, after this many misses in a row.
const WIDER: f64 = 0.5;
const UNLUCKY: usize = 2;
/// How much of a knock a marble ball takes.
const MARBLE: f64 = 0.33;
/// A boost above this cancels a row whose stones stand (or are about to).
const THROWN: f64 = 0.9;
/// The knock of the big stone and of the door's slab.
const KNOCK: f64 = 0.95;
const KNOCK_DOOR: f64 = 0.85;

/// Balance: every hit of its attacks times this, and what a hit on it counts (through the ball's `guard`).
pub(crate) const TUNE: f64 = 1.5;
const FRAIL: f64 = 1.6;
/// Damage: the row's by its size, the door's slab rising and falling.
const DMG: [f64; 3] = [6.4, 8.2, 10.4];
const DMG_DOOR_UP: f64 = 1.8;
const DMG_DOOR: f64 = 4.6;

/// The row's size after `hits` landed: which size, the big stone's width and height, how many stones.
pub fn size(hits: usize) -> (usize, f64, f64, usize) {
    match hits {
        0..=3 => (0, 1.6, 1.6, 3),
        4..=8 => (1, 1.8, 1.9, 4),
        _ => (2, 2.1, 2.3, 4),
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

/// How long the row of `n` stones may be, big stone to pebble, at least and at most.
fn lengths(n: usize) -> (f64, f64) {
    let m = (n - 1) as f64;
    (0.44 * m, 0.8 * m)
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
    /// Whether it is the single slab at the door.
    door: bool,
}

/// What a BASS TROMBONE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The row under way.
    row: Option<Row>,
    /// Where the last grave lay (the next one starts there).
    last: Option<V2>,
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
fn busy(f: &Fight, k: usize) -> bool {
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
        || s.wreath.as_ref().is_some_and(|w| w.closing(t))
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
    if f.winner.is_some() {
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
        door: false,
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
        ],
    );
    f.brain.btrombone[k].row = Some(row);
}

/// The grave locks and the row stands up: from the ball to it, its way from one to the other.
fn lock(f: &mut Fight, k: usize, row: &mut Row) {
    let lim = f.rules.a - 0.25;
    let me = f.balls[k].p;
    row.plot = [clamp(row.plot[0], -lim, lim), clamp(row.plot[1], -lim, lim)];
    let gap = geom::sub(row.plot, me);
    row.way = if geom::norm(gap) > 0.2 { unit(gap) } else { U };
    row.foot = geom::sub(row.plot, geom::scale(row.way, 0.5 * row.h + GAP));
    let room = geom::norm(geom::sub(row.foot, me)) - REACH;
    let (lo, hi) = lengths(row.n);
    row.len = clamp(room, lo, hi);
    row.phase = Phase::Set;
    f.brain.btrombone[k].last = Some(row.plot);
    standing(f, k, row);
}

/// Tells the picture where the row stands.
fn standing(f: &mut Fight, k: usize, row: &Row) {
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
            iv(i64::from(row.door)),
            fv(row.t_tap),
            fv(row.t_hit),
        ],
    );
}

/// The enemy came to the door: one slab shoots up between them, and stops it.
fn door(f: &mut Fight, k: usize, row: &mut Row) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    row.way = unit(geom::sub(f.balls[o].p, me));
    row.foot = geom::add(me, geom::scale(row.way, DOOR_OFF));
    (row.w, row.h, row.n, row.len, row.door) = (DOOR_W, DOOR_H, 1, 0.0, true);
    row.plot = geom::add(row.foot, geom::scale(row.way, 0.5 * row.h));
    row.phase = Phase::Set;
    row.t_lock = t;
    // it falls on a beat, a beat or a little more from now
    let k0 = ((t - f.rules.t_fight) / beat + DOOR_BEATS).ceil();
    row.t_hit = f.rules.t_fight + k0 * beat;
    row.t_tap = row.t_hit - 0.4 * beat;
    f.brain.btrombone[k].last = Some(row.plot);
    standing(f, k, row);
    if reachable(f, o) {
        let at = row.foot;
        if f.damage(k, o, DMG_DOOR_UP * TUNE, "doorstep", at, 0) {
            f.knock(o, row.way, 0.35);
        }
    }
}

/// Whether the enemy is under a stone that falls from `foot` along `way`, `w` wide and `h` tall.
fn under(f: &Fight, o: usize, foot: V2, way: V2, w: f64, h: f64) -> bool {
    let q = geom::sub(f.balls[o].p, foot);
    let (a, b) = (geom::dot(q, way), geom::dot(q, super::perp(way)));
    let pad = BODY * radius(f, o);
    a > -0.1 && a < h + pad && b.abs() < 0.5 * w + pad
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
        let (dmg, kind, kk) = if row.door {
            (DMG_DOOR, "doorstep", KNOCK_DOOR)
        } else {
            (DMG[row.which], "tombstone", KNOCK)
        };
        how = if f.damage(k, o, dmg * TUNE, kind, at, row.which as i64) {
            f.knock(o, way, kk);
            1
        } else {
            2
        };
    }
    let s = &mut f.brain.btrombone[k];
    if !row.door {
        if how == 1 {
            s.hits += 1;
            s.misses = 0;
        } else {
            s.misses += 1;
        }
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
    // a hold ends it before the tap, and so does a hard hit once it has locked (or that it still flies from then); the
    // loose grave slides on whatever happens to the ball
    let thrown = held(f, k)
        || crate::fight::stunned(f, k)
        || (f.balls[k].boost > THROWN && (row.phase == Phase::Set || t + 1e-9 >= row.t_lock));
    if thrown && row.phase != Phase::Falling {
        f.ev("gs_off", k as i64, Vec::<Value>::new());
        return;
    }
    if row.phase == Phase::Loose {
        // it slides to where the enemy will be, a good part of the way ahead
        let ahead = super::lead(f, f.balls[k].p, o, LEAD * (HIT - LOCK) * f.rules.beat);
        let lim = f.rules.a - 0.4;
        let to = geom::add(f.balls[o].p, ahead);
        let q = geom::sub([clamp(to[0], -lim, lim), clamp(to[1], -lim, lim)], row.plot);
        let d = geom::norm(q);
        if d > 1e-9 {
            row.plot = geom::add(row.plot, geom::scale(q, (CHASE_V * dt / d).min(1.0)));
        }
        let gap = geom::norm(geom::sub(f.balls[o].p, f.balls[k].p));
        let early = t < row.t_lock - 0.3 * f.rules.beat && t > row.t_lock - (LOCK - 0.4) * f.rules.beat;
        let calls = geom::norm(f.balls[o].v) < DOOR_V * f.rules.v;
        if gap < DOOR_NEAR && early && calls && reachable(f, o) {
            door(f, k, &mut row);
        } else if t + 1e-9 >= row.t_lock {
            lock(f, k, &mut row);
        }
    }
    if row.phase == Phase::Set {
        // it slides the last bit to the pebble (or to the slab) and leans on it
        f.brain.btrombone[k].steady = Some(MARBLE);
        let off = if row.door { DOOR_OFF } else { row.len + REACH };
        let spot = geom::sub(row.foot, geom::scale(row.way, off));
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
        if t + 1e-9 >= row.t_hit {
            fall(f, k, &row);
            return;
        }
    }
    f.brain.btrombone[k].row = Some(row);
}

/// How far from the enemy it likes to stand when the grave locks, for the row it will raise.
fn stand_off(s: &State) -> f64 {
    let (_, _, h, n) = size(s.hits);
    let (lo, hi) = lengths(n);
    REACH + 0.45 * lo + 0.55 * hi + 0.5 * h + GAP
}

/// How many spots round the enemy it weighs.
const SPOTS: usize = 24;

/// What a BASS TROMBONE wants for this step (`None`: the fighter is not one): while the grave is loose, a spot the row's
/// length from the enemy, beside it or further up the screen (a stone nearer the camera would hide the enemy), inside the
/// ropes and not across it; while its stones stand and fall, nothing: it is marble.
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
    let d = stand_off(s);
    let me = geom::sub(v.me, v.foe);
    let mut best: Option<(f64, V2)> = None;
    for i in 0..SPOTS {
        let a = dmath::TAU * i as f64 / SPOTS as f64;
        let u = [dmath::cos(a), dmath::sin(a)];
        let raw = geom::add(v.foe, geom::scale(u, d));
        let spot = [clamp(raw[0], -v.lim, v.lim), clamp(raw[1], -v.lim, v.lim)];
        let off = geom::norm(geom::sub(raw, spot));
        // nearer the camera than the enemy: its stones would stand in front of it
        let low = geom::dot(u, D).max(0.0);
        // the way round to it, and not through the enemy
        let round = geom::norm(geom::sub(spot, v.me));
        let through = (0.4 - geom::dot(unit(me), u)).max(0.0);
        let score = 2.2 * off + 1.6 * low + 0.35 * round + 0.9 * through;
        if best.is_none_or(|(b, _)| score < b) {
            best = Some((score, spot));
        }
    }
    let spot = best.map_or(v.me, |(_, q)| q);
    let to = geom::sub(spot, v.me);
    let gap = geom::norm(to);
    let w = Want {
        dir: if gap > 0.05 { unit(to) } else { v.tg },
        pace: clamp(0.25 + 1.1 * gap, 0.25, 1.35),
        turn: 480.0,
        accel: 7.0,
        ropes: true,
    };
    Some(blocks::dodge(f, k, v, w))
}

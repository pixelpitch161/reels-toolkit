//! CIMBASSO, the 51st fighter (brainstorm of Dec 22, 2026): the fighter whose set falls down. It spent its first
//! century in an opera pit in front of painted houses and the last forty years in film studios; its attack is what
//! both are made of, painted house fronts that fall flat, and its one rule is the oldest joke about them: **the house
//! falls on you, unless you stand where the open window lands.**
//!
//! Its standard attack is **HOUSE DOWN**, four beats long, the whole fight ([`Front`]):
//! - 0: a front flips up out of the floor between it and the enemy; the picture paints its shadow, with the window's
//!   lit square in it, where the front will land;
//! - 0 to [`BLOW`]: it drives the front ahead of it at the enemy (the front pushes an enemy it meets, [`press`]);
//! - [`BLOW`]: it plants itself and blows, and from here nothing steers the front;
//! - [`SLAM`]: the front lies flat. An enemy under the wood takes the big hit and is thrown on past the roof; one that
//!   stands in the window is spared, and half a beat later the shutters clap on it ([`CLAP`]), a nip.
//!
//! It always stands behind the window, so it sees where it is going and the enemy has to be beside its line; about one
//! front in five is lined up on the enemy itself, which is then spared ([`SPARED`]). Every hit that lands makes the
//! next house taller ([`KINDS`]). Every fourth front hangs half way and needs a second note ([`HANG`]). Knocked
//! hard (or dazed) before it blows, the front falls the wrong way, over the cimbasso, which stands in the window: no
//! harm done, a turn lost.
//!
//! An enemy that has slipped in close, on its own side of the front, gets the oldest gag there is: the cimbasso breathes
//! IN, and the house comes down over both of them, with the window round the cimbasso.
//!
//! A front falls one of six ways ([`WAYS`]): up or down the screen, or along one of the ropes. Never straight across
//! it, where the ring camera (58 degrees down) would see it as a line.
//!
//! Its level 2 special is MIND THE GLASS ([`glass`]), its level 3 special WRONG DOOR ([`doors`]), its low-HP special
//! FULL HOUSE ([`house`]). They go one at a time and the fronts rest while one runs.
//!
//! Events (its own): `cs_up` (house, way x, y, window across, up, 1 hangs, 1 night, count); `cs_blow` (base x, y, 1 if
//! it hangs, 1 if it is pulled over); `cs_toot` (the second note); `cs_slam` (0 missed, 1 hit, 2 spared, where the enemy stands across, up,
//! its x, y); `cs_clap` (x, y, 1 if it hurt); `cs_wrong` (base x, y); `cs_off` (it folds down for a special). Hits:
//! `house`, `shutter`.

use bf_core::event::Value;

use super::blocks::View;
use super::{Want, clamp, tells, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod doors;
pub mod glass;
pub mod house;

/// The fighter.
pub const NAME: &str = "CIMBASSO";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame).
pub const U: V2 = [S2, -S2];
/// Toward the camera, on the floor.
pub const D: V2 = [S2, S2];

/// The ways a front can fall: up the screen, up along either far rope, down the screen, down along either near rope.
pub const WAYS: [V2; 6] = [[-S2, -S2], [-1.0, 0.0], [0.0, -1.0], [S2, S2], [1.0, 0.0], [0.0, 1.0]];

/// One of the houses its fronts are painted as: its half width and its height, in ring units (it lies that long).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub half: f64,
    pub tall: f64,
}

/// The houses, shortest first: cottage, town house, saloon, tenement, castle, palace.
pub const KINDS: [Kind; 6] = [
    Kind { half: 1.75, tall: 3.5 },
    Kind { half: 1.75, tall: 3.9 },
    Kind { half: 2.0, tall: 3.8 },
    Kind { half: 1.8, tall: 4.6 },
    Kind { half: 2.0, tall: 4.6 },
    Kind { half: 2.15, tall: 5.1 },
];
/// The window: half its width and half its height.
pub const HOLE_W: f64 = 0.9;
pub const HOLE_H: f64 = 1.02;
/// How far ahead of the ball's centre the foot of a standing front is.
pub const REACH: f64 = 1.3;

/// Beats from a front's CLACK to its blow, to its slam, to the shutters' clap and to its falling through the floor.
pub const BLOW: f64 = 2.0;
pub const SLAM: f64 = 3.0;
pub const CLAP: f64 = 3.5;
pub const GONE: f64 = 4.0;
/// An enemy nearer than this is not driven: the front is pulled down over both of them.
const CLOSE: f64 = 2.4;
/// A front that hangs: it is blown over at this beat, hangs half way, and goes at the second note.
pub const HANG: f64 = 1.0;
pub const TOOT: f64 = 2.5;
/// Beats a front takes to fall the wrong way.
pub const WRONG: f64 = 0.8;
/// Which front of every four hangs, and which of every five is lined up on the enemy.
const HANGS: usize = 3;
pub const SPARED: usize = 4;

/// Damage: a house (and what each size more adds), the shutters.
const DMG_HOUSE: f64 = 18.5;
const DMG_TALLER: f64 = 1.0;
const DMG_CLAP: f64 = 3.5;
/// The house's knock.
const KNOCK_HOUSE: f64 = 1.1;
/// How much of the enemy must be under the wood (its centre may be this far outside), and how far from the window's
/// edges its centre may be and still be in it.
const UNDER: f64 = 0.28;
const INSIDE: f64 = 0.12;
/// Beats before the slam that the enemy sees where the front will land.
const TOLD: f64 = 0.55;
/// A boost above this knocks the front over the wrong way.
const KNOCKED: f64 = 1.2;
/// It puts a front up only with its boost below this.
const STEADY: f64 = 0.6;
/// How frail it is: every hit on it counts this many times (through the ball's `guard`).
pub(crate) const FRAIL: f64 = 1.7;

/// Where a front is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Standing, driven ahead of the cimbasso.
    Drive,
    /// Blown: falling (or hanging half way) where it was left.
    Fall,
    /// Flat on the floor.
    Flat,
    /// Falling the wrong way, over the cimbasso.
    Wrong,
}

/// A house front.
#[derive(Clone, Debug)]
pub struct Front {
    /// When it came up.
    pub t0: f64,
    /// Which of [`KINDS`].
    pub kind: usize,
    /// The way it falls, and across it (to the right on the screen).
    pub u: V2,
    pub e: V2,
    /// The window's centre: across from the middle of the front, and up it.
    pub hole: V2,
    /// Whether it hangs half way.
    pub hang: bool,
    /// Pulled over instead of blown over: it falls back over the cimbasso ([`Front::u`] is turned round then).
    pub back: bool,
    /// Where across from the cimbasso's line, and up the front, it wants the enemy.
    want: V2,
    pub phase: Phase,
    /// The middle of its foot, once it no longer moves with the cimbasso.
    pub base: V2,
    /// Whether the enemy has been told; the second note blown; the shutters due on a spared enemy.
    told: bool,
    tooted: bool,
    clap: bool,
}

/// What a CIMBASSO remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The front that is up, falling or lying.
    pub front: Option<Front>,
    /// Fronts put up so far, and houses that have landed on the enemy.
    count: usize,
    landed: usize,
    /// The way the last front fell.
    last: usize,
    /// The beat the next front goes up on, until the step after it: a special that starts on that beat goes first.
    due: Option<f64>,
    /// The last front fell the wrong way: it has a good grip of this one, and no knock topples it.
    grip: bool,
    /// Its specials under way.
    glass: Option<glass::Glass>,
    doors: Option<doors::Doors>,
    house: Option<house::House>,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a CIMBASSO.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// A point of the ring frame in the screen's floor axes: across, toward the camera.
pub fn ud(p: V2) -> V2 {
    [geom::dot(p, U), geom::dot(p, D)]
}

/// The point of the ring frame at `(across, toward the camera)`.
pub fn at_ud(u: f64, d: f64) -> V2 {
    geom::add(geom::scale(U, u), geom::scale(D, d))
}

/// Across a front that falls along `u`: to the right on the screen.
pub fn across(u: V2) -> V2 {
    let e = super::perp(u);
    if geom::dot(e, U) < 0.0 { geom::scale(e, -1.0) } else { e }
}

/// `p` held inside `lim` of the middle, on both axes.
fn hold(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// The house after `landed` hits: each one taller than the last, then the three tallest in turn.
pub fn kind_after(landed: usize) -> usize {
    if landed < KINDS.len() {
        landed
    } else {
        3 + (landed - KINDS.len()) % 3
    }
}

/// The window of front number `count` painted as `kind`: left, right, middle in turn, low or high.
pub fn window(count: usize, kind: usize) -> V2 {
    let k = KINDS[kind];
    let side = k.half - HOLE_W - 0.24;
    let hu = [-side, side, 0.0, side, -side][count % 5];
    let low = HOLE_H + 0.42;
    let high = (k.tall - HOLE_H - 0.95).min(2.35).max(low);
    let hv = if count % 3 == 1 {
        high
    } else {
        low + 0.25 * (high - low)
    };
    [hu, hv]
}

/// Whether something else has hold of fighter `k` (swallowed, grabbed, pinned, in pieces, rewinding).
fn taken_hold(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Whether something besides a hold drives fighter `o` now: a hop, a step, a strut, a dive or a flight of its own,
/// anchored, grabbed, in pieces or rewinding.
fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.air
        || b.walking
        || b.smashed > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether nothing else drives fighter `o` now: not held either.
fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o)
}

/// Takes hold of the enemy: the fight no longer moves it, nothing clashes with it, and it starts no attack.
fn take(f: &mut Fight, o: usize) {
    let b = &mut f.balls[o];
    b.held = true;
    b.boost = 0.0;
    b.v = geom::scale(U, 1e-3);
}

/// Puts the held enemy at `p`, dazed until just after it is let go.
fn carry(f: &mut Fight, o: usize, p: V2) {
    let b = &mut f.balls[o];
    b.p = p;
    b.stun = b.stun.max(0.05);
}

/// Lets the enemy go: the fight moves it again, at the shared speed along `way`.
fn release(f: &mut Fight, o: usize, way: V2) {
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.held = false;
    b.stun = 0.0;
    let way = if geom::norm(way) > 1e-9 { unit(way) } else { U };
    b.v = geom::scale(way, v);
}

/// Puts the cimbasso itself at `p`, inside the ropes: a dash of its own (nothing clashes with it and no knock moves it
/// on the way).
fn dash(f: &mut Fight, k: usize, p: V2) {
    let lim = f.rules.a - radius(f, k);
    let b = &mut f.balls[k];
    b.air = true;
    b.boost = 0.0;
    b.p = hold(p, lim);
}

/// The end of its dash: the fight moves it again.
fn land(f: &mut Fight, k: usize, way: V2) {
    let v = f.rules.v;
    let b = &mut f.balls[k];
    b.air = false;
    b.v = geom::scale(if geom::norm(way) > 1e-9 { unit(way) } else { U }, 0.2 * v);
}

/// Where fighter `k` expects its enemy `secs` from now: one in the middle of a hop comes down where the hop ends.
fn ahead(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    let hop = f.tiptoe.hop[o].as_ref().map(|h| h.p1);
    if let Some(p) = hop.or(f.kettles.hop[o].as_ref().map(|h| h.p1)) {
        return p;
    }
    geom::add(f.balls[o].p, super::lead(f, f.balls[k].p, o, secs))
}

/// `x` from 0 to 1, slow at both ends.
fn ease(x: f64) -> f64 {
    let x = clamp(x, 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn mix(a: V2, b: V2, x: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), x))
}

/// On the way round `c` from `from` to the point `r` from `c` along `to` (a unit vector), `x` of it done: it never
/// passes through `c`.
fn swing(from: V2, c: V2, to: V2, r: f64, x: f64) -> V2 {
    use bf_core::dmath;
    let rel = geom::sub(from, c);
    let (r0, a0) = (geom::norm(rel).max(0.05), dmath::atan2(rel[1], rel[0]));
    let turn = geom::wrap(dmath::atan2(to[1], to[0]) - a0);
    let a = a0 + turn * x;
    let d = r0 + (r - r0) * x;
    geom::add(c, [d * dmath::cos(a), d * dmath::sin(a)])
}

/// The side of an enemy at `c` to meet it from, as a unit vector: `to`, or, where a cimbasso `r` from it on that side
/// would stand out over the ropes (`lim`), the nearest one along them, on `from`'s side if `to` favours neither.
fn open_side(from: V2, c: V2, to: V2, r: f64, lim: f64) -> V2 {
    let mut q = geom::add(c, geom::scale(to, r));
    for ax in 0..2 {
        if q[ax].abs() > lim {
            q[ax] = lim.copysign(q[ax]);
            let along = 1 - ax;
            let off = q[ax] - c[ax];
            let reach = (r * r - off * off).max(0.0).sqrt();
            let lean = if to[along].abs() > 0.05 {
                to[along]
            } else {
                from[along] - c[along]
            };
            let beside = c[along] + reach.copysign(lean);
            // (in a corner there is only one way along)
            q[along] = if beside.abs() > lim {
                c[along] - reach.copysign(lean)
            } else {
                beside
            };
        }
    }
    unit(geom::sub(q, c))
}

/// Whether one of its specials is under way.
pub fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.cimbasso[k];
    s.glass.is_some() || s.doors.is_some() || s.house.is_some()
}

/// Whether a special of either fighter's is under way: against its double, one of the two waits in the wings. (Both
/// running at each other would each aim at where the other just went, further off with every step.)
fn onstage(f: &Fight) -> bool {
    busy(f, 0) || busy(f, 1)
}

/// Whether a front of its is falling, or has just landed.
fn falling(f: &Fight, k: usize) -> bool {
    let t = f.t;
    let beat = f.rules.beat;
    f.brain.cimbasso[k].front.as_ref().is_some_and(|w| match w.phase {
        Phase::Drive => false,
        Phase::Fall => true,
        Phase::Flat => w.clap || t + 1e-9 < w.t0 + CLAP * beat,
        Phase::Wrong => t + 1e-9 < w.t0 + WRONG * beat,
    })
}

/// `fire`'s branch for the CIMBASSO: its three specials; says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    match ab.kind {
        AbilityKind::MindGlass if !onstage(f) => glass::start(f, k),
        AbilityKind::WrongDoor if !onstage(f) => doors::start(f, k),
        AbilityKind::FullHouse if !onstage(f) => house::start(f, k),
        AbilityKind::MindGlass | AbilityKind::WrongDoor | AbilityKind::FullHouse => {}
        _ => return false,
    }
    true
}

/// Whether its special `ab` cannot start now: they go one at a time ([`onstage`]), not while a house falls, and only
/// with nothing else holding either fighter; it then waits for a later beat.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    on(f, k)
        && matches!(
            ab.kind,
            AbilityKind::MindGlass | AbilityKind::WrongDoor | AbilityKind::FullHouse
        )
        && (onstage(f) || falling(f, k) || taken_hold(f, k) || stunned(f, k) || !free(f, 1 - k))
}

/// The front that is up folds down again, for a special.
fn fold(f: &mut Fight, k: usize) {
    if let Some(w) = f.brain.cimbasso[k].front.take()
        && w.phase == Phase::Drive
    {
        f.ev("cs_off", k as i64, vec![]);
    }
}

/// The fighter's beat: with no front up, its feet under it and no special running, it puts the next one up, on the
/// second or the fourth beat of a bar, so that its houses land on the strong beats.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    let t = f.t;
    let b = f.rules.beat;
    if kb.rem_euclid(2) != 1 || busy(f, k) || taken_hold(f, k) || stunned(f, k) || f.balls[k].boost > STEADY {
        return;
    }
    if f.brain.cimbasso[k]
        .front
        .as_ref()
        .is_some_and(|w| t + 1e-9 < w.t0 + GONE * b)
        || f.winner.is_some()
    {
        return;
    }
    f.brain.cimbasso[k].due = Some(t);
}

/// The step after a beat [`beat`] chose: the front goes up, unless a special started on that beat.
fn due_step(f: &mut Fight, k: usize) {
    let Some(t0) = f.brain.cimbasso[k].due.filter(|&d| f.t > d + 1e-9) else {
        return;
    };
    f.brain.cimbasso[k].due = None;
    if !busy(f, k) && !taken_hold(f, k) {
        put_up(f, k, t0);
    }
}

/// Puts a front up, as of the beat at `t0`: which house, which way it will fall, where its window is and where it
/// wants the enemy.
fn put_up(f: &mut Fight, k: usize, t0: f64) {
    let (count, landed, last) = {
        let s = &f.brain.cimbasso[k];
        (s.count, s.landed, s.last)
    };
    let kind = kind_after(landed);
    let house = KINDS[kind];
    let hole = window(count, kind);
    let hang = count % 4 == HANGS;
    // the wood beside the window: where across from its own line it wants the enemy, on the wider side
    let spare = count % 5 == SPARED;
    let side = if hole[0] <= 0.0 {
        (hole[0] + HOLE_W + house.half) / 2.0 - hole[0]
    } else {
        (hole[0] - HOLE_W - house.half) / 2.0 - hole[0]
    };
    let lim = f.rules.a - radius(f, k);
    let (me, foe) = (f.balls[k].p, ahead(f, k, 0.5));
    // an enemy this close would only slip round behind the front: it stands beside it instead, and pulls the house
    // down over them both
    let close = !spare && geom::norm(geom::sub(foe, me)) < CLOSE;
    let mut best: Option<(f64, usize, V2)> = None;
    for (i, &u) in WAYS.iter().enumerate() {
        let e = across(u);
        for s in [side, -side] {
            if s != side && hole[0].abs() > 0.05 {
                continue;
            }
            let want = if spare {
                [0.0, hole[1]]
            } else if close {
                [s, -REACH - 0.35]
            } else {
                [s, house.tall * 0.52]
            };
            let spot = stand(foe, u, e, want);
            let kept = hold(spot, lim);
            // the ground to cover, what the ropes would keep it from, and a foot of the front out over the ropes; not
            // the same way twice running
            let foot = foot(kept, u, e, hole);
            let out = (foot[0].abs().max(foot[1].abs()) - f.rules.a).max(0.0);
            let cost = geom::norm(geom::sub(kept, me))
                + 2.5 * geom::norm(geom::sub(kept, spot))
                + 1.5 * out
                + if i == last { 0.8 } else { 0.0 };
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, i, want));
            }
        }
    }
    let Some((_, i, want)) = best else {
        return;
    };
    let u = WAYS[i];
    let night = f.balls[k].hp < 0.5 * f.rules.hp;
    let s = &mut f.brain.cimbasso[k];
    s.count += 1;
    s.last = i;
    s.front = Some(Front {
        t0,
        kind,
        u,
        e: across(u),
        hole,
        hang,
        back: false,
        want,
        phase: Phase::Drive,
        base: me,
        told: false,
        tooted: false,
        clap: false,
    });
    f.ev(
        "cs_up",
        k as i64,
        vec![
            iv(kind as i64),
            fv(u[0]),
            fv(u[1]),
            fv(hole[0]),
            fv(hole[1]),
            iv(i64::from(hang)),
            iv(i64::from(night)),
            iv(count as i64),
        ],
    );
}

/// Where the cimbasso stands to have an enemy at `foe` under the point `want` of its front (across from its line, up
/// the front).
fn stand(foe: V2, u: V2, e: V2, want: V2) -> V2 {
    geom::sub(foe, geom::add(geom::scale(u, REACH + want[1]), geom::scale(e, want[0])))
}

/// The middle of the foot of a front standing before a cimbasso at `me`: it stands behind the window.
pub fn foot(me: V2, u: V2, e: V2, hole: V2) -> V2 {
    geom::add(me, geom::sub(geom::scale(u, REACH), geom::scale(e, hole[0])))
}

/// Where fighter `k`'s footwork wants to go while it drives a front or blows, or for its special (`None`: not a
/// cimbasso).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let go = |spot: V2, burst: f64| {
        let to = geom::sub(spot, v.me);
        let gap = geom::norm(to);
        Want {
            dir: if gap > 0.06 { unit(to) } else { v.u },
            pace: if gap > 0.06 {
                clamp(gap / 0.45, 0.15, burst)
            } else {
                0.03
            },
            turn: 720.0,
            accel: 12.0,
            ropes: true,
        }
    };
    let still = Want {
        dir: v.u,
        pace: 0.03,
        turn: 720.0,
        accel: 14.0,
        ropes: true,
    };
    if let Some(spot) = glass::stand(f, k, v) {
        return Some(go(spot, 1.6));
    }
    if let Some(spot) = doors::stand(f, k, v) {
        return Some(go(spot, 1.6));
    }
    if let Some(spot) = house::stand(f, k) {
        return Some(go(spot, 1.6));
    }
    let front = f.brain.cimbasso[k].front.as_ref();
    match front {
        Some(w) if w.phase == Phase::Drive => {
            // where the enemy will be when the front lands, as far as it can tell
            let left = (w.t0 + SLAM * v.beat - f.t).max(0.0);
            let foe = hold(ahead(f, k, 0.55 * left), v.foe_lim);
            Some(go(hold(stand(foe, w.u, w.e, w.want), v.lim), 1.7))
        }
        // under a house of its own it steps into the window
        Some(w) if w.phase == Phase::Fall && w.back => Some(go(on_floor(w.hole, w.base, w.u, w.e), 1.6)),
        Some(w) if w.phase == Phase::Fall => Some(still),
        // between two fronts it finds its distance again
        _ => Some(super::blocks::circle(v, 2.7, 0.8)),
    }
}

/// The front it drives pushes an enemy it meets on ahead of it.
fn press(f: &mut Fight, o: usize, base: V2, u: V2, e: V2, half: f64) {
    if !free(f, o) || stunned(f, o) {
        return;
    }
    let r = radius(f, o);
    let lim = f.rules.a - r;
    let rel = geom::sub(f.balls[o].p, base);
    let (side, along) = (geom::dot(rel, e), geom::dot(rel, u));
    if side.abs() < half + 0.3 * r && along < r && along > -0.35 * r {
        let to = geom::add(f.balls[o].p, geom::scale(u, r - along));
        f.balls[o].p = hold(to, lim);
    }
}

/// The fighter's step: its front driven, blown, falling, landing; its specials.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    // how much of a hit lands on it
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL;
    due_step(f, k);
    front_step(f, k);
    glass::step(f, k, dt);
    doors::step(f, k);
    house::step(f, k);
}

/// The front's step.
fn front_step(f: &mut Fight, k: usize) {
    let Some(mut w) = f.brain.cimbasso[k].front.take() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let at = |b: f64| w.t0 + b * beat - 1e-9;
    let house = KINDS[w.kind];
    match w.phase {
        Phase::Drive => {
            w.base = foot(f.balls[k].p, w.u, w.e, w.hole);
            let grip = f.brain.cimbasso[k].grip;
            if (f.balls[k].boost > KNOCKED && !grip) || stunned(f, k) || taken_hold(f, k) {
                // knocked off its feet: the front falls the wrong way, over it (never two running from knocks)
                w.phase = Phase::Wrong;
                w.t0 = t;
                f.brain.cimbasso[k].grip = true;
                f.ev("cs_wrong", k as i64, vec![fv(w.base[0]), fv(w.base[1])]);
            } else {
                press(f, o, w.base, w.u, w.e, house.half);
                if t >= at(if w.hang { HANG } else { BLOW }) {
                    w.phase = Phase::Fall;
                    f.brain.cimbasso[k].grip = false;
                    let foe = ahead(f, k, 0.7 * (w.t0 + SLAM * beat - t));
                    if pulls(on_front(foe, w.base, w.u, w.e), house, w.hole) {
                        w.back = true;
                        w.u = geom::scale(w.u, -1.0);
                    }
                    let data = vec![
                        fv(w.base[0]),
                        fv(w.base[1]),
                        iv(i64::from(w.hang)),
                        iv(i64::from(w.back)),
                    ];
                    f.ev("cs_blow", k as i64, data);
                }
            }
        }
        Phase::Fall => {
            if w.back {
                step_in(f, k, &w);
            }
            if w.hang && !w.tooted && t >= at(TOOT) {
                w.tooted = true;
                f.ev("cs_toot", k as i64, vec![]);
            }
            if !w.told && t >= at(SLAM - TOLD) {
                w.told = true;
                let shape = tells::Shape::Line {
                    p0: w.base,
                    u: w.u,
                    len: house.tall,
                    half: house.half,
                };
                tells::publish(f, k, shape, w.t0 + SLAM * beat);
            }
            if t >= at(SLAM) {
                w.phase = Phase::Flat;
                slam(f, k, &mut w);
            }
        }
        Phase::Flat => {
            if w.clap && t >= at(CLAP) {
                w.clap = false;
                let p = f.balls[o].p;
                let hurt = !taken_hold(f, o) && f.damage(k, o, DMG_CLAP, "shutter", p, 0);
                f.balls[o].stun = 0.0;
                f.ev("cs_clap", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(hurt))]);
            }
            if t >= at(GONE + 1.0) {
                return;
            }
        }
        Phase::Wrong => {
            if t >= at(WRONG + 1.0) {
                return;
            }
        }
    }
    f.brain.cimbasso[k].front = Some(w);
}

/// Under a house of its own the cimbasso steps into the window, and elbows out an enemy that stands there.
fn step_in(f: &mut Fight, k: usize, w: &Front) {
    let o = 1 - k;
    if taken_hold(f, k) || stunned(f, k) || f.balls[k].boost > KNOCKED {
        return;
    }
    let lim = f.rules.a - radius(f, k);
    let spot = hold(on_floor(w.hole, w.base, w.u, w.e), lim);
    let to = geom::sub(spot, f.balls[k].p);
    let gap = geom::norm(to);
    if gap > 1e-6 {
        let go = (3.2 * f.rules.dt).min(gap);
        f.balls[k].p = geom::add(f.balls[k].p, geom::scale(to, go / gap));
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let near = radius(f, k) + radius(f, o) + 0.02;
    let off = geom::sub(foe, me);
    let d = geom::norm(off);
    if d < near && free(f, o) {
        // out to the side with more wood, if it is not already well over there
        let side = if w.hole[0] <= 0.0 { w.e } else { geom::scale(w.e, -1.0) };
        let way = unit(geom::add(geom::scale(off, 1.0 / d.max(1e-6)), geom::scale(side, 0.6)));
        f.balls[o].p = hold(geom::add(me, geom::scale(way, near)), f.rules.a - radius(f, o));
    }
}

/// Where the enemy at `p` is on a front whose foot is at `base`: across from its middle, up it.
fn on_front(p: V2, base: V2, u: V2, e: V2) -> V2 {
    let rel = geom::sub(p, base);
    [geom::dot(rel, e), geom::dot(rel, u)]
}

/// The point of the floor under the point `q` (across, up) of a front that lies along `u`.
fn on_floor(q: V2, base: V2, u: V2, e: V2) -> V2 {
    geom::add(base, geom::add(geom::scale(e, q[0]), geom::scale(u, q[1])))
}

/// Whether a front is pulled over backwards: the enemy will be at `q` (across, up it as it stands), where blowing it
/// over would miss, on the cimbasso's own side of it.
fn pulls(q: V2, house: Kind, hole: V2) -> bool {
    let (under, open) = lies(q, house, hole);
    !under && !open && q[1] < 0.0
}

/// Whether a point of a front (across, up) lies under its wood, and whether it lies in its window.
fn lies(q: V2, house: Kind, hole: V2) -> (bool, bool) {
    let under = q[0].abs() < house.half + UNDER && q[1] > -UNDER && q[1] < house.tall + UNDER;
    let open = (q[0] - hole[0]).abs() < HOLE_W - INSIDE && (q[1] - hole[1]).abs() < HOLE_H - INSIDE;
    (under && !open, open)
}

/// The front lands: on the enemy, round it, or beside it.
fn slam(f: &mut Fight, k: usize, w: &mut Front) {
    let o = 1 - k;
    let house = KINDS[w.kind];
    let p = f.balls[o].p;
    let q = on_front(p, w.base, w.u, w.e);
    let (under, open) = match lies(q, house, w.hole) {
        // (pulled over, its window is taken: the cimbasso stands in it)
        (_, true) if w.back => (true, false),
        it => it,
    };
    // one in the middle of a hop is swept out of the air
    let reach = !taken_hold(f, o) && f.balls[o].dive.is_none();
    let how = if open && reach && !f.balls[o].air {
        // spared: it stands in the open window (well inside it), too surprised to move
        let r = radius(f, o);
        let (rw, rh) = ((HOLE_W - r).max(0.0), (HOLE_H - r).max(0.0));
        let c = [
            clamp(q[0], w.hole[0] - rw, w.hole[0] + rw),
            clamp(q[1], w.hole[1] - rh, w.hole[1] + rh),
        ];
        let to = on_floor(c, w.base, w.u, w.e);
        if free(f, o) {
            let lim = f.rules.a - r;
            f.balls[o].p = hold(to, lim);
            let daze = (CLAP - SLAM) * f.rules.beat + 0.02;
            f.balls[o].stun = f.balls[o].stun.max(daze);
        }
        w.clap = true;
        2
    } else if under && reach && f.damage(k, o, DMG_HOUSE + DMG_TALLER * w.kind as f64, "house", p, 0) {
        // it bursts up through the boards and is thrown on past the roof, away from the window
        let off = if q[0] >= w.hole[0] { 0.3 } else { -0.3 };
        f.knock(o, geom::add(w.u, geom::scale(w.e, off)), KNOCK_HOUSE);
        f.brain.cimbasso[k].landed += 1;
        1
    } else {
        0
    };
    let p = f.balls[o].p;
    f.ev(
        "cs_slam",
        k as i64,
        vec![iv(how), fv(q[0]), fv(q[1]), fv(p[0]), fv(p[1])],
    );
}

#[cfg(test)]
mod tests;

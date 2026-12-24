//! CONTRABASSOON's second form, its rework of Dec 23, 2026 (`docs/studio/2026-12-23-contrabassoon-rework-design.md`):
//! THE PLUMBER, the worst in the world. Every job it does makes it worse. A CONTRABASSOON fights this way in a rework
//! fight whose `forms` gives it form 2; form 1 (its starter, the U-BEND and its three abilities) stays as it was.
//!
//! - **LEFTY LOOSEY** ([`jobs`]): its pipe wrench shuts on the enemy, unscrews it, all gleams, and a column of water throws
//!   it into the ropes. Every job leaves a leak.
//! - **The leaks** ([`leaks`]): up to five stubs of pipe in the floor that turn after the enemy and shoot, each only on
//!   its own drip of the tune.
//! - **FISHBOWL** ([`bowl`], level 2, form 1's WATER KEY), **THERE'S YOUR PROBLEM** ([`bend`], level 3, form 1's HOT
//!   PIPES) and **ROYAL FLUSH** ([`flush`], below a quarter of its health, form 1's FIVE AND A HALF METRES): the roster
//!   keeps form 1's names, and `bf_core::roster::shown_move` shows these from form 2 on.
//!
//! **Its clock is the tune's**: a phrase of eight beats ([`phrase`]), counted from [`State::from`]. A job starts on beat
//! 0 and pops on beat 4; the leaks answer on 5, 5½, 7 and 7½.
//!
//! It is a hopper to the engine (`Ball::hopper`): its steps are its own ([`go`]), and it only slides when it is
//! knocked.
//!
//! Events of this file: `cf_pose` 30 a second (what it does ([`Does`]), where the wrench points, how far the jaws are
//! open, how far out they are, how high it is itself, how high the enemy is, how far the enemy has turned, what the
//! enemy does ([`Is`])); `cf_throw` (from x, y, the way x, y, how high, when it is down again, 1 off a column); `cf_skip`
//! (the leak, x, y, which skip); `cf_land` (the enemy's x, y). The rest is described in the parts: `cf_*` in [`jobs`]
//! and [`leaks`], `cfa_*`, `cfb_*`, `cfc_*` in the specials'.

use bf_core::dmath;
use bf_core::event::Value;

use super::{clamp, unit, voice};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::{drill, tiptoe, walk};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod bend;
pub mod bowl;
pub mod flush;
pub mod jobs;
pub mod leaks;
#[cfg(test)]
mod tests;

/// The fighter, and the form of it this is.
pub const NAME: &str = "CONTRABASSOON";
pub const FORM: i64 = 2;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen to the right, and down the screen toward the camera, in the ring's axes.
pub const X: V2 = [S2, -S2];
pub const Z: V2 = [S2, S2];

/// The balance: what every hit of its own is multiplied by, and how much of a hit lands on it.
pub(crate) const TUNE: f64 = 2.35;
const FRAIL: f64 = 1.3;
/// Some beats a knock dents it more than others: by up to this share either way. And no two of its own big blows are
/// alike: the least and the most of its share one does.
const DENT: f64 = 0.25;
const ROLL: [f64; 2] = [0.72, 1.28];

/// The middle of the shut jaws from the middle of its ball, and the furthest and the least it can hold them out.
pub const HOLD: f64 = 2.15;
pub const FAR: f64 = 2.6;
pub const NEAR: f64 = 1.45;
/// The beats of a phrase, and the beat of the fight its first one starts on (it has to walk there first).
pub const PHRASE: i64 = 8;
const FIRST: i64 = 4;
/// It is heavy: this much of a knock reaches it, and this much while it works. A boost above [`KNOCKED`] throws it off its
/// job. One hit of this share of full health makes the jaws let go.
const POISE: f64 = 0.5;
const BOLTED: f64 = 0.2;
const KNOCKED: f64 = 0.55;
const OUCH: f64 = 0.12;
const THROWN: f64 = 0.9;
/// Its pace (units a second): on the way to a job, otherwise.
const HURRY: f64 = 3.6;
const STROLL: f64 = 2.3;
/// Seconds of daze a held enemy is given each step (so it ends just after it is let go).
const DAZE: f64 = 0.05;
/// Beats between two specials.
const APART: f64 = 16.0;
/// How long the pipe waits for an enemy it can knock into it (beats).
const PATIENCE: f64 = 12.0;
/// A thrown enemy skips over a leak this near its way, this many times at most, this much faster each time.
const SKIP_NEAR: f64 = 0.62;
const SKIPS: i64 = 3;
const SKIP_ON: f64 = 1.12;
const DMG_SKIP: f64 = 1.6 * TUNE;

/// What it is doing (`cf_pose`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Does {
    /// Walks, the wrench on its shoulder.
    #[default]
    Walks = 0,
    /// The jaws are open and look for the enemy.
    Opens = 1,
    /// The jaws are shut on something.
    Holds = 2,
    /// Winds up for a swing, and swings.
    Winds = 3,
    Swings = 4,
    /// Its hands are off: it shrugs, or looks at what it has done.
    Shrugs = 5,
    /// Rides its own jet, and flies off it.
    Rides = 6,
    Leaps = 7,
    /// Pokes with the handle; pulls with the jaws.
    Jabs = 8,
    Yanks = 9,
    /// Has the crook of its instrument over the enemy, as a tap.
    Fills = 10,
    /// Looks into the bell; turns its back on it.
    Peers = 11,
    Leaves = 12,
    /// Hangs on the chain; leans over the hole.
    Hangs = 13,
    Leans = 14,
    /// Taps the floor.
    Taps = 15,
}

/// What the enemy does, as far as that is its doing (`cf_pose`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Is {
    /// Its own thing.
    #[default]
    Free = 0,
    /// In the jaws.
    Held = 1,
    /// Flying from a throw.
    Flies = 2,
    /// Stuck in a leak, like a cork.
    Corks = 3,
    /// On top of a column of water.
    Up = 4,
    /// Its ball is a fishbowl.
    Bowl = 5,
    /// Driven round by its own water.
    Round = 6,
    /// In the pipe.
    Piped = 7,
    /// Going round the bowl.
    Circles = 8,
    /// Down the drain.
    Gone = 9,
    /// Falling in from above.
    Falls = 10,
}

/// A flight of the enemy's that is its doing: up and down again between two times.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    t0: f64,
    t1: f64,
    /// How high it starts, and how much higher it gets.
    z0: f64,
    high: f64,
    skips: i64,
    /// The leak it was last on (it does not skip on that one again).
    last: i64,
    /// Whether it skips at all.
    skims: bool,
}

impl Flight {
    fn height(&self, t: f64) -> f64 {
        let u = clamp((t - self.t0) / (self.t1 - self.t0).max(1e-6), 0.0, 1.0);
        self.z0 * (1.0 - u * u) + 4.0 * self.high * u * (1.0 - u)
    }
}

/// What a CONTRABASSOON in this form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The beat its fight began on (beat number = time / beat - this), and the beat its phrases count from.
    k0: Option<i64>,
    pub from: i64,
    /// Whether a special that was due on a phrase's first beat did not get to start, and whether a FISHBOWL that came to
    /// nothing has been given again.
    missed: bool,
    again: bool,
    /// The ring's half side as the fight began.
    ring: f64,
    guard: f64,
    /// Its boost and its health a step ago, and the biggest hit since the last look.
    boost: f64,
    hp: f64,
    /// The wrench: where it points, how far the jaws are open, how far out they are.
    th: f64,
    jaw: f64,
    out: f64,
    does: Does,
    /// How high it is; how high the enemy is, how far it has turned, what it does.
    up: f64,
    foe_up: f64,
    foe_turn: f64,
    foe_is: Is,
    /// Where it has put the enemy it holds in this step ([`keep`]).
    put: Option<V2>,
    t_pose: f64,
    flight: Option<Flight>,
    jobs: jobs::Jobs,
    leaks: leaks::Leaks,
    bowl: Option<bowl::Bowl>,
    bend: Option<bend::Bend>,
    flush: Option<flush::Flush>,
    /// When its last special ended.
    t_done: f64,
    /// Beats the enemy was in its hands so far, for the tests.
    pub helpless: f64,
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn between(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

fn dist(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
}

/// The point of the ring at `x` across and `z` down the screen.
pub fn from_screen(x: f64, z: f64) -> V2 {
    geom::add(geom::scale(X, x), geom::scale(Z, z))
}

/// `p` kept `m` inside the ropes.
fn inside(f: &Fight, p: V2, m: f64) -> V2 {
    let lim = (f.rules.a - m).max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// Whether fighter `k` is a CONTRABASSOON in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == NAME
}

/// The time in beats since the fight began.
fn now(f: &Fight, k: usize) -> f64 {
    let k0 = f.brain.cfagott[k].k0.unwrap_or_default();
    (f.t + 1e-9) / f.rules.beat - k0 as f64
}

/// The time of beat `x` of the fight.
fn when(f: &Fight, k: usize, x: f64) -> f64 {
    (x + f.brain.cfagott[k].k0.unwrap_or_default() as f64) * f.rules.beat
}

/// Where its phrase is: 0 up to 8, in beats.
pub fn phrase(f: &Fight, k: usize) -> f64 {
    (now(f, k) - f.brain.cfagott[k].from as f64).rem_euclid(PHRASE as f64)
}

// ------------------------------------------------------------------ the enemy in its hands

/// Whether fighter `o` gets about by hops or steps (BASSOON, CONTRABASS, SOUSAPHONE, VOICE) and is on nothing bigger.
fn steps(f: &Fight, o: usize) -> bool {
    (tiptoe::is(f, o) || walk::is(f, o) || drill::is(f, o) || voice::on(f, o)) && f.stampede.stamp[o].is_none()
}

/// Whether it can take hold of fighter `o` now: nothing else holds or drives it. One that hops or walks on feet of its own
/// can be plucked out of its step ([`pluck`]).
fn takeable(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    let feet = b.air || b.walking || b.walker;
    !(b.held
        || b.grabbed
        || b.pinned
        || b.carried
        || feet && !steps(f, o)
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || super::piano::special(f, o)
        || rewinding(f, o))
}

/// Takes fighter `o` out of the hop or the step it is in, so that it stays where it is put.
fn pluck(f: &mut Fight, o: usize) {
    if !steps(f, o) || !(f.balls[o].air || f.balls[o].walking) {
        return;
    }
    f.tiptoe.hop[o] = None;
    f.walk.wstep[o] = None;
    let b = &mut f.balls[o];
    b.air = false;
    b.walking = false;
    if b.march.take().is_some() {
        f.ev("drill_off", o as i64, vec![]);
    }
}

/// Takes hold of the enemy `o`: until [`release`] the fight does not move it and nothing clashes with it.
fn seize(f: &mut Fight, o: usize) {
    pluck(f, o);
    let b = &mut f.balls[o];
    b.held = true;
    b.boost = 0.0;
    b.v = geom::scale(X, 1e-3);
}

/// Puts the held enemy at `p` for this step; `dazed`, it starts no attack of its own meanwhile.
fn carry(f: &mut Fight, o: usize, p: V2, dazed: bool) {
    let p = inside(f, p, radius(f, o));
    let beat = f.rules.beat;
    let dt = f.rules.dt;
    let s = &mut f.brain.cfagott[1 - o];
    s.helpless += dt / beat;
    s.put = Some(p);
    pluck(f, o);
    let b = &mut f.balls[o];
    b.held = true;
    b.p = p;
    if dazed {
        b.stun = b.stun.max(DAZE);
    }
}

/// The end of a step, before the abilities: whatever else has moved the enemy it holds, it is where the plumber put it. A
/// VIOLIN in its TREMOLO and a BARI SAX on its cable set their own feet, held or not: they were gone from the jaws and
/// out of the bowl, and got the POP all the same.
pub fn keep(f: &mut Fight) {
    for k in 0..2 {
        let Some(p) = f.brain.cfagott[k].put.take() else {
            continue;
        };
        let b = &mut f.balls[1 - k];
        if b.held && !b.grabbed && b.smashed <= 0.0 {
            b.p = p;
        }
    }
}

/// Lets the enemy `o` go along `way` at `speed` units a second: the fight moves it again. A speed above the shared one is a
/// knock's boost, so it flies until that has worn off, and its next rope is a slam if it is due one.
fn release(f: &mut Fight, o: usize, way: V2, speed: f64) {
    let v = f.rules.v;
    let way = if geom::norm(way) > 1e-9 { unit(way) } else { X };
    let boost = (speed / v - 1.0).max(0.0);
    let b = &mut f.balls[o];
    b.held = false;
    b.v = geom::scale(way, v * (1.0 + boost));
    b.boost = boost;
    if boost > super::pacing::SLAM_BOOST {
        super::pacing::flung(f, o);
    }
}

/// Throws the enemy: along `way` at `speed`, from `z0` high and `high` more, for `beats`.
#[allow(clippy::too_many_arguments)]
fn throw(f: &mut Fight, k: usize, way: V2, speed: f64, z0: f64, high: f64, beats: f64, last: i64, column: bool) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let at = f.balls[o].p;
    release(f, o, way, speed);
    let t1 = t + beats * beat;
    let s = &mut f.brain.cfagott[k];
    s.flight = Some(Flight {
        t0: t,
        t1,
        z0,
        high,
        skips: 0,
        last,
        skims: column,
    });
    s.foe_is = Is::Flies;
    let way = unit(way);
    f.ev(
        "cf_throw",
        k as i64,
        vec![
            fv(at[0]),
            fv(at[1]),
            fv(way[0]),
            fv(way[1]),
            fv(z0 + high),
            fv(t1),
            iv(i64::from(column)),
        ],
    );
}

/// Puts the enemy down where it is: from as high as it is now, without a throw.
fn drop_foe(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let z0 = f.brain.cfagott[k].foe_up;
    if f.balls[o].held && f.brain.cfagott[k].foe_is != Is::Free {
        let away = geom::sub(f.balls[o].p, f.balls[k].p);
        let v = f.rules.v;
        release(f, o, away, v);
    }
    let (t, beat) = (f.t, f.rules.beat);
    let s = &mut f.brain.cfagott[k];
    s.foe_is = Is::Free;
    s.flight = (z0.abs() > 0.05).then_some(Flight {
        t0: t,
        t1: t + 0.3 * beat,
        z0,
        high: 0.0,
        skips: SKIPS,
        last: -1,
        skims: false,
    });
}

/// The enemy's flight: it comes down, and on its way it skips over the leaks like a stone over a pond.
fn fly(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut fl) = f.brain.cfagott[k].flight else {
        return;
    };
    let (t, beat) = (f.t, f.rules.beat);
    let p = f.balls[o].p;
    if f.balls[o].held && f.brain.cfagott[k].foe_is != Is::Free {
        // something of its own has it again
        f.brain.cfagott[k].flight = None;
        return;
    }
    let near = f.brain.cfagott[k].leaks.near(p, SKIP_NEAR, fl.last);
    let low = t >= fl.t0 + 0.3 * (fl.t1 - fl.t0);
    if let Some((id, at)) = near
        && fl.skims
        && low
        && fl.skips < SKIPS
        && f.balls[o].boost > 0.35
        && takeable(f, o)
    {
        fl.skips += 1;
        fl.last = id;
        fl.t0 = t;
        fl.t1 = t + 0.62 * beat;
        fl.z0 = 0.0;
        fl.high = 1.1;
        f.brain.cfagott[k].flight = Some(fl);
        if f.damage(k, o, DMG_SKIP, "skip", p, fl.skips) {
            let b = &mut f.balls[o];
            b.boost = (b.boost * SKIP_ON).max(1.3);
        }
        f.ev("cf_skip", k as i64, vec![iv(id), fv(at[0]), fv(at[1]), iv(fl.skips)]);
        return;
    }
    let s = &mut f.brain.cfagott[k];
    if t + 1e-9 >= fl.t1 {
        s.flight = None;
        s.foe_up = 0.0;
        if s.foe_is == Is::Flies {
            s.foe_is = Is::Free;
        }
        f.ev("cf_land", k as i64, vec![fv(p[0]), fv(p[1])]);
        return;
    }
    s.foe_up = fl.height(t);
    if s.foe_is == Is::Flies {
        s.foe_turn += f.rules.dt / beat * 5.0;
    }
}

/// Whether the enemy is in the air from a throw of its, too high for a wrench or a jet.
fn aloft(f: &Fight, k: usize) -> bool {
    f.brain.cfagott[k].flight.is_some_and(|fl| fl.height(f.t) > 0.5)
}

/// Where the enemy will be `secs` from now, kept in the ring (a guess: most of its way, straight on).
fn guess(f: &Fight, o: usize, secs: f64) -> V2 {
    let b = &f.balls[o];
    let still = b.stun > 0.0 || b.held || b.hopper;
    let k = if still { 0.0 } else { 0.7 };
    // (a knock's boost wears off on the way)
    let far = secs.min(0.6);
    inside(f, geom::add(b.p, geom::scale(b.v, k * far)), radius(f, o))
}

/// What a big blow of `dmg` does this time.
fn rolled(f: &mut Fight, dmg: f64) -> f64 {
    dmg * f.rng.uniform(ROLL[0], ROLL[1])
}

// ------------------------------------------------------------------ its feet and its wrench

/// Whether something else has it: held, grabbed, pinned, in pieces, rewinding.
fn snatched(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.carried || b.smashed > 0.0 || b.shadow > 0.0 || rewinding(f, k)
}

/// Whether something keeps it from moving or acting: something has it, or it is stunned.
fn hindered(f: &Fight, k: usize) -> bool {
    snatched(f, k) || stunned(f, k)
}

/// Walks toward `to` at `speed`, a heavy step on every half beat, round the enemy and not through it. How far is left.
fn go(f: &mut Fight, k: usize, to: V2, speed: f64, dt: f64) -> f64 {
    let o = 1 - k;
    let me = f.balls[k].p;
    let to = inside(f, to, radius(f, k) + 0.03);
    let way = geom::sub(to, me);
    let left = geom::norm(way);
    if left < 0.02 {
        return left;
    }
    // it rocks from foot to foot
    let s = dmath::sin(now(f, k) * std::f64::consts::TAU);
    let pace = speed * (0.55 + 0.9 * s * s);
    let mut u = unit(way);
    // round the enemy
    let foe = f.balls[o].p;
    let q = geom::sub(foe, me);
    let d = geom::norm(q);
    let room = radius(f, o) + radius(f, k) + 0.3;
    if d < room + 0.5 && geom::dot(q, u) > 0.0 && left > 0.5 {
        let n = unit(q);
        let side = [-n[1], n[0]];
        let side = if geom::dot(side, u) >= 0.0 {
            side
        } else {
            geom::scale(side, -1.0)
        };
        let w = clamp((room + 0.5 - d) / 0.5, 0.0, 1.0);
        u = unit(geom::add(geom::scale(u, 1.0 - w), geom::scale(side, w)));
    }
    let p = geom::add(me, geom::scale(u, (pace * dt).min(left)));
    f.balls[k].p = inside(f, p, radius(f, k));
    left
}

/// Turns the wrench toward `a`, at most `rate` radians a second.
fn point(f: &mut Fight, k: usize, a: f64, rate: f64, dt: f64) {
    let s = &mut f.brain.cfagott[k];
    let d = geom::wrap(a - s.th);
    s.th = geom::wrap(s.th + clamp(d, -rate * dt, rate * dt));
}

/// Moves the jaws' opening and reach toward `jaw` and `out`.
fn jaws(f: &mut Fight, k: usize, jaw: f64, out: f64, dt: f64) {
    let s = &mut f.brain.cfagott[k];
    let (dj, d_out) = (9.0 * dt, 9.0 * dt);
    s.jaw += clamp(jaw - s.jaw, -dj, dj);
    s.out += clamp(out - s.out, -d_out, d_out);
}

/// How wide the jaws must be for the enemy.
fn width(f: &Fight, k: usize) -> f64 {
    2.0 * radius(f, 1 - k)
}

// ------------------------------------------------------------------ the fight's side

/// Whether one of its specials is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.cfagott[k];
    s.bowl.is_some() || s.bend.is_some() || s.flush.is_some()
}

/// Whether fighter `k` has the enemy in hand in a special: the enemy's own specials wait until it lets go.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && special(f, k) && f.balls[1 - k].held
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
fn takes(kind: &AbilityKind) -> bool {
    matches!(
        kind,
        AbilityKind::WaterKey | AbilityKind::HotPipes | AbilityKind::PipeBox
    )
}

/// Whether the enemy has drawn the ring in (the SOPRILLO SAX's SMALL WORLD): there is no room for its pipe or its seat
/// until the ropes are back.
fn cramped(f: &Fight, k: usize) -> bool {
    f.rules.a < f.brain.cfagott[k].ring - 1e-6
}

/// Whether nothing but its own job stands in the way of a special on this beat. The pipe wants an enemy it can knock into
/// it, and waits [`PATIENCE`] beats for one; the other two make do with any.
fn open_for(f: &Fight, k: usize, slot: Option<usize>) -> bool {
    let s = &f.brain.cfagott[k];
    let over = f.winner.is_some() || f.balls.iter().any(|b| b.hp <= 0.0);
    let rested = slot.is_none() || f.t >= s.t_done + APART * f.rules.beat;
    let due = slot.and_then(|n| f.balls[k].ready[n]).unwrap_or(f.t);
    let long = f.t >= due + PATIENCE * f.rules.beat;
    let fits = slot != Some(1) || long || takeable(f, 1 - k) && !aloft(f, k);
    !over && rested && fits && !special(f, k) && !hindered(f, k) && !cramped(f, k) && s.k0.is_some()
}

/// The slot of a special that is due and may come next: the pipe's turn is before the second fishbowl.
fn next(f: &Fight, k: usize) -> Option<usize> {
    let b = &f.balls[k];
    let ripe = |slot: usize| b.ready[slot].is_some_and(|at| f.t >= at - 1e-6);
    let pipe = ripe(1) && open_for(f, k, Some(1));
    let first = b.level >= 3 && !b.used[1];
    if pipe {
        return Some(1);
    }
    (ripe(0) && !first && open_for(f, k, Some(0))).then_some(0)
}

/// Whether its special `ab` must wait for a later beat: they go one at a time, a few beats apart, and each starts only on
/// a bar's first beat between two jobs.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) || !takes(&ab.kind) {
        return false;
    }
    let n = phrase(f, k);
    // (an enemy that has it by the neck on every first beat has kept it from one: then the third will do)
    let bar = if f.brain.cfagott[k].missed { 2.0 } else { 4.0 };
    if (n + 0.02).rem_euclid(bar) >= 0.1 || f.brain.cfagott[k].jobs.busy() {
        return true;
    }
    match ab.kind {
        AbilityKind::PipeBox => !open_for(f, k, None),
        AbilityKind::HotPipes => next(f, k) != Some(1),
        _ => next(f, k) != Some(0),
    }
}

/// Whether one of its specials is due and could start on this beat but for a job: the job gives way.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    if !b.low_done && b.hp < f.rules.low_hp {
        return open_for(f, k, None);
    }
    next(f, k).is_some()
}

/// `fire`'s branch for this form: says whether it took the ability.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    if special(f, k) {
        // (only a stage direction of the workbench asks for a second one)
        return true;
    }
    jobs::give_way(f, k);
    f.brain.cfagott[k].missed = false;
    f.balls[k].boost = 0.0;
    f.brain.cfagott[k].boost = 0.0;
    match ab.kind {
        AbilityKind::WaterKey => bowl::start(f, k),
        AbilityKind::HotPipes => bend::start(f, k),
        AbilityKind::PipeBox => flush::start(f, k),
        _ => {}
    }
    true
}

/// A special is over: its phrases count from beat `x` on.
fn done(f: &mut Fight, k: usize, x: i64) {
    let t = f.t;
    let s = &mut f.brain.cfagott[k];
    s.t_done = t;
    s.from = x;
    s.up = 0.0;
    f.balls[k].air = false;
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.cfagott[k].ready {
        return;
    }
    f.balls[k].hopper = true;
    // it is heavy: a clash moves the other one
    f.balls[k].mass = Some(1.5);
    let (hp, ring) = (f.balls[k].hp, f.rules.a);
    let th = ang(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let s = &mut f.brain.cfagott[k];
    s.ready = true;
    s.hp = hp;
    s.ring = ring;
    s.th = th;
    s.jaw = 0.5;
    s.out = NEAR;
    s.guard = FRAIL;
    s.from = FIRST;
    s.t_done = f64::NEG_INFINITY;
}

/// The fighter's beat.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let n = (f.t / f.rules.beat).round() as i64 - kb;
    f.brain.cfagott[k].k0 = Some(n);
    f.brain.cfagott[k].guard = FRAIL * f.rng.uniform(1.0 - DENT, 1.0 + DENT);
    if special(f, k) {
        jobs::sit_out(f, k, kb);
    } else {
        jobs::beat(f, k, kb);
    }
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    if f.brain.cfagott[k].k0.is_none() {
        return;
    }
    f.balls[k].resting = true;
    f.balls[k].guard = f.brain.cfagott[k].guard;
    // how much of a knock reaches it
    let was = f.brain.cfagott[k].boost;
    let part = if f.brain.cfagott[k].jobs.grips() || special(f, k) {
        BOLTED
    } else {
        POISE
    };
    let b = &mut f.balls[k].boost;
    if *b > was + 0.05 {
        *b = was.max(*b * part);
    }
    f.brain.cfagott[k].boost = *b;
    let took = (f.brain.cfagott[k].hp - f.balls[k].hp).max(0.0) / f.rules.hp;
    f.brain.cfagott[k].hp = f.balls[k].hp;
    if f.winner.is_none() {
        fly(f, k);
        leaks::step(f, k, dt);
        bowl::step(f, k, dt);
        bend::step(f, k, dt);
        flush::step(f, k, dt);
        if !special(f, k) {
            // (while it still aims, a knock moves it and no more: the enemies that hit on every downbeat would never let it
            // begin)
            // with its jaws shut on something it holds on through a stun
            let gripping = f.brain.cfagott[k].jobs.grips();
            if gripping && (snatched(f, k) || f.balls[k].boost > THROWN || took >= OUCH) {
                jobs::drop(f, k);
            }
            if !hindered(f, k) || gripping && !snatched(f, k) {
                jobs::step(f, k, dt);
            }
        }
    }
    pose(f, k);
}

/// Tells the picture how it stands, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    let s = &mut f.brain.cfagott[k];
    if t < s.t_pose {
        return;
    }
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let data = vec![
        iv(s.does as i64),
        fv(s.th),
        fv(s.jaw),
        fv(s.out),
        fv(s.up),
        fv(s.foe_up),
        fv(s.foe_turn),
        iv(s.foe_is as i64),
    ];
    f.ev("cf_pose", k as i64, data);
}

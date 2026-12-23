//! BARITONE HORN's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-baritone-horn-rework-design.md`):
//! **THE TOREADOR**. Baritone, like the bullfighter in *Carmen*; horn, like the bull. It gets to be the one, and the enemy
//! gets to be the other: it wears the horns, it does the running, and it hits the ropes all by itself. A BARITONE HORN
//! fights this way in a rework fight whose `forms` gives it form 2; form 1 ([`crate::kinds::triad`]) and every fight without
//! `rework` keep the valve caps. A form is frozen once it is merged: a later rework is a form 3 beside this file.
//!
//! - **OLÉ!** (this file), its standard attack. One pass is one bar of its tune. It calls the enemy with its cape; on an even
//!   beat (LOCK) the enemy's feet are taken for two beats and a quarter: a gallop into the cape, an arc round the Baritone, the
//!   YANK, and the CRASH into the ropes on the note the horn left out. A ladder of twelve rungs ([`RUNGS`]): one up for every
//!   clean pass, each shorter, longer, blinder or ruder than the one before, until the twelfth tosses HIM and it begins
//!   again. A real blow between call and LOCK, and the pass is off ([`drop_pass`]); each drop makes him steadier.
//! - **POINT TAKEN** ([`fence`], level 2, form 1's INVERSION), **LOVE AT FIRST SIGHT** ([`bull`], level 3, SUSPENSION) and
//!   **THE ROSE** ([`rose`], below a quarter of its health, NOT A EUPHONIUM): the roster keeps form 1's names, and
//!   `bf_core::roster::shown_move` shows these from form 2 on. They start on an even beat between two passes.
//!
//! Its footwork ([`want`]): it strolls, a little behind the enemy as the camera sees it, and during a call it walks to where it
//! wants to stand. Whoever is led (the enemy in a pass, he himself at his place) is put where they belong after every step
//! of the engine ([`hold`]).
//!
//! The events are listed in the design. The damage numbers are points of 100 before [`TUNE`].

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::View;
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod bull;
pub mod fence;
pub mod rose;
#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "BARITONE HORN";
pub const FORM: i64 = 2;

/// Beats from LOCK: the enemy goes, it is in the cloth, the cloth lets go of it, it hits the ropes, it is free again (stuck in
/// a corner post a little longer), and the crowd has seen it.
pub const GO: f64 = 0.25;
pub const CLOTH: f64 = 1.0;
pub const YANK: f64 = 1.5;
pub const CRASH: f64 = 2.0;
const LOOSE: f64 = 2.25;
const LOOSE_POST: f64 = 2.75;
const OLE: f64 = 3.0;
/// Beats from LOCK until the enemy has him on its horns, until he lands, and until the next call.
const TOSSED: f64 = 1.0;
const LANDED: f64 = 3.0;
/// The rungs of the ladder.
pub const RUNGS: i64 = 12;
/// How far from the cloth's middle he stands, at least.
const BESIDE: f64 = 1.45;
/// The run's lengths, how short and how long the flight to the ropes may be.
const RUNS: [f64; 7] = [1.4, 1.7, 2.0, 2.3, 2.6, 2.9, 3.2];
const FLIGHT: (f64, f64) = (1.1, 3.5);
/// The furthest he steps to his place once the enemy runs.
const STEP: f64 = 2.0;
/// The enemy is a hugger under this gap between the two balls, and a whirl's hit comes at most once in so many beats.
const HUG: f64 = 0.4;
/// Damage on him (points of 100, before the handicaps) that spoils a call, and how much more it takes after each one spoilt.
const SPOIL: f64 = 7.0;
const STEADIER: f64 = 1.8;
/// Passes between two of its earned specials (one more after the bull: a chain of two, and the washing line).
const BETWEEN: i64 = 2;
/// Beats a special that is due may keep the next call waiting.
const PATIENCE: i64 = 8;
/// Whoever was let go in the middle of another move that has it catches up with that move no faster than this (ring
/// units a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// Seconds of daze given each step while the enemy is carried whole.
const DAZE: f64 = 0.05;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], every hit on it times [`FRAIL`],
/// each a little more or less by how good a day it is ([`might`], [`skin`]).
pub(crate) const TUNE: f64 = 2.25;
pub(crate) const FRAIL: f64 = 2.4;
/// What is left of a hit on him in a special: nobody aims at an audience.
const STAGED: f64 = 0.35;
const DMG_YANK: f64 = 1.5;
const DMG_CRASH: f64 = 3.0;
const DMG_DONG: f64 = 4.0;
const DMG_ALONE: f64 = 1.5;
const DMG_WHIRL: f64 = 1.0;
const DMG_HORNED: f64 = 5.0;
/// A pass the enemy began by itself.
const EAGER: f64 = 1.5;
/// How much harder or softer a hit can come out ([`sway`]).
const SWAY: f64 = 0.4;
/// A bullfighter has good days and bad ones: how much more his hits count on the best, and how much less hits on him.
const DAY: (f64, f64) = (0.25, 0.25);

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];

/// One rung: the beats of its call, how far round him the cape leads the enemy (quarter turns), a corner post at the end of it
/// if there can be one, and how much the run bends.
struct Rung {
    call: i64,
    turn: f64,
    post: bool,
    bend: f64,
}

/// Rung `n` (1 to [`RUNGS`]). A call of 0 beats: straight off the ropes again.
fn rung(n: i64) -> Rung {
    let (call, turn) = match n {
        1 => (2, 0.5),
        2 => (1, 0.0),
        3 => (1, 1.0),
        4 => (4, 0.5),
        5 => (1, 0.5),
        6 => (1, 0.5),
        7 => (4, 1.0),
        8 => (0, 0.0),
        9 => (0, 0.5),
        10 => (2, 1.0),
        11 => (1, 0.0),
        _ => (1, 0.5),
    };
    Rung {
        call,
        turn,
        post: n == 5,
        bend: if n == 6 { 0.55 } else { 0.0 },
    }
}

/// The way of one pass: from where the enemy is (`x0`) by `bend` to the cloth, round him to `a`, and out to the ropes at `e`.
#[derive(Clone, Copy, Debug)]
struct Lane {
    x0: V2,
    bend: V2,
    c: V2,
    /// His place beside it.
    p: V2,
    a: V2,
    e: V2,
    post: bool,
    /// Radians round him.
    turn: f64,
}

/// The enemy is being called.
#[derive(Clone, Copy, Debug)]
struct Call {
    /// The beat of LOCK, and its time.
    kb: i64,
    lock: f64,
    /// What has hit him since it began.
    hurt: f64,
}

/// A pass: the enemy is his.
#[derive(Clone, Copy, Debug)]
struct Pass {
    kb: i64,
    t0: f64,
    rung: i64,
    /// 0 called, 1 straight off the ropes, 2 nobody called it.
    kind: i64,
    /// 0 it goes as it should, 1 he is out of reach, 2 it has him on its horns.
    how: i64,
    lane: Lane,
    /// Where he stood at LOCK.
    from: V2,
    /// How many of the pass's moments have come.
    done: usize,
}

/// What he is doing.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    #[default]
    Stroll,
    Call(Call),
    Pass(Pass),
}

/// A special of his.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Fence,
    Bull,
    Rose,
}

/// Whoever is led: where, and whether its weapon is out of it too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a BARITONE HORN of this form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat.
    zero: Option<f64>,
    mode: Mode,
    /// The rung of the next pass (or of this one), how far it is in the twelfth's chain, and the clean passes so far.
    rung: i64,
    link: i64,
    pub passes: i64,
    /// The enemy wears the bell.
    bell: bool,
    /// The first beat at which it may call again.
    next: i64,
    /// Calls spoilt since the last pass that went as it should.
    spoilt: i64,
    /// How good a day it is, from -1 to 1.
    day: f64,
    /// Its own dice for the next lane, from -1 to 1: no two fights of the same two go alike.
    taste: f64,
    /// Where the enemy last hit the ropes.
    exit: Option<V2>,
    /// Where he wants to stand, and when he thought about it.
    stand: V2,
    t_plan: f64,
    t_whirl: f64,
    /// The crowd's shouts still to come: when, the rung.
    oles: Vec<(f64, i64)>,
    /// Passes a next earned special waits for, the last of the two, one that came at a bad moment, and the beats the next call
    /// has waited for one.
    owed: i64,
    earned: Option<Special>,
    pending: Option<Special>,
    waited: i64,
    foe: Option<Pin>,
    me: Option<Pin>,
    /// Where whoever it let go was a step ago, he himself and the enemy, and until when that matters ([`LEASH`]).
    leash: [Option<(V2, f64)>; 2],
    /// The heights the picture draws them at, which way the enemy's horns point, what it is doing.
    foe_z: f64,
    me_z: f64,
    foe_th: f64,
    foe_does: i64,
    /// When it last told the picture, how many of the fight's events it has read, and which way he faces.
    t_pose: f64,
    seen: usize,
    th: f64,
    fence: Option<fence::Fence>,
    bull: Option<bull::Bull>,
    rose: Option<rose::Rose>,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Numbers of an event.
fn fs(x: &[f64]) -> Vec<Value> {
    x.iter().map(|&v| fv(v)).collect()
}

fn lerp(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn angle(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn turned(v: V2, a: f64) -> V2 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}

fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

fn out_by(p: V2, lim: f64) -> f64 {
    (p[0].abs().max(p[1].abs()) - lim).max(0.0)
}

fn far(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
}

/// The point `x` across the screen and `y` toward the camera from the ring's middle.
fn seen_at(x: f64, y: f64) -> V2 {
    geom::add(geom::scale(U2, x), geom::scale(D2, y))
}

/// How far a ball at `p` can go along `u` until its middle is at the ropes.
fn to_rope(p: V2, u: V2, lim: f64) -> f64 {
    let mut d = f64::MAX;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            d = d.min((lim.copysign(u[ax]) - p[ax]) / u[ax]);
        }
    }
    d.max(0.0)
}

/// Whether fighter `k` is a BARITONE HORN in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether `kind` is one of this form's own three specials.
pub fn takes(kind: &AbilityKind) -> bool {
    special_of(kind).is_some()
}

fn special_of(kind: &AbilityKind) -> Option<Special> {
    match kind {
        AbilityKind::Inversion => Some(Special::Fence),
        AbilityKind::Suspension => Some(Special::Bull),
        AbilityKind::NotAEuphonium => Some(Special::Rose),
        _ => None,
    }
}

/// Whether something has hold of fighter `o` that nothing may take it from: a grab or a pin, a strut, a dive or a
/// flight, a smash or a rewind.
fn gripped(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether its own weapon moves fighter `o`'s feet: a hop, a step, a roll, an anchor. A bull goes where the cape is all the
/// same, and that weapon is out of it meanwhile.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether the enemy can be taken.
fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried
}

/// Whether the enemy has hold of fighter `k` itself, or leads it, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    (b.carried && f.brain.baritone[k].me.is_none()) || b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Whether enemy `o` is already reaching for him (a breath being drawn, a rush, a hold), or in a move that has its feet
/// (a VIOLIN on its string).
fn reaching(f: &Fight, o: usize) -> bool {
    f.brain.violin_sp[o].going()
        || f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Enemy `o` lets go of whatever its arms hold, or reach for.
fn hands_off(f: &mut Fight, o: usize) {
    if f.grapple.gr[o].is_some() {
        grapple::release(f, o, "sleep");
    }
}

/// Whether he is out of what he has begun: grabbed by somebody's arms, smashed or rewound. (A mere hold is not enough: where a
/// pass or a special puts him, there he is.)
fn torn_off(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Leads the enemy to `p`. If something of its own has moved it meanwhile, its weapon moves its feet, and stops with them.
fn take(f: &mut Fight, k: usize, p: V2, whole: bool) {
    let loose = footloose(f, 1 - k);
    let was = f.brain.baritone[k].foe;
    let b = &mut f.balls[1 - k];
    let whole = whole || loose || was.is_some_and(|q| q.whole || far(b.p, q.p) > 1e-6);
    b.carried = true;
    b.p = p;
    f.brain.baritone[k].foe = Some(Pin { p, whole });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.baritone[k];
    s.foe = None;
    s.foe_z = 0.0;
    s.foe_does = 0;
    s.leash[1] = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts him at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    f.brain.baritone[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// He is on his own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let (t, p) = (f.t, f.balls[k].p);
    let s = &mut f.brain.baritone[k];
    if s.me.take().is_none() {
        return;
    }
    s.me_z = 0.0;
    s.leash[0] = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.v = geom::scale(unit(to), 0.3 * v);
    b.boost = 0.0;
}

/// After every step's weapons: whoever is led is where the Baritone leads it. An enemy that something of its own moved
/// meanwhile has a weapon that moves its feet, and that stops too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        for (own, b) in [(0, k), (1, 1 - k)] {
            let Some((was, until)) = f.brain.baritone[k].leash[own] else {
                continue;
            };
            let (gap, most) = (geom::sub(f.balls[b].p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let s = &mut f.brain.baritone[k];
            let led = if own == 0 { s.me.is_some() } else { s.foe.is_some() };
            if led || f.t >= until {
                s.leash[own] = None;
                continue;
            }
            if d > most {
                f.balls[b].p = geom::add(was, geom::scale(gap, most / d));
            }
            f.brain.baritone[k].leash[own] = Some((f.balls[b].p, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.baritone[k];
            let Some(mut pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            let ball = &mut f.balls[b];
            if !own && far(ball.p, pin.p) > 1e-6 {
                pin.whole = true;
            }
            // (whatever its own move that ends meanwhile says)
            ball.carried = true;
            ball.p = pin.p;
            let n = geom::norm(ball.v);
            if n > 1e-9 {
                ball.v = geom::scale(ball.v, 1e-3 / n);
            }
            if pin.whole && !own {
                ball.stun = ball.stun.max(DAZE);
            }
            if !own {
                f.brain.baritone[k].foe = Some(pin);
            }
        }
    }
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.baritone[k].ready {
        return;
    }
    let seen = f.events.len();
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let (day, taste, me) = (f.rng.uniform(-1.0, 1.0), f.rng.uniform(-1.0, 1.0), f.balls[k].p);
    let s = &mut f.brain.baritone[k];
    s.ready = true;
    s.day = day;
    s.rung = 1;
    s.taste = taste;
    s.seen = seen;
    s.stand = me;
    s.t_pose = -1.0;
    s.t_plan = f64::NEG_INFINITY;
    s.t_whirl = f64::NEG_INFINITY;
    s.th = angle(to);
    s.foe_th = angle(geom::scale(to, -1.0));
}

/// Whether a special of his is under way.
fn special(s: &State) -> bool {
    s.fence.is_some() || s.bull.is_some() || s.rose.is_some()
}

/// Whether he strolls: no call, no pass and no special.
fn idle(s: &State) -> bool {
    matches!(s.mode, Mode::Stroll) && !special(s)
}

/// The beat of the fight the time is on, or was on last.
fn beat_now(f: &Fight, k: usize) -> i64 {
    let zero = f.brain.baritone[k].zero.unwrap_or(0.0);
    ((f.t - zero) / f.rules.beat + 1e-6).floor() as i64
}

/// The time of beat `kb`.
fn time_of(f: &Fight, k: usize, kb: i64) -> f64 {
    f.brain.baritone[k].zero.unwrap_or(0.0) + kb as f64 * f.rules.beat
}

/// The ring has its size (SOPRILLO SAX can shrink it, and then there is no room for a fence, a bull or a canvas).
fn room(f: &Fight) -> bool {
    f.rules.a > 2.9
}

/// Whether one of his specials is due: earned, and waiting for the end of the pass.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let s = &f.brain.baritone[k];
    let low = !b.low_done && b.hp < f.rules.low_hp;
    let earned = s.passes >= s.owed && b.ready.iter().flatten().any(|r| f.t + 1.5 * f.rules.beat >= *r);
    room(f) && (s.pending.is_some() || low || earned)
}

/// `fire`'s branch for him: POINT TAKEN ([`fence`]), LOVE AT FIRST SIGHT ([`bull`]) and THE ROSE ([`rose`]); says
/// whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = special_of(&ab.kind) else {
        return false;
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.baritone[k].zero.get_or_insert(zero);
    if !can_start(f, k) {
        // (only the first edition of the ground rules and the workbench's stage directions ask without [`taken`])
        f.brain.baritone[k].pending = Some(sp);
        return true;
    }
    start(f, k, sp);
    true
}

/// Whether a special can start now: on an even beat, between two passes, with both of them there.
fn can_start(f: &Fight, k: usize) -> bool {
    let on_even = f.brain.baritone[k].zero.is_some_and(|z| {
        let b = (f.t - z) / f.rules.beat;
        (b - b.round()).abs() < 0.2 && (b.round() as i64).rem_euclid(2) == 0
    });
    on_even
        && idle(&f.brain.baritone[k])
        && !lost(f, k)
        && !f.balls[k].carried
        && !stunned(f, k)
        && free(f, 1 - k)
        && !reaching(f, 1 - k)
        && room(f)
        && f.winner.is_none()
}

/// Starts special `sp`.
fn start(f: &mut Fight, k: usize, sp: Special) {
    let t0 = {
        let zero = f.brain.baritone[k].zero.unwrap_or(0.0);
        zero + ((f.t - zero) / f.rules.beat).round() * f.rules.beat
    };
    let s = &mut f.brain.baritone[k];
    s.pending = None;
    s.waited = 0;
    s.owed = s.passes + BETWEEN + i64::from(sp == Special::Bull);
    if sp != Special::Rose {
        s.earned = Some(sp);
    }
    hands_off(f, 1 - k);
    f.balls[1 - k].boost = 0.0;
    f.balls[1 - k].slow = 0.0;
    match sp {
        Special::Fence => fence::start(f, k, t0),
        Special::Bull => bull::start(f, k, t0),
        Special::Rose => rose::start(f, k, t0),
    }
}

/// Whether his special `ab` cannot start now: it is not the moment ([`can_start`]), or the other of the two is next.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = special_of(&ab.kind) else {
        return false;
    };
    let s = &f.brain.baritone[k];
    let both = f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r));
    !can_start(f, k)
        || s.pending.is_some_and(|p| p != sp)
        || (sp != Special::Rose && (s.passes < s.owed || (both && s.earned == Some(sp))))
}

/// Whether BARITONE HORN `k` stands where a pass or a special puts it: no cable drags it off its spot (it gives way).
pub fn stands(f: &Fight, k: usize) -> bool {
    on(f, k) && f.brain.baritone[k].me.is_some()
}

/// Whether BARITONE HORN `k` leads its enemy: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && (f.brain.baritone[k].foe.is_some() || special(&f.brain.baritone[k]))
}

// ------------------------------------------------------------------ the beats

/// The fighter's beat: it calls, and on an even beat it takes the enemy.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.baritone[k].zero.get_or_insert(zero);
    if f.winner.is_some() || special(&f.brain.baritone[k]) {
        return;
    }
    let even = kb.rem_euclid(2) == 0;
    match f.brain.baritone[k].mode {
        Mode::Pass(_) => {}
        Mode::Call(c) => {
            if kb >= c.kb {
                // (the ninth comes straight at him, called or not)
                lock(f, k, kb, if f.brain.baritone[k].rung == 9 { 2 } else { 0 });
            } else if even && charging(f, k) {
                lock(f, k, kb, 2);
            }
        }
        Mode::Stroll => {
            if kb < f.brain.baritone[k].next {
                return;
            }
            if due(f, k) && f.brain.baritone[k].waited < PATIENCE {
                f.brain.baritone[k].waited += 1;
                if even
                    && let Some(sp) = f.brain.baritone[k].pending
                    && can_start(f, k)
                {
                    start(f, k, sp);
                }
                return;
            }
            if lost(f, k) || stunned(f, k) {
                return;
            }
            if even && charging(f, k) && f.brain.baritone[k].link == 0 {
                lock(f, k, kb, 2);
                return;
            }
            // (whoever spoils long calls gets a short one)
            let s = &f.brain.baritone[k];
            let c = if s.spoilt > 0 { 1 } else { rung(s.rung).call.max(1) };
            if (kb + c).rem_euclid(2) == 0 {
                call(f, k, kb, c);
            }
        }
    }
}

/// Whether the enemy is coming at him by itself: its brain's dash, and near enough.
fn charging(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    let to = geom::sub(f.balls[k].p, f.balls[o].p);
    let d = geom::norm(to);
    f.brain.minds[o].mode == 2
        && free(f, o)
        && (1.7..4.2).contains(&d)
        && geom::dot(unit(f.balls[o].v), geom::div(to, d)) > 0.8
}

/// Shakes the cape: LOCK is `c` beats away.
fn call(f: &mut Fight, k: usize, kb: i64, c: i64) {
    let o = 1 - k;
    let lock = time_of(f, k, kb + c);
    let s = &mut f.brain.baritone[k];
    s.waited = 0;
    s.mode = Mode::Call(Call {
        kb: kb + c,
        lock,
        hurt: 0.0,
    });
    s.t_plan = f64::NEG_INFINITY;
    aim(f, k);
    let s = &f.brain.baritone[k];
    let mut data = vec![fv(lock), iv(c), iv(s.rung)];
    data.extend(fs(&s.stand));
    f.ev("bh_call", k as i64, data);
    // whoever hugs him gets the whole cape round the ears first
    let gap = geom::sub(f.balls[o].p, f.balls[k].p);
    let near = geom::norm(gap) < radius(f, k) + radius(f, o) + HUG;
    if near && f.t - f.brain.baritone[k].t_whirl > 3.0 * f.rules.beat {
        f.brain.baritone[k].t_whirl = f.t;
        let at = f.balls[o].p;
        let hit = free(f, o) && f.damage(k, o, DMG_WHIRL * might(f, k), "whirl", at, 0);
        if hit {
            f.knock(o, gap, 0.5);
        }
        let me = f.balls[k].p;
        f.ev("bh_whirl", k as i64, vec![fv(me[0]), fv(me[1]), iv(i64::from(hit))]);
    }
}

/// Where he wants to stand at LOCK, as far as he can tell by now.
fn aim(f: &mut Fight, k: usize) {
    let Mode::Call(c) = f.brain.baritone[k].mode else {
        return;
    };
    let (t, o) = (f.t, 1 - k);
    if t - f.brain.baritone[k].t_plan < 0.1 {
        return;
    }
    let me = f.balls[k].p;
    let secs = (c.lock - t).max(0.0);
    let ahead = geom::scale(super::lead(f, me, o, secs), 0.6);
    let foe = inside(geom::add(f.balls[o].p, ahead), f.rules.a - radius(f, o));
    let n = f.brain.baritone[k].rung;
    let to = plan(f, k, foe, me, n, 0).map(|(_, l)| l.p);
    let s = &mut f.brain.baritone[k];
    s.t_plan = t;
    if let Some(p) = to {
        s.stand = p;
    }
}

/// The best way for the enemy from `x0` on rung `n`, with him at `m0`, and what is wrong with it. `kind` 2: nobody
/// called it, it comes straight at him.
#[allow(clippy::too_many_lines)]
fn plan(f: &Fight, k: usize, x0: V2, m0: V2, n: i64, kind: i64) -> Option<(f64, Lane)> {
    let o = 1 - k;
    let r = rung(n);
    let (lo, lk) = (f.rules.a - radius(f, o), f.rules.a - radius(f, k));
    let s = &f.brain.baritone[k];
    if n == 11 && kind == 0 {
        return line(f, k, x0, m0);
    }
    let beside = BESIDE.max(radius(f, o) + radius(f, k) + 0.2);
    let at_him = unit(geom::sub(m0, x0));
    let runs: &[f64] = if kind == 2 {
        &[1.6, 2.0, 2.4, 2.8, 3.2, 3.6]
    } else {
        &RUNS
    };
    let mut best: Option<(f64, Lane)> = None;
    for i in 0..24_i32 {
        let ang = f64::from(i) * PI / 12.0;
        let d = dirv(ang);
        let mut base = 0.9 * (1.0 - geom::dot(d, U2).abs()) + 0.3 * (1.0 - dmath::cos(ang - PI * s.taste));
        if kind == 2 {
            let off = 1.0 - geom::dot(d, at_him);
            if off > 0.12 {
                continue;
            }
            base = 6.0 * off;
        }
        for &len in runs {
            let c = geom::add(x0, geom::scale(d, len));
            if out_by(c, lo - 0.1) > 0.0 {
                continue;
            }
            for side in [1.0, -1.0] {
                // he stands behind it, as the camera sees it: the cape and the enemy pass in front of him
                let n2 = geom::scale(perp(d), side);
                let behind = -geom::dot(n2, D2);
                if behind < -0.3 {
                    continue;
                }
                let p = geom::add(c, geom::scale(n2, beside));
                if out_by(p, lk) > 0.0 {
                    continue;
                }
                let walk = far(p, m0);
                let near = base
                    + 0.55 * walk
                    + 3.0 * (walk - STEP).max(0.0)
                    + 0.25 * (len - 2.6).abs()
                    + 0.8 * (2.0 - len).max(0.0)
                    + 0.4 * (0.2 - behind).max(0.0);
                let near = near
                    + if kind == 2 {
                        0.0
                    } else {
                        // he does not cross the way it comes
                        0.9 * (1.0 - geom::norm(geom::sub(geom::seg_pt(m0, x0, c), m0))).max(0.0)
                    };
                for (tn, dear) in [(r.turn, 0.0), (0.5, 0.35), (0.0, 0.5), (1.0, 0.5)] {
                    let cp = geom::sub(c, p);
                    let sg = if geom::dot(perp(cp), d) > 0.0 { 1.0 } else { -1.0 };
                    let turn = sg * tn * PI / 2.0;
                    let a = if tn > 0.0 {
                        geom::add(p, turned(cp, turn))
                    } else {
                        geom::add(c, geom::scale(d, 0.5))
                    };
                    if out_by(a, lo) > 0.0 {
                        continue;
                    }
                    let out = turned(d, turn);
                    let fly = to_rope(a, out, lo);
                    if !(FLIGHT.0..FLIGHT.1).contains(&fly) {
                        continue;
                    }
                    let mut e = geom::add(a, geom::scale(out, fly));
                    let post = e[0].abs() > lo - 0.45 && e[1].abs() > lo - 0.45;
                    if post {
                        e = [lo.copysign(e[0]), lo.copysign(e[1])];
                    }
                    let mut cost = near + dear + 0.8 * (1.6 - fly).max(0.0) + 0.6 * (fly - 2.9).max(0.0);
                    if post != r.post {
                        cost += 0.9;
                    }
                    if s.exit.is_some_and(|x| far(x, e) < 1.6) {
                        cost += 0.6;
                    }
                    if best.is_none_or(|(b, _)| cost < b - 1e-12) {
                        let mid = lerp(x0, c, 0.5);
                        let bow = r.bend * -side;
                        let bend = inside(geom::add(mid, geom::scale(perp(d), bow)), lo);
                        best = Some((
                            cost,
                            Lane {
                                x0,
                                bend,
                                c,
                                p,
                                a,
                                e,
                                post,
                                turn,
                            },
                        ));
                    }
                }
            }
        }
    }
    best
}

/// The eleventh rung's way: the cape hangs on a rope like washing, the enemy runs into it, and the rope throws it out again.
fn line(f: &Fight, k: usize, x0: V2, m0: V2) -> Option<(f64, Lane)> {
    let (lo, lk) = (f.rules.a - radius(f, 1 - k), f.rules.a - radius(f, k));
    let mut best: Option<(f64, Lane)> = None;
    for i in 0..24_i32 {
        let d = dirv(f64::from(i) * PI / 12.0);
        let run = to_rope(x0, d, lo);
        if !(1.7..4.4).contains(&run) {
            continue;
        }
        let c = geom::add(x0, geom::scale(d, run));
        let ax = usize::from((lo - c[1].abs()).abs() < (lo - c[0].abs()).abs());
        // off the rope as it came on, a little steeper
        let mut out = d;
        out[ax] = -d[ax] * 1.3;
        let out = unit(out);
        let fly = to_rope(c, out, lo);
        if d[ax].abs() < 0.45 || !(1.6..4.6).contains(&fly) || c[1 - ax].abs() > lo - 0.5 {
            continue;
        }
        let e = geom::add(c, geom::scale(out, fly));
        let mut along = [0.0; 2];
        along[1 - ax] = 1.0;
        for side in [1.0, -1.0] {
            let mut p = geom::add(c, geom::scale(along, 1.6 * side));
            p[ax] = lk.copysign(c[ax]);
            if out_by(p, lk) > 0.0 {
                continue;
            }
            // a rope at the back shows the washing from the front
            let front = if c[ax] > 0.0 { 0.8 } else { 0.0 };
            let post = e[0].abs() > lo - 0.45 && e[1].abs() > lo - 0.45;
            // (and not over him on the way out)
            let over = (1.25 - far(geom::seg_pt(p, c, e), p)).max(0.0);
            let cost = 0.5 * far(p, m0) + 0.2 * (run - 2.6).abs() + 0.3 * (fly - 3.0).abs() + front + over;
            if best.is_none_or(|(b, _)| cost < b - 1e-12) {
                best = Some((
                    cost,
                    Lane {
                        x0,
                        bend: lerp(x0, c, 0.5),
                        c,
                        p,
                        a: c,
                        e,
                        post,
                        turn: 0.0,
                    },
                ));
            }
        }
    }
    best
}

/// LOCK, on even beat `kb`: the enemy is his, or the pass is off.
fn lock(f: &mut Fight, k: usize, kb: i64, kind: i64) {
    let o = 1 - k;
    if lost(f, k) || stunned(f, k) {
        drop_pass(f, k, 0);
        return;
    }
    // (two of his kind take turns)
    let after_you = on(f, o)
        && matches!(f.brain.baritone[o].mode, Mode::Call(c) if c.kb == kb)
        && f.brain.baritone[o].passes < f.brain.baritone[k].passes;
    if after_you || !free(f, o) || reaching(f, o) {
        drop_pass(f, k, 1);
        return;
    }
    let (x0, me) = (f.balls[o].p, f.balls[k].p);
    let n = f.brain.baritone[k].rung;
    let best = plan(f, k, x0, me, n, kind);
    // (the washing line is a longer way for him)
    let step = if n == 11 { 2.6 } else { STEP + 0.15 };
    let t0 = time_of(f, k, kb);
    match best {
        Some((_, lane)) if far(lane.p, me) <= step => begin(f, k, (kb, t0), kind, 0, lane),
        _ => {
            // he is not where the cape has to be: it runs past, and finds the ropes without his help
            let lo = f.rules.a - radius(f, o);
            let u = best.map_or_else(
                || unit(geom::sub([0.0; 2], x0)),
                |(_, l)| unit(geom::sub(l.c, x0)),
            );
            let all = to_rope(x0, u, lo);
            let (c, e) = (
                geom::add(x0, geom::scale(u, 0.55 * all)),
                geom::add(x0, geom::scale(u, all)),
            );
            let lane = Lane {
                x0,
                bend: lerp(x0, c, 0.5),
                c,
                p: me,
                a: lerp(c, e, 0.5),
                e,
                post: false,
                turn: 0.0,
            };
            begin(f, k, (kb, t0), kind, 1, lane);
        }
    }
}

/// The pass begins, on beat `kb` at `t0`.
fn begin(f: &mut Fight, k: usize, (kb, t0): (i64, f64), kind: i64, how: i64, lane: Lane) {
    let (o, beat) = (1 - k, f.rules.beat);
    let from = f.balls[k].p;
    f.balls[o].boost = 0.0;
    f.balls[o].slow = 0.0;
    hands_off(f, o);
    take(f, k, lane.x0, false);
    let s = &mut f.brain.baritone[k];
    let n = s.rung;
    s.mode = Mode::Pass(Pass {
        kb,
        t0,
        rung: n,
        kind,
        how,
        lane,
        from,
        done: 0,
    });
    s.foe_does = 1;
    let mut data = vec![iv(n), iv(kind)];
    for p in [lane.x0, lane.bend, lane.c, lane.p, lane.a, lane.e] {
        data.extend(fs(&p));
    }
    data.extend([iv(i64::from(lane.post)), fv(lane.turn)]);
    data.extend(fs(&[
        t0 + GO * beat,
        t0 + CLOTH * beat,
        t0 + YANK * beat,
        t0 + CRASH * beat,
    ]));
    data.push(iv(how));
    f.ev("bh_lock", k as i64, data);
}

/// The call came to nothing: `why` 0 a blow on him, 1 the enemy cannot be taken. The same bar is owed.
fn drop_pass(f: &mut Fight, k: usize, why: i64) {
    let me = f.balls[k].p;
    let kb = beat_now(f, k);
    let s = &mut f.brain.baritone[k];
    if why == 0 {
        s.spoilt += 1;
    }
    s.mode = Mode::Stroll;
    s.next = kb + 1;
    f.ev("bh_drop", k as i64, vec![iv(why), fv(me[0]), fv(me[1])]);
}

/// Something broke the pass off: whoever it led is free.
fn broken(f: &mut Fight, k: usize) {
    if f.brain.baritone[k].foe.is_some() {
        let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        release(f, k, way, 0.0);
    }
    set_down(f, k);
    let kb = beat_now(f, k);
    let taste = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.baritone[k];
    s.mode = Mode::Stroll;
    s.next = kb + 1;
    s.taste = taste;
    f.ev("bh_off", k as i64, Vec::<Value>::new());
}

/// After a pass, or a special: the next call.
fn rest(f: &mut Fight, k: usize, kb: i64) {
    let taste = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.baritone[k];
    s.mode = Mode::Stroll;
    s.next = kb;
    s.taste = taste;
}

/// A special has ended on beat `kb`: the ladder goes on, from rung `at_least`.
fn after_special(f: &mut Fight, k: usize, kb: i64, at_least: i64) {
    let s = &mut f.brain.baritone[k];
    if s.rung < at_least {
        s.rung = at_least;
        s.link = 0;
    }
    s.bell |= s.rung > 3;
    rest(f, k, kb);
}

/// The damage he took since he last looked.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.baritone[k].seen.min(f.events.len());
    let sum: f64 = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .sum();
    f.brain.baritone[k].seen = f.events.len();
    // (counted before the fight's handicaps and his own frailty, or a balanced fight would spoil more calls)
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * skin(f, k);
    if scale > 1e-9 { sum / scale } else { sum }
}

/// What each of its damage numbers counts today.
fn might(f: &Fight, k: usize) -> f64 {
    TUNE * (1.0 + DAY.0 * f.brain.baritone[k].day)
}

/// What each hit on him counts today.
fn skin(f: &Fight, k: usize) -> f64 {
    FRAIL * (1.0 - DAY.1 * f.brain.baritone[k].day)
}

/// How hard a crash comes out: its own dice. Without them every fight of a pair ends much alike, and the app's Auto-balance
/// finds no handicap that makes some pairs even.
fn sway(f: &mut Fight) -> f64 {
    1.0 + f.rng.uniform(-SWAY, SWAY)
}

// ------------------------------------------------------------------ a pass

/// The call, step by step: a blow spoils it, and the enemy gets slower the nearer LOCK is.
fn calling(f: &mut Fight, k: usize, mut c: Call, hurt: f64) {
    c.hurt += hurt;
    f.brain.baritone[k].mode = Mode::Call(c);
    let most = SPOIL * dmath::exp(f.brain.baritone[k].spoilt as f64 * dmath::ln(STEADIER));
    if c.hurt > most || lost(f, k) {
        drop_pass(f, k, 0);
        return;
    }
    aim(f, k);
    if f.t > c.lock - f.rules.beat {
        let u = 1.0 - (c.lock - f.t) / f.rules.beat;
        let b = &mut f.balls[1 - k];
        b.slow = b.slow.max(0.05);
        b.slow_mult = 1.0 - 0.6 * clamp(u, 0.0, 1.0);
    }
}

/// A pass, step by step.
fn passing(f: &mut Fight, k: usize, mut p: Pass) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if torn_off(f, k) || f.balls[k].held || gripped(f, o) {
        broken(f, k);
        return;
    }
    if p.how == 2 {
        tossing(f, k, p);
        return;
    }
    let w = (t - p.t0) / beat;
    let l = p.lane;
    // he: to his place while it runs. Nobody called this one: he steps out of the way at the last moment
    let u = if p.kind == 2 {
        (w - 0.45) / 0.5
    } else {
        w / (CLOTH - 0.1)
    };
    carry_me(f, k, lerp(p.from, l.p, smooth(u)));
    // it
    let moments: &[f64] = if p.how == 0 {
        &[GO, CLOTH, YANK, CRASH]
    } else {
        &[GO, CRASH]
    };
    while p.done < moments.len() && w + 1e-9 >= moments[p.done] {
        let at = moments[p.done];
        p.done += 1;
        f.brain.baritone[k].mode = Mode::Pass(p);
        let dead = moment(f, k, &p, at);
        if dead || !matches!(f.brain.baritone[k].mode, Mode::Pass(q) if q.kb == p.kb) {
            return;
        }
    }
    let (at, does, z, look, whole) = place(&p, w);
    let s = &mut f.brain.baritone[k];
    s.foe_does = does;
    s.foe_z = z;
    if geom::norm(look) > 1e-9 {
        s.foe_th = angle(look);
    }
    take(f, k, at, whole);
    let loose = if l.post && p.how == 0 { LOOSE_POST } else { LOOSE };
    if w + 1e-9 >= loose {
        // off the ropes, a little to the side with more room
        let u = unit(geom::sub(l.e, if p.how == 0 { l.a } else { l.c }));
        let side = if geom::dot(perp(u), l.e) > 0.0 { -0.5 } else { 0.5 };
        let back = geom::add(geom::scale(u, -1.0), geom::scale(perp(u), side));
        release(f, k, back, 0.3);
        set_down(f, k);
        f.ev("bh_free", k as i64, fs(&l.e));
        let c = rung(f.brain.baritone[k].rung).call.max(1);
        rest(f, k, p.kb + if c % 2 == 1 { 3 } else { 4 });
    }
}

/// Where the enemy is `w` beats after LOCK, what it is doing, how high, which way its horns point, and whether its weapon is
/// out of it too.
fn place(p: &Pass, w: f64) -> (V2, i64, f64, V2, bool) {
    let l = &p.lane;
    let run = geom::sub(l.c, l.x0);
    if w < GO {
        return (l.x0, 1, 0.0, geom::sub(l.bend, l.x0), false);
    }
    if w < CLOTH {
        let u = (w - GO) / (CLOTH - GO);
        let u = 0.35 * u + 0.65 * u * u;
        let (a, b) = (lerp(l.x0, l.bend, u), lerp(l.bend, l.c, u));
        return (lerp(a, b, u), 2, 0.0, geom::sub(b, a), false);
    }
    if p.how != 0 {
        let u = clamp((w - CLOTH) / (CRASH - CLOTH), 0.0, 1.0);
        let does = if w < CRASH { 2 } else { 0 };
        return (lerp(l.c, l.e, u), does, 0.0, run, true);
    }
    if w < YANK {
        let u = (w - CLOTH) / (YANK - CLOTH);
        let at = if p.rung == 11 && p.kind == 0 {
            // it hangs in the rope, which gives
            l.c
        } else if l.turn.abs() > 1e-9 {
            geom::add(l.p, turned(geom::sub(l.c, l.p), l.turn * u))
        } else {
            lerp(l.c, l.a, u)
        };
        return (at, 3, 0.0, turned(run, l.turn * u), true);
    }
    let u = clamp((w - YANK) / (CRASH - YANK), 0.0, 1.0);
    let does = if w < CRASH { 4 } else { 0 };
    let way = geom::sub(l.e, l.a);
    (lerp(l.a, l.e, u), does, 0.8 * 4.0 * u * (1.0 - u), way, true)
}

/// A moment of pass `p` has come. Says whether the fight is over.
fn moment(f: &mut Fight, k: usize, p: &Pass, at: f64) -> bool {
    let o = 1 - k;
    let l = p.lane;
    let eager = if p.kind == 2 { EAGER } else { 1.0 };
    let out = unit(geom::sub(l.e, if p.how == 0 { l.a } else { l.c }));
    if at <= GO {
        f.ev("bh_go", k as i64, fs(&l.x0));
    } else if at <= CLOTH {
        f.ev("bh_cloth", k as i64, fs(&l.c));
    } else if at <= YANK {
        take(f, k, l.a, true);
        let mut data = fs(&[l.a[0], l.a[1], out[0], out[1]]);
        data.push(iv(p.rung));
        f.ev("bh_yank", k as i64, data);
        let dmg = DMG_YANK * eager * sway(f);
        f.damage(k, o, dmg * might(f, k), "yank", l.a, 0);
        if p.rung >= 3 {
            f.brain.baritone[k].bell = true;
        }
    } else {
        crash(f, k, p, out, eager);
    }
    f.balls[o].hp <= 0.0
}

/// The enemy is in the ropes, on the note the horn left out.
fn crash(f: &mut Fight, k: usize, p: &Pass, out: V2, eager: f64) {
    let (o, t, beat) = (1 - k, f.t, f.rules.beat);
    let l = p.lane;
    take(f, k, l.e, true);
    let pace = &mut f.brain.pacing;
    pace.t_slam[o] = t;
    pace.t_flown[o] = t;
    pace.slam_armed[o] = false;
    let mut data = fs(&[l.e[0], l.e[1], out[0], out[1]]);
    data.extend([iv(i64::from(l.post)), iv(p.rung), iv(p.kind)]);
    f.ev("bh_crash", k as i64, data);
    let (dmg, how) = match (p.how, l.post) {
        (0, true) => (DMG_DONG, "dong"),
        (0, false) => (DMG_CRASH, "crash"),
        _ => (DMG_ALONE, "crash"),
    };
    let dmg = dmg * eager * sway(f);
    f.damage(k, o, dmg * might(f, k), how, l.e, 0);
    let s = &mut f.brain.baritone[k];
    s.foe_z = 0.0;
    s.foe_does = 0;
    s.exit = Some(l.e);
    if p.how != 0 || f.balls[o].hp <= 0.0 {
        return;
    }
    s.passes += 1;
    s.spoilt = 0;
    s.oles.push((p.t0 + OLE * beat, p.rung));
    if p.rung == RUNGS {
        s.link += 1;
    } else {
        // (after the chain of two: the train on the floor, or straight to the washing line)
        s.rung = p.rung + if p.rung == 9 && s.taste > -0.4 { 2 } else { 1 };
        s.link = 0;
    }
    // straight off the ropes again? (a special that is due waits for the end of the chain: two beats or four)
    let (n, link) = (s.rung, s.link);
    let kind = match (n, link) {
        (8, _) | (12, 1) => 1,
        (9, _) => 2,
        (12, 2..) => 3,
        _ => return,
    };
    if lost(f, k) {
        return;
    }
    let me = f.balls[k].p;
    let next = (p.kb + 2, p.t0 + CRASH * beat);
    if kind == 3 {
        toss(f, k, next, l.e);
        return;
    }
    if let Some((_, lane)) = plan(f, k, l.e, me, n, kind)
        && far(lane.p, me) <= STEP + 0.25
    {
        begin(f, k, next, kind, 0, lane);
    }
}

/// The twelfth rung's end: he has turned his back once too often. It comes off the ropes at `x0`, and straight at him.
fn toss(f: &mut Fight, k: usize, next: (i64, f64), x0: V2) {
    let (lo, lk) = (f.rules.a - radius(f, 1 - k), f.rules.a - radius(f, k));
    let me = f.balls[k].p;
    let d = unit(geom::sub(me, x0));
    let e = inside(geom::add(me, geom::scale(d, to_rope(me, d, lo).min(1.4))), lo);
    // back over its head, to the side with more room
    let side = if geom::dot(perp(d), me) > 0.0 { -0.8 } else { 0.8 };
    let land = inside(
        geom::add(geom::sub(me, geom::scale(d, 1.7)), geom::scale(perp(d), side)),
        lk - 0.2,
    );
    let lane = Lane {
        x0,
        bend: lerp(x0, me, 0.5),
        c: me,
        p: me,
        a: land,
        e,
        post: false,
        turn: 0.0,
    };
    begin(f, k, next, 2, 2, lane);
}

/// He is on its horns, and in the air.
fn tossing(f: &mut Fight, k: usize, mut p: Pass) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let w = (t - p.t0) / beat;
    let l = p.lane;
    let d = unit(geom::sub(l.c, l.x0));
    let stop = geom::sub(l.c, geom::scale(d, radius(f, k) + radius(f, o) - 0.05));
    if p.done == 0 && w + 1e-9 >= GO {
        p.done = 1;
        f.ev("bh_go", k as i64, fs(&l.x0));
    }
    if p.done == 1 && w + 1e-9 >= TOSSED {
        p.done = 2;
        let mut data = fs(&[l.c[0], l.c[1], l.a[0], l.a[1]]);
        data.push(fv(p.t0 + LANDED * beat));
        f.ev("bh_toss", k as i64, data);
        // he had it coming, but it is not how he goes: at least one point of health stays
        let b = &f.balls[k];
        let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[o]) * b.guard;
        let most = (b.hp - 1.0).max(0.0) / scale.max(1e-9);
        let dmg = (DMG_HORNED * TUNE).min(most);
        if dmg > 0.05 {
            f.damage(o, k, dmg, "horned", l.c, 0);
        }
    }
    f.brain.baritone[k].mode = Mode::Pass(p);
    if w < TOSSED {
        let u = clamp((w - GO) / (TOSSED - GO), 0.0, 1.0);
        let s = &mut f.brain.baritone[k];
        s.foe_does = if w < GO { 1 } else { 2 };
        s.foe_th = angle(d);
        s.foe_z = 0.0;
        take(f, k, lerp(l.x0, stop, 0.35 * u + 0.65 * u * u), false);
        carry_me(f, k, l.c);
        return;
    }
    let u = clamp((w - TOSSED) / (LANDED - TOSSED), 0.0, 1.0);
    let s = &mut f.brain.baritone[k];
    s.me_z = 2.1 * 4.0 * u * (1.0 - u);
    s.foe_does = 0;
    s.foe_z = 0.0;
    // it runs on a little, and looks round for him
    let on = clamp(u * 1.7, 0.0, 1.0);
    take(f, k, lerp(stop, l.e, on * (2.0 - on)), true);
    carry_me(f, k, lerp(l.c, l.a, u));
    if w + 1e-9 >= LANDED {
        f.ev("bh_land", k as i64, fs(&l.a));
        let to = geom::sub(l.a, f.balls[o].p);
        release(f, k, to, 0.0);
        set_down(f, k);
        let s = &mut f.brain.baritone[k];
        s.rung = 1;
        s.link = 0;
        rest(f, k, p.kb + 4);
    }
}

/// The crowd has seen it, one beat after the crash, and a small rose falls.
fn crowd(f: &mut Fight, k: usize) {
    let t = f.t;
    let Some(&(at, n)) = f.brain.baritone[k].oles.first() else {
        return;
    };
    if t + 1e-9 < at {
        return;
    }
    f.brain.baritone[k].oles.remove(0);
    let passes = f.brain.baritone[k].passes;
    f.ev("bh_ole", k as i64, vec![iv(n), iv(passes)]);
    let (x, y) = (f.rng.uniform(-1.3, 1.3), f.rng.uniform(-1.3, 1.3));
    let me = f.balls[k].p;
    let p = inside(geom::add(geom::scale(me, 0.6), [x, y]), f.rules.a - 0.35);
    f.ev("bh_rose", k as i64, vec![iv(passes), fv(p[0]), fv(p[1])]);
}

// ------------------------------------------------------------------ its step

/// What he is doing, in `bh_pose`.
fn code(s: &State, f: &Fight) -> i64 {
    if s.fence.is_some() {
        return 6;
    }
    if s.bull.is_some() {
        return 7;
    }
    if s.rose.is_some() {
        return 8;
    }
    match s.mode {
        Mode::Stroll => 0,
        Mode::Call(_) => 1,
        Mode::Pass(p) => {
            let w = (f.t - p.t0) / f.rules.beat;
            match (p.how, w) {
                (2, w) if w >= TOSSED => 5,
                (1, _) => 2,
                (_, w) if w < CLOTH => 2,
                (_, w) if w < YANK => 3,
                _ => 4,
            }
        }
    }
}

/// Tells the picture what they are doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.baritone[k].t_pose {
        return;
    }
    let mode = code(&f.brain.baritone[k], f);
    let s = &mut f.brain.baritone[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let rung = match s.mode {
        Mode::Pass(p) => p.rung,
        _ => s.rung,
    };
    let data = vec![
        iv(mode),
        fv(s.th),
        iv(s.foe_does),
        fv(s.foe_z),
        fv(s.me_z),
        fv(s.foe_th),
        iv(rung),
        iv(s.passes),
        iv(i64::from(s.bell)),
    ];
    f.ev("bh_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    let staged = if special(&f.brain.baritone[k]) { STAGED } else { 1.0 };
    f.balls[k].guard = skin(f, k) * staged;
    let hurt = hurt(f, k);
    if f.winner.is_none() {
        fence::step(f, k);
        bull::step(f, k, dt);
        rose::step(f, k);
        match f.brain.baritone[k].mode {
            Mode::Stroll => {}
            Mode::Call(c) => calling(f, k, c, hurt),
            Mode::Pass(p) => passing(f, k, p),
        }
        crowd(f, k);
    }
    // he looks at the enemy, the enemy at him or where it runs
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let own = f.brain.baritone[k].foe.is_none();
    let v = f.balls[1 - k].v;
    let called = matches!(f.brain.baritone[k].mode, Mode::Call(_));
    let s = &mut f.brain.baritone[k];
    if geom::norm(to) > 0.2 {
        s.th += geom::wrap(angle(to) - s.th) * (1.0 - dmath::exp(-9.0 * dt));
        if own {
            let look = if called { geom::scale(to, -1.0) } else { v };
            if geom::norm(look) > 0.05 {
                s.foe_th += geom::wrap(angle(look) - s.foe_th) * (1.0 - dmath::exp(-10.0 * dt));
            }
        }
    }
    f.balls[k].th = s.th.rem_euclid(dmath::TAU);
    pose(f, k);
}

/// What he wants for this step (`None`: the fighter is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.baritone[k];
    let (to, pace) = match s.mode {
        Mode::Call(_) => (s.stand, 1.35),
        _ => {
            // a stroll: beside the enemy, a little behind it as the camera sees it
            let side = geom::sub(v.me, v.foe);
            let way = unit(geom::add(unit(side), geom::scale(D2, -0.45)));
            let to = geom::add(v.foe, geom::scale(way, 2.35 + 0.25 * s.taste));
            (lerp(inside(to, v.lim - 0.2), [0.0; 2], 0.12), 0.72)
        }
    };
    let gap = geom::sub(inside(to, v.lim), v.me);
    let d = geom::norm(gap);
    Some(Want {
        dir: if d > 0.05 { unit(gap) } else { v.u },
        pace: if d > 0.05 { pace * (d / 0.5).min(1.0) } else { 0.0 },
        turn: 1080.0,
        accel: 22.0,
        ropes: true,
    })
}

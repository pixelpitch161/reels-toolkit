//! ELECTRIC's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-electric-rework-design.md`): **THE ONE
//! WHO NEVER LOOKS BACK**. An electric guitar with sunglasses on. An ELECTRIC fights this way in a rework fight whose
//! `forms` gives it form 2; form 1 (its starter, the riff of bolts) and every fight without `rework` keep the roster's weapon
//! and abilities untouched. A form is frozen once it is merged: a later rework is a form 3 beside this file.
//!
//! - **WAIT FOR IT** ([`Bolt`]), its standard attack: it catches a bolt with its headstock (one beat), sticks it on its enemy like
//!   a fuse, turns its back and strolls away, one slow step a beat. The fuse burns down, and on the 1 of the next bar the thunder
//!   comes, wherever the enemy is by then. It does not look. The wait is 4 beats, later 2, later 1; after every second thunder
//!   of the shortest wait comes the long one: 4 beats again, and the widest blast.
//! - Too far for the neck: it tosses the bolt over its shoulder, and the bolt comes down on a marked spot on the same beat. A
//!   bolt that sticks to nobody stands in the floor and burns there. The blast is for whoever is near, the Electric too.
//! - **The dud** ([`dud`]): the third bolt does not go off. It looks round, goes back, and the thunder comes one bar late, in both
//!   their faces. If it looks, it goes wrong: that is the law of all its moves.
//! - A strong hit from close by while it holds the bolt, and the bolt jumps into the hitter.
//! - **DISTORTION** ([`square`]), **TAPPING** ([`stilts`]) and, low, **GUITAR SMASH** ([`split`]). They go one at a time, never with a bolt
//!   under way.
//!
//! When what happens in a move is in [`bf_core::thunder`], for the picture and the sound too. Whoever it carries is put where it
//! belongs after every step of the engine ([`hold`]).
//!
//! Events: `el_pose` (30 a second: what it is doing ([`doing`]), which way it looks (radians on the floor), how far through its step it
//! is (1: it stands), which side that step is on, its height, what the enemy is doing (0 its own thing, 1 a fuse on it, 2 flying, 3 in the
//! box, 4 a cube, 5 between the feet, 6 sat on, 7 over the gap, 8 in it), the enemy's height); `el_catch` (its number, the wait in
//! beats, 1 if it is the long one, when it is to land, when the thunder is due); `el_aim` (its number, 1 if it is tossed, x, y);
//! `el_plant` (its number, where: 0 the floor, 1 the enemy, 2 it jumped into whoever hit it, 3 the floor at its own feet; x, y, when the
//! thunder is due, how far the blast will reach); `el_dud` (its number, x, y, when it comes after all); `el_hang` (its number, when it is due now); `el_thunder` (its
//! number, x, y, the wait, 1 if it is the long one, how far the blast reaches, 1 if the enemy is hit, 1 if the Electric is, 1 if it is the dud's,
//! 1 if a post takes it, 1 if it went off on the seam, the way it throws x, y); `el_slam` (x, y). The specials' events are in their files.
//! Hits: `plant`, `thunder`, `rope_slam`, `own`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;
use bf_core::thunder::{self, cube, dud, legs, smash};

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, pacing, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod split;
pub mod square;
pub mod stilts;
#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "ELECTRIC";
pub const FORM: i64 = 2;

/// Beats before a bolt lands: it chooses between its neck and the toss, and the aim is set.
const CHOOSE: f64 = 0.62;
const LOCKS: f64 = 0.5;
/// How far its neck reaches, middle to middle, and how near the marked spot the enemy must be for the bolt to stick, planted
/// and tossed.
const NECK: f64 = 2.6;
const STICKS: f64 = 0.7;
const STICKS_TOSSED: f64 = 0.8;
/// Where it likes to stand for a plant: this far from its enemy, and for the shortest wait.
const STAND: f64 = 1.9;
const STAND_SHORT: f64 = 2.25;
/// A stroll's step: how long (ring units), how much of a beat.
const STEP: f64 = 0.55;
const STEP_BEAT: f64 = 0.3;
/// A step to somewhere: at least, at most, how much of a beat.
const GO_LEAST: f64 = 0.2;
const GO_MOST: f64 = 1.1;
const GO_BEAT: f64 = 0.5;
/// The side step before a long wait's thunder: whoever is nearer than this gets out of the way.
const CHASED: f64 = 2.2;
/// How hard a thunder throws, at least and before the enemy's weight; the nearest rope it looks for.
const THROW: f64 = 1.9;
/// The least time between two of its own rope slams (seconds), and the boost an enemy must still have for one.
const SLAM_GAP: f64 = 0.9;
const SLAM_BOOST: f64 = 0.6;
/// Beats an own-footed enemy flies, and how far.
const FLY: f64 = 1.0;
const FLY_FAR: f64 = 2.6;
/// A hit this hard (points of 100) from this near makes the bolt jump into the hitter; at most once in so many beats.
const JUMP_AT: f64 = 3.0;
const JUMP_NEAR: f64 = 1.6;
const JUMP_GAP: f64 = 8.0;
/// How near a post takes the thunder (from the middle of the ball), and what it makes of it.
const POST: f64 = 1.15;
const POST_X: f64 = 1.3;
/// A thunder on the seam that GUITAR SMASH left.
const SEAM: f64 = 0.5;
const SEAM_X: f64 = 1.25;
/// How often a thunder that cannot touch the enemy waits another beat.
const HANGS: i64 = 4;
/// Which bolt is the first dud (else the next), and how often a later one is.
const DUD: i64 = 3;
const DUD_SURE: f64 = 0.75;
const DUD_LATER: f64 = 0.125;
/// Shortest waits that must have hit before the long one.
const SHORTS: i64 = 2;
/// Thunders between two specials, and beats between two of the same kind.
const BETWEEN: i64 = 2;
const AGAIN_CUBE: f64 = 28.0;
const AGAIN_LEGS: f64 = 32.0;
/// Beats the low special leaves the enemy for a special of its own.
const THEIRS: f64 = 7.0;
/// The smallest ring its specials fit in (SOPRILLO SAX's SMALL WORLD shrinks it).
pub const ROOM: f64 = 2.95;
/// An enemy that was let go in the middle of a move of its own catches up with that move no faster than this (ring units
/// a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// Seconds of daze given each step while something of its own carries the enemy whole.
const DAZE: f64 = 0.05;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it
/// counts [`FRAIL`] times.
pub(crate) const TUNE: f64 = 4.0;
pub(crate) const FRAIL: f64 = 1.32;
const DMG_PLANT: f64 = 1.0;
const DMG_4: f64 = 4.5;
const DMG_2: f64 = 4.0;
const DMG_1: f64 = 3.6;
const DMG_LONG: f64 = 6.5;
const DMG_SLAM: f64 = 1.2;
const DMG_OWN: f64 = 1.5;
/// How much harder or softer a hit can come out ([`sway`]), and all of a fight's.
const SWAY: f64 = 0.35;
const DAY: f64 = 0.15;

/// Where a bolt is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// Still on the headstock, or on its way.
    Held,
    /// On the enemy.
    Foe,
    /// In the floor.
    Floor(V2),
}

/// One bolt, from the catch to the thunder.
#[derive(Clone, Copy, Debug)]
struct Bolt {
    n: i64,
    /// The beats it is waited for, and whether it is the long one.
    wait: i64,
    long: bool,
    /// When it lands, and when the thunder is due.
    lands: f64,
    due: f64,
    at: At,
    /// Whether it is tossed (once that is chosen), and the marked spot.
    toss: Option<bool>,
    aim: V2,
    locked: bool,
    told: bool,
    /// It will not go off when it is due; it has not.
    dud: bool,
    late: bool,
    hangs: i64,
    /// What the enemy does in its last beats: it runs to the Electric.
    shares: bool,
}

/// A step it takes.
#[derive(Clone, Copy, Debug)]
struct Stride {
    t0: f64,
    t1: f64,
    from: V2,
    to: V2,
}

/// An own-footed enemy that a thunder threw.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
    rope: bool,
}

/// Whoever it carries: where, and whether something of the enemy's own moves its ball, so that its weapon has to wait too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What an ELECTRIC in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it), and the beat it is on.
    zero: Option<f64>,
    kb: i64,
    /// Which way it looks.
    look: f64,
    bolt: Option<Bolt>,
    /// Bolts caught, thunders, shortest waits that hit since the last long one; the last short one hit nobody.
    n: i64,
    booms: i64,
    shorts: i64,
    back: bool,
    /// Starts it has missed in a row: it was knocked about.
    missed: i64,
    /// There has been a dud.
    duds: i64,
    /// When the last thunder came, and until when it does nothing new.
    t_boom: f64,
    t_free: f64,
    t_jump: f64,
    /// The dud it is looking at: when its thunder was due.
    dud: Option<f64>,
    stride: Option<Stride>,
    side: f64,
    /// How hard its blows are in this fight ([`DAY`]).
    day: f64,
    /// Until when an enemy it threw may be slammed, and when it last was.
    flung: f64,
    t_slam: f64,
    flight: Option<Flight>,
    /// What it carries: the enemy, itself.
    foe: Option<Pin>,
    me: Option<Pin>,
    leash: Option<(V2, f64)>,
    /// The heights the picture draws them at, in ring units.
    foe_z: f64,
    me_z: f64,
    /// What the enemy is doing for the picture, while something has it.
    does: i64,
    /// When the enemy's last special began.
    t_theirs: f64,
    t_pose: f64,
    seen: usize,
    /// Its specials, one at a time; how many thunders the next waits for; when each kind last began.
    cube: Option<square::Square>,
    legs: Option<stilts::Stilts>,
    split: Option<split::Split>,
    owed: i64,
    t_cube: f64,
    t_legs: f64,
    earned: Option<Special>,
    /// GUITAR SMASH has left its seam.
    seam: bool,
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Cube,
    Legs,
    Split,
}

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn bv(x: bool) -> Value {
    Value::Int(i64::from(x))
}

fn lerp(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

fn dist(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn angle(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// The place `x` to the right and `y` toward the camera of the ring's middle, as it is seen on the screen.
fn seen_at(x: f64, y: f64) -> V2 {
    geom::add(geom::scale(U2, x), geom::scale(D2, y))
}

/// How far it is from `p` along `u` until a ball's middle is at the ropes.
fn to_rope(p: V2, u: V2, lim: f64) -> f64 {
    let mut far = f64::MAX;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            far = far.min((lim.copysign(u[ax]) - p[ax]) / u[ax]);
        }
    }
    far.max(0.0)
}

/// Whether fighter `k` is an ELECTRIC in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Fork | AbilityKind::Tapping | AbilityKind::Smash)
}

/// Whether something has hold of fighter `o` that nothing may take it from.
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

/// Whether its own weapon moves fighter `o`'s feet: a hop, a step, a roll, an anchor.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.hopper || b.walker || b.anc.is_some()
}

/// Whether fighter `o` can be taken hold of.
fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried
}

/// Whether a hit on fighter `o` lands now, for all this file can tell.
fn touchable(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    !(rewinding(f, o)
        || b.shadow > 0.0
        || b.smashed > 0.0
        || b.swan.is_some()
        || b.dive.is_some()
        || super::bflute::aloft(f, o)
        || super::glockenspiel::hushed(f, o)
        || super::timpani::beyond(f, o)
        || super::trombone::gone(f, o))
}

/// Whether the enemy has hold of fighter `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.electric[k].me.is_none())
}

/// The enemy's arms let go of fighter `k`, or of whatever they reach for.
fn unhug(f: &mut Fight, k: usize) {
    if f.grapple.gr[1 - k].is_some() {
        grapple::release(f, 1 - k, "thunder");
    }
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and waits with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let loose = footloose(f, o);
    if f.brain.electric[k].foe.is_none() {
        unhug(f, k);
    }
    let b = &mut f.balls[o];
    let was = f.brain.electric[k].foe;
    let whole = was.is_some_and(|q| q.whole || dist(b.p, q.p) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.electric[k].foe = Some(Pin { p, whole });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.electric[k];
    if s.foe.take().is_none() {
        return;
    }
    s.foe_z = 0.0;
    s.does = 0;
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts the Electric itself at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    f.brain.electric[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// The Electric is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.electric[k];
    if s.me.take().is_none() {
        return;
    }
    s.me_z = 0.0;
    let v = f.rules.v;
    let away = geom::sub(f.balls[k].p, f.balls[1 - k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.v = geom::scale(unit(away), v);
    b.boost = 0.0;
}

/// After every step's weapons: whoever an ELECTRIC carries is where it carries it. An enemy that something of its own
/// moved meanwhile has a weapon that moves its feet, and that waits too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.electric[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.electric[k].foe.is_none() && !f.balls[1 - k].carried;
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.electric[k].leash = on.then_some((to, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.electric[k];
            let Some(mut pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            let ball = &mut f.balls[b];
            if !own && dist(ball.p, pin.p) > 1e-6 {
                pin.whole = true;
            }
            ball.p = pin.p;
            let n = geom::norm(ball.v);
            if n > 1e-9 {
                ball.v = geom::scale(ball.v, 1e-3 / n);
            }
            if pin.whole && !own {
                ball.stun = ball.stun.max(DAZE);
            }
            if !own {
                f.brain.electric[k].foe = Some(pin);
            }
        }
    }
}

/// Whether one of its specials is under way, or it has its enemy in hand: whoever wants to take hold of it waits.
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.electric[k];
    on(f, k) && (special(s) || s.foe.is_some())
}

/// Whether ELECTRIC `k` has its enemy in a box or between its feet, or has the lights out: its enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.electric[k];
    on(f, k) && (s.foe.is_some() || s.split.is_some())
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.electric[k].ready {
        return;
    }
    let seen = f.events.len();
    let away = geom::sub(f.balls[k].p, f.balls[1 - k].p);
    let day = 1.0 + f.rng.uniform(-DAY, DAY);
    let s = &mut f.brain.electric[k];
    *s = State {
        ready: true,
        day,
        zero: s.zero,
        kb: -1,
        seen,
        side: 1.0,
        look: angle(away),
        t_pose: -1.0,
        t_boom: f64::NEG_INFINITY,
        t_jump: f64::NEG_INFINITY,
        t_slam: f64::NEG_INFINITY,
        t_theirs: f64::NEG_INFINITY,
        t_cube: f64::NEG_INFINITY,
        t_legs: f64::NEG_INFINITY,
        flung: f64::NEG_INFINITY,
        ..State::default()
    };
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.cube.is_some() || s.legs.is_some() || s.split.is_some()
}

/// Whether nothing is under way: no bolt, no special, nobody in flight.
fn idle(s: &State) -> bool {
    s.bolt.is_none() && !special(s) && s.dud.is_none() && s.flight.is_none()
}

/// How many beats the fight's time is from its first beat.
fn beats(f: &Fight, k: usize) -> Option<f64> {
    Some((f.t - f.brain.electric[k].zero?) / f.rules.beat)
}

/// The beat of its bar at the fight's time (0 to 3).
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    Some((beats(f, k)?.round() as i64).rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let zero = f.brain.electric[k].zero.unwrap_or(0.0);
    zero + ((f.t - zero) / f.rules.beat).round() * f.rules.beat
}

/// Whether the enemy's own special is still going on: a picture as long as GUITAR SMASH wants the ring to itself. (Nobody
/// says when a special is over, so it is given [`THEIRS`] beats; and nobody waits who is all but beaten.)
fn their_turn(f: &Fight, k: usize) -> bool {
    f.balls[k].hp > 0.45 * f.rules.low_hp && f.t < f.brain.electric[k].t_theirs + THEIRS * f.rules.beat
}

/// Whether an earned special may come again already: two of its thunders in between, and its own rest over.
fn rested(f: &Fight, k: usize, sp: Special) -> bool {
    let s = &f.brain.electric[k];
    let since = match sp {
        Special::Cube => f.t - s.t_cube - AGAIN_CUBE * f.rules.beat,
        Special::Legs => f.t - s.t_legs - AGAIN_LEGS * f.rules.beat,
        Special::Split => 0.0,
    };
    s.booms >= s.owed && since > -1e-6
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp && !their_turn(f, k);
    let soon = f.t + 2.5 * f.rules.beat;
    let earned = [Special::Cube, Special::Legs]
        .into_iter()
        .zip(b.ready.iter())
        .any(|(sp, r)| r.is_some_and(|r| soon >= r) && rested(f, k, sp));
    f.rules.a >= ROOM && (low || earned)
}

/// `fire`'s branch for it: DISTORTION ([`square`]), TAPPING ([`stilts`]) and GUITAR SMASH ([`split`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::Fork => Special::Cube,
        AbilityKind::Tapping => Special::Legs,
        _ => Special::Split,
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.electric[k].zero.get_or_insert(zero);
    if special(&f.brain.electric[k]) || lost(f, k) || f.rules.a < ROOM {
        // (only the workbench fires a special without asking [`taken`])
        return true;
    }
    cut(f, k);
    let t = f.t;
    let s = &mut f.brain.electric[k];
    s.owed = s.booms + BETWEEN;
    match sp {
        Special::Cube => {
            s.earned = Some(sp);
            s.t_cube = t;
            square::start(f, k);
        }
        Special::Legs => {
            s.earned = Some(sp);
            s.t_legs = t;
            stilts::start(f, k);
        }
        Special::Split => split::start(f, k),
    }
    true
}

/// Whether its special `ab` cannot start now: something is under way, or it is not that special's beat of the bar, or the
/// enemy cannot be taken hold of, or the ring is too small for it.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let s = &f.brain.electric[k];
    if !idle(s) || lost(f, k) || f.rules.a < ROOM || stunned(f, k) || f.t < s.t_boom + 0.5 * f.rules.beat {
        return true;
    }
    let Some(b) = beat_of_bar(f, k) else { return true };
    let both = f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r))
        && rested(f, k, Special::Cube)
        && rested(f, k, Special::Legs);
    match ab.kind {
        AbilityKind::Smash => b != smash::START || their_turn(f, k),
        AbilityKind::Fork => {
            b != cube::START
                || !rested(f, k, Special::Cube)
                || !free(f, 1 - k)
                || (both && s.earned == Some(Special::Cube))
        }
        _ => {
            b != legs::START
                || !rested(f, k, Special::Legs)
                || !free(f, 1 - k)
                || (both && s.earned != Some(Special::Cube))
        }
    }
}

/// How hard a blow comes out: its own dice. Without them every fight of a pair ends much alike, and the app's Auto-balance
/// finds no handicap that makes some pairs even.
fn sway(f: &mut Fight, k: usize) -> f64 {
    f.brain.electric[k].day * (1.0 + f.rng.uniform(-SWAY, SWAY))
}

/// What a point of damage of `att`'s comes to on `vic` in this fight.
fn worth(f: &Fight, att: usize, vic: usize) -> f64 {
    let b = &f.balls[vic];
    f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[att]) * if b.resting { b.guard } else { 1.0 }
}

/// A blow of `dmg` on the enemy at `p` that leaves it alive: the thunder is what ends a fight.
fn soft_blow(f: &mut Fight, k: usize, p: V2, dmg: f64, how: &str) -> bool {
    let o = 1 - k;
    let mut dmg = dmg * TUNE;
    let scale = worth(f, k, o);
    if scale > 1e-9 {
        dmg = dmg.min((f.balls[o].hp - 0.4) / scale);
    }
    dmg > 0.0 && f.damage(k, o, dmg, how, p, 0)
}

/// What its own thunder does to the Electric: it never beats itself.
fn own_blow(f: &mut Fight, k: usize, dmg: f64) -> bool {
    let p = f.balls[k].p;
    let scale = worth(f, 1 - k, k);
    let mut dmg = dmg;
    if scale > 1e-9 {
        dmg = dmg.min((f.balls[k].hp - 0.4) / scale);
    }
    dmg > 0.0 && f.damage(1 - k, k, dmg, "own", p, 0)
}

/// Whether what the enemy has left is less than a long thunder takes: then the next bolt is the last fuse.
fn last_fuse(f: &Fight, k: usize) -> bool {
    f.balls[1 - k].hp <= 0.85 * DMG_LONG * TUNE * f.brain.electric[k].day * worth(f, k, 1 - k)
}

/// How long the next bolt is waited for, and whether it is the long one.
fn next_wait(f: &Fight, k: usize) -> (i64, bool) {
    let s = &f.brain.electric[k];
    if s.n >= 2 && last_fuse(f, k) {
        (4, true)
    } else if s.n < 2 {
        (4, false)
    } else if s.duds > 0 && f.balls[k].level >= 3 && !s.back {
        if s.shorts >= SHORTS { (4, true) } else { (1, false) }
    } else {
        (2, false)
    }
}

/// The fighter's beat: the bars count from the fight's first.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.electric[k].zero.get_or_insert(zero);
}

/// A new beat of its own count (`beat` is not called on a beat it is stunned on): it may catch a bolt, and it takes a step.
fn new_beat(f: &mut Fight, k: usize, n: i64) {
    let s = &f.brain.electric[k];
    if f.winner.is_some() || special(s) || s.dud.is_some() {
        return;
    }
    if lost(f, k) {
        // (held on every start it would never catch anything)
        f.brain.electric[k].missed += i64::from(n.rem_euclid(4) == 3);
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let idx = n.rem_euclid(4);
    if s.bolt.is_none() && t + 1e-6 >= s.t_free && !due(f, k) && !gripped(f, 1 - k) {
        // (an enemy that hits it on every beat may cost it one start, no more: then it catches whatever it gets, also the
        // half-bar one)
        let missed = s.missed > 0;
        let mut next = next_wait(f, k);
        if missed && idx == 1 && next == (4, false) {
            next = (2, false);
        }
        let starts = match next.0 {
            4 => 3,
            2 => 1,
            _ => 2,
        };
        if idx == starts {
            if !stunned(f, k) && (missed || f.balls[k].boost <= super::STAGGER) {
                f.brain.electric[k].missed = 0;
                catch(f, k, next.0, next.1);
                go(f, k);
                return;
            }
            f.brain.electric[k].missed += 1;
        }
    }
    match f.brain.electric[k].bolt {
        Some(b) if b.at == At::Held => {
            // (it plants on this beat: it stands, and only the shortest wait has it strolling on at once)
        }
        Some(b) => {
            let left = ((b.due - t) / beat).round() as i64;
            if left == 1 && b.wait == 4 && side_step(f, k, &b) {
                return;
            }
            stroll(f, k, 0.0);
        }
        None if n >= 2 => stroll(f, k, 0.0),
        None => {}
    }
}

/// It catches a bolt with its headstock.
fn catch(f: &mut Fight, k: usize, wait: i64, long: bool) {
    let t0 = on_beat(f, k);
    let beat = f.rules.beat;
    let (d, r) = (f.rng.random(), f.rng.random());
    let s = &mut f.brain.electric[k];
    s.n += 1;
    let n = s.n;
    // the first dud is the third bolt, else the fourth; later one in eight
    let dud = wait == 2
        && !long
        && if s.duds == 0 {
            n > DUD || (n == DUD && d < DUD_SURE)
        } else {
            d < DUD_LATER
        };
    let b = Bolt {
        n,
        wait,
        long,
        lands: t0 + beat,
        due: t0 + (1 + wait) as f64 * beat,
        at: At::Held,
        toss: None,
        aim: f.balls[1 - k].p,
        locked: false,
        told: false,
        dud,
        late: false,
        hangs: 0,
        shares: r < 0.3,
    };
    s.bolt = Some(b);
    f.ev(
        "el_catch",
        k as i64,
        vec![iv(n), iv(wait), bv(long), fv(b.lands), fv(b.due)],
    );
}

/// Where the enemy will be `secs` from now, inside the ropes.
fn soon(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    let p = f.balls[o].p;
    inside(
        geom::add(p, super::lead(f, f.balls[k].p, o, secs)),
        f.rules.a - radius(f, o),
    )
}

/// It takes a step to `to`, in `dur` beats, `after` beats from now.
fn step_to(f: &mut Fight, k: usize, to: V2, dur: f64, after: f64) {
    let (t, beat, from) = (f.t, f.rules.beat, f.balls[k].p);
    let to = inside(to, f.rules.a - radius(f, k));
    let s = &mut f.brain.electric[k];
    s.side = -s.side;
    s.stride = Some(Stride {
        t0: t + after * beat,
        t1: t + (after + dur) * beat,
        from,
        to,
    });
}

/// One slow step, wherever it is quiet: away from the enemy, best of all toward us.
fn stroll(f: &mut Fight, k: usize, after: f64) {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let lim = f.rules.a - radius(f, k);
    let jitter = f.rng.uniform(0.0, 2.0 * PI);
    let mut best = (f64::MIN, me);
    for i in 0..16 {
        let u = dirv(jitter + 2.0 * PI * f64::from(i) / 16.0);
        let to = inside(geom::add(me, geom::scale(u, STEP)), lim);
        let d = dist(to, foe);
        let below = geom::dot(geom::sub(to, foe), D2);
        let room = lim - to[0].abs().max(to[1].abs());
        let score = 2.0 * d.min(3.4) / 3.4 + 0.6 * clamp(below / 1.5, -1.0, 1.0) + 0.3 * room.min(1.5) / 1.5
            - 0.8 * (1.0 - dist(to, me) / STEP);
        if score > best.0 {
            best = (score, to);
        }
    }
    step_to(f, k, best.1, STEP_BEAT, after);
}

/// To where it can reach its enemy with its neck, and has room behind it.
fn go(f: &mut Fight, k: usize) {
    let me = f.balls[k].p;
    let foe = soon(f, k, f.rules.beat);
    let (lim, lim_o) = (f.rules.a - radius(f, k), f.rules.a - radius(f, 1 - k));
    let far = match f.brain.electric[k].bolt {
        Some(b) if b.wait == 1 => STAND_SHORT,
        _ => STAND,
    } + (radius(f, 1 - k) - f.rules.r).max(0.0);
    let mut best = (f64::MIN, me);
    for i in 0..12 {
        let u = dirv(2.0 * PI * f64::from(i) / 12.0 + 0.13);
        let to = geom::add(foe, geom::scale(u, far));
        if to[0].abs() > lim + 0.3 || to[1].abs() > lim + 0.3 {
            continue;
        }
        let to = inside(to, lim);
        let behind = to_rope(foe, geom::scale(u, -1.0), lim_o).min(1.5) / 1.5;
        let room = to_rope(to, u, lim).min(2.0) / 2.0;
        let score = geom::dot(u, D2) + 0.6 * behind + 0.5 * room - 0.45 * dist(to, me);
        if score > best.0 {
            best = (score, to);
        }
    }
    let way = geom::sub(best.1, me);
    let d = geom::norm(way);
    if d < GO_LEAST {
        return;
    }
    let to = geom::add(me, geom::scale(way, d.min(GO_MOST) / d));
    step_to(f, k, to, GO_BEAT, 0.0);
}

/// The enemy runs after it with the fuse on: one step out of the blast, to the freer side, without looking.
fn side_step(f: &mut Fight, k: usize, b: &Bolt) -> bool {
    let me = f.balls[k].p;
    let foe = match b.at {
        At::Floor(p) => p,
        _ => soon(f, k, f.rules.beat),
    };
    let reach = thunder::blast(b.wait, b.long) + 0.3;
    if dist(me, f.balls[1 - k].p) > CHASED && dist(me, foe) > reach {
        return false;
    }
    let lim = f.rules.a - radius(f, k);
    let mut best = (f64::MIN, me);
    for i in 0..16 {
        let u = dirv(2.0 * PI * f64::from(i) / 16.0);
        let to = inside(geom::add(me, geom::scale(u, 1.5)), lim);
        // (never through the enemy)
        let through = geom::dot(u, unit(geom::sub(foe, me))) > 0.5;
        let score = dist(to, foe).min(reach + 0.3) - if through { 1.5 } else { 0.0 } - 0.1 * dist(to, me);
        if score > best.0 {
            best = (score, to);
        }
    }
    step_to(f, k, best.1, 0.6, 0.0);
    true
}

/// The bolt, this step.
fn bolt(f: &mut Fight, k: usize, hurt: f64) {
    let Some(mut b) = f.brain.electric[k].bolt else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    if b.at == At::Held {
        let struck = hurt >= JUMP_AT && t - f.brain.electric[k].t_jump > JUMP_GAP * beat;
        let near = dist(me, f.balls[o].p) < JUMP_NEAR + radius(f, o) - f.rules.r;
        if struck && near || f.balls[k].grabbed {
            // whoever hits it now has it
            f.brain.electric[k].t_jump = t;
            unhug(f, k);
            lands(f, k, &mut b, 2);
        } else if lost(f, k) || struck {
            f.brain.electric[k].t_jump = t;
            b.aim = me;
            lands(f, k, &mut b, 3);
        } else {
            let left = (b.lands - t) / beat;
            if left <= CHOOSE && b.toss.is_none() {
                let foe = soon(f, k, b.lands - t);
                let reach = NECK + radius(f, o) - f.rules.r;
                let toss = dist(me, foe) > reach;
                b.toss = Some(toss);
                b.aim = foe;
                b.locked = toss;
                f.ev("el_aim", k as i64, vec![iv(b.n), bv(toss), fv(b.aim[0]), fv(b.aim[1])]);
                if toss {
                    tells::publish(f, k, Shape::Circle { c: foe, r: 0.55 }, b.lands);
                }
            }
            if !b.locked && b.toss.is_some() {
                b.aim = soon(f, k, b.lands - t);
                if left <= LOCKS {
                    b.locked = true;
                    tells::publish(f, k, Shape::Circle { c: b.aim, r: 0.55 }, b.lands);
                }
            }
            if t + 1e-9 >= b.lands {
                let toss = b.toss == Some(true);
                let near = if toss { STICKS_TOSSED } else { STICKS } + radius(f, o) - f.rules.r;
                let sticks = dist(f.balls[o].p, b.aim) <= near && touchable(f, o);
                lands(f, k, &mut b, i64::from(sticks));
            }
        }
        f.brain.electric[k].bolt = Some(b);
        return;
    }
    // it burns
    if t >= b.due - beat && !b.told {
        b.told = true;
        if let At::Floor(c) = b.at {
            let r = thunder::blast(b.wait, b.long);
            tells::publish(f, k, Shape::Circle { c, r }, b.due);
        }
    }
    if t + 1e-9 < b.due {
        f.brain.electric[k].bolt = Some(b);
        return;
    }
    if b.at == At::Foe {
        if b.dud && !b.late {
            // nothing
            b.late = true;
            let due = b.due;
            b.due += dud::LATE * beat;
            b.told = true;
            let p = f.balls[o].p;
            let ball = &mut f.balls[o];
            ball.slow = ball.slow.max(2.0 * beat);
            ball.slow_mult = 0.4;
            let s = &mut f.brain.electric[k];
            s.duds += 1;
            s.dud = Some(due);
            s.stride = None;
            s.bolt = Some(b);
            f.ev("el_dud", k as i64, vec![iv(b.n), fv(p[0]), fv(p[1]), fv(b.due)]);
            return;
        }
        if !touchable(f, o) {
            if b.hangs < HANGS {
                b.hangs += 1;
                b.due += beat;
                f.brain.electric[k].bolt = Some(b);
                f.ev("el_hang", k as i64, vec![iv(b.n), fv(b.due)]);
                return;
            }
            b.at = At::Floor(f.balls[o].p);
        }
    }
    f.brain.electric[k].bolt = None;
    boom(f, k, &b);
}

/// The bolt lands: 0 in the floor, 1 on the enemy, 2 it jumped into whoever hit the Electric, 3 in the floor at its own feet.
fn lands(f: &mut Fight, k: usize, b: &mut Bolt, how: i64) {
    let o = 1 - k;
    let on_foe = how == 1 || how == 2;
    let at = if on_foe { f.balls[o].p } else { b.aim };
    b.at = if on_foe { At::Foe } else { At::Floor(b.aim) };
    let r = thunder::blast(b.wait, b.long);
    f.ev(
        "el_plant",
        k as i64,
        vec![iv(b.n), iv(how), fv(at[0]), fv(at[1]), fv(b.due), fv(r)],
    );
    if on_foe {
        let dmg = DMG_PLANT * sway(f, k);
        soft_blow(f, k, at, dmg, "plant");
        let shove = match (b.wait, b.long) {
            (4, _) => 0.5,
            (2, _) => 0.9,
            _ => 0.8,
        };
        let away = geom::sub(at, f.balls[k].p);
        if free(f, o) && !footloose(f, o) {
            let v = f.rules.v;
            let ball = &mut f.balls[o];
            ball.v = geom::scale(unit(away), v);
            ball.boost = ball.boost.max(shove);
        }
    }
    if b.wait == 1 && f.brain.electric[k].dud.is_none() {
        // no time to stand about: it strolls past
        stroll(f, k, 0.3);
    }
}

/// The thunder.
fn boom(f: &mut Fight, k: usize, b: &Bolt) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let c = match b.at {
        At::Floor(p) => p,
        _ => foe,
    };
    let grown = (radius(f, o) - f.rules.r).max(0.0);
    let reach = thunder::blast(b.wait, b.long);
    let dmg = match (b.wait, b.long) {
        (_, true) => DMG_LONG,
        (4, _) => DMG_4,
        (2, _) => DMG_2,
        _ => DMG_1,
    };
    let a = f.rules.a;
    let post = b.at == At::Foe && dist(c, [a.copysign(c[0]), a.copysign(c[1])]) < POST + grown;
    let seam = f.brain.electric[k].seam && geom::dot(c, D2).abs() < SEAM;
    let on_foe = b.at == At::Foe || dist(foe, c) <= reach + grown;
    let on_me = b.late || dist(me, c) <= reach;
    // the way it throws: outward from the Electric, to a rope that is near enough to matter
    let out = if dist(me, foe) > 0.05 {
        unit(geom::sub(foe, me))
    } else {
        U2
    };
    let base = angle(if b.at == At::Foe || dist(foe, c) < 0.3 {
        out
    } else {
        unit(geom::sub(foe, c))
    });
    let turn = f.rng.uniform(-0.35, 0.35);
    let lim = a - radius(f, o);
    let mut best = (f64::MIN, dirv(base));
    for i in -3..=3_i32 {
        let u = dirv(base + turn + 0.22 * f64::from(i));
        let far = to_rope(foe, u, lim);
        let good = if (0.6..=2.1).contains(&far) {
            1.0 - 0.2 * far
        } else {
            -0.4 * (far - 1.4).abs().min(2.0)
        };
        let score = good - 0.08 * f64::from(i.abs());
        if score > best.0 {
            best = (score, u);
        }
    }
    let u = best.1;
    let mut hit = false;
    if on_foe {
        let x = if post { POST_X } else { 1.0 } * if seam { SEAM_X } else { 1.0 };
        let dmg = dmg * x * sway(f, k) * TUNE;
        hit = f.damage(k, o, dmg, "thunder", foe, b.n);
    }
    f.ev(
        "el_thunder",
        k as i64,
        vec![
            iv(b.n),
            fv(c[0]),
            fv(c[1]),
            iv(b.wait),
            bv(b.long),
            fv(reach),
            bv(on_foe),
            bv(on_me),
            bv(b.late),
            bv(post && on_foe),
            bv(seam),
            fv(u[0]),
            fv(u[1]),
        ],
    );
    let s = &mut f.brain.electric[k];
    s.booms += 1;
    s.t_boom = t;
    s.t_free = t + if b.late { dud::ON - dud::LATE } else { 0.9 } * beat;
    if b.wait == 1 {
        s.back = !hit;
        s.shorts += i64::from(hit);
    } else {
        s.back = false;
    }
    if b.long {
        s.shorts = 0;
    }
    if on_foe {
        if post {
            // the post takes it: no flight
            let ball = &mut f.balls[o];
            ball.boost = ball.boost.min(0.3);
            f.brain.pacing.slam_armed[o] = false;
        } else {
            throw(f, k, u);
        }
    }
    if on_me && !lost(f, k) {
        own_blow(f, k, DMG_OWN);
        let away = geom::sub(f.balls[k].p, c);
        let away = if geom::norm(away) > 0.05 {
            unit(away)
        } else {
            geom::scale(u, -1.0)
        };
        let v = f.rules.v;
        let ball = &mut f.balls[k];
        ball.v = geom::scale(away, v);
        ball.boost = ball.boost.max(1.2);
        f.brain.pacing.slam_armed[k] = false;
        f.brain.electric[k].stride = None;
    }
}

/// The enemy is thrown along `u`.
fn throw(f: &mut Fight, k: usize, u: V2) {
    let o = 1 - k;
    let t = f.t;
    if !free(f, o) {
        return;
    }
    if footloose(f, o) {
        // its own feet carry it: it flies on ours for a beat
        let from = f.balls[o].p;
        let lim = f.rules.a - radius(f, o);
        let room = to_rope(from, u, lim);
        let to = geom::add(from, geom::scale(u, room.min(FLY_FAR)));
        f.brain.electric[k].flight = Some(Flight {
            from,
            to,
            t0: t,
            t1: t + FLY * f.rules.beat,
            rope: room <= FLY_FAR,
        });
        take(f, k, from);
        f.brain.electric[k].does = 2;
        return;
    }
    let boost = (THROW / crate::fight::mass(f, o).max(0.25).sqrt()).max(1.0);
    let v = f.rules.v;
    let ball = &mut f.balls[o];
    ball.slow = 0.0;
    ball.v = geom::scale(u, v);
    ball.boost = boost;
    pacing::flung(f, o);
    // (its own slam, not the engine's: that one comes once in a dozen beats)
    f.brain.pacing.slam_armed[o] = false;
    f.brain.electric[k].flung = t + 1.6 * f.rules.beat;
}

/// The enemy meets a rope at `at`: the thunder's own slam.
fn slam(f: &mut Fight, k: usize, at: V2, dmg: f64) {
    let o = 1 - k;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    f.brain.electric[k].t_slam = t;
    let dmg = dmg * sway(f, k);
    if soft_blow(f, k, at, dmg, "rope_slam") {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    f.brain.pacing.slam_armed[o] = false;
    f.ev("el_slam", k as i64, vec![fv(at[0]), fv(at[1])]);
}

/// Whoever a thunder threw, this step: on our wings, or at a rope.
fn flying(f: &mut Fight, k: usize, ropes: bool) {
    let o = 1 - k;
    let t = f.t;
    if let Some(w) = f.brain.electric[k].flight {
        if gripped(f, o) || f.winner.is_some() {
            f.brain.electric[k].flight = None;
            release(f, k, geom::sub(w.to, w.from), 0.0);
            return;
        }
        let u = clamp((t - w.t0) / (w.t1 - w.t0), 0.0, 1.0);
        let go = u * (1.7 - 0.7 * u);
        take(f, k, lerp(w.from, w.to, go));
        f.brain.electric[k].foe_z = 0.8 * dmath::sin(PI * u);
        if t + 1e-9 >= w.t1 {
            f.brain.electric[k].flight = None;
            let way = geom::sub(w.to, w.from);
            release(f, k, if w.rope { geom::scale(way, -1.0) } else { way }, 0.3);
            if w.rope {
                slam(f, k, w.to, DMG_SLAM);
            }
        }
        return;
    }
    let s = &f.brain.electric[k];
    if ropes && t < s.flung && t - s.t_slam > SLAM_GAP && f.balls[o].boost > SLAM_BOOST {
        let at = f.balls[o].p;
        slam(f, k, at, DMG_SLAM);
        let back = unit(geom::scale(at, -1.0));
        if geom::norm(back) > 0.5 {
            let speed = geom::norm(f.balls[o].v);
            f.balls[o].v = geom::scale(back, speed);
        }
    }
}

/// It looks for the thunder that did not come: this step of it.
fn looks(f: &mut Fight, k: usize) {
    let Some(due) = f.brain.electric[k].dud else {
        return;
    };
    let b = (f.t - due) / f.rules.beat;
    let foe = f.balls[1 - k].p;
    let me = f.balls[k].p;
    if b >= dud::ON || (b > dud::LATE + 0.5 && f.brain.electric[k].t_boom < due) {
        f.brain.electric[k].dud = None;
        return;
    }
    // two steps back to it
    for (i, at) in dud::STEPS.into_iter().enumerate() {
        let new = b >= at && b - f.rules.dt / f.rules.beat < at;
        if new {
            let way = geom::sub(foe, me);
            let d = geom::norm(way);
            let near = STAND - 0.35;
            if d > near + 0.1 {
                let far = ((d - near) / (2 - i) as f64).min(1.35);
                let to = geom::add(me, geom::scale(way, far / d));
                step_to(f, k, to, 0.42, 0.0);
            }
        }
    }
}

/// The hardest blow the Electric took since it last looked, whether the enemy has begun a special, and whether it met a rope
/// (before the fight's handicaps and its own frailty).
fn hurt(f: &mut Fight, k: usize) -> (f64, bool) {
    let o = 1 - k;
    let from = f.brain.electric[k].seen.min(f.events.len());
    let new = &f.events[from..];
    let most = new
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(o) && e.i(3) == k as i64 && e.s(7) != "own")
        .map(|e| e.f(4))
        .fold(0.0, f64::max);
    let theirs = new
        .iter()
        .rev()
        .find(|e| e.kind == "ability" && e.who() == Some(o))
        .map(|e| e.t);
    let ropes = new.iter().any(|e| e.kind == "rope" && e.who() == Some(o));
    f.brain.electric[k].seen = f.events.len();
    if let Some(t) = theirs {
        f.brain.electric[k].t_theirs = t;
    }
    let guard = f.balls[k].guard.max(1e-9);
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[o]) * guard;
    (if scale > 1e-9 { most / scale } else { most }, ropes)
}

/// Whatever it is doing apart from its specials ends here.
fn cut(f: &mut Fight, k: usize) {
    if f.brain.electric[k].flight.take().is_some() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    let s = &mut f.brain.electric[k];
    s.bolt = None;
    s.dud = None;
    s.stride = None;
}

/// Which way it looks, this step: to the enemy when it plants, and never at the thunder.
fn face(f: &mut Fight, k: usize, dt: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let to = geom::sub(foe, me);
    let n = beats(f, k).unwrap_or(0.0);
    let s = &f.brain.electric[k];
    let mut fast = 9.0;
    let away = geom::scale(unit(to), -1.0);
    // from the enemy, along its way, and rather toward us
    let mut idly = geom::add(geom::scale(away, 0.75), geom::scale(D2, 0.6));
    if let Some(st) = s.stride
        && t < st.t1 + 0.6 * beat
    {
        let way = geom::sub(st.to, st.from);
        if geom::norm(way) > 0.1 {
            idly = geom::add(idly, geom::scale(unit(way), 0.6));
        }
    }
    if geom::dot(unit(idly), unit(to)) > 0.1 {
        idly = away;
    }
    let want = if let Some(sp) = &s.cube {
        sp.looks(f, k)
    } else if let Some(sp) = &s.legs {
        sp.looks(f)
    } else if let Some(sp) = &s.split {
        sp.looks(f)
    } else if let Some(due) = s.dud {
        let b = (t - due) / beat;
        if (dud::LOOKS..dud::LATE + 0.05).contains(&b) {
            to
        } else if b < dud::LOOKS || b < dud::LATE + 1.6 {
            // (it stands as it was; blown away, it does not turn its head)
            dirv(s.look)
        } else {
            idly
        }
    } else if n < 2.0 {
        away
    } else {
        match s.bolt {
            Some(b) if b.at == At::Held && b.toss != Some(true) => to,
            Some(b) if b.at != At::Held && t < b.due - (b.wait as f64 - 0.4) * beat && b.toss != Some(true) => to,
            _ if s.n == 0 => to,
            _ => {
                fast = 7.0;
                idly
            }
        }
    };
    let s = &mut f.brain.electric[k];
    if geom::norm(want) > 1e-6 {
        let d = geom::wrap(angle(want) - s.look);
        s.look = geom::wrap(s.look + clamp(d, -fast * dt * 1.8, fast * dt * 1.8));
    }
}

/// What it is doing, as the picture reads it: 0 strolls, 1 holds a bolt, 2 waits for its thunder, 3 looks at a dud, 4
/// DISTORTION, 5 TAPPING, 6 GUITAR SMASH.
fn doing(s: &State) -> i64 {
    if s.cube.is_some() {
        4
    } else if s.legs.is_some() {
        5
    } else if s.split.is_some() {
        6
    } else if s.dud.is_some() {
        3
    } else {
        match s.bolt {
            Some(b) if b.at == At::Held => 1,
            Some(_) => 2,
            None => 0,
        }
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.electric[k].t_pose {
        return;
    }
    let s = &mut f.brain.electric[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let fuse = s.bolt.is_some_and(|b| b.at == At::Foe);
    let does = if s.does != 0 { s.does } else { i64::from(fuse) };
    let step = s
        .stride
        .map_or(1.0, |st| clamp((t - st.t0) / (st.t1 - st.t0).max(1e-6), 0.0, 1.0));
    let data = vec![
        iv(doing(s)),
        fv(s.look),
        fv(step),
        fv(s.side),
        fv(s.me_z),
        iv(does),
        fv(s.foe_z),
    ];
    f.ev("el_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    let (hurt, ropes) = hurt(f, k);
    f.balls[k].guard = FRAIL * square::guard(f, k) * stilts::guard(f, k) * split::guard(f, k);
    if f.winner.is_none() {
        square::step(f, k, hurt);
        stilts::step(f, k);
        split::step(f, k);
        if !special(&f.brain.electric[k]) {
            bolt(f, k, hurt);
            looks(f, k);
            flying(f, k, ropes);
        }
        if let Some(b) = beats(f, k) {
            let n = (b + 1e-6).floor() as i64;
            if n != f.brain.electric[k].kb {
                f.brain.electric[k].kb = n;
                new_beat(f, k, n);
            }
        }
    }
    face(f, k, dt);
    let look = f.brain.electric[k].look;
    f.balls[k].th = look.rem_euclid(2.0 * PI);
    pose(f, k);
}

/// Whether something of enemy `o`'s own is under way that needs its feet.
fn moving(f: &Fight, o: usize) -> bool {
    super::harp::moving(f, o)
        || super::ukulele::holds(f, o)
        || super::cello::busy(f, o)
        || super::trombone::busy(f, o)
        || super::acoustic::holds(f, o)
        || super::bdrum::holds(f, o)
        || super::timpani::holds(f, o)
        || super::baritone::holds(f, o)
        || super::cfagott::holds(f, o)
        || super::tenor::holds(f, o)
}

/// The feet of an enemy `o` with a burning fuse on it, in its last beats: most run away from the Electric, some run after it.
pub fn runs(f: &Fight, o: usize, v: &View) -> Option<Want> {
    let k = 1 - o;
    if !on(f, k) {
        return None;
    }
    let b = f.brain.electric[k].bolt?;
    if b.at != At::Foe || b.wait == 1 || moving(f, o) {
        return None;
    }
    let left = (b.due - f.t) / v.beat;
    if b.late {
        // (it was caught in mid-step too, and it cannot believe it)
        return None;
    }
    if left > if b.wait == 4 { 1.5 } else { 1.0 } {
        return None;
    }
    let slow = if left < 0.5 { 0.6 } else { 1.0 };
    Some(if b.shares {
        let w = blocks::approach(v, 0.4, 1.0);
        Want {
            pace: slow,
            turn: 900.0,
            ..w
        }
    } else {
        let w = blocks::back_off(v, 4.5);
        Want {
            pace: 1.15 * slow,
            turn: 900.0,
            ..w
        }
    })
}

/// How it moves (`None`: the fighter is not one in this form): one step a beat, and it stands in between.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.electric[k];
    let mut w = Want {
        dir: v.u,
        pace: 0.0,
        turn: 5000.0,
        accel: 400.0,
        ropes: false,
    };
    if special(s) {
        return Some(w);
    }
    if let Some(st) = s.stride
        && f.t >= st.t0
        && f.t < st.t1
    {
        let way = geom::sub(st.to, v.me);
        let d = geom::norm(way);
        if d > 0.02 {
            let body = f.brain.minds[k].row.body().speed * pacing::heat(f, k);
            w.dir = geom::scale(way, 1.0 / d);
            w.pace = (d / (st.t1 - f.t).max(f.rules.dt) / v.v).min(2.2) / body.max(0.1);
        }
    }
    w.ropes = true;
    Some(w)
}

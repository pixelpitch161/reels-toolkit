//! MARIMBA's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-marimba-rework-design.md`): **NO
//! PEEKING**. It is at a piñata party, blindfolded and dizzy, with one enormous mallet, and it is certain that its enemy is
//! the piñata. A MARIMBA fights this way in a rework fight whose `forms` gives it form 2; form 1 (its starter, the ricochet
//! mallets of `kinds::mallets`) and every fight without `rework` keep the roster's weapon and abilities untouched. A form is
//! frozen once it is merged: a later rework of the Marimba is a form 3 beside this file.
//!
//! - **NO PEEKING** ([`bar`]), its standard attack, four beats: a spin, a stagger with two pokes, a wind-up, the WHACK. Each
//!   one that lands makes a paper cone pop out of the enemy; the one after the fifth bursts it.
//! - **YOUR TURN** ([`your_turn`]), **GRANDMA'S TURN** ([`grandma`]) and, low, **EVERYBODY'S TURN** ([`everybody`]). They go
//!   one at a time, and the low one cuts whatever it was doing. After it the Marimba fights with open eyes.
//! - Sweets lie on the floor ([`Sweet`]) and whoever steps on one slides; the Dad films from outside the upper ropes ([`Dad`])
//!   and always stands too close.
//!
//! Whoever it carries is put where it belongs after every step of the engine ([`hold`]).
//!
//! Its events are listed, number by number, in the design's last section: `mb_*` here and in [`bar`], `mba_*`, `mbb_*` and
//! `mbc_*` in the files of the three specials.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod bar;
pub mod everybody;
pub mod grandma;
#[cfg(test)]
mod tests;
pub mod your_turn;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "MARIMBA";
pub const FORM: i64 = 2;

/// The mallet's head: its radius before the first burst, after it and after the second.
pub const HEAD: [f64; 3] = [0.45, 0.5, 0.55];
/// Where the head is when nothing is going on, from the Marimba's middle, and how high.
const REST: V2 = [0.66, -0.66];
const REST_Z: f64 = 2.7;
/// Cones a piñata has: the next whack bursts it.
pub const CONES: i64 = 5;
/// Sweets that lie in the ring at a time.
const SWEETS: usize = 12;
/// How near a sweet a ball's middle must come to step on it, how fast it slides then (its knockback boost), for how long,
/// and beats until it can step on another.
const STEP_ON: f64 = 0.42;
const SLIDE: f64 = 0.85;
const SLIDE_S: f64 = 0.3;
const SLIDE_GAP: f64 = 7.0;
/// How far out the Dad stands, how fast he walks, how far from the corner post he stays, and seconds he is out of sight.
const DAD_OUT: f64 = 3.42;
const DAD_V: f64 = 1.9;
const DAD_POST: f64 = 0.9;
const DAD_DOWN: f64 = 1.3;
/// His last state.
pub const MUMMY: i64 = 5;
/// The corners: top, right, near, left on the screen.
pub const CORNERS: [V2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
/// Bars between two of its earned specials, so that the mallet stays what it is known for.
const BETWEEN: i64 = 2;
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
/// The share of a knock it takes in the middle of a bar.
const ROOTED: f64 = 0.35;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it counts
/// [`FRAIL`] times; less in the middle of a special, when it has given its mallet away.
pub(crate) const TUNE: f64 = 2.15;
pub(crate) const FRAIL: f64 = 1.45;
const GUARD_TURN: f64 = 0.7;
const GUARD_LOW: f64 = 0.4;
/// What a hit on it counts more while the mallet's head is stuck in the canvas.
const STUCK: f64 = 1.25;
/// How much harder or softer a hit can come out ([`sway`]), and all of a fight's: some days are better than others.
const SWAY: f64 = 0.3;
const DAY: f64 = 0.15;
/// What a rope takes from an enemy it whacked away.
const DMG_SLAM: f64 = 1.2;

/// A sweet on the floor.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sweet {
    id: i64,
    p: V2,
    /// When it lies there.
    lies: f64,
}

/// The Dad: where he is on his way along the two upper ropes (from the left corner, below 0, past the top one, 0, to the right one,
/// above 0), what has happened to him, and until when he is out of sight.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dad {
    u: f64,
    pub(super) state: i64,
    up: f64,
    /// The bar in which the mallet last found him.
    bar: i64,
}

/// The enemy flies: its way, with a point every twentieth of a unit.
#[derive(Clone, Debug)]
pub(super) struct Flight {
    way: Vec<V2>,
    t0: f64,
    t1: f64,
    /// The points of the way (their numbers) at which it meets a rope, and how many of them it has met.
    ropes: Vec<usize>,
    met: usize,
    /// How high it goes, and what a rope takes.
    high: f64,
    dmg: f64,
}

/// Whoever it carries: where, and whether something of the enemy's own moves its ball, so that its weapon has to wait too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a MARIMBA in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    bar: Option<bar::Bar>,
    /// Bars begun, bars the next earned special waits for, bursts, cones on the enemy.
    bars: i64,
    owed: i64,
    bursts: i64,
    cones: i64,
    /// It has burst its enemy: the next bar is one with four mallets.
    four: bool,
    /// The bar in which it was last certain of somebody else, and the last one with a whack and a backhand.
    wrong: i64,
    quick: i64,
    /// Its whacks into the floor since the last one that hit somebody.
    misses: i64,
    /// The mallet's head (x, y and how high), who has it (`mb_pose` number 7), and where it is stuck in the canvas.
    head: [f64; 3],
    holder: i64,
    stuck: Option<V2>,
    /// Where it thinks its enemy is, where it looks, and its eyes (`mb_pose` numbers 9 and 10).
    guess: V2,
    face: f64,
    eyes: i64,
    /// It has seen the little star: from then on it fights with open eyes.
    open: bool,
    t_free: f64,
    /// How hard its blows are in this fight ([`DAY`]).
    day: f64,
    lean: f64,
    sweets: Vec<Sweet>,
    n_sweets: i64,
    t_slid: f64,
    dad: Option<Dad>,
    flight: Option<Flight>,
    /// A twang on its way down the ropes: when it is at the enemy, and from which corner.
    twang: Option<(f64, usize)>,
    /// What it carries: the enemy, itself.
    foe: Option<Pin>,
    me: Option<Pin>,
    /// Where the enemy it let go was a step ago, and until when that matters ([`LEASH`]).
    leash: Option<(V2, f64)>,
    /// When the enemy's last special began.
    t_theirs: f64,
    /// The heights the picture draws them at, in ring units, and what is done to the enemy (`mb_pose` number 13).
    me_z: f64,
    foe_z: f64,
    does: i64,
    t_pose: f64,
    seen: usize,
    /// Its specials, one at a time, and how many of the first there have been.
    turn: Option<your_turn::Turn>,
    gran: Option<grandma::Gran>,
    every: Option<everybody::Every>,
    turns: i64,
    /// Which of its two earned specials came last.
    earned: Option<Special>,
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Turn,
    Gran,
    Every,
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

fn mix(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Fast at first, then slower and slower.
fn settle(u: f64) -> f64 {
    let v = 1.0 - clamp(u, 0.0, 1.0);
    1.0 - v * v * v
}

/// Up and down again between 0 and 1.
fn arch(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    4.0 * u * (1.0 - u)
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn angle(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn gap(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
}

fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// A place at the distance `d` from `p` toward `q` (the other way round if `d` is negative).
fn toward(p: V2, q: V2, d: f64) -> V2 {
    let to = geom::sub(q, p);
    let u = if geom::norm(to) > 1e-6 { unit(to) } else { U2 };
    geom::add(p, geom::scale(u, d))
}

/// Whether fighter `k` is a MARIMBA in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k)
        && matches!(
            kind,
            AbilityKind::Tremolo | AbilityKind::DeadStroke | AbilityKind::FiveOctaves
        )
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
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether fighter `o` can be taken hold of.
fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried
}

/// Whether the enemy has hold of fighter `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.marimba[k].me.is_none())
}

/// Whether nothing but the enemy's arms has hold of fighter `k`.
fn hugged(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.grabbed && !(b.held || b.pinned || b.smashed > 0.0 || b.carried || rewinding(f, k))
}

/// Whether fighter `k` is only carried along by something (a wave, a dive): its arms are its own, and a swing that has begun
/// goes on.
fn swept(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.carried && !(b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k))
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and waits with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let loose = footloose(f, o);
    if f.brain.marimba[k].foe.is_none() && f.grapple.gr[o].is_some() {
        grapple::release(f, o, "whack");
    }
    let b = &mut f.balls[o];
    let was = f.brain.marimba[k].foe;
    let whole = was.is_some_and(|q| q.whole || gap(b.p, q.p) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.marimba[k].foe = Some(Pin { p, whole });
}

/// The same, and it can do nothing of its own meanwhile: it hangs on a rope, holds a mallet it cannot see, or lies under a mountain
/// of sweets, and everybody has to be able to see that.
fn take_whole(f: &mut Fight, k: usize, p: V2) {
    take(f, k, p);
    if let Some(pin) = &mut f.brain.marimba[k].foe {
        pin.whole = true;
    }
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.marimba[k];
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

/// Puts the Marimba itself at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    f.brain.marimba[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// The Marimba is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.marimba[k];
    s.me_z = 0.0;
    if s.me.take().is_none() {
        return;
    }
    let v = f.rules.v;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.v = geom::scale(unit(to), v);
    b.boost = 0.0;
}

/// After every step's weapons: whoever a MARIMBA carries is where it carries it. An enemy that something of its own moved
/// meanwhile has a weapon that moves its feet, and that waits too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.marimba[k].leash {
            let p = f.balls[1 - k].p;
            let (to, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(to);
            let there = if d > most {
                geom::add(was, geom::scale(to, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.marimba[k].foe.is_none() && !f.balls[1 - k].carried;
            if on && d > most {
                f.balls[1 - k].p = there;
            }
            f.brain.marimba[k].leash = on.then_some((there, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.marimba[k];
            let Some(mut pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            let ball = &mut f.balls[b];
            if !own && gap(ball.p, pin.p) > 1e-6 {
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
                f.brain.marimba[k].foe = Some(pin);
            }
        }
    }
}

/// The share of a knock fighter `k` takes: a MARIMBA in the middle of a bar stands its ground, more or less.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) && f.brain.marimba[k].bar.is_some() {
        ROOTED
    } else {
        1.0
    }
}

/// Whether one of its specials is under way, or it has its enemy in hand: whoever wants to take hold of it waits.
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.marimba[k];
    on(f, k) && (special(s) || s.foe.is_some())
}

/// Whether MARIMBA `k` has its enemy in hand, or the whole party on its way: its enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.marimba[k];
    on(f, k) && (s.foe.is_some() || s.gran.is_some() || s.every.is_some())
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.marimba[k].ready {
        return;
    }
    let seen = f.events.len();
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let lean = f.rng.random();
    let day = 1.0 + f.rng.uniform(-DAY, DAY);
    let s = &mut f.brain.marimba[k];
    *s = State {
        ready: true,
        zero: s.zero,
        day,
        lean: if lean < 0.5 { -1.0 } else { 1.0 },
        seen,
        t_pose: -1.0,
        t_theirs: f64::NEG_INFINITY,
        t_slid: f64::NEG_INFINITY,
        wrong: -9,
        quick: -9,
        head: [me[0] + REST[0], me[1] + REST[1], REST_Z],
        guess: foe,
        face: angle(geom::sub(foe, me)),
        dad: Some(Dad {
            u: if me[0] - me[1] < 0.0 { -2.6 } else { 2.6 },
            state: 0,
            up: f64::NEG_INFINITY,
            bar: -9,
        }),
        ..State::default()
    };
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.turn.is_some() || s.gran.is_some() || s.every.is_some()
}

/// Whether nothing is going on: no bar and no special.
fn idle(s: &State) -> bool {
    s.bar.is_none() && !special(s)
}

/// The beat of its bar at the fight's time (0 to 3).
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    let zero = f.brain.marimba[k].zero?;
    Some((((f.t - zero) / f.rules.beat).round() as i64).rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.marimba[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp && !their_turn(f, k);
    let s = &f.brain.marimba[k];
    let earned = s.bars >= s.owed && b.ready.iter().flatten().any(|r| f.t + 0.5 * f.rules.beat >= *r);
    f.rules.a >= ROOM && (low || (earned && free(f, 1 - k)))
}

/// `fire`'s branch for it: YOUR TURN ([`your_turn`]), GRANDMA'S TURN ([`grandma`]) and EVERYBODY'S TURN ([`everybody`]); says
/// whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::Tremolo => Special::Turn,
        AbilityKind::DeadStroke => Special::Gran,
        _ => Special::Every,
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.marimba[k].zero.get_or_insert(zero);
    if special(&f.brain.marimba[k]) || lost(f, k) || f.rules.a < ROOM {
        // (only the workbench fires a special without asking [`taken`])
        return true;
    }
    cut(f, k);
    let s = &mut f.brain.marimba[k];
    s.owed = s.bars + BETWEEN;
    match sp {
        Special::Turn => {
            s.earned = Some(sp);
            your_turn::start(f, k);
        }
        Special::Gran => {
            s.earned = Some(sp);
            grandma::start(f, k);
        }
        Special::Every => everybody::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, YOUR TURN first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r))
}

/// Whether its special `ab` cannot start now: it is busy, or it is not that special's beat of the bar, or the enemy cannot be
/// taken hold of, or the ring is too small for it.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let s = &f.brain.marimba[k];
    if special(s) || lost(f, k) || f.rules.a < ROOM || stunned(f, k) {
        return true;
    }
    let Some(b) = beat_of_bar(f, k) else { return true };
    if b % 2 != 0 {
        return true;
    }
    let waits = !idle(s) || s.bars < s.owed || !free(f, 1 - k);
    match ab.kind {
        // the low one cuts whatever it is doing; it lets the enemy finish its number first
        AbilityKind::FiveOctaves => their_turn(f, k),
        AbilityKind::Tremolo => waits || (both_due(f, k) && s.earned == Some(Special::Turn)),
        _ => waits || (both_due(f, k) && s.earned != Some(Special::Turn)),
    }
}

/// Whether the enemy's own special is still going on: a picture as long as EVERYBODY'S TURN wants the ring to itself. (Nobody
/// says when a special is over, so it is given [`THEIRS`] beats; and nobody waits who is all but beaten.)
fn their_turn(f: &Fight, k: usize) -> bool {
    f.balls[k].hp > 0.45 * f.rules.low_hp && f.t < f.brain.marimba[k].t_theirs + THEIRS * f.rules.beat
}

/// How hard a blow comes out: its own dice. Without them every fight of a pair ends much alike, and the app's Auto-balance
/// finds no handicap that makes some pairs even.
fn sway(f: &mut Fight, k: usize) -> f64 {
    f.brain.marimba[k].day * (1.0 + f.rng.uniform(-SWAY, SWAY))
}

/// A blow of `dmg` (in points of a hundred) on the enemy at `at`: whether it landed.
fn blow(f: &mut Fight, k: usize, at: V2, dmg: f64, how: &str) -> bool {
    let dmg = dmg * sway(f, k) * TUNE;
    f.damage(k, 1 - k, dmg, how, at, 0)
}

/// The same, but it leaves the enemy alive: the joke is always finished.
fn soft_blow(f: &mut Fight, k: usize, at: V2, dmg: f64, how: &str) -> bool {
    let o = 1 - k;
    let mut dmg = dmg * sway(f, k) * TUNE;
    let b = &f.balls[o];
    let scale =
        f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
    if scale > 1e-9 {
        dmg = dmg.min((b.hp - 0.4) / scale);
    }
    dmg > 0.0 && f.damage(k, o, dmg, how, at, 0)
}

impl State {
    /// Its eyes when no special has the bandana (`mb_pose` number 10): under it, and once it has seen the little star it wears it
    /// on its forehead.
    fn covered(&self) -> i64 {
        if self.open { 2 } else { 0 }
    }
}

/// Whether the moment `i` of a special, at its beat `at`, has come: once.
fn once(done: &mut u32, i: u32, b: f64, at: f64) -> bool {
    let yes = *done & (1 << i) == 0 && b >= at;
    if yes {
        *done |= 1 << i;
    }
    yes
}

/// How big the mallet's head is now (its number, and its radius).
fn size(s: &State) -> i64 {
    s.bursts.min(HEAD.len() as i64 - 1)
}

fn head_r(s: &State) -> f64 {
    HEAD[size(s) as usize]
}

/// Another cone pops out of the enemy.
fn cone(f: &mut Fight, k: usize) {
    let at = f.balls[1 - k].p;
    let s = &mut f.brain.marimba[k];
    if s.cones >= CONES {
        return;
    }
    s.cones += 1;
    let n = s.cones;
    f.ev("mb_cone", k as i64, vec![iv(n), fv(at[0]), fv(at[1]), iv(0), iv(0)]);
}

/// `n` sweets fly out at `from` and lie round about, `far` units away at most; the oldest make room for them.
fn sweets(f: &mut Fight, k: usize, from: V2, n: usize, far: f64) {
    for _ in 0..n {
        let (a, r) = (f.rng.uniform(-PI, PI), f.rng.uniform(0.7, far.max(0.8)));
        let which = (f.rng.uniform(0.0, 10.0) as i64).clamp(0, 9);
        let secs = f.rng.uniform(0.4, 0.7);
        let to = inside(geom::add(from, geom::scale(dirv(a), r)), f.rules.a - 0.35);
        sweet(f, k, from, to, which, secs);
    }
}

/// One sweet flies from `from` to `to`; says its number.
fn sweet(f: &mut Fight, k: usize, from: V2, to: V2, which: i64, secs: f64) -> i64 {
    let t = f.t;
    let s = &mut f.brain.marimba[k];
    s.n_sweets += 1;
    let id = s.n_sweets;
    s.sweets.push(Sweet {
        id,
        p: to,
        lies: t + secs,
    });
    let old = (s.sweets.len() > SWEETS).then(|| s.sweets.remove(0).id);
    f.ev(
        "mb_sweet",
        k as i64,
        vec![
            iv(id),
            fv(from[0]),
            fv(from[1]),
            fv(to[0]),
            fv(to[1]),
            iv(which),
            fv(t + secs),
        ],
    );
    if let Some(id) = old {
        f.ev("mb_eaten", k as i64, vec![iv(id), iv(1)]);
    }
    id
}

/// Takes the sweet at the place `i` of the list off the floor, `how` as `mb_eaten` says it.
fn eat(f: &mut Fight, k: usize, i: usize, how: i64) -> Sweet {
    let q = f.brain.marimba[k].sweets.remove(i);
    f.ev("mb_eaten", k as i64, vec![iv(q.id), iv(how)]);
    q
}

/// An enemy that steps on a sweet slides on the way it was going, and cannot turn.
fn underfoot(f: &mut Fight, k: usize) {
    let (t, o) = (f.t, 1 - k);
    let s = &f.brain.marimba[k];
    let b = &f.balls[o];
    if s.foe.is_some()
        || t - s.t_slid < SLIDE_GAP * f.rules.beat
        || !super::in_control(f, o)
        || footloose(f, o)
        || geom::norm(b.v) < 0.8
    {
        return;
    }
    let Some(i) = s
        .sweets
        .iter()
        .position(|q| t > q.lies + 0.15 && gap(q.p, b.p) < STEP_ON)
    else {
        return;
    };
    eat(f, k, i, 0);
    let b = &mut f.balls[o];
    b.boost = b.boost.max(SLIDE);
    let (p, way) = (b.p, unit(b.v));
    f.brain.marimba[k].t_slid = t;
    f.ev(
        "mb_slide",
        k as i64,
        vec![iv(1), fv(p[0]), fv(p[1]), fv(way[0]), fv(way[1]), fv(t + SLIDE_S)],
    );
}

/// A way `l` long from `p` in the direction `a`, bending by `bend` on the whole, off the ropes like a ball: a point every
/// twentieth of a unit, and the points at which it meets a rope.
fn curve(p: V2, a: f64, l: f64, bend: f64, lim: f64) -> (Vec<V2>, Vec<usize>) {
    const D: f64 = 0.05;
    let n = (l / D).ceil().max(2.0) as usize;
    let (mut q, mut v, mut b) = (inside(p, lim), dirv(a), bend / n as f64);
    let mut pts = vec![q];
    let mut ropes = Vec::new();
    for i in 1..=n {
        let (c, s) = (dmath::cos(b), dmath::sin(b));
        v = [c * v[0] - s * v[1], s * v[0] + c * v[1]];
        q = geom::add(q, geom::scale(v, D));
        let mut met = false;
        for ax in 0..2 {
            if q[ax].abs() > lim {
                q[ax] = lim.copysign(q[ax]);
                if v[ax] * q[ax] > 0.0 {
                    v[ax] = -v[ax];
                    met = true;
                }
            }
        }
        if met {
            b = -b;
            // (a rope it slides along is one meeting, not twenty)
            if ropes.last().is_none_or(|&j| i - j > 8) {
                ropes.push(i);
            }
        }
        pts.push(q);
    }
    (pts, ropes)
}

/// The enemy is off along `way`, `far` units in `beats` beats and `high` high.
fn fling(f: &mut Fight, k: usize, way: V2, far: f64, beats: f64, high: f64) {
    let o = 1 - k;
    if !free(f, o) && f.brain.marimba[k].foe.is_none() {
        f.knock(o, way, 1.2);
        return;
    }
    let from = f.balls[o].p;
    let lim = f.rules.a - radius(f, o);
    let bend = f.rng.uniform(-0.4, 0.4);
    let (pts, ropes) = curve(from, angle(way), far, bend, lim);
    let (t, beat) = (f.t, f.rules.beat);
    f.brain.marimba[k].flight = Some(Flight {
        way: pts,
        t0: t,
        t1: t + (beats * beat).max(0.4),
        ropes,
        met: 0,
        high,
        dmg: DMG_SLAM,
    });
    let b = &mut f.balls[o];
    b.slow = 0.0;
    b.boost = 0.0;
    let p = &mut f.brain.pacing;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    take(f, k, from);
    f.brain.marimba[k].does = 1;
}

/// The enemy's flight, this step.
fn flight(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut w) = f.brain.marimba[k].flight.take() else {
        return;
    };
    if gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        return;
    }
    let u = clamp((f.t - w.t0) / (w.t1 - w.t0).max(1e-6), 0.0, 1.0);
    let i = u * (1.9 - 0.9 * u) * (w.way.len() - 1) as f64;
    let j = (i.floor() as usize).min(w.way.len() - 1);
    let p = lerp(w.way[j], w.way[(j + 1).min(w.way.len() - 1)], i - j as f64);
    take(f, k, p);
    let s = &mut f.brain.marimba[k];
    s.foe_z = w.high * arch(u);
    s.does = 1;
    while w.met < w.ropes.len() && i + 1e-6 >= w.ropes[w.met] as f64 {
        let at = w.way[w.ropes[w.met]];
        w.met += 1;
        slam(f, k, at, w.dmg);
    }
    if u < 1.0 && f.winner.is_none() {
        f.brain.marimba[k].flight = Some(w);
        return;
    }
    let n = w.way.len();
    let last = geom::sub(w.way[n - 1], w.way[n - 3.min(n)]);
    release(f, k, last, 0.3);
}

/// The enemy meets a rope at `at`, in flight: the move's own slam (the engine's comes once in a dozen beats).
fn slam(f: &mut Fight, k: usize, at: V2, dmg: f64) {
    let (t, o) = (f.t, 1 - k);
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    if blow(f, k, at, dmg, "rope_slam") {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    f.ev("mb_slam", k as i64, vec![fv(at[0]), fv(at[1])]);
}

/// Where the Dad stands at the place `u` of his way.
fn dad_at(u: f64) -> V2 {
    let a = u.abs().max(DAD_POST);
    let side = |u: f64| {
        if u < 0.0 {
            [-DAD_OUT, a - 3.0]
        } else {
            [a - 3.0, -DAD_OUT]
        }
    };
    if u.abs() >= DAD_POST {
        return side(u);
    }
    // round the back of the corner post
    let v = 0.5 + 0.5 * u / DAD_POST;
    let out = geom::scale(D2, -0.5 * arch(v));
    geom::add(lerp(side(-1.0), side(1.0), smooth(v)), out)
}

/// The place on the Dad's way nearest to `p`.
fn dad_near(p: V2) -> f64 {
    let at = |v: f64| clamp(v + 3.0, DAD_POST + 0.3, 4.9);
    if p[0] < p[1] { -at(p[1]) } else { at(p[0]) }
}

/// The Dad walks along the ropes to where he sees best, which is always too close.
fn dad(f: &mut Fight, k: usize, dt: f64) {
    let (t, me, foe) = (f.t, f.balls[k].p, f.balls[1 - k].p);
    let s = &mut f.brain.marimba[k];
    let film = match (&s.gran, &s.every) {
        (Some(_), _) | (_, Some(_)) => None,
        _ => Some(dad_near(lerp(me, foe, 0.35))),
    };
    let Some(d) = &mut s.dad else { return };
    if t < d.up {
        return;
    }
    if let Some(to) = film
        && (to - d.u).abs() > 0.35
    {
        d.u += clamp(to - d.u, -DAD_V * dt, DAD_V * dt);
    }
}

/// Whether the Dad is up and can still be bandaged by a whack of the standard attack.
fn dad_fits(s: &State) -> Option<V2> {
    let d = s.dad.as_ref()?;
    (d.state < MUMMY - 1).then(|| dad_at(d.u))
}

/// Something finds the Dad: out of sight, and up again in the next state. `by` as `mb_dad` says it.
fn bandage(f: &mut Fight, k: usize, by: i64) {
    let t = f.t;
    let s = &mut f.brain.marimba[k];
    let n = s.bars;
    let Some(d) = &mut s.dad else { return };
    d.state = (d.state + 1).min(MUMMY);
    d.up = t + DAD_DOWN;
    d.bar = n;
    let (state, up, at) = (d.state, d.up, dad_at(d.u));
    f.ev(
        "mb_dad",
        k as i64,
        vec![iv(state), fv(at[0]), fv(at[1]), iv(by), fv(up)],
    );
}

/// Whatever it is doing apart from its specials ends here: whoever is in flight is let go.
fn cut(f: &mut Fight, k: usize) {
    if f.brain.marimba[k].flight.take().is_some() || f.brain.marimba[k].foe.is_some() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    if f.brain.marimba[k].me.is_some() {
        set_down(f, k);
    }
    let s = &mut f.brain.marimba[k];
    s.stuck = None;
    s.holder = 0;
    if s.bar.take().is_some() {
        f.ev("mb_off", k as i64, Vec::<Value>::new());
    }
}

/// The hardest blow the Marimba took since it last looked, before the fight's handicaps and its own frailty; and it notes when
/// the enemy began a special.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.marimba[k].seen.min(f.events.len());
    let most = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .fold(0.0, f64::max);
    let theirs = f.events[from..]
        .iter()
        .rev()
        .find(|e| e.kind == "ability" && e.who() == Some(1 - k))
        .map(|e| e.t);
    f.brain.marimba[k].seen = f.events.len();
    if let Some(t) = theirs {
        f.brain.marimba[k].t_theirs = t;
    }
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * FRAIL;
    if scale > 1e-9 { most / scale } else { most }
}

/// The mallet hangs over the Marimba's shoulder again, or swings back there: `rate` is how fast (a second).
fn shoulder(f: &mut Fight, k: usize, dt: f64, rate: f64) {
    let me = f.balls[k].p;
    let bob = 0.08 * dmath::sin(PI * f.t / f.rules.beat);
    let s = &mut f.brain.marimba[k];
    let to = [me[0] + REST[0], me[1] + REST[1], REST_Z + s.me_z + bob];
    let u = 1.0 - dmath::exp(-rate * dt);
    for (h, to) in s.head.iter_mut().zip(to) {
        *h += (to - *h) * u;
    }
    if s.holder == 4 {
        s.holder = 0;
    }
}

/// Puts the mallet's head at `p`, `z` high.
fn put_head(f: &mut Fight, k: usize, p: V2, z: f64) {
    f.brain.marimba[k].head = [p[0], p[1], z];
}

/// The mallet's head on its way to `p`, `z` high, wherever it was: nearer by the share a second `rate` says.
fn steer(f: &mut Fight, k: usize, p: V2, z: f64, dt: f64, rate: f64) {
    let u = 1.0 - dmath::exp(-rate * dt);
    let h = &mut f.brain.marimba[k].head;
    for (h, to) in h.iter_mut().zip([p[0], p[1], z]) {
        *h += (to - *h) * u;
    }
}

/// The mallet's head comes down on `p`, `z` high, faster and faster: there are `left` seconds of `whole` left. It starts from
/// wherever it is.
fn falls(f: &mut Fight, k: usize, p: V2, z: f64, left: f64, whole: f64) {
    let far = |l: f64| {
        let v = 1.0 - clamp(l / whole, 0.0, 1.0);
        1.0 - v * v
    };
    let (now, was) = (far(left), far(left + f.rules.dt));
    let u = if was > 1e-9 { now / was } else { 0.0 };
    let h = &mut f.brain.marimba[k].head;
    for (h, to) in h.iter_mut().zip([p[0], p[1], z]) {
        *h = to + (*h - to) * u;
    }
}

/// Where the enemy is, or where it is held.
fn foe_at(f: &Fight, k: usize) -> V2 {
    f.brain.marimba[k].foe.map_or(f.balls[1 - k].p, |q| q.p)
}

/// Turns the Marimba's face toward `p`.
fn look(f: &mut Fight, k: usize, p: V2, dt: f64) {
    let to = geom::sub(p, f.balls[k].p);
    let s = &mut f.brain.marimba[k];
    if geom::norm(to) > 0.2 {
        let d = geom::wrap(angle(to) - s.face);
        s.face += clamp(d, -9.0 * dt, 9.0 * dt);
    }
}

/// The fighter's beat: the bars count from the fight's first, and on beats 1 and 3 it may begin one.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.marimba[k].zero.get_or_insert(zero);
    let s = &f.brain.marimba[k];
    if !idle(s)
        || t + 1e-6 < s.t_free
        || (beat_of_bar(f, k).unwrap_or(0) % 2 != 0)
        || due(f, k)
        || f.winner.is_some()
        || (lost(f, k) && !hugged(f, k))
    {
        return;
    }
    bar::begin(f, k);
}

/// What it is doing, as the picture reads it.
fn doing(s: &State) -> i64 {
    if s.turn.is_some() {
        2
    } else if s.gran.is_some() {
        3
    } else if s.every.is_some() {
        4
    } else {
        i64::from(s.bar.is_some())
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.marimba[k].t_pose {
        return;
    }
    let s = &mut f.brain.marimba[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let d = s.dad.unwrap_or(Dad {
        u: 2.0,
        state: 0,
        up: 0.0,
        bar: 0,
    });
    let at = dad_at(d.u);
    let slides = t < s.t_slid + SLIDE_S && s.does == 0;
    let data = vec![
        iv(doing(s)),
        fv(s.head[0]),
        fv(s.head[1]),
        fv(s.head[2]),
        iv(s.holder),
        iv(size(s)),
        fv(s.face),
        iv(s.eyes),
        fv(s.me_z),
        fv(s.foe_z),
        iv(if slides { 10 } else { s.does }),
        iv(s.cones),
        fv(at[0]),
        fv(at[1]),
        iv(d.state),
        bv(t < d.up),
    ];
    f.ev("mb_pose", k as i64, data);
}

/// The fighter's step. `true`: the ricochet mallets of its first form are off (this form is on).
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    let s = &f.brain.marimba[k];
    let less = if s.every.is_some() {
        GUARD_LOW
    } else if special(s) {
        GUARD_TURN
    } else if s.stuck.is_some() {
        STUCK
    } else {
        1.0
    };
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL * less;
    let hurt = hurt(f, k);
    if hurt > 0.0 {
        // a blow tells it where its enemy is
        f.brain.marimba[k].guess = f.balls[1 - k].p;
    }
    if f.winner.is_none() {
        your_turn::step(f, k, dt);
        grandma::step(f, k, dt);
        everybody::step(f, k, dt);
        flight(f, k);
        if !special(&f.brain.marimba[k]) {
            bar::step(f, k, dt, hurt);
        }
        bar::twang(f, k);
        underfoot(f, k);
        dad(f, k, dt);
    }
    let face = f.brain.marimba[k].face;
    f.balls[k].th = face.rem_euclid(TAU);
    pose(f, k);
    true
}

/// Straight to the place `to`, at most `pace` fast, and still once it is there.
fn go(v: &View, to: V2, pace: f64) -> Want {
    let d = geom::sub(inside(to, v.lim), v.me);
    let far = geom::norm(d);
    Want {
        dir: if far > 1e-6 { unit(d) } else { v.u },
        pace: clamp(far / (v.v * 0.1), 0.0, pace),
        turn: 900.0,
        accel: 22.0,
        ropes: true,
    }
}

/// How it moves (`None`: the fighter is not one in this form).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    if let Some(w) = your_turn::want(f, k, v)
        .or_else(|| grandma::want(f, k, v))
        .or_else(|| everybody::want(f, k, v))
        .or_else(|| bar::want(f, k, v))
    {
        return Some(w);
    }
    Some(blocks::keep(v, 2.1, 0.6))
}

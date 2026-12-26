//! TRUMPET's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-trumpet-rework-design.md`): **THE
//! ROYAL TREATMENT**. A herald honours its enemy, and every honour flattens it; the enemy keeps every honour it gets. A
//! TRUMPET fights this way in a rework fight whose `forms` gives it form 2; form 1 (its starter, the valve combo) and every
//! fight without `rework` keep the roster's weapon and abilities untouched. A form is frozen once it is merged: a later
//! rework of the Trumpet is a form 3 beside this file.
//!
//! - **RED CARPET** ([`Phrase`]), its standard attack, six beats: a heavy rolled carpet drops in front of it (0), a glove kicks
//!   it off (1), it hits and unrolls under the enemy, whose feet stick in it (2), the herald walks up on it: ta (3), ta (3.5),
//!   TAAA (4), and the enemy flies into the ropes ([`Flight`]). It bows (5), whether it has hit or not.
//! - Where the enemy is decides how a phrase goes ([`Kind`]): on an old carpet, which is pulled in with the enemy on it; too
//!   near for one, which is gloves only; against the ropes, where it is rolled up in the carpet ([`Wrap`]); out of reach at
//!   the TAAA, which then waits (the fermata). A roll that finds nobody comes back off the ropes.
//! - The honours ([`Honour`]) are heavy: each makes the enemy a little slower.
//! - **KNIGHTY KNIGHT** ([`knight`]), **GUARD OF HONOR** ([`guard`]) and, low, **IF THE CROWN FITS** ([`crown`]). They go one
//!   at a time, and the low one cuts whatever it was doing. After the crown the whole floor is red.
//!
//! Whoever it carries (the enemy on a carpet, in flight or in a special; itself, on its way to its place in one) is put where
//! it belongs after every step of the engine ([`hold`]).
//!
//! Events: `tp_pose` (30 a second: what it is doing ([`doing`]), which way it faces, what the enemy is doing (0 its own thing, 1
//! stuck on a carpet, 2 flying, 3 pulled in, 4 rolled up, 5 flat, 6 bowled along, 7 hauled up the avenue, 8 in front of the
//! great roll, 9 under the crown), its height, the herald's own height, for how many beats its special has been going on); `tp_start` (which kind of phrase, when it began, when
//! the ta, the ta and the TAAA are due, which phrase of the fight); `tp_drop` (the carpet's number, x, y, way x, y, when it is
//! kicked, 1 if it is the hand towel); `tp_aim` (its number, x, y, way x, y: from here on it is decided); `tp_kick` (the same);
//! `tp_at` (its number, x, y, way x, y, 0 on its way, 1 under the enemy, 2 on its way back; 60 a second); `tp_bowl` (its number,
//! x, y, way x, y, 1 on its way back); `tp_rope` (its number, x, y, way x, y); `tp_laid` (its number, from x, y, to x, y, until
//! when it lies); `tp_gone` (its number, 0 it is taken away, 1 pulled, 2 rolled up); `tp_log` (when, until when: the herald runs on its own roll);
//! `tp_grip` (the carpet's number, -1 for the red floor, x, y, when it is pulled); `tp_yank` (its number, from x, y, to x, y,
//! when, until when, 1 if the enemy is on it); `tp_fist` (which glove, when it lands, 1 if it is the backhand); `tp_ta` (which
//! blow of the three, x, y, way x, y, 1 if it landed, 1 if it is the backhand); `tp_hold` (x, y: the fermata begins); `tp_wrap`
//! (the carpet's number, x, y, when it is kicked open); `tp_whap` (which, x, y); `tp_open` (x, y, way x, y); `tp_fly` (x, y, way x,
//! y, when it lands); `tp_slam` (x, y); `tp_honour` (which ([`Honour`]), how many of it now); `tp_bow` (when, until when);
//! `tp_off` (the phrase was broken off). The specials' events are in their files. Hits: `roll`, `yank`, `ta`, `taaa`, `whap`,
//! `rope_slam`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod crown;
pub mod guard;
pub mod knight;
#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "TRUMPET";
pub const FORM: i64 = 2;

/// Beats of a phrase with a carpet: the kick, the roll's arrival, ta, ta, TAAA.
pub const KICK: f64 = 1.0;
pub const ARRIVES: f64 = 2.0;
const CARPET: [f64; 3] = [3.0, 3.5, 4.0];
/// Of one in which an old carpet is pulled in: the yank, and the three blows.
pub const YANK: f64 = 1.0;
const PULL: [f64; 3] = [2.0, 2.5, 3.0];
/// Of one with the gloves only.
const COMBO: [f64; 3] = [1.0, 1.5, 2.0];
/// Half a carpet's width, and how thick the roll is.
pub const HALF: f64 = 0.62;
pub const THICK: f64 = 0.42;
/// How far in front of the herald the roll drops, and until when (beats) it can still be turned.
const AHEAD: f64 = 1.05;
const AIMS: f64 = 0.45;
/// How fast it rolls (ring units a second), at least and at most, and how far it steers on its way (radians, and a second).
const SLOWEST: f64 = 4.4;
const FASTEST: f64 = 9.5;
const STEERS: f64 = 0.6;
const STEER: f64 = 1.9;
/// How fast it comes back off the ropes.
const BACK: f64 = 6.0;
/// How far beyond whoever it hit it unrolls, and how many beats that takes.
const BEYOND: f64 = 0.95;
const UNDER: f64 = 0.35;
/// Beats an enemy's feet stick in the carpet, and what is left of its speed.
const STICK: f64 = 2.3;
const STICKY: f64 = 0.16;
/// How far the gloves reach, from ball to ball: the two small ones, and the big one; what a landed TAAA adds, and at most.
const SMALL: f64 = 2.3;
const BIG: f64 = 2.7;
const GROW: f64 = 0.04;
const GROWN: f64 = 0.3;
/// Seconds a glove takes to its target.
pub const FIST: f64 = 0.1;
/// The fermata: how many beats late the TAAA can come, how often in a fight, and how near the enemy must be for it.
const LATE: f64 = 2.0;
const FERMATAS: i64 = 2;
const HOPES: f64 = 4.4;
/// Beats a flight takes, how far it goes, and how much it bends.
const FLY: f64 = 1.25;
const FAR: f64 = 3.4;
const BEND_MOST: f64 = 0.35;
/// With less room than this behind it an enemy is rolled up instead.
const NO_ROOM: f64 = 1.15;
/// Beats of that: the two blows on the roll, and the kick that opens it.
const WHAPS: [f64; 2] = [1.0, 1.5];
const OPENS: f64 = 2.0;
/// How many old carpets lie at most, and for how many beats.
const LIE: usize = 2;
const LIES: f64 = 22.0;
/// Nearer than this it needs no carpet.
const NEAR: f64 = 1.75;
/// Beats of its bow, and of strolling after a phrase.
const BOW: f64 = 1.6;
const REST: f64 = 0.5;
/// How much slower each honour makes the enemy, and how many of them count.
const HEAVY: f64 = 0.04;
const HEAVIEST: i64 = 6;
/// The share of a knock it takes in the middle of a phrase.
const ROOTED: f64 = 0.35;
/// Phrases between two of its earned specials, so that the carpet stays what it is known for.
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

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it
/// counts [`FRAIL`] times.
pub(crate) const TUNE: f64 = 2.0;
pub(crate) const FRAIL: f64 = 1.35;
const DMG_ROLL: f64 = 2.4;
const DMG_YANK: f64 = 1.2;
const DMG_TA: f64 = 1.1;
const DMG_TAAA: f64 = 4.4;
const DMG_WHAP: f64 = 1.3;
const DMG_SLAM: f64 = 1.8;
/// How much harder or softer a whole phrase can come out ([`sway`]), and all of a fight.
const SWAY: f64 = 0.4;
const DAY: f64 = 0.15;

/// What the enemy wears from now on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum Honour {
    Plume = 0,
    Medal = 1,
    Helmet = 2,
    Sash = 3,
    Crown = 4,
}

/// How a phrase goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A new carpet.
    Carpet,
    /// An old one is pulled in.
    Pull,
    /// Gloves only.
    Combo,
}

/// What the roll does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Roll {
    /// It lies in front of the herald.
    Lies,
    /// It is on its way; how far it has steered.
    Goes { turned: f64 },
    /// It runs out under the enemy, from where, to where, from when to when.
    Under { from: V2, to: V2, t0: f64, t1: f64 },
    /// The ropes have sent it back.
    Back,
    /// There is none (any more).
    Gone,
}

/// The enemy is rolled up in the carpet, since when; how many blows it has had.
#[derive(Clone, Copy, Debug)]
struct Wrap {
    t0: f64,
    p: V2,
    whaps: usize,
}

/// The attack, from the bow over the roll to the TAAA.
#[derive(Clone, Copy, Debug)]
struct Phrase {
    kind: Kind,
    t0: f64,
    /// When its three blows are due, how many are done, how many have been announced.
    blows: [f64; 3],
    done: usize,
    told: usize,
    /// The carpet: its number, where it began, where the roll is, which way it goes, whether its way is decided.
    id: i64,
    from: V2,
    at: V2,
    u: V2,
    aimed: bool,
    roll: Roll,
    /// Whether the roll has found the enemy, whether the enemy rides on a pulled carpet.
    hit: bool,
    rides: Option<(V2, V2)>,
    /// Whether the TAAA waits for the enemy; whether it is struck backwards.
    late: bool,
    back: bool,
    wrap: Option<Wrap>,
    /// How hard its blows are.
    force: f64,
}

/// What it is doing apart from its specials. (There is one of these a fighter, so a phrase may be big.)
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    #[default]
    Stroll,
    Phrase(Phrase),
    /// It bows until then.
    Bow {
        t1: f64,
    },
}

/// The enemy flies.
#[derive(Clone, Debug)]
struct Flight {
    /// The way, a point every step of it, with when it is there.
    way: Vec<V2>,
    t0: f64,
    t1: f64,
    /// The points of the way (their numbers) at which it meets a rope, and how many of them it has met.
    ropes: Vec<usize>,
    met: usize,
    /// What it takes at the first rope.
    dmg: f64,
}

/// An old carpet on the floor.
#[derive(Clone, Copy, Debug)]
struct Lane {
    id: i64,
    a: V2,
    b: V2,
    until: f64,
}

/// Whoever it carries: where, and whether something of the enemy's own moves its ball, so that its weapon has to wait too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a TRUMPET in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    mode: Mode,
    /// Which way it faces.
    th: f64,
    /// Phrases begun, carpets rolled out, TAAAs landed, fermatas held; how many phrases the next earned special waits for.
    n: i64,
    carpets: i64,
    taaas: i64,
    fermatas: i64,
    owed: i64,
    /// Whether the hand towel has been, the kind of the last phrase, whether the last enemy to be rolled up was the last.
    towel: bool,
    last: Option<Kind>,
    wrapped: bool,
    t_free: f64,
    /// How hard its blows are in this fight ([`DAY`]), and how it strolls until its next phrase, from -1 to 1.
    day: f64,
    mood: f64,
    flight: Option<Flight>,
    lanes: Vec<Lane>,
    /// The whole floor is red.
    red: bool,
    /// The honours the enemy wears, by their numbers ([`Honour`]).
    worn: [i64; 5],
    /// Until when the enemy sticks to a carpet.
    t_stuck: f64,
    /// What it carries: the enemy, itself.
    foe: Option<Pin>,
    me: Option<Pin>,
    /// Where the enemy it let go was a step ago, and until when that matters ([`LEASH`]).
    leash: Option<(V2, f64)>,
    /// When the enemy's last special began.
    t_theirs: f64,
    /// The heights the picture draws them at, in ring units.
    foe_z: f64,
    me_z: f64,
    /// What the enemy is doing for the picture, while something has it.
    does: i64,
    t_pose: f64,
    t_at: f64,
    seen: usize,
    /// Its specials, one at a time, and how many of each there have been.
    knight: Option<knight::Knight>,
    guard: Option<guard::Guard>,
    crown: Option<crown::Crown>,
    knights: i64,
    guards: i64,
    /// Which of its two earned specials came last.
    earned: Option<Special>,
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Knight,
    Guard,
    Crown,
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

fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

fn far(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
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

/// Whether fighter `k` is a TRUMPET in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Shockwave | AbilityKind::Haste | AbilityKind::Beam)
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
    let own = f.brain.trumpet[k].me.is_some();
    (b.held && !own) || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k) || (b.carried && !own)
}

/// Whether nothing but the enemy's arms has hold of fighter `k`.
fn hugged(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.grabbed && !(b.held || b.pinned || b.smashed > 0.0 || b.carried || rewinding(f, k))
}

/// The enemy's arms let go of fighter `k`, or of whatever they reach for.
fn unhug(f: &mut Fight, k: usize) {
    if f.grapple.gr[1 - k].is_some() {
        grapple::release(f, 1 - k, "royal");
    }
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and waits with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let loose = footloose(f, o);
    if f.brain.trumpet[k].foe.is_none() {
        unhug(f, k);
    }
    let b = &mut f.balls[o];
    let was = f.brain.trumpet[k].foe;
    let whole = was.is_some_and(|q| q.whole || far(b.p, q.p) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.trumpet[k].foe = Some(Pin { p, whole });
}

/// Where the enemy is: where it is held, whatever a leap of its own has just done with its ball.
fn whereabouts(f: &Fight, k: usize) -> V2 {
    f.brain.trumpet[k].foe.map_or(f.balls[1 - k].p, |q| q.p)
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, whereabouts(f, k));
    let s = &mut f.brain.trumpet[k];
    if s.foe.take().is_none() {
        return;
    }
    s.foe_z = 0.0;
    s.does = 0;
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    b.p = p;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts the herald itself at `p`. (Held, too: whoever wants to take hold of it meanwhile finds it taken.)
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    f.brain.trumpet[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.held = true;
    b.p = p;
}

/// The herald is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.trumpet[k];
    s.me_z = 0.0;
    if s.me.take().is_none() {
        return;
    }
    let v = f.rules.v;
    let lim = f.rules.a - radius(f, k);
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.held = false;
    b.p = inside(b.p, lim);
    b.v = geom::scale(unit(to), v);
    b.boost = 0.0;
}

/// After every step's weapons: whoever a TRUMPET carries is where it carries it, and whoever is under its crown stays there.
/// An enemy that something of its own moved meanwhile has a weapon that moves its feet, and that waits too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.trumpet[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.trumpet[k].foe.is_none() && !f.balls[1 - k].carried;
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.trumpet[k].leash = on.then_some((to, until));
        }
        crown::fence(f, k);
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.trumpet[k];
            let Some(mut pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            let ball = &mut f.balls[b];
            if !own && far(ball.p, pin.p) > 1e-6 {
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
                f.brain.trumpet[k].foe = Some(pin);
            }
        }
    }
}

/// The share of a knock fighter `k` takes: a herald in the middle of a phrase stands its ground, more or less.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) && (matches!(f.brain.trumpet[k].mode, Mode::Phrase(_)) || special(&f.brain.trumpet[k])) {
        ROOTED
    } else {
        1.0
    }
}

/// Whether one of its specials is under way, or it has its enemy in hand: whoever wants to take hold of it waits.
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.trumpet[k];
    on(f, k) && (special(s) || s.foe.is_some())
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.trumpet[k].ready {
        return;
    }
    let seen = f.events.len();
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let mood = f.rng.uniform(-1.0, 1.0);
    let day = 1.0 + f.rng.uniform(-DAY, DAY);
    let s = &mut f.brain.trumpet[k];
    *s = State {
        ready: true,
        zero: s.zero,
        day,
        mood,
        seen,
        th: angle(to),
        t_pose: -1.0,
        t_theirs: f64::NEG_INFINITY,
        ..State::default()
    };
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.knight.is_some() || s.guard.is_some() || s.crown.is_some()
}

/// Whether it strolls: no phrase and no special under way, and nobody in flight.
fn idle(s: &State) -> bool {
    matches!(s.mode, Mode::Stroll) && !special(s) && s.flight.is_none()
}

/// The beat of its bar at the fight's time (0 to 3).
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    let zero = f.brain.trumpet[k].zero?;
    let kb = ((f.t - zero) / f.rules.beat).round() as i64;
    Some(kb.rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.trumpet[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp && !their_turn(f, k);
    let s = &f.brain.trumpet[k];
    let earned = s.n >= s.owed && b.ready.iter().flatten().any(|r| f.t + 0.5 * f.rules.beat >= *r);
    f.rules.a >= ROOM && free(f, 1 - k) && (low || earned)
}

/// `fire`'s branch for it: KNIGHTY KNIGHT ([`knight`]), GUARD OF HONOR ([`guard`]) and IF THE CROWN FITS ([`crown`]); says
/// whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::Shockwave => Special::Knight,
        AbilityKind::Haste => Special::Guard,
        _ => Special::Crown,
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.trumpet[k].zero.get_or_insert(zero);
    if special(&f.brain.trumpet[k]) || lost(f, k) || f.rules.a < ROOM {
        // (only the workbench fires a special without asking [`taken`])
        return true;
    }
    cut(f, k);
    let s = &mut f.brain.trumpet[k];
    s.owed = s.n + BETWEEN;
    match sp {
        Special::Knight => {
            s.earned = Some(sp);
            knight::start(f, k);
        }
        Special::Guard => {
            s.earned = Some(sp);
            guard::start(f, k);
        }
        Special::Crown => crown::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, KNIGHTY KNIGHT first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r))
}

/// Whether its special `ab` cannot start now: it is busy, or it is not that special's beat of the bar, or the enemy
/// cannot be taken hold of, or the ring is too small for it.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let s = &f.brain.trumpet[k];
    if special(s) || lost(f, k) || f.rules.a < ROOM || stunned(f, k) {
        return true;
    }
    let Some(b) = beat_of_bar(f, k) else { return true };
    let even = b.rem_euclid(2) == 0;
    match ab.kind {
        // the low one cuts whatever it is doing; it lets the enemy finish its number first
        AbilityKind::Beam => their_turn(f, k) || !even || gripped(f, 1 - k),
        AbilityKind::Shockwave => {
            !idle(s)
                || !even
                || s.n < s.owed
                || !free(f, 1 - k)
                || (both_due(f, k) && s.earned == Some(Special::Knight))
        }
        _ => {
            !idle(s)
                || !even
                || s.n < s.owed
                || !free(f, 1 - k)
                || (both_due(f, k) && s.earned != Some(Special::Knight))
        }
    }
}

/// Whether the enemy's own special is still going on: a picture as long as IF THE CROWN FITS wants the ring to itself.
/// (Nobody says when a special is over, so it is given [`THEIRS`] beats; and nobody waits who is all but beaten.)
fn their_turn(f: &Fight, k: usize) -> bool {
    f.balls[k].hp > 0.45 * f.rules.low_hp && f.t < f.brain.trumpet[k].t_theirs + THEIRS * f.rules.beat
}

/// Whether TRUMPET `k` has its enemy on a carpet, in the air or in a special that needs it whole: its enemy's own specials
/// wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.trumpet[k];
    on(f, k) && (s.foe.is_some() || s.guard.is_some() || s.crown.is_some())
}

/// How hard a whole phrase or special comes out: its own dice. Without them every fight of a pair ends much alike, and the
/// app's Auto-balance finds no handicap that makes some pairs even.
fn sway(f: &mut Fight, k: usize) -> f64 {
    f.brain.trumpet[k].day * (1.0 + f.rng.uniform(-SWAY, SWAY))
}

/// A blow of `dmg` on the enemy at `p` that leaves it alive: the joke is always finished.
fn soft_blow(f: &mut Fight, k: usize, p: V2, dmg: f64, how: &str) -> bool {
    let o = 1 - k;
    let mut dmg = dmg * TUNE;
    let b = &f.balls[o];
    let scale =
        f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
    if scale > 1e-9 {
        dmg = dmg.min((b.hp - 0.4) / scale);
    }
    dmg > 0.0 && f.damage(k, o, dmg, how, p, 0)
}

/// The enemy gets an honour, and keeps it.
fn honour(f: &mut Fight, k: usize, what: Honour) {
    let i = what as usize;
    f.brain.trumpet[k].worn[i] += 1;
    let n = f.brain.trumpet[k].worn[i];
    f.ev("tp_honour", k as i64, vec![iv(what as i64), iv(n)]);
}

/// Makes the enemy slow for `secs` more, down to `mult` of its speed.
fn slow(f: &mut Fight, k: usize, secs: f64, mult: f64) {
    let b = &mut f.balls[1 - k];
    b.slow_mult = if b.slow > 1e-9 { b.slow_mult.min(mult) } else { mult };
    b.slow = b.slow.max(secs);
}

/// How far the glove of blow `i` reaches, from ball to ball.
fn reach(s: &State, i: usize) -> f64 {
    let grown = (GROW * s.taaas as f64).min(GROWN);
    grown + if i == 2 { BIG } else { SMALL }
}

/// The old carpet the enemy stands on, if any (`more`: how far beside it still counts).
fn under(f: &Fight, k: usize, more: f64) -> Option<Lane> {
    let p = f.balls[1 - k].p;
    let t = f.t;
    f.brain.trumpet[k].lanes.iter().copied().find(|l| {
        let u = unit(geom::sub(l.b, l.a));
        let rel = geom::sub(p, l.a);
        let along = geom::dot(rel, u);
        t < l.until && along > -more && along < far(l.a, l.b) + more && geom::dot(rel, perp(u)).abs() < HALF + more
    })
}

/// The fighter's beat: the bars count from the fight's first, and on every other beat it may begin a phrase.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.trumpet[k].zero.get_or_insert(zero);
    let s = &f.brain.trumpet[k];
    let o = 1 - k;
    if !idle(s)
        || beat_of_bar(f, k).is_none_or(|b| b % 2 != 0)
        || t + 0.25 * beat < s.t_free
        || due(f, k)
        || f.winner.is_some()
        || lost(f, k)
        || gripped(f, o)
        || f.balls[k].boost > super::STAGGER
    {
        return;
    }
    let t0 = on_beat(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let d = far(me, foe);
    let old = under(f, k, 0.3);
    let kind = if s.red {
        // no carpet on a carpet
        if d < NEAR && s.last != Some(Kind::Combo) {
            Kind::Combo
        } else {
            Kind::Pull
        }
    } else if old.is_some() && d > 1.2 && free(f, o) {
        Kind::Pull
    } else if d < NEAR && s.last != Some(Kind::Combo) && s.n > 0 {
        Kind::Combo
    } else {
        Kind::Carpet
    };
    let force = sway(f, k);
    let u = unit(geom::sub(foe, me));
    let s = &mut f.brain.trumpet[k];
    s.n += 1;
    s.last = Some(kind);
    let n = s.n;
    let towel = kind == Kind::Carpet && !s.towel && n >= 4 && d > 2.0;
    s.towel |= towel;
    let id = match kind {
        Kind::Carpet => {
            s.carpets += 1;
            s.carpets
        }
        _ => old.map_or(-1, |l| l.id),
    };
    let beats = match kind {
        Kind::Carpet => CARPET,
        Kind::Pull => PULL,
        Kind::Combo => COMBO,
    };
    let from = geom::add(me, geom::scale(u, AHEAD));
    let p = Phrase {
        kind,
        t0,
        blows: beats.map(|b| t0 + b * beat),
        done: 0,
        told: 0,
        id,
        from,
        at: from,
        u,
        aimed: false,
        roll: if kind == Kind::Carpet { Roll::Lies } else { Roll::Gone },
        hit: false,
        rides: None,
        late: false,
        back: false,
        wrap: None,
        force,
    };
    s.mode = Mode::Phrase(p);
    f.ev(
        "tp_start",
        k as i64,
        vec![
            iv(kind as i64),
            fv(t0),
            fv(p.blows[0]),
            fv(p.blows[1]),
            fv(p.blows[2]),
            iv(n),
        ],
    );
    match kind {
        Kind::Carpet => f.ev(
            "tp_drop",
            k as i64,
            vec![
                iv(id),
                fv(from[0]),
                fv(from[1]),
                fv(u[0]),
                fv(u[1]),
                fv(t0 + KICK * beat),
                bv(towel),
            ],
        ),
        Kind::Pull => {
            let at = grip(f, k, old);
            f.ev(
                "tp_grip",
                k as i64,
                vec![iv(id), fv(at[0]), fv(at[1]), fv(t0 + YANK * beat)],
            );
        }
        Kind::Combo => {}
    }
}

/// Where the gloves take hold of the carpet `l`: at its end nearer to the herald; of the red floor, right in front of it.
fn grip(f: &Fight, k: usize, l: Option<Lane>) -> V2 {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    match l {
        Some(l) if far(l.b, me) < far(l.a, me) => l.b,
        Some(l) => l.a,
        None => geom::add(me, geom::scale(unit(geom::sub(foe, me)), 0.9)),
    }
}

/// What the phrase does this step.
fn phrase(f: &mut Fight, k: usize, mut p: Phrase) {
    let away = lost(f, k) && !hugged(f, k);
    if away && !(p.kind == Kind::Carpet && p.wrap.is_none() && p.roll != Roll::Lies) {
        // (a roll that has been kicked needs nobody any more; anything else does)
        broken(f, k, &p);
        return;
    }
    if p.wrap.is_some() {
        rolled(f, k, p);
        return;
    }
    match p.kind {
        Kind::Carpet => roll(f, k, &mut p),
        Kind::Pull => pull(f, k, &mut p),
        Kind::Combo => {}
    }
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    if away {
        // whatever has hold of it: the ta it misses is gone, the TAAA waits a little
        if t + FIST >= p.blows[p.done.min(2)] && p.roll != Roll::Back {
            p.told = p.told.min(p.done);
            if p.done < 2 {
                p.done += 1;
                p.told = p.done;
            } else if p.blows[2] - p.t0 < (CARPET[2] + LATE) * beat - 1e-6 && matches!(p.roll, Roll::Gone) {
                p.blows[2] += 0.5 * beat;
            } else if matches!(p.roll, Roll::Gone) {
                broken(f, k, &p);
                return;
            }
        }
        f.brain.trumpet[k].mode = Mode::Phrase(p);
        return;
    }
    let i = p.done;
    let d = far(f.balls[k].p, whereabouts(f, k));
    let due = p.blows[i];
    // a carpet that found nobody is followed by a bow, not by blows; unless the enemy stands right behind it
    if p.kind == Kind::Carpet && !p.hit && t + FIST >= p.blows[0] {
        if !p.back && i == 0 && d < reach(&f.brain.trumpet[k], 2) - 0.2 && free(f, o) {
            p.back = true;
            p.done = 2;
            p.told = 2;
            f.brain.trumpet[k].mode = Mode::Phrase(p);
            return;
        }
        if !p.back {
            if matches!(p.roll, Roll::Goes { .. } | Roll::Back) && t < p.blows[2] + beat {
                // (it is still under way: it may find somebody yet)
                f.brain.trumpet[k].mode = Mode::Phrase(p);
                return;
            }
            finish(f, k, t, 0.0);
            return;
        }
    }
    if p.told <= i && t + FIST + 1e-9 >= due && ready_to(f, k, &mut p, i, d) {
        p.told = i + 1;
        let t_hit = p.blows[i];
        f.ev("tp_fist", k as i64, vec![iv(i as i64), fv(t_hit), bv(p.back)]);
    }
    if p.told > i && t + 1e-9 >= p.blows[i] {
        p.done += 1;
        if i < 2 {
            ta(f, k, &p, i);
        } else {
            taaa(f, k, p);
            return;
        }
    }
    f.brain.trumpet[k].mode = Mode::Phrase(p);
}

/// Whether blow `i` can be struck now, as far as its reach goes: the TAAA waits for an enemy that is a little too far (the
/// fermata), half a beat at a time.
fn ready_to(f: &mut Fight, k: usize, p: &mut Phrase, i: usize, d: f64) -> bool {
    let beat = f.rules.beat;
    let s = &f.brain.trumpet[k];
    let out = d > reach(s, i) + 0.1 || (f.balls[1 - k].air && i == 2);
    if i < 2 || !out {
        return true;
    }
    let first = match p.kind {
        Kind::Carpet => CARPET[2],
        Kind::Pull => PULL[2],
        Kind::Combo => COMBO[2],
    };
    let late = (p.blows[2] - p.t0) / beat - first;
    if late + 1e-6 >= LATE || d > HOPES || (!p.late && s.fermatas >= FERMATAS) {
        return true;
    }
    if !p.late {
        p.late = true;
        f.brain.trumpet[k].fermatas += 1;
        let me = f.balls[k].p;
        f.ev("tp_hold", k as i64, vec![fv(me[0]), fv(me[1])]);
    }
    p.blows[2] += 0.5 * beat;
    false
}

/// The roll, this step.
fn roll(f: &mut Fight, k: usize, p: &mut Phrase) {
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let b = (t - p.t0) / beat;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let r = radius(f, o);
    let edge = f.rules.a - THICK;
    match p.roll {
        Roll::Lies => {
            if !p.aimed {
                let there = geom::add(foe, geom::scale(super::lead(f, me, o, (ARRIVES - b) * beat), 0.35));
                p.u = unit(geom::sub(inside(there, f.rules.a - r), me));
                p.from = inside(geom::add(me, geom::scale(p.u, AHEAD)), f.rules.a - THICK);
                p.at = p.from;
                if b >= AIMS {
                    p.aimed = true;
                    let (q, u) = (p.from, p.u);
                    let len = to_rope(q, u, f.rules.a);
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: q,
                            u,
                            len,
                            half: HALF - 0.1,
                        },
                        p.t0 + ARRIVES * beat,
                    );
                    f.ev(
                        "tp_aim",
                        k as i64,
                        vec![iv(p.id), fv(q[0]), fv(q[1]), fv(u[0]), fv(u[1])],
                    );
                }
            }
            if b + 1e-9 >= KICK {
                p.roll = Roll::Goes { turned: 0.0 };
                let (q, u) = (p.from, p.u);
                f.ev(
                    "tp_kick",
                    k as i64,
                    vec![iv(p.id), fv(q[0]), fv(q[1]), fv(u[0]), fv(u[1])],
                );
            }
        }
        Roll::Goes { mut turned } => {
            let rel = geom::sub(foe, p.at);
            let along = geom::dot(rel, p.u) - r - THICK;
            if along > 0.0 {
                let off = geom::wrap(angle(rel) - angle(p.u));
                let go = clamp(off, -STEER * dt, STEER * dt);
                let to = clamp(turned + go, -STEERS, STEERS);
                p.u = dirv(angle(p.u) + to - turned);
                turned = to;
            }
            let left = (p.t0 + ARRIVES * beat - t).max(0.05);
            let v = if along > 0.0 {
                clamp(along / left, SLOWEST, FASTEST)
            } else {
                7.0
            };
            p.at = geom::add(p.at, geom::scale(p.u, v * dt));
            p.roll = Roll::Goes { turned };
            if touches(p, foe, r) && bowl(f, k, p, false) {
                return;
            }
            if p.at[0].abs() > edge || p.at[1].abs() > edge {
                p.at = inside(p.at, edge);
                let (q, u) = (p.at, p.u);
                f.ev(
                    "tp_rope",
                    k as i64,
                    vec![iv(p.id), fv(q[0]), fv(q[1]), fv(u[0]), fv(u[1])],
                );
                p.roll = Roll::Back;
                // (it has all of its carpet behind it, and winds it up again)
                p.from = q;
            }
        }
        Roll::Back => {
            p.u = unit(geom::sub(me, p.at));
            p.at = geom::add(p.at, geom::scale(p.u, BACK * dt));
            if touches(p, foe, r) && bowl(f, k, p, true) {
                return;
            }
            if far(p.at, me) < radius(f, k) + 0.1 {
                p.roll = Roll::Gone;
                f.ev("tp_log", k as i64, vec![iv(p.id), fv(t), fv(t + beat)]);
                f.brain.trumpet[k].t_free = t + 1.5 * beat;
            }
        }
        Roll::Under { from, to, t0, t1 } => {
            let u = clamp((t - t0) / (t1 - t0), 0.0, 1.0);
            p.at = lerp(from, to, u * (2.0 - u));
            if u >= 1.0 {
                p.roll = Roll::Gone;
                lay(f, k, p);
            }
        }
        Roll::Gone => return,
    }
    if t >= f.brain.trumpet[k].t_at {
        f.brain.trumpet[k].t_at = t + 1.0 / 60.0 - 1e-9;
        let how = match p.roll {
            Roll::Under { .. } => 1,
            Roll::Back => 2,
            _ => 0,
        };
        let (q, u) = (p.at, p.u);
        f.ev(
            "tp_at",
            k as i64,
            vec![iv(p.id), fv(q[0]), fv(q[1]), fv(u[0]), fv(u[1]), iv(how)],
        );
    }
}

/// Whether the roll touches a ball of radius `r` at `q`.
fn touches(p: &Phrase, q: V2, r: f64) -> bool {
    let rel = geom::sub(q, p.at);
    let along = geom::dot(rel, p.u);
    let side = geom::dot(rel, perp(p.u)).abs();
    along > -0.2 && along < r + THICK && side < HALF + 0.75 * r
}

/// The roll finds the enemy, and runs out under its feet.
fn bowl(f: &mut Fight, k: usize, p: &mut Phrase, back: bool) -> bool {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let q = f.balls[o].p;
    if !f.damage(k, o, DMG_ROLL * p.force * TUNE, "roll", q, 0) {
        return false;
    }
    p.hit = true;
    if !f.balls[o].carried {
        f.knock(o, p.u, 0.3);
    }
    slow(f, k, STICK * beat, STICKY);
    f.brain.trumpet[k].t_stuck = t + STICK * beat;
    f.ev(
        "tp_bowl",
        k as i64,
        vec![iv(p.id), fv(q[0]), fv(q[1]), fv(p.u[0]), fv(p.u[1]), bv(back)],
    );
    let on = to_rope(p.at, p.u, f.rules.a - 0.25).min(far(q, p.at) + BEYOND);
    p.roll = Roll::Under {
        from: p.at,
        to: geom::add(p.at, geom::scale(p.u, on)),
        t0: t,
        t1: t + UNDER * beat,
    };
    true
}

/// The carpet lies.
fn lay(f: &mut Fight, k: usize, p: &Phrase) {
    let until = f.t + LIES * f.rules.beat;
    let (a, b) = (p.from, p.at);
    let s = &mut f.brain.trumpet[k];
    s.lanes.push(Lane { id: p.id, a, b, until });
    let old = (s.lanes.len() > LIE).then(|| s.lanes.remove(0).id);
    f.ev(
        "tp_laid",
        k as i64,
        vec![iv(p.id), fv(a[0]), fv(a[1]), fv(b[0]), fv(b[1]), fv(until)],
    );
    if let Some(id) = old {
        f.ev("tp_gone", k as i64, vec![iv(id), iv(0)]);
    }
}

/// Takes the carpet `id` off the floor: 0 it is taken away, 1 it is pulled, 2 it is rolled up.
fn clear(f: &mut Fight, k: usize, id: i64, how: i64) {
    let s = &mut f.brain.trumpet[k];
    let n = s.lanes.len();
    s.lanes.retain(|l| l.id != id);
    if s.lanes.len() < n {
        f.ev("tp_gone", k as i64, vec![iv(id), iv(how)]);
    }
}

/// An old carpet is pulled in, with whoever stands on it.
fn pull(f: &mut Fight, k: usize, p: &mut Phrase) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (t1, t2) = (p.t0 + YANK * beat, p.blows[0]);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if let Some((from, to)) = p.rides {
        if gripped(f, o) {
            p.rides = None;
            release(f, k, geom::sub(me, foe), 0.0);
            return;
        }
        let u = clamp((t - t1) / (t2 - t1), 0.0, 1.0);
        // it goes off with a jerk
        take(f, k, lerp(from, to, u * (2.0 - u)));
        f.brain.trumpet[k].does = if u < 1.0 { 3 } else { 1 };
        return;
    }
    if t < t1 {
        // the carpet is taut under its feet
        if under(f, k, 0.45).is_some_and(|l| l.id == p.id) && f.balls[o].slow <= 0.0 {
            slow(f, k, 0.1, 0.45);
        }
        return;
    }
    if p.aimed {
        return;
    }
    p.aimed = true;
    let red = f.brain.trumpet[k].red;
    let l = f.brain.trumpet[k].lanes.iter().copied().find(|l| l.id == p.id);
    let on = red || (l.is_some() && under(f, k, 0.6).is_some_and(|l| l.id == p.id));
    let at = grip(f, k, l);
    let u = unit(geom::sub(foe, me));
    let to = geom::add(me, geom::scale(u, 1.45));
    let to = inside(to, f.rules.a - radius(f, o));
    let hit = on && free(f, o) && {
        let dmg = DMG_YANK * p.force;
        soft_blow(f, k, foe, dmg, "yank")
    };
    f.ev(
        "tp_yank",
        k as i64,
        vec![
            iv(p.id),
            fv(at[0]),
            fv(at[1]),
            fv(foe[0]),
            fv(foe[1]),
            fv(to[0]),
            fv(to[1]),
            fv(t1),
            fv(t2),
            bv(hit),
        ],
    );
    clear(f, k, p.id, 1);
    if hit {
        p.hit = true;
        p.rides = Some((foe, to));
        take(f, k, foe);
        f.brain.trumpet[k].does = 3;
    }
}

/// A small glove lands, or goes by.
fn ta(f: &mut Fight, k: usize, p: &Phrase, i: usize) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, whereabouts(f, k));
    let gap = geom::sub(foe, me);
    let u = unit(gap);
    let hit =
        geom::norm(gap) <= reach(&f.brain.trumpet[k], i) + 0.1 && f.damage(k, o, DMG_TA * p.force * TUNE, "ta", foe, 0);
    if hit && !f.balls[o].carried {
        slow(f, k, 0.7 * f.rules.beat, STICKY);
    }
    f.ev(
        "tp_ta",
        k as i64,
        vec![iv(i as i64), fv(foe[0]), fv(foe[1]), fv(u[0]), fv(u[1]), bv(hit), iv(0)],
    );
}

/// The big glove lands, or goes by; and the herald bows.
fn taaa(f: &mut Fight, k: usize, mut p: Phrase) {
    let o = 1 - k;
    let t = f.t;
    let (me, foe) = (f.balls[k].p, whereabouts(f, k));
    let gap = geom::sub(foe, me);
    let u = unit(gap);
    let near = geom::norm(gap) <= reach(&f.brain.trumpet[k], 2) + 0.15;
    let lim = f.rules.a - radius(f, o);
    let can = free(f, o) || f.brain.trumpet[k].foe.is_some();
    // against the ropes, and on a carpet: rolled up in it
    let lane = under(f, k, 0.45);
    let wraps = near
        && can
        && !f.brain.trumpet[k].wrapped
        && !p.back
        && lane.is_some()
        && to_rope(foe, u, lim) < NO_ROOM
        && f.balls[o].hp > 12.0;
    if wraps {
        let l = lane.expect("it stands on one");
        p.wrap = Some(Wrap {
            t0: p.blows[2],
            p: foe,
            whaps: 0,
        });
        p.id = l.id;
        f.brain.trumpet[k].wrapped = true;
        take(f, k, foe);
        f.brain.trumpet[k].does = 4;
        let t1 = p.blows[2] + OPENS * f.rules.beat;
        f.ev("tp_wrap", k as i64, vec![iv(l.id), fv(foe[0]), fv(foe[1]), fv(t1)]);
        clear(f, k, l.id, 2);
        f.brain.trumpet[k].mode = Mode::Phrase(p);
        return;
    }
    f.brain.trumpet[k].wrapped = false;
    let hit = near && f.damage(k, o, DMG_TAAA * p.force * TUNE, "taaa", foe, 0);
    f.ev(
        "tp_ta",
        k as i64,
        vec![iv(2), fv(foe[0]), fv(foe[1]), fv(u[0]), fv(u[1]), bv(hit), bv(p.back)],
    );
    if !hit {
        release(f, k, u, 0.0);
        finish(f, k, t, 0.0);
        return;
    }
    away(f, k, u, p.force);
}

/// The TAAA has landed: an honour, and off it flies, more or less along `u`.
fn away(f: &mut Fight, k: usize, u: V2, force: f64) {
    let o = 1 - k;
    let t = f.t;
    let foe = whereabouts(f, k);
    let lim = f.rules.a - radius(f, o);
    let s = &mut f.brain.trumpet[k];
    s.taaas += 1;
    let plain = s.worn[Honour::Plume as usize] == 0 && s.worn[Honour::Helmet as usize] == 0 && s.worn[4] == 0;
    unhug(f, k);
    honour(f, k, if plain { Honour::Plume } else { Honour::Medal });
    let can = free(f, o) || f.brain.trumpet[k].foe.is_some();
    if !can {
        f.knock(o, u, 1.5);
        finish(f, k, t, 0.0);
        return;
    }
    // of the ways near that one, one with room for a flight
    let base = angle(u) + f.rng.uniform(-0.3, 0.3);
    let (mut way, mut best) = (base, f64::MIN);
    for i in -4..=4_i32 {
        let a = base + 0.2 * f64::from(i);
        let room = to_rope(foe, dirv(a), lim).min(3.2) - 0.35 * f64::from(i.abs());
        if room > best + 1e-9 {
            best = room;
            way = a;
        }
    }
    let l = FAR + f.rng.uniform(-0.3, 0.5);
    let bend = f.rng.uniform(-BEND_MOST, BEND_MOST);
    let (pts, ropes) = curve(foe, way, l, bend, lim);
    fly(f, k, pts, ropes, FLY, DMG_SLAM * force);
    finish(f, k, t, FLY);
}

/// The enemy is rolled up in the carpet: it is beaten like a dusty rug, and kicked open.
fn rolled(f: &mut Fight, k: usize, mut p: Phrase) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut w) = p.wrap else { return };
    if gripped(f, o) {
        broken(f, k, &p);
        return;
    }
    take(f, k, w.p);
    f.brain.trumpet[k].does = 4;
    let b = (t - w.t0) / beat;
    if w.whaps < 2 && b + 1e-9 >= WHAPS[w.whaps] {
        w.whaps += 1;
        let dmg = DMG_WHAP * p.force;
        soft_blow(f, k, w.p, dmg, "whap");
        f.ev("tp_whap", k as i64, vec![iv(w.whaps as i64), fv(w.p[0]), fv(w.p[1])]);
    }
    p.wrap = Some(w);
    if b + 1e-9 < OPENS {
        f.brain.trumpet[k].mode = Mode::Phrase(p);
        return;
    }
    // kicked open, away from the ropes: past the herald if it must be
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, o);
    let (mut u, mut best) = (geom::scale(unit(w.p), -1.0), f64::MIN);
    for i in 0..24 {
        let v = dirv(TAU * f64::from(i) / 24.0);
        let past = {
            let rel = geom::sub(me, w.p);
            let along = geom::dot(rel, v);
            if along > 0.0 {
                geom::dot(rel, perp(v)).abs()
            } else {
                9.0
            }
        };
        let good = to_rope(w.p, v, lim).min(4.0) - 2.5 * (1.3 - past).max(0.0);
        if good > best {
            best = good;
            u = v;
        }
    }
    f.ev("tp_open", k as i64, vec![fv(w.p[0]), fv(w.p[1]), fv(u[0]), fv(u[1])]);
    let hit = f.damage(k, o, DMG_TAAA * p.force * TUNE, "taaa", w.p, 0);
    if hit {
        away(f, k, u, p.force);
    } else {
        release(f, k, u, 0.0);
        finish(f, k, t, 0.0);
    }
}

/// The phrase is over, `flies` beats before the enemy has landed: the herald bows.
fn finish(f: &mut Fight, k: usize, t: f64, flies: f64) {
    let beat = f.rules.beat;
    let mood = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.trumpet[k];
    s.mode = Mode::Bow { t1: t + BOW * beat };
    s.mood = mood;
    s.t_free = s.t_free.max(t + (flies.max(1.0) + REST) * beat);
    f.ev("tp_bow", k as i64, vec![fv(t), fv(t + BOW * beat)]);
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

/// The enemy is off along `way`, for `beats` beats.
fn fly(f: &mut Fight, k: usize, way: Vec<V2>, ropes: Vec<usize>, beats: f64, dmg: f64) {
    let t = f.t;
    let t1 = t + beats * f.rules.beat;
    let from = way[0];
    let u = unit(geom::sub(way[2.min(way.len() - 1)], from));
    let s = &mut f.brain.trumpet[k];
    s.t_stuck = 0.0;
    s.flight = Some(Flight {
        way,
        t0: t,
        t1,
        ropes,
        met: 0,
        dmg,
    });
    let o = 1 - k;
    f.balls[o].slow = 0.0;
    f.balls[o].boost = 0.0;
    take(f, k, from);
    f.brain.trumpet[k].does = 2;
    f.ev(
        "tp_fly",
        k as i64,
        vec![fv(from[0]), fv(from[1]), fv(u[0]), fv(u[1]), fv(t1)],
    );
}

/// The enemy's flight, this step.
fn flight(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut w) = f.brain.trumpet[k].flight.take() else {
        return;
    };
    if gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        return;
    }
    let t = f.t;
    let u = clamp((t - w.t0) / (w.t1 - w.t0).max(1e-6), 0.0, 1.0);
    let i = u * (2.1 - 1.1 * u) * (w.way.len() - 1) as f64;
    let j = (i.floor() as usize).min(w.way.len() - 1);
    let p = lerp(w.way[j], w.way[(j + 1).min(w.way.len() - 1)], i - j as f64);
    take(f, k, p);
    f.brain.trumpet[k].foe_z = 0.35 * dmath::sin(PI * u);
    while w.met < w.ropes.len() && i + 1e-6 >= w.ropes[w.met] as f64 {
        let at = w.way[w.ropes[w.met]];
        w.met += 1;
        if w.met == 1 {
            slam(f, k, at, w.dmg);
        }
    }
    if t + 1e-9 < w.t1 && f.winner.is_none() {
        f.brain.trumpet[k].flight = Some(w);
        return;
    }
    let n = w.way.len();
    let last = geom::sub(w.way[n - 1], w.way[n - 3.min(n)]);
    release(f, k, last, 0.25);
}

/// The enemy meets a rope at `at`, in flight, for `dmg`: the move's own slam (the engine's comes once in a dozen beats).
fn slam(f: &mut Fight, k: usize, at: V2, dmg: f64) {
    let o = 1 - k;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    if f.damage(k, o, dmg * TUNE, "rope_slam", at, 0) {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    f.ev("tp_slam", k as i64, vec![fv(at[0]), fv(at[1])]);
}

/// Something broke the phrase off.
fn broken(f: &mut Fight, k: usize, p: &Phrase) {
    let (t, me) = (f.t, f.balls[k].p);
    let foe = f.balls[1 - k].p;
    release(f, k, geom::sub(foe, me), 0.0);
    if p.wrap.is_none() && p.kind == Kind::Carpet && !matches!(p.roll, Roll::Gone) {
        f.ev("tp_gone", k as i64, vec![iv(p.id), iv(0)]);
    }
    let s = &mut f.brain.trumpet[k];
    s.mode = Mode::Stroll;
    s.t_free = t + REST * f.rules.beat;
    f.ev("tp_off", k as i64, Vec::<Value>::new());
}

/// Whatever it is doing apart from its specials ends here: whoever is in flight is let go.
fn cut(f: &mut Fight, k: usize) {
    if let Mode::Phrase(p) = f.brain.trumpet[k].mode {
        broken(f, k, &p);
    }
    if f.brain.trumpet[k].flight.take().is_some() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    f.brain.trumpet[k].mode = Mode::Stroll;
}

/// Notes when the enemy has begun a special.
fn theirs(f: &mut Fight, k: usize) {
    let from = f.brain.trumpet[k].seen.min(f.events.len());
    let t = f.events[from..]
        .iter()
        .rev()
        .find(|e| e.kind == "ability" && e.who() == Some(1 - k))
        .map(|e| e.t);
    let s = &mut f.brain.trumpet[k];
    s.seen = f.events.len();
    if let Some(t) = t {
        s.t_theirs = t;
    }
}

/// What it does this step apart from its specials.
fn act(f: &mut Fight, k: usize) {
    match f.brain.trumpet[k].mode {
        Mode::Stroll => {}
        Mode::Phrase(p) => phrase(f, k, p),
        Mode::Bow { t1 } => {
            if f.t + 1e-9 >= t1 {
                f.brain.trumpet[k].mode = Mode::Stroll;
            }
        }
    }
}

/// The honours are heavy, and old carpets are taken away.
fn wear(f: &mut Fight, k: usize) {
    let (t, dt) = (f.t, f.rules.dt);
    let s = &f.brain.trumpet[k];
    let n = s.worn.iter().sum::<i64>().min(HEAVIEST);
    if n > 0 && s.foe.is_none() && f.balls[1 - k].slow <= 0.0 {
        slow(f, k, 4.0 * dt, 1.0 - HEAVY * n as f64);
    }
    let busy = match f.brain.trumpet[k].mode {
        Mode::Phrase(p) if p.kind == Kind::Pull => p.id,
        _ => i64::MIN,
    };
    let old = f.brain.trumpet[k]
        .lanes
        .iter()
        .find(|l| t >= l.until && l.id != busy)
        .map(|l| l.id);
    if let Some(id) = old {
        clear(f, k, id, 0);
    }
}

/// What it is doing, as the picture reads it: 0 strolls, 1 a phrase with a carpet, 2 a pull, 3 gloves only, 4 bows, 5 KNIGHTY
/// KNIGHT, 6 GUARD OF HONOR, 7 IF THE CROWN FITS.
fn doing(s: &State) -> i64 {
    if s.knight.is_some() {
        5
    } else if s.guard.is_some() {
        6
    } else if s.crown.is_some() {
        7
    } else {
        match s.mode {
            Mode::Stroll => 0,
            Mode::Phrase(p) => 1 + p.kind as i64,
            Mode::Bow { .. } => 4,
        }
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.trumpet[k].t_pose {
        return;
    }
    let s = &mut f.brain.trumpet[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let does = if s.does != 0 { s.does } else { i64::from(t < s.t_stuck) };
    let since = s
        .knight
        .map(|h| h.t0)
        .or(s.guard.map(|h| h.t0))
        .or(s.crown.map(|h| h.t0))
        .map_or(0.0, |t0| (t - t0) / f.rules.beat);
    let data = vec![iv(doing(s)), fv(s.th), iv(does), fv(s.foe_z), fv(s.me_z), fv(since)];
    f.ev("tp_pose", k as i64, data);
}

/// Which way it faces: the enemy, or down its carpet.
fn face(f: &mut Fight, k: usize, dt: f64) {
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let s = &mut f.brain.trumpet[k];
    let want = match s.mode {
        Mode::Phrase(p) if p.kind == Kind::Carpet && !p.hit && !p.back => angle(p.u),
        _ if geom::norm(to) > 0.2 => angle(to),
        _ => s.th,
    };
    let want = match s.mode {
        // (the roll comes back to it: it goes on looking down the carpet)
        Mode::Phrase(p) if matches!(p.roll, Roll::Back) => s.th,
        _ => want,
    };
    let d = geom::wrap(want - s.th);
    s.th += clamp(d, -9.0 * dt, 9.0 * dt);
}

/// The fighter's step. `true`: the valve combo of its first form is off (this form is on).
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL * crown::guard(f, k);
    theirs(f, k);
    if f.winner.is_none() {
        knight::step(f, k);
        guard::step(f, k);
        crown::step(f, k);
        if !special(&f.brain.trumpet[k]) {
            flight(f, k);
            act(f, k);
        }
        wear(f, k);
        face(f, k, dt);
    }
    let th = f.brain.trumpet[k].th;
    f.balls[k].th = th.rem_euclid(TAU);
    pose(f, k);
    true
}

/// How it moves (`None`: the fighter is not one in this form).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.trumpet[k];
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    if let Some(w) = knight::want(f, k, v).or_else(|| crown::want(f, k, v)) {
        return Some(w);
    }
    Some(match s.mode {
        _ if special(s) => still,
        Mode::Phrase(p) => {
            let b = (f.t - p.t0) / v.beat;
            match p.kind {
                _ if p.wrap.is_some() || p.rides.is_some() || p.back => still,
                Kind::Carpet if p.hit && b >= ARRIVES - 0.4 => Want {
                    turn: 700.0,
                    ..blocks::approach(v, 1.5, if p.late { 1.9 } else { 1.6 })
                },
                Kind::Combo => blocks::approach(v, 1.45, 1.35),
                Kind::Pull if b > YANK => blocks::approach(v, 1.5, 1.4),
                _ => still,
            }
        }
        Mode::Bow { t1 } if f.t < t1 - 0.6 * v.beat => still,
        Mode::Bow { .. } | Mode::Stroll => {
            // its own parade: at a carpet's length from the enemy
            let w = blocks::keep(v, 3.1 + 0.3 * s.mood, 0.7);
            Want {
                pace: w.pace.min(0.95),
                ..w
            }
        }
    })
}

//! UKULELE's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-ukulele-rework-design.md`): **THE
//! JUMPING FLEA**. The word ukulele means "jumping flea", and its players tune it to "My dog has fleas" (G C E A): the
//! Ukulele is the flea, and whoever it fights is the dog. A UKULELE fights this way in a rework fight whose `forms` gives
//! it form 2; form 1 (its starter) and every fight without `rework` keep the waves and the roster's specials untouched.
//!
//! Its standard attack is **MY DOG HAS FLEAS**, a bar a kick. G: it leaps, its shadow follows the enemy and locks
//! ([`LOCK`]). C: it lands on the enemy and bites. E: the enemy's own hind leg comes up to scratch. A: the flea is off a
//! moment before, and the enemy kicks itself into the ropes. There are three of them ([`Body`]), counted by the pink lumps
//! on the enemy: one leg, two legs, and on its back, pedalling; then the lumps pop. After the first kick, and after every
//! third, it sits at the ropes for a bar and strums, and every down stroke thumps the enemy's hind leg on the floor.
//!
//! The enemy keeps its feet and its weapon until the paw lands. It may be out of the shadow when the flea comes down (then
//! the flea has one free hop, and that kick is half a kick), and one heavy hit ([`HEAVY`]) throws the flea off its back.
//!
//! Its level 2 special is FETCH! ([`fetch`]), its level 3 FLEA CIRCUS ([`circus`]), its low BLESS YOU ([`sneeze`]). They go
//! one at a time and start on a bar's first beat.
//!
//! Whoever it carries (the enemy on its way, itself in the air or on the enemy's back) is put where it belongs after every
//! step of the engine ([`hold`]).
//!
//! Events: `uk_pose` (30 a second: what it is doing ([`Mode::code`]; 4 to 6 its specials), its height, what the enemy is
//! doing ([`Does`]), its height, which side of the enemy it sits on (-1 the picture's left, 1 its right), the lumps, the
//! kicks so far); `uk_leap` (from x, y, when, to x, y, when, how high, what for: 0 at the enemy, 1 the free hop, 2 off it,
//! 3 to the ropes, 4 a special's); `uk_bite` (x, y, side, body, 1 for half a kick, when the paw lands, which kick of the
//! fight); `uk_miss` (x, y); `uk_shrug` (x, y); `uk_cock` (side, body, when the paw lands); `uk_kick` (x, y, way x, y, body,
//! which foot, when it lands, there x, y, 1 for half a kick); `uk_pedal` (which, x, y); `uk_slam` (x, y, body); `uk_off`
//! (why: 0 a heavy hit, 1 something broke it off, x, y); `uk_perch` (x, y, when, how it sits, the chord); `uk_strum` (which
//! stroke of the bar, 0 down, 1 up, 2 a chunk, 3 the hand stops, 1 if the leg went with it, the chord). Hits: `bite`,
//! `scratch`, `rope_slam`, `thump`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::View;
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod circus;
pub mod fetch;
pub mod sneeze;
#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "UKULELE";
pub const FORM: i64 = 2;

/// Seconds before it comes down that its shadow stands still, and how near the enemy's middle has to be to it then (its
/// own radius beyond the usual one on top).
pub const LOCK: f64 = 0.2;
const CATCH: f64 = 0.9;
/// How far the free hop goes after a miss, how fast its shadow follows (ring units a second), and how often it loses the
/// enemy all the same: a flea finds its dog.
const HOP: f64 = 5.5;
const HOME: f64 = 18.0;
const LOSES: f64 = 0.2;
/// How high it sits on the enemy, and on the ropes (ring units).
pub const TOP: f64 = 2.45;
pub const PERCH: f64 = 0.85;
/// Seconds before the paw lands that it is off.
pub const OFF: f64 = 0.1;
/// Beats its jump off the enemy takes.
const AWAY: f64 = 0.6;
/// How fast its shadow follows (ring units a second).
const CHASE: f64 = 7.0;
/// How late a bar's leap may leave, in beats: it still comes down on the bar's second.
const LATE: f64 = 0.35;
/// Beats of a fold before a leap: what the picture shows.
pub const FOLD: f64 = 1.0;
/// The least room a kick needs; how far the short one of two goes; the strokes on its back (beats from the paw's).
const ROOM: f64 = 1.0;
const SHORT: f64 = 1.0;
pub const PEDALS: [f64; 5] = [0.0, 0.5, 1.0, 1.5, 2.0];
/// One hit of this much (in points of 100, before any handicap) throws it off.
const HEAVY: f64 = 7.0;
/// Its strum bar: beats, and what the hand does (0 down, 1 up, 2 a chunk, 3 it stops in the air); and the same when it
/// comes to the ropes late (the enemy on its back took the bar's first beats).
pub const STRUM: [(f64, i64); 7] = [(0.0, 0), (1.0, 0), (1.5, 1), (2.0, 0), (2.5, 3), (3.0, 0), (3.5, 2)];
pub const STRUM_LATE: [(f64, i64); 4] = [(2.0, 0), (2.5, 3), (3.0, 0), (3.5, 2)];
/// Bars of the standard attack between two of its earned specials.
const BETWEEN: i64 = 3;
/// An enemy that was let go in the middle of a move of its own catches up with that move no faster than this (ring units
/// a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// Seconds of daze given each step while something of its own carries the enemy whole.
const DAZE: f64 = 0.05;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it counts
/// [`FRAIL`] times; while it rides the enemy, or sits on the dog's nose, half of that.
pub(crate) const TUNE: f64 = 1.9;
pub(crate) const FRAIL: f64 = 1.7;
const RIDING: f64 = 0.5;
const DMG_BITE: f64 = 1.0;
const DMG_LEG: f64 = 4.0;
const DMG_SHORT: f64 = 1.6;
const DMG_LONG: f64 = 3.4;
const DMG_PEDAL: f64 = 0.7;
const DMG_LAST: f64 = 2.0;
const DMG_SLAM: f64 = 3.0;
const DMG_THUMP: f64 = 0.3;
/// How much harder or softer a whole scratch, or a special's blow, can come out ([`sway`]).
const SWAY: f64 = 0.6;

/// On one leg it hops: how much of its own way the enemy makes while its other leg is up (a jump is a jump).
const HOBBLE: f64 = 0.3;

/// How the enemy scratches, by the lumps it has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Body {
    /// One leg, one kick.
    #[default]
    One,
    /// A short kick with the one foot, a big one with the other.
    Two,
    /// On its back, pedalling.
    Back,
}

impl Body {
    /// Its number in the events.
    pub fn code(self) -> i64 {
        match self {
            Body::One => 0,
            Body::Two => 1,
            Body::Back => 2,
        }
    }

    fn of(lumps: i64) -> Body {
        match lumps {
            0 => Body::One,
            1 => Body::Two,
            _ => Body::Back,
        }
    }
}

/// What the enemy is doing, as far as it is the Ukulele's work (its number in `uk_pose`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Does {
    /// Its own thing.
    #[default]
    Own = 0,
    /// It carries the flea.
    Ridden = 1,
    /// It lies on its back.
    Back = 2,
    /// It flies off its own paw.
    Kicked = 3,
    /// It runs after a stick that was not thrown.
    Runs = 4,
    /// It sits, its back turned.
    Refuses = 5,
    /// It holds its paws over its head.
    Covers = 6,
    /// Something lifts it.
    Lifted = 7,
    /// It is in the cannon.
    Loaded = 8,
    /// It flies out of the cannon.
    Shot = 9,
    /// It is drawn to the dog's nose.
    Drawn = 10,
    /// It is blown away.
    Blown = 11,
}

/// What a leap is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum To {
    /// The enemy's back; `free`: the hop after a miss.
    Foe { free: bool },
    /// A place on the floor.
    Spot,
    /// The ropes, to strum.
    Ropes,
}

/// A leap: from where to where, when, how high.
#[derive(Clone, Copy, Debug)]
struct Leap {
    t0: f64,
    t1: f64,
    from: V2,
    aim: V2,
    z0: f64,
    peak: f64,
    to: To,
    /// Seconds before it comes down that its shadow stands still.
    lock: f64,
}

/// A scratch under way: when the paw lands, on which side the flea sits, how, and whether it is half a kick.
#[derive(Clone, Copy, Debug)]
struct Itch {
    t: f64,
    side: f64,
    body: Body,
    half: bool,
    /// Whether the leg is up already, and where the enemy was a step ago since then.
    cocked: bool,
    was: V2,
}

/// What it is doing.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    /// On its feet.
    #[default]
    Stand,
    Leap(Leap),
    /// On the enemy.
    Ride,
    /// At the ropes: since when, how many strokes it has played.
    Strum {
        t0: f64,
        done: usize,
        at: V2,
        bar: &'static [(f64, i64)],
    },
}

impl Mode {
    /// Its number in `uk_pose` (4 to 6 are its specials: the stick, the circus, the sneeze).
    fn code(&self) -> i64 {
        match self {
            Mode::Stand => 0,
            Mode::Leap(_) => 1,
            Mode::Ride => 2,
            Mode::Strum { .. } => 3,
        }
    }
}

/// An enemy on its way: off its own paw, or pedalling on its back.
#[derive(Clone, Copy, Debug)]
enum Trip {
    /// The short kick: from when to when, from where to where.
    Short { t0: f64, t1: f64, from: V2, to: V2 },
    /// The big one, into the ropes along `u`.
    Fly {
        t0: f64,
        t1: f64,
        from: V2,
        to: V2,
        u: V2,
        body: Body,
        half: bool,
    },
    /// On its back since then; the strokes start at `t0`, `done` of them are over.
    Back {
        t0: f64,
        from: V2,
        to: V2,
        u: V2,
        done: usize,
    },
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Fetch,
    Circus,
    Sneeze,
}

/// Whoever it carries: where, and whether the enemy's weapon has to sleep too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a UKULELE in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    mode: Mode,
    itch: Option<Itch>,
    trip: Option<Trip>,
    /// The lumps on the enemy, the kicks that landed, the kicks since it last strummed, and whether the last bar missed.
    lumps: i64,
    kicks: i64,
    since: i64,
    missed: bool,
    /// How hard this scratch comes out ([`sway`]).
    vigour: f64,
    /// Whether its last ride ended with a heavy hit: it holds on tighter the next time.
    thrown: bool,
    /// The strum bar that waits until it is at the ropes: its first beat.
    strum: Option<f64>,
    /// The bar whose leap waits a moment: for a special that is due, or for the enemy to reach the ropes ([`LATE`]).
    wait: Option<f64>,
    /// Bars it has begun, bars of strumming, and how many bars its next earned special waits for.
    bars: i64,
    strums: i64,
    owed: i64,
    earned: Option<Special>,
    /// What it carries: the enemy, itself; and whether it sits on the enemy.
    foe: Option<Pin>,
    me: Option<Pin>,
    aboard: bool,
    /// Where the enemy it let go was a step ago, and until when that matters ([`LEASH`]).
    leash: Option<(V2, f64)>,
    /// The heights the picture draws them at, in ring units, what the enemy does, and which side the flea sits on.
    foe_z: f64,
    me_z: f64,
    does: Does,
    side: f64,
    /// When it last told the picture, and how many of the fight's events it has read.
    t_pose: f64,
    seen: usize,
    /// Its specials, one at a time, and how often each has been played.
    fetch: Option<fetch::Fetch>,
    circus: Option<circus::Circus>,
    sneeze: Option<sneeze::Sneeze>,
    fetches: i64,
    circuses: i64,
}

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the picture, left to right, on the floor (ring frame), and toward the camera.
pub const U2: V2 = [S2, -S2];
pub const D2: V2 = [S2, S2];

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn lerp(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn inside(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How far a point lies across the picture, and toward the camera.
fn on_screen(p: V2) -> (f64, f64) {
    (geom::dot(p, U2), geom::dot(p, D2))
}

/// The ring point so far across the picture and toward the camera.
fn from_screen(x: f64, y: f64) -> V2 {
    geom::add(geom::scale(U2, x), geom::scale(D2, y))
}

/// Whether fighter `k` is a UKULELE in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.balls[k].cfg.name == NAME && f.rules.form(k) >= FORM
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && of_kind(kind).is_some()
}

fn of_kind(kind: &AbilityKind) -> Option<Special> {
    match kind {
        AbilityKind::Shockwave => Some(Special::Fetch),
        AbilityKind::Haste => Some(Special::Circus),
        AbilityKind::Spout => Some(Special::Sneeze),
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

/// Whether its own weapon moves fighter `o`'s feet: a hop, a step, a roll, an anchor.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether the enemy of `k` can be taken hold of (one that this Ukulele has already is its own).
fn free(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    !gripped(f, o) && (!f.balls[o].carried || f.brain.ukulele[k].foe.is_some())
}

/// Whether the enemy has hold of fighter `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.ukulele[k].me.is_none())
}

/// Whether enemy `o` is already drawing it in with its breath.
fn reaching(f: &Fight, o: usize) -> bool {
    f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Enemy `o` lets go of whatever its arms hold, or reach for.
fn hands_off(f: &mut Fight, o: usize) {
    if f.grapple.gr[o].is_some() {
        grapple::release(f, o, "itch");
    }
}

/// Nobody catches a flea in the air, on its own back or in the middle of a trick: arms that close round it then are empty.
fn slips(f: &mut Fight, k: usize) {
    if f.brain.ukulele[k].me.is_some() && f.balls[k].grabbed {
        hands_off(f, 1 - k);
    }
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and sleeps with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let loose = footloose(f, 1 - k);
    let b = &mut f.balls[1 - k];
    let was = f.brain.ukulele[k].foe;
    let whole = was.is_some_and(|q| q.whole || geom::norm(geom::sub(b.p, q.p)) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.ukulele[k].foe = Some(Pin { p, whole });
}

/// Takes the enemy and puts its weapon to sleep too.
fn take_whole(f: &mut Fight, k: usize, p: V2) {
    let b = &mut f.balls[1 - k];
    b.carried = true;
    b.p = p;
    f.brain.ukulele[k].foe = Some(Pin { p, whole: true });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.ukulele[k];
    s.foe_z = 0.0;
    s.does = Does::Own;
    if s.foe.take().is_none() {
        return;
    }
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts the Ukulele itself at `p`, `z` high.
fn carry_me(f: &mut Fight, k: usize, p: V2, z: f64) {
    let s = &mut f.brain.ukulele[k];
    s.me = Some(Pin { p, whole: false });
    s.me_z = z;
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// It is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.ukulele[k];
    s.aboard = false;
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

/// After every step's weapons: whoever a UKULELE carries is where it carries it. An enemy that something of its own moved
/// meanwhile has a weapon that moves its feet, and that sleeps too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.ukulele[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.ukulele[k].foe.is_none();
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.ukulele[k].leash = on.then_some((to, until));
        }
        if let Some(mut pin) = f.brain.ukulele[k].foe {
            let ball = &mut f.balls[1 - k];
            if geom::norm(geom::sub(ball.p, pin.p)) > 1e-6 {
                pin.whole = true;
            }
            ball.p = pin.p;
            still(ball);
            if pin.whole {
                ball.stun = ball.stun.max(DAZE);
            }
            f.brain.ukulele[k].foe = Some(pin);
        }
        if let Some(mut pin) = f.brain.ukulele[k].me {
            if f.brain.ukulele[k].aboard {
                pin.p = f.balls[1 - k].p;
                f.brain.ukulele[k].me = Some(pin);
            }
            let ball = &mut f.balls[k];
            ball.p = pin.p;
            still(ball);
        }
    }
}

/// A carried ball does not fly by itself.
fn still(b: &mut crate::ball::Ball) {
    let n = geom::norm(b.v);
    if n > 1e-9 {
        b.v = geom::scale(b.v, 1e-3 / n);
    }
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.ukulele[k].ready {
        return;
    }
    let seen = f.events.len();
    let s = &mut f.brain.ukulele[k];
    s.ready = true;
    s.seen = seen;
    s.t_pose = -1.0;
    s.side = 1.0;
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.fetch.is_some() || s.circus.is_some() || s.sneeze.is_some()
}

/// Whether nothing of its is under way.
fn idle(s: &State) -> bool {
    matches!(s.mode, Mode::Stand | Mode::Strum { .. })
        && s.strum.is_none()
        && s.itch.is_none()
        && s.trip.is_none()
        && !special(s)
}

/// The beat of its bar at the fight's time (0 to 3), when it is on one.
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    let zero = f.brain.ukulele[k].zero?;
    let kb = ((f.t - zero) / f.rules.beat).round() as i64;
    Some(kb.rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.ukulele[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp;
    let s = &f.brain.ukulele[k];
    (low || (s.bars >= s.owed && b.ready.iter().flatten().any(|r| f.t + 1e-6 >= *r)))
        && free(f, k)
        && !reaching(f, 1 - k)
}

/// `fire`'s branch for it: FETCH! ([`fetch`]), FLEA CIRCUS ([`circus`]) and BLESS YOU ([`sneeze`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = of_kind(&ab.kind) else {
        return false;
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.ukulele[k].zero.get_or_insert(zero);
    if !idle(&f.brain.ukulele[k]) || lost(f, k) {
        // (only the first edition of the ground rules fires a special without asking [`taken`])
        return true;
    }
    let s = &mut f.brain.ukulele[k];
    s.owed = s.bars + BETWEEN;
    s.mode = Mode::Stand;
    s.since = 0;
    if sp != Special::Sneeze {
        s.earned = Some(sp);
    }
    f.balls[k].boost = 0.0;
    hands_off(f, 1 - k);
    match sp {
        Special::Fetch => fetch::start(f, k),
        Special::Circus => circus::start(f, k),
        Special::Sneeze => sneeze::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, FETCH! first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-6 >= r))
}

/// Whether its special `ab` cannot start now: it is busy, or it is not the bar's first beat, or the enemy cannot be taken
/// hold of.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = of_kind(&ab.kind) else {
        return false;
    };
    let s = &f.brain.ukulele[k];
    let turn = match s.earned {
        Some(Special::Fetch) => Special::Circus,
        _ => Special::Fetch,
    };
    !idle(s)
        || lost(f, k)
        || stunned(f, k)
        || beat_of_bar(f, k) != Some(0)
        || (sp != Special::Sneeze && s.bars < s.owed)
        || (sp != Special::Sneeze && both_due(f, k) && sp != turn)
        || !free(f, k)
        || reaching(f, 1 - k)
}

/// Whether UKULELE `k` has its enemy on its way, off the floor, in the cannon or before the nose: its enemy's own specials
/// wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.ukulele[k];
    on(f, k) && (s.foe.is_some() || s.sneeze.is_some())
}

/// The fighter's beat: the bars count from the fight's first beat, and on each one's first it leaps or strums.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.ukulele[k].zero.get_or_insert(zero);
    if kb.rem_euclid(4) != 0 || f.winner.is_some() {
        return;
    }
    let s = &mut f.brain.ukulele[k];
    if special(s) {
        return;
    }
    s.bars += 1;
    let t0 = on_beat(f, k);
    if lost(f, k) {
        return;
    }
    let s = &mut f.brain.ukulele[k];
    if s.kicks > 0 && s.since > 0 && (s.since >= 3 || s.kicks == 1 || s.lumps == 0) {
        // (one that pedals across the ring takes the first beats of this bar)
        if !(idle(&f.brain.ukulele[k]) && due(f, k)) {
            f.brain.ukulele[k].since = 0;
            f.brain.ukulele[k].strum = Some(t0);
        }
        return;
    }
    s.wait = Some(t0);
}

/// The bar that waits begins, as soon as it can: with its leap.
fn begin(f: &mut Fight, k: usize) {
    let Some(t0) = f.brain.ukulele[k].wait else {
        return;
    };
    let (t, beat) = (f.t, f.rules.beat);
    if f.balls[k].grabbed && idle(&f.brain.ukulele[k]) {
        // whoever had it in its arms for the rest of the last bar
        hands_off(f, 1 - k);
    }
    if t > t0 + LATE * beat || special(&f.brain.ukulele[k]) || lost(f, k) {
        f.brain.ukulele[k].wait = None;
        return;
    }
    // an enemy still on its way to the ropes is there before the flea comes down
    let s = &f.brain.ukulele[k];
    let flying = matches!(s.trip, Some(Trip::Fly { t1, .. }) if t1 < t0 + 0.6 * beat)
        && matches!(s.mode, Mode::Stand)
        && s.strum.is_none()
        && s.itch.is_none();
    // (a special that is due has the bar's first step for itself)
    if !(idle(s) || flying) || (t < t0 + 1.5 * f.rules.dt && due(f, k)) {
        return;
    }
    let s = &mut f.brain.ukulele[k];
    s.wait = None;
    if !free(f, k) {
        // nobody there to leap at: it plays
        f.brain.ukulele[k].since = 0;
        f.brain.ukulele[k].strum = Some(t0);
        return;
    }
    let s = &mut f.brain.ukulele[k];
    s.since += 1;
    s.missed = false;
    leap(f, k, t, t0 + beat, To::Foe { free: false }, None);
    let r = CATCH;
    let c = f.balls[1 - k].p;
    tells::publish(f, k, Shape::Circle { c, r }, t0 + beat);
}

/// It leaps at `t0` and comes down at `t1`: at the enemy, or at `spot`.
fn leap(f: &mut Fight, k: usize, t0: f64, t1: f64, to: To, spot: Option<V2>) {
    let from = f.balls[k].p;
    let aim = spot.unwrap_or(f.balls[1 - k].p);
    let far = geom::norm(geom::sub(aim, from));
    let peak = match to {
        To::Foe { free: false } => 3.6,
        To::Foe { free: true } => 1.4,
        To::Spot => 1.6 + 0.25 * far,
        To::Ropes => 1.6 + 0.2 * far,
    };
    let z0 = f.brain.ukulele[k].me_z;
    let lock = if to == (To::Foe { free: true }) && f.rng.uniform(0.0, 1.0) > LOSES {
        0.0
    } else {
        LOCK
    };
    let s = &mut f.brain.ukulele[k];
    s.aboard = false;
    s.mode = Mode::Leap(Leap {
        t0,
        t1,
        from,
        aim,
        z0,
        peak,
        to,
        lock,
    });
    let what = match to {
        To::Foe { free: false } => 0,
        To::Foe { free: true } => 1,
        To::Spot => 2,
        To::Ropes => 3,
    };
    f.ev(
        "uk_leap",
        k as i64,
        vec![
            fv(from[0]),
            fv(from[1]),
            fv(t0),
            fv(aim[0]),
            fv(aim[1]),
            fv(t1),
            fv(peak),
            iv(what),
        ],
    );
    carry_me(f, k, from, z0);
}

/// How hard a scratch (all of it: every kick and the ropes, [`State::vigour`]) or a special's blow comes out: its own dice.
/// Kicks that each had their own evened one another out, every fight of a pair ended much alike, and Auto-balance could not
/// even them.
fn sway(f: &mut Fight) -> f64 {
    1.0 + f.rng.uniform(-SWAY, SWAY)
}

/// The damage the Ukulele took in one step, counted before the fight's handicaps and its own frailty.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.ukulele[k].seen.min(f.events.len());
    let worst = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .fold(0.0, f64::max);
    f.brain.ukulele[k].seen = f.events.len();
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * f.balls[k].guard;
    if scale > 1e-9 { worst / scale } else { worst }
}

/// The attack is broken off: whoever it held is free, and it is on its feet.
fn broken(f: &mut Fight, k: usize, why: i64) {
    let p = f.balls[k].p;
    if f.brain.ukulele[k].foe.is_some() {
        release(f, k, geom::sub(f.balls[1 - k].p, p), 0.0);
    }
    let ridden = f.brain.ukulele[k].aboard;
    if ridden {
        // it drops off beside the enemy
        let way = geom::scale(U2, f.brain.ukulele[k].side);
        let lim = f.rules.a - radius(f, k);
        f.balls[k].p = inside(geom::add(p, geom::scale(way, 1.25)), lim);
    }
    set_down(f, k);
    let s = &mut f.brain.ukulele[k];
    s.itch = None;
    s.trip = None;
    s.strum = None;
    s.does = Does::Own;
    s.mode = Mode::Stand;
    s.missed = true;
    if why == 0 {
        s.lumps = (s.lumps - 1).max(0);
    }
    f.ev("uk_off", k as i64, vec![iv(why), fv(p[0]), fv(p[1])]);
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

/// The four ways a kick can go: straight at a rope, so always slantwise across the picture. The nearest with room, or the
/// one with the most; `right`: only those toward that side of the picture.
fn way_out(f: &Fight, k: usize, right: Option<bool>) -> V2 {
    let o = 1 - k;
    let (p, lim) = (f.balls[o].p, f.rules.a - radius(f, o));
    let mut best: Option<(f64, V2)> = None;
    for u in [[1.0, 0.0], [0.0, -1.0], [-1.0, 0.0], [0.0, 1.0]] {
        if right.is_some_and(|r| r != (geom::dot(u, U2) > 0.0)) {
            continue;
        }
        let d = to_rope(p, u, lim);
        let cost = if d < ROOM { 20.0 - d } else { d };
        if best.is_none_or(|(c, _)| cost < c - 1e-9) {
            best = Some((cost, u));
        }
    }
    best.map_or(U2, |(_, u)| u)
}

/// It comes down on the enemy.
fn land_on(f: &mut Fight, k: usize, t1: f64, free: bool) {
    let (o, beat) = (1 - k, f.rules.beat);
    let s = &f.brain.ukulele[k];
    let body = if free { Body::One } else { Body::of(s.lumps) };
    let n = s.kicks + 1;
    // the paw lands on the bar's fourth beat, wherever in the bar it came down
    let paw = t1 + if free { 1.0 } else { 2.0 } * beat;
    let u = way_out(f, k, None);
    let side = if geom::dot(u, U2) > 0.0 { -1.0 } else { 1.0 };
    let p = f.balls[o].p;
    hands_off(f, o);
    let vigour = sway(f);
    let s = &mut f.brain.ukulele[k];
    s.vigour = vigour;
    s.mode = Mode::Ride;
    s.aboard = true;
    s.side = side;
    s.does = if body == Body::Back { Does::Back } else { Does::Ridden };
    s.itch = Some(Itch {
        t: paw,
        side,
        body,
        half: free,
        cocked: false,
        was: p,
    });
    carry_me(f, k, p, TOP);
    f.ev(
        "uk_bite",
        k as i64,
        vec![
            fv(p[0]),
            fv(p[1]),
            iv(side as i64),
            iv(body.code()),
            iv(i64::from(free)),
            fv(paw),
            iv(n),
        ],
    );
    f.damage(k, o, DMG_BITE * TUNE, "bite", p, 0);
    if body == Body::Back && self::free(f, k) {
        // it tips over, and lies there until the paw
        f.brain.ukulele[k].trip = Some(Trip::Back {
            t0: paw,
            from: p,
            to: p,
            u,
            done: 0,
        });
        take_whole(f, k, p);
    }
}

/// The paw lands.
fn kick(f: &mut Fight, k: usize, i: Itch) {
    let o = 1 - k;
    let beat = f.rules.beat;
    f.brain.ukulele[k].itch = None;
    if gripped(f, o) {
        f.brain.ukulele[k].does = Does::Own;
        return;
    }
    let from = f.balls[o].p;
    let lim = f.rules.a - radius(f, o);
    let mut u = way_out(f, k, Some(i.side < 0.0));
    if to_rope(from, u, lim) < 0.5 * ROOM {
        u = way_out(f, k, None);
    }
    {
        let s = &mut f.brain.ukulele[k];
        s.kicks += 1;
        s.thrown = false;
        if !i.half {
            s.lumps = if i.body == Body::Back { 0 } else { s.lumps + 1 };
        }
    }
    if i.body == Body::Two {
        // the short kick, inward; the big one half a beat later, the other way
        let back = geom::scale(u, -SHORT.min(to_rope(from, geom::scale(u, -1.0), lim)));
        let to = geom::add(from, back);
        paw(f, k, from, geom::scale(u, -1.0), i, 0, i.t + 0.5 * beat, to);
        let dmg = DMG_SHORT * f.brain.ukulele[k].vigour * TUNE;
        f.damage(k, o, dmg, "scratch", from, 0);
        if free(f, k) {
            f.brain.ukulele[k].does = Does::Kicked;
            f.brain.ukulele[k].trip = Some(Trip::Short {
                t0: i.t,
                t1: i.t + 0.5 * beat,
                from,
                to,
            });
            take_whole(f, k, from);
        }
        return;
    }
    let part = if i.half { 0.5 } else { 1.0 };
    let dmg = DMG_LEG * part * f.brain.ukulele[k].vigour * TUNE;
    fling(f, k, i.t, u, i.body, i.half, 0, dmg);
}

/// `uk_kick`.
#[allow(clippy::too_many_arguments)]
fn paw(f: &mut Fight, k: usize, at: V2, u: V2, i: Itch, foot: i64, t1: f64, to: V2) {
    f.ev(
        "uk_kick",
        k as i64,
        vec![
            fv(at[0]),
            fv(at[1]),
            fv(u[0]),
            fv(u[1]),
            iv(i.body.code()),
            iv(foot),
            fv(t1),
            fv(to[0]),
            fv(to[1]),
            iv(i64::from(i.half)),
        ],
    );
}

/// The kick that sends it into the ropes, at `t0` along `u`.
#[allow(clippy::too_many_arguments)]
fn fling(f: &mut Fight, k: usize, t0: f64, u: V2, body: Body, half: bool, foot: i64, dmg: f64) {
    let (o, beat) = (1 - k, f.rules.beat);
    let from = f.balls[o].p;
    let lim = f.rules.a - radius(f, o);
    let far = to_rope(from, u, lim) * if half { 0.6 } else { 1.0 };
    let to = geom::add(from, geom::scale(u, far));
    // it arrives on the beat, or on the off-beat when the ropes are near
    let t1 = t0 + if far > 2.0 { 1.0 } else { 0.5 } * beat;
    let i = Itch {
        t: t0,
        side: 0.0,
        body,
        half,
        cocked: true,
        was: from,
    };
    paw(f, k, from, u, i, foot, t1, to);
    f.damage(k, o, dmg, "scratch", from, 0);
    if !free(f, k) {
        f.brain.ukulele[k].does = Does::Own;
        f.knock(o, u, 1.0);
        return;
    }
    f.balls[o].slow = 0.0;
    f.brain.ukulele[k].does = Does::Kicked;
    f.brain.ukulele[k].trip = Some(Trip::Fly {
        t0,
        t1,
        from,
        to,
        u,
        body,
        half,
    });
    take_whole(f, k, from);
}

/// The enemy meets the ropes (or a post) at `at`, flying along `u`, for `dmg`: the move's own slam (the engine's comes once
/// in a dozen beats).
fn slam_with(f: &mut Fight, k: usize, at: V2, u: V2, dmg: f64) {
    let o = 1 - k;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    if f.damage(k, o, dmg * TUNE, "rope_slam", at, 0) {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    // back off the ropes, a little to the side with more room
    let side = if geom::dot(perp(u), at) > 0.0 { -0.45 } else { 0.45 };
    let back = geom::add(geom::scale(u, -1.0), geom::scale(perp(u), side));
    release(f, k, back, 0.45);
}

/// The enemy on its way, this step.
fn travel(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let Some(trip) = f.brain.ukulele[k].trip else {
        return;
    };
    if gripped(f, 1 - k) {
        f.brain.ukulele[k].trip = None;
        release(f, k, [0.0, 0.0], 0.0);
        return;
    }
    match trip {
        Trip::Short { t0, t1, from, to } => {
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            take_whole(f, k, lerp(from, to, u * (2.0 - u)));
            if t + 1e-9 >= t1 {
                f.brain.ukulele[k].trip = None;
                let way = geom::scale(unit(geom::sub(from, to)), 1.0);
                let way = if geom::norm(geom::sub(from, to)) > 0.05 {
                    way
                } else {
                    way_out(f, k, None)
                };
                let dmg = DMG_LONG * f.brain.ukulele[k].vigour * TUNE;
                fling(f, k, t1, way, Body::Two, false, 1, dmg);
            }
        }
        Trip::Fly {
            t0,
            t1,
            from,
            to,
            u,
            body,
            half,
        } => {
            // a tenth of a second in which nothing moves, then off fast, and still fast at the ropes
            let a = t0 + 0.09;
            let x = clamp((t - a) / (t1 - a).max(1e-6), 0.0, 1.0);
            take_whole(f, k, lerp(from, to, x * (1.35 - 0.35 * x)));
            f.brain.ukulele[k].foe_z = 0.35 * dmath::sin(PI * x);
            if t + 1e-9 >= t1 {
                f.brain.ukulele[k].trip = None;
                f.ev("uk_slam", k as i64, vec![fv(to[0]), fv(to[1]), iv(body.code())]);
                if half {
                    release(f, k, u, 0.2);
                } else {
                    slam_with(f, k, to, u, DMG_SLAM * f.brain.ukulele[k].vigour);
                }
            }
        }
        Trip::Back { t0, from, to, u, done } => {
            if t + 1e-9 < t0 {
                take_whole(f, k, from);
                return;
            }
            let (mut to, mut done, mut u) = (to, done, u);
            if done == 0 {
                u = way_out(f, k, Some(f.brain.ukulele[k].side < 0.0));
                let lim = f.rules.a - radius(f, 1 - k);
                to = geom::add(from, geom::scale(u, to_rope(from, u, lim)));
                let last = t0 + PEDALS[PEDALS.len() - 1] * beat;
                let i = Itch {
                    t: t0,
                    side: 0.0,
                    body: Body::Back,
                    half: false,
                    cocked: true,
                    was: from,
                };
                paw(f, k, from, u, i, 0, last, to);
                let s = &mut f.brain.ukulele[k];
                s.kicks += 1;
                s.lumps = 0;
                s.itch = None;
            }
            let total = PEDALS[PEDALS.len() - 1] * beat;
            let x = clamp((t - t0) / total, 0.0, 1.0);
            let p = lerp(from, to, x * x * (1.6 - 0.6 * x));
            take_whole(f, k, p);
            f.brain.ukulele[k].trip = Some(Trip::Back { t0, from, to, u, done });
            while done < PEDALS.len() && t + 1e-9 >= t0 + PEDALS[done] * beat {
                f.ev("uk_pedal", k as i64, vec![iv(done as i64), fv(p[0]), fv(p[1])]);
                done += 1;
                let last = done == PEDALS.len();
                let dmg = if last { DMG_LAST } else { DMG_PEDAL } * f.brain.ukulele[k].vigour * TUNE;
                f.damage(k, 1 - k, dmg, "scratch", p, done as i64);
                f.brain.ukulele[k].trip = Some(Trip::Back { t0, from, to, u, done });
                if last {
                    f.brain.ukulele[k].trip = None;
                    f.ev("uk_slam", k as i64, vec![fv(to[0]), fv(to[1]), iv(Body::Back.code())]);
                    slam_with(f, k, to, u, DMG_SLAM * f.brain.ukulele[k].vigour);
                    return;
                }
            }
        }
    }
}

/// Where it jumps off to: away from where the paw sends the enemy, on the floor inside the ropes.
fn off_spot(f: &mut Fight, k: usize, side: f64) -> V2 {
    let lim = f.rules.a - radius(f, k);
    let p = f.balls[k].p;
    let slant = f.rng.uniform(-0.9, 0.9);
    let way = from_screen(side, slant);
    let far = (2.1 + f.rng.uniform(-0.3, 0.5)).min(to_rope(p, unit(way), lim));
    let to = geom::add(p, geom::scale(unit(way), far));
    if geom::norm(geom::sub(to, p)) < 1.2 {
        // no room on that side: along the ropes
        let along = from_screen(0.3 * side, if on_screen(p).1 > 0.0 { -1.0 } else { 1.0 });
        return inside(geom::add(p, geom::scale(unit(along), 2.0)), lim);
    }
    inside(to, lim)
}

/// Where it sits to strum: at the rope furthest from the enemy that it can reach, not where the names are.
fn perch(f: &Fight, k: usize) -> V2 {
    let lim = f.rules.a - radius(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let mut best = (f64::MIN, me);
    for ax in 0..2 {
        for sign in [-1.0, 1.0] {
            for along in [-1.2, 0.0, 1.2] {
                let mut p = [along, along];
                p[ax] = sign * lim;
                let gain = geom::norm(geom::sub(p, foe)).min(4.0) - 0.35 * geom::norm(geom::sub(p, me))
                    + if sign < 0.0 { 0.5 } else { 0.0 };
                if gain > best.0 {
                    best = (gain, p);
                }
            }
        }
    }
    best.1
}

/// What the standard attack does this step.
fn act(f: &mut Fight, k: usize, hurt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let busy = {
        let s = &f.brain.ukulele[k];
        !matches!(s.mode, Mode::Stand) || s.itch.is_some() || s.trip.is_some()
    };
    if busy && lost(f, k) {
        broken(f, k, 1);
        return;
    }
    travel(f, k);
    if let Some(mut i) = f.brain.ukulele[k].itch {
        let aboard = f.brain.ukulele[k].aboard;
        if aboard && hurt >= HEAVY && t < i.t - OFF && !f.brain.ukulele[k].thrown {
            f.brain.ukulele[k].thrown = true;
            broken(f, k, 0);
            return;
        }
        if aboard && gripped(f, o) {
            broken(f, k, 1);
            return;
        }
        if !i.cocked && t + 1e-9 >= i.t - beat {
            i.cocked = true;
            // (it hops over when the enemy has walked to the ropes on the side the kick would go)
            let there = way_out(f, k, Some(i.side < 0.0));
            let lim = f.rules.a - radius(f, o);
            if i.body != Body::Back && to_rope(f.balls[o].p, there, lim) < 1.5 * ROOM {
                let u = way_out(f, k, None);
                i.side = if geom::dot(u, U2) > 0.0 { -1.0 } else { 1.0 };
                f.brain.ukulele[k].side = i.side;
            }
            i.was = f.balls[o].p;
            f.brain.ukulele[k].itch = Some(i);
            f.ev("uk_cock", k as i64, vec![iv(i.side as i64), iv(i.body.code()), fv(i.t)]);
        }
        if i.cocked && i.body != Body::Back && free(f, k) && f.brain.ukulele[k].foe.is_none() {
            let gap = geom::sub(f.balls[o].p, i.was);
            if geom::norm(gap) < 0.3 {
                f.balls[o].p = geom::add(i.was, geom::scale(gap, HOBBLE));
            }
            i.was = f.balls[o].p;
            f.brain.ukulele[k].itch = Some(i);
        }
        if i.body != Body::Back && t + 1e-9 >= i.t {
            kick(f, k, i);
        }
    }
    match f.brain.ukulele[k].mode {
        Mode::Stand => {
            if let Some(t0) = f.brain.ukulele[k].strum
                && f.brain.ukulele[k].trip.is_none()
                && !special(&f.brain.ukulele[k])
            {
                if t > t0 + 2.4 * beat {
                    f.brain.ukulele[k].strum = None;
                    return;
                }
                let at = perch(f, k);
                let t1 = (t + 0.7 * beat).max(t0 + 0.7 * beat);
                leap(f, k, t, t1, To::Ropes, Some(at));
            }
        }
        Mode::Leap(mut l) => {
            if let To::Foe { .. } = l.to
                && t < l.t1 - l.lock
            {
                // the shadow follows where the enemy will be
                let lim = f.rules.a - radius(f, k);
                let from = f.balls[k].p;
                let lead = super::lead(f, from, o, l.lock);
                let to = inside(geom::add(f.balls[o].p, geom::scale(lead, 0.7)), lim);
                let gap = geom::sub(to, l.aim);
                let pace = if l.lock > 0.0 { CHASE } else { HOME };
                let (d, most) = (geom::norm(gap), pace * f.rules.dt);
                l.aim = if d > most {
                    geom::add(l.aim, geom::scale(gap, most / d))
                } else {
                    to
                };
                f.brain.ukulele[k].mode = Mode::Leap(l);
            }
            let u = clamp((t - l.t0) / (l.t1 - l.t0).max(1e-6), 0.0, 1.0);
            let end = match l.to {
                To::Foe { .. } => TOP * 0.9,
                To::Spot => 0.0,
                To::Ropes => PERCH,
            };
            let z = l.z0 * (1.0 - u) + end * u + l.peak * 4.0 * u * (1.0 - u);
            carry_me(f, k, lerp(l.from, l.aim, u * (1.4 - 0.4 * u)), z);
            if t + 1e-9 < l.t1 {
                return;
            }
            down(f, k, l);
        }
        Mode::Ride => {
            let leave = match (f.brain.ukulele[k].itch, f.brain.ukulele[k].trip) {
                (_, Some(Trip::Back { t0, .. })) => t0 + PEDALS[PEDALS.len() - 1] * beat - OFF,
                (Some(i), _) => i.t - OFF,
                _ => t,
            };
            if t + 1e-9 >= leave {
                let side = f.brain.ukulele[k].side;
                let at = off_spot(f, k, side);
                leap(f, k, t, t + OFF + AWAY * beat, To::Spot, Some(at));
            }
        }
        Mode::Strum { t0, mut done, at, bar } => {
            let n = done;
            while done < bar.len() && t + 1e-9 >= t0 + bar[done].0 * beat {
                stroke(f, k, done, bar[done].1);
                done += 1;
            }
            // (knocked off the ropes, it plays on on its feet)
            let off = geom::norm(geom::sub(f.balls[k].p, at)) > 0.3;
            f.brain.ukulele[k].me_z = if off { 0.0 } else { PERCH };
            if n != done {
                f.brain.ukulele[k].mode = Mode::Strum { t0, done, at, bar };
            }
            if t + 1e-9 >= t0 + 3.6 * beat {
                f.brain.ukulele[k].mode = Mode::Stand;
            }
        }
    }
}

/// It comes down at the end of leap `l`.
fn down(f: &mut Fight, k: usize, mut l: Leap) {
    let (o, beat) = (1 - k, f.rules.beat);
    match l.to {
        To::Foe { free: hop } => {
            if hop && l.lock <= 0.0 {
                // (an enemy that is somewhere else at every beat is found there)
                l.aim = f.balls[o].p;
                carry_me(f, k, l.aim, TOP * 0.9);
            }
            let gap = geom::norm(geom::sub(l.aim, f.balls[o].p));
            let most = CATCH + (radius(f, o) - f.rules.r).max(0.0);
            if gap <= most && !gripped(f, o) && f.winner.is_none() {
                land_on(f, k, l.t1, hop);
                return;
            }
            set_down(f, k);
            f.brain.ukulele[k].mode = Mode::Stand;
            f.ev("uk_miss", k as i64, vec![fv(l.aim[0]), fv(l.aim[1])]);
            if !hop && gap <= HOP && !gripped(f, o) {
                leap(f, k, l.t1, l.t1 + beat, To::Foe { free: true }, None);
            } else {
                f.brain.ukulele[k].missed = true;
                f.ev("uk_shrug", k as i64, vec![fv(l.aim[0]), fv(l.aim[1])]);
            }
        }
        To::Spot => {
            set_down(f, k);
            f.brain.ukulele[k].mode = Mode::Stand;
        }
        To::Ropes => {
            set_down(f, k);
            let s = &mut f.brain.ukulele[k];
            let t0 = s.strum.take().unwrap_or(l.t1);
            let how = if s.missed { 3 } else { s.strums % 3 };
            let chord = s.strums.rem_euclid(4);
            s.strums += 1;
            s.me_z = PERCH;
            let bar: &'static [(f64, i64)] = if l.t1 > t0 + 1.05 * beat { &STRUM_LATE } else { &STRUM };
            // (the strokes that fell while it was still on its way are not made up for)
            let done = bar.iter().filter(|(b, _)| t0 + b * beat < l.t1 - 0.05).count();
            s.mode = Mode::Strum {
                t0,
                done,
                at: l.aim,
                bar,
            };
            f.ev(
                "uk_perch",
                k as i64,
                vec![fv(l.aim[0]), fv(l.aim[1]), fv(t0), iv(how), iv(chord)],
            );
        }
    }
}

/// Stroke `i` of its strum bar, `kind` of a stroke: the enemy's leg goes with it.
fn stroke(f: &mut Fight, k: usize, i: usize, kind: i64) {
    let o = 1 - k;
    let s = &f.brain.ukulele[k];
    let puppet = s.kicks > 0 && s.foe.is_none() && !s.missed && free(f, k);
    let chord = (s.strums - 1).rem_euclid(4);
    f.ev(
        "uk_strum",
        k as i64,
        vec![iv(i as i64), iv(kind), iv(i64::from(puppet)), iv(chord)],
    );
    if puppet && kind == 0 {
        let p = f.balls[o].p;
        f.damage(k, o, DMG_THUMP * TUNE, "thump", p, 0);
    }
}

// ------------------------------------------------------------------ its step

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.ukulele[k].t_pose {
        return;
    }
    let s = &mut f.brain.ukulele[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let mode = if s.fetch.is_some() {
        4
    } else if s.circus.is_some() {
        5
    } else if s.sneeze.is_some() {
        6
    } else {
        s.mode.code()
    };
    let data = vec![
        iv(mode),
        fv(s.me_z),
        iv(s.does as i64),
        fv(s.foe_z),
        iv(s.side as i64),
        iv(s.lumps),
        iv(s.kicks),
    ];
    f.ev("uk_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let hurt = hurt(f, k);
    if f.winner.is_none() {
        slips(f, k);
        begin(f, k);
        fetch::step(f, k);
        circus::step(f, k, dt);
        sneeze::step(f, k, dt);
        act(f, k, hurt);
    }
    let s = &f.brain.ukulele[k];
    let guard = FRAIL * sneeze::guard(s).unwrap_or(if s.aboard { RIDING } else { 1.0 });
    let b = &mut f.balls[k];
    b.resting = true;
    b.guard = guard;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    if geom::norm(to) > 0.2 {
        f.balls[k].th = dmath::atan2(to[1], to[0]).rem_euclid(dmath::TAU);
    }
    pose(f, k);
}

/// What it wants for this step (`None`: the fighter is not one): it never walks. It leaps ([`leap`]), and between two leaps
/// it stands.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    Some(Want {
        dir: v.u,
        pace: 0.0,
        turn: 1440.0,
        accel: 60.0,
        ropes: true,
    })
}

//! UKULELE's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-ukulele-surf-design.md`): **IT SURFS
//! EVERYTHING**. A ball on two bare feet, on a koa longboard. A UKULELE fights this way in a rework fight whose `forms`
//! gives it form 2; form 1 (its starter) and every fight without `rework` keep the old waves and the roster's specials.
//!
//! Its standard attack is **SURF'S UP**, a wave a bar, in sets of three. A wave comes in under an upper rope and runs to the
//! rope opposite; where it goes, how it breaks and how it is ridden is [`bf_core::surfing`], which the picture draws from
//! too. It aims at where the enemy is and locks on the bar's first beat; its foot is there on the second. The nose: past the
//! enemy, a cutback, and the board's nose rams it on two and a half. The axe: off the lip into the air, a silent beat, and
//! down on it nose first on the fourth beat. Over the falls: the enemy goes up the face, hangs in the lip upside down for a
//! silent beat, and lands with it on the fourth; then it rolls into the lower ropes.
//!
//! Within a unit of the locked place along the crest the wave has it ([`Caught::Full`]); further back is only foam, half of
//! everything; further on the clean shoulder lifts it over unhurt. The water draws the enemy toward the next wave between
//! two hits ([`backwash`]), and one heavy hit ([`HEAVY`]) throws the Ukulele off: a wipeout, at most once in three waves. Its
//! board shoots up on its leash and comes down on the enemy if that is near, else on itself; then the same wave comes again.
//!
//! Its level 2 special is FACEPALM ([`palm`]), its level 3 FLOOR IS LAVA ([`lava`]), its low HANG TEN ([`tube`]). They go one
//! at a time, start on a bar's first beat, three waves apart, and never between the second and the third wave of a set.
//!
//! The Ukulele never walks: it is on its board, and is put where that is after every step of the engine ([`hold`]), and so
//! is the enemy while the water has it.
//!
//! Events: `uk_pose` (30 a second: what it is doing (0 between two waves, 1 a wave, 2 a wipeout, 3 lost, 4 to 6 its
//! specials), its height, what the enemy is doing ([`Does`]), its height (ring units), how far it has turned over
//! (degrees), the spot of a special x, y, the waves so far); `uk_wave` (on the lock: kind, side, when its foot is there, the
//! beat, the aim x, y, which wave of the fight, 1 if there is no room to pass, 1 if nobody rides it); `uk_tail` (x, y: its
//! tail kicks an enemy that stands too near); `uk_catch` (how: 0 full, 1 foam, 2 lifted over, 3 it was gone; x, y);
//! `uk_blow` (how, x, y, way x, y, when it is over, there x, y, kind); `uk_slam` (x, y, kind); `uk_wipe` (x, y, when the
//! board lands, which way x, y); `uk_drop` (x, y, when, whom); `uk_bonk` (x, y, whom, 1 if it hit); `uk_off` (x, y: something
//! broke it off); `uk_hold` (which special, since beat, until when). Hits: `nose`, `axe`, `falls`, `foam`, `tail`,
//! `rope_slam`, `board`.

use bf_core::dmath;
use bf_core::event::Value;
use bf_core::surfing::{Kind, UP, Wave};

use super::blocks::View;
use super::tells::{self, Shape};
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod lava;
pub mod palm;
#[cfg(test)]
mod tests;
pub mod tube;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "UKULELE";
pub const FORM: i64 = 2;

/// How far off the locked place along the crest an enemy is still caught, by the kind of wave; a tiny one is caught from
/// further.
const CATCH: [f64; 3] = [1.0, 0.9, 1.0];
const TINY: f64 = 0.4;
const HUGE: f64 = 0.8;
/// How far in front of its foot the enemy may be when the wave is there: further, and it has outrun it.
const OUTRUN: f64 = 1.1;
/// How near the rope it comes from an enemy may stand: nearer, and the bulge of the rope pushes it in.
const ROOM: f64 = 1.5;
/// Ring units a beat: how fast the standing wave draws the enemy to its foot and along it to where it will break, and the
/// backwash the enemy up the picture.
const DRAWN: f64 = 1.3;
const ALONG: f64 = 2.3;
const BACK: f64 = 1.05;
/// An enemy this near when it takes off gets the board's tail, and goes this far along the crest.
const TAIL: f64 = 1.0;
const TAILED: f64 = 1.4;
/// Beats the Ukulele takes from where it is to where a wave has it.
const JOIN: f64 = 0.55;
/// One hit of this much (in points of 100, before any handicap) throws it off its board; how many waves it stays on after.
const HEAVY: f64 = 4.0;
const DRY: i64 = 3;
/// How near the enemy has to be for the loose board to look for it, and to be hit by it.
const LEASHED: f64 = 2.4;
const UNDER: f64 = 0.85;
/// Bars of waves between two of its earned specials.
const BETWEEN: i64 = 3;
/// How late a bar's wave may still be sent, in beats.
const LATE: f64 = 0.3;
/// An enemy that was let go in the middle of a move of its own catches up with that move no faster than this (ring units
/// a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// Seconds of daze given each step while something of its own carries the enemy whole.
const DAZE: f64 = 0.05;
/// How high its board floats between two waves (ring units).
const FLOAT: f64 = 0.15;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it counts
/// [`FRAIL`] times.
pub(crate) const TUNE: f64 = 2.1;
pub(crate) const FRAIL: f64 = 1.6;
const DMG: [f64; 3] = [3.5, 5.0, 7.5];
const DMG_SLAM: f64 = 3.0;
const DMG_TAIL: f64 = 1.0;
/// How much of a wave's own force there is in one that nobody is on.
const EMPTY: f64 = 0.6;
const DMG_BOARD: f64 = 3.0;
const DMG_OWN: f64 = 0.6;
/// How much harder or softer a whole wave, or a special's blow, can come out ([`sway`]).
const SWAY: f64 = 0.5;
/// And how much larger or smaller the sea is on one day than on another: one roll for the whole fight.
const SEA: f64 = 0.3;
/// And how well it slept: how much more or less every hit on it counts, one roll for the whole fight as well.
const NIGHT: f64 = 0.2;

/// What the enemy is doing, as far as it is the Ukulele's work (its number in `uk_pose`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Does {
    /// Its own thing (on top of whatever water is under it).
    #[default]
    Own = 0,
    /// A wave has it.
    Wet = 1,
    /// It goes over the falls.
    Falls = 2,
    /// It is knocked or rolled away.
    Thrown = 3,
    /// It lies under a palm tree's hand.
    Flat = 4,
    /// On a rock in the lava; from one to the next.
    Rock = 5,
    Hops = 6,
    /// It is surfed.
    Ridden = 7,
    /// On the ring that has become a surfboard; under it; nowhere; out of the sky.
    Deck = 8,
    Under = 9,
    Gone = 10,
    Drops = 11,
    /// It lies there, soaked.
    Soaked = 12,
}

/// How a wave has met the enemy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Caught {
    /// It has not been there yet.
    #[default]
    No,
    Full,
    /// Only the broken water: half of everything.
    Foam,
    /// On the clean shoulder, and over.
    Over,
    /// It was gone.
    Out,
}

impl Caught {
    fn code(self) -> i64 {
        match self {
            Caught::No | Caught::Full => 0,
            Caught::Foam => 1,
            Caught::Over => 2,
            Caught::Out => 3,
        }
    }
}

/// A wave under way.
#[derive(Clone, Copy, Debug)]
struct Ride {
    w: Wave,
    /// Nobody is on it.
    empty: bool,
    caught: Caught,
    /// Where the enemy was when it was caught, and whether it cannot be moved.
    from: V2,
    solid: bool,
    /// Whether the blow has fallen, and how hard this wave comes out ([`sway`]).
    done: bool,
    vigour: f64,
}

/// A wipeout: since when, where it lies, which way it was knocked, when its board lands, and where on whom.
#[derive(Clone, Copy, Debug)]
struct Wipe {
    t0: f64,
    p: V2,
    u: V2,
    land: f64,
    aim: Option<(V2, usize)>,
    done: bool,
}

/// An enemy on its way: from when to when, from where to where, how high between, and what the ropes do to it.
#[derive(Clone, Copy, Debug)]
struct Trip {
    t0: f64,
    t1: f64,
    from: V2,
    to: V2,
    u: V2,
    high: f64,
    /// Degrees it turns over on the way, and how far it had turned.
    turn: f64,
    was: f64,
    slam: f64,
    kind: Kind,
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Palm,
    Lava,
    Tube,
}

/// Whoever it carries: where, and whether the enemy's weapon has to sleep too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// The way it takes from one thing it rides to the next: how far it was off, how high, since when, how long.
#[derive(Clone, Copy, Debug, Default)]
struct Join {
    tag: i64,
    off: V2,
    z: f64,
    t0: f64,
    secs: f64,
}

/// A special's clock: it can stand still while somebody else has hold of the enemy.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    t0: f64,
    until: f64,
    at: f64,
    waited: i64,
}

impl Clock {
    fn new(t0: f64) -> Clock {
        Clock {
            t0,
            until: f64::MIN,
            at: 0.0,
            waited: 0,
        }
    }

    /// Beats since its start.
    fn since(&self, t: f64, beat: f64) -> f64 {
        if t < self.until { self.at } else { (t - self.t0) / beat }
    }

    /// It stands still for a beat; false when it has done so often enough.
    fn wait(&mut self, f: &mut Fight, k: usize, which: i64) -> bool {
        let (t, beat) = (f.t, f.rules.beat);
        if self.waited >= PATIENCE {
            return false;
        }
        self.at = self.since(t, beat);
        self.waited += 1;
        self.t0 += beat;
        self.until = t + beat;
        f.ev("uk_hold", k as i64, vec![iv(which), fv(self.at), fv(self.until)]);
        true
    }
}

/// The longest a special waits for an enemy that somebody else has hold of, in beats.
const PATIENCE: i64 = 4;

/// What a UKULELE in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    sea: f64,
    night: f64,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    ride: Option<Ride>,
    wipe: Option<Wipe>,
    trip: Option<Trip>,
    /// The waves that have been ridden, those sent, those since its last wipeout, and the rope the next one comes from.
    waves: i64,
    sent: i64,
    dry: i64,
    side: i64,
    /// The bar whose wave waits a moment ([`LATE`]).
    wait: Option<f64>,
    /// Bars it has begun, and how many bars its next earned special waits for.
    bars: i64,
    owed: i64,
    earned: Option<Special>,
    /// What it carries: the enemy, itself; and its way to what it rides next.
    foe: Option<Pin>,
    me: Option<Pin>,
    join: Join,
    /// Where the enemy it let go was a step ago, and until when that matters ([`LEASH`]).
    leash: Option<(V2, f64)>,
    /// The heights the picture draws them at, in ring units, what the enemy does, how far it has turned over, a special's
    /// spot on the floor.
    foe_z: f64,
    me_z: f64,
    does: Does,
    turn: f64,
    spot: V2,
    /// When it last told the picture, and how many of the fight's events it has read.
    t_pose: f64,
    seen: usize,
    /// Its specials, one at a time, and how often each has been played.
    palm: Option<palm::Palm>,
    lava: Option<lava::Lava>,
    tube: Option<tube::Tube>,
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
        AbilityKind::Shockwave => Some(Special::Palm),
        AbilityKind::Haste => Some(Special::Lava),
        AbilityKind::Spout => Some(Special::Tube),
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
        grapple::release(f, o, "washed");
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
    s.turn = 0.0;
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

/// Moves the enemy by `by` without taking its own feet from it.
fn nudge(f: &mut Fight, k: usize, by: V2) {
    let o = 1 - k;
    if !free(f, k) || f.brain.ukulele[k].foe.is_some() {
        return;
    }
    let lim = f.rules.a - radius(f, o);
    f.balls[o].p = inside(geom::add(f.balls[o].p, by), lim);
}

/// Puts the Ukulele at `p`, `z` high, on what it rides now (`tag`); it gets there from what it rode before in `beats`.
/// `firm`: nothing can take it off its board now.
fn seat(f: &mut Fight, k: usize, tag: i64, p: V2, z: f64, beats: f64, firm: bool) {
    let (t, beat) = (f.t, f.rules.beat);
    let was = f.balls[k].p;
    let lim = f.rules.a - 0.75 * radius(f, k);
    let s = &mut f.brain.ukulele[k];
    if s.join.tag != tag {
        s.join = Join {
            tag,
            off: geom::sub(was, p),
            z: s.me_z - z,
            t0: t,
            secs: (beats * beat).max(1e-6),
        };
    }
    let j = s.join;
    let left = 1.0 - smooth((t - j.t0) / j.secs);
    let p = inside(geom::add(p, geom::scale(j.off, left)), lim);
    s.me = Some(Pin { p, whole: false });
    s.me_z = z + j.z * left;
    let b = &mut f.balls[k];
    b.carried = firm;
    b.p = p;
}

/// It is off its board, and on its own.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.ukulele[k];
    s.me_z = 0.0;
    s.join.tag = -1;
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
        if let Some(pin) = f.brain.ukulele[k].me {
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
    let side = side_of(f, k, 0);
    let sea = 1.0 + f.rng.uniform(-SEA, SEA);
    let night = 1.0 + f.rng.uniform(-NIGHT, NIGHT);
    let s = &mut f.brain.ukulele[k];
    s.ready = true;
    s.sea = sea;
    s.night = night;
    s.seen = seen;
    s.t_pose = -1.0;
    s.dry = DRY;
    s.side = side;
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.palm.is_some() || s.lava.is_some() || s.tube.is_some()
}

/// Whether nothing of its is under way.
fn idle(s: &State) -> bool {
    s.ride.is_none() && s.wipe.is_none() && s.trip.is_none() && !special(s)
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
    let earned = b.ready.iter().flatten().any(|r| f.t + 1e-6 >= *r);
    (low || (s.bars >= s.owed && earned && s.waves.rem_euclid(3) != 2)) && free(f, k) && !reaching(f, 1 - k)
}

/// `fire`'s branch for it: FACEPALM ([`palm`]), FLOOR IS LAVA ([`lava`]) and HANG TEN ([`tube`]); says whether it took it.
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
    s.wait = None;
    if sp != Special::Tube {
        s.earned = Some(sp);
    }
    f.balls[k].boost = 0.0;
    hands_off(f, 1 - k);
    match sp {
        Special::Palm => palm::start(f, k),
        Special::Lava => lava::start(f, k),
        Special::Tube => tube::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, FACEPALM first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-6 >= r))
}

/// Whether its special `ab` cannot start now: it is busy, or it is not the bar's first beat, or the big wave of a set is
/// next, or the enemy cannot be taken hold of.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = of_kind(&ab.kind) else {
        return false;
    };
    let s = &f.brain.ukulele[k];
    let turn = match s.earned {
        Some(Special::Palm) => Special::Lava,
        _ => Special::Palm,
    };
    let earned = sp != Special::Tube;
    !idle(s)
        || lost(f, k)
        || stunned(f, k)
        || beat_of_bar(f, k) != Some(0)
        || (earned && (s.bars < s.owed || s.waves.rem_euclid(3) == 2))
        || (earned && both_due(f, k) && sp != turn)
        || !free(f, k)
        || reaching(f, 1 - k)
}

/// Whether UKULELE `k` has its enemy in the water, or has no floor to stand on for it: its enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.ukulele[k];
    on(f, k) && (s.foe.is_some() || s.lava.is_some() || s.tube.is_some())
}

/// The fighter's beat: the bars count from the fight's first beat, and on each one's first a wave is sent.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.ukulele[k].zero.get_or_insert(zero);
    if kb.rem_euclid(4) != 0 || f.winner.is_some() || special(&f.brain.ukulele[k]) {
        return;
    }
    let t0 = on_beat(f, k);
    let s = &mut f.brain.ukulele[k];
    s.bars += 1;
    s.wait = Some(t0);
}

// ------------------------------------------------------------------ the waves

/// The rope the next wave comes from, if it is of this kind of a set: the first one from where the Ukulele is nearer to
/// its start, the second from the other, the big one on the enemy's side.
fn side_of(f: &Fight, k: usize, n: i64) -> i64 {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    match Kind::of(n) {
        Kind::Nose => {
            let far = |side: i64| {
                let w = plan(f, k, Kind::Nose, side, f.t + f.rules.beat);
                geom::norm(geom::sub(w.rider(f.t).p, me))
            };
            i64::from(far(1) < far(0))
        }
        Kind::Axe => 1 - f.brain.ukulele[k].side,
        Kind::Falls => i64::from(on_screen(foe).0 > 0.0),
    }
}

/// The wave that would be sent now, its foot there at `ta`.
fn plan(f: &Fight, k: usize, kind: Kind, side: i64, ta: f64) -> Wave {
    let o = 1 - k;
    let lim = f.rules.a - radius(f, o);
    let mut w = Wave {
        kind,
        side,
        ta,
        beat: f.rules.beat,
        ..Wave::default()
    };
    // (the rope bulges first: nobody stands behind a wave that has not come in yet)
    let (at, v) = w.split(f.balls[o].p);
    w.aim = w.at(clamp(at, ROOM - lim, lim), clamp(v, -lim, lim));
    w.ram = kind == Kind::Nose && v * w.way() > 0.95;
    w
}

/// The bar that waits begins, as soon as it can: with its wave.
fn begin(f: &mut Fight, k: usize) {
    let Some(t0) = f.brain.ukulele[k].wait else {
        return;
    };
    let (o, t, beat) = (1 - k, f.t, f.rules.beat);
    if t > t0 + LATE * beat || special(&f.brain.ukulele[k]) {
        f.brain.ukulele[k].wait = None;
        return;
    }
    // (a special that is due has the bar's first step for itself; an enemy that is still rolling is at the ropes by then)
    let s = &f.brain.ukulele[k];
    if s.ride.is_some() || s.wipe.is_some() || (t < t0 + 1.5 * f.rules.dt && idle(s) && due(f, k)) {
        return;
    }
    let b = &f.balls[k];
    let empty = b.grabbed || b.held || b.pinned;
    if lost(f, k) && !empty {
        return;
    }
    let kind = Kind::of(f.brain.ukulele[k].waves.rem_euclid(3));
    let side = f.brain.ukulele[k].side;
    let w = plan(f, k, kind, side, t0 + beat);
    let vigour = sway(f);
    let s = &mut f.brain.ukulele[k];
    s.wait = None;
    s.sent += 1;
    s.ride = Some(Ride {
        w,
        empty,
        caught: Caught::No,
        from: [0.0; 2],
        solid: false,
        done: false,
        vigour,
    });
    let n = s.sent;
    f.ev(
        "uk_wave",
        k as i64,
        vec![
            iv(kind.code()),
            iv(side),
            fv(w.ta),
            fv(beat),
            fv(w.aim[0]),
            fv(w.aim[1]),
            iv(n),
            iv(i64::from(w.ram)),
            iv(i64::from(empty)),
        ],
    );
    let r = CATCH[kind.code() as usize] - 0.25;
    tells::publish(f, k, Shape::Circle { c: w.aim, r }, w.ta);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if !empty && geom::norm(geom::sub(me, foe)) < TAIL && free(f, k) && f.brain.ukulele[k].trip.is_none() {
        // no room to take off: the board's tail makes some
        let (_, v) = w.split(geom::sub(foe, me));
        let u = w.at(0.35, if v < 0.0 { -1.0 } else { 1.0 });
        f.ev("uk_tail", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        f.damage(k, o, DMG_TAIL * force(f, k), "tail", foe, 0);
        away(f, k, t, 0.6, unit(u), TAILED, 0.25, 0.0, 0.0, kind);
    }
}

/// The enemy goes `far` along `u` from where it is, in `beats`; at the ropes it stops.
#[allow(clippy::too_many_arguments)]
fn away(f: &mut Fight, k: usize, t0: f64, beats: f64, u: V2, far: f64, high: f64, turn: f64, slam: f64, kind: Kind) {
    let o = 1 - k;
    let from = f.balls[o].p;
    let lim = f.rules.a - radius(f, o);
    if !free(f, k) {
        f.knock(o, u, 1.0);
        return;
    }
    let to = geom::add(from, geom::scale(u, far.min(to_rope(from, u, lim))));
    let s = &mut f.brain.ukulele[k];
    s.does = Does::Thrown;
    s.trip = Some(Trip {
        t0,
        t1: t0 + beats * f.rules.beat,
        from,
        to: inside(to, lim),
        u,
        high,
        turn,
        was: s.turn,
        slam,
        kind,
    });
    f.balls[o].slow = 0.0;
    take_whole(f, k, from);
}

/// How hard a wave (all of it, [`Ride::vigour`]) or a special's blow comes out: its own dice, one roll for the whole of it.
fn sway(f: &mut Fight) -> f64 {
    1.0 + f.rng.uniform(-SWAY, SWAY)
}

/// What every damage number of its is multiplied with: the balance, and the day's sea ([`SEA`]).
fn force(f: &Fight, k: usize) -> f64 {
    TUNE * f.brain.ukulele[k].sea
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

/// The enemy meets the ropes (or a post) at `at`, on its way along `u`, for `dmg`: the move's own slam (the engine's comes
/// once in a dozen beats).
fn slam_with(f: &mut Fight, k: usize, at: V2, u: V2, dmg: f64) {
    let o = 1 - k;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    if f.damage(k, o, dmg * force(f, k), "rope_slam", at, 0) {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    release(f, k, geom::scale(u, -1.0), 0.3);
}

/// The enemy on its way, this step.
fn travel(f: &mut Fight, k: usize) {
    let t = f.t;
    let Some(r) = f.brain.ukulele[k].trip else {
        return;
    };
    if gripped(f, 1 - k) {
        f.brain.ukulele[k].trip = None;
        release(f, k, [0.0, 0.0], 0.0);
        return;
    }
    let x = clamp((t - r.t0) / (r.t1 - r.t0).max(1e-6), 0.0, 1.0);
    take_whole(f, k, lerp(r.from, r.to, x * (1.5 - 0.5 * x)));
    let s = &mut f.brain.ukulele[k];
    s.foe_z = r.high * 4.0 * x * (1.0 - x);
    s.turn = r.was + r.turn * x;
    if t + 1e-9 < r.t1 {
        return;
    }
    s.trip = None;
    s.turn = 0.0;
    if r.slam > 0.0 {
        f.ev("uk_slam", k as i64, vec![fv(r.to[0]), fv(r.to[1]), iv(r.kind.code())]);
        slam_with(f, k, r.to, r.u, r.slam);
    } else {
        release(f, k, r.u, 0.25);
    }
}

/// The water draws the enemy up the picture between two hits, toward the rope the next wave comes from.
fn backwash(f: &mut Fight, k: usize, dt: f64) {
    if on_screen(f.balls[1 - k].p).1 > -0.7 {
        nudge(f, k, geom::scale(D2, -BACK * dt / f.rules.beat));
    }
}

/// The wave is there: has it the enemy?
fn meet(f: &mut Fight, k: usize, r: &mut Ride) {
    let o = 1 - k;
    let (p, size) = (f.balls[o].p, radius(f, o));
    let ((w, v), (aw, av)) = (r.w.split(p), r.w.split(r.w.aim));
    let most = CATCH[r.w.kind.code() as usize] + if size < TINY { 0.3 } else { 0.0 } + (size - f.rules.r).max(0.0);
    let along = (v - av) * r.w.way();
    let nose = r.w.kind == Kind::Nose;
    r.caught = if r.empty {
        Caught::Foam
    } else if gripped(f, o) || w - aw > OUTRUN {
        Caught::Out
    } else if along > most || (nose && f.balls[o].air) {
        Caught::Over
    } else if along < -most {
        Caught::Foam
    } else {
        Caught::Full
    };
    r.from = p;
    r.solid = f.balls[o].anc.is_some() || size > HUGE;
    if r.caught == Caught::Full && !r.solid && free(f, k) {
        hands_off(f, o);
        f.balls[o].slow = 0.0;
        f.balls[o].boost = 0.0;
        f.brain.ukulele[k].trip = None;
        if r.w.kind == Kind::Falls {
            take_whole(f, k, p);
            f.brain.ukulele[k].does = Does::Falls;
        } else {
            take(f, k, p);
            f.brain.ukulele[k].does = Does::Wet;
        }
    }
    f.ev("uk_catch", k as i64, vec![iv(r.caught.code()), fv(p[0]), fv(p[1])]);
}

/// Where the wave carries an enemy it has, `b` beats after it was there.
fn borne(f: &mut Fight, k: usize, r: &Ride, b: f64) {
    let (o, t) = (1 - k, f.t);
    let lim = f.rules.a - radius(f, o);
    let ((w0, v0), (aw, av)) = (r.w.split(r.from), r.w.split(r.w.aim));
    let u = smooth(b / 0.5);
    match r.w.kind {
        Kind::Nose => {
            let p = inside(r.w.at(w0 + (aw + 0.1 - w0) * u, v0 + (av - v0) * u), lim);
            take(f, k, p);
            f.brain.ukulele[k].foe_z = r.w.over(t, p) / UP;
        }
        Kind::Axe => {
            let foot = r.w.crest(t) + 0.95;
            let p = inside(r.w.at(w0 + (foot - w0) * u, v0 + (av - 0.3 * r.w.way() - v0) * u), lim);
            take(f, k, p);
            f.brain.ukulele[k].foe_z = r.w.over(t, p) / UP;
        }
        Kind::Falls => {
            let (q, up, turn) = r.w.sucked(t, v0, lim);
            let p = lerp(r.from, q, smooth(b / 0.35));
            take_whole(f, k, p);
            let s = &mut f.brain.ukulele[k];
            s.foe_z = up / UP;
            s.turn = turn;
        }
    }
}

/// Its blow falls.
fn blow(f: &mut Fight, k: usize, r: &Ride) {
    let o = 1 - k;
    let kind = r.w.kind;
    let n = kind.code() as usize;
    let part = if r.caught == Caught::Foam { 0.5 } else { 1.0 };
    let how = if r.caught == Caught::Foam {
        "foam"
    } else {
        ["nose", "axe", "falls"][n]
    };
    let p = f.balls[o].p;
    let dmg = DMG[n] * if r.empty { EMPTY } else { part } * r.vigour * force(f, k);
    if r.empty {
        hands_off(f, o);
    }
    let way = r.w.way();
    let small = if radius(f, o) < TINY { 1.4 } else { 1.0 };
    let (u, far, beats, high, turn, slam): (V2, f64, f64, f64, f64, f64) = match (r.caught, kind) {
        (Caught::Foam, _) => (r.w.at(1.0, -0.25 * way), 0.9, 0.7, 0.2, 200.0, 0.0),
        (_, Kind::Nose) => {
            // away from the board's nose
            let s = if r.w.ram { way } else { -way };
            (r.w.at(0.75, 0.85 * s), 1.75 * small, 0.6, 0.45, 160.0 * s, 0.0)
        }
        (_, Kind::Axe) => (r.w.at(1.0, -0.2 * way), 1.2 * small, 0.6, 0.5, 220.0, 0.0),
        (_, Kind::Falls) => (r.w.at(1.0, 0.0), 9.0, 0.95, 0.35, 420.0, DMG_SLAM * r.vigour),
    };
    let u = unit(u);
    let lim = f.rules.a - radius(f, o);
    let room = to_rope(p, u, lim);
    let slam = if room < 0.8 { 0.5 * slam } else { slam };
    let far = if r.solid {
        if f.balls[o].anc.is_some() { 0.0 } else { 0.5 * far }
    } else {
        far
    };
    let to = geom::add(p, geom::scale(u, far.min(room)));
    f.ev(
        "uk_blow",
        k as i64,
        vec![
            iv(r.caught.code()),
            fv(p[0]),
            fv(p[1]),
            fv(u[0]),
            fv(u[1]),
            fv(f.t + beats * f.rules.beat),
            fv(to[0]),
            fv(to[1]),
            iv(kind.code()),
        ],
    );
    f.damage(k, o, dmg, how, p, 0);
    if far > 0.0 {
        away(f, k, f.t, beats, u, far, high, turn, slam, kind);
    } else if f.brain.ukulele[k].foe.is_some() {
        release(f, k, u, 0.0);
    }
}

/// The wave of this bar, this step.
fn surf(f: &mut Fight, k: usize, hurt: f64) {
    let Some(mut r) = f.brain.ukulele[k].ride else {
        return;
    };
    let (o, t, dt, beat) = (1 - k, f.t, f.rules.dt, f.rules.beat);
    let b = r.w.b(t);
    if !r.empty && lost(f, k) {
        if r.done {
            broken(f, k);
            return;
        }
        // whoever has hold of it now stands where the wave comes down: it comes without its rider
        r.empty = true;
        f.ev("uk_empty", k as i64, vec![]);
        set_down(f, k);
    }
    let caught = f.brain.ukulele[k].foe.is_some() && f.brain.ukulele[k].trip.is_none();
    if caught && gripped(f, o) {
        release(f, k, [0.0, 0.0], 0.0);
        r.caught = Caught::Out;
        r.done = true;
    }
    if !r.empty && hurt >= HEAVY && b > -0.7 && b < r.w.kind.blow() - 0.1 && f.brain.ukulele[k].dry >= DRY {
        wipe(f, k, r);
        return;
    }
    if r.caught == Caught::No {
        // the standing water draws it to its foot
        let ((w, v), (aw, av)) = (r.w.split(f.balls[o].p), r.w.split(r.w.aim));
        let (most, side) = (DRAWN * dt / beat, ALONG * dt / beat);
        nudge(f, k, r.w.at(clamp(aw - w, -most, most), clamp(av - v, -side, side)));
        if b >= -1e-9 {
            meet(f, k, &mut r);
        }
    }
    let has = f.brain.ukulele[k].foe.is_some() && f.brain.ukulele[k].trip.is_none();
    if r.caught == Caught::Full && has && !r.done {
        borne(f, k, &r, b);
    }
    let at = if r.caught == Caught::Foam { 0.3 } else { r.w.kind.blow() };
    if !r.done && r.caught != Caught::No && b + 1e-9 >= at {
        r.done = true;
        if matches!(r.caught, Caught::Full | Caught::Foam) && !gripped(f, o) {
            blow(f, k, &r);
        }
    }
    if r.done && b > r.w.kind.blow() + 0.7 {
        backwash(f, k, dt);
    }
    if !r.empty {
        let at = r.w.rider(t);
        let tag = 10 + f.brain.ukulele[k].sent;
        seat(f, k, tag, at.p, at.z / UP, JOIN, b > -0.6);
    }
    f.brain.ukulele[k].ride = Some(r);
    if b >= r.w.kind.over() && r.done {
        let s = &mut f.brain.ukulele[k];
        s.ride = None;
        s.waves += 1;
        s.dry += 1;
        let next = s.waves.rem_euclid(3);
        let side = side_of(f, k, next);
        f.brain.ukulele[k].side = side;
    }
}

/// Between two waves: on its way to where the next one will lift it.
fn drift(f: &mut Fight, k: usize, dt: f64) {
    if !matches!(&f.brain.ukulele[k], s if s.ride.is_none() && s.wipe.is_none() && !special(s)) {
        return;
    }
    if lost(f, k) || f.balls[k].grabbed {
        if f.brain.ukulele[k].me.is_some() {
            set_down(f, k);
        }
        return;
    }
    backwash(f, k, dt);
    let s = &f.brain.ukulele[k];
    let (kind, side, tag) = (Kind::of(s.waves.rem_euclid(3)), s.side, 10_000 + s.sent);
    let w = plan(f, k, kind, side, f.t + f.rules.beat);
    let at = w.rider(f.t).p;
    seat(f, k, tag, at, FLOAT, 1.3, false);
}

/// Something has broken it off: whoever it held is free.
fn broken(f: &mut Fight, k: usize) {
    let p = f.balls[k].p;
    if f.brain.ukulele[k].foe.is_some() {
        release(f, k, geom::sub(f.balls[1 - k].p, p), 0.0);
    }
    set_down(f, k);
    let s = &mut f.brain.ukulele[k];
    s.ride = None;
    s.trip = None;
    s.does = Does::Own;
    f.ev("uk_off", k as i64, vec![fv(p[0]), fv(p[1])]);
}

/// A heavy hit throws it off its board.
fn wipe(f: &mut Fight, k: usize, r: Ride) {
    let (o, t, beat) = (1 - k, f.t, f.rules.beat);
    let p = f.balls[k].p;
    let u = unit(geom::sub(p, f.balls[o].p));
    if f.brain.ukulele[k].foe.is_some() && f.brain.ukulele[k].trip.is_none() {
        release(f, k, geom::scale(u, -1.0), 0.0);
    }
    // its board comes down on a beat, one and a half to two and a half later
    let zero = f.brain.ukulele[k].zero.unwrap_or(0.0);
    let land = zero + ((t - zero) / beat + 1.5).ceil() * beat;
    let s = &mut f.brain.ukulele[k];
    s.ride = None;
    s.dry = 0;
    s.wipe = Some(Wipe {
        t0: t,
        p,
        u,
        land,
        aim: None,
        done: false,
    });
    let _ = r;
    f.ev(
        "uk_wipe",
        k as i64,
        vec![fv(p[0]), fv(p[1]), fv(land), fv(u[0]), fv(u[1])],
    );
}

/// The wipeout, this step.
fn swim(f: &mut Fight, k: usize) {
    let Some(mut w) = f.brain.ukulele[k].wipe else {
        return;
    };
    let (o, t, beat) = (1 - k, f.t, f.rules.beat);
    if lost(f, k) {
        f.brain.ukulele[k].wipe = None;
        broken(f, k);
        return;
    }
    let lim = f.rules.a - radius(f, k);
    let far = 0.6 * smooth((t - w.t0) / beat);
    let p = inside(geom::add(w.p, geom::scale(w.u, far)), lim);
    let tag = 20_000 + f.brain.ukulele[k].sent;
    seat(f, k, tag, p, 0.0, 0.5, true);
    if w.aim.is_none() && t >= w.land - 0.5 * beat {
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let near = geom::norm(geom::sub(me, foe)) <= LEASHED && free(f, k);
        let (at, who) = if near { (foe, o) } else { (me, k) };
        w.aim = Some((at, who));
        f.ev(
            "uk_drop",
            k as i64,
            vec![fv(at[0]), fv(at[1]), fv(w.land), iv(who as i64)],
        );
    }
    if let Some((at, who)) = w.aim.filter(|_| !w.done && t + 1e-9 >= w.land) {
        w.done = true;
        let hit = who == k || geom::norm(geom::sub(f.balls[o].p, at)) < UNDER;
        f.ev(
            "uk_bonk",
            k as i64,
            vec![fv(at[0]), fv(at[1]), iv(who as i64), iv(i64::from(hit))],
        );
        if who == k {
            f.damage(o, k, DMG_OWN, "board", at, 0);
        } else if hit {
            f.damage(k, o, DMG_BOARD * force(f, k), "board", at, 0);
        }
    }
    f.brain.ukulele[k].wipe = Some(w);
    if t >= w.land + 0.7 * beat {
        f.brain.ukulele[k].wipe = None;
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
    let mode = if s.palm.is_some() {
        4
    } else if s.lava.is_some() {
        5
    } else if s.tube.is_some() {
        6
    } else if s.wipe.is_some() {
        2
    } else if s.me.is_none() {
        3
    } else {
        i64::from(s.ride.is_some())
    };
    let data = vec![
        iv(mode),
        fv(s.me_z),
        iv(s.does as i64),
        fv(s.foe_z),
        fv(s.turn),
        fv(s.spot[0]),
        fv(s.spot[1]),
        iv(s.waves),
    ];
    f.ev("uk_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let hurt = hurt(f, k);
    if f.winner.is_none() {
        if f.balls[k].grabbed && f.balls[k].carried && f.brain.ukulele[k].me.is_some() {
            // nobody catches it in the middle of a ride: arms that close round it then are empty
            hands_off(f, 1 - k);
        }
        begin(f, k);
        palm::step(f, k, hurt);
        lava::step(f, k);
        tube::step(f, k);
        travel(f, k);
        surf(f, k, hurt);
        swim(f, k);
        drift(f, k, dt);
    }
    let guard = FRAIL * f.brain.ukulele[k].night * tube::guard(f, k);
    let b = &mut f.balls[k];
    b.resting = true;
    b.guard = guard;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    if geom::norm(to) > 0.2 {
        f.balls[k].th = dmath::atan2(to[1], to[0]).rem_euclid(dmath::TAU);
    }
    pose(f, k);
}

/// What it wants for this step (`None`: the fighter is not one): it never walks, its board carries it.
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

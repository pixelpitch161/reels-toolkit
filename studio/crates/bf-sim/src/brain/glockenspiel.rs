//! GLOCKENSPIEL, born reworked (Dec 22, 2026; the design is `docs/studio/2026-12-22-glockenspiel-design.md`). One small,
//! pretty tap on steel, and something far too big happens to you. It carries a mallet, a round brass head on a blue and white
//! striped stick, and its reach is the mallet's ([`REACH`]). Its standard attack is **RICOCHET**: steel bars tip up on the
//! floor and it flies off one after another, dead straight and mirror-true, a ting on each on its beat, and into the enemy on
//! the downbeat.
//!
//! It is a hopper ([`Ball::hopper`](crate::ball::Ball)): it stands still between phrases and only slides when knocked; from
//! the moment it is shot off it flies ([`Ball::air`](crate::ball::Ball)) on its own line, so it cannot clash, and the hit is
//! its own test ([`TOUCH`]). A phrase is four beats: the cue on beat 2 of a bar (the bars tip up, it draws back), the tings,
//! and the hit on beat 1 of the next; then it springs back and lands for the next cue. At level 2 a phrase has one ting more,
//! at level 3 two. A knock that lifts its boost over [`KNOCKED`] throws it off its line.
//!
//! The bars are laid by [`plan`], a search over where the ball can bounce: every leg is as long as a leg should be, no leg but
//! the last touches the enemy, every bar fits inside the ropes and off the others. The last bar turns after the enemy until
//! [`SWIVEL`] beats before its ting, so the last leg starts toward where they will be; the enemy sees the line then
//! ([`tells`](super::tells)) and may step out of it. The phrases take turns ([`Kind`]): from the front, from behind after it
//! sailed past them (the false DODGE), a rally off two bars when they stand close, and every bar still lying used once more.
//!
//! It has dice of its own, so that no two fights go alike: where the spots tried lie, and how hard a hit is ([`SWING`]).
//!
//! Nobody may keep it from playing for long. An enemy that leans on it, with no way past them, is tapped away ([`shove`]); after
//! [`GRIT`] beats without a hit it digs in, and knocks hardly move it until the next phrase is over ([`FIRM`]); a special takes
//! hold of a BASSOON in the moment it hops ([`hops`]); and one that is due but cannot start holds up one beat, no more.
//!
//! A bar that was struck rings for [`RING`] beats: an enemy that touches it plays it, is stung, and the note dies. Then it lies
//! dead until [`LIE`] beats after its ting, and sinks.
//!
//! Its specials are MAGIC BELLS ([`bells`]), JOUST ([`joust`]) and RING THE BELL ([`tower`]). They go one at a time, the
//! ricochet rests while one runs, and one that is due while the enemy cannot be taken hold of waits ([`taken`]).
//!
//! Events (ring frame x, z; times in seconds): `gr_plan` (phrase, kind (0 front, 1 false dodge, 2 rally, 3 every bar), when the
//! cue is, when the last hit is, where it should land x, z, how many tings, then for each: the bar's number, where the ball
//! bounces x, z, the way from the ball into the bar x, z, the bar's length, when; a number used before is a lying bar that tips
//! up again); `gr_swivel` (bar, its new way x, z); `gr_fly` (from x, z, to x, z, when it leaves, when it arrives, to what: 0 a
//! bar, 1 the enemy, 2 rest); `gr_ting` (bar, x, z, which of the phrase, how many in all, the way out x, z); `gr_dodge` (the
//! enemy's x, z: it sails past them); `gr_hit` (where x, z, the way x, z, 1 for the phrase's last hit or 0 for a rally's tap,
//! the kind, hits so far); `gr_miss` (x, z); `gr_touch` (bar, x, z of the enemy); `gr_lay` (bar, where a ball would bounce x, z,
//! its way x, z, its length: a bar that lands ringing); `gr_again` (bar, x, z, its way x, z, its length, when it strikes it,
//! when the hit is due: it flew past them and one more bar sends it back); `gr_drop` (bar: not needed, it falls flat);
//! `gr_sink` (bar: it has lain long enough, or makes room); `gr_break` (0 knocked off, 1 for a special). Hits: `ricochet`,
//! `tap`, `bar`.

use bf_core::dmath;
use bf_core::event::Value;

use super::tells::{self, Shape};
use super::{clamp, lead, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod bells;
pub mod joust;
pub mod tower;

#[cfg(test)]
mod tests;

/// The fighter.
pub const NAME: &str = "GLOCKENSPIEL";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame).
pub const U: V2 = [S2, -S2];
/// Toward the camera, on the floor.
pub const D: V2 = [S2, S2];

/// Beats from a phrase's cue to its shot, and to its hit.
pub const SHOT: f64 = 0.5;
pub const HIT: f64 = 3.0;
/// Beats the ball stays on a bar it struck before it leaves (a leg of half a beat: half of it).
pub const DWELL: f64 = 0.24;
/// Beats after a hit that it has sprung back and stands again.
pub const BACK: f64 = 0.8;
/// Beats a struck bar rings (and stings), and beats after its ting that it sinks.
pub const RING: f64 = 4.0;
pub const LIE: f64 = 8.5;
/// The most bars that lie at once.
pub const BARS: usize = 4;
/// The bars' lengths, first ting to last, and their depth.
pub const LENGTHS: [f64; 4] = [2.5, 2.3, 2.1, 1.95];
pub const DEEP: f64 = 0.7;
/// Two bars nearer to each other than this, middle line to middle line, look as if one lay on the other.
const APART: f64 = 0.95;
/// And nearer than this one does lie on the other.
const LYING: f64 = 0.6;
/// From the ball's centre at its bounce to the bar's middle.
pub const OFF: f64 = 1.0;
/// Centre to centre: the distance at which its mallet's head, swung round, strikes the enemy, and the one at which the balls
/// themselves touch.
pub const REACH: f64 = 1.52;
pub const TOUCH: f64 = 1.26;
/// How far it draws back at the cue, and springs back after a hit.
pub const DRAW: f64 = 0.4;
const SPRING: f64 = 1.3;
/// Beats before its ting that the last bar stops turning after the enemy, and how much of the enemy's way it aims ahead.
const SWIVEL: f64 = 0.3;
const LEAD: f64 = 0.85;
/// The enemy this near at the cue (centre to centre): a rally.
const NEAR: f64 = 2.05;
/// Beats after the time of the hit that it flies on before it knows it flew past them, and after which it strikes the bar that
/// sends it back.
const LATE: f64 = 0.15;
/// Seconds of warning the enemy needs to get out of its way (`blocks::REACTION` and the step itself).
const SEEN: f64 = 0.36;
const AGAIN: f64 = 0.5;

/// Balance: every number of its damage, times this.
pub(crate) const TUNE: f64 = 1.2;
/// Every hit on it counts this many times (through the ball's `guard`).
pub(crate) const FRAIL: f64 = 2.25;
/// Damage: a phrase's hit from the front, from behind, off every bar; a rally's tap; the ball in the enemy's way; a sting.
const DMG_FRONT: f64 = 7.5 * TUNE;
const DMG_BACK: f64 = 10.0 * TUNE;
const DMG_EVERY: f64 = 11.0 * TUNE;
const DMG_RALLY: f64 = 6.5 * TUNE;
const DMG_TAP: f64 = 3.4 * TUNE;
const DMG_EARLY: f64 = 3.8 * TUNE;
const DMG_BAR: f64 = 1.2 * TUNE;
/// The knocks: a phrase's hit (a heavy one: the pacing makes it a flight), off every bar, a tap.
const KNOCK_HIT: f64 = 1.0;
const KNOCK_EVERY: f64 = 1.4;
const KNOCK_TAP: f64 = 0.3;
/// Seconds the enemy stands still in a hit (the picture's freeze).
const STOP: f64 = 0.07;
/// A boost above this throws it off its line; it starts a phrase only below [`STEADY`].
pub const KNOCKED: f64 = 1.6;
const STEADY: f64 = 0.6;
/// Hit so often that it got no phrase to its end for this many beats, it digs in: the next one starts whatever hits it, and
/// only this much of a knock reaches it until that phrase is over.
const GRIT: f64 = 6.0;
const FIRM: f64 = 0.15;
/// Beats a special may wait for its moment.
const WAIT: f64 = 8.0;
/// Beats from the end of one special to the start of the next at the earliest, and from a phrase's last hit to a special.
const BREATH: f64 = 4.0;
const AFTER_HIT: f64 = 0.5;
/// Beats after a JOUST before it cues a phrase: the horses ride off first.
const RIDE_OFF: f64 = 2.0;
/// After this many phrases without one off every bar, it wants one.
const EVERY: usize = 3;
/// How much a phrase's hit differs from one time to the next (this much more or less).
const SWING: f64 = 0.15;
/// Seconds of daze given each step to an enemy a special carries (so it ends just after it is let go).
const DAZE: f64 = 0.05;

/// The ways a phrase comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Off the bars and into the enemy.
    Front = 0,
    /// Past the enemy (the false DODGE), off a bar behind it, into its back.
    Dodge = 1,
    /// Close: bar, enemy, bar, enemy.
    Rally = 2,
    /// Off every bar that still lies there.
    Every = 3,
}

/// A steel bar on the floor.
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    /// Its number in the fight.
    pub no: i64,
    /// Where the ball's centre is when it bounces off it, and the way from there into the bar.
    pub at: V2,
    pub m: V2,
    /// Its length.
    pub len: f64,
    /// When it was last struck (`None`: not yet).
    pub struck: Option<f64>,
    /// The enemy played it: its note is dead.
    pub dead: bool,
}

impl Bar {
    /// The middle of the bar.
    pub fn middle(&self) -> V2 {
        geom::add(self.at, geom::scale(self.m, OFF))
    }
}

/// One ting to come: which bar (index into the phrase's own list) and when.
#[derive(Clone, Copy, Debug)]
struct Ting {
    bar: i64,
    t: f64,
}

/// A phrase under way.
#[derive(Clone, Debug)]
pub struct Phrase {
    kind: Kind,
    /// It has two beats, not three.
    short: bool,
    /// When it was cued, when it is shot off, when its last hit is due.
    t0: f64,
    t_shot: f64,
    t_hit: f64,
    /// The tings, in order, and how many have rung.
    tings: Vec<Ting>,
    rung: usize,
    /// A rally's taps: when each is due (after the ting of the same number); how many landed or passed.
    taps: Vec<f64>,
    tapped: usize,
    /// The leg it flies: from, to, leaves, arrives; `None` while it draws back.
    leg: Option<Leg>,
    /// The cue: the way of the first leg, and how far it has drawn back.
    way: V2,
    drawn: f64,
    /// The false DODGE has been called; the last bar has been turned.
    dodged: bool,
    turned: bool,
    /// The times it came back off a bar after it flew past them ([`rebound`]).
    again: usize,
}

/// What a leg flies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum To {
    Bar,
    Foe,
    Rest,
}

/// A straight flight.
#[derive(Clone, Copy, Debug)]
struct Leg {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
    what: To,
}

/// The specials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Bells,
    Joust,
    Tower,
}

/// What a GLOCKENSPIEL remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    phrase: Option<Phrase>,
    /// The bars on the floor.
    pub bars: Vec<Bar>,
    /// Bars laid, phrases played, hits landed so far.
    laid: i64,
    phrases: usize,
    hits: i64,
    /// Which side the last phrase came from (1.0 or -1.0), so the next comes from the other.
    side: f64,
    /// The next phrase uses every bar (after the tower fell apart).
    every_next: bool,
    /// How the last phrase came, and the one before it; how many phrases ago it last came off every bar.
    last: [Option<Kind>; 2],
    since_every: usize,
    /// How many tings the last phrase had.
    tings: usize,
    /// When its last hit of a phrase landed, when its last special was over, and until when it cues nothing.
    t_hit: Option<f64>,
    t_done: Option<f64>,
    calm: f64,
    /// When it last got a phrase or a special to its end; whether it has dug in ([`GRIT`]); its boost a step ago.
    free: f64,
    firm: bool,
    /// It kept the last beat free for a special that was due.
    hoped: bool,
    boost: f64,
    /// Where a special has put the enemy this step ([`keep`]).
    put: Option<V2>,
    /// The specials under way, and one that waits, since when.
    bells: Option<bells::Bells>,
    joust: Option<joust::Joust>,
    tower: Option<tower::Tower>,
    wait: Option<(u8, f64)>,
}

pub(crate) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(crate) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a GLOCKENSPIEL.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// The point `u` across the screen and `d` toward the camera, on the ring's floor.
pub fn ud(u: f64, d: f64) -> V2 {
    geom::add(geom::scale(U, u), geom::scale(D, d))
}

/// `p` held inside the square of half-size `lim`.
pub(crate) fn inside(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// A smooth step from 0 to 1.
pub(crate) fn ease(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// From `a` to `b`, `u` of the way.
pub(crate) fn mix(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

/// How far `p` is from the piece of line from `a` to `b`.
fn off_line(p: V2, a: V2, b: V2) -> f64 {
    let ab = geom::sub(b, a);
    let n = geom::dot(ab, ab);
    let u = if n > 1e-9 {
        clamp(geom::dot(geom::sub(p, a), ab) / n, 0.0, 1.0)
    } else {
        0.0
    };
    geom::norm(geom::sub(p, mix(a, b, u)))
}

/// The bar that turns a ball coming along `a` to go out along `b` (unit vectors): the way from the ball into it.
fn mirror(a: V2, b: V2) -> V2 {
    let m = geom::sub(a, b);
    if geom::norm(m) > 1e-6 { unit(m) } else { a }
}

/// The first step of a fight: it is a hopper.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.glock[k].ready {
        return;
    }
    f.balls[k].hopper = true;
    let t = f.t;
    let s = &mut f.brain.glock[k];
    s.ready = true;
    s.free = t;
    s.side = 1.0;
}

/// Whether something else has hold of fighter `k` (swallowed, grabbed, pinned, in pieces, rewinding): it cannot fly.
fn held(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Whether something besides a hold drives fighter `o` now: grabbed or pinned, in a hop, a step, a strut, a dive or a flight
/// of its own, anchored, smashed or rewinding.
fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || (b.air && !hops(f, o))
        || b.walking
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether fighter `o` leaves the floor in a BASSOON's hop this very moment. It hops on every beat, so a special could never take
/// hold of it otherwise: it is taken before it has gone anywhere.
fn hops(f: &Fight, o: usize) -> bool {
    f.tiptoe.hop[o].is_some_and(|h| h.kind < 2 && h.t0 + 1e-6 >= f.t)
}

/// Whether nothing can hit fighter `o` where it is: rewinding, sunk in a shadow, smashed flat, in a swan's flight or a dive.
fn gone(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    rewinding(f, o) || b.shadow > 0.0 || b.smashed > 0.0 || b.swan.is_some() || b.dive.is_some()
}

/// Whether a special of fighter `k` is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.glock[k];
    s.bells.is_some() || s.joust.is_some() || s.tower.is_some()
}

/// Whether fighter `k` is in the middle of a phrase whose last hit is still to come.
fn playing(f: &Fight, k: usize) -> bool {
    f.brain.glock[k]
        .phrase
        .as_ref()
        .is_some_and(|p| p.leg.is_none_or(|l| l.what != To::Rest))
}

/// Whether the enemy `o` is in the middle of a move of its own that takes its body along or stands on where it is: a stroke, a
/// charge, a swing, a special, or about to change places. Taken hold of now, it would be in two places.
pub(super) fn moving(f: &Fight, o: usize) -> bool {
    let b = &f.brain;
    f.wrecking.wreck[o].is_some()
        || b.violin[o].stroke.is_some()
        || b.violin_sp[o].going()
        || b.horn[o].sp.busy()
        || b.euph[o].switching()
        || super::soprillo::busy(&b.soprillo[o])
        || super::subsax::busy(&b.subsax[o])
        || super::tuba::busy(f, o)
        || super::recorder::busy(f, o)
        || super::contralto::special(&b.contralto[o])
        || super::cimbasso::busy(f, o)
        || super::bflute::busy(f, o)
        || super::btrombone::busy(f, o)
        || super::flugel::busy(f, o)
        || super::alto_clarinet::special(f, o)
        || super::sarrus::busy(&b.sarrus[o])
        || super::cello::busy(f, o)
        || super::bclar::busy(f, o)
        || super::trombone::busy(f, o)
        || super::piano::special(f, o)
        || super::accordion::busy(f, o)
        || super::electric::busy(f, o)
        || super::trumpet::busy(f, o)
        || super::marimba::busy(f, o)
}

/// Whether fighter `k` is a GLOCKENSPIEL in the middle of a special, with its enemy in hand: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && special(f, k)
}

/// Whether nothing can hurt fighter `k` now: everything holds its breath under the bell of RING THE BELL ([`tower::hushed`]).
pub fn hushed(f: &Fight, k: usize) -> bool {
    on(f, k) && tower::hushed(f, k)
}

/// The end of a step, before the abilities: whatever else has moved the enemy a special carries, it is where the special put it.
pub fn keep(f: &mut Fight) {
    for k in 0..2 {
        if holds(f, k)
            && f.balls[1 - k].held
            && let Some(p) = f.brain.glock[k].put
        {
            f.balls[1 - k].p = p;
        }
    }
}

/// Whether a special of fighter `k` is due (it starts as soon as [`may`] lets it).
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    (!b.low_done && b.hp < f.rules.low_hp) || b.ready.iter().flatten().any(|&r| f.t >= r - 1e-6)
}

/// Whether fighter `k` may start a special now: none is under way or only just over, it has its feet, and nothing else has hold
/// of the enemy (all three take the enemy along).
fn may(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    let since = |t0: Option<f64>, beats: f64| t0.is_none_or(|t0| f.t + 1e-6 >= t0 + beats * f.rules.beat);
    let s = &f.brain.glock[k];
    f.winner.is_none()
        && since(s.t_done, BREATH)
        && since(s.t_hit, AFTER_HIT)
        && !special(f, k)
        && !held(f, k)
        && !stunned(f, k)
        && f.balls[k].boost < KNOCKED
        && !playing(f, k)
        && !f.balls[o].held
        && !driven(f, o)
        && !moving(f, o)
}

fn special_of(kind: &AbilityKind) -> Option<Special> {
    match kind {
        AbilityKind::MagicBells => Some(Special::Bells),
        AbilityKind::Joust => Some(Special::Joust),
        AbilityKind::RingTheBell => Some(Special::Tower),
        _ => None,
    }
}

/// Whether its special `ab` cannot start now, so that it waits for a later beat (announced only when it starts).
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    on(f, k) && special_of(&ab.kind).is_some() && !may(f, k)
}

/// `fire`'s branch for the GLOCKENSPIEL: starts its special, or lets it wait up to [`WAIT`] beats; says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(which) = special_of(&ab.kind) else {
        return false;
    };
    if may(f, k) {
        start(f, k, which);
    } else {
        f.brain.glock[k].wait = Some((which as u8, f.t));
    }
    true
}

fn start(f: &mut Fight, k: usize, which: Special) {
    ready(f, k);
    f.brain.glock[k].wait = None;
    break_off(f, k, 1);
    if hops(f, 1 - k) {
        f.tiptoe.hop[1 - k] = None;
        f.balls[1 - k].air = false;
    }
    match which {
        Special::Bells => bells::start(f, k),
        Special::Joust => joust::start(f, k),
        Special::Tower => tower::start(f, k),
    }
}

/// Takes hold of the enemy for this step: it stands at `p`, dazed, and starts nothing of its own.
pub(crate) fn carry(f: &mut Fight, o: usize, p: V2) {
    f.brain.glock[1 - o].put = Some(p);
    let b = &mut f.balls[o];
    b.held = true;
    b.p = p;
    b.v = geom::scale(U, 1e-3);
    b.boost = 0.0;
    b.stun = b.stun.max(DAZE);
}

/// Lets the enemy go: the fight moves it again, at the shared speed along `way`.
pub(crate) fn release(f: &mut Fight, o: usize, way: V2) {
    let v = f.rules.v;
    let lim = f.rules.a - radius(f, o);
    f.brain.glock[1 - o].put = None;
    let b = &mut f.balls[o];
    b.held = false;
    b.boost = 0.0;
    b.p = inside(b.p, lim);
    let n = geom::norm(way);
    b.v = if n > 1e-9 {
        geom::scale(way, v / n)
    } else {
        geom::scale(U, v)
    };
}

/// A hit of a special on the enemy in its hand: a shield is no help from the inside.
pub(crate) fn land(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2) -> bool {
    let o = 1 - k;
    let shield = std::mem::replace(&mut f.balls[o].shield, 0.0);
    let hurt = f.damage(k, o, dmg, how, at, 0);
    f.balls[o].shield = shield;
    hurt
}

/// Its own ball for this step of a special: at `p`, off the engine's hands.
pub(crate) fn place(f: &mut Fight, k: usize, p: V2) {
    let b = &mut f.balls[k];
    b.air = true;
    b.p = p;
    b.v = geom::scale(U, 1e-3);
    b.boost = 0.0;
}

/// Its own ball back on the floor, standing.
pub(crate) fn stand(f: &mut Fight, k: usize) {
    let lim = f.rules.a - radius(f, k);
    let b = &mut f.balls[k];
    b.air = false;
    b.p = inside(b.p, lim);
    b.v = geom::scale(U, 1e-3);
}

/// Whether a special must stop: the fight is over, or something took hold of one of them.
pub(crate) fn torn(f: &Fight, k: usize) -> bool {
    f.winner.is_some() || held(f, k) || driven(f, 1 - k)
}

/// A bar lands on the floor and rings (the tower falling apart): where a ball would bounce off it, its way, its length.
pub(crate) fn lay(f: &mut Fight, k: usize, at: V2, m: V2, len: f64) {
    let t = f.t;
    let s = &mut f.brain.glock[k];
    let no = s.laid;
    s.laid += 1;
    s.bars.push(Bar {
        no,
        at,
        m,
        len,
        struck: Some(t),
        dead: false,
    });
    s.every_next = true;
    f.ev(
        "gr_lay",
        k as i64,
        vec![iv(no), fv(at[0]), fv(at[1]), fv(m[0]), fv(m[1]), fv(len)],
    );
}

/// Its phrase ends before its time: 0 knocked off its line, 1 for a special.
fn break_off(f: &mut Fight, k: usize, why: i64) {
    if f.brain.glock[k].phrase.take().is_some() {
        // the bars it had not struck yet fall flat and dead
        for b in &mut f.brain.glock[k].bars {
            if b.struck.is_none() {
                b.struck = Some(f.t);
                b.dead = true;
            }
        }
        f.ev("gr_break", k as i64, vec![iv(why)]);
    }
    if f.balls[k].air {
        stand(f, k);
    }
}

/// How far apart two bars' middle lines lie (0 where they cross): `c` a middle, `e` from there to an end.
fn apart(c0: V2, e0: V2, c1: V2, e1: V2) -> f64 {
    let cross = |a: V2, b: V2| a[0] * b[1] - a[1] * b[0];
    let gap = geom::sub(c1, c0);
    let turn = cross(e0, e1);
    if turn.abs() > 1e-9 {
        let (u, v) = (cross(gap, e1) / turn, cross(gap, e0) / turn);
        if u.abs() <= 1.0 && v.abs() <= 1.0 {
            return 0.0;
        }
    }
    let to = |p: V2, c: V2, e: V2| {
        let u = clamp(geom::dot(geom::sub(p, c), e) / geom::dot(e, e), -1.0, 1.0);
        geom::norm(geom::sub(p, geom::add(c, geom::scale(e, u))))
    };
    to(geom::sub(c1, e1), c0, e0)
        .min(to(geom::add(c1, e1), c0, e0))
        .min(to(geom::sub(c0, e0), c1, e1))
        .min(to(geom::add(c0, e0), c1, e1))
}

/// What it costs a plan to lay a bar right across another.
const CROSSED: f64 = 1.6;

/// One plan of bounces: the spots, best first leg to last.
#[derive(Clone, Copy, Debug)]
struct Path {
    at: [V2; 4],
    m: [V2; 4],
    n: usize,
    cost: f64,
}

/// What a plan must fit.
struct Fit<'a> {
    /// The ball, the enemy (where it will be), and the ring's half-size.
    me: V2,
    foe: V2,
    /// Where the enemy will be while each leg is flown (the last is `foe`'s).
    foes: [V2; 5],
    a: f64,
    /// Bars lying there already.
    bars: &'a [Bar],
    kind: Kind,
    /// Any way will do: legs may brush past the enemy, bars may lie close and turn it sharply.
    loose: bool,
    /// The side it should come from this time.
    side: f64,
    /// It shifts the grid of spots tried (each part -0.5 to 0.5 of a step), so the bars do not always lie in the same places.
    shift: V2,
}

impl Fit<'_> {
    /// What a bar at `b` with the way `m` costs (`None`: it does not fit): inside the ropes, off the enemy and off the
    /// other bars; one on the ball's far side from the camera shows best.
    fn bar(&self, b: V2, m: V2, len: f64, before: &[(V2, V2)]) -> Option<f64> {
        let c = geom::add(b, geom::scale(m, OFF));
        let e = geom::scale(perp(m), len / 2.0);
        let lim = self.a - 0.12;
        if [geom::add(c, e), geom::sub(c, e)]
            .iter()
            .any(|p| p[0].abs() > lim || p[1].abs() > lim)
        {
            return None;
        }
        let foe = self.foes[before.len()];
        if geom::norm(geom::sub(c, foe)) < if self.loose { 1.0 } else { 1.45 } {
            return None;
        }
        let lying = self.bars.iter().map(|q| (q.middle(), q.m, q.len));
        let olds = (before.iter().enumerate()).map(|(i, (b, m))| (geom::add(*b, geom::scale(*m, OFF)), *m, LENGTHS[i]));
        let (mut near, mut over) = (f64::INFINITY, 0.0);
        for (q, m1, len1) in lying.chain(olds) {
            near = near.min(geom::norm(geom::sub(q, c)));
            let e1 = geom::scale(perp(m1), len1 / 2.0);
            over += (1.0 - apart(c, e, q, e1) / APART).max(0.0);
        }
        if near < if self.loose { 0.45 } else { 0.75 } {
            return None;
        }
        let toward = geom::dot(m, D).max(0.0);
        Some(0.35 * toward + 0.8 * (1.5 - near).max(0.0) + CROSSED * over)
    }

    /// What turning from the way `a` to the way `b` on a bar costs (`None`: too flat to be a bounce, or straight back).
    fn turn(&self, a: V2, b: V2) -> Option<f64> {
        let c = geom::dot(a, b);
        let most = if self.loose { 0.85 } else { 0.62 };
        (-most - 0.12..=most).contains(&c).then_some(0.25 * (c + 0.2).abs())
    }

    /// How near the enemy a leg from `from` along `way` may pass: a ball's width and a bit; one that starts beside the enemy
    /// only has to lead away.
    fn clear(&self, leg: usize, from: V2, way: V2) -> f64 {
        let gap = geom::sub(self.foes[leg], from);
        let d = geom::norm(gap);
        let want: f64 = if self.loose { 0.9 } else { 1.38 };
        if geom::dot(gap, way) <= 0.35 * d {
            want.min(0.9 * d)
        } else {
            want
        }
    }
}

/// Lays `n` bounces from the ball to the enemy: a beam search over spots on the floor, leg by leg.
fn plan(fit: &Fit<'_>, n: usize, legs: &[f64]) -> Option<Path> {
    const WIDE: usize = 18;
    const GRID: i32 = 9;
    let lim = 2.15_f64.min(fit.a - 0.85);
    let step = 2.0 * lim / f64::from(GRID - 1);
    let sight = unit(geom::sub(fit.foe, fit.me));
    let spots: Vec<V2> = (0..GRID * GRID)
        .map(|i| {
            inside(
                [
                    -lim + step * (f64::from(i % GRID) + 0.8 * fit.shift[0]),
                    -lim + step * (f64::from(i / GRID) + 0.8 * fit.shift[1]),
                ],
                lim,
            )
        })
        .filter(|p| geom::norm(geom::sub(*p, fit.foe)) > if fit.loose { 1.25 } else { 1.5 })
        .collect();
    let mut beam = vec![Path {
        at: [[0.0; 2]; 4],
        m: [[0.0; 2]; 4],
        n: 0,
        cost: 0.0,
    }];
    for i in 0..n {
        let mut next: Vec<Path> = Vec::new();
        for p in &beam {
            let from = if i == 0 { fit.me } else { p.at[i - 1] };
            for &b in &spots {
                let leg = geom::sub(b, from);
                let len = geom::norm(leg);
                if !(0.95..=3.1).contains(&len) {
                    continue;
                }
                let way = geom::div(leg, len);
                if off_line(fit.foes[i], from, b) < fit.clear(i, from, way) {
                    continue;
                }
                let mut cost = p.cost + 0.5 * (len - legs[i]).abs();
                let mut q = *p;
                if i > 0 {
                    let before = if i == 1 { fit.me } else { p.at[i - 2] };
                    let came = unit(geom::sub(from, before));
                    let Some(c) = fit.turn(came, way) else {
                        continue;
                    };
                    let m = mirror(came, way);
                    let olds: [(V2, V2); 4] = std::array::from_fn(|j| (p.at[j], p.m[j]));
                    let Some(c1) = fit.bar(from, m, LENGTHS[i - 1], &olds[..i - 1]) else {
                        continue;
                    };
                    q.m[i - 1] = m;
                    cost += c + c1;
                } else {
                    // the first leg does not lead straight at the enemy
                    let c = geom::dot(way, sight);
                    if c > 0.93 {
                        continue;
                    }
                    // close to them it backs off first, so they do not step into its line
                    let near = clamp((2.6 - geom::norm(geom::sub(fit.foes[0], fit.me))) / 0.8, 0.0, 1.0);
                    cost += 1.4 * near * (c + 0.15).max(0.0);
                    let hand = sight[0] * way[1] - sight[1] * way[0];
                    cost += if hand * fit.side >= 0.0 { 0.0 } else { 0.5 };
                }
                q.at[i] = b;
                q.n = i + 1;
                q.cost = cost;
                next.push(q);
            }
        }
        next.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        if i + 1 < n {
            next.truncate(WIDE);
        }
        beam = next;
    }
    // the last leg, into the enemy
    let mut best: Option<Path> = None;
    for p in &beam {
        let i = n - 1;
        let from = p.at[i];
        let before = if i == 0 { fit.me } else { p.at[i - 1] };
        let leg = geom::sub(fit.foe, from);
        let len = geom::norm(leg);
        if !(if fit.loose { 1.4 } else { 1.75 }..=if fit.loose { 4.3 } else { 3.6 }).contains(&len) {
            continue;
        }
        let way = geom::div(leg, len);
        let came = unit(geom::sub(from, before));
        let Some(c) = fit.turn(came, way) else {
            continue;
        };
        let m = mirror(came, way);
        let olds: [(V2, V2); 4] = std::array::from_fn(|j| (p.at[j], p.m[j]));
        let Some(c1) = fit.bar(from, m, LENGTHS[i], &olds[..i]) else {
            continue;
        };
        let face = geom::dot(way, sight);
        let mut cost = p.cost + c + c1 + 0.5 * (len - legs[n]).abs();
        match fit.kind {
            Kind::Dodge => {
                // into its back, past it on the leg before
                if face > if fit.loose { 0.0 } else { -0.3 } {
                    continue;
                }
                let pass = off_line(fit.foes[i], before, from);
                if pass > if fit.loose { 2.4 } else { 2.0 } {
                    continue;
                }
                cost += 1.5 * (pass - 1.45).abs();
            }
            _ => {
                if face > 0.9 && !fit.loose {
                    continue;
                }
                cost += if face < -0.3 { 0.6 } else { 0.0 };
            }
        }
        if best.as_ref().is_none_or(|b| cost < b.cost) {
            let mut q = *p;
            q.m[i] = m;
            q.cost = cost;
            best = Some(q);
        }
    }
    best
}

/// Off `n` of the bars that still lie there (all of them, or three of four): the order that makes the best way, and the bars'
/// new ways.
fn round(fit: &Fit<'_>, bars: &[Bar], n: usize) -> Option<(Vec<usize>, Path)> {
    let mut best: Option<(Vec<usize>, Path)> = None;
    let mut order: Vec<usize> = Vec::new();
    fn go(
        fit: &Fit<'_>,
        bars: &[Bar],
        n: usize,
        order: &mut Vec<usize>,
        p: Path,
        best: &mut Option<(Vec<usize>, Path)>,
    ) {
        let i = order.len();
        let from = if i == 0 { fit.me } else { p.at[i - 1] };
        let came = if i == 0 {
            [0.0, 0.0]
        } else {
            unit(geom::sub(from, if i == 1 { fit.me } else { p.at[i - 2] }))
        };
        let turned = |to: V2| -> Option<(f64, V2)> {
            let leg = geom::sub(to, from);
            let len = geom::norm(leg);
            if len < 0.8 {
                return None;
            }
            let way = geom::div(leg, len);
            if i == 0 {
                return Some((0.3 * len, came));
            }
            let c = geom::dot(came, way);
            let flat = if fit.loose { 0.85 } else { 0.72 };
            if !(-0.97..=flat).contains(&c) {
                return None;
            }
            Some((0.3 * len + 0.3 * (c + 0.2).abs(), mirror(came, way)))
        };
        if i == n {
            let len = geom::norm(geom::sub(fit.foe, from));
            if !(if fit.loose { 1.35 } else { 1.6 }..=if fit.loose { 4.3 } else { 3.8 }).contains(&len) {
                return;
            }
            if let Some((c, m)) = turned(fit.foe) {
                let mut q = p;
                q.m[i - 1] = m;
                q.cost += c;
                if best.as_ref().is_none_or(|(_, b)| q.cost < b.cost) {
                    *best = Some((order.clone(), q));
                }
            }
            return;
        }
        let near = if fit.loose { 1.0 } else { 1.3 };
        for (j, bar) in bars.iter().enumerate() {
            if order.contains(&j) || off_line(fit.foes[i], from, bar.at) < near {
                continue;
            }
            let Some((c, m)) = turned(bar.at) else {
                continue;
            };
            let mut q = p;
            if i > 0 {
                q.m[i - 1] = m;
            }
            q.at[i] = bar.at;
            q.n = i + 1;
            q.cost += c;
            order.push(j);
            go(fit, bars, n, order, q, best);
            order.pop();
        }
    }
    let empty = Path {
        at: [[0.0; 2]; 4],
        m: [[0.0; 2]; 4],
        n: 0,
        cost: 0.0,
    };
    go(fit, bars, n, &mut order, empty, &mut best);
    best
}

/// Beats after the cue that a phrase of `n` tings rings them: the last ones half a beat apart, the hit on [`HIT`]; a `short`
/// one's a beat earlier.
fn beats(n: usize, short: bool) -> &'static [f64] {
    match (n, short) {
        (1, false) => &[1.5],
        (2, false) => &[1.0, 2.0],
        (3, false) => &[1.0, 2.0, 2.5],
        (_, false) => &[1.0, 1.5, 2.0, 2.5],
        (1, true) => &[1.0],
        (_, true) => &[1.0, 1.5],
    }
}

/// A leg's best length for the beats it has.
fn best_len(beats: f64) -> f64 {
    if beats > 0.75 { 2.1 } else { 1.6 }
}

/// The fighter's beat: standing, with its feet under it and no phrase under way, it cues the next one: on beat 2 of a bar, or
/// a short one on beat 3, so the hit falls on the downbeat.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    if let Some((which, since)) = f.brain.glock[k].wait {
        if f.t > since + WAIT * f.rules.beat || f.winner.is_some() {
            f.brain.glock[k].wait = None;
        } else if may(f, k) {
            let which = [Special::Bells, Special::Joust, Special::Tower][usize::from(which)];
            start(f, k, which);
            return;
        } else if !playing(f, k) && f.t < since + 4.0 * f.rules.beat {
            // it waits for its moment, and starts nothing else a while
            return;
        }
    }
    // the special that is due starts on this beat; if it could not after all on the last one, it holds nothing up
    let soon = f.rules.edition() >= 2 && due(f, k) && may(f, k);
    if soon && !f.brain.glock[k].hoped {
        f.brain.glock[k].hoped = true;
        return;
    }
    f.brain.glock[k].hoped = false;
    let at = kb.rem_euclid(4);
    if held(f, k)
        || f.t < f.brain.glock[k].calm
        || f.winner.is_some()
        || special(f, k)
        || f.brain.glock[k].phrase.is_some()
        || !(at == 1 || at == 2)
    {
        return;
    }
    let firm = f.t > f.brain.glock[k].free + GRIT * f.rules.beat;
    if (firm || f.balls[k].boost <= STEADY) && (cue(f, k, at == 2, None) || shove(f, k)) && firm {
        f.brain.glock[k].firm = true;
        f.balls[k].boost = 0.0;
    }
}

/// They lean on it, so close that no way leads past them: the mallet taps them there and then, and it bounces off them, onto a
/// bar behind it and back into them. Says whether they stand near enough for that.
fn shove(f: &mut Fight, k: usize) -> bool {
    let o = 1 - k;
    let gap = geom::sub(f.balls[o].p, f.balls[k].p);
    if geom::norm(gap) > REACH + 0.06 || f.balls[o].held || gone(f, o) {
        return false;
    }
    let (t, way) = (f.t, unit(gap));
    f.brain.glock[k].phrase = Some(Phrase {
        kind: Kind::Front,
        short: true,
        t0: t,
        t_shot: t,
        t_hit: t + f.rules.beat,
        tings: Vec::new(),
        rung: 0,
        taps: Vec::new(),
        tapped: 0,
        leg: None,
        way,
        drawn: 0.0,
        dodged: false,
        turned: false,
        again: 0,
    });
    strike(f, k, way, true, true);
    true
}

/// Cues a phrase: the bars are chosen and tip up, and it starts to draw back. A `short` one has two beats, not three.
///
/// `since`: the cue was then, and it is about to be shot off now, but they stepped into its way: it lays its bars anew, for the
/// same beats. Says whether it found a way.
fn cue(f: &mut Fight, k: usize, short: bool, since: Option<f64>) -> bool {
    let o = 1 - k;
    let beat = f.rules.beat;
    let t = since.unwrap_or(f.t);
    let gone = f.t - t;
    let me = f.balls[k].p;
    let hit = if short { HIT - 1.0 } else { HIT };
    // where they will be
    let ahead = lead(f, me, o, 0.6 * (hit * beat - gone));
    let foe = inside(
        geom::add(f.balls[o].p, geom::scale(ahead, 0.7)),
        f.rules.a - radius(f, o) - 0.05,
    );
    let gap = geom::norm(geom::sub(f.balls[o].p, me));
    let shift = [f.rng.uniform(-0.5, 0.5), f.rng.uniform(-0.5, 0.5)];
    let s = &f.brain.glock[k];
    let (level, side) = (f.balls[k].level, s.side);
    let count = s.phrases - usize::from(since.is_some());
    let lying: Vec<Bar> = s.bars.iter().copied().filter(|b| b.struck.is_some()).collect();
    let fit = Fit {
        me,
        foe,
        foes: [foe; 5],
        a: f.rules.a,
        bars: &lying,
        kind: Kind::Front,
        loose: false,
        side,
        shift,
    };
    let extra = (level - 1).clamp(0, 2) as usize;
    let tings = if short { 2 } else { 2 + extra };
    // what it did last, and whether it owes them one off every bar; never two plain ones running
    let last = s.last[usize::from(since.is_some())];
    let plain = last == Some(Kind::Front);
    let every = !short && lying.len() >= 3 && (s.every_next || plain || s.since_every >= EVERY);
    // the same number of tings again would look like the same phrase again
    let other = match tings {
        n if !plain || short || s.tings != n => n,
        4 => 3,
        n => n + 1,
    };
    let mut picked: Option<(Kind, Path, Vec<i64>)> = None;
    if every {
        let fit = Fit {
            foes: std::array::from_fn(|i| {
                if i < 4 {
                    soon(f, k, (0.8 + 0.5 * i as f64) * beat)
                } else {
                    foe
                }
            }),
            ..fit
        };
        let mut fresh = lying.clone();
        fresh.sort_by(|a, b| b.struck.unwrap_or(0.0).total_cmp(&a.struck.unwrap_or(0.0)));
        fresh.truncate(4);
        let ways = [(4, false), (3, false), (4, true), (3, true)];
        for (n, loose) in ways.into_iter().filter(|w| w.0 <= fresh.len()) {
            if let Some((order, p)) = round(&Fit { loose, ..fit }, &fresh, n) {
                picked = Some((Kind::Every, p, order.iter().map(|&j| fresh[j].no).collect()));
                break;
            }
        }
    }
    let near = if plain { 1.25 * NEAR } else { NEAR };
    if picked.is_none() && gap < near && !short && since.is_none() && last != Some(Kind::Rally) {
        let foe = soon(f, k, beat);
        let near = Fit {
            foe,
            foes: [foe; 5],
            loose: true,
            ..fit
        };
        picked = rally(&near, geom::sub(near.foe, me)).map(|p| (Kind::Rally, p, Vec::new()));
    }
    let tries: &[(Kind, usize)] = &[
        (Kind::Dodge, tings),
        (Kind::Dodge, 2),
        (Kind::Front, other),
        (Kind::Front, tings),
        (Kind::Front, 2),
        (Kind::Front, 1),
    ];
    for &(kind, n) in tries {
        if picked.is_some() {
            break;
        }
        if kind == Kind::Dodge && !plain {
            continue;
        }
        let at = beats(n, short);
        let legs: Vec<f64> = (0..=n)
            .map(|i| {
                let from = if i == 0 { SHOT } else { at[i - 1] };
                best_len(at.get(i).copied().unwrap_or(hit) - from)
            })
            .collect();
        // with old bars in the way of every plan: over them; and any way there is, before none
        for (bars, loose) in [(&lying[..], false), (&[], false), (&[], true)] {
            if n > 1 && kind == Kind::Dodge && loose && n < tings {
                continue;
            }
            let foes = std::array::from_fn(|i| {
                if i >= n {
                    return foe;
                }
                let from = if i == 0 { SHOT } else { at[i - 1] };
                soon(f, k, 0.5 * (from + at[i]) * beat - gone)
            });
            let fit = Fit {
                kind,
                foes,
                bars,
                loose,
                ..fit
            };
            if let Some(p) = plan(&fit, n, &legs) {
                picked = Some((kind, p, Vec::new()));
                break;
            }
        }
    }
    let Some((kind, path, old)) = picked else {
        return false;
    };
    let t_hit = t + hit * beat;
    let at: Vec<f64> = match kind {
        Kind::Every => (0..path.n).map(|i| HIT - 0.5 * (path.n - i) as f64).collect(),
        Kind::Rally => vec![1.0, 2.0],
        _ => beats(path.n, short).to_vec(),
    };
    let mut data = vec![
        iv(count as i64),
        iv(kind as i64),
        fv(t),
        fv(t_hit),
        fv(foe[0]),
        fv(foe[1]),
        iv(path.n as i64),
    ];
    let mut rings = Vec::new();
    for i in 0..path.n {
        let s = &mut f.brain.glock[k];
        let no = match old.get(i) {
            Some(&no) => {
                if let Some(b) = s.bars.iter_mut().find(|b| b.no == no) {
                    b.m = path.m[i];
                    b.struck = None;
                    b.dead = false;
                }
                no
            }
            None => {
                let no = s.laid;
                s.laid += 1;
                s.bars.push(Bar {
                    no,
                    at: path.at[i],
                    m: path.m[i],
                    len: LENGTHS[i],
                    struck: None,
                    dead: false,
                });
                no
            }
        };
        let b = s.bars.iter().find(|b| b.no == no).copied();
        let len = b.map_or(LENGTHS[i], |b| b.len);
        let when = t + at[i] * beat;
        rings.push(Ting { bar: no, t: when });
        data.extend([
            iv(no),
            fv(path.at[i][0]),
            fv(path.at[i][1]),
            fv(path.m[i][0]),
            fv(path.m[i][1]),
            fv(len),
            fv(when),
        ]);
    }
    let laid: Vec<i64> = rings.iter().map(|r| r.bar).collect();
    make_room(f, k, &laid, APART);
    let s = &mut f.brain.glock[k];
    if since.is_none() {
        s.phrases += 1;
        s.side = -side;
        s.last[1] = s.last[0];
        s.since_every += 1;
    }
    s.last[0] = Some(kind);
    s.tings = path.n;
    if kind == Kind::Every {
        s.every_next = false;
        s.since_every = 0;
    }
    let first = path.at[0];
    let shot = (at[0] - SHOT).clamp(0.3, at[0] * 0.6);
    s.phrase = Some(Phrase {
        kind,
        short,
        t0: t,
        t_shot: t + shot * beat,
        t_hit,
        tings: rings,
        rung: 0,
        taps: if kind == Kind::Rally {
            vec![t + 1.5 * beat]
        } else {
            Vec::new()
        },
        tapped: 0,
        leg: None,
        way: unit(geom::sub(first, me)),
        drawn: 0.0,
        dodged: false,
        turned: false,
        again: 0,
    });
    f.ev("gr_plan", k as i64, data);
    true
}

/// Where the enemy will be about `secs` from now.
fn soon(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    let ahead = lead(f, f.balls[k].p, o, secs);
    inside(
        geom::add(f.balls[o].p, geom::scale(ahead, 0.8)),
        f.rules.a - radius(f, o) - 0.05,
    )
}

/// Whether the enemy will stand in the way of a leg from `from` to `to`, `secs` from now.
fn blocked(f: &Fight, k: usize, from: V2, to: V2, secs: f64) -> bool {
    let foe = soon(f, k, secs);
    let gap = geom::sub(foe, from);
    geom::dot(gap, geom::sub(to, from)) > 0.0 && off_line(foe, from, to) < 0.85 * TOUCH
}

/// The bars its phrase has not struck yet are not needed any more: they fall flat, their notes dead.
fn drop_rest(f: &mut Fight, k: usize) {
    let t = f.t;
    let Some(q) = f.brain.glock[k].phrase.as_mut() else {
        return;
    };
    let rest: Vec<i64> = q.tings.drain(q.rung..).map(|g| g.bar).collect();
    q.taps.clear();
    for no in rest {
        if let Some(b) = f.brain.glock[k].bars.iter_mut().find(|b| b.no == no) {
            b.struck = Some(t);
            b.dead = true;
        }
        f.ev("gr_drop", k as i64, vec![iv(no)]);
    }
}

/// The next beat or half beat of its phrase's count that is at least `least` beats away.
fn next_half(f: &Fight, k: usize, least: f64) -> f64 {
    let (t, half) = (f.t, 0.5 * f.rules.beat);
    let t0 = f.brain.glock[k].phrase.as_ref().map_or(t, |p| p.t0);
    t0 + ((t + 2.0 * least * half - t0) / half - 1e-6).ceil() * half
}

/// Close to the enemy: two bars behind it, one either side of its back, to spring off.
fn rally(fit: &Fit<'_>, sight: V2) -> Option<Path> {
    let s = unit(sight);
    let turn = |a: f64| -> V2 {
        let (c, n) = (dmath::cos(a), dmath::sin(a));
        [c * s[0] - n * s[1], n * s[0] + c * s[1]]
    };
    let mut best: Option<Path> = None;
    for i in 0..9 {
        let a = 0.35 + 0.12 * f64::from(i);
        for (hand, r) in [(fit.side, 2.35), (-fit.side, 2.35), (fit.side, 2.0), (-fit.side, 2.0)] {
            // it backs off to either side of the line to them, a step and a bit from where they stand
            let b0 = geom::sub(fit.foe, geom::scale(turn(a * hand), r));
            let b1 = geom::sub(fit.foe, geom::scale(turn(-(a + 0.15) * hand), r));
            let m0 = geom::scale(turn(a * hand), -1.0);
            let m1 = geom::scale(turn(-(a + 0.15) * hand), -1.0);
            let Some(c0) = fit.bar(b0, m0, LENGTHS[0], &[]) else {
                continue;
            };
            let Some(c1) = fit.bar(b1, m1, LENGTHS[1], &[(b0, m0)]) else {
                continue;
            };
            let cost = c0 + c1 + 0.2 * f64::from(i);
            if best.as_ref().is_none_or(|b| cost < b.cost) {
                let mut p = Path {
                    at: [[0.0; 2]; 4],
                    m: [[0.0; 2]; 4],
                    n: 2,
                    cost,
                };
                (p.at[0], p.at[1]) = (b0, b1);
                (p.m[0], p.m[1]) = (m0, m1);
                best = Some(p);
            }
        }
    }
    best
}

/// Sets it flying from where it is to `to`, leaving at `t0`, there at `t1`.
fn fly(f: &mut Fight, k: usize, to: V2, t0: f64, t1: f64, what: To) {
    let from = f.balls[k].p;
    let leg = Leg { from, to, t0, t1, what };
    if let Some(p) = f.brain.glock[k].phrase.as_mut() {
        p.leg = Some(leg);
    }
    f.balls[k].air = true;
    let kind = match what {
        To::Bar => 0,
        To::Foe => 1,
        To::Rest => 2,
    };
    f.ev(
        "gr_fly",
        k as i64,
        vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(t0), fv(t1), iv(kind)],
    );
}

/// Where the last leg should go from `from` to be there at `due`: the way to where they will be, and how far that is.
fn aim(f: &Fight, k: usize, from: V2, due: f64) -> (V2, f64) {
    let o = 1 - k;
    let secs = (due - f.t).max(0.0);
    let ahead = lead(f, from, o, secs);
    let foe = inside(
        geom::add(f.balls[o].p, geom::scale(ahead, LEAD)),
        f.rules.a - radius(f, o),
    );
    let gap = geom::sub(foe, from);
    let d = geom::norm(gap);
    if d > 1e-6 { (geom::div(gap, d), d) } else { (D, 0.0) }
}

/// It strikes bar `i` of its phrase: a ting, and off to the next bar or the enemy.
fn ting(f: &mut Fight, k: usize, i: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let Some(p) = f.brain.glock[k].phrase.clone() else {
        return;
    };
    let no = p.tings[i].bar;
    let Some(bar) = f.brain.glock[k].bars.iter().find(|b| b.no == no).copied() else {
        return;
    };
    f.balls[k].p = bar.at;
    let last = i + 1 == p.tings.len();
    // what comes next, and when
    let foe_next = last || i < p.taps.len();
    let due = if last {
        p.t_hit
    } else if i < p.taps.len() {
        p.taps[i]
    } else {
        p.tings[i + 1].t
    };
    let secs = due - p.tings[i].t;
    let dwell = if secs > 0.75 * beat { DWELL } else { DWELL / 2.0 } * beat;
    let leave = p.tings[i].t + dwell;
    let (to, way, what) = if foe_next {
        let (way, d) = aim(f, k, bar.at, due);
        // it flies on past them if they are not there
        let to = geom::add(bar.at, geom::scale(way, (d - REACH + 0.06).max(0.4)));
        // they see it come, and may step out of its line; when it is there before they could, or comes back off a bar behind
        // them, it is a surprise
        if p.again == 0 && secs > SEEN {
            tells::publish(
                f,
                k,
                Shape::Line {
                    p0: bar.at,
                    u: way,
                    len: d + 0.8,
                    half: 0.62,
                },
                due + LATE * beat,
            );
        }
        (to, way, To::Foe)
    } else {
        let next = p.tings[i + 1].bar;
        let to = f.brain.glock[k]
            .bars
            .iter()
            .find(|b| b.no == next)
            .map_or(bar.at, |b| b.at);
        (to, unit(geom::sub(to, bar.at)), To::Bar)
    };
    if let Some(b) = f.brain.glock[k].bars.iter_mut().find(|b| b.no == no) {
        b.struck = Some(t);
        b.dead = false;
    }
    if let Some(q) = f.brain.glock[k].phrase.as_mut() {
        q.rung = i + 1;
        q.turned = false;
    }
    f.ev(
        "gr_ting",
        k as i64,
        vec![
            iv(no),
            fv(bar.at[0]),
            fv(bar.at[1]),
            iv(i as i64),
            iv(p.tings.len() as i64),
            fv(way[0]),
            fv(way[1]),
        ],
    );
    fly(f, k, to, leave, due, what);
}

/// It hits the enemy on its way `way`: hurt and knocked; it springs back.
fn strike(f: &mut Fight, k: usize, way: V2, last: bool, early: bool) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(p) = f.brain.glock[k].phrase.clone() else {
        return;
    };
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let gap = geom::sub(foe, me);
    let away = if geom::norm(gap) > 1e-6 { unit(gap) } else { way };
    // on the enemy's near side, whether it is the mallet or the ball that gets there
    let at = geom::sub(foe, geom::scale(away, 0.5 * TOUCH));
    let (dmg, knock, how) = if early {
        (DMG_EARLY, KNOCK_TAP, "tap")
    } else if !last {
        (DMG_TAP, KNOCK_TAP, "tap")
    } else {
        match p.kind {
            Kind::Front => (DMG_FRONT, KNOCK_HIT, "ricochet"),
            Kind::Dodge => (DMG_BACK, KNOCK_HIT, "ricochet"),
            Kind::Rally => (DMG_RALLY, KNOCK_HIT, "ricochet"),
            Kind::Every => (DMG_EVERY, KNOCK_EVERY, "ricochet"),
        }
    };
    let dmg = dmg * f.rng.uniform(1.0 - SWING, 1.0 + SWING);
    // the way it was thrown counts more than where the two happen to touch
    let push = unit(geom::add(geom::scale(way, 0.65), geom::scale(away, 0.35)));
    if f.damage(k, o, dmg, how, at, 0) {
        f.knock(o, push, knock);
        let b = &mut f.balls[o];
        b.stun = b.stun.max(STOP);
    }
    let s = &mut f.brain.glock[k];
    s.hits += 1;
    let hits = s.hits;
    if last || early {
        s.t_hit = Some(t);
        s.free = t;
    }
    f.ev(
        "gr_hit",
        k as i64,
        vec![
            fv(at[0]),
            fv(at[1]),
            fv(push[0]),
            fv(push[1]),
            iv(i64::from(last && !early)),
            iv(p.kind as i64),
            iv(hits),
        ],
    );
    if !last && !early {
        // a rally's tap: back to the next bar
        if let Some(q) = f.brain.glock[k].phrase.as_mut() {
            q.tapped += 1;
        }
        let next = p.tings[p.rung];
        let to = f.brain.glock[k]
            .bars
            .iter()
            .find(|b| b.no == next.bar)
            .map_or(me, |b| b.at);
        fly(f, k, to, t + 0.5 * STOP, next.t, To::Bar);
        return;
    }
    if early && p.again < again(f, k) {
        // they stood in its way: it bounces off them, onto one more bar and back
        drop_rest(f, k);
        let next = next_half(f, k, 0.45);
        rebound(f, k, geom::scale(away, -1.0), next);
        return;
    }
    // the phrase ends here, whatever bars it still had to come
    drop_rest(f, k);
    // it springs back, to the side with more floor: in a corner every way out leads past them
    let lim = f.rules.a - radius(f, k) - 0.05;
    let back = geom::scale(away, -1.0);
    let mut to = geom::add(me, geom::scale(back, SPRING));
    let mut best = f64::INFINITY;
    for i in 0..9 {
        let a = 0.3 * (f64::from(i) - 4.0);
        let (c, n) = (dmath::cos(a), dmath::sin(a));
        let w = [c * back[0] - n * back[1], n * back[0] + c * back[1]];
        for r in [0.7, 1.0, SPRING, 1.6] {
            let q = geom::add(me, geom::scale(w, r));
            let out = q[0].abs().max(q[1].abs());
            if out > lim {
                continue;
            }
            let gap = geom::norm(geom::sub(q, foe));
            let cost =
                0.25 * a.abs() + 0.5 * (r - SPRING).abs() + 0.9 * (out - 1.3).max(0.0) + 0.5 * (2.2 - gap).max(0.0);
            if cost < best {
                (best, to) = (cost, q);
            }
        }
    }
    if best.is_infinite() {
        to = inside(to, lim);
    }
    // back on its feet before the next beat, however late the hit came
    let next = if early { t + beat } else { p.t_hit + beat };
    let lands = (t + STOP + BACK * beat)
        .min(next - 0.04 * beat)
        .max(t + STOP + 0.45 * beat);
    fly(f, k, to, t + STOP, lands, To::Rest);
}

/// Its step: the bars' notes die away and sting, the cue, the flight, the tings and the hit; then its specials.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    f.balls[k].resting = true;
    f.balls[k].guard = if tower::on(f, k) { tower::GUARD } else { FRAIL };
    let s = &mut f.brain.glock[k];
    s.firm &= s.phrase.is_some();
    let b = &mut f.balls[k].boost;
    if s.firm && *b > s.boost {
        *b = s.boost.max(*b * FIRM);
    }
    s.boost = *b;
    if f.balls[k].air && !special(f, k) {
        // the engine lets a knock's boost fade only on the ground
        let b = &mut f.balls[k];
        b.boost *= dmath::exp(-dt / f.rules.knock_t);
    }
    // a bar that has lain long enough sinks
    while let Some(i) = f.brain.glock[k]
        .bars
        .iter()
        .position(|b| b.struck.is_some_and(|s| t >= s + LIE * beat))
    {
        sink(f, k, i);
    }
    if f.brain.glock[k].phrase.is_some() {
        let tries = f.brain.glock[k].phrase.as_ref().map_or(0, |p| p.again);
        if held(f, k) || stunned(f, k) || f.winner.is_some() {
            break_off(f, k, 0);
        } else if f.balls[k].boost > KNOCKED && tries < again(f, k) {
            // knocked off its line: one more bar catches it and sends it back
            let v = f.balls[k].v;
            let way = if geom::norm(v) > 0.05 {
                unit(v)
            } else {
                unit(geom::sub(f.balls[k].p, f.balls[1 - k].p))
            };
            drop_rest(f, k);
            f.balls[k].boost = 0.0;
            let next = next_half(f, k, 0.45);
            rebound(f, k, way, next);
        } else if f.balls[k].boost > KNOCKED {
            break_off(f, k, 0);
        } else {
            phrase(f, k);
        }
    }
    sting(f, k);
    if special(f, k) {
        let rode = joust::on(f, k);
        bells::step(f, k);
        joust::step(f, k);
        tower::step(f, k);
        if !special(f, k) {
            // over: a while before the next, and the horses ride off before the ball plays on
            let s = &mut f.brain.glock[k];
            s.t_done = Some(t);
            s.free = t;
            s.calm = t + if rode { RIDE_OFF * beat } else { 0.0 };
        }
    }
}

/// The step of a phrase under way.
fn phrase(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(p) = f.brain.glock[k].phrase.clone() else {
        return;
    };
    let Some(leg) = p.leg else {
        // the cue: it draws back like a billiard cue, then it is shot off
        if t + 1e-9 < p.t_shot {
            let u = clamp((t - p.t0) / (0.75 * (p.t_shot - p.t0)), 0.0, 1.0);
            let drawn = DRAW * u * u;
            let lim = f.rules.a - radius(f, k);
            let b = &mut f.balls[k];
            b.p = inside(geom::sub(b.p, geom::scale(p.way, drawn - p.drawn)), lim);
            if let Some(q) = f.brain.glock[k].phrase.as_mut() {
                q.drawn = drawn;
            }
            return;
        }
        let first = p.tings[0];
        let me = f.balls[k].p;
        let Some(bar) = f.brain.glock[k].bars.iter().find(|b| b.no == first.bar).copied() else {
            break_off(f, k, 0);
            return;
        };
        if blocked(f, k, me, bar.at, 0.5 * (first.t - t)) {
            // they stepped in front of it: it lays its bars anew, or shoots off the other way, onto a bar behind it
            drop_rest(f, k);
            if p.t0 < t - 1e-9 && cue(f, k, p.short, Some(p.t0)) {
                let Some(q) = f.brain.glock[k].phrase.as_ref() else {
                    return;
                };
                let first = q.tings[0];
                let to = f.brain.glock[k]
                    .bars
                    .iter()
                    .find(|b| b.no == first.bar)
                    .map_or(me, |b| b.at);
                fly(f, k, to, t, first.t, To::Bar);
                return;
            }
            let away = unit(geom::sub(me, f.balls[o].p));
            rebound(f, k, away, first.t);
            return;
        }
        // it may have been pushed: the first bar turns to where it comes from now
        if p.tings.len() > 1 && p.kind != Kind::Rally {
            let next = p.tings[1].bar;
            let came = unit(geom::sub(bar.at, me));
            if let Some(b2) = f.brain.glock[k].bars.iter().find(|b| b.no == next).copied() {
                turn(f, k, first.bar, mirror(came, unit(geom::sub(b2.at, bar.at))));
            }
        }
        fly(f, k, bar.at, t, first.t, To::Bar);
        return;
    };
    // where it is on its leg
    let secs = (leg.t1 - leg.t0).max(1e-6);
    let u = (t - leg.t0) / secs;
    match leg.what {
        To::Bar => {
            f.balls[k].p = mix(leg.from, leg.to, clamp(u, 0.0, 1.0));
            // the last bar turns after the enemy, until just before the ting
            let i = p.rung;
            let mut last = i + 1 == p.tings.len();
            let turns = !p.turned && t + 1e-9 >= leg.t1 - SWIVEL * beat;
            if turns && !last && i >= p.taps.len() {
                let next = p.tings[i + 1];
                let to = f.brain.glock[k].bars.iter().find(|b| b.no == next.bar).map(|b| b.at);
                if to.is_some_and(|to| blocked(f, k, leg.to, to, 0.5 * (leg.t1 + next.t) - t)) {
                    // they stand in the way of its next leg: then this ting is the one that hits them
                    last = true;
                    let far = geom::norm(geom::sub(soon(f, k, leg.t1 + 0.5 * beat - t), leg.to));
                    if let Some(q) = f.brain.glock[k].phrase.as_mut() {
                        q.rung = i + 1;
                        q.t_hit = leg.t1 + if far > 2.4 { 1.0 } else { 0.5 } * beat;
                    }
                    drop_rest(f, k);
                    if let Some(q) = f.brain.glock[k].phrase.as_mut() {
                        q.rung = i;
                    }
                }
            }
            let Some(p) = f.brain.glock[k].phrase.clone() else {
                return;
            };
            let aims = last || i < p.taps.len();
            if aims && turns {
                if let Some(q) = f.brain.glock[k].phrase.as_mut() {
                    q.turned = true;
                }
                let due = if last { p.t_hit } else { p.taps[i] };
                let (way, _) = aim(f, k, leg.to, due);
                let came = unit(geom::sub(leg.to, leg.from));
                turn(f, k, p.tings[i].bar, mirror(came, way));
            }
            // it sails past them
            let (me, foe) = (f.balls[k].p, f.balls[o].p);
            let gap = geom::norm(geom::sub(foe, me));
            if p.kind == Kind::Dodge
                && !p.dodged
                && p.again == 0
                && i + 1 == p.tings.len()
                && gap < 2.1
                && geom::dot(geom::sub(foe, me), geom::sub(leg.to, leg.from)) < 0.0
            {
                if let Some(q) = f.brain.glock[k].phrase.as_mut() {
                    q.dodged = true;
                }
                f.ev("gr_dodge", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            }
            // they walked into it
            let way = unit(geom::sub(leg.to, leg.from));
            let into = geom::dot(geom::sub(foe, me), way) > 0.0;
            if u > 0.0 && u < 1.0 && into && gap < TOUCH - 0.12 && !f.balls[o].held && !driven(f, o) {
                strike(f, k, way, true, true);
                return;
            }
            if t + 1e-9 >= leg.t1 {
                ting(f, k, i);
            }
        }
        To::Foe => {
            if u <= 0.0 {
                return;
            }
            let way = unit(geom::sub(leg.to, leg.from));
            let lim = f.rules.a - radius(f, k);
            let at = mix(leg.from, leg.to, u);
            f.balls[k].p = inside(at, lim);
            let last = p.rung == p.tings.len();
            let gap = geom::norm(geom::sub(f.balls[o].p, f.balls[k].p));
            if gap < REACH && !f.balls[o].held && !gone(f, o) {
                strike(f, k, way, last, false);
                return;
            }
            if t + 1e-9 >= leg.t1 + LATE * beat {
                if last && p.again < again(f, k) {
                    rebound(f, k, way, p.t_hit + AGAIN * beat);
                } else if last {
                    let me = f.balls[k].p;
                    f.ev("gr_miss", k as i64, vec![fv(me[0]), fv(me[1])]);
                    f.brain.glock[k].phrase = None;
                    stand(f, k);
                } else {
                    // a rally's tap that found nobody: on to the next bar
                    if let Some(q) = f.brain.glock[k].phrase.as_mut() {
                        q.tapped += 1;
                    }
                    let next = p.tings[p.rung];
                    let to = f.brain.glock[k]
                        .bars
                        .iter()
                        .find(|b| b.no == next.bar)
                        .map_or(at, |b| b.at);
                    fly(f, k, to, t, next.t, To::Bar);
                }
            }
        }
        To::Rest => {
            let u = clamp(u, 0.0, 1.0);
            f.balls[k].p = mix(leg.from, leg.to, 1.0 - (1.0 - u) * (1.0 - u));
            if u >= 1.0 {
                f.brain.glock[k].phrase = None;
                stand(f, k);
            }
        }
    }
}

/// How many times a phrase may come back ([`rebound`]).
fn again(f: &Fight, k: usize) -> usize {
    f.balls[k].level.clamp(1, 2) as usize
}

/// It flew past them, or bounced off them on its way to a bar: one more bar tips up ahead of it, it strikes that at `when`, and
/// comes back at where they are then.
fn rebound(f: &mut Fight, k: usize, way: V2, when: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, k) - 0.02;
    let mut spot = (inside(geom::add(me, geom::scale(way, 0.5)), lim), way, 0.0);
    let mut best = f64::INFINITY;
    for i in 0..12 {
        let d = 0.45 + 0.12 * f64::from(i);
        let at = geom::add(me, geom::scale(way, d));
        if at[0].abs() > lim || at[1].abs() > lim {
            break;
        }
        let (out, far) = aim(f, k, at, when + 0.5 * beat);
        let m = mirror(way, out);
        let c = geom::add(at, geom::scale(m, OFF));
        let e = geom::scale(perp(m), LENGTHS[2] / 2.0);
        // how far the bar's ends stick out through the ropes
        let over = [geom::add(c, e), geom::sub(c, e)]
            .iter()
            .map(|q| (q[0].abs().max(q[1].abs()) - (f.rules.a - 0.12)).max(0.0))
            .sum::<f64>();
        // and how much it would lie across one that rings
        let across: f64 = (f.brain.glock[k].bars.iter())
            .filter(|b| !b.dead && b.struck.is_some_and(|s| t < s + RING * beat))
            .map(|b| (1.0 - apart(c, e, b.middle(), geom::scale(perp(b.m), b.len / 2.0)) / APART).max(0.0))
            .sum();
        let cost = 6.0 * over + (d - 1.0).abs() + (1.7 - far).max(0.0) + 0.8 * across;
        if cost < best {
            (best, spot) = (cost, (at, m, far));
        }
    }
    let (at, m, far) = spot;
    let due = when + if far > 2.4 { 1.0 } else { 0.5 } * beat;
    let s = &mut f.brain.glock[k];
    let no = s.laid;
    s.laid += 1;
    s.bars.push(Bar {
        no,
        at,
        m,
        len: LENGTHS[2],
        struck: None,
        dead: false,
    });
    if let Some(q) = s.phrase.as_mut() {
        q.again += 1;
        q.t_hit = due;
        q.tings.push(Ting { bar: no, t: when });
        q.turned = false;
    }
    f.ev(
        "gr_again",
        k as i64,
        vec![
            iv(no),
            fv(at[0]),
            fv(at[1]),
            fv(m[0]),
            fv(m[1]),
            fv(LENGTHS[2]),
            fv(when),
            fv(due),
        ],
    );
    make_room(f, k, &[no], APART);
    fly(f, k, at, t, when, To::Bar);
}

/// Bar `i` of those on the floor sinks into it.
fn sink(f: &mut Fight, k: usize, i: usize) {
    let no = f.brain.glock[k].bars.remove(i).no;
    f.ev("gr_sink", k as i64, vec![iv(no)]);
}

/// Room for the bars `new` that have just come or turned: those that lie nearer to one of them than `near` sink, and of the
/// others the oldest, until no more than [`BARS`] are left.
fn make_room(f: &mut Fight, k: usize, new: &[i64], near: f64) {
    let half = |b: &Bar| geom::scale(perp(b.m), b.len / 2.0);
    let fresh: Vec<Bar> = (f.brain.glock[k].bars.iter())
        .filter(|b| new.contains(&b.no))
        .copied()
        .collect();
    let old = |b: &Bar| !new.contains(&b.no) && b.struck.is_some();
    let across = |b: &Bar| old(b) && (fresh.iter()).any(|n| apart(n.middle(), half(n), b.middle(), half(b)) < near);
    while let Some(i) = f.brain.glock[k].bars.iter().position(across) {
        sink(f, k, i);
    }
    while f.brain.glock[k].bars.len() > BARS {
        let bars = &f.brain.glock[k].bars;
        let when = |i: usize| bars[i].struck.unwrap_or(f64::INFINITY);
        let Some(i) = (0..bars.len())
            .filter(|&i| old(&bars[i]))
            .min_by(|&a, &b| when(a).total_cmp(&when(b)))
        else {
            break;
        };
        sink(f, k, i);
    }
}

/// Bar `no` turns to the way `m`.
fn turn(f: &mut Fight, k: usize, no: i64, m: V2) {
    if let Some(b) = f.brain.glock[k].bars.iter_mut().find(|b| b.no == no) {
        b.m = m;
    }
    f.ev("gr_swivel", k as i64, vec![iv(no), fv(m[0]), fv(m[1])]);
    make_room(f, k, &[no], LYING);
}

/// Ringing steel under the enemy: it plays the bar, is stung, and the note dies.
fn sting(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if f.balls[o].held || driven(f, o) || f.winner.is_some() {
        return;
    }
    let foe = f.balls[o].p;
    let r = 0.45 * radius(f, o);
    let hit = f.brain.glock[k].bars.iter().position(|b| {
        let Some(s) = b.struck else {
            return false;
        };
        let q = geom::sub(foe, b.middle());
        !b.dead
            && t > s + 0.35 * beat
            && t < s + RING * beat
            && geom::dot(q, perp(b.m)).abs() < b.len / 2.0 + r
            && geom::dot(q, b.m).abs() < DEEP / 2.0 + r
    });
    let Some(i) = hit else {
        return;
    };
    f.brain.glock[k].bars[i].dead = true;
    let no = f.brain.glock[k].bars[i].no;
    f.damage(k, o, DMG_BAR, "bar", foe, 0);
    f.ev("gr_touch", k as i64, vec![iv(no), fv(foe[0]), fv(foe[1])]);
}

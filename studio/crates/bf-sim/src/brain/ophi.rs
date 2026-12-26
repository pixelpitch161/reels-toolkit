//! OPHICLEIDE, form 2 (the rework, `docs/studio/2026-12-23-ophicleide-rework-design.md`): the most famous snake in the
//! world. The fighter is the glass ball at the end of its tail, its rattle; the snake itself, its head and how high
//! anything is, only the picture knows. Its body is never in anybody's way, except in SNAKE.
//!
//! Its standard attack is **WHIPLASH** ([`whip`]), one bar: it slides to the enemy's flank, rattles, bites and cracks it
//! into the ropes. Every crack that lands adds one of its keys, from [`FEWEST`] to [`MOST`]: the snake is longer and
//! reaches further. Its specials: FORBIDDEN FRUIT ([`fruit`]: an apple, a bite, a thunderbolt), SNAKE ([`board`]: the ring
//! is the computer game, and the enemy its last square) and BAD HAIR DAY ([`hair`]: it was one of Medusa's all along).
//!
//! Two things happen once in a fight. **It grows out of its skin** ([`once`]): when its eighth key has come,
//! the enemy's next hit lands on an empty one, and the snake is behind it. **It plays dead** ([`once`]): in the bar after
//! the first hit of 80 or more (as we show it), or the first under half its health.
//!
//! It is a hopper (`Ball::hopper`: the engine never walks it, it only slides when knocked). Its specials start on the
//! first beat of a bar, one at a time, and the enemy is only ever taken in one way ([`take`]) and put down in one way
//! ([`put_down`]). One that cannot be taken is bitten all the same. Whoever is thrown flies so that it meets the ropes on
//! an eighth ([`throw`]). Two of them in one ring take turns, a bar each.
//!
//! Events: `op_pose` (30 a second: what it is doing ([`mode`]), its keys, what the enemy is doing ([`State::foe`]), its
//! height), `op_stop` (what it was doing breaks off), `op_dead` (when it flops, when the eye opens, when it rolls over),
//! `op_skin` (the empty skin x, y; its own new place x, y); the others are in the moves' own modules. Form 1 (the serpent
//! on the floor, `kinds::serpent`) is left as it was.

use bf_core::dmath;
use bf_core::event::Value;

use super::tells::Shape;
use super::{clamp, contralto, unit, voice};
use crate::ball::Slot;
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::{drill, grapple, scratch_floor, tiptoe, walk};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod board;
pub mod fruit;
pub mod hair;
mod once;
#[cfg(test)]
mod tests;
pub mod whip;

pub use once::spared;
use once::{Dead, Skin, flop, moult, watch};

/// This form's number in a fight's `forms`.
pub const FORM: i64 = 2;
/// The fighter.
const NAME: &str = "OPHICLEIDE";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame); and toward the camera.
const U: V2 = [S2, -S2];
const D: V2 = [S2, S2];

/// Every hit of its own is this times the design's numbers, and every hit on it counts [`FRAIL`] times (the balance).
const TUNE: f64 = 2.3;
const FRAIL: f64 = 2.2;
/// How differently it hits: a heavy hit is up to this much more or less, a light one that; and all of a fight's that.
const WILD: f64 = 0.45;
const TAME: f64 = 0.3;
const TEMPER: f64 = 0.3;
/// Of what a single hit has over so many hit points, only this much counts.
const SOFT: f64 = 4.0;
const DENTED: f64 = 0.2;
/// How much of a knock reaches it, coiled round its own ball; how much of a jerk of the floor under it (the TURNTABLES
/// only ever hurt who slides into the ropes); its weight in a bump.
const POISE: f64 = 0.5;
const SLIDES: f64 = 1.5;
const MASS: f64 = 1.3;
/// Its keys: at the start, all there are, and how many it takes to grow out of its skin and to crack twice in a bar.
const FEWEST: i64 = 4;
const MOST: i64 = 11;
const GROWN: i64 = 8;
/// Beats between two specials (of either side in a mirror fight); the longest BAD HAIR DAY waits for the enemy's to end,
/// and the other two; and after how many of them a special may start on any beat, not only on the first of a bar.
const APART: f64 = 4.0;
const PATIENCE: [f64; 2] = [8.0, 16.0];
const ANY_BEAT: f64 = 6.0;
/// Seconds of daze a held enemy is given each step (so it ends just after it is let go).
const DAZE: f64 = 0.05;
/// What a special leaves an enemy before its last hit.
const LEFT: f64 = 0.4;
/// How near the ropes the middle of its ball comes, beyond its radius.
const EDGE: f64 = 0.05;
/// How fast it takes its ball back to its place in a special, if somebody has carried it off (units a second).
const FETCHES: f64 = 16.0;
/// The boost a cable that holds its ball feels in a special.
const SNAPS: f64 = 1.0;
/// A throw's speed at most and at least (units a second); a slower one is no slam. A way that takes no more than half a
/// beat at [`QUICK`] is flown in half a beat, a longer one in a whole one.
const SWIFT: f64 = 14.0;
const SLOW: f64 = 5.3;
const QUICK: f64 = 10.5;
/// How fast an enemy comes back out of the ropes (its knockback boost at most).
const REBOUND: f64 = 1.3;
/// A special under way.
#[derive(Clone, Debug)]
enum Special {
    Fruit(fruit::Fruit),
    Board(board::Board),
    Hair(hair::Hair),
}

/// The enemy in flight: into the ropes along `way`, there at `t1`.
#[derive(Clone, Copy, Debug)]
struct Fly {
    way: V2,
    t0: f64,
    t1: f64,
}

/// What an OPHICLEIDE of this form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// How hard all its hits are in this fight ([`TEMPER`]).
    temper: f64,
    /// When the fight's first beat was: its bars count from there.
    zero: Option<f64>,
    /// Its keys.
    pub keys: i64,
    /// The bar it last started a WHIPLASH in, and the last one whose first beat it missed, in somebody else's hands or
    /// dazed, or whose strike was broken off before it came: in that one it starts on a later beat (a CELLO grabs on the
    /// first beat of every bar).
    bar: i64,
    missed: Option<i64>,
    whip: Option<whip::Whip>,
    /// The bars it has struck in, the hits in a row and the misses, whether it sulks after a miss, whether the next bar starts a beat in
    /// (after a double), and the side it last threw to.
    bars: i64,
    streak: i64,
    misses: i64,
    sulks: bool,
    doubled: bool,
    side: f64,
    special: Option<Special>,
    /// How many apples there have been.
    apples: i64,
    /// When its last special ended, and since when one has been waiting.
    t_done: Option<f64>,
    waits: Option<f64>,
    dead: Dead,
    skin: Skin,
    /// Where the enemy in its jaws is, where a special has its own ball, and whether that is out of everybody's reach.
    hand: Option<V2>,
    stand: Option<V2>,
    away: bool,
    fly: Option<Fly>,
    top: Option<whip::Top>,
    /// What the enemy is doing, for the picture (0 its own thing, 1 in the jaws, 2 thrown, 3 a spinning top, 4 at the
    /// apple, 5 locked under the cloud, 6 in the last square, 7 half stone, 8 stone), its height, and when it was last
    /// thrown.
    foe: i64,
    foe_z: f64,
    t_flung: Option<f64>,
    /// Where the enemy was a step ago, and how it moves (units a second), whatever moves it.
    foe_p: Option<V2>,
    foe_v: V2,
    /// Its boost and its hit points a step ago, and what it has lost in this step.
    boost: f64,
    hp: f64,
    lost: f64,
    /// Seconds it has held the enemy so far.
    held: f64,
    t_pose: f64,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn bv(x: bool) -> Value {
    Value::Int(i64::from(x))
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

/// `v` turned by `a` radians.
fn turned(v: V2, a: f64) -> V2 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    [c * v[0] - s * v[1], s * v[0] + c * v[1]]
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

/// How far a point lies across the picture, and toward the camera; and the point that lies so far.
fn on_screen(p: V2) -> (f64, f64) {
    (geom::dot(p, U), geom::dot(p, D))
}

fn from_screen(a: f64, b: f64) -> V2 {
    geom::add(geom::scale(U, a), geom::scale(D, b))
}

/// `p` kept `m` inside the ropes, wherever they are now (the SOPRILLO SAX shrinks the ring).
fn inside(f: &Fight, p: V2, m: f64) -> V2 {
    let lim = (f.rules.a - m).max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How far it is from `p` along `w` until a ball's middle is at the ropes.
fn to_rope(f: &Fight, p: V2, w: V2, r: f64) -> f64 {
    let lim = f.rules.a - r;
    let mut far = f64::MAX;
    for ax in 0..2 {
        if w[ax].abs() > 1e-9 {
            far = far.min((lim.copysign(w[ax]) - p[ax]) / w[ax]);
        }
    }
    far.max(0.0)
}

/// Whether fighter `k` is an OPHICLEIDE in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && slot_of(kind).is_some()
}

/// Which of its specials has this kind: the roster's SHED SKIN, CONSTRICT and THE SERPENT, whose places FORBIDDEN FRUIT,
/// SNAKE and BAD HAIR DAY took.
fn slot_of(kind: &AbilityKind) -> Option<Slot> {
    match kind {
        AbilityKind::ShedSkin => Some(Slot::Unlock1),
        AbilityKind::Constrict => Some(Slot::Unlock2),
        AbilityKind::GreatSerpent => Some(Slot::Low),
        _ => None,
    }
}

/// Whether a special of fighter `k`'s is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    f.brain.ophi[k].special.is_some()
}

/// Whether OPHICLEIDE `k` is in the middle of a special: its enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && special(f, k)
}

/// Whether something else has hold of fighter `k`'s ball (swallowed, grabbed, pinned, carried off, in pieces,
/// rewinding): the snake can do nothing.
fn stopped(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.carried && !f.brain.ophi[k].away || gone(f, k)
}

/// Whether fighter `o` is out of anybody's reach: in somebody's arms, in pieces, rewinding, or off the floor in a move of
/// its own.
fn gone(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether nothing holds or drives fighter `o`, so that it can be taken. One that hops or walks on feet of its own is
/// plucked out of its step ([`pluck`]).
fn free(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    // (a CONTRA-ALTO CLARINET that sits on its chain's end can be lifted off it, and a CELLO off its spike)
    let feet = b.air || b.walking || b.walker && !contralto::on(f, o) && !super::cello::on(f, o);
    !(b.held || b.carried || gone(f, o) || feet && !steps(f, o) || b.anc.is_some() || moving(f, o))
}

/// Whether fighter `o` is in the middle of a move of its own that takes its body along: taken now, it would be in two
/// places.
fn moving(f: &Fight, o: usize) -> bool {
    super::glockenspiel::moving(f, o)
        || super::btrumpet::charge::busy(&f.brain.btrumpet[o])
        || super::btrumpet::anvil::busy(&f.brain.btrumpet[o])
        || super::glockenspiel::special(f, o)
        || super::boboe::special(f, o)
        || super::vibraphone::holds(f, o)
        || super::ukulele::holds(f, o)
        || super::cfagott::holds(f, o)
        || super::tenor::holds(f, o)
        || super::bdrum::holds(f, o)
        || super::timpani::holds(f, o)
        || super::baritone::holds(f, o)
        || super::harp::holds(f, o)
        || super::acoustic::holds(f, o)
        || holds(f, o)
}

/// Whether enemy `o` is already reaching for the ball: a breath being drawn, a rush, a hold.
fn reaching(f: &Fight, o: usize) -> bool {
    f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Whether the enemy has announced an attack that is still to come down where fighter `k` is.
fn warned(f: &Fight, k: usize) -> bool {
    let (me, r) = (f.balls[k].p, radius(f, k));
    f.brain.tells.iter().any(|tell| {
        tell.who != k
            && f.t < tell.t_hit
            && match tell.shape {
                Shape::Line { p0, u, len, half } => {
                    let along = clamp(geom::dot(geom::sub(me, p0), u), 0.0, len);
                    dist(me, geom::add(p0, geom::scale(u, along))) < half + r
                }
                Shape::Circle { c, r: wide } => dist(me, c) < wide + r,
            }
    })
}

/// Whether fighter `o` gets about by hops or steps (BASSOON, CONTRABASS, SOUSAPHONE, VOICE) and is on nothing bigger.
fn steps(f: &Fight, o: usize) -> bool {
    (tiptoe::is(f, o) || walk::is(f, o) || drill::is(f, o) || voice::on(f, o)) && f.stampede.stamp[o].is_none()
}

/// Whether fighter `o` gets about on feet or wings of its own, so that it neither spins nor steers.
fn footed(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.hopper || b.walker || b.air || b.walking || b.vmul.is_some()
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

/// A TUBA's breath and a CELLO's rush stop: in its jaws, and in the middle of its specials, nobody reaches for anything.
/// (What they have already caught is theirs until they let go.)
fn quiet(f: &mut Fight, o: usize) {
    if f.swallow.sw[o].as_ref().is_some_and(|s| !s.caught) {
        f.swallow.sw[o] = None;
    }
    if f.grapple.gr[o].is_some() && !f.balls[1 - o].grabbed {
        grapple::release(f, o, "snake");
    }
}

/// Takes the enemy of `k`, or keeps it: for this step it is at `p`, dazed, and starts nothing of its own.
fn take(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let p = inside(f, p, radius(f, o));
    pluck(f, o);
    quiet(f, o);
    let b = &mut f.balls[o];
    b.held = true;
    b.p = p;
    b.boost = 0.0;
    b.stun = b.stun.max(DAZE);
    let s = &mut f.brain.ophi[k];
    s.hand = Some(p);
    s.fly = None;
    s.top = None;
}

/// Puts the enemy down where it is: it is on its own feet again, heading along `way`. Nothing if it is not in its jaws.
fn put_down(f: &mut Fight, k: usize, way: V2) {
    if f.brain.ophi[k].hand.take().is_none() {
        return;
    }
    let o = 1 - k;
    let v = f.rules.v;
    let p = inside(f, f.balls[o].p, radius(f, o));
    let b = &mut f.balls[o];
    b.held = false;
    b.stun = 0.0;
    b.p = p;
    if geom::norm(way) > 1e-9 {
        b.v = geom::scale(unit(way), v);
    }
}

/// Whether the fight moves fighter `o`'s ball itself now, so that a throw carries it.
fn loose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    !(b.held || b.carried || gone(f, o) || b.air || b.walking || b.walker || b.anc.is_some())
}

/// The boost at which the engine moves fighter `o`'s ball `speed` units a second in its next step.
fn boost_for(f: &Fight, o: usize, speed: f64) -> f64 {
    let b = &f.balls[o];
    let slow = if b.slow > 0.0 { b.slow_mult } else { 1.0 };
    let own = f.rules.v * slow * b.vmul.unwrap_or(1.0);
    let stands = if b.hopper || b.walker { 0.0 } else { 1.0 };
    (speed / own.max(0.1) - stands).max(0.0) * dmath::exp(f.rules.dt / f.rules.knock_t)
}

/// Throws the enemy along `way`, so that it meets the ropes on an eighth, where they slam it. It gives when that is, or
/// nothing if the enemy does not give way. (`t0`: the beat of the throw.)
fn throw(f: &mut Fight, k: usize, way: V2, t0: f64) -> Option<f64> {
    let (o, beat) = (1 - k, f.rules.beat);
    put_down(f, k, way);
    if free(f, o) {
        pluck(f, o);
    }
    if !loose(f, o) {
        f.knock(o, way, 1.4);
        return None;
    }
    let room = to_rope(f, f.balls[o].p, way, radius(f, o));
    let eighth = room / QUICK <= 0.5 * beat;
    let secs = clamp(if eighth { 0.5 } else { 1.0 } * beat, room / SWIFT, room / SLOW);
    let v = f.rules.v;
    f.balls[o].stun = 0.0;
    f.balls[o].v = geom::scale(way, v);
    let t = f.t;
    let pace = &mut f.brain.pacing;
    (pace.slam_armed[o], pace.t_flown[o]) = (true, t);
    let s = &mut f.brain.ophi[k];
    s.t_flung = Some(t);
    s.top = None;
    s.fly = Some(Fly {
        way,
        t0: t,
        t1: t0 + secs,
    });
    Some(t0 + secs)
}

/// Keeps the enemy it has thrown at the pace that has it at the ropes in time. (At the end of a step: whatever makes a
/// fighter hard to knock has had its say.)
fn fly(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(m) = f.brain.ophi[k].fly else {
        return;
    };
    let t = f.t;
    let slammed = f.brain.pacing.t_slam[o] >= m.t0;
    if slammed || f.winner.is_some() || t > m.t1 + 0.1 || !loose(f, o) || f.balls[o].stun > 0.0 {
        f.brain.ophi[k].fly = None;
        if slammed {
            f.balls[o].boost = f.balls[o].boost.min(REBOUND);
        }
        f.brain.pacing.slam_armed[o] = false;
        return;
    }
    let left = to_rope(f, f.balls[o].p, m.way, radius(f, o)) + 0.03;
    let speed = clamp(left / (m.t1 - t).max(f.rules.dt), SLOW, SWIFT + 1.0);
    let v = f.rules.v;
    let boost = boost_for(f, o, speed);
    f.balls[o].v = geom::scale(m.way, v);
    f.balls[o].boost = boost;
}

/// `way` up to `spread` radians to either side: no two throws are quite alike.
fn astray(f: &mut Fight, way: V2, spread: f64) -> V2 {
    turned(way, f.rng.uniform(-spread, spread))
}

/// Moves the enemy `d` further this step, kept inside the ropes (a pull, a nudge, a wall).
fn shift(f: &mut Fight, k: usize, d: V2) {
    let o = 1 - k;
    f.balls[o].p = inside(f, geom::add(f.balls[o].p, d), radius(f, o));
}

/// A hit of `dmg` on the enemy at `at`, a throw of the dice more or less. One in its jaws is hit through its shield; one
/// that is not the `last` of its move leaves the enemy standing.
fn hit(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2, last: bool) -> bool {
    let o = 1 - k;
    let wild = if dmg >= 3.0 { WILD } else { TAME };
    let mut dmg = dmg * TUNE * f.brain.ophi[k].temper * f.rng.uniform(1.0 - wild, 1.0 + wild);
    if !last {
        let b = &f.balls[o];
        let guard = if b.resting { b.guard } else { 1.0 };
        let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * guard;
        if scale > 1e-9 {
            dmg = dmg.min((b.hp - LEFT) / scale);
        }
        if dmg <= 0.0 {
            return false;
        }
    }
    if f.brain.ophi[k].hand.is_none() {
        return f.damage(k, o, dmg, how, at, 0);
    }
    let shield = std::mem::replace(&mut f.balls[o].shield, 0.0);
    let hurt = f.damage(k, o, dmg, how, at, 0);
    f.balls[o].shield = shield;
    // (a heavy hit throws its victim: not out of these jaws)
    f.balls[o].boost = 0.0;
    hurt
}

/// One key more.
fn gain(f: &mut Fight, k: usize, n: i64) {
    let s = &mut f.brain.ophi[k];
    s.keys = (s.keys + n).min(MOST);
    if s.keys >= GROWN && s.skin == Skin::Fits {
        s.skin = Skin::Loose;
    }
}

/// How far its head reaches from its ball: further with every key.
fn reach(f: &Fight, k: usize) -> f64 {
    3.5 + 0.13 * (f.brain.ophi[k].keys - FEWEST) as f64
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.ophi[k].ready {
        return;
    }
    let b = &mut f.balls[k];
    b.hopper = true;
    b.mass = Some(MASS);
    let hp = b.hp;
    let temper = f.rng.uniform(1.0 - TEMPER, 1.0 + TEMPER);
    let side = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let s = &mut f.brain.ophi[k];
    s.ready = true;
    s.temper = temper;
    s.side = side;
    s.hp = hp;
    s.keys = FEWEST;
    s.bar = -1;
}

/// The fighter's beat: its bars count from the fight's first.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    // (in a mirror fight the second snake is a bar behind: they take turns)
    let behind = if k == 1 && on(f, 0) { 4.0 } else { 0.0 };
    let zero = ((t / beat).round() - kb as f64 + behind) * beat;
    f.brain.ophi[k].zero.get_or_insert(zero);
}

/// The time in beats since the fight's first.
fn now(f: &Fight, k: usize) -> Option<f64> {
    let zero = f.brain.ophi[k].zero?;
    Some((f.t - zero) / f.rules.beat + 1e-9)
}

/// Whether bar `n` is its own: in a mirror fight only every other one is.
fn mine(f: &Fight, k: usize, n: i64) -> bool {
    n >= 0 && (!on(f, 1 - k) || n.rem_euclid(2) == 0)
}

/// The time of the beat the fight is on, if a special may start on it: the first of a bar, or a later one of a bar whose
/// first it missed, or any if it has been waiting for [`ANY_BEAT`].
fn may_start(f: &Fight, k: usize) -> Option<f64> {
    let n = now(f, k)?.round() as i64;
    let s = &f.brain.ophi[k];
    let zero = s.zero?;
    let long = s.waits.is_some_and(|t0| f.t + 1e-6 >= t0 + ANY_BEAT * f.rules.beat);
    let may = n.rem_euclid(4) == 0 || s.missed == Some(n.div_euclid(4)) || long;
    may.then_some(zero + n as f64 * f.rules.beat)
}

/// Whether one of its specials has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    (!b.low_done && b.hp < f.rules.low_hp) || b.ready.iter().flatten().any(|&r| f.t + 1e-6 >= r)
}

/// Whether its special `ab` must wait for a later beat (announced only when it starts). They start on the first beat of a
/// bar, one at a time, [`APART`] beats apart (in a mirror fight there is one stage for both snakes), never in the middle
/// of a WHIPLASH, right after a double one, at an enemy with nothing left, while it plays dead or with the ball in somebody
/// else's hands. For the enemy's own special to end, or an attack it has announced to come down, it waits [`PATIENCE`]
/// beats at most.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(slot) = slot_of(&ab.kind) else {
        return false;
    };
    let (o, beat) = (1 - k, f.rules.beat);
    let s = &f.brain.ophi[k];
    let since = |t0: Option<f64>| t0.is_none_or(|t0| f.t + 1e-6 >= t0 + APART * beat);
    let most = PATIENCE[usize::from(slot != Slot::Low)];
    let patient = s.waits.is_none_or(|t0| f.t < t0 + most * beat - 1e-6);
    s.special.is_some()
        || s.whip.is_some()
        || s.doubled
        || f.balls[o].hp <= 0.0
        || matches!(s.dead, Dead::Due | Dead::Since(_))
        || may_start(f, k).is_none()
        || !since(s.t_done)
        || stopped(f, k)
        || stunned(f, k)
        || on(f, o) && (special(f, o) || !since(f.brain.ophi[o].t_done))
        || patient && (moving(f, o) || reaching(f, o) || warned(f, k))
}

/// `fire`'s branch for this form: FORBIDDEN FRUIT ([`fruit`]), SNAKE ([`board`]) and BAD HAIR DAY ([`hair`]); says whether
/// it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(slot) = slot_of(&ab.kind) else {
        return false;
    };
    ready(f, k);
    if special(f, k) || stopped(f, k) {
        // (only the first edition of the ground rules fires a special without asking [`taken`])
        return true;
    }
    stop(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    f.brain.ophi[k].zero.get_or_insert((t / beat).round() * beat);
    let t0 = may_start(f, k).unwrap_or(t);
    let special = match slot {
        Slot::Unlock1 => Special::Fruit(fruit::start(f, k, t0)),
        Slot::Unlock2 => Special::Board(board::start(f, k, t0)),
        Slot::Low => Special::Hair(hair::start(f, k, t0)),
    };
    let s = &mut f.brain.ophi[k];
    s.special = Some(special);
    s.doubled = false;
    true
}

/// A special that began at `t0` is over: the enemy is put down, and the next one of its kind is due `after` beats from
/// `t0`.
fn done(f: &mut Fight, k: usize, t0: f64, slot: Slot, after: f64) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    put_down(f, k, way);
    home(f, k);
    let (t, next) = (f.t, t0 + after * f.rules.beat);
    let s = &mut f.brain.ophi[k];
    s.special = None;
    s.stand = None;
    s.t_done = Some(t);
    s.waits = None;
    if slot != Slot::Low {
        f.balls[k].ready[slot.index()] = Some(next.max(t));
    }
}

/// The WHIPLASH it is in the middle of breaks off: the jaws open, the enemy drops where it is. Whether there was one.
fn stop(f: &mut Fight, k: usize) -> bool {
    if f.brain.ophi[k].whip.take().is_none() {
        return false;
    }
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    put_down(f, k, way);
    f.ev("op_stop", k as i64, vec![]);
    true
}

/// Its ball is out of everybody's reach (Medusa has it), and in the ring again.
fn leave(f: &mut Fight, k: usize) {
    f.brain.ophi[k].away = true;
    f.balls[k].carried = true;
}

fn home(f: &mut Fight, k: usize) {
    if std::mem::take(&mut f.brain.ophi[k].away) {
        f.balls[k].carried = false;
    }
}

/// What a hit of `d` hit points costs fighter `k`: brass gives way, and takes the worst out of the heaviest ones
/// ([`SOFT`]).
pub fn cushioned(f: &Fight, k: usize, d: f64) -> f64 {
    if on(f, k) && d > SOFT {
        SOFT + (d - SOFT) * DENTED
    } else {
        d
    }
}

/// How much of a hit lands on it now.
fn guard(f: &Fight, k: usize) -> f64 {
    let s = &f.brain.ophi[k];
    let x = |t0: f64| (f.t - t0) / f.rules.beat;
    FRAIL
        * match (&s.special, s.dead) {
            (Some(Special::Fruit(_)), _) => fruit::GUARD,
            (Some(Special::Board(_)), _) => board::GUARD,
            (Some(Special::Hair(m)), _) => hair::guard(x(m.t0)),
            (None, Dead::Since(_)) => once::POSSUM,
            _ => s.whip.as_ref().map_or(1.0, |w| w.guard(x(w.t0))),
        }
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    watch(f, k, dt);
    let (t, was, guard) = (f.t, f.brain.ophi[k].boost, guard(f, k));
    let poise = if scratch_floor::is(f, 1 - k) { SLIDES } else { POISE };
    let b = &mut f.balls[k];
    b.resting = true;
    b.guard = guard;
    if b.boost > was + 0.05 {
        b.boost = was.max(b.boost * poise);
    }
    let boost = b.boost;
    let waiting = due(f, k);
    let s = &mut f.brain.ophi[k];
    s.boost = boost;
    (s.foe, s.foe_z) = (0, 0.0);
    if waiting {
        s.waits.get_or_insert(t);
    } else {
        s.waits = None;
    }
    if f.winner.is_none() {
        moult(f, k);
        if special(f, k) {
            perform(f, k, dt);
        } else if stopped(f, k) || stunned(f, k) && !whip::strikes(f, k) {
            whip::broken(f, k);
        } else if !matches!(f.brain.ophi[k].dead, Dead::Since(_)) {
            whip::step(f, k, dt);
        }
    }
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    if geom::norm(to) > 0.2 {
        f.balls[k].th = ang(to);
    }
    pose(f, k);
}

/// The step of the special under way.
fn perform(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let Some(m) = f.brain.ophi[k].special.take() else {
        return;
    };
    // something has taken the enemy out of its jaws
    let torn = f.brain.ophi[k].hand.is_some() && gone(f, o);
    if torn {
        f.brain.ophi[k].hand = None;
        f.balls[o].held = false;
    }
    // nothing dazes it on its own stage, and nothing reaches for its ball
    f.balls[k].stun = 0.0;
    f.balls[k].boost = 0.0;
    if f.tether.balls[o].as_ref().is_some_and(|c| !c.cables.is_empty()) {
        // (nor do a SYNTH's cables hold it: they give way as they do to a hard knock)
        f.balls[k].boost = SNAPS;
    }
    quiet(f, o);
    let next = match m {
        Special::Fruit(m) => fruit::step(f, k, m).map(Special::Fruit),
        Special::Board(m) => board::step(f, k, m, dt).map(Special::Board),
        Special::Hair(m) => hair::step(f, k, m, dt).map(Special::Hair),
    };
    if next.is_some() {
        f.brain.ophi[k].special = next;
    }
}

/// Puts its own ball at `p` for this step of a special. (Not while somebody else has it: it waits for it there, and
/// fetches it back.)
fn stand(f: &mut Fight, k: usize, p: V2) {
    if stopped(f, k) {
        f.brain.ophi[k].stand = None;
        return;
    }
    let p = inside(f, p, radius(f, k) + EDGE);
    let (me, most) = (f.balls[k].p, FETCHES * f.rules.dt);
    let far = dist(me, p);
    let p = if far > most && !f.brain.ophi[k].away {
        between(me, p, most / far)
    } else {
        p
    };
    f.balls[k].p = p;
    f.brain.ophi[k].stand = Some(p);
}

/// The end of a step, before the abilities: whatever else has moved them, the enemy in its jaws is where it has it, one it
/// has thrown flies on, one it draws or pushes about is drawn or pushed, and in a special its ball is where that puts it.
pub fn keep(f: &mut Fight) {
    let dt = f.rules.dt;
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        fly(f, k);
        whip::spin(f, k, dt);
        if f.winner.is_none()
            && let Some(mut m) = f.brain.ophi[k].special.take()
        {
            match &mut m {
                Special::Fruit(m) => fruit::keep(f, k, m, dt),
                Special::Board(m) => board::keep(f, k, m, dt),
                Special::Hair(m) => hair::keep(f, k, m, dt),
            }
            f.brain.ophi[k].special = Some(m);
        }
        if let Some(p) = f.brain.ophi[k].hand
            && f.balls[1 - k].held
        {
            f.balls[1 - k].p = p;
            f.brain.ophi[k].held += dt;
        }
        if let Some(p) = f.brain.ophi[k].stand
            && !stopped(f, k)
        {
            f.balls[k].p = p;
        }
    }
}

/// What it is doing, for the picture: 0 it rests, 1 WHIPLASH, 2 FORBIDDEN FRUIT, 3 SNAKE, 4 BAD HAIR DAY, 5 its ball is in
/// somebody else's hands, 6 it plays dead.
fn mode(f: &Fight, k: usize) -> i64 {
    let s = &f.brain.ophi[k];
    match s.special {
        // (a special goes on without the ball)
        Some(Special::Fruit(_)) => 2,
        Some(Special::Board(_)) => 3,
        Some(Special::Hair(_)) => 4,
        None if stopped(f, k) => 5,
        None if matches!(s.dead, Dead::Since(_)) => 6,
        None => i64::from(s.whip.is_some()),
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t + 1e-9 < f.brain.ophi[k].t_pose {
        return;
    }
    let what = mode(f, k);
    let flying = f.balls[1 - k].boost > super::STAGGER;
    let beat = f.rules.beat;
    let s = &mut f.brain.ophi[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-6;
    if s.foe == 0 && s.top.is_some() {
        s.foe = 3;
    } else if s.foe == 0 && (s.fly.is_some() || flying && s.t_flung.is_some_and(|t0| t < t0 + 2.0 * beat)) {
        // (off a crack it flies until it has its feet again)
        s.foe = 2;
    }
    let data = vec![iv(what), iv(s.keys), iv(s.foe), fv(s.foe_z)];
    f.ev("op_pose", k as i64, data);
}

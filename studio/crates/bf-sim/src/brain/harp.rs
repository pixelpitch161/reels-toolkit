//! HARP, form 2 (the rework, `docs/studio/2026-12-23-harp-rework-design.md`): a harp seal that balances the harp's
//! glass ball on its nose. Its place in the fight is the point on the floor under that nose, also while the ball is up:
//! how high anything is, only the picture knows.
//!
//! Its standard attack is **GLISSANDO** ([`glissando`]), one bar: it slides at the enemy, tosses its ball up, slaps the
//! enemy with its tail and has the ball back on its nose. Every slap that lands is paid with a fish ([`State::fish`]);
//! from [`RALLY`] fish on the enemy comes back from the ropes for a second slap. A hard hit while the ball is up costs
//! it a fish (HIC!). Its specials: HARP SEAL ([`strings`]: it bends into a harp and fires the enemy from corner post to
//! corner post), SEALED ([`letter`]: it folds the ring into an envelope with the enemy in it) and ORCA-STRA ([`orca`]:
//! it pays an orca with all its fish).
//!
//! It is a hopper (`Ball::hopper`: the engine never walks it, it only slides when knocked), and it is heavy. Its
//! specials start on the first beat of a bar, one at a time, and the enemy is only ever taken in one way ([`take`]) and
//! put down in one way ([`put_down`]).
//!
//! Events: `hp_pose` (30 a second: what it is doing ([`mode`]), which way its nose points, fish, what the enemy is doing
//! ([`State::foe`]), its height), `hp_stop` (what it was doing breaks off); the others are in the moves' own modules.
//! Form 1 (the strings on the floor, `kinds::trap`) is left as it was.

use bf_core::dmath;
use bf_core::event::Value;

use super::tells::Shape;
use super::{clamp, contralto, unit, voice};
use crate::ball::Slot;
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::{drill, grapple, tiptoe, walk};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod glissando;
pub mod letter;
pub mod orca;
pub mod strings;
#[cfg(test)]
mod tests;

/// This form's number in a fight's `forms`.
pub const FORM: i64 = 2;
/// The fighter.
const NAME: &str = "HARP";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame); and toward the camera.
const U: V2 = [S2, -S2];
const D: V2 = [S2, S2];

/// Every hit of its own is this times the design's numbers, and every hit on it counts [`FRAIL`] times (the balance).
const TUNE: f64 = 1.9;
const FRAIL: f64 = 1.9;
/// How differently it hits: a heavy hit is up to this much more or less, a light one that.
const WILD: f64 = 0.5;
const TAME: f64 = 0.35;
/// Its blubber: of what a single hit has over [`SOFT`] hit points, this much is lost in it.
const BLUBBER: f64 = 0.8;
const SOFT: f64 = 6.0;
/// How hungry it is today: its hits in a whole fight are up to this much more or less.
const APPETITE: f64 = 0.3;
/// It is heavy: how much of a knock reaches it, and how much in the bar after a HIC.
const POISE: f64 = 0.5;
const BRACED: f64 = 0.15;
const MASS: f64 = 1.6;
/// The fish it can hold; how many it takes for the rally.
const MOST: i64 = 8;
const RALLY: i64 = 4;
/// A hard hit: this many hit points within this many beats.
const HARD: f64 = 4.0;
const HARD_IN: f64 = 0.5;
/// Beats between two specials (of either side in a mirror fight); the longest ORCA-STRA waits for the enemy's to end, and
/// the other two; and after how many of them a special may start on any beat, not only on the first of a bar.
const APART: f64 = 4.0;
const PATIENCE: [f64; 2] = [8.0, 16.0];
const ANY_BEAT: f64 = 6.0;
/// Beats from the start of a special to its next: HARP SEAL and SEALED; and after a HARP SEAL that caught nothing, or one
/// that something broke off.
const AGAIN: [f64; 2] = [24.0, 32.0];
const SOON: f64 = 8.0;
/// Seconds of daze a held enemy is given each step (so it ends just after it is let go).
const DAZE: f64 = 0.05;
/// What a special leaves an enemy before its last hit.
const LEFT: f64 = 0.4;
/// Radians a second it turns to face the enemy.
const TURN: f64 = 9.0;
/// How near the ropes the middle of its ball comes, beyond its radius.
const EDGE: f64 = 0.05;

/// A special under way.
#[derive(Clone, Debug)]
enum Special {
    Strings(strings::Strings),
    Letter(letter::Letter),
    Orca(orca::Orca),
}

/// What a HARP of this form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// How hard all its hits are in this fight ([`APPETITE`]).
    hungry: f64,
    /// When the fight's first beat was: its bars count from there.
    zero: Option<f64>,
    /// The fish in its belly, and when those in the air are eaten.
    pub fish: i64,
    meals: Vec<f64>,
    /// Which way its nose points; which way a move wants it to (`None`: at the enemy).
    th: f64,
    look: Option<f64>,
    /// The bar it last started a GLISSANDO in, and the last one whose first beat it missed, in somebody else's hands or
    /// dazed: in that one it starts on a later beat (a CELLO grabs on the first beat of every bar).
    bar: i64,
    missed: Option<i64>,
    slap: Option<glissando::Slap>,
    special: Option<Special>,
    /// When its last special ended, and since when one has been waiting.
    t_done: Option<f64>,
    waits: Option<f64>,
    /// Whether SEALED has been seen (until then it goes first).
    sealed: bool,
    /// Where the enemy in its hand is, and where a special has the seal itself.
    hand: Option<V2>,
    stand: Option<V2>,
    /// What the enemy is doing, for the picture (0 its own thing, 1 flying off a slap, 2 in the strings, 3 shot off
    /// them, 4 under the flaps, 5 in the envelope, 6 away in the letter, 7 on the bulge, 8 on the orca's nose, 9 tossed),
    /// its height, and when it was last thrown.
    foe: i64,
    foe_z: f64,
    t_flung: Option<f64>,
    /// Its boost a step ago; until when it digs in.
    boost: f64,
    braced: f64,
    /// Its hit points a step ago, what it lost lately (when, how much), when it was last slammed into the ropes.
    hp: f64,
    lost: Vec<(f64, f64)>,
    t_slam: f64,
    t_pose: f64,
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

pub(super) fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

pub(super) fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(super) fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Quick at first, slow at the end.
pub(super) fn ease_out(u: f64) -> f64 {
    let v = 1.0 - clamp(u, 0.0, 1.0);
    1.0 - v * v
}

pub(super) fn between(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

pub(super) fn dist(a: V2, b: V2) -> f64 {
    geom::norm(geom::sub(a, b))
}

/// `p` kept `m` inside the ropes, wherever they are now (the SOPRILLO SAX shrinks the ring).
pub(super) fn inside(f: &Fight, p: V2, m: f64) -> V2 {
    let lim = (f.rules.a - m).max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How far it is from `p` along `w` until a ball's middle is at the ropes.
pub(super) fn to_rope(f: &Fight, p: V2, w: V2, r: f64) -> f64 {
    let lim = f.rules.a - r;
    let mut far = f64::MAX;
    for ax in 0..2 {
        if w[ax].abs() > 1e-9 {
            far = far.min((lim.copysign(w[ax]) - p[ax]) / w[ax]);
        }
    }
    far.max(0.0)
}

/// Whether fighter `k` is a HARP in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && slot_of(kind).is_some()
}

/// Which of its specials has this kind: the roster's PLUCK, ANGEL WINGS and 47 STRINGS, whose places HARP SEAL, SEALED
/// and ORCA-STRA took.
fn slot_of(kind: &AbilityKind) -> Option<Slot> {
    match kind {
        AbilityKind::Arc => Some(Slot::Unlock1),
        AbilityKind::Shield => Some(Slot::Unlock2),
        AbilityKind::Wave => Some(Slot::Low),
        _ => None,
    }
}

/// Whether a special of fighter `k`'s is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    f.brain.harp[k].special.is_some()
}

/// Whether HARP `k` is in the middle of a special: its enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && special(f, k)
}

/// Whether something else has hold of fighter `k`'s ball (swallowed, grabbed, pinned, carried off, in pieces,
/// rewinding): the seal can do nothing.
fn stopped(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.carried || gone(f, k)
}

/// Whether fighter `o` is out of anybody's hands: in somebody's arms, in pieces, rewinding, or off the floor in a move of
/// its own.
pub(super) fn gone(f: &Fight, o: usize) -> bool {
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
    // (a CONTRA-ALTO CLARINET that sits on its chain's end can be lifted off it)
    let feet = b.air || b.walking || b.walker && !contralto::on(f, o);
    !(b.held || b.carried || gone(f, o) || feet && !steps(f, o) || b.anc.is_some() || moving(f, o))
}

/// Whether fighter `o` is in the middle of a move of its own that takes its body along: taken now, it would be in two
/// places.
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
        || contralto::special(&b.contralto[o])
        || super::cimbasso::busy(f, o)
        || super::bflute::busy(f, o)
        || super::btrombone::busy(f, o)
        || super::trumpet::busy(f, o)
        || super::piano::special(f, o)
        || super::bclar::busy(f, o)
        || super::accordion::busy(f, o)
        || super::flugel::busy(f, o)
        || super::btrumpet::charge::busy(&b.btrumpet[o])
        || super::btrumpet::anvil::busy(&b.btrumpet[o])
        || super::alto_clarinet::special(f, o)
        || super::sarrus::busy(&b.sarrus[o])
        || super::glockenspiel::special(f, o)
        || super::boboe::special(f, o)
        || super::vibraphone::holds(f, o)
        || super::electric::busy(f, o)
        || super::marimba::busy(f, o)
        || special(f, o)
}

/// Whether enemy `o` is already reaching for the ball: a breath being drawn, a rush, a hold.
pub(super) fn reaching(f: &Fight, o: usize) -> bool {
    f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Whether the enemy has announced an attack that is still to come down where fighter `k` is.
pub(super) fn warned(f: &Fight, k: usize) -> bool {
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
pub(super) fn steps(f: &Fight, o: usize) -> bool {
    (tiptoe::is(f, o) || walk::is(f, o) || drill::is(f, o) || voice::on(f, o)) && f.stampede.stamp[o].is_none()
}

/// Takes fighter `o` out of the hop or the step it is in, so that it stays where it is put.
pub(super) fn pluck(f: &mut Fight, o: usize) {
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

/// A TUBA's breath and a CELLO's rush stop: in the seal's hands, and in the middle of its specials, nobody reaches for
/// anything. (What they have already caught is theirs until they let go.)
fn quiet(f: &mut Fight, o: usize) {
    if f.swallow.sw[o].as_ref().is_some_and(|s| !s.caught) {
        f.swallow.sw[o] = None;
    }
    if f.grapple.gr[o].is_some() && !f.balls[1 - o].grabbed {
        grapple::release(f, o, "harp");
    }
}

/// Fighter `o` stands and stares for this step (at a harp with a face, a folding ring, a fin): it starts nothing now.
fn stares(f: &mut Fight, o: usize) {
    if !gone(f, o) && !f.balls[o].held && !f.balls[o].carried {
        f.balls[o].stun = f.balls[o].stun.max(DAZE);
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
    f.brain.harp[k].hand = Some(p);
}

/// Puts the enemy down where it is: the fight moves it again, along `way`, with the knockback boost `boost`. Nothing if it
/// is not in the seal's hands.
fn put_down(f: &mut Fight, k: usize, way: V2, boost: f64) {
    if f.brain.harp[k].hand.take().is_none() {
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
    b.boost = b.boost.max(boost);
    if boost > super::STAGGER {
        f.brain.harp[k].t_flung = Some(f.t);
        super::pacing::flung(f, o);
    }
}

/// Throws the enemy, which is on its own feet, along `way` with knock `kk`.
fn fling(f: &mut Fight, k: usize, way: V2, kk: f64) {
    let o = 1 - k;
    let v = f.rules.v;
    if free(f, o) {
        pluck(f, o);
        f.balls[o].v = geom::scale(way, v);
        f.balls[o].stun = 0.0;
    }
    f.knock(o, way, kk);
    f.brain.harp[k].t_flung = Some(f.t);
}

/// `way` up to `spread` radians to either side: no two throws are quite alike.
fn astray(f: &mut Fight, way: V2, spread: f64) -> V2 {
    dirv(ang(way) + f.rng.uniform(-spread, spread))
}

/// A hit of `dmg` on the enemy at `at`, a throw of the dice more or less. One in its hand is hit through its shield; a
/// special's hit that is not its `last` leaves it standing.
fn hit(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2, last: bool) -> bool {
    let o = 1 - k;
    let wild = if dmg >= 4.0 { WILD } else { TAME };
    let mut dmg = dmg * TUNE * f.brain.harp[k].hungry * f.rng.uniform(1.0 - wild, 1.0 + wild);
    if !last {
        let b = &f.balls[o];
        let scale =
            f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
        if scale > 1e-9 {
            dmg = dmg.min((b.hp - LEFT) / scale);
        }
        if dmg <= 0.0 {
            return false;
        }
    }
    if f.brain.harp[k].hand.is_none() {
        return f.damage(k, o, dmg, how, at, 0);
    }
    let shield = std::mem::replace(&mut f.balls[o].shield, 0.0);
    let hurt = f.damage(k, o, dmg, how, at, 0);
    f.balls[o].shield = shield;
    // (a heavy hit throws its victim: not out of these hands)
    f.balls[o].boost = 0.0;
    hurt
}

/// The enemy, in its hand, meets the ropes: the slam everybody else gets from a flight into them.
fn slam(f: &mut Fight, k: usize, dmg: f64, at: V2) {
    let o = 1 - k;
    if hit(f, k, dmg, "rope_slam", at, false) {
        f.brain.pacing.t_slam[o] = f.t;
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
}

/// The enemy's shots, which would fly on into a floor that is no longer there, are gone.
fn clear(f: &mut Fight, k: usize) {
    let mask: Vec<bool> = f.keys.iter().map(|key| key.own == 1 - k).collect();
    f.kill_keys(&mask, "cleared", k as i64);
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.harp[k].ready {
        return;
    }
    let th = ang(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let b = &mut f.balls[k];
    b.hopper = true;
    b.mass = Some(MASS);
    let hp = b.hp;
    let hungry = f.rng.uniform(1.0 - APPETITE, 1.0 + APPETITE);
    let s = &mut f.brain.harp[k];
    s.ready = true;
    s.hungry = hungry;
    s.th = th;
    s.hp = hp;
    s.bar = -1;
    s.t_slam = f64::NEG_INFINITY;
}

/// The fighter's beat: its bars count from the fight's first.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    // (in a mirror fight the second seal is half a bar behind: they take turns)
    let behind = if k == 1 && on(f, 0) { 2.0 } else { 0.0 };
    let zero = ((t / beat).round() - kb as f64 + behind) * beat;
    f.brain.harp[k].zero.get_or_insert(zero);
}

/// The time in beats since the fight's first.
fn now(f: &Fight, k: usize) -> Option<f64> {
    let zero = f.brain.harp[k].zero?;
    Some((f.t - zero) / f.rules.beat + 1e-9)
}

/// The time of the beat the fight is on, if a special may start on it: the first of a bar, or a later one of a bar whose
/// first it missed, or any if it has been waiting for [`ANY_BEAT`].
fn may_start(f: &Fight, k: usize) -> Option<f64> {
    let n = now(f, k)?.round() as i64;
    let s = &f.brain.harp[k];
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
/// bar, one at a time, [`APART`] beats apart (in a mirror fight there is one stage for both seals), never in the middle
/// of a slap or with the ball in somebody else's hands. For the enemy's own special to end, or an attack it has announced
/// to come down, it waits [`PATIENCE`] beats at most: while ORCA-STRA waits, the others wait too.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(slot) = slot_of(&ab.kind) else {
        return false;
    };
    let (o, beat) = (1 - k, f.rules.beat);
    let s = &f.brain.harp[k];
    let since = |t0: Option<f64>| t0.is_none_or(|t0| f.t + 1e-6 >= t0 + APART * beat);
    let sealed_first =
        slot == Slot::Unlock1 && !s.sealed && f.balls[k].ready[Slot::Unlock2.index()].is_some_and(|r| f.t + 1e-6 >= r);
    let most = PATIENCE[usize::from(slot != Slot::Low)];
    let patient = s.waits.is_none_or(|t0| f.t < t0 + most * beat - 1e-6);
    s.special.is_some()
        || s.slap.is_some()
        || may_start(f, k).is_none()
        || !since(s.t_done)
        || sealed_first
        || stopped(f, k)
        || stunned(f, k)
        || on(f, o) && (special(f, o) || !since(f.brain.harp[o].t_done))
        || patient && (moving(f, o) || reaching(f, o) || warned(f, k))
}

/// `fire`'s branch for this form: HARP SEAL ([`strings`]), SEALED ([`letter`]) and ORCA-STRA ([`orca`]); says whether it
/// took it.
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
    f.brain.harp[k].zero.get_or_insert((t / beat).round() * beat);
    let t0 = may_start(f, k).unwrap_or(t);
    let special = match slot {
        Slot::Unlock1 => Special::Strings(strings::start(f, k, t0)),
        Slot::Unlock2 => Special::Letter(letter::start(f, k, t0)),
        Slot::Low => Special::Orca(orca::start(f, k, t0)),
    };
    f.brain.harp[k].special = Some(special);
    true
}

/// A special that began at `t0` is over: the enemy is put down, and the next one of its kind is due `after` beats from
/// `t0`.
fn done(f: &mut Fight, k: usize, t0: f64, slot: Slot, after: f64) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    put_down(f, k, way, 0.0);
    let (t, next) = (f.t, t0 + after * f.rules.beat);
    let s = &mut f.brain.harp[k];
    s.special = None;
    s.stand = None;
    s.look = None;
    s.t_done = Some(t);
    s.waits = None;
    if slot != Slot::Low {
        f.balls[k].ready[slot.index()] = Some(next.max(t));
    }
}

/// The GLISSANDO it is in the middle of breaks off: the ball lands on its nose, the enemy drops where it is.
fn stop(f: &mut Fight, k: usize) {
    if f.brain.harp[k].slap.take().is_some() {
        let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        put_down(f, k, way, 0.0);
        f.brain.harp[k].look = None;
        f.ev("hp_stop", k as i64, vec![]);
    }
}

/// A fish leaves the stands now and is eaten at `t1`.
fn pay(f: &mut Fight, k: usize, t1: f64) {
    let t = f.t;
    let s = &mut f.brain.harp[k];
    s.meals.push(t1);
    let after = (s.fish + s.meals.len() as i64).min(MOST);
    f.ev("hp_fish", k as i64, vec![fv(t), fv(t1), iv(after)]);
}

/// Whether it has just been hit hard: [`HARD`] hit points within [`HARD_IN`] beats, or a slam into the ropes.
fn wear(f: &mut Fight, k: usize) -> bool {
    let (t, span) = (f.t, HARD_IN * f.rules.beat);
    let hp = f.balls[k].hp;
    let slam = f.brain.pacing.t_slam[k];
    let s = &mut f.brain.harp[k];
    if s.hp > hp {
        s.lost.push((t, s.hp - hp));
    }
    s.hp = hp;
    s.lost.retain(|&(t0, _)| t0 + span >= t);
    let slammed = slam > s.t_slam;
    s.t_slam = slam.max(s.t_slam);
    slammed || s.lost.iter().map(|x| x.1).sum::<f64>() >= HARD
}

/// What a hit of `d` hit points costs fighter `k`: its blubber takes the sting out of the heavy ones ([`BLUBBER`]).
pub fn cushioned(f: &Fight, k: usize, d: f64) -> f64 {
    if on(f, k) && d > SOFT {
        SOFT + (d - SOFT) * (1.0 - BLUBBER)
    } else {
        d
    }
}

/// How much of a hit lands on it now.
fn guard(f: &Fight, k: usize) -> f64 {
    match &f.brain.harp[k].special {
        Some(Special::Letter(m)) => letter::guard(m, f.t, f.rules.beat),
        Some(Special::Orca(m)) => orca::guard(m, f.t, f.rules.beat),
        _ => FRAIL,
    }
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let t = f.t;
    let hard = wear(f, k);
    let part = if t < f.brain.harp[k].braced { BRACED } else { POISE };
    let (was, guard) = (f.brain.harp[k].boost, guard(f, k));
    let b = &mut f.balls[k];
    b.resting = true;
    b.guard = guard;
    if b.boost > was + 0.05 {
        b.boost = was.max(b.boost * part);
    }
    let boost = b.boost;
    let waiting = due(f, k);
    let s = &mut f.brain.harp[k];
    s.boost = boost;
    (s.foe, s.foe_z) = (0, 0.0);
    let eaten = s.meals.iter().filter(|&&t1| t + 1e-9 >= t1).count() as i64;
    s.meals.retain(|&t1| t + 1e-9 < t1);
    s.fish = (s.fish + eaten).min(MOST);
    if waiting {
        s.waits.get_or_insert(t);
    } else {
        s.waits = None;
    }
    if f.winner.is_none() {
        if special(f, k) {
            perform(f, k, dt);
        } else if stopped(f, k) || stunned(f, k) {
            stop(f, k);
            if let Some(x) = now(f, k)
                && x.rem_euclid(4.0) < glissando::LATE
            {
                f.brain.harp[k].missed = Some((x / 4.0).floor() as i64);
            }
        } else {
            glissando::step(f, k, dt, hard);
        }
    }
    // it faces the enemy, or whatever way a move of its own turns it
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let s = &mut f.brain.harp[k];
    s.th = match s.look {
        Some(a) => a,
        None if geom::norm(to) > 0.2 => {
            let d = geom::wrap(ang(to) - s.th);
            s.th + clamp(d, -TURN * dt, TURN * dt)
        }
        None => s.th,
    };
    s.th = geom::wrap(s.th);
    f.balls[k].th = s.th;
    pose(f, k);
}

/// The step of the special under way.
fn perform(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let Some(m) = f.brain.harp[k].special.take() else {
        return;
    };
    // something has taken the enemy out of its hands
    let torn = f.brain.harp[k].hand.is_some() && gone(f, o);
    // nothing dazes it on its own stage, and nothing reaches for its ball
    f.balls[k].stun = 0.0;
    f.balls[k].boost = 0.0;
    quiet(f, o);
    let next = match m {
        Special::Strings(m) => strings::step(f, k, m, dt, torn).map(Special::Strings),
        Special::Letter(m) => letter::step(f, k, m, dt, torn).map(Special::Letter),
        Special::Orca(m) => orca::step(f, k, m, torn).map(Special::Orca),
    };
    if next.is_some() {
        f.brain.harp[k].special = next;
    }
}

/// Puts the seal itself at `p` for this step of a special. (Not while somebody else has its ball: it waits for it there.)
fn stand(f: &mut Fight, k: usize, p: V2) {
    if stopped(f, k) {
        f.brain.harp[k].stand = None;
        return;
    }
    let p = inside(f, p, radius(f, k) + EDGE);
    f.balls[k].p = p;
    f.brain.harp[k].stand = Some(p);
}

/// The end of a step, before the abilities: whatever else has moved them, the enemy in its hand is where it has it, and in
/// a special the seal is where that puts it.
pub fn keep(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some(p) = f.brain.harp[k].hand
            && f.balls[1 - k].held
        {
            f.balls[1 - k].p = p;
        }
        if let Some(p) = f.brain.harp[k].stand
            && !stopped(f, k)
        {
            f.balls[k].p = p;
        }
    }
}

/// What it is doing, for the picture: 0 it rests, 1 GLISSANDO, 2 HARP SEAL, 3 SEALED, 4 ORCA-STRA, 5 its ball is in
/// somebody else's hands.
fn mode(f: &Fight, k: usize) -> i64 {
    let s = &f.brain.harp[k];
    match s.special {
        // (a special goes on without the ball: the ice does not wait for it)
        Some(Special::Strings(_)) => 2,
        Some(Special::Letter(_)) => 3,
        Some(Special::Orca(_)) => 4,
        None if stopped(f, k) => 5,
        None => i64::from(s.slap.is_some()),
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t + 1e-9 < f.brain.harp[k].t_pose {
        return;
    }
    let what = mode(f, k);
    // an enemy off a slap flies until it has its feet again
    let flying = f.balls[1 - k].boost > super::STAGGER;
    let beat = f.rules.beat;
    let s = &mut f.brain.harp[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-6;
    if s.foe == 0 && flying && s.t_flung.is_some_and(|t0| t < t0 + 2.0 * beat) {
        s.foe = 1;
    }
    let data = vec![iv(what), fv(s.th), iv(s.fish), iv(s.foe), fv(s.foe_z)];
    f.ev("hp_pose", k as i64, data);
}

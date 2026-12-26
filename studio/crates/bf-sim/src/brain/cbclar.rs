//! CONTRABASS CLARINET, form 2 (the rework, `docs/studio/2026-12-23-contrabass-clarinet-rework-design.md`): a stubborn
//! little tugboat with the deepest horn there is. From its stern a tow rope runs over the far corner post ([`post`]) into a
//! bank of fog, and something in there has lights.
//!
//! Its standard attack is **TUG LIFE** ([`shove`]), one bar: one, two or three toots say which way it will go, it shoves the
//! enemy with the tyre on its bow until its rope is out, and stops dead; the enemy does not. Every shove that lands hauls
//! the thing in the fog a step nearer ([`State::steps`]). Its specials: OH BUOY ([`mine`]: what comes down the rope is a sea
//! mine, and nobody wants to be the fourth to touch it), SHIP AHOY ([`kraken`]: the lights in the fog blink) and BIGGER BOAT
//! ([`liner`]: they were only the bridge).
//!
//! It is a hopper (`Ball::hopper`: the engine never walks it, it only slides when knocked) that steers like a boat: it goes
//! where its bow points ([`sail`]), but for the rope's yanks and full astern. Its specials start on the first beat of a bar,
//! one at a time, and the enemy is only ever taken in one way ([`take`]) and put down in one way ([`put_down`]).
//!
//! Events: `kc_pose` (30 a second: what it does ([`mode`]), its heading, its speed (below 0: astern), the steps, what the
//! enemy does ([`State::foe`]), how high it is and how far it has turned, how slack the rope is), `kc_stop` (the shove
//! breaks off), `kc_toot` (how many, when); the others are in the moves' own modules. Form 1 (the FOGHORN,
//! `kinds::foghorn`) is left as it was.

use super::harp::{
    ang, between, dirv, dist, ease_out, fv, gone, inside, iv, pluck, reaching, smooth, steps, to_rope, warned,
};
use super::{clamp, contralto, unit};
use crate::ball::Slot;
use crate::fight::{Fight, radius, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod kraken;
pub mod liner;
pub mod mine;
pub mod shove;
#[cfg(test)]
mod tests;

/// This form's number in a fight's `forms`.
pub const FORM: i64 = 2;
/// The fighter.
pub const NAME: &str = "CONTRABASS CLARINET";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame); and toward the camera.
const U: V2 = [S2, -S2];
const D: V2 = [S2, S2];

/// Every hit of its own is this times the design's numbers, and every hit on it counts [`FRAIL`] times (the balance).
const TUNE: f64 = 2.15;
const FRAIL: f64 = 1.75;
/// How differently it hits: a heavy hit is up to this much more or less, a light one that; and all the hits of a fight.
const WILD: f64 = 0.45;
const TAME: f64 = 0.3;
const WEATHER: f64 = 0.3;
/// It is heavy: how much of a knock reaches it, and how much in the bar after a spin.
const POISE: f64 = 0.45;
const BRACED: f64 = 0.15;
const MASS: f64 = 1.7;
/// The steps the thing in the fog can take.
pub const MOST: i64 = 6;
/// A hard hit: this many hit points within this many beats.
const HARD: f64 = 5.0;
const HARD_IN: f64 = 0.5;
/// Beats between two specials (of either side in a mirror fight); the longest BIGGER BOAT waits for the enemy's to end, and
/// the other two; and after how many of them a special may start on any beat, not only on the first of a bar.
const APART: f64 = 4.0;
const PATIENCE: [f64; 2] = [8.0, 16.0];
const ANY_BEAT: f64 = 6.0;
/// Beats from the start of a special to its next: OH BUOY and SHIP AHOY; and after one that came to nothing.
const AGAIN: [f64; 2] = [24.0, 32.0];
const SOON: f64 = 10.0;
/// Seconds of daze a held enemy is given each step (so it ends just after it is let go).
const DAZE: f64 = 0.05;
/// What a special leaves an enemy before its last hit.
const LEFT: f64 = 0.4;
/// From the middle of its ball to the front of its tyre, and to its stern, where the rope is.
pub const BOW: f64 = 1.3;
pub const STERN: f64 = 1.1;
/// Radians a second it turns at most; how fast it sails (units a second) when it has nowhere to be, and how fast its
/// speed changes.
const RUDDER: f64 = 6.5;
const CRUISE: f64 = 3.4;
const IDLE: f64 = 0.7;
const ENGINE: f64 = 14.0;
/// How near the ropes the middle of its ball comes, beyond its radius.
const EDGE: f64 = 0.1;
/// The furthest it goes in one step of a special, whoever has pushed or carried it off.
const STRIDE: f64 = 0.12;
/// Beats a heave takes, how far it gets each time, and how near the post and how far from it it stands for one.
const HEAVES: f64 = 2.0;
const HEAVE: f64 = 0.32;
const HAUL: (f64, f64) = (2.1, 5.2);

/// A special under way.
#[derive(Clone, Debug)]
enum Special {
    Mine(mine::Mine),
    Kraken(kraken::Kraken),
    Liner(liner::Liner),
}

/// A flight of the enemy's that it is in hand for: off the tyre into the ropes, over a rope that snapped straight, off a
/// column of water.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
    high: f64,
    /// What the enemy does meanwhile ([`State::foe`]), and how far it turns.
    foe: i64,
    turns: f64,
    /// What the ropes at its end cost it (0: it comes down on the floor), and its boost after it.
    slam: f64,
    boost: f64,
}

/// What a CONTRABASS CLARINET of this form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// How hard all its hits are in this fight ([`WEATHER`]).
    weather: f64,
    /// When the fight's first beat was: its bars count from there.
    zero: Option<f64>,
    /// How many steps the thing in the fog has taken.
    pub steps: i64,
    /// Where its bow points, its speed along that, and which way a move wants it (`None`: where it sails).
    th: f64,
    v: f64,
    look: Option<f64>,
    /// On which side of the enemy it means to come round (1: its right one, seen from the post).
    side: f64,
    /// The bar it last started a shove in, and the last one whose first beat it missed, in somebody else's hands or dazed.
    bar: i64,
    missed: Option<i64>,
    shove: Option<shove::Shove>,
    /// Whether its last shove was the one with three toots.
    astern: bool,
    special: Option<Special>,
    /// When its last special ended, and since when one has been waiting.
    t_done: Option<f64>,
    waits: Option<f64>,
    /// How often OH BUOY and SHIP AHOY have come.
    came: [i64; 2],
    /// Where the enemy in its hand is, where a special has the tug itself, how far that is off its place, and the enemy's
    /// flight.
    hand: Option<V2>,
    stand: Option<V2>,
    off: V2,
    flight: Option<Flight>,
    /// What the enemy is doing, for the picture (0 its own thing, 1 on the tyre, 2 flying off it, 3 flipped by the rope, 4 in an
    /// arm of the kraken, 5 flung by it, 6 blown up by the mine, 7 running at the ship, 8 flat on its stem, 9 under the
    /// anchor), its height, and how far it has turned (radians).
    foe: i64,
    foe_z: f64,
    foe_turn: f64,
    /// How slack the rope is (0 a bar, 1 lying about).
    slack: f64,
    /// Its boost a step ago; until when it digs in.
    boost: f64,
    braced: f64,
    /// Its hit points a step ago, what it lost lately (when, how much), when it was last slammed into the ropes.
    hp: f64,
    lost: Vec<(f64, f64)>,
    t_slam: f64,
    t_pose: f64,
    /// Seconds the enemy has been in its hand, for the tests.
    pub held: f64,
}

/// The far corner post, over which its rope runs, wherever the ropes are now.
fn post(f: &Fight) -> V2 {
    [-f.rules.a, -f.rules.a]
}

/// `v` turned by `a` radians (to the right, as the screen shows it, if `a` is above 0).
fn rot(v: V2, a: f64) -> V2 {
    let c = dirv(a);
    [c[0] * v[0] - c[1] * v[1], c[1] * v[0] + c[0] * v[1]]
}

/// How far `b` lies to the right of the way `a`.
fn right_of(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// Whether fighter `k` is a CONTRABASS CLARINET in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && slot_of(kind).is_some()
}

/// Which of its specials has this kind: the roster's FOG BANK, MOTORBOAT and SHIP'S HORN, whose places OH BUOY, SHIP AHOY
/// and BIGGER BOAT took.
fn slot_of(kind: &AbilityKind) -> Option<Slot> {
    match kind {
        AbilityKind::Shield => Some(Slot::Unlock1),
        AbilityKind::Haste => Some(Slot::Unlock2),
        AbilityKind::Beam => Some(Slot::Low),
        _ => None,
    }
}

/// Whether a special of fighter `k`'s is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    f.brain.cbclar[k].special.is_some()
}

/// Whether CONTRABASS CLARINET `k` is in the middle of a special or has the enemy on its tyre: the enemy's own specials
/// wait (one that began there would have it in two places).
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && (special(f, k) || f.brain.cbclar[k].hand.is_some())
}

/// Whether something else has hold of fighter `k`'s ball (swallowed, grabbed, pinned, carried off, in pieces,
/// rewinding): the tug can do nothing.
fn stopped(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.carried || gone(f, k)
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
fn moving(f: &Fight, o: usize) -> bool {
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
        || super::btrumpet::charge::busy(&b.btrumpet[o])
        || super::btrumpet::anvil::busy(&b.btrumpet[o])
        || super::alto_clarinet::special(f, o)
        || super::sarrus::busy(&b.sarrus[o])
        || super::glockenspiel::special(f, o)
        || super::boboe::special(f, o)
        || super::vibraphone::holds(f, o)
        || super::harp::special(f, o)
        || super::cfagott::special(f, o)
        || super::cello::busy(f, o)
        || super::bdrum::special(f, o)
        || super::baritone::holds(f, o)
        || super::tenor::holds(f, o)
        || super::timpani::busy(f, o)
        || super::acoustic::holds(f, o)
        || super::trombone::busy(f, o)
        || super::piano::special(f, o)
        || super::marimba::busy(f, o)
        || special(f, o)
}

/// A TUBA's breath and a CELLO's rush stop: in the tug's hands, and in the middle of its specials, nobody reaches for
/// anything. (What they have already caught is theirs until they let go.)
fn quiet(f: &mut Fight, o: usize) {
    if f.swallow.sw[o].as_ref().is_some_and(|s| !s.caught) {
        f.swallow.sw[o] = None;
    }
    if f.grapple.gr[o].is_some() && !f.balls[1 - o].grabbed {
        grapple::release(f, o, "tug");
    }
}

/// Fighter `o` stands and stares for this step (at two lights that blink, at a bow as high as a house).
fn stares(f: &mut Fight, o: usize) {
    if !gone(f, o) && !f.balls[o].held && !f.balls[o].carried {
        f.balls[o].stun = f.balls[o].stun.max(DAZE);
    }
}

/// Takes the enemy of `k`, or keeps it: for this step it is at `p`, dazed, and starts nothing of its own; `foe` is what it
/// does ([`State::foe`]), `z` its height.
fn take(f: &mut Fight, k: usize, p: V2, foe: i64, z: f64) {
    let o = 1 - k;
    let p = inside(f, p, radius(f, o));
    pluck(f, o);
    quiet(f, o);
    let b = &mut f.balls[o];
    b.held = true;
    b.p = p;
    b.boost = 0.0;
    b.stun = b.stun.max(DAZE);
    let s = &mut f.brain.cbclar[k];
    s.hand = Some(p);
    s.foe = foe;
    s.foe_z = z;
}

/// Puts the enemy down where it is: the fight moves it again, along `way`, with the knockback boost `boost`. Nothing if it
/// is not in the tug's hands.
fn put_down(f: &mut Fight, k: usize, way: V2, boost: f64) {
    f.brain.cbclar[k].flight = None;
    if f.brain.cbclar[k].hand.take().is_none() {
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
}

/// `way` up to `spread` radians to either side: no two throws are quite alike.
fn astray(f: &mut Fight, way: V2, spread: f64) -> V2 {
    let a = f.rng.uniform(-spread, spread);
    rot(way, a)
}

/// A hit of `dmg` on the enemy at `at`, a throw of the dice more or less. One in its hand is hit through its shield; a
/// special's hit that is not its `last` leaves it standing.
fn hit(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2, last: bool) -> bool {
    let o = 1 - k;
    let wild = if dmg >= 4.0 { WILD } else { TAME };
    let mut dmg = dmg * TUNE * f.brain.cbclar[k].weather * f.rng.uniform(1.0 - wild, 1.0 + wild);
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
    if f.brain.cbclar[k].hand.is_none() {
        return f.damage(k, o, dmg, how, at, 0);
    }
    let shield = std::mem::replace(&mut f.balls[o].shield, 0.0);
    let hurt = f.damage(k, o, dmg, how, at, 0);
    f.balls[o].shield = shield;
    // (a heavy hit throws its victim: not out of these hands)
    f.balls[o].boost = 0.0;
    f.brain.pacing.slam_armed[o] = false;
    hurt
}

/// The enemy, in its hand, meets the ropes: its own slam (the engine's comes once in three bars at most).
fn slam(f: &mut Fight, k: usize, dmg: f64, at: V2, last: bool) {
    let o = 1 - k;
    if hit(f, k, dmg, "rope_slam", at, last) {
        let t = f.t;
        f.brain.pacing.t_slam[o] = t;
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
}

/// The enemy, in its hand, flies from where it is to `to`.
#[allow(clippy::too_many_arguments)]
fn launch(f: &mut Fight, k: usize, to: V2, secs: f64, high: f64, foe: i64, turns: f64, slam: f64, boost: f64) {
    let o = 1 - k;
    let (t0, from) = (f.t, f.balls[o].p);
    let to = inside(f, to, radius(f, o));
    f.brain.cbclar[k].flight = Some(Flight {
        from,
        to,
        t0,
        t1: t0 + secs,
        high,
        foe,
        turns,
        slam,
        boost,
    });
}

/// The enemy's flight, a step of it; the ropes at its end.
fn fly(f: &mut Fight, k: usize, dt: f64) {
    let Some(fl) = f.brain.cbclar[k].flight else {
        return;
    };
    let o = 1 - k;
    let way = geom::sub(fl.to, fl.from);
    if gone(f, o) || f.brain.cbclar[k].hand.is_none() {
        // something has taken it out of the air
        put_down(f, k, way, 0.0);
        return;
    }
    let u = clamp((f.t - fl.t0) / (fl.t1 - fl.t0).max(1e-6), 0.0, 1.0);
    // (what comes off a tyre does not slow down before the ropes)
    let e = if fl.slam > 0.0 {
        u
    } else {
        ease_out(0.7 * u) / ease_out(0.7)
    };
    let high = 4.0 * fl.high * u * (1.0 - u);
    take(f, k, between(fl.from, fl.to, e), fl.foe, high);
    f.brain.cbclar[k].foe_turn += std::f64::consts::TAU * fl.turns * dt / (fl.t1 - fl.t0).max(1e-6);
    if u < 1.0 {
        return;
    }
    if fl.slam > 0.0 {
        slam(f, k, fl.slam, fl.to, true);
        // off the ropes, more or less back toward the middle
        let back = astray(f, geom::scale(unit(fl.to), -1.0), 0.6);
        put_down(f, k, back, fl.boost);
    } else {
        let way = astray(f, way, 0.4);
        put_down(f, k, way, fl.boost);
    }
}

/// The enemy's shots, which would fly on through a hull that was not there before, are gone.
fn clear(f: &mut Fight, k: usize) {
    let mask: Vec<bool> = f.keys.iter().map(|key| key.own == 1 - k).collect();
    f.kill_keys(&mask, "cleared", k as i64);
}

/// It toots `n` times.
fn toot(f: &mut Fight, k: usize, n: i64, t0: f64) {
    f.ev("kc_toot", k as i64, vec![iv(n), fv(t0)]);
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.cbclar[k].ready {
        return;
    }
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let away = geom::sub(f.balls[1 - k].p, post(f));
    let b = &mut f.balls[k];
    b.hopper = true;
    b.mass = Some(MASS);
    let hp = b.hp;
    let weather = f.rng.uniform(1.0 - WEATHER, 1.0 + WEATHER);
    let s = &mut f.brain.cbclar[k];
    s.ready = true;
    s.weather = weather;
    s.th = ang(to);
    s.side = if right_of(away, to) < 0.0 { 1.0 } else { -1.0 };
    s.slack = 0.6;
    s.hp = hp;
    s.bar = -1;
    s.t_slam = f64::NEG_INFINITY;
}

/// The fighter's beat: its bars count from the fight's first.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    // (in a mirror fight the second tug is half a bar behind: they take turns)
    let behind = if k == 1 && on(f, 0) { 2.0 } else { 0.0 };
    let zero = ((t / beat).round() - kb as f64 + behind) * beat;
    f.brain.cbclar[k].zero.get_or_insert(zero);
}

/// The time in beats since the fight's first.
fn now(f: &Fight, k: usize) -> Option<f64> {
    let zero = f.brain.cbclar[k].zero?;
    Some((f.t - zero) / f.rules.beat + 1e-9)
}

/// The time of the beat the fight is on, if a special may start on it: the first of a bar, or a later one of a bar whose
/// first it missed, or any if it has been waiting for [`ANY_BEAT`].
fn may_start(f: &Fight, k: usize) -> Option<f64> {
    let n = now(f, k)?.round() as i64;
    let s = &f.brain.cbclar[k];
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
/// bar, one at a time, [`APART`] beats apart (in a mirror fight there is one post for both ropes), never in the middle of a
/// shove or with the ball in somebody else's hands. For the enemy's own special to end, or an attack it has announced to come
/// down, it waits [`PATIENCE`] beats at most: while BIGGER BOAT waits, the others wait too.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(slot) = slot_of(&ab.kind) else {
        return false;
    };
    let (o, beat) = (1 - k, f.rules.beat);
    let s = &f.brain.cbclar[k];
    let since = |t0: Option<f64>| t0.is_none_or(|t0| f.t + 1e-6 >= t0 + APART * beat);
    // the one that has never come goes first
    let kraken_first = slot == Slot::Unlock1
        && s.came[0] > 0
        && s.came[1] == 0
        && f.balls[k].ready[Slot::Unlock2.index()].is_some_and(|r| f.t + 1e-6 >= r);
    let most = PATIENCE[usize::from(slot != Slot::Low)];
    let patient = s.waits.is_none_or(|t0| f.t < t0 + most * beat - 1e-6);
    s.special.is_some()
        || s.shove.is_some()
        || s.flight.is_some()
        || may_start(f, k).is_none()
        || !since(s.t_done)
        || kraken_first
        || stopped(f, k)
        || stunned(f, k)
        || on(f, o) && (special(f, o) || !since(f.brain.cbclar[o].t_done))
        || patient && (moving(f, o) || reaching(f, o) || warned(f, k))
}

/// `fire`'s branch for this form: OH BUOY ([`mine`]), SHIP AHOY ([`kraken`]) and BIGGER BOAT ([`liner`]); says whether it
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
    f.brain.cbclar[k].zero.get_or_insert((t / beat).round() * beat);
    let t0 = may_start(f, k).unwrap_or(t);
    let special = match slot {
        Slot::Unlock1 => Special::Mine(mine::start(f, k, t0)),
        Slot::Unlock2 => Special::Kraken(kraken::start(f, k, t0)),
        Slot::Low => Special::Liner(liner::start(f, k, t0)),
    };
    let s = &mut f.brain.cbclar[k];
    s.special = Some(special);
    (s.stand, s.off) = (None, [0.0, 0.0]);
    s.v = 0.0;
    if slot != Slot::Low {
        s.came[slot.index()] += 1;
    }
    true
}

/// A special that began at `t0` is over: the enemy is put down, and the next one of its kind is due `after` beats from
/// `t0`.
fn done(f: &mut Fight, k: usize, t0: f64, slot: Slot, after: f64) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    put_down(f, k, way, 0.0);
    let (t, next) = (f.t, t0 + after * f.rules.beat);
    let s = &mut f.brain.cbclar[k];
    s.special = None;
    s.stand = None;
    s.look = None;
    s.v = 0.0;
    s.t_done = Some(t);
    s.waits = None;
    if slot != Slot::Low {
        f.balls[k].ready[slot.index()] = Some(next.max(t));
    }
}

/// The shove it is in the middle of breaks off: the enemy drops where it is.
fn stop(f: &mut Fight, k: usize) {
    let shove = f.brain.cbclar[k].shove.take();
    let was = shove.is_some();
    if shove.is_some_and(|s| s.touched_nobody()) {
        // it still owes this one: as soon as it is its own again, on any beat
        let s = &mut f.brain.cbclar[k];
        (s.missed, s.bar) = (Some(s.bar), s.bar - 1);
    }
    if was || f.brain.cbclar[k].hand.is_some() {
        let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        put_down(f, k, way, 0.0);
        f.brain.cbclar[k].look = None;
        f.brain.cbclar[k].stand = None;
        f.ev("kc_stop", k as i64, vec![]);
    }
}

/// The thing in the fog comes `n` steps nearer; its lights take them at `t`.
fn haul(f: &mut Fight, k: usize, n: i64, t: f64) {
    let s = &mut f.brain.cbclar[k];
    let was = s.steps;
    s.steps = (s.steps + n).min(MOST);
    let now = s.steps;
    if now > was {
        f.ev("kc_step", k as i64, vec![iv(now), fv(t)]);
    }
}

/// Whether it has just been hit hard: [`HARD`] hit points within [`HARD_IN`] beats, or a slam into the ropes.
fn wear(f: &mut Fight, k: usize) -> bool {
    let (t, span) = (f.t, HARD_IN * f.rules.beat);
    let hp = f.balls[k].hp;
    let slam = f.brain.pacing.t_slam[k];
    let s = &mut f.brain.cbclar[k];
    if s.hp > hp {
        s.lost.push((t, s.hp - hp));
    }
    s.hp = hp;
    s.lost.retain(|&(t0, _)| t0 + span >= t);
    let slammed = slam > s.t_slam;
    s.t_slam = slam.max(s.t_slam);
    slammed || s.lost.iter().map(|x| x.1).sum::<f64>() >= HARD
}

/// How much of a hit lands on it now.
fn guard(f: &Fight, k: usize) -> f64 {
    match &f.brain.cbclar[k].special {
        Some(Special::Mine(_)) => mine::GUARD,
        Some(Special::Kraken(_)) => kraken::GUARD,
        Some(Special::Liner(m)) => liner::guard(m, f.t, f.rules.beat),
        None => FRAIL,
    }
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let t = f.t;
    let hard = wear(f, k);
    let part = if t < f.brain.cbclar[k].braced { BRACED } else { POISE };
    let (was, guard) = (f.brain.cbclar[k].boost, guard(f, k));
    let b = &mut f.balls[k];
    b.resting = true;
    b.guard = guard;
    if b.boost > was + 0.05 {
        b.boost = was.max(b.boost * part);
    }
    let boost = b.boost;
    let waiting = due(f, k);
    let s = &mut f.brain.cbclar[k];
    s.boost = boost;
    (s.foe, s.foe_z) = (0, 0.0);
    if waiting {
        s.waits.get_or_insert(t);
    } else {
        s.waits = None;
    }
    if f.winner.is_none() {
        fly(f, k, dt);
        if special(f, k) {
            perform(f, k, dt);
        } else if stopped(f, k) || stunned(f, k) {
            stop(f, k);
            f.brain.cbclar[k].v = 0.0;
            if let Some(x) = now(f, k)
                && x.rem_euclid(4.0) < shove::LATE
            {
                f.brain.cbclar[k].missed = Some((x / 4.0).floor() as i64);
            }
        } else {
            shove::step(f, k, dt, hard);
        }
    }
    let s = &mut f.brain.cbclar[k];
    if s.hand.is_some() {
        s.held += dt;
    } else {
        s.foe_turn = 0.0;
    }
    // it turns toward where a move of its own wants it, as fast as its rudder lets it
    if let Some(a) = s.look {
        let d = geom::wrap(a - s.th);
        s.th += clamp(d, -2.0 * RUDDER * dt, 2.0 * RUDDER * dt);
    }
    s.th = geom::wrap(s.th);
    f.balls[k].th = s.th;
    pose(f, k);
}

/// The step of the special under way.
fn perform(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let Some(m) = f.brain.cbclar[k].special.take() else {
        return;
    };
    // something has taken the enemy out of its hands
    let torn = f.brain.cbclar[k].hand.is_some() && gone(f, o);
    // nothing dazes it on its own stage, and nothing reaches for its ball
    f.balls[k].stun = 0.0;
    f.balls[k].boost = 0.0;
    quiet(f, o);
    let next = match m {
        Special::Mine(m) => mine::step(f, k, m, dt, torn).map(Special::Mine),
        Special::Kraken(m) => kraken::step(f, k, m, torn).map(Special::Kraken),
        Special::Liner(m) => liner::step(f, k, m, torn).map(Special::Liner),
    };
    if next.is_some() {
        f.brain.cbclar[k].special = next;
    }
}

/// Puts the tug itself at `p` for this step of a special; what has pushed it off since the last one it makes good, a stride
/// at a time. (Not while somebody else has its ball: it waits for it there.)
fn stand(f: &mut Fight, k: usize, p: V2) {
    if stopped(f, k) {
        f.brain.cbclar[k].stand = None;
        return;
    }
    let me = f.balls[k].p;
    let s = &mut f.brain.cbclar[k];
    let pushed = s.stand.map_or([0.0, 0.0], |was| geom::sub(me, was));
    let off = geom::scale(geom::add(s.off, pushed), 1.0 - 3.0 * f.rules.dt);
    let off = geom::scale(off, (1.2 / geom::norm(off).max(1e-9)).min(1.0));
    let want = inside(f, geom::add(p, off), radius(f, k) + EDGE);
    let far = dist(me, want);
    let q = between(me, want, (STRIDE / far.max(1e-9)).min(1.0));
    f.balls[k].p = q;
    let speed = geom::dot(geom::sub(q, me), dirv(f.brain.cbclar[k].th)) / f.rules.dt;
    let s = &mut f.brain.cbclar[k];
    s.off = geom::sub(q, p);
    s.stand = Some(q);
    s.v += clamp(speed - s.v, -0.3, 0.3);
}

/// Sails toward `to`, at most `speed` fast: where its bow points, round the enemy, and never quite still. How far is left.
fn sail(f: &mut Fight, k: usize, to: V2, speed: f64, dt: f64) -> f64 {
    let o = 1 - k;
    let m = radius(f, k) + EDGE;
    let to = inside(f, to, m);
    let me = f.balls[k].p;
    let gap = geom::sub(to, me);
    let left = geom::norm(gap);
    let mut way = if left > 0.05 {
        unit(gap)
    } else {
        dirv(f.brain.cbclar[k].th)
    };
    // round the enemy, not through it
    let foe = geom::sub(f.balls[o].p, me);
    let (d, room) = (geom::norm(foe), BOW + radius(f, o) + 0.2);
    if d < room + 0.5 && d > 1e-6 && geom::dot(way, foe) > 0.0 && !f.balls[o].held {
        let n = unit(foe);
        let side = if right_of(n, way) >= 0.0 {
            rot(n, 1.35)
        } else {
            rot(n, -1.35)
        };
        let w = clamp((room + 0.5 - d) / 0.6, 0.0, 1.0);
        way = unit(between(way, side, w));
    }
    let s = &mut f.brain.cbclar[k];
    let turn = geom::wrap(ang(way) - s.th);
    s.th = geom::wrap(s.th + clamp(turn, -RUDDER * dt, RUDDER * dt));
    // slower the more it still has to turn
    let want = (speed * (left / 0.8).min(1.0) * clamp(1.2 - turn.abs(), 0.15, 1.0)).max(IDLE);
    s.v += clamp(want - s.v, -ENGINE * dt, ENGINE * dt);
    let step = geom::scale(dirv(s.th), s.v * dt);
    f.balls[k].p = inside(f, geom::add(me, step), m);
    left
}

/// The place it hauls from in a special: near where it is, not too near the post nor too far.
fn hauling(f: &Fight, k: usize) -> V2 {
    let (me, p) = (f.balls[k].p, post(f));
    let out = geom::sub(me, p);
    let d = clamp(geom::norm(out), HAUL.0, HAUL.1);
    let way = unit(out);
    // (not along a rope: there is no room for its stern)
    let a = clamp(geom::wrap(ang(way) - ang(D)), -0.5, 0.5);
    inside(f, geom::add(p, geom::scale(rot(D, a), d)), radius(f, k) + 0.6)
}

/// How far the two jerks of a heave have got it, `x` beats into it: each gives a little of itself back.
fn hauled(x: f64) -> f64 {
    let jerk = |u: f64| {
        if u <= 0.0 {
            0.0
        } else {
            ease_out(u / 0.3) - 0.45 * smooth((u - 0.4) / 0.5)
        }
    };
    HEAVE * (jerk(x - 0.5) + jerk(x - 1.5))
}

/// Where a heave from `base` leaves it.
fn heaved(f: &Fight, base: V2) -> V2 {
    geom::add(base, geom::scale(unit(geom::sub(base, post(f))), hauled(HEAVES)))
}

/// The HEAVE that every special opens with: bow down, away from the post, a jerk on each beat. `x` beats into it; `from` is
/// where it was, `base` where it hauls from.
fn heave(f: &mut Fight, k: usize, x: f64, from: V2, base: V2) {
    let g = unit(geom::sub(base, post(f)));
    let p = geom::add(between(from, base, smooth(x / 0.5)), geom::scale(g, hauled(x)));
    stand(f, k, p);
    let s = &mut f.brain.cbclar[k];
    s.look = Some(ang(g));
    s.slack = (0.5 - x).max(0.0);
}

/// The end of a step, before the abilities: whatever else has moved it, the enemy in its hand is where it has it.
pub fn keep(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some(p) = f.brain.cbclar[k].hand
            && f.balls[1 - k].held
        {
            f.balls[1 - k].p = p;
        }
    }
}

/// What it is doing, for the picture: 0 it cruises, 1 it toots, 2 it sails at the enemy, 3 it pushes, 4 the rope has it back,
/// 5 full astern, 6 ahead with the loop behind it, 7 it spins, 8 OH BUOY, 9 SHIP AHOY, 10 BIGGER BOAT, 11 its ball is in
/// somebody else's hands.
fn mode(f: &Fight, k: usize) -> i64 {
    let s = &f.brain.cbclar[k];
    match &s.special {
        // (a special goes on without the ball: the fog does not wait for it)
        Some(Special::Mine(_)) => 8,
        Some(Special::Kraken(_)) => 9,
        Some(Special::Liner(_)) => 10,
        None if stopped(f, k) => 11,
        None => s.shove.as_ref().map_or(0, shove::Shove::mode),
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t + 1e-9 < f.brain.cbclar[k].t_pose {
        return;
    }
    let what = mode(f, k);
    let s = &mut f.brain.cbclar[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-6;
    let data = vec![
        iv(what),
        fv(s.th),
        fv(s.v),
        iv(s.steps),
        iv(s.foe),
        fv(s.foe_z),
        fv(s.foe_turn),
        fv(s.slack),
    ];
    f.ev("kc_pose", k as i64, data);
}

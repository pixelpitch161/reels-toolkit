//! SARRUSOPHONE, the 51st fighter, born reworked (`docs/studio/2026-12-22-sarrusophone-design.md`): a T. rex skeleton
//! with the glass ball in its ribs. Its standard attack is **STOMP STOMP CHOMP**, a bar of four beats: a stride that
//! lands on the first beat, another on the second, the neck drawn back, a lunge, and on the third its jaws close
//! ([`BITE`]); it holds the enemy in its teeth a moment, flicks it aside, spins round the other way, and on the fourth
//! its tail bats the enemy away. No bite, no spin; but an enemy that slips behind it gets the tail all the same.
//!
//! The strides themselves never hurt. A bite that lands grows its tail by a bone ([`State::bones`], the score of the
//! fight that everyone can see, 2 to 8); every [`LOSE`] of its HP it loses knocks one off, which lies on the floor a
//! while and can be picked up again. The longer the tail, the further and harder it bats. A bite that misses near a
//! rope gets its teeth in the ROPE, which stretches and fires it back tail first. A solid hit while its neck is drawn
//! back, or a rope slam, knocks its skull off: the body gropes after it, puts it on the wrong way round and runs off
//! the wrong way before it notices.
//!
//! It is a hopper (`Ball::hopper`: the engine never walks it, it only slides when knocked); it moves its own ball, a
//! stride at a time. Its three specials have their own modules: BABY TEETH ([`baby`]), STUCK IN AMBER ([`amber`]) and
//! METEOR SNACK ([`meteor`]), after which it is alive to the end of the fight: green, eight tail bones it cannot
//! lose, a bite every other beat, no skull to knock off, and every hit on it counts half as much again.
//!
//! Events: `sx_step` (foot, from x, y, to x, y, when it lands), `sx_stomp` (foot, x, y), `sx_wind` (when it bites),
//! `sx_lunge` (from x, y, to x, y, when it bites), `sx_chomp` (0 missed, 1 hit, 2 the rope, 3 the tug of war; where
//! its teeth are x, y; the way it bites x, y; which side it flicks to), `sx_let` (the enemy's way out of its teeth x,
//! y), `sx_spin` (which way round, when the tail lands, when it has come round), `sx_swat` (1 if it hit, x, y, tail
//! bones), `sx_bones` (how many it has now), `sx_drop` (which bone, from x, y, to x, y), `sx_take` (which bone),
//! `sx_stumble` (1 on its chin, until when), `sx_rope` (teeth x, y, the rope's inward normal x, y, when it lets go),
//! `sx_twang` (from x, y, to x, y, until when), `sx_ram` (x, y: it hit the enemy on the way), `sx_skull_off` (from x,
//! y, to x, y, when it lands), `sx_skull_snap` (x, y, 1 if it hurt), `sx_skull_on` (until when it is on backwards),
//! `sx_skull_right`, `sx_break` (whatever it was doing stops). Hits: `chomp`, `tail`, `twang`, `skull`.

use bf_core::dmath;
use bf_core::event::Value;

use super::{clamp, tells, unit, voice};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::{drill, tiptoe, walk};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod amber;
pub mod baby;
pub mod meteor;
#[cfg(test)]
mod tests;

/// The fighter.
pub const NAME: &str = "SARRUSOPHONE";
/// The kind of its bite, the one heavy hit that does not throw its victim at once ([`super::pacing::on_hit`]).
pub const HELD: &str = "chomp";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame); and toward the camera.
pub const U: V2 = [S2, -S2];
pub const D: V2 = [S2, S2];

/// Its strides: the two of a bar, and a running one when the enemy is out of reach; the beats one takes.
const STRIDE: [f64; 2] = [1.15, 0.8];
const RUN: f64 = 1.3;
const STEP: f64 = 0.5;
/// Where it likes to stand before it bites: this far from the enemy, beside it on the screen, so the bite is seen from
/// the side.
const STAND: f64 = 2.75;
/// Beats into the wind-up that the lunge starts; the longest lunge; how far back it leans off an enemy that is too
/// close for its neck.
const COIL: f64 = 0.7;
const LUNGE: f64 = 1.3;
const LEAN: f64 = 0.7;
/// How fast a lunge bends after an enemy that moves away (a share of the way a second).
const CHASE: f64 = 14.0;
/// The bite, centre to centre: where the enemy sits in its teeth, the furthest it reaches, and how far to a side
/// (radians).
pub const BITE: f64 = 1.95;
const REACH: f64 = 2.45;
const WIDE: f64 = 0.75;
/// Beats it holds the enemy in its teeth, and the knock of the flick.
pub const HOLD: f64 = 0.33;
const FLICK: f64 = 0.62;
/// The spin, beats after the bite: when the tail lands, when it has come all the way round.
const SWAT: f64 = 1.0;
const ROUND: f64 = 1.85;
/// How differently it does the same thing twice: a throw's way (radians either side), how far off the spot it means to
/// stand on a stride lands (units), the shortest a stride is of its full length.
const WILD: f64 = 0.35;
const SWAY: f64 = 0.45;
const SHORT: f64 = 0.82;
/// How fast it goes after an enemy its tail would not reach, while it spins (units a second).
const HIPS: f64 = 2.6;
/// A bite that misses an enemy this near that has slipped behind it: the tail comes round for them this soon.
const BEHIND: f64 = 2.2;
const BACK_AT: f64 = 0.6;
/// Its tail: the bones it starts with, the fewest and the most; how far the root is from its centre and a bone's
/// length.
pub const BONES: usize = 3;
const FEWEST: usize = 2;
pub const MOST: usize = 8;
const ROOT: f64 = 0.72;
pub const BONE: f64 = 0.19;
/// The share of full HP that knocks a bone off its tail; beats a lost bone lies on the floor, how near it must come to
/// pick it up, and the most that lie at once.
const LOSE: f64 = 0.10;
pub const LIE: f64 = 8.0;
const PICK: f64 = 0.9;
const LYING: usize = 4;
/// Damage, of 100 HP: the bite, the first bite alive, a bite alive; the tail, and more for each bone; the ride on the
/// rope; the loose skull's snap.
const DMG_CHOMP: f64 = 11.0 * TUNE;
const DMG_CRIT: f64 = 16.0 * TUNE;
const DMG_ALIVE: f64 = 8.0 * TUNE;
const DMG_TAIL: f64 = 4.0 * TUNE;
const DMG_TAIL_BONE: f64 = 0.75 * TUNE;
const DMG_TWANG: f64 = 5.0 * TUNE;
const DMG_SKULL: f64 = 2.0 * TUNE;
/// Every hit of its own is this times the design's numbers, and every hit on it counts [`FRAIL`] times (the balance).
pub(crate) const TUNE: f64 = 1.0;
const FRAIL: f64 = 1.4;
/// Alive, every hit on it counts this much more.
const SOFT: f64 = 1.5;
/// A rope it bites: how long until the next one (beats), how near its teeth must be to it, how far it stretches, how
/// long it holds, and how far and how long it flies.
const ROPE_EVERY: f64 = 16.0;
const ROPE_NEAR: f64 = 0.35;
const STRETCH: f64 = 0.8;
const TWANG_AT: f64 = 1.0;
const FLIGHT: f64 = 2.6;
const FLIGHT_BEATS: f64 = 0.6;
/// The skull: the share of full HP a hit must take to knock it off, the most times a fight, the beats between, the
/// first beat any solid hit will do; how far it flies and how long until the body has found it; how long it runs the
/// wrong way.
const OFF_HP: f64 = 0.035;
const OFF_MAX: usize = 2;
const OFF_EVERY: f64 = 24.0;
const OFF_FROM: f64 = 16.0;
const OFF_FAR: f64 = 1.9;
const OFF_FLY: f64 = 0.6;
const GROPE: f64 = 3.0;
const WRONG: f64 = 1.5;
/// It is heavy: this much of a knock reaches it. A boost above [`KNOCKED`] still throws it off what it is doing, and it
/// starts its bar again.
const POISE: f64 = 0.5;
const KNOCKED: f64 = 0.55;
/// Thrown off once, it digs its claws in: this much of a knock until its jaws have closed again.
const BRACED: f64 = 0.15;
/// Radians a second it turns to face the enemy.
const TURN: f64 = 9.0;
/// Beats between two specials.
const APART: f64 = 4.0;
/// Seconds of daze a held enemy is given each step (so it ends just after it is let go).
const DAZE: f64 = 0.05;

/// A stride under way.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stride {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
    foot: i64,
    /// Whether it draws back to bite when it lands.
    winds: bool,
}

/// What its body is doing between strides.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    None,
    /// Neck drawn back since `t0`; it bites at `t1`. `back` is where it leans from.
    Wind { t0: f64, t1: f64 },
    /// Lunging along its facing.
    Lunge { from: V2, to: V2, t0: f64, t1: f64 },
    /// The enemy in its teeth until `t1`; `from` is where the enemy was, `side` which way it goes (1 to its left).
    Hold {
        from: V2,
        t0: f64,
        t1: f64,
        side: f64,
        spins: bool,
    },
    /// BABY TEETH's tug of war: the enemy, from `from`, between its teeth and the baby's until `t1`.
    Tug { from: V2, t0: f64, t1: f64, side: f64 },
    /// Spinning: from facing `th`, `dir` round, the tail landing at `t1` after `phi`, round at `t2`; a `whip` is the
    /// short one, at an enemy behind it, and ends face to face.
    Spin {
        whip: bool,
        th: f64,
        dir: f64,
        phi: f64,
        t0: f64,
        t1: f64,
        t2: f64,
        hit: bool,
    },
    /// Its teeth in the rope at `at` until `t1`; it stood at `from`.
    Rope { from: V2, n: V2, t0: f64, t1: f64 },
    /// Fired back by the rope.
    Fly {
        from: V2,
        to: V2,
        t0: f64,
        t1: f64,
        hit: bool,
    },
    /// Stumbling, or on its chin, until `t1`.
    Down { t1: f64 },
    /// Its skull lies at `at` (from `t1` on); the body gets there at `t2`.
    Headless {
        from: V2,
        at: V2,
        t1: f64,
        t2: f64,
        snaps: usize,
    },
    /// The skull is on backwards until `t1`.
    Backwards { t1: f64 },
}

/// A bone of its tail on the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lying {
    id: i64,
    at: V2,
    until: f64,
}

/// What a SARRUSOPHONE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The beat its fight began on: beat number = time / beat - this.
    k0: Option<i64>,
    act: Act,
    stride: Option<Stride>,
    /// The beat its last stride or bite was started for, so each is started once; the beat its bar starts on.
    planned: i64,
    bar: i64,
    /// Its boost a step ago; whether it was thrown off its last bar and digs in for this one.
    boost: f64,
    braced: bool,
    /// Strides so far (they alternate feet).
    strides: i64,
    /// Tail bones.
    pub bones: usize,
    /// Its HP a step ago, and how much it has lost toward the next bone.
    hp: f64,
    lost: f64,
    lying: Vec<Lying>,
    dropped: i64,
    /// When it last bit a rope, lost its skull (and how often), was slammed.
    t_rope: f64,
    t_off: f64,
    offs: usize,
    t_slam: f64,
    /// Alive, and whether the next bite is the big one.
    pub alive: bool,
    crit: bool,
    /// The baby of BABY TEETH, how many have hatched; STUCK IN AMBER; METEOR SNACK.
    baby: Option<baby::Baby>,
    hatched: usize,
    amber: Option<amber::Amber>,
    meteor: Option<meteor::Meteor>,
    /// When its last special ended.
    t_done: f64,
    /// Whether it has slung its amber yet.
    drooled: bool,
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

pub(super) fn between(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

/// `p` kept `m` inside the ropes.
pub(super) fn inside(f: &Fight, p: V2, m: f64) -> V2 {
    let lim = f.rules.a - m;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How far the nearest rope is from `p`.
pub(super) fn room(f: &Fight, p: V2) -> f64 {
    f.rules.a - p[0].abs().max(p[1].abs())
}

/// Whether fighter `k` is a SARRUSOPHONE.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// `fire`'s branch for the SARRUSOPHONE: its level 2 special BABY TEETH ([`baby`]), its level 3 special STUCK IN AMBER
/// ([`amber`]), its low special METEOR SNACK ([`meteor`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    match ab.kind {
        AbilityKind::Hatchling => baby::start(f, k),
        AbilityKind::Amber => amber::start(f, k),
        AbilityKind::Meteor => meteor::start(f, k),
        _ => return false,
    }
    true
}

/// Whether its special `ab` must wait (announced only when it starts): they go one at a time, [`APART`] beats apart,
/// never while it holds the enemy, looks for its skull or is held itself; METEOR SNACK does not wait for the gap.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let s = &f.brain.sarrus[k];
    let mine = match ab.kind {
        // it only comes alive once
        AbilityKind::Meteor if s.alive => return true,
        AbilityKind::Meteor => true,
        AbilityKind::Hatchling | AbilityKind::Amber => {
            if f.t < s.t_done + APART * f.rules.beat {
                return true;
            }
            // the amber's turn: the next egg waits until it has been seen once
            let turn = f.balls[k].level >= 3 && !s.drooled;
            if turn && matches!(ab.kind, AbilityKind::Hatchling) {
                return true;
            }
            true
        }
        _ => return false,
    };
    let busy = s.baby.is_some() || s.amber.is_some() || s.meteor.is_some();
    let acting = !matches!(s.act, Act::None | Act::Wind { .. } | Act::Down { .. });
    let foe = matches!(ab.kind, AbilityKind::Amber) && !free(f, 1 - k);
    mine && (busy || acting || foe || stopped(f, k) || stunned(f, k) || f.balls[k].boost > KNOCKED)
}

/// Whether something else holds fighter `k` (swallowed, grabbed, pinned, in pieces, rewinding): it cannot move itself.
pub(super) fn stopped(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Whether nothing holds or drives fighter `o`: its teeth can hold it. One that hops or walks on feet of its own can be
/// plucked out of its step ([`pluck`]).
pub(super) fn free(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    let feet = b.air || b.walking || b.walker;
    !(b.held
        || b.grabbed
        || b.pinned
        || feet && !steps(f, o)
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o))
}

/// Whether fighter `o` gets about by hops or steps (BASSOON, CONTRABASS, SOUSAPHONE, VOICE) and is on nothing bigger.
fn steps(f: &Fight, o: usize) -> bool {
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

/// Holds the enemy at `p` for this step, dazed.
pub(super) fn keep(f: &mut Fight, o: usize, p: V2) {
    let p = inside(f, p, radius(f, o));
    pluck(f, o);
    let b = &mut f.balls[o];
    b.p = p;
    b.boost = 0.0;
    b.stun = b.stun.max(DAZE);
}

/// Sends fighter `o` flying along `way` with knock `kk`: at once, whatever way it was going.
pub(super) fn fling(f: &mut Fight, o: usize, way: V2, kk: f64) {
    let v = f.rules.v;
    // no two throws are quite alike
    let way = dirv(ang(way) + f.rng.uniform(-WILD, WILD));
    if free(f, o) {
        pluck(f, o);
        f.balls[o].v = geom::scale(way, v);
        f.balls[o].stun = 0.0;
    }
    f.knock(o, way, kk);
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.sarrus[k].ready {
        return;
    }
    f.balls[k].hopper = true;
    // it is heavy: a clash moves the other one
    f.balls[k].mass = Some(1.6);
    let hp = f.balls[k].hp;
    f.balls[k].th = ang(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let s = &mut f.brain.sarrus[k];
    s.ready = true;
    s.bones = BONES;
    s.hp = hp;
    // its first stride lands on beat 1, its first bite on beat 3
    s.planned = 0;
    s.bar = 1;
    s.t_rope = f64::NEG_INFINITY;
    s.t_off = f64::NEG_INFINITY;
    s.t_slam = f64::NEG_INFINITY;
    s.t_done = f64::NEG_INFINITY;
}

/// Its beat: it only keeps count (what it does is timed in [`step`], so that a stride lands on the beat).
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let n = (f.t / f.rules.beat).round() as i64 - kb;
    f.brain.sarrus[k].k0 = Some(n);
}

/// The time in beats since the fight began.
pub(super) fn now(f: &Fight, k: usize) -> f64 {
    let k0 = f.brain.sarrus[k].k0.unwrap_or_default();
    (f.t + 1e-9) / f.rules.beat - k0 as f64
}

/// When beat `n` of the fight is.
fn when(f: &Fight, k: usize, n: f64) -> f64 {
    (n + f.brain.sarrus[k].k0.unwrap_or_default() as f64) * f.rules.beat
}

/// Whether it bites on beat `n`: every fourth, every second one alive, and never while it gets its breath back.
fn bites_on(alive: bool, n: i64) -> bool {
    if alive {
        n.rem_euclid(2) == 1 && n.rem_euclid(10) != 9
    } else {
        n.rem_euclid(4) == 2
    }
}

/// Whether it is in the middle of a special that takes its whole body.
pub(super) fn busy(s: &State) -> bool {
    s.amber.is_some() || s.meteor.is_some()
}

/// Its tail has `n` bones now.
fn bones(f: &mut Fight, k: usize, n: usize) {
    let s = &mut f.brain.sarrus[k];
    let n = n.clamp(FEWEST, MOST);
    if n != s.bones {
        s.bones = n;
        f.ev("sx_bones", k as i64, vec![iv(n as i64)]);
    }
}

/// Whatever it was doing stops: the enemy drops out of its teeth where it is. Its next stride starts a new bar.
fn stop(f: &mut Fight, k: usize) {
    let n = (now(f, k) + STEP).floor() as i64;
    let s = &mut f.brain.sarrus[k];
    s.bar = n.max(s.planned) + 1;
    if s.act != Act::None || s.stride.is_some() {
        s.act = Act::None;
        s.stride = None;
        s.braced = true;
        f.ev("sx_break", k as i64, Vec::<Value>::new());
    }
}

/// Bones it loses with its HP, bones it finds again, and its skull, which a solid hit at the wrong moment takes off.
fn wear(f: &mut Fight, k: usize) {
    let (t, beat, full) = (f.t, f.rules.beat, f.rules.hp);
    let hp = f.balls[k].hp;
    let slam = f.brain.pacing.t_slam[k];
    let x = now(f, k);
    let s = &mut f.brain.sarrus[k];
    let took = (s.hp - hp).max(0.0) / full;
    s.hp = hp;
    let slammed = slam > s.t_slam;
    s.t_slam = slam.max(s.t_slam);
    if s.alive || busy(s) {
        return;
    }
    s.lost += took;
    let sheds = s.lost >= LOSE;
    if sheds {
        s.lost -= LOSE;
    }
    let me = f.balls[k].p;
    let back = geom::scale(dirv(f.balls[k].th), -1.0);
    let s = &mut f.brain.sarrus[k];
    s.lying.retain(|b| b.until > t);
    if sheds && s.bones > FEWEST && s.lying.len() < LYING {
        let n = s.bones - 1;
        let id = s.dropped;
        s.dropped += 1;
        let turn = if id % 2 == 0 { 0.7 } else { -0.7 };
        let way = [back[0] - turn * back[1], back[1] + turn * back[0]];
        let from = geom::add(me, geom::scale(back, ROOT + BONE * n as f64));
        let at = inside(f, geom::add(me, geom::scale(unit(way), 1.7)), 0.3);
        f.brain.sarrus[k].lying.push(Lying {
            id,
            at,
            until: t + LIE * beat,
        });
        f.ev(
            "sx_drop",
            k as i64,
            vec![iv(id), fv(from[0]), fv(from[1]), fv(at[0]), fv(at[1])],
        );
        bones(f, k, n);
    }
    // it treads on one that has come to rest
    let s = &f.brain.sarrus[k];
    let found = s
        .lying
        .iter()
        .find(|b| b.until - t < (LIE - 1.5) * beat && geom::norm(geom::sub(b.at, me)) < PICK)
        .copied();
    if let Some(b) = found
        && !stopped(f, k)
    {
        f.brain.sarrus[k].lying.retain(|q| q.id != b.id);
        f.ev("sx_take", k as i64, vec![iv(b.id)]);
        let n = f.brain.sarrus[k].bones + 1;
        bones(f, k, n);
    }
    // the skull
    let s = &f.brain.sarrus[k];
    let solid = took >= OFF_HP;
    let open = matches!(s.act, Act::Wind { .. } | Act::Lunge { .. });
    let due = s.offs == 0 && x >= OFF_FROM;
    let loose = matches!(
        s.act,
        Act::None | Act::Wind { .. } | Act::Lunge { .. } | Act::Down { .. }
    );
    if (slammed || solid && (open || due))
        && loose
        && s.offs < OFF_MAX
        && t - s.t_off > OFF_EVERY * beat
        && s.baby.is_none()
        && f.balls[k].hp > 0.0
        && !stopped(f, k)
    {
        skull_off(f, k);
    }
}

/// Its skull flies off, away from the enemy.
fn skull_off(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    stop(f, k);
    let me = f.balls[k].p;
    let away = unit(geom::sub(me, f.balls[1 - k].p));
    // the way with the most room: straight away, or to either side of that
    let mut best = (f64::MIN, me);
    for i in 0..9 {
        let a = ang(away) + (f64::from(i) - 4.0) * 0.4;
        let q = geom::add(me, geom::scale(dirv(a), OFF_FAR));
        let score = room(f, q).min(0.8) - 0.05 * (f64::from(i) - 4.0).abs();
        if score > best.0 {
            best = (score, q);
        }
    }
    let at = inside(f, best.1, 0.5);
    let s = &mut f.brain.sarrus[k];
    s.offs += 1;
    s.t_off = t;
    let t1 = t + OFF_FLY * beat;
    s.act = Act::Headless {
        from: me,
        at,
        t1,
        t2: t + (OFF_FLY + GROPE) * beat,
        snaps: 0,
    };
    f.ev(
        "sx_skull_off",
        k as i64,
        vec![
            fv(me[0]),
            fv(me[1]),
            fv(at[0]),
            fv(at[1]),
            fv(t1),
            fv(t + (OFF_FLY + GROPE) * beat),
        ],
    );
}

/// Where the enemy will be `secs` from now, kept in the ring (a guess: most of its way, straight on).
fn guess(f: &Fight, o: usize, secs: f64) -> V2 {
    let b = &f.balls[o];
    let still = b.stun > 0.0 || b.held || b.hopper;
    let k = if still { 0.0 } else { 0.7 };
    inside(f, geom::add(b.p, geom::scale(b.v, k * secs)), radius(f, o))
}

/// Starts the stride that lands on beat `n`; `long` is how far it may go, `winds` whether it bites after it.
fn stride(f: &mut Fight, k: usize, n: i64, long: f64, winds: bool) {
    let o = 1 - k;
    let (t, t1) = (f.t, when(f, k, n as f64));
    let me = f.balls[k].p;
    // no two strides are quite alike: where it means to stand, and how far a foot goes
    let (off, turn) = (f.rng.uniform(0.0, SWAY), f.rng.uniform(0.0, dmath::TAU));
    let long = long * f.rng.uniform(SHORT, 1.0);
    let foe = guess(f, o, t1 - t + if winds { f.rules.beat } else { 0.0 });
    let foe = geom::add(foe, geom::scale(dirv(turn), off));
    // beside the enemy on the screen, on whichever side is nearer and has the room
    let mut best = (f64::MAX, me);
    for side in [1.0, -1.0] {
        for far in [STAND, STAND - 0.4] {
            for tilt in [0.0, 0.35, -0.35] {
                let w = unit(geom::add(geom::scale(U, side), geom::scale(D, tilt)));
                let q = inside(f, geom::add(foe, geom::scale(w, far)), 0.75);
                let short = (far - geom::norm(geom::sub(q, foe))).max(0.0);
                // round the enemy, not through it
                let near = geom::norm(geom::sub(geom::seg_pt(foe, me, q), foe));
                let score = geom::norm(geom::sub(q, me)) + 2.0 * short + 2.5 * (1.3 - near).max(0.0) + 0.4 * tilt.abs();
                if score < best.0 {
                    best = (score, q);
                }
            }
        }
    }
    let way = geom::sub(best.1, me);
    let d = geom::norm(way);
    let mut to = if d > 1e-6 {
        geom::add(me, geom::scale(way, d.min(long) / d))
    } else {
        me
    };
    // never onto the enemy
    let gap = geom::sub(to, foe);
    if geom::norm(gap) < 1.35 {
        to = geom::add(foe, geom::scale(unit(gap), 1.35));
    }
    let to = inside(f, to, 0.7);
    set_out(f, k, to, t1, winds);
}

/// Turns it toward `a`, `dt` seconds' worth.
fn face(f: &mut Fight, k: usize, a: f64, rate: f64, dt: f64) {
    let th = f.balls[k].th;
    let d = geom::wrap(a - th);
    f.balls[k].th = geom::wrap(th + clamp(d, -rate * dt, rate * dt));
}

/// Its jaws close: on the enemy, on a rope, or on nothing.
fn bite(f: &mut Fight, k: usize, t1: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let u = dirv(f.balls[k].th);
    let foe = f.balls[o].p;
    let q = geom::sub(foe, me);
    let d = geom::norm(q);
    let off = geom::wrap(ang(q) - ang(u));
    let alive = f.brain.sarrus[k].alive;
    let teeth = geom::add(me, geom::scale(u, BITE - 0.35));
    // which side has more room to be thrown to
    let side = {
        let spot = |s: f64| {
            let w = [-u[1] * s, u[0] * s];
            room(f, geom::add(foe, geom::add(geom::scale(w, 1.4), geom::scale(u, 0.6))))
        };
        if spot(1.0) >= spot(-1.0) { 1.0 } else { -1.0 }
    };
    let say = |f: &mut Fight, what: i64, at: V2, side: f64| {
        f.ev(
            "sx_chomp",
            k as i64,
            vec![iv(what), fv(at[0]), fv(at[1]), fv(u[0]), fv(u[1]), fv(side)],
        );
    };
    let lost = f.balls[o].held || f.balls[o].shadow > 0.0 || f.balls[o].smashed > 0.0;
    if d < REACH && off.abs() < WIDE && !lost {
        let tug = baby::hangs(f, k);
        let crit = f.brain.sarrus[k].crit;
        f.brain.sarrus[k].crit = false;
        let dmg = if crit {
            DMG_CRIT
        } else if alive {
            DMG_ALIVE
        } else {
            DMG_CHOMP
        };
        let at = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
        let hurt = f.damage(k, o, dmg, HELD, at, i64::from(crit));
        say(f, if tug { 3 } else { 1 }, at, side);
        if hurt {
            let n = f.brain.sarrus[k].bones + 1;
            bones(f, k, n);
        }
        if tug && free(f, o) {
            baby::tug(f, k, foe, t1, side);
            return;
        }
        if hurt && free(f, o) {
            f.brain.sarrus[k].act = Act::Hold {
                from: foe,
                t0: t,
                t1: t1 + HOLD * beat,
                side,
                spins: !alive,
            };
        } else {
            f.knock(o, q, FLICK);
            f.brain.sarrus[k].act = Act::Down { t1: t1 + 0.4 * beat };
        }
        return;
    }
    baby::missed(f, k);
    // nothing in its teeth: a rope?
    let (ax, m) = if teeth[0].abs() > teeth[1].abs() {
        (0, teeth[0])
    } else {
        (1, teeth[1])
    };
    let mut n = [0.0; 2];
    n[ax] = -geom::sign(m);
    let s = &f.brain.sarrus[k];
    let square = -geom::dot(u, n);
    if m.abs() > f.rules.a - ROPE_NEAR && square > 0.5 && t - s.t_rope > ROPE_EVERY * beat && !alive {
        f.brain.sarrus[k].t_rope = t;
        // its teeth on the rope exactly
        let over = (f.rules.a - m.abs()) / square.max(0.3);
        let at = geom::add(teeth, geom::scale(u, over));
        let from = inside(f, geom::add(me, geom::scale(u, over)), 0.65);
        f.balls[k].p = from;
        say(f, 2, at, side);
        let t_go = t1 + TWANG_AT * beat;
        f.ev(
            "sx_rope",
            k as i64,
            vec![fv(at[0]), fv(at[1]), fv(n[0]), fv(n[1]), fv(t_go)],
        );
        f.brain.sarrus[k].act = Act::Rope {
            from,
            n,
            t0: t,
            t1: t_go,
        };
        return;
    }
    say(f, 0, teeth, side);
    // they slipped behind it: the tail has them
    if d < BEHIND && off.abs() > 0.5 * dmath::PI && !lost && !alive {
        let (th, dir) = (f.balls[k].th, if off > 0.0 { -1.0 } else { 1.0 });
        let (ta, tb) = (t1 + BACK_AT * beat, t1 + (BACK_AT + ROUND - SWAT) * beat);
        f.brain.sarrus[k].act = Act::Spin {
            whip: true,
            th,
            dir,
            phi: 0.3 * dmath::PI,
            t0: t,
            t1: ta,
            t2: tb,
            hit: false,
        };
        f.ev("sx_spin", k as i64, vec![fv(dir), fv(ta), fv(tb)]);
        return;
    }
    let chin = f.brain.sarrus[k].bones <= FEWEST && !alive;
    let until = t1 + if chin { 1.4 } else { 0.5 } * beat;
    f.ev("sx_stumble", k as i64, vec![iv(i64::from(chin)), fv(until)]);
    f.brain.sarrus[k].act = Act::Down { t1: until };
}

/// How far round it has spun, of `round` in all: `u` from the start to the tail's landing after `phi`, and `v` from
/// there until it is round.
fn spun(phi: f64, round: f64, u: f64, v: f64) -> f64 {
    if u < 1.0 {
        phi * dmath::pow(clamp(u, 0.0, 1.0), 1.6)
    } else {
        phi + (round - phi) * (1.0 - dmath::pow(1.0 - clamp(v, 0.0, 1.0), 1.4))
    }
}

/// Its body between strides: the wind-up, the lunge, the bite, the spin, the rope, the lost skull.
fn act(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let now_act = f.brain.sarrus[k].act;
    match now_act {
        Act::None => {}
        Act::Wind { t0, t1 } => {
            let aim = guess(f, o, t1 - t);
            face(f, k, ang(geom::sub(aim, me)), TURN, dt);
            // too close for its neck: it leans back off them
            let d = geom::norm(geom::sub(foe, me));
            if d < BITE - 0.15 && t - t0 < COIL * beat {
                let back = geom::scale(unit(geom::sub(me, foe)), LEAN / (COIL * beat) * dt);
                f.balls[k].p = inside(f, geom::add(me, back), 0.65);
            }
            if t + 1e-9 >= t0 + COIL * beat {
                let me = f.balls[k].p;
                let u = dirv(f.balls[k].th);
                let far = clamp(geom::dot(geom::sub(aim, me), u) - BITE, 0.0, LUNGE);
                let to = inside(f, geom::add(me, geom::scale(u, far)), 0.65);
                f.brain.sarrus[k].act = Act::Lunge {
                    from: me,
                    to,
                    t0: t,
                    t1,
                };
                f.ev(
                    "sx_lunge",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(t1)],
                );
            }
        }
        Act::Lunge { from, mut to, t0, t1 } => {
            // its eyes stay on them: the lunge bends after an enemy that moves
            let aim = guess(f, o, t1 - t);
            face(f, k, ang(geom::sub(aim, me)), TURN, dt);
            let q = geom::sub(aim, from);
            let far = clamp(geom::norm(q) - BITE, 0.0, LUNGE);
            to = between(
                to,
                inside(f, geom::add(from, geom::scale(unit(q), far)), 0.65),
                (CHASE * dt).min(1.0),
            );
            f.brain.sarrus[k].act = Act::Lunge { from, to, t0, t1 };
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            f.balls[k].p = between(from, to, u * u);
            if t + 1e-9 >= t1 {
                f.brain.sarrus[k].braced = false;
                bite(f, k, t1);
            }
        }
        Act::Hold {
            from,
            t0,
            t1,
            side,
            spins,
        } => {
            let u = dirv(f.balls[k].th);
            if !free(f, o) {
                f.brain.sarrus[k].act = Act::None;
                return;
            }
            // it is pulled into the middle of the bite, and shaken once
            let e = smooth((t - t0) / (0.12 * beat));
            let sway = dmath::sin((t - t0) / (t1 - t0) * dmath::PI) * -0.22 * side;
            let at = geom::add(me, geom::add(geom::scale(u, BITE), [-u[1] * sway, u[0] * sway]));
            keep(f, o, between(from, at, e));
            if t + 1e-9 >= t1 {
                let w = [-u[1] * side, u[0] * side];
                let way = unit(geom::add(geom::scale(u, 0.45), geom::scale(w, 0.9)));
                fling(f, o, way, FLICK);
                f.ev("sx_let", k as i64, vec![fv(way[0]), fv(way[1])]);
                let s = &mut f.brain.sarrus[k];
                if spins {
                    let th = f.balls[k].th;
                    let (ta, tb) = (t1 + (SWAT - HOLD) * beat, t1 + (ROUND - HOLD) * beat);
                    s.act = Act::Spin {
                        whip: false,
                        th,
                        dir: -side,
                        phi: 0.75 * dmath::PI,
                        t0: t,
                        t1: ta,
                        t2: tb,
                        hit: false,
                    };
                    f.ev("sx_spin", k as i64, vec![fv(-side), fv(ta), fv(tb)]);
                } else {
                    s.act = Act::None;
                }
            }
        }
        Act::Tug { from, t0, t1, side } => baby::pull(f, k, from, t0, t1, side),
        Act::Spin {
            whip,
            th,
            dir,
            mut phi,
            t0,
            t1,
            t2,
            mut hit,
        } => {
            let q = geom::sub(foe, me);
            let d = geom::norm(q);
            if t < t1 {
                // the tail arrives where the enemy is by then
                let to = geom::wrap(ang(q) - (th + dmath::PI)) * dir;
                let to = to.rem_euclid(dmath::TAU);
                let least = if whip { 0.1 } else { 0.5 };
                let want = clamp(to, least * dmath::PI, 1.35 * dmath::PI);
                phi += clamp(want - phi, -6.0 * dt, 6.0 * dt);
                // it swings its hips after an enemy that is getting out of reach
                let short = d - (ROOT + BONE * f.brain.sarrus[k].bones as f64 + radius(f, o) - 0.1);
                let step = clamp(short, 0.0, HIPS * dt);
                f.balls[k].p = inside(f, geom::add(me, geom::scale(unit(q), step)), 0.65);
            } else if !hit {
                hit = true;
                let n = f.brain.sarrus[k].bones;
                let tail = dirv(th + dir * phi + dmath::PI);
                let long = ROOT + BONE * n as f64;
                let on =
                    d < long + radius(f, o) + 0.12 && geom::wrap(ang(q) - ang(tail)).abs() < 0.55 && !f.balls[o].held;
                let at = if on {
                    geom::sub(foe, geom::scale(unit(q), radius(f, o)))
                } else {
                    geom::add(me, geom::scale(tail, long))
                };
                f.ev(
                    "sx_swat",
                    k as i64,
                    vec![iv(i64::from(on)), fv(at[0]), fv(at[1]), iv(n as i64)],
                );
                if on {
                    let w = [-tail[1] * dir, tail[0] * dir];
                    let way = unit(geom::add(geom::scale(w, 0.75), geom::scale(unit(q), 0.65)));
                    let dmg = DMG_TAIL + DMG_TAIL_BONE * n as f64;
                    let v = f.rules.v;
                    if free(f, o) {
                        f.balls[o].v = geom::scale(way, v);
                    }
                    if f.damage(k, o, dmg, "tail", at, 0) {
                        fling(f, o, way, 0.62 + 0.06 * n as f64);
                    }
                }
            }
            let round = if whip { phi + dmath::PI } else { dmath::TAU };
            let a = spun(phi, round, (t - t0) / (t1 - t0), (t - t1) / (t2 - t1));
            f.balls[k].th = geom::wrap(th + dir * a);
            f.brain.sarrus[k].act = if t >= t2 {
                Act::None
            } else {
                Act::Spin {
                    whip,
                    th,
                    dir,
                    phi,
                    t0,
                    t1,
                    t2,
                    hit,
                }
            };
        }
        Act::Rope { from, n, t0, t1 } => {
            // it pulls, in three heaves, and the rope comes with it
            let u = clamp((t - t0) / (t1 - t0), 0.0, 1.0);
            let heave = u + 0.10 * dmath::sin(u * 3.0 * dmath::TAU);
            f.balls[k].p = inside(f, geom::add(from, geom::scale(n, STRETCH * heave)), 0.65);
            face(f, k, ang(geom::scale(n, -1.0)), 3.0, dt);
            if t + 1e-9 >= t1 {
                let from = f.balls[k].p;
                let to = inside(f, geom::add(from, geom::scale(n, FLIGHT)), 0.7);
                let tb = t1 + FLIGHT_BEATS * beat;
                f.brain.sarrus[k].act = Act::Fly {
                    from,
                    to,
                    t0: t,
                    t1: tb,
                    hit: false,
                };
                f.ev(
                    "sx_twang",
                    k as i64,
                    vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(tb)],
                );
            }
        }
        Act::Fly { from, to, t0, t1, hit } => {
            let u = clamp((t - t0) / (t1 - t0), 0.0, 1.0);
            let p = between(from, to, 1.0 - (1.0 - u) * (1.0 - u));
            f.balls[k].p = p;
            let q = geom::sub(foe, p);
            let on = !hit && geom::norm(q) < radius(f, k) + radius(f, o) + 0.45 && !f.balls[o].held;
            if on {
                let at = geom::sub(foe, geom::scale(unit(q), radius(f, o)));
                f.ev("sx_ram", k as i64, vec![fv(at[0]), fv(at[1])]);
                if f.damage(k, o, DMG_TWANG, "twang", at, 0) {
                    fling(
                        f,
                        o,
                        geom::add(unit(q), geom::scale(unit(geom::sub(to, from)), 0.6)),
                        1.0,
                    );
                }
            }
            f.brain.sarrus[k].act = if t >= t1 {
                Act::None
            } else {
                Act::Fly {
                    from,
                    to,
                    t0,
                    t1,
                    hit: hit || on,
                }
            };
        }
        Act::Down { t1 } => {
            if t >= t1 {
                f.brain.sarrus[k].act = Act::None;
            }
        }
        Act::Headless {
            from,
            at,
            t1,
            t2,
            mut snaps,
        } => headless(f, k, from, at, t1, t2, &mut snaps, dt),
        Act::Backwards { t1 } => {
            if t + 1e-9 >= t1 {
                f.brain.sarrus[k].act = Act::None;
                f.ev("sx_skull_right", k as i64, Vec::<Value>::new());
            }
        }
    }
}

/// Without its skull the body feels its way to it; the skull snaps at whoever comes near.
#[allow(clippy::too_many_arguments)]
fn headless(f: &mut Fight, k: usize, from: V2, at: V2, t1: f64, t2: f64, snaps: &mut usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if t < t1 {
        return;
    }
    let me = f.balls[k].p;
    // it finds it in stops and starts, a little to one side and the other
    let left = geom::sub(at, me);
    let far = (geom::norm(left) - 0.45).max(0.0);
    let grope = 0.5 + 0.5 * dmath::sin((t - t1) / beat * dmath::TAU);
    let v = (far / (t2 - t).max(0.05)).min(3.5) * (0.4 + 1.2 * grope);
    let wander = 0.5 * dmath::sin((t - t1) / beat * 2.3);
    let way = dirv(ang(left) + if far > 0.4 { wander } else { 0.0 });
    f.balls[k].p = inside(f, geom::add(me, geom::scale(way, (v * dt).min(far))), 0.65);
    face(f, k, ang(left), 5.0, dt);
    // the skull bites on its own, once a beat
    if *snaps < 3 && t + 1e-9 >= t1 + (*snaps as f64 + 0.5) * beat {
        *snaps += 1;
        let q = geom::sub(f.balls[o].p, at);
        let near = geom::norm(q) < 0.9 && !f.balls[o].held;
        let hurt = near && f.damage(k, o, DMG_SKULL, "skull", at, 0);
        f.ev(
            "sx_skull_snap",
            k as i64,
            vec![fv(at[0]), fv(at[1]), iv(i64::from(hurt))],
        );
    }
    f.brain.sarrus[k].act = Act::Headless {
        from,
        at,
        t1,
        t2,
        snaps: *snaps,
    };
    if t + 1e-9 >= t2 {
        // on it goes, the wrong way round, and off it runs, the wrong way
        let tb = t + WRONG * beat;
        f.brain.sarrus[k].act = Act::Backwards { t1: tb };
        f.ev("sx_skull_on", k as i64, vec![fv(tb)]);
    }
}

/// Moves it along its stride; the stride, once it has landed.
fn tread(f: &mut Fight, k: usize) -> Option<Stride> {
    let t = f.t;
    let st = f.brain.sarrus[k].stride?;
    let u = clamp((t - st.t0) / (st.t1 - st.t0).max(1e-6), 0.0, 1.0);
    f.balls[k].p = between(st.from, st.to, u * u * (1.6 - 0.6 * u));
    if t + 1e-9 < st.t1 {
        return None;
    }
    f.brain.sarrus[k].stride = None;
    f.balls[k].p = st.to;
    f.ev("sx_stomp", k as i64, vec![iv(st.foot), fv(st.to[0]), fv(st.to[1])]);
    Some(st)
}

/// Strides to `to`, landing at `t1`.
fn set_out(f: &mut Fight, k: usize, to: V2, t1: f64, winds: bool) {
    let t = f.t;
    let me = f.balls[k].p;
    let s = &mut f.brain.sarrus[k];
    let foot = s.strides % 2;
    s.strides += 1;
    s.stride = Some(Stride {
        from: me,
        to,
        t0: t,
        t1,
        foot,
        winds,
    });
    f.ev(
        "sx_step",
        k as i64,
        vec![iv(foot), fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(t1)],
    );
}

/// Its footwork on the beat: which stride or bite comes next.
fn plan(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    // a stride under way lands on its beat
    if let Some(st) = tread(f, k) {
        let d = geom::norm(geom::sub(guess(f, o, beat), st.to));
        let idle = f.brain.sarrus[k].act == Act::None;
        if st.winds && idle && d < REACH + LUNGE + 0.1 && f.winner.is_none() {
            let t1 = st.t1 + beat;
            f.brain.sarrus[k].act = Act::Wind { t0: st.t1, t1 };
            f.ev("sx_wind", k as i64, vec![fv(t1)]);
            let aim = guess(f, o, beat);
            let u = unit(geom::sub(aim, st.to));
            let shape = tells::Shape::Line {
                p0: st.to,
                u,
                len: LUNGE + BITE,
                half: 0.5,
            };
            tells::publish(f, k, shape, t1);
        }
    }
    let s = &f.brain.sarrus[k];
    let still = matches!(s.act, Act::None | Act::Spin { .. });
    if !matches!(
        s.act,
        Act::Spin { .. } | Act::Wind { .. } | Act::Lunge { .. } | Act::Hold { .. }
    ) {
        let me = f.balls[k].p;
        let a = ang(geom::sub(f.balls[o].p, me));
        let back = matches!(s.act, Act::Backwards { .. });
        if s.act == Act::None || back {
            face(f, k, if back { a + dmath::PI } else { a }, 0.7 * TURN, dt);
        }
    }
    // the next stride leaves half a beat before the beat it lands on
    let x = now(f, k);
    let n = (x + STEP).floor() as i64;
    let s = &f.brain.sarrus[k];
    if s.k0.is_none() || n <= s.planned || s.stride.is_some() || f.winner.is_some() {
        return;
    }
    let alive = s.alive;
    let back = matches!(s.act, Act::Backwards { .. });
    let free_now =
        s.act == Act::None || matches!(s.act, Act::Spin { t2, .. } if t2 < when(f, k, n as f64) + 0.3 * beat);
    if back {
        // the wrong way, as fast as it can
        f.brain.sarrus[k].planned = n;
        away(f, k, n);
        return;
    }
    if !(still && free_now) {
        return;
    }
    f.brain.sarrus[k].planned = n;
    let m = n - f.brain.sarrus[k].bar;
    if bites_on(alive, m) {
        // out of reach: another running stride instead of a bite
        stride(f, k, n, RUN, false);
        return;
    }
    let winds = bites_on(alive, m + 1);
    let d = geom::norm(geom::sub(f.balls[o].p, f.balls[k].p));
    let long = if d > STAND + STRIDE[0] + LUNGE {
        RUN
    } else {
        STRIDE[usize::from(winds)]
    };
    let rests = !alive && m.rem_euclid(4) == 3 && d < STAND + 0.6;
    if !rests {
        stride(f, k, n, long, winds);
    }
}

/// A stride away from the enemy, landing on beat `n`.
fn away(f: &mut Fight, k: usize, n: i64) {
    let t1 = when(f, k, n as f64);
    let me = f.balls[k].p;
    let to = inside(f, geom::add(me, geom::scale(dirv(f.balls[k].th), RUN)), 0.7);
    set_out(f, k, to, t1, false);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    // how much of a hit lands on it, and how much of a knock
    f.balls[k].resting = true;
    let was = f.brain.sarrus[k].boost;
    let part = if f.brain.sarrus[k].braced { BRACED } else { POISE };
    let b = &mut f.balls[k].boost;
    if *b > was + 0.05 {
        *b = was.max(*b * part);
    }
    f.brain.sarrus[k].boost = *b;
    let s = &f.brain.sarrus[k];
    f.balls[k].guard = if s.alive { FRAIL * SOFT } else { FRAIL };
    wear(f, k);
    baby::step(f, k);
    if f.winner.is_none() {
        meteor::step(f, k, dt);
        amber::step(f, k, dt);
    }
    if busy(&f.brain.sarrus[k]) {
        return;
    }
    let s = &f.brain.sarrus[k];
    let lost = matches!(s.act, Act::Headless { .. });
    if stopped(f, k) || (stunned(f, k) || f.balls[k].boost > KNOCKED) && !lost {
        stop(f, k);
        return;
    }
    act(f, k, dt);
    if !lost {
        plan(f, k, dt);
    }
}

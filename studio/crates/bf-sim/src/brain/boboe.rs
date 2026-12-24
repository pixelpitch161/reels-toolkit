//! BASS OBOE: Holst's Saturn, the Bringer of Old Age (the instrument's one famous solo). Every hit makes the enemy
//! older: its age is the health it has lost, a year for every hundredth, so it dies at a hundred. Everything the
//! fighter uses is a part of a clock or of a birthday, and the shut bass oboe is its tool in every special.
//!
//! Its standard attack is CLOSING TIME ([`closing`]): the instrument comes apart into the two hands of a clock, which
//! snap shut round the enemy on the beat, ten past ten, five past eleven, twelve, while the enemy bounces between
//! them, and squeeze it out sideways into the ropes. The oboe itself moves like a second hand: dead still, then one
//! quick step exactly on the beat ([`walk`]). Its specials: level 2 THE WORKS ([`works`]), level 3 HAPPY RETURNS
//! ([`returns`]), low THE LAST GRAIN ([`grain`]). They go one at a time, and each starts only between two loops of
//! the clock or on the very beat its hands clap shut ([`taken`]).
//!
//! It is a hopper to the engine (`Ball::hopper`): it stands where it is and only slides when it is knocked; its
//! steps are its own.
//!
//! Events of this file: `bo_walk` (from x, y, to x, y, seconds): a step; `bo_age` (the age it reached: 20, 40, 60 or
//! 80; the enemy's x, y): a decade, never inside a special (one that passes inside a special comes as it ends).
//! Each part's own events are described in its file: `bo_*` here and in [`closing`], `bow_*`, `bor_*`, `bog_*` in the
//! specials'.

use bf_core::event::Value;

use super::clamp;
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod closing;
pub mod grain;
pub mod returns;
pub mod works;

/// The fighter.
pub const NAME: &str = "BASS OBOE";

/// Across the screen to the right, and down the screen toward the camera, in the ring's axes.
pub const X: V2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
pub const Z: V2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];

/// The balance: what every hit of its own is multiplied by, and how much of a hit lands on it (it is frail).
pub(crate) const TUNE: f64 = 0.30;
const FRAIL: f64 = 1.85;
/// Old glass: some beats it takes a knock better than others, by up to this share either way.
const BRITTLE: f64 = 0.25;
/// No two of its big blows weigh quite the same: the least and the most of its share a blow does.
const ROLL: [f64; 2] = [0.7, 1.3];
/// Seconds one step of its footwork takes, and the furthest it goes.
pub const STEP_SECS: f64 = 0.10;
/// The boost above which it has lost its footing and takes no step.
const FOOTING: f64 = 0.45;
/// The ages that are a decade's bell.
const DECADES: [i64; 4] = [20, 40, 60, 80];
/// Seconds of daze a held enemy is given each step (so it ends just after it is let go).
pub const DAZE: f64 = 0.05;

/// One step of its footwork under way.
#[derive(Clone, Copy, Debug)]
struct Walk {
    t0: f64,
    secs: f64,
    from: V2,
    to: V2,
}

/// What a BASS OBOE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The ring's half side as the fight began.
    ring: f64,
    /// How much of a hit lands on it this beat.
    guard: f64,
    /// The step under way.
    walk: Option<Walk>,
    /// The last decade whose bell has rung.
    decade: i64,
    /// The standard attack.
    closing: closing::Closing,
    /// The specials, while they are under way.
    works: Option<works::Works>,
    returns: Option<returns::Returns>,
    grain: Option<grain::Grain>,
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a BASS OBOE.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// A point or a way of the ring in the screen's floor axes: across to the right, down toward the camera.
pub fn to_screen(p: V2) -> V2 {
    [geom::dot(p, X), geom::dot(p, Z)]
}

/// The point or way of the ring at `x` across and `z` down the screen.
pub fn from_screen(x: f64, z: f64) -> V2 {
    geom::add(geom::scale(X, x), geom::scale(Z, z))
}

/// Fighter `o`'s age, 0 to 100: the share of its full health it has lost.
pub fn age(f: &Fight, o: usize) -> f64 {
    clamp(100.0 * (1.0 - f.balls[o].hp / f.rules.hp), 0.0, 100.0)
}

/// Whether something besides a hold of ours drives fighter `o` now: grabbed or pinned, in a hop, a step, a strut, a
/// dive or a flight of its own, anchored, smashed or rewinding.
pub(super) fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.air
        || b.walking
        || b.smashed > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether nothing drives fighter `o` now and nothing holds it.
pub(super) fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o) && !super::accordion::busy(f, o) && !super::piano::special(f, o)
}

/// Whether a special can take hold of fighter `o` now: it is free, or a walking bass in mid-step, which is nearly always
/// in one and is planted where it is ([`plant`]).
pub(super) fn takeable(f: &Fight, o: usize) -> bool {
    let walks = f.walk.wstep[o].is_some() && !f.balls[o].held;
    free(f, o) || (walks && !f.balls[o].grabbed && !f.balls[o].pinned && f.balls[o].smashed <= 0.0 && !rewinding(f, o))
}

/// Ends the step a walking bass `o` is in: it stands where it is.
fn plant(f: &mut Fight, o: usize) {
    if f.walk.wstep[o].take().is_some() {
        f.balls[o].walking = false;
    }
}

/// Takes hold of the enemy `o`: until [`release`] the fight does not move it and nothing clashes with it. A walking bass
/// is planted, and takes no step before the first [`carry`].
pub(super) fn seize(f: &mut Fight, o: usize) {
    plant(f, o);
    let b = &mut f.balls[o];
    b.held = true;
    b.stun = b.stun.max(DAZE);
    b.v = geom::scale(X, 1e-3);
}

/// Carries the held enemy to `p` for this step; `dazed`, it starts no attack of its own meanwhile.
pub(super) fn carry(f: &mut Fight, o: usize, p: V2, dazed: bool) {
    let b = &mut f.balls[o];
    b.p = p;
    if dazed {
        b.stun = b.stun.max(DAZE);
    }
}

/// Lets the enemy `o` go along `way` at `speed` units a second: the fight moves it again. A speed above the shared one
/// is a knock's boost, so it is staggered and flies until that has worn off. Its next rope is a slam if it is due one
/// (at most one in twelve beats, the pacing rules').
pub(super) fn release(f: &mut Fight, o: usize, way: V2, speed: f64) {
    let v = f.rules.v;
    let n = geom::norm(way);
    let way = if n > 1e-9 { geom::scale(way, 1.0 / n) } else { X };
    let boost = (speed / v - 1.0).max(0.0);
    let b = &mut f.balls[o];
    b.held = false;
    b.v = geom::scale(way, v * (1.0 + boost));
    b.boost = boost;
    if boost > super::pacing::SLAM_BOOST {
        super::pacing::flung(f, o);
    }
}

/// Whether one of its specials is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.boboe[k];
    s.works.is_some() || s.returns.is_some() || s.grain.is_some()
}

/// Whether fighter `k` is a BASS OBOE whose special has the enemy in hand: the enemy's own specials wait until it lets
/// go.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && special(f, k) && f.balls[1 - k].held
}

/// Whether something keeps fighter `k` from moving or acting: held, grabbed, pinned, in pieces, stunned, rewinding.
pub(super) fn hindered(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k) || stunned(f, k)
}

/// Whether the enemy has drawn the ring in (the SOPRILLO SAX's SMALL WORLD): there is no room for its cake, its wheels
/// or its hourglass until the ropes are back.
fn cramped(f: &Fight, k: usize) -> bool {
    f.rules.a < f.brain.boboe[k].ring - 1e-6
}

/// Whether its special `ab` cannot start now, so it waits for a later beat: another is under way, the hands are out
/// (it starts between two loops, or on the beat they clap shut), the enemy cannot be taken hold of, or the special
/// itself is waiting for its moment.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let ours = matches!(
        ab.kind,
        AbilityKind::TheWorks | AbilityKind::HappyReturns | AbilityKind::LastGrain
    );
    if !ours {
        return false;
    }
    // (the clap that beats the enemy starts nothing more)
    let over = f.winner.is_some() || f.balls.iter().any(|b| b.hp <= 0.0);
    over || special(f, k)
        || !closing::between(f, k)
        || hindered(f, k)
        || cramped(f, k)
        || !takeable(f, 1 - k)
        || match ab.kind {
            AbilityKind::TheWorks => works::waits(f, k),
            AbilityKind::HappyReturns => returns::waits(f, k),
            _ => grain::waits(f, k),
        }
}

/// Whether one of its specials is due and could start on this beat but for the hands: the clock does not open again
/// before it. THE WORKS while it waits for a clean clap is not: only the clock can give it one.
pub(super) fn due(f: &Fight, k: usize) -> bool {
    if hindered(f, k) || cramped(f, k) || !takeable(f, 1 - k) {
        return false;
    }
    let b = &f.balls[k];
    if !b.low_done && b.hp < f.rules.low_hp {
        return !grain::waits(f, k);
    }
    let ripe = |slot: usize| b.ready[slot].is_some_and(|at| f.t >= at - 1e-6);
    (ripe(0) && !works::waits(f, k)) || (ripe(1) && !returns::waits(f, k))
}

/// `fire`'s branch for the BASS OBOE: says whether it took the ability.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    if special(f, k) {
        // (only a stage direction of the workbench asks for a second one)
        return true;
    }
    // the hands let go of the enemy and hand the instrument over
    closing::give_way(f, k);
    plant(f, 1 - k);
    match ab.kind {
        AbilityKind::TheWorks => works::start(f, k),
        AbilityKind::HappyReturns => returns::start(f, k),
        AbilityKind::LastGrain => grain::start(f, k),
        _ => return false,
    }
    true
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.boboe[k].ready {
        return;
    }
    f.balls[k].hopper = true;
    f.brain.boboe[k].ready = true;
    f.brain.boboe[k].ring = f.rules.a;
    f.brain.boboe[k].guard = FRAIL;
}

/// Starts one step of its footwork to `to` (kept inside the ropes), over `secs`.
pub(super) fn walk(f: &mut Fight, k: usize, to: V2, secs: f64) {
    let lim = f.rules.a - radius(f, k) - 1e-3;
    let to = [clamp(to[0], -lim, lim), clamp(to[1], -lim, lim)];
    let (t, from) = (f.t, f.balls[k].p);
    f.brain.boboe[k].walk = Some(Walk { t0: t, secs, from, to });
    f.ev(
        "bo_walk",
        k as i64,
        vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(secs)],
    );
}

/// What a big blow of `dmg` does this time.
pub(super) fn rolled(f: &mut Fight, dmg: f64) -> f64 {
    dmg * f.rng.uniform(ROLL[0], ROLL[1])
}

/// Whether it has its footing: it is not flying from a knock and nothing holds it.
pub(super) fn steady(f: &Fight, k: usize) -> bool {
    !hindered(f, k) && f.balls[k].boost < FOOTING
}

/// The step under way carries it.
fn stride(f: &mut Fight, k: usize) {
    let Some(w) = f.brain.boboe[k].walk else {
        return;
    };
    // a hard knock or a hold in mid-step: it goes where that sends it
    if hindered(f, k) || f.balls[k].boost > 2.0 * FOOTING {
        f.brain.boboe[k].walk = None;
        return;
    }
    let u = clamp((f.t - w.t0) / w.secs.max(1e-6), 0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    f.balls[k].p = geom::add(w.from, geom::scale(geom::sub(w.to, w.from), e));
    if u >= 1.0 {
        f.brain.boboe[k].walk = None;
    }
}

/// The fighter's beat.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    f.brain.boboe[k].guard = FRAIL * f.rng.uniform(1.0 - BRITTLE, 1.0 + BRITTLE);
    if !special(f, k) {
        closing::beat(f, k, kb);
    }
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = f.brain.boboe[k].guard;
    stride(f, k);
    closing::step(f, k, dt);
    works::step(f, k, dt);
    returns::step(f, k, dt);
    grain::step(f, k, dt);
    birthday(f, k);
}

/// A decade's bell: the first moment outside a special that the enemy is 20, 40, 60 or 80. (While a special is about to
/// start, and on the very step the hands clap shut, when one may be, the bell waits.)
fn birthday(f: &mut Fight, k: usize) {
    if special(f, k) || closing::clapped(f, k) || due(f, k) || f.winner.is_some() {
        return;
    }
    let o = 1 - k;
    let now = age(f, o);
    let Some(&reached) = DECADES.iter().rev().find(|&&d| now >= d as f64) else {
        return;
    };
    if reached > f.brain.boboe[k].decade {
        f.brain.boboe[k].decade = reached;
        let at = f.balls[o].p;
        f.ev("bo_age", k as i64, vec![iv(reached), fv(at[0]), fv(at[1])]);
    }
}

//! ACOUSTIC's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-acoustic-rework-design.md`):
//! WHERE'S MY PICK? An ACOUSTIC fights this way in a rework fight whose `forms` gives it form 2; form 1 (its starter)
//! and every fight without `rework` keep the six-string rake and the roster's abilities untouched. A form is frozen
//! once it is merged: a later rework of the Acoustic is a form 3 beside this file.
//!
//! He has lost his pick. It must have fallen into one of his guitars, so he breaks them open one after the other, over
//! the enemy. It is on his own head the whole time.
//!
//! - **SMASH HIT** ([`smash`]), the standard attack, a loop of eight beats: the next guitar comes out, dearer than the
//!   last; its shadow follows the enemy, locks, and the enemy's ball goes through it and WEARS it. Something small
//!   falls out (not the pick: he shakes his head), he strums the guitar the enemy is wearing, takes it by the neck and slings it into the ropes.
//! - **JUST TUNING** ([`tuning`], level 2, form 1's CAPO): a tuning peg in the enemy's side. Sharp, flat, `OK`.
//!   He walks off, stops, comes back for one more. PLING.
//! - **PRESS F** ([`grip`], level 3, form 1's FINGERPICK): the floor is a guitar's neck and a giant hand takes the F
//!   chord on it.
//! - **LOST PICK** ([`lost`], below a quarter of his health, form 1's BIG STRUM): he shakes his biggest guitar out, with
//!   the enemy in it. After it he has his pick, and does not search any more.
//!
//! The roster keeps form 1's names; `bf_core::roster::shown_move` shows these from form 2 on. The rake is off for this
//! form (the schedule asks [`on`]).
//!
//! Whoever he carries, or himself, is where he puts it after every step ([`hold`], as the VIBRAPHONE does it).
//!
//! Events, all of fighter `k`: `ag_pose` (30 a second: see [`pose`]), `ag_guitar` (guitar number, its tag, when it
//! comes down, 1 for a long wind-up, 1 the first time of that tag, the misses before it), `ag_wait` (it comes down then instead), `ag_spot` (x, y, when it lands, 1 for a
//! lob), `ag_lock` (from x, y, stand x, y, spot x, y, when it lands, 1 for a lob), `ag_smash` (tag, spot x, y, 1 if it
//! hit, 1 for a lob, the neck's direction, guitar number), `ag_drop` (what falls out, from x, y, to x, y, who shakes
//! his head), `ag_strum` (which, of how many, the enemy's x, y, 1 with the pick), `ag_say` (0: the enemy points at the pick), `ag_grab`
//! (from x, y), `ag_sling` (middle x, y, from angle, to angle, let go at, slam at, rope x, y), `ag_burst` (x, y, the way
//! it flew x, y, tag), `ag_off` (x, y, why: 0 called off, 1 it falls off, 2 shaken off), `ag_knock` (the pick is
//! knocked off his head and lands on it again). The specials' events are listed in their files. Hits: `smash`, `strum`,
//! `sling`, `rope_slam`, `toy`, `sock`, and the specials' own.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod grip;
pub mod lost;
pub mod smash;
#[cfg(test)]
mod tests;
pub mod tuning;

/// The form of the Acoustic this file is.
pub const FORM: i64 = 2;
const NAME: &str = "ACOUSTIC";

/// The balance: every damage number of this form times [`TUNE`]; how much of a hit lands on him ([`FRAIL`]).
pub(crate) const TUNE: f64 = 2.1;
pub(crate) const FRAIL: f64 = 1.7;
/// What is left of a hit on him while his giant guitar is in play (nobody should die in the middle of a joke).
const GUARDED: f64 = 0.1;
/// How far a heavy hit's strength goes either way: his own dice, without which Auto-balance finds no handicap that
/// makes some pairs even.
const SWAY: f64 = 0.35;
/// The enemy's meeting with the ropes after a throw of his.
const DMG_SLAM: f64 = 3.0;

/// Seconds of daze a carried enemy is given each step.
const DAZE: f64 = 0.05;
/// An enemy he lets go moves at most this fast (units a second) for this long: a hop of its own that went on meanwhile
/// does not snap it across the ring.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// The share of the fight an enemy may have been held before a repeat of a special waits, and before the sling is left
/// out.
const HELD_WAIT: f64 = 0.24;
const HELD_MOST: f64 = 0.27;
/// Beats between two of his specials, and from the start of one to the next of the same (level 2, level 3).
const BREATH: f64 = 3.0;
const AGAIN: [f64; 2] = [24.0, 32.0];
/// How near the enemy he strolls.
const STALK: f64 = 2.3;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub const U2: V2 = [S2, -S2];
pub const D2: V2 = [S2, S2];

/// Whoever he carries: where.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
}

/// What an ACOUSTIC in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The standard attack.
    pub smash: smash::Smash,
    /// The specials, one at a time.
    pub tuning: Option<tuning::Tuning>,
    pub grip: Option<grip::Grip>,
    pub lost: Option<lost::Lost>,
    /// He has found his pick.
    pub found: bool,
    /// When each of the two earned specials may come again, how often each came, and when any special may.
    next: [f64; 2],
    came: [i64; 2],
    calm: f64,
    /// Whom he carries: the enemy, himself; where the enemy he let go was a step ago, and until when that matters.
    foe: Option<Pin>,
    me: Option<Pin>,
    leash: Option<(V2, f64)>,
    /// The heights the picture draws them at (ring units).
    foe_z: f64,
    me_z: f64,
    /// Seconds the enemy has been held.
    held: f64,
    /// Which way he faces, when he last told the picture, and how many of the fight's events he has read.
    th: f64,
    t_pose: f64,
    seen: usize,
    /// The pick has been knocked off his head once.
    knocked: bool,
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

pub(super) fn bv(x: bool) -> Value {
    Value::Int(i64::from(x))
}

pub(super) fn lerp(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

pub(super) fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

pub(super) fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(super) fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// `p` held inside a square of half `lim` (a ring that shrinks can make `lim` small, never negative here).
pub(super) fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How far fighter `o`'s centre may be from the middle on either axis.
pub(super) fn lim_of(f: &Fight, o: usize) -> f64 {
    (f.rules.a - radius(f, o)).max(0.0)
}

/// How far from `p` along the unit vector `u` the line at `lim` is.
pub(super) fn to_rope(p: V2, u: V2, lim: f64) -> f64 {
    let mut d = f64::INFINITY;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            d = d.min((lim.copysign(u[ax]) - p[ax]) / u[ax]);
        }
    }
    if d.is_finite() { d.max(0.0) } else { 0.0 }
}

/// Whether fighter `k` is an ACOUSTIC in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Haste | AbilityKind::Whip | AbilityKind::Sweep)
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

/// Whether fighter `o` can be taken hold of. (One in the middle of a hop of its own can.)
pub(super) fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried
}

/// Whether the enemy has hold of him, so that he can do nothing.
pub(super) fn seized(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.acoustic[k].me.is_none())
}

/// Whether the enemy he carries has been taken from him.
pub(super) fn foe_lost(f: &Fight, k: usize) -> bool {
    f.brain.acoustic[k].foe.is_some() && (gripped(f, 1 - k) || !f.balls[1 - k].carried)
}

/// Whether enemy `o` is already reaching for him: a breath being drawn, a rush, a hold.
fn reaching(f: &Fight, o: usize) -> bool {
    f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Takes the enemy: from now on it is at `p`, `z` high, and too dazed for an attack.
pub(super) fn take(f: &mut Fight, k: usize, p: V2, z: f64) {
    let b = &mut f.balls[1 - k];
    b.carried = true;
    b.boost = 0.0;
    b.p = p;
    let s = &mut f.brain.acoustic[k];
    s.foe = Some(Pin { p });
    s.foe_z = z;
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
pub(super) fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.acoustic[k];
    if s.foe.take().is_none() {
        return;
    }
    s.foe_z = 0.0;
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts him at `p`, `z` high, whatever pushes.
pub(super) fn carry_me(f: &mut Fight, k: usize, p: V2, z: f64) {
    let s = &mut f.brain.acoustic[k];
    s.me = Some(Pin { p });
    s.me_z = z;
    let b = &mut f.balls[k];
    b.carried = true;
    b.boost = 0.0;
    b.p = p;
}

/// He is on his own feet again.
pub(super) fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.acoustic[k];
    if s.me.take().is_none() {
        return;
    }
    s.me_z = 0.0;
    let v = f.rules.v;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.v = if geom::norm(to) > 1e-9 {
        geom::scale(unit(to), v)
    } else {
        [v, 0.0]
    };
    b.boost = 0.0;
}

/// After every step's weapons: whoever he carries is where he carries it, whatever has moved it meanwhile.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.acoustic[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let live = f.t < until && f.brain.acoustic[k].foe.is_none() && !gripped(f, 1 - k);
            let to = if live && d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            f.balls[1 - k].p = to;
            f.brain.acoustic[k].leash = live.then_some((to, until));
        }
        let s = &f.brain.acoustic[k];
        for (own, pin) in [(false, s.foe), (true, s.me)] {
            let Some(pin) = pin else { continue };
            let ball = &mut f.balls[if own { k } else { 1 - k }];
            ball.p = pin.p;
            let n = geom::norm(ball.v);
            if n > 1e-9 {
                ball.v = geom::scale(ball.v, 1e-3 / n);
            }
            if !own {
                ball.stun = ball.stun.max(DAZE);
            }
        }
    }
}

/// How hard a heavy blow comes out.
pub(super) fn sway(f: &mut Fight) -> f64 {
    1.0 + f.rng.uniform(-SWAY, SWAY)
}

/// A hit of his that does not knock its victim away: where it goes is his own business.
pub(super) fn strike(f: &mut Fight, k: usize, dmg: f64, kind: &str, at: V2, sub: i64) -> bool {
    let o = 1 - k;
    let (v, boost) = (f.balls[o].v, f.balls[o].boost);
    let (armed, flown) = (f.brain.pacing.slam_armed[o], f.brain.pacing.t_flown[o]);
    let hit = f.damage(k, o, dmg * TUNE, kind, at, sub);
    if hit {
        f.balls[o].v = v;
        f.balls[o].boost = boost;
        f.brain.pacing.slam_armed[o] = armed;
        f.brain.pacing.t_flown[o] = flown;
    }
    hit
}

/// The enemy meets the ropes at `at`, thrown along `u`: his own slam (the engine's comes once in a dozen beats). It comes off
/// them to the side with more room.
pub(super) fn slam(f: &mut Fight, k: usize, at: V2, u: V2, times: f64) {
    let o = 1 - k;
    let t = f.t;
    let much = sway(f);
    strike(f, k, DMG_SLAM * times * much, "rope_slam", at, 0);
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    let side = if geom::dot(perp(u), at) > 0.0 { -0.45 } else { 0.45 };
    let back = geom::add(geom::scale(u, -1.0), geom::scale(perp(u), side));
    release(f, k, back, 0.55);
}

/// Dazes the enemy for `beats` more.
pub(super) fn daze(f: &mut Fight, k: usize, beats: f64) {
    let secs = beats * f.rules.beat;
    let b = &mut f.balls[1 - k];
    b.stun = b.stun.max(secs);
}

/// The fight's first beat, and the number of the beat this step is on, if it is the first step of one.
pub(super) fn zero(f: &Fight) -> f64 {
    (f.rules.t_fight / f.rules.beat).round() * f.rules.beat
}

pub(super) fn on_beat(f: &Fight) -> Option<i64> {
    let at = |t: f64| ((t - zero(f)) / f.rules.beat + 1e-6).floor() as i64;
    let now = at(f.t);
    (now != at(f.t - f.rules.dt)).then_some(now)
}

/// Whether a special of his is under way.
pub(super) fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.acoustic[k];
    s.tuning.is_some() || s.grip.is_some() || s.lost.is_some()
}

/// The share of the fight so far in which the enemy was held.
fn held_share(f: &Fight, k: usize) -> f64 {
    // (the first bars count as a whole stretch, or one throw at the start would be half the fight)
    f.brain.acoustic[k].held / (f.t - f.rules.t_fight).max(16.0 * f.rules.beat)
}

/// Whether the sling is left out this time.
pub(super) fn too_long_held(f: &Fight, k: usize) -> bool {
    held_share(f, k) > HELD_MOST
}

/// Which of his specials `ab` is: 0 level 2, 1 level 3, 2 low.
fn slot_of(ab: &AbilityCfg) -> Option<usize> {
    match ab.kind {
        AbilityKind::Haste => Some(0),
        AbilityKind::Whip => Some(1),
        AbilityKind::Sweep => Some(2),
        _ => None,
    }
}

/// Whether his special in `slot` may come now, as far as his own rules go (not whether the moment is right).
fn may(f: &Fight, k: usize, slot: usize) -> bool {
    let s = &f.brain.acoustic[k];
    let t = f.t + 1e-6;
    if slot == 2 {
        // (it does not wait for the others' breath)
        return true;
    }
    t >= s.calm
        && t >= s.next[slot]
        && (s.came[slot] == 0 || held_share(f, k) <= HELD_WAIT)
        // the one that has never come goes first
        && !(s.came[slot] > 0 && s.came[1 - slot] == 0 && f.balls[k].ready[1 - slot].is_some_and(|r| t >= r))
}

/// Whether one of his specials is earned and waits for the end of his attack.
pub(super) fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp;
    low || (0..2).any(|i| b.ready[i].is_some_and(|r| f.t + 1e-6 >= r) && may(f, k, i))
}

/// Whether his special `ab` cannot start now.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(slot) = slot_of(ab) else {
        return false;
    };
    let kb = ((f.t - zero(f)) / f.rules.beat).round() as i64;
    let starts = match slot {
        0 => tuning::starts(kb),
        1 => grip::starts(kb),
        _ => lost::starts(kb),
    };
    !starts
        || special(f, k)
        || !f.brain.acoustic[k].smash.idle()
        || !may(f, k, slot)
        || seized(f, k)
        || stunned(f, k)
        || f.balls[k].carried
        || f.winner.is_some()
        || reaching(f, 1 - k)
        || gripped(f, 1 - k)
        || f.balls[1 - k].carried
        || match slot {
            0 => !tuning::fits(f, k),
            1 => !grip::fits(f, k),
            _ => !lost::fits(f, k),
        }
}

/// Whether ACOUSTIC `k` has its enemy in his hands, under his finger or in his giant guitar: its own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.acoustic[k];
    on(f, k) && (s.foe.is_some() || s.grip.is_some() || s.lost.is_some())
}

/// `fire`'s branch for this form; says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let Some(slot) = slot_of(ab) else {
        return false;
    };
    ready(f, k);
    if special(f, k) || seized(f, k) || f.brain.acoustic[k].foe.is_some() {
        // (only the first edition of the ground rules fires a special without asking [`taken`])
        return true;
    }
    smash::call_off(f, k);
    let t = f.t;
    if slot < 2 {
        let s = &mut f.brain.acoustic[k];
        s.came[slot] += 1;
        s.next[slot] = t + AGAIN[slot] * f.rules.beat;
    }
    match slot {
        0 => tuning::start(f, k),
        1 => grip::start(f, k),
        _ => lost::start(f, k),
    }
    true
}

/// A special of his is over: a breath before the next one, and his attack goes on.
pub(super) fn over(f: &mut Fight, k: usize) {
    let t = f.t;
    let s = &mut f.brain.acoustic[k];
    s.calm = t + BREATH * f.rules.beat;
    s.smash.rest(t);
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.acoustic[k].ready {
        return;
    }
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let seen = f.events.len();
    let s = &mut f.brain.acoustic[k];
    s.ready = true;
    s.t_pose = -1.0;
    s.th = ang(to);
    s.seen = seen;
}

/// The hardest hit he took since he last looked.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.acoustic[k].seen.min(f.events.len());
    let most = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .fold(0.0, f64::max);
    f.brain.acoustic[k].seen = f.events.len();
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * FRAIL;
    if scale > 1e-9 { most / scale } else { most }
}

/// Once in a fight, from its sixth bar to its ninth, the pick is knocked off his head, and lands on it again: when the neck of
/// the guitar the enemy wears sweeps over him; and if it has not by then, at the next hard hit he takes.
fn knock_off(f: &mut Fight, k: usize, hurt: f64) {
    let s = &f.brain.acoustic[k];
    let beats = (f.t - zero(f)) / f.rules.beat;
    if s.knocked || s.found || s.lost.is_some() || beats < 22.0 || f.winner.is_some() || !s.smash.can_lose_pick() {
        return;
    }
    let swept = s.smash.neck_line(f.balls[1 - k].p).is_some_and(|(a, b)| {
        let me = f.balls[k].p;
        let ab = geom::sub(b, a);
        let u = clamp(geom::dot(geom::sub(me, a), ab) / geom::dot(ab, ab).max(1e-9), 0.0, 1.0);
        geom::norm(geom::sub(me, lerp(a, b, u))) < 0.55
    });
    if swept || (beats > 34.0 && hurt >= 3.0) {
        f.brain.acoustic[k].knocked = true;
        let p = f.balls[k].p;
        f.ev("ag_knock", k as i64, vec![fv(p[0]), fv(p[1]), bv(swept)]);
    }
}

/// `ag_pose`, 30 a second: what he does (0 strolls, 1 a guitar in his hands, 2 the enemy wears it, 3 he has its neck, 4 he slings
/// it, 5 it flies, 10 tuning, 11 the F, 12 the giant guitar), which way he faces, how high the enemy and he are, the
/// neck's direction, and where the raised guitar's shadow lies (x, y).
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.acoustic[k].t_pose {
        return;
    }
    let s = &mut f.brain.acoustic[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let mode = if s.tuning.is_some() {
        10
    } else if s.grip.is_some() {
        11
    } else if s.lost.is_some() {
        12
    } else {
        s.smash.code()
    };
    let at = s.smash.spot();
    let data = vec![
        iv(mode),
        fv(s.th),
        fv(s.foe_z),
        fv(s.me_z),
        fv(s.smash.neck()),
        fv(at[0]),
        fv(at[1]),
    ];
    f.ev("ag_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = if f.brain.acoustic[k].lost.as_ref().is_some_and(lost::Lost::guarded) {
        GUARDED * FRAIL
    } else {
        FRAIL
    };
    let hurt = hurt(f, k);
    if f.winner.is_none() {
        tuning::step(f, k);
        grip::step(f, k);
        lost::step(f, k);
        smash::step(f, k);
        knock_off(f, k, hurt);
    }
    if f.brain.acoustic[k].foe.is_some() || f.balls[1 - k].stun > 0.0 {
        f.brain.acoustic[k].held += dt;
    }
    // he faces the enemy
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let s = &mut f.brain.acoustic[k];
    if geom::norm(to) > 0.2 {
        let want = ang(to);
        s.th += geom::wrap(want - s.th) * (1.0 - dmath::exp(-12.0 * dt));
    }
    f.balls[k].th = s.th.rem_euclid(2.0 * PI);
    pose(f, k);
}

/// Straight to `spot` at up to `pace`, easing in.
pub(super) fn go(v: &View, spot: V2, pace: f64) -> Want {
    let to = geom::sub(inside(spot, v.lim), v.me);
    let d = geom::norm(to);
    Want {
        dir: if d > 0.05 { unit(to) } else { v.u },
        pace: clamp(d / (v.v * 0.15), 0.02, pace),
        turn: 900.0,
        accel: 18.0,
        ropes: true,
    }
}

/// What he wants for this step (`None`: the fighter is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    if let Some(w) = tuning::want(f, k, v)
        .or_else(|| grip::want(f, k, v))
        .or_else(|| lost::want(f, k, v))
        .or_else(|| smash::want(f, k, v))
    {
        return Some(w);
    }
    let w = blocks::circle(v, STALK, 1.1);
    Some(blocks::dodge(f, k, v, w))
}

/// What the ACOUSTIC's enemy wants while he has his back turned to it ([`tuning::sneak`]).
pub fn sneaks(f: &Fight, k: usize, v: &View) -> Option<Want> {
    if on(f, 1 - k) { tuning::sneak(f, 1 - k, v) } else { None }
}

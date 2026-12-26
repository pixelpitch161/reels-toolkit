//! TIMPANI's second form, its rework of Dec 23, 2026: **THE FLYING SAUCER** (design
//! `docs/studio/2026-12-23-timpani-rework-design.md`). A kettledrum already is one: a copper bowl, a hoop with eight
//! screws for lamps, a pair of mallets for antennae. It has come to steal a cow, and the enemy got in the way. A TIMPANI
//! fights this way in a rework fight whose `forms` gives it form 2; form 1 (TWO KETTLES, `crate::kinds::kettles`) and
//! every fight without `rework` are untouched. A form is frozen once it is merged: a later rework is a form 3 beside
//! this file.
//!
//! Its standard attack is **ABDUCTION**, a loop of one bar with its blow on the bar's first beat:
//!
//! - beat 1, *BOM*: the mallets strike its skin, the light goes out and what hung in it drops ([`Ending::Drop`]), or is
//!   swung out into the ropes ([`Ending::Swing`]); half a beat later the cow, if it hung there too, lands on top;
//! - beat 2, *bom*: it has darted aside and rams the enemy with its copper belly;
//! - beat 3: it stops above the enemy; a ring on the floor follows whoever stands there and is fixed ([`LOCK`]) a moment
//!   before
//! - the light comes on, late in the beat ([`up`] says when: a lift takes about as long at every tempo), looks
//!   round a little ([`LATE`]) and lifts what stands in it. Whoever hangs there can still attack.
//!
//! An enemy that a move of its own drives cannot be lifted: the saucer sits down on it instead ([`Mode::Flop`]). One
//! that got away has the cow slung at it ([`cow`]).
//!
//! Its level 2 special is HOLY COW ([`holy`], in PEDAL SLIDE's place), its level 3 CROP CIRCLE ([`crop`], in
//! CROSS-STICKING's), its low-HP special MOTHERSHIP ([`mother`], in FULL SET's). They start on a bar's first beat, one
//! at a time, with [`BETWEEN`] bars of the loop between them; the first two start with the enemy in the light.
//!
//! It is a hopper ([`Ball::hopper`](crate::ball::Ball)): nothing moves it but its own darts and what knocks it. How high
//! everything is is worked out here, so that what falls lands on its beat, and told to the picture 30 times a second
//! (`tk_pose`).
//!
//! Events, its own (the specials' are in their files): `tk_pose` (its height, the enemy's, the cow's x, y, height, what
//! the cow is doing ([`cow::Doing::code`]), the way it slides x, y, the ring's x, y, 0 no ring, 1 it follows, 2 it is
//! fixed, 1 while the light is on, 1 while the enemy is out of sight); `tk_dart` (from x, y, to x, y, seconds, what for:
//! 0 aside, 1 the ram, 2 above the enemy, 3 the cow); `tk_ring` (x, y, radius, seconds until the light); `tk_light`
//! (1 on, 0 out, seconds until the bar's first beat); `tk_catch` (the enemy's x, y, where it lands x, y, 0 a drop, 1 a
//! swing, seconds until then, 1 with the cow); `tk_bom` (x, y, how: 0 a drop, 1 a swing, 2 sat on, 1 when it hit);
//! `tk_ram` (x, y, way x, y, 1 when it hit); `tk_miss`; `tk_sling` (x, y, way x, y); `tk_moo` (x, y); `tk_thud` (the cow
//! lands: x, y, 1 on the enemy); `tk_skid` (the cow hits the enemy: x, y); `tk_slip` (it lost what it carried). Hits:
//! `drop`, `swing`, `flop`, `ram`, `cowdrop`, `cowslide`.

use bf_core::dmath;
use bf_core::event::Value;

use super::tells::{self, Shape};
use super::{clamp, pacing, unit};
use crate::ball::Slot;
use crate::fight::{Fight, radius, rewinding};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod cow;
pub mod crop;
pub mod holy;
pub mod mother;
#[cfg(test)]
mod tests;

/// The form of the Timpani this file is.
pub const FORM: i64 = 2;

/// Beats in its loop: a bar.
pub const BAR: f64 = 4.0;
/// Beats after the drop that it darts aside, comes back for the ram, rams, turns to the next lift, and is above the
/// enemy.
pub const SLIP: f64 = 0.5;
pub const GO: f64 = 0.72;
pub const RAM: f64 = 1.0;
pub const STALK: f64 = 1.45;
pub const OVER: f64 = 2.0;
/// Beats before the light that the ring on the floor stops following, and until when the light looks round.
pub const LOCK: f64 = 0.5;
pub const LATE: f64 = 0.45;
/// Beats before the light until which it can still go above the enemy, when something held it up.
const LATER: f64 = 0.3;
/// A lift: its beats, and the least and most seconds it takes at any tempo.
pub const LIFT: f64 = 1.33;
const LIFT_SECS: (f64, f64) = (0.48, 0.74);
/// The shares of a lift that go up, and down again.
const UP: f64 = 0.46;
pub const DOWN: f64 = 0.36;
/// How high it lifts, in units; and at most what a fall of that long can start from.
pub const HIGH: f64 = 1.95;
const GRAVITY: f64 = 92.0;

/// How high it hovers, low in the ring, when it rams, and above what hangs in its light.
pub const HOVER: f64 = 1.05;
const LOW: f64 = 0.35;
pub const ABOVE: f64 = 2.45;
/// How far behind the enemy (away from the camera) it hangs while it is above it.
pub const BEHIND: f64 = 1.25;
/// How near a rope the enemy stands to be swung into it, and how far it swings the other way first.
const NEAR_ROPE: f64 = 1.15;
const BACK: f64 = 0.95;
/// How high the enemy is when it meets the ropes in a swing.
pub const ROPE_H: f64 = 1.05;
/// The light's radius on the floor, how fast the ring follows, and how fast the light looks round.
pub const LIGHT_R: f64 = 1.0;
const FOLLOW: f64 = 6.5;
const LOOKS: f64 = 3.2;
/// How far beside the ring's middle its aim can be.
const SWAY: f64 = 0.45;
/// From where it rams, and how near it must come.
const LANE: f64 = 2.1;
const TOUCH: f64 = 1.8;

/// Balance: every hit of its own times this.
pub(crate) const TUNE: f64 = 2.4;
/// How much of a hit lands on it.
pub(crate) const FRAIL: f64 = 2.0;
/// Damage, before [`dice`].
const DMG_DROP: f64 = 4.4 * TUNE;
const DMG_FLOP: f64 = 3.6 * TUNE;
const DMG_RAM: f64 = 1.2 * TUNE;
/// The speed boosts: off the floor, off the ropes, off the belly.
const BOUNCE: f64 = 0.75;
const SLUNG: f64 = 2.2;
const RAMMED: f64 = 1.35;
/// How much harder or softer than its number a hit can be.
const SWING_OF_DICE: f64 = 0.42;

/// Bars of its loop between two specials, and how many bars a special waits for the light to bring it the enemy.
const BETWEEN: i64 = 3;
const KEEP: i64 = 1;
/// Beats a special that could not start waits for its moment (fights without the rework's ground rules).
const WAIT: f64 = 8.0;
/// Seconds of daze the enemy is given each step a special has it.
pub(crate) const DAZE: f64 = 0.05;
/// A pose this often.
const POSE: f64 = 1.0 / 30.0;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub const U: V2 = [S2, -S2];
pub const D: V2 = [S2, S2];

/// How a lift ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending {
    /// Straight down.
    Drop,
    /// Out into the ropes this way.
    Swing(V2),
}

/// The enemy in the light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lift {
    /// When it was caught, and the bar's first beat, when it lands.
    pub t0: f64,
    pub t1: f64,
    /// Where it was caught, and where it lands.
    pub from: V2,
    pub to: V2,
    /// How high it goes.
    pub high: f64,
    pub ending: Ending,
    /// Whether the cow hangs there too.
    pub cow: bool,
    /// Whether a special takes over on the first beat: it is not dropped before that.
    pub keep: bool,
}

/// A dart in a straight line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dart {
    t0: f64,
    t1: f64,
    from: V2,
    to: V2,
    h0: f64,
    h1: f64,
}

/// What the saucer is doing between two darts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mode {
    /// It hovers where it is; a knock carries it.
    #[default]
    Drift,
    /// It darts.
    Dart(Dart),
    /// It comes for the ram: from where, since when.
    Ram(V2, f64),
    /// It is above the ring on the floor, and keeps above it.
    Over,
    /// It has the enemy in its light.
    Lift(Lift),
    /// It sits down on an enemy it could not lift, on the bar's first beat: from when, from where, how high.
    Flop(f64, V2, f64),
    /// It has the cow instead, and slings it on the bar's first beat.
    Fetch,
    /// A special has it.
    Special,
}

/// Its specials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    Holy,
    Crop,
    Mother,
}

impl Special {
    fn of(kind: &AbilityKind) -> Option<Special> {
        match kind {
            AbilityKind::PedalSlide => Some(Special::Holy),
            AbilityKind::Haste => Some(Special::Crop),
            AbilityKind::FullSet => Some(Special::Mother),
            _ => None,
        }
    }
}

/// What a TIMPANI in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The bar it is in, and how many of the bar's marks it has handled.
    bar: i64,
    done: usize,
    pub mode: Mode,
    /// The ring on the floor, and whether it is fixed.
    ring: Option<(V2, bool)>,
    /// How far beside the enemy the ring aims this bar.
    off: V2,
    /// Whether the light is on.
    light: bool,
    /// How high it is, and the enemy; the enemy's fall after a swing (since when, from how high, how long).
    pub h: f64,
    pub foe_h: f64,
    fall: Option<(f64, f64, f64)>,
    /// Whether the enemy is out of sight.
    pub gone: bool,
    /// Where the enemy is held, whatever its own weapon says.
    pin: Option<V2>,
    /// Whether the last lift ended in the ropes.
    swung: bool,
    pub cow: cow::Cow,
    /// Its specials under way; how many of each it has started.
    pub holy: Option<holy::Holy>,
    pub crop: Option<crop::Crop>,
    pub mother: Option<mother::Mother>,
    pub crops: i64,
    last_was_holy: bool,
    /// Whether it is after the cow, to sling it.
    fetch: bool,
    /// The bar its last special ended in, bars a special has waited with nobody in the light, and one that waits for its
    /// moment, since when.
    last: Option<i64>,
    kept: i64,
    waiting: Option<(Special, f64)>,
    t_pose: f64,
}

// ------------------------------------------------------------------ small things

pub(crate) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(crate) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// `u` from 0 to 1, slow at both ends.
pub(crate) fn ease(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Fast off the mark, then slower, 0 to 1.
pub(crate) fn ease_out(u: f64) -> f64 {
    let u = 1.0 - clamp(u, 0.0, 1.0);
    1.0 - u * u * u
}

/// A point `u` of the way from `a` to `b`.
pub(crate) fn mix(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

pub(crate) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// `p` kept inside `lim` on both axes.
pub(crate) fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// A place on the floor `x` to the right of the middle and `y` nearer to the camera, as the screen shows it.
pub(crate) fn at(x: f64, y: f64) -> V2 {
    geom::add(geom::scale(U, x), geom::scale(D, y))
}

/// Whether fighter `k` is a TIMPANI in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].cfg.name == "TIMPANI"
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && Special::of(kind).is_some()
}

/// Beats since the fight started.
fn cyc(f: &Fight) -> f64 {
    (f.t - f.rules.t_fight) / f.rules.beat
}

/// When beat `b` of bar `bar` is.
fn when(f: &Fight, bar: i64, b: f64) -> f64 {
    f.rules.t_fight + (bar as f64 * BAR + b) * f.rules.beat
}

/// The beats a lift takes at this fight's tempo.
pub fn up(f: &Fight) -> f64 {
    clamp(LIFT * f.rules.beat, LIFT_SECS.0, LIFT_SECS.1) / f.rules.beat
}

/// Whether this step is a bar's first beat.
fn on_the_one(f: &Fight) -> bool {
    let c = cyc(f) + 1e-6;
    let into = c - BAR * (c / BAR).floor();
    into < 2.0 * f.rules.dt / f.rules.beat
}

/// The limit of fighter `k`'s middle.
pub(crate) fn lim(f: &Fight, k: usize) -> f64 {
    (f.rules.a - radius(f, k)).max(0.1)
}

/// Whether something besides a hold drives fighter `o` now: grabbed or pinned, in a hop, a step, a strut, a dive or
/// a flight of its own, anchored, smashed, sunk in shadow or rewinding.
pub(crate) fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.air
        || b.walking
        || b.carried
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether nothing drives or holds fighter `o` now: the light can lift it.
pub(crate) fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o) && !super::piano::special(f, o)
}

/// Whether something else has hold of the saucer, or it is out of its senses.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.carried
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.anc.is_some()
        || b.stun > 0.0
        || rewinding(f, k)
}

/// Whether one of fighter `k`'s specials is under way.
pub fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.timpani[k];
    s.holy.is_some() || s.crop.is_some() || s.mother.is_some()
}

/// Whether TIMPANI `k` has its enemy in a special: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && busy(f, k)
}

/// Whether fighter `k` is a TIMPANI that nothing reaches now: high above the ring with the enemy in a special, or out of
/// the picture while its mother plays.
pub fn beyond(f: &Fight, k: usize) -> bool {
    let s = &f.brain.timpani[k];
    s.holy.is_some() || s.crop.is_some() || s.mother.as_ref().is_some_and(|m| m.out(f))
}

/// A hit's number: never the same twice.
pub(crate) fn dice(f: &mut Fight, dmg: f64) -> f64 {
    dmg * f.rng.uniform(1.0 - SWING_OF_DICE, 1.0 + SWING_OF_DICE)
}

/// Whether a hit of `dmg` by fighter `k` leaves the enemy on its feet: what happens inside the hull, or on the mother's
/// skin, does not knock out (nobody should go down out of sight).
pub(crate) fn leaves_standing(f: &Fight, k: usize, dmg: f64) -> bool {
    let b = &f.balls[1 - k];
    let side = f.rules.dmg_side.map_or(1.0, |side| side[k]);
    let guard = if b.resting { b.guard } else { 1.0 };
    b.hp > dmg * f.rules.dmg_scale * side * guard + 0.5
}

/// A hit that does not send the enemy anywhere by itself: the caller says where it goes.
pub(crate) fn strike(f: &mut Fight, k: usize, dmg: f64, how: &str, p: V2) -> bool {
    let o = 1 - k;
    let dmg = dice(f, dmg);
    let (flown, armed) = (f.brain.pacing.t_flown[o], f.brain.pacing.slam_armed[o]);
    let hit = f.damage(k, o, dmg, how, p, 0);
    f.brain.pacing.t_flown[o] = flown;
    f.brain.pacing.slam_armed[o] = armed;
    hit
}

/// The same for a small blow on the way to a special's last one.
pub(crate) fn nudge(f: &mut Fight, k: usize, dmg: f64, how: &str, p: V2) -> bool {
    leaves_standing(f, k, dmg * (1.0 + SWING_OF_DICE)) && strike(f, k, dmg, how, p)
}

/// The enemy is at `p`, and nothing else moves it.
pub(crate) fn carry(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let p = inside(p, lim(f, o));
    f.brain.timpani[k].pin = Some(p);
    let b = &mut f.balls[o];
    b.held = true;
    b.boost = 0.0;
    b.v = geom::scale(U, 1e-3);
    b.p = p;
}

/// Lets the enemy go: the fight moves it again, along `to` with a speed boost of `boost`.
pub(crate) fn release(f: &mut Fight, k: usize, to: V2, boost: f64) {
    let o = 1 - k;
    f.brain.timpani[k].pin = None;
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.held = false;
    b.v = geom::scale(if geom::norm(to) > 1e-9 { unit(to) } else { U }, v);
    b.boost = boost;
}

/// Puts the saucer at `p`, `h` high.
pub(crate) fn place(f: &mut Fight, k: usize, p: V2, h: f64) {
    let q = inside(p, lim(f, k));
    let dt = f.rules.dt;
    let b = &mut f.balls[k];
    let v = geom::div(geom::sub(q, b.p), dt);
    b.p = q;
    b.boost = 0.0;
    // what aims ahead of it sees where it is going
    b.v = if geom::norm(v) > 1e-3 { v } else { geom::scale(U, 1e-3) };
    f.brain.timpani[k].h = h;
}

/// Where the saucer hangs above a place on the floor: behind it, inside the ropes.
pub(crate) fn perch(f: &Fight, k: usize, p: V2) -> V2 {
    inside(geom::sub(p, geom::scale(D, BEHIND)), lim(f, k))
}

/// The place nearest to `p` that the saucer can hang above, [`BEHIND`] it.
pub(crate) fn under(f: &Fight, k: usize, p: V2) -> V2 {
    let l = lim(f, k);
    let mut q = inside(p, lim(f, 1 - k));
    for _ in 0..24 {
        let me = geom::sub(q, geom::scale(D, BEHIND));
        if me[0].abs() <= l + 1e-9 && me[1].abs() <= l + 1e-9 {
            return q;
        }
        // toward the camera and the middle
        let to = geom::sub(at(0.0, 0.4), q);
        q = geom::add(q, geom::scale(to, 0.1));
    }
    q
}

/// Starts a dart to `to`, `h1` high at its end, that is there at `t1`.
fn dart(f: &mut Fight, k: usize, to: V2, h1: f64, t1: f64, what: i64) {
    let from = f.balls[k].p;
    let to = inside(to, lim(f, k));
    let t0 = f.t;
    let h0 = f.brain.timpani[k].h;
    f.brain.timpani[k].mode = Mode::Dart(Dart {
        t0,
        t1: t1.max(t0 + f.rules.dt),
        from,
        to,
        h0,
        h1,
    });
    f.ev(
        "tk_dart",
        k as i64,
        vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(t1 - t0), iv(what)],
    );
}

/// The light goes on or out.
fn light(f: &mut Fight, k: usize, on: bool) {
    if f.brain.timpani[k].light == on {
        return;
    }
    f.brain.timpani[k].light = on;
    let left = (BAR - cyc(f).rem_euclid(BAR)) * f.rules.beat;
    f.ev("tk_light", k as i64, vec![iv(i64::from(on)), fv(left)]);
}

/// It lets go of what it carries where it is, and hovers.
fn slip(f: &mut Fight, k: usize) {
    let was = f.brain.timpani[k].mode;
    light(f, k, false);
    let s = &mut f.brain.timpani[k];
    s.ring = None;
    s.mode = Mode::Drift;
    if let Mode::Lift(l) = was {
        let (t, h) = (f.t, f.brain.timpani[k].foe_h);
        f.brain.timpani[k].fall = Some((t, h, 0.16));
        if f.brain.timpani[k].pin.is_some() {
            let p = f.balls[1 - k].p;
            if driven(f, 1 - k) {
                // its own move has it now
                f.brain.timpani[k].pin = None;
                f.balls[1 - k].held = false;
            } else {
                release(f, k, geom::sub(p, l.from), 0.2);
            }
        }
        f.ev("tk_slip", k as i64, Vec::new());
    }
    cow::let_go(f, k);
}

// ------------------------------------------------------------------ the specials' moment

/// Whether fighter `k`'s special in `slot` is due at `t`.
fn ready_at(f: &Fight, k: usize, slot: Slot, t: f64) -> bool {
    f.balls[k].ready[slot.index()].is_some_and(|r| t >= r - 1e-6)
}

/// Whether bar `bar` is too soon after the last special.
fn soon(f: &Fight, k: usize, bar: i64) -> bool {
    f.brain.timpani[k].last.is_some_and(|b| bar < b + BETWEEN)
}

/// The bar this step is in.
fn bar_now(f: &Fight) -> i64 {
    ((cyc(f) + 1e-6) / BAR).floor() as i64
}

/// Whether one of the two specials that take the enemy out of the light is due on the first beat of bar `bar`.
fn next_due(f: &Fight, k: usize, bar: i64) -> bool {
    let t = when(f, bar, 0.0);
    f.rules.edition() >= 2 && !soon(f, k, bar) && [Slot::Unlock1, Slot::Unlock2].iter().any(|&s| ready_at(f, k, s, t))
}

/// Whether nothing stops fighter `k` from starting `what` now.
fn may(f: &Fight, k: usize) -> bool {
    f.winner.is_none()
        && !busy(f, k)
        && !lost(f, k)
        && (matches!(f.brain.timpani[k].mode, Mode::Lift(_)) || free(f, 1 - k))
}

/// Whether its special `ab` cannot start now: they go one at a time, on a bar's first beat, and the two earned ones out
/// of the light. One that waits is announced (its banner up) only when it starts.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(what) = Special::of(&ab.kind) else {
        return false;
    };
    let s = &f.brain.timpani[k];
    let empty = what != Special::Mother && !matches!(s.mode, Mode::Lift(_)) && s.kept <= KEEP;
    let other = what == Special::Holy && s.holies_wait(f, k);
    !on_the_one(f) || empty || other || (what != Special::Mother && soon(f, k, bar_now(f))) || !may(f, k)
}

impl State {
    /// With both earned specials waiting they take turns: HOLY COW waits when it was the last one.
    fn holies_wait(&self, f: &Fight, k: usize) -> bool {
        self.last_was_holy && f.balls[k].cfg.unlock2.kind == AbilityKind::Haste && ready_at(f, k, Slot::Unlock2, f.t)
    }
}

/// `fire`'s branch for this form: says whether it took the special. One that cannot start now (a fight under the first
/// edition of the ground rules fires it whatever the moment) waits for the next bar where it can, up to [`WAIT`] beats.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(what) = Special::of(&ab.kind) else {
        return false;
    };
    if on_the_one(f) && may(f, k) {
        begin(f, k, what);
    } else {
        f.brain.timpani[k].waiting = Some((what, f.t));
    }
    true
}

/// Starts a special.
fn begin(f: &mut Fight, k: usize, what: Special) {
    let s = &mut f.brain.timpani[k];
    s.waiting = None;
    s.kept = 0;
    s.ring = None;
    s.fall = None;
    s.mode = Mode::Special;
    s.last_was_holy = what == Special::Holy;
    match what {
        Special::Holy => holy::start(f, k),
        Special::Crop => crop::start(f, k),
        Special::Mother => mother::start(f, k),
    }
}

/// A special is over: the loop goes on.
pub(crate) fn finished(f: &mut Fight, k: usize) {
    light(f, k, false);
    let bar = bar_now(f);
    let s = &mut f.brain.timpani[k];
    s.mode = Mode::Drift;
    s.last = Some(bar);
    s.gone = false;
    s.foe_h = 0.0;
    f.balls[k].air = false;
}

/// A special is broken off, or the fight is over: everybody is let go where they are.
pub(crate) fn broken(f: &mut Fight, k: usize) {
    if f.brain.timpani[k].pin.is_some() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.3);
    }
    let s = &mut f.brain.timpani[k];
    let (t, h) = (f.t, s.foe_h);
    s.holy = None;
    s.crop = None;
    s.mother = None;
    finished(f, k);
    f.brain.timpani[k].fall = Some((t, h, 0.2));
    cow::back(f, k);
    f.ev("tk_slip", k as i64, Vec::new());
}

// ------------------------------------------------------------------ the loop

/// The first step of a fight: it hovers over its corner with the cow in its light.
fn set_up(f: &mut Fight, k: usize) {
    if f.brain.timpani[k].ready {
        return;
    }
    let me = f.balls[k].p;
    f.balls[k].hopper = true;
    f.balls[k].v = geom::scale(U, 1e-3);
    let s = &mut f.brain.timpani[k];
    s.ready = true;
    s.h = cow::STOLEN + ABOVE;
    s.t_pose = f64::NEG_INFINITY;
    s.light = true;
    let l = lim(f, k);
    f.brain.timpani[k].cow = cow::Cow::stolen(inside(geom::add(me, geom::scale(D, BEHIND)), l - 0.2), f.t);
}

/// The blow on the bar's first beat.
fn land(f: &mut Fight, k: usize) {
    let Mode::Lift(l) = f.brain.timpani[k].mode else {
        return;
    };
    light(f, k, false);
    let o = 1 - k;
    carry(f, k, l.to);
    let p = f.balls[o].p;
    let (how, hit) = match l.ending {
        Ending::Drop => {
            // it bounces off the floor, on toward the middle or to a side
            let turn = f.rng.uniform(-1.3, 1.3);
            let to = unit(geom::sub(at(0.0, 0.3), p));
            let (c, s) = (dmath::cos(turn), dmath::sin(turn));
            let way = [to[0] * c - to[1] * s, to[0] * s + to[1] * c];
            let hit = strike(f, k, DMG_DROP, "drop", p);
            release(f, k, way, BOUNCE);
            (0, hit)
        }
        Ending::Swing(n) => {
            let hit = strike(f, k, DMG_DROP, "swing", geom::add(p, geom::scale(n, 0.4)));
            let turn = f.rng.uniform(-0.45, 0.45);
            let (c, s) = (dmath::cos(turn), dmath::sin(turn));
            let b = geom::scale(n, -1.0);
            release(f, k, [b[0] * c - b[1] * s, b[0] * s + b[1] * c], SLUNG);
            let (t, beat) = (f.t, f.rules.beat);
            f.brain.timpani[k].fall = Some((t, ROPE_H, 0.5 * beat));
            (1, hit)
        }
    };
    let s = &mut f.brain.timpani[k];
    s.swung = how == 1;
    s.mode = Mode::Drift;
    s.ring = None;
    if l.ending == Ending::Drop {
        s.foe_h = 0.0;
    }
    f.ev(
        "tk_bom",
        k as i64,
        vec![fv(p[0]), fv(p[1]), iv(how), iv(i64::from(hit))],
    );
    if l.cow {
        cow::on_top(f, k);
    }
}

/// The saucer has sat down on an enemy it could not lift.
fn sit(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let d = geom::sub(foe, me);
    let there = geom::norm(d) < TOUCH;
    let hit = there && {
        let hit = strike(f, k, DMG_FLOP, "flop", foe);
        if hit && free(f, o) {
            let boost = &mut f.balls[o].boost;
            *boost = boost.max(BOUNCE);
        }
        hit
    };
    let s = &mut f.brain.timpani[k];
    s.mode = Mode::Drift;
    s.ring = None;
    f.ev(
        "tk_bom",
        k as i64,
        vec![fv(foe[0]), fv(foe[1]), iv(2), iv(i64::from(hit))],
    );
}

/// The light has the enemy.
fn catch(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let bar = f.brain.timpani[k].bar;
    let (t, t1) = (f.t, when(f, bar + 1, 0.0));
    let from = f.balls[o].p;
    let l = lim(f, o);
    let fall = DOWN * (t1 - t);
    let high = HIGH.min(0.5 * GRAVITY * fall * fall);
    let keep = next_due(f, k, bar + 1);
    // a rope near by, and no corner
    let near = (0..2).find(|&ax| l - from[ax].abs() < NEAR_ROPE);
    let n = near.map(|ax| {
        let mut n = [0.0, 0.0];
        n[ax] = 1.0_f64.copysign(from[ax]);
        n
    });
    let corner = (0..2).all(|ax| l - from[ax].abs() < NEAR_ROPE);
    let last = f.brain.timpani[k].swung;
    let ending = match n {
        // (not up the picture, where the saucer itself is in the way)
        Some(n) if !corner && !last && !keep => Ending::Swing(n),
        _ => Ending::Drop,
    };
    let to = match ending {
        Ending::Swing(n) => {
            let ax = usize::from(n[0] == 0.0);
            let mut q = from;
            q[ax] = l.copysign(n[ax]);
            q
        }
        Ending::Drop => {
            let a = f.rng.uniform(0.0, dmath::TAU);
            let r = f.rng.uniform(0.0, 0.7);
            under(f, k, geom::add(from, [r * dmath::cos(a), r * dmath::sin(a)]))
        }
    };
    let ring = f.brain.timpani[k].ring.map_or(from, |r| r.0);
    let cow = f.brain.timpani[k].cow.joins(ring);
    if cow {
        cow::lift(f, k);
    }
    f.balls[o].boost = 0.0;
    let s = &mut f.brain.timpani[k];
    s.fall = None;
    s.kept = 0;
    s.mode = Mode::Lift(Lift {
        t0: t,
        t1,
        from,
        to,
        high,
        ending,
        cow,
        keep,
    });
    carry(f, k, from);
    f.ev(
        "tk_catch",
        k as i64,
        vec![
            fv(from[0]),
            fv(from[1]),
            fv(to[0]),
            fv(to[1]),
            iv(i64::from(ending != Ending::Drop)),
            fv(t1 - t),
            iv(i64::from(cow)),
        ],
    );
}

/// Where the enemy is `u` (0 to 1) into a lift, and how high.
fn hang(l: &Lift, u: f64) -> (V2, f64) {
    let rise = clamp(u / UP, 0.0, 1.0);
    // a little too far, and back: the load is on a spring
    let spring = ease(rise) + 0.12 * dmath::sin(dmath::PI * clamp((u - 0.75 * UP) / (0.6 * UP), 0.0, 1.0));
    match l.ending {
        Ending::Drop => {
            let p = mix(l.from, l.to, ease(u / (1.0 - DOWN)));
            let v = if l.keep {
                0.0
            } else {
                clamp((u - (1.0 - DOWN)) / DOWN, 0.0, 1.0)
            };
            (p, l.high * spring * (1.0 - v * v))
        }
        Ending::Swing(n) => {
            let back = geom::sub(l.from, geom::scale(n, BACK));
            let p = if u < 0.5 {
                mix(l.from, back, ease(u / 0.5))
            } else {
                let v = (u - 0.5) / 0.5;
                mix(back, l.to, v * v * (1.6 - 0.6 * v))
            };
            let v = clamp((u - 0.5) / 0.5, 0.0, 1.0);
            // down through the bottom of the swing and up at the ropes
            let dip = dmath::sin(dmath::PI * v);
            let h = lerp(l.high * spring, ROPE_H, v) - 0.45 * dip;
            (p, h.max(0.05))
        }
    }
}

/// The marks of a bar.
const MARKS: usize = 9;

/// The beat of mark `i`.
fn mark(f: &Fight, i: usize) -> f64 {
    let on = BAR - up(f);
    match i {
        0 => 0.0,
        1 => SLIP,
        2 => GO,
        3 => RAM,
        4 => STALK,
        5 => OVER,
        6 => on - LOCK,
        7 => on,
        _ => on + LATE,
    }
}

/// Mark `i` of bar `bar`.
fn at_mark(f: &mut Fight, k: usize, bar: i64, i: usize) {
    let o = 1 - k;
    if i == 0 {
        first(f, k, bar);
        return;
    }
    if busy(f, k) || lost(f, k) || f.winner.is_some() {
        return;
    }
    let mode = f.brain.timpani[k].mode;
    let sees = !f.brain.timpani[k].gone && !f.balls[o].carried;
    let beat = f.rules.beat;
    match i {
        // (the fight's first bar: the cow is still in the light)
        1 if bar > 0 && mode == Mode::Drift => slip_aside(f, k),
        2 if bar > 0 && !matches!(mode, Mode::Over | Mode::Fetch) && sees => {
            let from = f.balls[k].p;
            f.brain.timpani[k].mode = Mode::Ram(from, f.t);
            let foe = f.balls[o].p;
            f.ev(
                "tk_dart",
                k as i64,
                vec![
                    fv(from[0]),
                    fv(from[1]),
                    fv(foe[0]),
                    fv(foe[1]),
                    fv((RAM - GO) * beat),
                    iv(1),
                ],
            );
        }
        3 if bar == 0 => {
            light(f, k, false);
            cow::let_go(f, k);
        }
        3 if matches!(mode, Mode::Ram(..)) => ram(f, k),
        4 => {
            let a = f.rng.uniform(0.0, dmath::TAU);
            let r = SWAY * f.rng.random();
            let foe = f.balls[o].p;
            let s = &mut f.brain.timpani[k];
            s.off = [r * dmath::cos(a), r * dmath::sin(a)];
            s.ring = Some((foe, false));
            // it takes the cow along the second time, and now and then after that
            if (bar % 4 == 1 || s.swung && bar % 4 == 3) && s.cow.up_for_it() {
                let c = s.cow.p;
                dart(f, k, perch(f, k, c), cow::STOLEN + ABOVE, when(f, bar, OVER - 0.12), 3);
            }
        }
        5 => {
            if f.brain.timpani[k].cow.under(f.balls[k].p) && bar % 4 != 0 {
                cow::lift(f, k);
            }
            let s = &f.brain.timpani[k];
            let to = perch(f, k, s.ring.map_or(f.balls[o].p, |r| r.0));
            let from = f.balls[k].p;
            f.brain.timpani[k].mode = Mode::Over;
            f.ev(
                "tk_dart",
                k as i64,
                vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(0.3 * beat), iv(2)],
            );
        }
        6 if mode == Mode::Over => {
            if let Some((p, fixed)) = f.brain.timpani[k].ring.as_mut() {
                *fixed = true;
                let p = *p;
                let secs = LOCK * beat;
                f.ev("tk_ring", k as i64, vec![fv(p[0]), fv(p[1]), fv(LIGHT_R), fv(secs)]);
                let shape = Shape::Circle { c: p, r: LIGHT_R };
                let until = f.t + secs + 0.02;
                tells::publish(f, k, shape, until);
            }
        }
        7 if mode == Mode::Over => {
            light(f, k, true);
            look(f, k);
        }
        8 if mode == Mode::Over => {
            // nobody in the light
            light(f, k, false);
            let (foe, t) = (f.balls[o].p, f.t);
            let near = geom::norm(geom::sub(foe, f.balls[k].p)) < 3.0;
            f.brain.timpani[k].ring = None;
            if !free(f, o) && near && !f.balls[o].carried {
                let (p, h) = (f.balls[k].p, f.brain.timpani[k].h);
                f.brain.timpani[k].mode = Mode::Flop(t, p, h);
            } else {
                f.ev("tk_miss", k as i64, Vec::new());
                f.brain.timpani[k].mode = Mode::Fetch;
                let s = &f.brain.timpani[k];
                if s.cow.up_for_it() {
                    let (c, h) = (s.cow.p, cow::SLUNG + ABOVE);
                    let t1 = when(f, bar, BAR - 0.3);
                    dart(f, k, perch(f, k, c), h, t1, 3);
                    f.brain.timpani[k].fetch = true;
                }
            }
        }
        _ => {}
    }
}

/// The light looks for the enemy.
fn look(f: &mut Fight, k: usize) {
    let o = 1 - k;
    if let Some((ring, _)) = f.brain.timpani[k].ring
        && geom::norm(geom::sub(f.balls[o].p, ring)) < LIGHT_R
        && free(f, o)
        && f.balls[o].shield <= 0.0
    {
        catch(f, k);
    }
}

/// A bar's first beat.
fn first(f: &mut Fight, k: usize, bar: i64) {
    // a special that could not start when it was called
    if let Some((what, since)) = f.brain.timpani[k].waiting {
        if f.t > since + WAIT * f.rules.beat || f.winner.is_some() {
            f.brain.timpani[k].waiting = None;
        } else if may(f, k) {
            begin(f, k, what);
            return;
        }
    }
    if busy(f, k) {
        return;
    }
    if next_due(f, k, bar) {
        let s = &mut f.brain.timpani[k];
        s.kept = if matches!(s.mode, Mode::Lift(_)) { 0 } else { s.kept + 1 };
    }
    match f.brain.timpani[k].mode {
        // (what hangs on for a special is dropped after all when the engine does not fire it: [`step`])
        Mode::Lift(l) if l.keep && next_due(f, k, bar) && may(f, k) && !low_due(f, k) => {}
        Mode::Lift(_) => land(f, k),
        Mode::Flop(..) => sit(f, k),
        Mode::Fetch | Mode::Dart(_) => {
            if f.brain.timpani[k].fetch && !lost(f, k) {
                cow::sling(f, k);
            }
            f.brain.timpani[k].mode = Mode::Drift;
        }
        _ => {}
    }
    f.brain.timpani[k].fetch = false;
}

/// Whether MOTHERSHIP is due.
fn low_due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    !b.low_done && b.hp < f.rules.low_hp
}

/// It darts to where it rams from: beside the enemy, a straight run away, on whichever side has the room.
fn slip_aside(f: &mut Fight, k: usize) {
    let foe = f.balls[1 - k].p;
    let l = lim(f, k);
    let first = f.rng.integers(4);
    let mut best = (f64::NEG_INFINITY, foe);
    for i in 0..4 {
        // along the ring's own axes: right angles
        let u = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]][((first + i) % 4) as usize];
        let q = inside(geom::add(foe, geom::scale(u, LANE)), l);
        let room = geom::norm(geom::sub(q, foe)) - 0.15 * i as f64;
        if room > best.0 {
            best = (room, q);
        }
    }
    let t1 = f.t + 0.2 * f.rules.beat;
    dart(f, k, best.1, HOVER, t1, 0);
}

/// The belly is there.
fn ram(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let Mode::Ram(from, _) = f.brain.timpani[k].mode else {
        return;
    };
    f.brain.timpani[k].mode = Mode::Drift;
    let way = geom::sub(foe, from);
    let way = if geom::norm(way) > 0.05 { unit(way) } else { U };
    let p = geom::sub(foe, geom::scale(way, radius(f, o)));
    let hit = geom::norm(geom::sub(foe, me)) < TOUCH && !f.balls[o].held && strike(f, k, DMG_RAM, "ram", p);
    if hit && free(f, o) {
        f.knock(o, way, 0.5);
        let b = &mut f.balls[o];
        b.boost = b.boost.max(RAMMED);
    }
    f.ev(
        "tk_ram",
        k as i64,
        vec![fv(p[0]), fv(p[1]), fv(way[0]), fv(way[1]), iv(i64::from(hit))],
    );
}

/// The ring on the floor goes after the enemy.
fn follow(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let Some((p, fixed)) = f.brain.timpani[k].ring else {
        return;
    };
    let lit = f.brain.timpani[k].light;
    let (speed, aim) = if lit {
        (LOOKS, f.balls[o].p)
    } else if fixed {
        return;
    } else {
        let left = (BAR - up(f) - cyc(f).rem_euclid(BAR)).max(0.0) * f.rules.beat;
        let ahead = super::lead(f, f.balls[k].p, o, left.min(0.35));
        let off = f.brain.timpani[k].off;
        (FOLLOW, geom::add(f.balls[o].p, geom::add(ahead, off)))
    };
    let aim = inside(aim, lim(f, o));
    let d = geom::sub(aim, p);
    let far = geom::norm(d);
    let q = if far > speed * dt {
        geom::add(p, geom::scale(d, speed * dt / far))
    } else {
        aim
    };
    f.brain.timpani[k].ring = Some((q, fixed));
}

/// Where the saucer is this step.
fn moves(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let t = f.t;
    let me = f.balls[k].p;
    match f.brain.timpani[k].mode {
        Mode::Drift => {
            let s = &mut f.brain.timpani[k];
            // it bobs up off its blow, and down again
            s.h += (HOVER - s.h) * (1.0 - dmath::exp(-9.0 * dt));
            let b = &mut f.balls[k];
            if b.boost < 0.05 {
                b.v = geom::scale(U, 1e-3);
            }
        }
        Mode::Dart(d) => {
            let u = clamp((t - d.t0) / (d.t1 - d.t0), 0.0, 1.0);
            place(f, k, mix(d.from, d.to, ease_out(u)), lerp(d.h0, d.h1, ease(u)));
            if u >= 1.0 {
                let s = &mut f.brain.timpani[k];
                if s.fetch {
                    s.mode = Mode::Fetch;
                    s.light = true;
                    cow::lift(f, k);
                } else {
                    s.mode = Mode::Drift;
                }
            }
        }
        Mode::Ram(from, t0) => {
            let u = clamp((t - t0) / ((RAM - GO) * f.rules.beat), 0.0, 1.0);
            let foe = f.balls[o].p;
            let d = geom::sub(foe, from);
            let far = (geom::norm(d) - 1.12).max(0.0);
            let to = geom::add(from, geom::scale(unit(d), far));
            let h = lerp(HOVER, LOW, ease(u));
            place(f, k, mix(from, to, u * u), h);
        }
        Mode::Over => {
            let Some((ring, _)) = f.brain.timpani[k].ring else {
                return;
            };
            let to = perch(f, k, ring);
            let d = geom::sub(to, me);
            let far = geom::norm(d);
            let most = 26.0 * dt;
            let q = if far > most {
                geom::add(me, geom::scale(d, most / far))
            } else {
                to
            };
            let h = f.brain.timpani[k].h;
            let up = HIGH + ABOVE;
            place(f, k, q, h + (up - h) * (1.0 - dmath::exp(-16.0 * dt)));
        }
        Mode::Lift(l) => {
            let u = clamp((t - l.t0) / (l.t1 - l.t0), 0.0, 1.0);
            let (p, h) = hang(&l, u);
            carry(f, k, p);
            f.brain.timpani[k].foe_h = h;
            // the load pulls it down a little, and when it is gone the saucer jumps
            let out = 1.0 - DOWN;
            let sag = 0.35 * dmath::sin(dmath::PI * clamp(u / 0.35, 0.0, 1.0));
            let over = match l.ending {
                Ending::Swing(n) => geom::sub(p, geom::scale(n, 0.45 * dmath::sin(dmath::PI * u))),
                Ending::Drop => p,
            };
            let gone = l.ending == Ending::Drop && !l.keep && u >= out;
            if gone {
                light(f, k, false);
            }
            let top = l.high.max(HIGH) + ABOVE - sag + if gone { 0.4 * ease((u - out) / DOWN) } else { 0.0 };
            let to = perch(f, k, over);
            // (it was above the ring, and slides over)
            let q = mix(me, to, 1.0 - dmath::exp(-18.0 * dt));
            place(f, k, q, top);
        }
        Mode::Flop(t0, from, h0) => {
            let t1 = when(f, f.brain.timpani[k].bar + 1, 0.0);
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            // up, and down on it
            let foe = f.balls[o].p;
            let h = if u < 0.5 {
                h0 + 0.6 * ease(u / 0.5)
            } else {
                let v = (u - 0.5) / 0.5;
                lerp(h0 + 0.6, LOW + 0.55, v * v)
            };
            let to = perch_near(f, k, foe);
            place(f, k, mix(from, to, ease(u)), h);
        }
        Mode::Fetch | Mode::Special => {
            // (it holds still)
            let h = f.brain.timpani[k].h;
            if f.brain.timpani[k].mode == Mode::Fetch {
                place(f, k, me, h);
            }
        }
    }
}

/// Where it sits down on an enemy that stands at `p`: a little behind it.
fn perch_near(f: &Fight, k: usize, p: V2) -> V2 {
    inside(geom::sub(p, geom::scale(D, 0.35)), lim(f, k))
}

/// The enemy's height when nothing holds it any more.
fn falls(f: &mut Fight, k: usize) {
    let t = f.t;
    let s = &mut f.brain.timpani[k];
    if matches!(s.mode, Mode::Lift(_) | Mode::Special) {
        return;
    }
    s.foe_h = match s.fall {
        Some((t0, h, secs)) if t < t0 + secs => {
            let u = (t - t0) / secs;
            h * (1.0 - u * u)
        }
        _ => {
            s.fall = None;
            0.0
        }
    };
}

/// How much of a hit lands on it.
fn guard(f: &mut Fight, k: usize) {
    let share = if f.brain.timpani[k].mother.is_some() {
        mother::GUARD
    } else {
        FRAIL
    };
    let b = &mut f.balls[k];
    b.resting = true;
    b.guard = share;
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    if !on(f, k) {
        return;
    }
    set_up(f, k);
    if f.winner.is_some() {
        // let go of whatever it holds
        if busy(f, k) {
            broken(f, k);
        } else {
            slip(f, k);
        }
        falls(f, k);
        cow::step(f, k, dt);
        f.balls[k].air = false;
        return;
    }
    // something took it, or what hangs in its light
    if !busy(f, k) {
        let lift = match f.brain.timpani[k].mode {
            Mode::Lift(l) => Some(l),
            _ => None,
        };
        let torn = lift.is_some() && driven(f, 1 - k);
        // (what lets go on this very step has let go: a grab on the same beat comes too late)
        let lands = lift.is_some_and(|l| f.t + dt >= l.t1);
        if torn || (lost(f, k) && !lands && f.brain.timpani[k].mode != Mode::Drift) {
            slip(f, k);
        }
    }
    holy::step(f, k);
    crop::step(f, k);
    mother::step(f, k);
    let now = cyc(f) + 1e-6;
    loop {
        let s = &f.brain.timpani[k];
        let (bar, i) = (s.bar, s.done);
        if i >= MARKS {
            f.brain.timpani[k].bar += 1;
            f.brain.timpani[k].done = 0;
            continue;
        }
        if now < bar as f64 * BAR + mark(f, i) {
            break;
        }
        f.brain.timpani[k].done += 1;
        at_mark(f, k, bar, i);
    }
    // something held it when it should have gone above the enemy: it goes now, as long as there is time
    let s = &f.brain.timpani[k];
    let into = now - s.bar as f64 * BAR;
    if s.mode == Mode::Drift && into > OVER && into < BAR - up(f) - LATER && !busy(f, k) && !lost(f, k) {
        let bar = s.bar;
        at_mark(f, k, bar, 4);
        at_mark(f, k, bar, 5);
        if f.brain.timpani[k].done > 6 {
            at_mark(f, k, bar, 6);
        }
    }
    if !busy(f, k) && !lost(f, k) {
        follow(f, k, dt);
        if f.brain.timpani[k].light && f.brain.timpani[k].mode == Mode::Over {
            look(f, k);
        }
        moves(f, k, dt);
        // kept for a special that the engine did not fire after all
        if let Mode::Lift(l) = f.brain.timpani[k].mode
            && f.t > l.t1 + 1.5 * dt
        {
            land(f, k);
        }
    }
    // above the enemy it is clear of it, wherever the ropes leave it to hang
    let above = matches!(
        f.brain.timpani[k].mode,
        Mode::Over | Mode::Lift(_) | Mode::Special | Mode::Flop(..)
    );
    f.balls[k].air = above && !lost(f, k);
    falls(f, k);
    cow::step(f, k, dt);
    guard(f, k);
}

/// After every fighter's step: what the light or a special has is where it has it, whatever the enemy's own weapon did;
/// and the pose for the picture.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) || !f.brain.timpani[k].ready {
            continue;
        }
        if let Some(p) = f.brain.timpani[k].pin {
            let b = &mut f.balls[1 - k];
            b.p = p;
            b.held = true;
            b.boost = 0.0;
        }
        if f.t + 1e-9 < f.brain.timpani[k].t_pose + POSE {
            continue;
        }
        let t = f.t;
        let s = &mut f.brain.timpani[k];
        s.t_pose = if t - s.t_pose < 2.0 * POSE { s.t_pose + POSE } else { t };
        let (ring, how) = match s.ring {
            Some((p, fixed)) => (p, 1 + i64::from(fixed)),
            None => ([0.0, 0.0], 0),
        };
        let c = &s.cow;
        let data = vec![
            fv(s.h),
            fv(s.foe_h),
            fv(c.p[0]),
            fv(c.p[1]),
            fv(c.h),
            iv(c.doing.code()),
            fv(c.v[0]),
            fv(c.v[1]),
            fv(ring[0]),
            fv(ring[1]),
            iv(how),
            iv(i64::from(s.light)),
            iv(i64::from(s.gone)),
        ];
        f.ev("tk_pose", k as i64, data);
    }
}

/// The part of `pacing` it uses for a throw into the ropes: the slam is counted.
pub(crate) fn flung(f: &mut Fight, k: usize) {
    pacing::flung(f, 1 - k);
}

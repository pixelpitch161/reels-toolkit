//! DRUMS' second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-drums-rework-design.md`): THE WIND-UP DRUMMER,
//! the toy monkey with two cymbals and a key in its back. DRUMS fights this way in a rework fight whose `forms` gives it
//! form 2; form 1 (its starter, the drumhead's rings) and every fight without `rework` stay as they are. A form is frozen
//! once it is merged: a later rework is a form 3 beside this file.
//!
//! **Hitting it only winds it up.** It has one meter, the key ([`State::key`], 0 to [`FULL`] clicks): a hit it takes is a
//! click, a clap that lands is two. How far it is wound is its gear, and a gear is a groove, one bar long ([`CLAPS`]): it claps on 1; on 1
//! and 3; on 1, the "and" of 2, and 4; and fully wound on every beat, for one bar, after which it falls over backwards and
//! claps at the sky for three beats, and is unwound. A gear changes on the first beat of a bar only.
//!
//! Its standard attack is **CLAP TRAP** ([`Clap`]): it waddles at the enemy, sets its aim half a beat before the clap,
//! hops in, and claps. What becomes of the enemy between the cymbals depends on how far off it stood ([`Out`]): flat as a
//! coin or a pancake, squirted out like soap, popped up on to the drum on its head and batted away by its tail, or, already
//! flat, clapped round again. When it claps thin air it shivers. An enemy out of its reach has a cymbal rolled at it like a hoop.
//! When the enemy's special came to nothing it claps at the viewer, slowly, three times.
//!
//! Its specials are HEAD EMPTY ([`empty`]), HAT TRICK ([`hat`]) and ROUND OF APPLAUSE ([`applause`]), one at a time, from the first
//! beat of a bar.
//!
//! Whoever is thrown or put somewhere is [`Ball::carried`](crate::ball::Ball): [`hold`] puts them on their [`Leg`] after
//! every step, whatever their own weapon did.
//!
//! Events (ring frame x, z; angles in radians in that frame; times in seconds; heights in ring units above the floor):
//! `dk_ready`; `dk_face` (its facing now); `dk_gear` (gear 1 to 4, from when, the key's clicks);
//! `dk_key` (clicks now, why: 0 a hit, 1 a clap, 2 unwound, 3 somebody turned it);
//! `dk_arm` (which clap; when it claps; the angle; its place then x, z; 0 a clap, 1 the hoop, 2 a slow clap);
//! `dk_clap` (which; x, z between the cymbals; the angle; what came of it: [`Out`]; the gear; how long they stay shut);
//! `dk_flat` (how: 0 on its edge, 1 on the floor; the angle; until when); `dk_stamp` (x, z; 0 or 1); `dk_tok` (x, z; which bounce);
//! `dk_bat` (x, z; the angle it is batted); `dk_shiver` (until when);
//! `dk_topple` (the angle it falls along, until when); `dk_up`;
//! `dk_hoop` (from x, z; to x, z; when it leaves; when it is there; when it is back); `dk_hooped` (x, z);
//! `dk_slow` (the first of the three); `dk_break` (a special broken off);
//! `dk_leg` (whose: 0 its own, 1 the enemy's; from x, z; to x, z; when it starts and ends; the heights at both ends and of the arc between; how:
//! [`How`]); `dk_off` (whose: it moves by itself again). Hits: `clap`, `soap`, `hat`, `bat`, `stamp`, `round`, `hoop`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::View;
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod applause;
pub mod empty;
pub mod hat;

#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "DRUMS";
pub const FORM: i64 = 2;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];
/// The angle at which it looks at the viewer.
const TO_US: f64 = PI / 4.0;

/// Clicks of the key when it is fully wound, and those that reach each gear.
pub const FULL: f64 = 12.0;
const GEARS: [f64; 4] = [0.0, 4.0, 8.0, FULL];
/// The beats of a bar it claps on, gear by gear.
pub const CLAPS: [&[f64]; 4] = [&[0.0], &[0.0, 2.0], &[0.0, 1.5, 3.0], &[0.0, 1.0, 2.0, 3.0]];
/// Three slow claps at the viewer.
const SLOW: &[f64] = &[0.0, 1.0, 2.0];
/// Clicks for a hit it takes (one in half a beat at most, [`MOST`] in a bar) and for a clap that lands.
const CLICK_HIT: f64 = 1.0;
const CLICK_CLAP: f64 = 2.0;
const MOST: i64 = 4;

/// Beats before the clap at which it sets its aim and hops, and how far it can hop.
const LOCK: f64 = 0.5;
const HOP: f64 = 0.9;
/// The error of its aim (radians, the spread of it), and how fast it turns (radians a second).
const ERR: f64 = 0.27;
const TURN: f64 = 4.0;
/// How far from its middle the cymbals catch: from, to, to either side (by its level).
const NEAREST: f64 = 0.95;
const FURTHEST: f64 = 2.4;
const ASIDE: [f64; 3] = [0.84, 0.92, 1.0];
/// Up to here the enemy pops up; up to here it is flat; beyond it squirts out.
const POPS: f64 = 1.36;
const SLIPS: f64 = 1.88;
/// Where the cymbals meet, from its middle.
pub const MEET: f64 = 1.6;
/// How far from the enemy it likes to stand, and the units a second it walks.
const STANDS: f64 = 1.75;
const WALK: f64 = 2.45;

/// Beats the cymbals stay shut on somebody, and an enemy stays flat after that.
const SHUT: f64 = 0.4;
const FLAT: f64 = 1.75;
/// It shivers this long after a clap at thin air.
const SHIVER: f64 = 0.75;
/// How long it lies on its back, in beats, and how much more a hit counts then.
const LIES: f64 = 3.0;
const SOFT: f64 = 1.5;
/// The hoop: units a second, how near its line it hits, and from how far off it is rolled.
const HOOP_V: f64 = 6.6;
const HOOP_AT: f64 = 1.0;
const HOOP_FROM: f64 = 3.15;
/// The top of the drum on its head.
pub const HAT_Z: f64 = 2.6;

/// Balance: every number of its damage, times this.
pub(crate) const TUNE: f64 = 2.8;
/// Every hit on it counts this many times (through the ball's `guard`).
pub(crate) const FRAIL: f64 = 1.4;
/// A clap, by its gear.
const DMG_CLAP: [f64; 4] = [3.8 * TUNE, 3.4 * TUNE, 3.2 * TUNE, 3.0 * TUNE];
/// What a clap that squirts them out, or pops them up, does of that.
const PART: f64 = 0.67;
const DMG_STAMP: f64 = 0.7 * TUNE;
const DMG_BAT: f64 = 0.8 * TUNE;
const DMG_HOOP: f64 = 2.2 * TUNE;
/// How much a hit differs from one time to the next (this much more or less).
const SWING: f64 = 0.35;
/// The knocks.
const KNOCK_COIN: f64 = 0.95;
const KNOCK_PUCK: f64 = 1.05;
const KNOCK_SOAP: f64 = 1.25;
const KNOCK_HOOP: f64 = 0.6;
const KNOCK_BAT: f64 = 0.7;
/// Seconds of daze given each step to an enemy that must not do anything.
const DAZE: f64 = 0.05;

/// Bars from the end of a special to the next one at the earliest; bars a special that is due may keep the clap waiting.
const BREATH: f64 = 2.0;
const HOPES: i64 = 1;
/// For so many beats from the moment its low special is due a hit on it counts what it does in that special.
const WAITS: f64 = 10.0;
/// A special of the enemy that did less than this (of a hundred) in this many beats came to nothing; at most so many slow
/// claps in a fight, and so many beats between two.
const FLOP: f64 = 2.5;
const FLOP_IN: f64 = 9.0;
const SLOWS: i64 = 2;
const SLOW_GAP: f64 = 32.0;

/// How a [`Leg`] is gone: at one pace, easing in and out, rushing off and easing out, or falling (slow, then fast).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Even = 0,
    Ease = 1,
    Out = 2,
    In = 3,
}

/// What came of a clap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// Thin air.
    Miss = 0,
    /// Flat, and off on its edge like a coin.
    Coin = 1,
    /// Flat on the floor: stamped on, and off like a puck.
    Pancake = 2,
    /// Too far out: it squirts away like soap.
    Soap = 3,
    /// Too near: up, on to the drum on its head, and batted away.
    Hat = 4,
    /// It was flat already: clapped round again.
    Round = 5,
    /// They have it, but something else holds it where it is.
    Clang = 6,
}

/// A way somebody is taken: from `a` to `b`, from `t0` to `t1`, at the heights `z0` to `z1` with an arc `h` high between.
#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub a: V2,
    pub b: V2,
    pub t0: f64,
    pub t1: f64,
    pub z0: f64,
    pub z1: f64,
    pub h: f64,
    pub how: How,
}

impl Leg {
    /// Standing at `p`.
    pub fn still(p: V2, t: f64) -> Leg {
        Leg {
            a: p,
            b: p,
            t0: t,
            t1: t,
            z0: 0.0,
            z1: 0.0,
            h: 0.0,
            how: How::Even,
        }
    }

    /// From `a` to `b` along the floor.
    pub fn floor(a: V2, b: V2, t0: f64, t1: f64, how: How) -> Leg {
        Leg {
            a,
            b,
            t0,
            t1,
            how,
            ..Leg::still(a, t0)
        }
    }

    /// The same, `h` high in the middle.
    pub fn over(self, h: f64) -> Leg {
        Leg { h, ..self }
    }

    /// Where that is at `t`.
    pub fn at(&self, t: f64) -> V2 {
        if self.t1 - self.t0 < 1e-9 {
            return if t < self.t0 { self.a } else { self.b };
        }
        let u = clamp((t - self.t0) / (self.t1 - self.t0), 0.0, 1.0);
        let e = match self.how {
            How::Even => u,
            How::Ease => u * u * (3.0 - 2.0 * u),
            How::Out => 1.0 - (1.0 - u) * (1.0 - u),
            How::In => u * u,
        };
        geom::add(self.a, geom::scale(geom::sub(self.b, self.a), e))
    }
}

/// Somebody it has hold of: their leg, and whether their weapon sleeps too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    leg: Leg,
    whole: bool,
}

/// What a clap is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Clap = 0,
    Hoop = 1,
    Slow = 2,
}

/// One clap: aimed, and not clapped yet.
#[derive(Clone, Copy, Debug)]
struct Clap {
    no: i64,
    kind: Kind,
    /// When, and at what angle.
    t: f64,
    ang: f64,
}

/// What it does with an enemy it has clapped, or it with itself, until it can clap again.
#[derive(Clone, Copy, Debug)]
enum After {
    /// The cymbals are shut on them until `t`; then off they go along `ang`; `stamps`: it stamps on them first.
    Shut { t: f64, ang: f64, out: Out, stamps: bool },
    /// It hops up and down on them: the time of the next stamp, and which it is.
    Stamp { t: f64, ang: f64, i: i64 },
    /// They are on their way to the drum on its head, there at `t`; `quick`: batted away at once.
    Up { t: f64, quick: bool },
    /// They are on their way up from it, and its tail bats them away at `t`.
    Bat { t: f64 },
    /// It shivers, or stands there, until `t`.
    Still { t: f64 },
}

/// The hoop under way: along its line until `t1`, and back in its hand at `t2`.
#[derive(Clone, Copy, Debug)]
struct Hoop {
    a: V2,
    b: V2,
    t0: f64,
    t1: f64,
    t2: f64,
    hit: bool,
}

/// How a bar goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Bar {
    #[default]
    Groove,
    /// Three slow claps at the viewer.
    Slow,
    /// It lies on its back.
    Down,
}

/// What DRUMS of form 2 remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The last beat of the fight it has counted, and the bar whose groove is set.
    count: i64,
    /// Which way it faces, and when it last said so.
    pub face: f64,
    told: (f64, f64),
    /// The key's clicks; the hits that wound it this bar, and the last of them.
    pub key: f64,
    wound: i64,
    t_wound: f64,
    /// Its gear (0 to 3) in this bar and in the next, and how each goes.
    pub gear: usize,
    next: Option<(usize, Bar)>,
    bar: Bar,
    /// The crowd has wound it: never below its second gear again, and it does not fall over any more.
    pub wide_awake: bool,
    /// The clap that is aimed, the last lock it has dealt with, how many there were, how many in a row went wrong, how many landed.
    clap: Option<Clap>,
    locked: f64,
    claps: i64,
    missed: i64,
    pub landed: i64,
    after: Option<After>,
    hoop: Option<Hoop>,
    /// The enemy flies off its hat, or shoots out from under its feet, until then; the way, and the knock it gets there.
    flies: Option<(f64, f64, f64)>,
    /// Until when the enemy is flat.
    flat: f64,
    /// Until when it lies on its back.
    down: Option<f64>,
    /// The way round the enemy it wants to stand at next.
    stand: f64,
    /// The enemy's special it is watching: since when, what it has done, and the slow claps so far (how many, the last one).
    watch: Option<(f64, f64)>,
    flopped: bool,
    slows: (i64, f64),
    /// Whom it has hold of: itself, the enemy.
    me: Option<Pin>,
    foe: Option<Pin>,
    /// The fight's events it has read, and how much it was hurt in this step.
    seen: usize,
    pub hurt: f64,
    /// Since when its last special is due.
    t_low: Option<f64>,
    /// When its last special was over, since which bar one that is due has waited, and which special came last.
    t_done: Option<f64>,
    hopes: Option<i64>,
    last: i64,
    empty: Option<empty::Empty>,
    hat: Option<hat::Hat>,
    applause: Option<applause::Applause>,
}

pub(crate) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(crate) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is DRUMS in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// The point `u` across the screen and `d` toward the camera, on the ring's floor.
pub(crate) fn ud(u: f64, d: f64) -> V2 {
    geom::add(geom::scale(U2, u), geom::scale(D2, d))
}

/// The unit vector at the angle `a`, and the angle of a vector.
pub(crate) fn dir(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(crate) fn angle(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// `p` held inside the square of half-size `lim`.
pub(crate) fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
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

/// Whether its own weapon moves fighter `o`'s feet: a hop, a step, a roll, an anchor. Its weapon sleeps while it is held.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether fighter `o` can be taken hold of.
pub(crate) fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried
}

/// Whether the enemy has hold of fighter `k` itself, so that it can do nothing.
pub(crate) fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || b.shadow > 0.0 || rewinding(f, k)
}

/// Whether enemy `o` is already reaching for it: a breath being drawn, a rush.
fn reaching(f: &Fight, o: usize) -> bool {
    f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Takes the enemy along `leg`; `whole`: its weapon sleeps meanwhile.
pub(crate) fn take(f: &mut Fight, k: usize, leg: Leg, whole: bool) {
    let o = 1 - k;
    if f.grapple.gr[o].is_some() {
        grapple::release(f, o, "clap");
    }
    let whole = whole || footloose(f, o);
    f.brain.drumkit[k].foe = Some(Pin { leg, whole });
    f.balls[o].carried = true;
    f.balls[o].p = leg.at(f.t);
    tell_leg(f, k, 1, &leg);
}

/// Goes along `leg` itself.
pub(crate) fn go(f: &mut Fight, k: usize, leg: Leg) {
    f.brain.drumkit[k].me = Some(Pin { leg, whole: false });
    f.balls[k].carried = true;
    f.balls[k].p = leg.at(f.t);
    tell_leg(f, k, 0, &leg);
}

fn tell_leg(f: &mut Fight, k: usize, whose: i64, l: &Leg) {
    let data = vec![
        iv(whose),
        fv(l.a[0]),
        fv(l.a[1]),
        fv(l.b[0]),
        fv(l.b[1]),
        fv(l.t0),
        fv(l.t1),
        fv(l.z0),
        fv(l.z1),
        fv(l.h),
        iv(l.how as i64),
    ];
    f.ev("dk_leg", k as i64, data);
}

/// Lets the enemy go: the fight moves it again, along `way`.
pub(crate) fn release(f: &mut Fight, k: usize, way: V2) {
    if f.brain.drumkit[k].foe.take().is_none() {
        return;
    }
    let o = 1 - k;
    let (v, lim) = (f.rules.v, f.rules.a - radius(f, o));
    let b = &mut f.balls[o];
    b.carried = false;
    b.p = inside(b.p, lim);
    let n = geom::norm(way);
    b.v = if n > 1e-9 {
        geom::scale(way, v / n)
    } else {
        geom::scale(U2, v)
    };
    b.boost = 0.0;
    f.ev("dk_off", k as i64, vec![iv(1)]);
}

/// It is on its own feet again.
pub(crate) fn set_down(f: &mut Fight, k: usize) {
    if f.brain.drumkit[k].me.take().is_none() {
        return;
    }
    let (v, lim) = (f.rules.v, f.rules.a - radius(f, k));
    let to = unit(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let b = &mut f.balls[k];
    b.carried = false;
    b.p = inside(b.p, lim);
    b.v = geom::scale(if geom::norm(to) > 0.5 { to } else { U2 }, v);
    b.boost = 0.0;
    f.ev("dk_off", k as i64, vec![iv(0)]);
}

/// After every step's weapons: whoever DRUMS has hold of is on its leg. An enemy that something of its own moved meanwhile
/// has a weapon that moves its feet, and that sleeps too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        let t = f.t;
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.drumkit[k];
            let Some(pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            // (something took them all the same: its next step lets go)
            if f.balls[b].held || f.balls[b].grabbed {
                continue;
            }
            let ball = &mut f.balls[b];
            ball.p = pin.leg.at(t);
            let n = geom::norm(ball.v);
            if n > 1e-9 {
                ball.v = geom::scale(ball.v, 1e-3 / n);
            }
            ball.boost = 0.0;
            if !own && (pin.whole || footloose(f, b)) {
                f.balls[b].stun = f.balls[b].stun.max(DAZE);
            }
        }
    }
}

/// Whether DRUMS `k` has its enemy in hand, or a special of its own under way: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && (f.brain.drumkit[k].foe.is_some() || special(f, k))
}

/// Whether a special of its is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.drumkit[k];
    s.empty.is_some() || s.hat.is_some() || s.applause.is_some()
}

/// Whether nothing of its own is under way.
fn idle(f: &Fight, k: usize) -> bool {
    let s = &f.brain.drumkit[k];
    s.clap.is_none() && s.after.is_none() && s.hoop.is_none() && s.flies.is_none() && s.down.is_none() && !special(f, k)
}

/// Whether one of its specials is due.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    (!b.low_done && b.hp < f.rules.low_hp) || b.ready.iter().flatten().any(|&r| f.t >= r - 1e-6)
}

/// How many beats of the fight have begun, and when beat `n` of it is.
fn counted(f: &Fight) -> i64 {
    ((f.t - f.rules.t_fight) / f.rules.beat + 1e-6).floor() as i64
}

pub(crate) fn when(f: &Fight, n: i64) -> f64 {
    f.rules.t_fight + n as f64 * f.rules.beat
}

/// The time of the beat the fight is on (a step may come a hair after it).
pub(crate) fn on_beat(f: &Fight) -> f64 {
    let (zero, beat) = (f.rules.t_fight, f.rules.beat);
    zero + ((f.t - zero) / beat).round() * beat
}

/// The gear the key's clicks are.
fn gear_of(key: f64) -> usize {
    GEARS.iter().rposition(|&g| key + 1e-6 >= g).unwrap_or(0)
}

/// `by` clicks of its key, and why.
pub(crate) fn wind(f: &mut Fight, k: usize, by: f64, why: i64) {
    let s = &mut f.brain.drumkit[k];
    s.key = clamp(s.key + by, 0.0, FULL);
    let key = s.key;
    f.ev("dk_key", k as i64, vec![fv(key), iv(why)]);
}

/// It turns to `to` as fast as it can, and says so.
fn turn(f: &mut Fight, k: usize, to: f64, dt: f64, rate: f64) {
    let t = f.t;
    let s = &mut f.brain.drumkit[k];
    let d = geom::wrap(to - s.face);
    s.face = geom::wrap(s.face + clamp(d, -rate * dt, rate * dt));
    let gap = 0.125 * f.rules.beat;
    if t - s.told.0 >= gap - 1e-9 && geom::wrap(s.face - s.told.1).abs() > 0.01 {
        s.told = (t, s.face);
        let face = s.face;
        f.ev("dk_face", k as i64, vec![fv(face)]);
    }
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.drumkit[k].ready {
        return;
    }
    let (t, seen, n) = (f.t, f.events.len(), counted(f));
    let face = angle(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let stand = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.drumkit[k];
    s.ready = true;
    s.count = n.min(0) - 1;
    s.face = face;
    s.told = (t, face);
    s.seen = seen;
    s.t_wound = f64::NEG_INFINITY;
    s.locked = f64::NEG_INFINITY;
    s.flat = f64::NEG_INFINITY;
    s.slows.1 = f64::NEG_INFINITY;
    s.stand = stand;
    s.last = -1;
    f.ev("dk_ready", k as i64, Vec::new());
    f.ev("dk_face", k as i64, vec![fv(face)]);
}

/// Reads what has happened since it last looked: how much it was hurt (before the fight's handicaps and its own frailty), the hits that wind
/// it up, and what the enemy's special comes to.
fn read(f: &mut Fight, k: usize) {
    let from = f.brain.drumkit[k].seen.min(f.events.len());
    let o = 1 - k;
    let (mut sum, mut hits, mut special) = (0.0, 0, false);
    for e in &f.events[from..] {
        if e.who() != Some(o) {
            continue;
        }
        match e.kind.as_str() {
            "hit" if e.i(3) == k as i64 => {
                sum += e.f(4);
                hits += 1;
            }
            "ability" => special = true,
            _ => {}
        }
    }
    let (t, beat) = (f.t, f.rules.beat);
    let guard = f.balls[k].guard.max(1e-6);
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[o]) * guard;
    let s = &mut f.brain.drumkit[k];
    s.seen = f.events.len();
    s.hurt = if scale > 1e-9 { sum / scale } else { sum };
    if special {
        s.watch = Some((t, 0.0));
    }
    if let Some((t0, did)) = s.watch.as_mut() {
        *did += sum / guard;
        if t >= *t0 + FLOP_IN * beat {
            s.flopped = *did < FLOP;
            s.watch = None;
        }
    }
    let winds = hits > 0 && s.down.is_none() && s.wound < MOST && t >= s.t_wound + 0.5 * beat && s.applause.is_none();
    if winds {
        s.wound += 1;
        s.t_wound = t;
        wind(f, k, CLICK_HIT, 0);
    }
}

/// Whether this form fires a special of this kind (its three are its own; it has no other). The roster keeps the kinds of
/// its first form: DRUM ROLL is HEAD EMPTY, CRASH CYMBAL is HAT TRICK, DOUBLE KICK is ROUND OF APPLAUSE.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Haste | AbilityKind::Shield | AbilityKind::Slam)
}

/// Whether its special `ab` cannot start now, so that it waits for a later beat.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let s = &f.brain.drumkit[k];
    let o = 1 - k;
    let low = ab.kind == AbilityKind::Slam;
    !idle(f, k)
        || f.winner.is_some()
        || lost(f, k)
        || f.balls[k].carried
        || stunned(f, k)
        || f.balls[k].boost > super::STAGGER
        || reaching(f, o)
        || holds(f, o)
        // they start on the first beat of a bar
        || counted(f).rem_euclid(4) != 0
        || (!low
            && s.t_done
                .is_some_and(|t0| f.t + 1e-6 < t0 + BREATH * 4.0 * f.rules.beat))
        // it has shown what it can do before it shows anything else
        || (!low && s.landed == 0 && s.claps < 4)
        || (!low && !free(f, o))
        // its two specials take turns, unless the other one is not there yet
        || (ab.kind == AbilityKind::Haste
            && s.last == 0
            && f.balls[k].ready[1].is_some_and(|r| f.t >= r - 1e-6 && f.t < r + 24.0 * f.rules.beat))
        || (ab.kind == AbilityKind::Shield && s.last == 1 && f.balls[k].ready[0].is_some_and(|r| f.t >= r - 1e-6))
}

/// `fire`'s branch for this form: starts the special, and says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    ready(f, k);
    if !idle(f, k) || lost(f, k) {
        // (only the first edition of the ground rules, and a stage direction, fire a special without asking [`taken`])
        if special(f, k) || lost(f, k) {
            return true;
        }
        drop_all(f, k);
    }
    f.brain.drumkit[k].hopes = None;
    match ab.kind {
        AbilityKind::Haste => {
            f.brain.drumkit[k].last = 0;
            empty::start(f, k);
        }
        AbilityKind::Shield => {
            f.brain.drumkit[k].last = 1;
            hat::start(f, k);
        }
        _ => applause::start(f, k),
    }
    true
}

/// A special is over: a while before the next, and it claps again from the next bar on.
pub(crate) fn done(f: &mut Fight, k: usize) {
    release(f, k, geom::sub(f.balls[1 - k].p, f.balls[k].p));
    set_down(f, k);
    let t = f.t;
    let s = &mut f.brain.drumkit[k];
    s.t_done = Some(t);
    s.hopes = None;
    (s.empty, s.hat, s.applause) = (None, None, None);
}

/// A hit of its on the enemy it has between its cymbals; a shield is no help from so near.
pub(crate) fn land(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2) -> bool {
    let o = 1 - k;
    let shield = std::mem::replace(&mut f.balls[o].shield, 0.0);
    let hurt = f.damage(k, o, dmg, how, at, 0);
    f.balls[o].shield = shield;
    hurt
}

/// [`land`], but it leaves them on their feet: nobody goes down before the blow that shows it.
pub(crate) fn land_light(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2) -> bool {
    let b = &f.balls[1 - k];
    let guard = if b.resting { b.guard } else { 1.0 };
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * guard;
    let most = (b.hp - 0.5) / scale.max(1e-9);
    if most <= 0.0 {
        return false;
    }
    land(f, k, dmg.min(most), how, at)
}

/// Everything it was doing ends: something took hold of it or of them.
fn drop_all(f: &mut Fight, k: usize) {
    let sp = special(f, k);
    let s = &mut f.brain.drumkit[k];
    (s.clap, s.after, s.hoop, s.down) = (None, None, None, None);
    s.flies = None;
    if sp {
        f.ev("dk_break", k as i64, Vec::new());
        done(f, k);
    } else {
        release(f, k, geom::sub(f.balls[1 - k].p, f.balls[k].p));
        set_down(f, k);
    }
}

/// The enemy is flat from now until `until`: on its edge, or on the floor.
pub(crate) fn flatten(f: &mut Fight, k: usize, on_the_floor: bool, ang: f64, until: f64) {
    f.brain.drumkit[k].flat = until;
    f.ev(
        "dk_flat",
        k as i64,
        vec![iv(i64::from(on_the_floor)), fv(ang), fv(until)],
    );
}

/// Its step: its groove, its claps and what comes of them, its specials.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    let low = !f.balls[k].low_done && f.balls[k].hp < f.rules.low_hp;
    let (t, waits) = (f.t, WAITS * f.rules.beat);
    let s = &mut f.brain.drumkit[k];
    let runs_down = low && t < *s.t_low.get_or_insert(t) + waits;
    f.balls[k].guard = if s.applause.is_some() || runs_down {
        // (from the moment it begins to run down, or it would seldom live to the bar's first beat)
        applause::GUARD
    } else if s.hat.is_some() {
        hat::GUARD
    } else if s.down.is_some() {
        FRAIL * SOFT
    } else {
        FRAIL
    };
    read(f, k);
    if f.winner.is_some() {
        return;
    }
    if lost(f, k) || (f.brain.drumkit[k].foe.is_some() && gripped(f, 1 - k)) {
        if !idle(f, k) || f.brain.drumkit[k].me.is_some() || f.brain.drumkit[k].foe.is_some() {
            drop_all(f, k);
        }
    }
    let n = counted(f);
    while f.brain.drumkit[k].count < n {
        f.brain.drumkit[k].count += 1;
        beat(f, k, n);
    }
    empty::step(f, k, dt);
    hat::step(f, k, dt);
    applause::step(f, k, dt);
    if special(f, k) || lost(f, k) {
        return;
    }
    if f.brain.drumkit[k].down.is_some_and(|t1| f.t + 1e-9 >= t1) {
        f.brain.drumkit[k].down = None;
        f.ev("dk_up", k as i64, Vec::new());
        set_down(f, k);
    }
    hoop(f, k);
    flown(f, k);
    after(f, k);
    clap(f, k, dt);
    if f.brain.drumkit[k].clap.is_none() && f.brain.drumkit[k].down.is_none() {
        let gap = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        turn(f, k, angle(gap), dt, TURN);
    }
    arm(f, k);
}

/// A beat of the fight, the `n`th: on the first of a bar its groove changes, on the last it is settled what to.
fn beat(f: &mut Fight, k: usize, n: i64) {
    if n < 0 {
        return;
    }
    match n.rem_euclid(4) {
        0 => {
            let s = &mut f.brain.drumkit[k];
            s.wound = 0;
            let was = s.gear;
            let (gear, bar) = s.next.take().unwrap_or((gear_of(s.key).min(2), Bar::Groove));
            (s.gear, s.bar) = (gear, bar);
            let key = s.key;
            if gear != was || n == 0 {
                f.ev("dk_gear", k as i64, vec![iv(gear as i64 + 1), fv(f.t), fv(key)]);
            }
            match bar {
                Bar::Down if !special(f, k) && !lost(f, k) => topple(f, k, n),
                Bar::Slow => f.ev("dk_slow", k as i64, vec![fv(when(f, n))]),
                _ => {}
            }
        }
        3 => settle(f, k, n + 1),
        _ => {}
    }
}

/// What the bar that begins on beat `n` will be.
fn settle(f: &mut Fight, k: usize, n: i64) {
    let t = when(f, n);
    if special(f, k) {
        let s = &mut f.brain.drumkit[k];
        s.next = Some((gear_of(s.key).min(2), Bar::Groove));
        return;
    }
    let s = &mut f.brain.drumkit[k];
    let least = usize::from(s.wide_awake);
    let next = if s.gear == 3 && s.bar == Bar::Groove {
        // it was fully wound: that is over
        if s.wide_awake {
            (1, Bar::Groove)
        } else {
            (0, Bar::Down)
        }
    } else if s.flopped && s.slows.0 < SLOWS && t >= s.slows.1 + SLOW_GAP * f.rules.beat && s.landed > 0 {
        s.slows = (s.slows.0 + 1, t);
        s.flopped = false;
        (gear_of(s.key).min(2).max(least), Bar::Slow)
    } else {
        (gear_of(s.key).max(least), Bar::Groove)
    };
    s.flopped = false;
    let unwound = s.gear == 3 && s.bar == Bar::Groove;
    s.next = Some(next);
    if unwound {
        let left = if s.wide_awake { -FULL + GEARS[1] } else { -FULL };
        wind(f, k, left, 2);
    }
    let key = f.brain.drumkit[k].key;
    f.ev("dk_gear", k as i64, vec![iv(next.0 as i64 + 1), fv(t), fv(key)]);
}

/// Unwound: it falls over backwards, and lies there clapping at the sky.
fn topple(f: &mut Fight, k: usize, n: i64) {
    let t1 = when(f, n) + LIES * f.rules.beat;
    let (t, me) = (f.t, f.balls[k].p);
    release(f, k, geom::sub(f.balls[1 - k].p, me));
    let s = &mut f.brain.drumkit[k];
    (s.clap, s.after, s.flies) = (None, None, None);
    s.down = Some(t1);
    let face = s.face;
    let lim = f.rules.a - radius(f, k);
    let to = inside(geom::sub(me, geom::scale(dir(face), 0.45)), lim);
    go(f, k, Leg::floor(me, to, t, t + 0.5 * f.rules.beat, How::Out));
    f.ev("dk_topple", k as i64, vec![fv(face), fv(t1)]);
}

/// The next clap of its groove whose aim must be set now, if any.
fn next_clap(f: &Fight, k: usize) -> Option<(f64, Kind)> {
    let s = &f.brain.drumkit[k];
    let beat = f.rules.beat;
    let n = counted(f).max(0);
    let bar = n.div_euclid(4) * 4;
    for (first, gear, how) in [
        Some((bar, s.gear, s.bar)),
        s.next.map(|(gear, how)| (bar + 4, gear, how)),
    ]
    .into_iter()
    .flatten()
    {
        let (on, kind) = match how {
            Bar::Down => continue,
            Bar::Slow => (SLOW, Kind::Slow),
            Bar::Groove => (CLAPS[gear], Kind::Clap),
        };
        for b in on {
            let t = when(f, first) + b * beat;
            let lock = t - LOCK * beat;
            if f.t + 1e-9 >= lock && f.t < lock + 0.12 * beat && t > s.locked + 1e-6 {
                return Some((t, kind));
            }
        }
    }
    None
}

/// Whether a special that is due may have the next bar: then no clap is aimed that would still be under way as it begins.
fn makes_way(f: &mut Fight, k: usize, tc: f64) -> bool {
    if !due(f, k) || (f.brain.drumkit[k].landed == 0 && f.brain.drumkit[k].claps < 4) {
        return false;
    }
    let beat = f.rules.beat;
    let low = !f.balls[k].low_done && f.balls[k].hp < f.rules.low_hp;
    let next = (counted(f).div_euclid(4) + 1) * 4;
    let start = when(f, next);
    let s = &f.brain.drumkit[k];
    if !low && s.t_done.is_some_and(|t0| start + 1e-6 < t0 + BREATH * 4.0 * beat) || tc + 1.8 * beat < start {
        return false;
    }
    // it makes way for it one bar, and then claps for one: a special that cannot start must not keep its cymbals still
    let since = *f.brain.drumkit[k].hopes.get_or_insert(next);
    ((next - since) / 4) % (HOPES + 1) < HOPES
}

/// Half a beat before a clap: its aim is set, and it hops to where it claps from.
fn arm(f: &mut Fight, k: usize) {
    let s = &f.brain.drumkit[k];
    if s.clap.is_some() || s.after.is_some() || s.hoop.is_some() || s.down.is_some() {
        return;
    }
    let Some((tc, kind)) = next_clap(f, k) else {
        return;
    };
    f.brain.drumkit[k].locked = tc;
    if stunned(f, k) || f.balls[k].carried || makes_way(f, k, tc) {
        return;
    }
    let (t, o) = (f.t, 1 - k);
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, k);
    let foe = geom::add(f.balls[o].p, super::lead(f, me, o, tc - t));
    let foe = inside(foe, f.rules.a - radius(f, o));
    let gap = geom::sub(foe, me);
    let far = geom::norm(gap);
    let to_foe = angle(gap);
    let (kind, ang, to) = if kind == Kind::Slow {
        (Kind::Slow, TO_US + f.rng.uniform(-0.1, 0.1), me)
    } else if far > HOOP_FROM {
        (Kind::Hoop, to_foe + f.rng.normal(0.0, 0.6 * ERR), me)
    } else {
        // how far off it means to have them: near, right, or a little far
        let off = f.rng.uniform(1.12, 2.02);
        let ang = to_foe + clamp(f.rng.normal(0.0, ERR), -0.7, 0.7);
        let way = clamp(far - off, -0.45, HOP);
        (Kind::Clap, ang, inside(geom::add(me, geom::scale(unit(gap), way)), lim))
    };
    let s = &mut f.brain.drumkit[k];
    s.claps += 1;
    let no = s.claps;
    s.clap = Some(Clap { no, kind, t: tc, ang });
    let hop = geom::norm(geom::sub(to, me));
    let leg = Leg::floor(me, to, t, tc - 0.08 * f.rules.beat, How::Even).over(0.12 + 0.35 * hop);
    go(f, k, leg);
    f.ev(
        "dk_arm",
        k as i64,
        vec![iv(no), fv(tc), fv(ang), fv(to[0]), fv(to[1]), iv(kind as i64)],
    );
    if kind == Kind::Clap {
        tells::publish(
            f,
            k,
            Shape::Circle {
                c: geom::add(to, geom::scale(dir(ang), MEET)),
                r: 0.55,
            },
            tc,
        );
    }
}

/// The clap that is aimed: it turns, and on its time the cymbals meet.
fn clap(f: &mut Fight, k: usize, dt: f64) {
    let Some(c) = f.brain.drumkit[k].clap else {
        return;
    };
    turn(f, k, c.ang, dt, 3.0 * TURN);
    if f.t + 1e-9 < c.t {
        return;
    }
    f.brain.drumkit[k].clap = None;
    if c.kind == Kind::Hoop {
        roll_hoop(f, k, &c);
        return;
    }
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let u = dir(c.ang);
    let rel = geom::sub(foe, me);
    let (along, off) = (geom::dot(rel, u), geom::dot(rel, perp(u)));
    let level = (f.balls[k].level.clamp(1, 3) - 1) as usize;
    let caught = (NEAREST - 0.3..=FURTHEST).contains(&along) && off.abs() <= ASIDE[level];
    let gear = f.brain.drumkit[k].gear;
    // when the next clap must be aimed
    let spare = spare(f, k, c.t);
    let out = if !caught {
        Out::Miss
    } else if !free(f, o) {
        Out::Clang
    } else if t < f.brain.drumkit[k].flat {
        Out::Round
    } else if along < POPS {
        Out::Hat
    } else if along > SLIPS {
        Out::Soap
    } else if geom::dot(u, U2).abs() > geom::dot(u, D2).abs() {
        Out::Pancake
    } else {
        Out::Coin
    };
    let at = geom::add(me, geom::scale(u, MEET));
    let shut = if matches!(out, Out::Coin | Out::Pancake) {
        SHUT * beat
    } else {
        0.2 * beat
    };
    f.ev(
        "dk_clap",
        k as i64,
        vec![
            iv(c.no),
            fv(at[0]),
            fv(at[1]),
            fv(c.ang),
            iv(out as i64),
            iv(gear as i64 + 1),
            fv(shut),
        ],
    );
    go(f, k, Leg::still(me, t));
    if out == Out::Miss {
        let s = &mut f.brain.drumkit[k];
        s.missed += 1;
        let t1 = t + SHIVER.min(spare - 0.05) * beat;
        s.after = Some(After::Still { t: t1 });
        if c.kind == Kind::Clap {
            f.ev("dk_shiver", k as i64, vec![fv(t1)]);
        }
        f.brain.drumkit[k].stand = f.rng.uniform(-1.0, 1.0);
        return;
    }
    let s = &mut f.brain.drumkit[k];
    s.missed = 0;
    s.landed += 1;
    let dmg = DMG_CLAP[gear] * f.rng.uniform(1.0 - SWING, 1.0 + SWING);
    f.brain.drumkit[k].stand = f.rng.uniform(-1.0, 1.0);
    wind(f, k, CLICK_CLAP, 1);
    let lim = f.rules.a - radius(f, o);
    match out {
        Out::Coin | Out::Pancake => {
            let place = inside(at, lim);
            take(f, k, Leg::floor(foe, place, t, t + 0.05 * beat, How::Out), true);
            flatten(f, k, out == Out::Pancake, c.ang, t + (SHUT + FLAT) * beat);
            f.brain.drumkit[k].after = Some(After::Shut {
                t: t + SHUT * beat,
                ang: c.ang,
                out,
                stamps: out == Out::Pancake && spare >= 1.45,
            });
            land(f, k, dmg, "clap", at);
        }
        Out::Hat => {
            // up, over it, on to the drum on its head
            let quick = spare < 1.0;
            let t1 = t + 0.5 * beat;
            let leg = Leg {
                z1: HAT_Z,
                h: 1.1,
                ..Leg::floor(foe, me, t, t1, How::Even)
            };
            take(f, k, leg, true);
            f.brain.drumkit[k].after = Some(After::Up { t: t1, quick });
            land_light(f, k, PART * dmg, "hat", at);
        }
        Out::Soap => {
            f.brain.drumkit[k].after = Some(After::Still { t: t + 0.25 * beat });
            f.knock(o, rel, KNOCK_SOAP);
            land(f, k, PART * dmg, "soap", at);
        }
        Out::Round => {
            f.brain.drumkit[k].flat = t;
            f.brain.drumkit[k].after = Some(After::Still { t: t + 0.3 * beat });
            f.knock(o, rel, KNOCK_COIN);
            land(f, k, dmg, "round", at);
        }
        _ => {
            f.brain.drumkit[k].after = Some(After::Still { t: t + 0.3 * beat });
            land(f, k, PART * dmg, "clap", at);
        }
    }
}

/// Beats from a clap at `t` until the aim of the next must be set.
fn spare(f: &Fight, k: usize, t: f64) -> f64 {
    let s = &f.brain.drumkit[k];
    let beat = f.rules.beat;
    let n = ((t - f.rules.t_fight) / beat + 1e-6).floor() as i64;
    let first = when(f, n.div_euclid(4) * 4);
    let on = match s.bar {
        Bar::Slow => SLOW,
        _ => CLAPS[s.gear],
    };
    let next = on
        .iter()
        .map(|b| first + b * beat)
        .find(|&q| q > t + 0.1 * beat)
        .unwrap_or(first + 4.0 * beat);
    (next - t) / beat - LOCK
}

/// What it does with them, or with itself, after a clap.
fn after(f: &mut Fight, k: usize) {
    let Some(a) = f.brain.drumkit[k].after else {
        return;
    };
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let set = |f: &mut Fight, a: Option<After>| f.brain.drumkit[k].after = a;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let over = |f: &mut Fight| {
        set(f, None);
        set_down(f, k);
    };
    match a {
        After::Still { t: t1 } => {
            if t + 1e-9 >= t1 {
                over(f);
            }
        }
        After::Shut {
            t: t1,
            ang,
            out,
            stamps,
        } => {
            if t + 1e-9 < t1 {
                return;
            }
            if stamps {
                // it lies on the floor, and up it hops
                let t2 = t1 + 0.55 * beat;
                go(f, k, Leg::floor(me, foe, t, t2, How::Even).over(0.9));
                set(f, Some(After::Stamp { t: t2, ang, i: 0 }));
                return;
            }
            let knock = if out == Out::Coin { KNOCK_COIN } else { KNOCK_PUCK };
            let way = dir(ang + f.rng.uniform(-0.35, 0.35));
            release(f, k, way);
            f.knock(o, way, knock);
            over(f);
        }
        After::Stamp { t: t1, ang, i } => {
            if t + 1e-9 < t1 {
                return;
            }
            land_light(f, k, DMG_STAMP, "stamp", foe);
            f.ev("dk_stamp", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(i)]);
            if i == 0 {
                let t2 = t1 + 0.5 * beat;
                go(f, k, Leg::floor(me, me, t, t2, How::Even).over(0.7));
                set(f, Some(After::Stamp { t: t2, ang, i: 1 }));
                return;
            }
            // and out from under its feet, to where there is room
            let lim = f.rules.a - radius(f, o);
            let (mut way, mut to) = (ang, foe);
            for i in 0..8 {
                let far = if i % 2 == 0 { 0.4 } else { -0.4 } * f64::from(i);
                let a = ang + far + f.rng.uniform(-0.3, 0.3);
                let q = inside(geom::add(foe, geom::scale(dir(a), 1.45)), lim);
                if geom::norm(geom::sub(q, foe)) > geom::norm(geom::sub(to, foe)) + 0.05 {
                    (way, to) = (a, q);
                }
            }
            take(f, k, Leg::floor(foe, to, t, t + 0.3 * beat, How::Even), true);
            f.brain.drumkit[k].flies = Some((t + 0.3 * beat, way, KNOCK_PUCK));
            over(f);
        }
        After::Up { t: t1, quick } => {
            if t + 1e-9 < t1 {
                return;
            }
            f.ev("dk_tok", k as i64, vec![fv(me[0]), fv(me[1]), iv(0)]);
            if quick {
                bat(f, k);
                return;
            }
            let t2 = t1 + 0.5 * beat;
            let leg = Leg {
                z0: HAT_Z,
                z1: HAT_Z,
                h: 0.9,
                ..Leg::floor(me, me, t, t2, How::Even)
            };
            take(f, k, leg, true);
            set(f, Some(After::Bat { t: t2 }));
        }
        After::Bat { t: t1 } => {
            if t + 1e-9 >= t1 {
                bat(f, k);
            }
        }
    }
}

/// Its tail, with the stick in it, bats them off the drum on its head: over its shoulder, wherever there is room.
fn bat(f: &mut Fight, k: usize) {
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, o);
    let back = f.brain.drumkit[k].face + PI;
    let mut best = (f64::NEG_INFINITY, back, me);
    for i in -3..=3 {
        let a = back + f64::from(i) * 0.5 + f.rng.uniform(-0.2, 0.2);
        let to = inside(geom::add(me, geom::scale(dir(a), 2.7)), lim);
        let room = geom::norm(geom::sub(to, me)) - 0.1 * f64::from(i).abs();
        if room > best.0 {
            best = (room, a, to);
        }
    }
    let (_, a, to) = best;
    let leg = Leg {
        z0: HAT_Z,
        h: 0.5,
        ..Leg::floor(me, to, t, t + 0.5 * beat, How::Even)
    };
    take(f, k, leg, true);
    f.ev("dk_bat", k as i64, vec![fv(me[0]), fv(me[1]), fv(a)]);
    f.brain.drumkit[k].flies = Some((t + 0.5 * beat, a, KNOCK_BAT));
    f.brain.drumkit[k].after = None;
    set_down(f, k);
    land_light(f, k, DMG_BAT, "bat", me);
}

/// The enemy that flew off its hat is down again, or the one from under its feet out of its way.
fn flown(f: &mut Fight, k: usize) {
    let Some((t1, a, knock)) = f.brain.drumkit[k].flies else {
        return;
    };
    if f.t + 1e-9 < t1 {
        return;
    }
    f.brain.drumkit[k].flies = None;
    release(f, k, dir(a));
    f.knock(1 - k, dir(a), knock);
}

/// One of its cymbals goes on its edge over the floor at an enemy that is out of its reach, up to the ropes, and comes back.
fn roll_hoop(f: &mut Fight, k: usize, c: &Clap) {
    let (t, me) = (f.t, f.balls[k].p);
    let lim = f.rules.a - 0.3;
    let u = dir(c.ang);
    let a = geom::add(me, geom::scale(u, 0.7));
    let mut far = 0.2;
    while far < 7.0 {
        let q = geom::add(a, geom::scale(u, far + 0.1));
        if q[0].abs().max(q[1].abs()) > lim {
            break;
        }
        far += 0.1;
    }
    let b = geom::add(a, geom::scale(u, far));
    let t1 = t + far / HOOP_V;
    let t2 = t1 + 1.1 * far / HOOP_V + 0.15;
    f.brain.drumkit[k].hoop = Some(Hoop {
        a,
        b,
        t0: t,
        t1,
        t2,
        hit: false,
    });
    set_down(f, k);
    f.ev(
        "dk_hoop",
        k as i64,
        vec![fv(a[0]), fv(a[1]), fv(b[0]), fv(b[1]), fv(t), fv(t1), fv(t2)],
    );
    tells::publish(
        f,
        k,
        Shape::Line {
            p0: a,
            u,
            len: far,
            half: 0.5,
        },
        t1,
    );
}

/// The step of a hoop: it runs over whoever is in its way, once.
fn hoop(f: &mut Fight, k: usize) {
    let Some(h) = f.brain.drumkit[k].hoop else {
        return;
    };
    let (t, o) = (f.t, 1 - k);
    if t + 1e-9 >= h.t2 {
        f.brain.drumkit[k].hoop = None;
        return;
    }
    if h.hit || t > h.t1 || h.t1 - h.t0 < 1e-9 {
        return;
    }
    let u = (t - h.t0) / (h.t1 - h.t0);
    let at = geom::add(h.a, geom::scale(geom::sub(h.b, h.a), u));
    let gap = geom::sub(f.balls[o].p, at);
    if geom::norm(gap) > HOOP_AT {
        return;
    }
    if let Some(q) = f.brain.drumkit[k].hoop.as_mut() {
        q.hit = true;
    }
    let dmg = DMG_HOOP * f.rng.uniform(1.0 - SWING, 1.0 + SWING);
    if f.damage(k, o, dmg, "hoop", at, 0) {
        f.brain.drumkit[k].landed += 1;
        f.ev("dk_hooped", k as i64, vec![fv(at[0]), fv(at[1])]);
        f.knock(o, geom::sub(h.b, h.a), KNOCK_HOOP);
        wind(f, k, CLICK_HIT, 1);
    }
}

/// What it wants for this step (`None`: the fighter is not one): it waddles at the enemy, a step a beat, to where it will
/// clap from; best from up the screen, so that its face and its clap are to us.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.drumkit[k];
    let ahead = geom::add(v.foe, geom::scale(v.foe_v, 0.15));
    // the way from the enemy to where it wants to stand: up the screen, or where it is anyway
    let have = geom::sub(v.me, v.foe);
    let way = if s.stand.abs() < 0.6 {
        let up = angle(geom::scale(D2, -1.0)) + 1.4 * s.stand;
        let d = geom::wrap(up - angle(have));
        dir(angle(have) + clamp(d, -0.7, 0.7))
    } else {
        unit(have)
    };
    let place = inside(geom::add(ahead, geom::scale(way, STANDS)), v.lim);
    let to = geom::sub(place, v.me);
    let d = geom::norm(to);
    // a step a beat: it leans into it, and stops a little
    let phase = v.cyc - v.cyc.floor();
    let step = 0.55 + 0.9 * dmath::sin(PI * phase) * dmath::sin(PI * phase);
    Some(Want {
        dir: if d > 0.08 { unit(to) } else { v.u },
        pace: clamp(d / 0.4, 0.05, 1.0) * step * WALK / v.v,
        turn: 720.0,
        accel: 16.0,
        ropes: true,
    })
}

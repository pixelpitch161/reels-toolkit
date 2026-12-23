//! BASS DRUM's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-bass-drum-rework-design.md`): in a
//! drum kit the bass drum is the KICK drum, so it kicks, and its enemy is the ball. A BASS DRUM fights this way in a rework
//! fight whose `forms` gives it form 2; form 1 (its starter) and every fight without `rework` keep the STEAMROLLER and the
//! roster's abilities untouched. A form is frozen once it is merged: a later rework is a form 3 beside this file.
//!
//! A goal stands on one of the two far ropes, all fight. Its standard attack is **KICK DRUM**, one play at a time
//! ([`Play`]), on the beat: it traps the enemy (a TAP of the boot when they are near, a SLIDE along the floor when they are not) and puts
//! them on the spot; it PLANTs its foot, a beat in which the enemy stands dazed but its weapon goes on (hurt it hard enough
//! then, or step aside, and it kicks AIR, whirls round and sits down); it KICKs; and a beat later comes the answer:
//! - **GOAL**: the net holds them for a beat, spits them out, the score goes up, and the goal changes ends;
//! - **POST**: CLANG, they come back over its head, and it turns over in the air and kicks them in after all (the BICYCLE
//!   kick), or gets them on the head (one time in three);
//! - **WIDE**: into the ropes beside the goal.
//!
//! Which of the three it is, is a throw of the dice ([`answer`]) made with the trap, never two misses in a row; the first
//! kick of a fight is a goal. Where exactly it flies, and how hard a hit is ([`SWING`]), are dice too, so that no two fights go
//! alike.
//!
//! Its specials are FOUL PLAY ([`foul`]), DRUM HEAD ([`head`]) and SUDDEN DEATH ([`penalty`]), one at a time.
//!
//! Whoever is flown or put somewhere is [`Ball::carried`](crate::ball::Ball): [`hold`] puts them on their [`Leg`] after every step,
//! whatever their own weapon did. The enemy's weapon goes on unless its hold is `whole`, or the weapon moves its feet.
//!
//! Events (ring frame x, z; times in seconds; heights in ring units above the floor):
//! `bd_goal` (which far rope: 0 the left one, 1 the right one; when it stands there; half its width);
//! `bd_leg` (whose: 0 its own, 1 the enemy's; from x, z; to x, z; when it starts and ends; the heights at both ends and of the arc between;
//! how: [`How`]); `bd_off` (whose: it moves by itself again);
//! `bd_do` (what: [`Do`]; from when; to when; the way x, z);
//! `bd_play` (which; the goal's rope; the spot x, z; the aim x, z; when it plants, kicks, and knows);
//! `bd_tap` (x, z; 0 the boot, 1 the slide); `bd_slide` (the way x, z; when it ends at the latest);
//! `bd_kick` (x, z; the way x, z; 0 from the spot, 1 over its head; which);
//! `bd_air` (x, z of the enemy; 1 they hit it, 2 they stepped aside);
//! `bd_in` (x, z; the goal's rope; the goals with this one); `bd_out` (x, z: the net lets go); `bd_score` (goals);
//! `bd_post` (x, z of the enemy; which post: -1 or 1); `bd_wide` (x, z); `bd_bonk` (x, z). Hits: `trap`, `kick`, `net`, `post`, `wide`, `bicycle`,
//! `bonk` (the enemy's, on it).

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::View;
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod foul;
pub mod head;
pub mod penalty;

#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "BASS DRUM";
pub const FORM: i64 = 2;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];

/// The ways out through the two far ropes: the goal stands on one of them.
pub const OUT: [V2; 2] = [[-1.0, 0.0], [0.0, -1.0]];
/// Half the goal's width, and in SUDDEN DEATH.
pub const HALF: f64 = 1.7;
/// How far in front of the rope line the enemy's middle is as it meets a post, and how far along the rope.
const POST_IN: f64 = 0.45;
const POST_AT: f64 = 1.45;
/// How far behind the rope line the net holds them.
pub const NET: f64 = 0.62;

/// Centre to centre: how far off its boot traps the enemy, and from how far off it slides at them.
const TAP: f64 = 2.15;
const SLIDE_FROM: f64 = 5.2;
/// The slide: units a second, degrees a second it bends after them, how near its boots take them, the most beats.
const SLIDE_V: f64 = 8.0;
const BEND: f64 = 110.0;
const TAKES: f64 = 1.45;
const SLIDE_MOST: f64 = 1.5;
/// The shortest trap (and flop), in beats: it ends on the next beat after that.
const TRAP_LEAST: f64 = 0.7;
/// How far behind the ball it stands to kick it (centre to centre).
pub const STAND_OFF: f64 = 2.9;
/// The least from the spot to the goal's line.
const RANGE: f64 = 2.3;
/// Beats from the kick to its answer; the net holds them; they fly out of it; from the post back to its boot; the goal
/// changes ends.
const FLIGHT: f64 = 1.0;
const HOLD: f64 = 1.25;
const SPIT: f64 = 0.75;
const BACK: f64 = 2.0;
/// Beats of rest after a play, by its level.
const REST: [f64; 3] = [2.0, 1.5, 1.0];
/// Seconds everything stands still as the boot meets them, and on the post.
pub const STOP: f64 = 0.1;
pub const CLANG: f64 = 0.24;

/// Balance: every number of its damage, times this.
pub(crate) const TUNE: f64 = 2.0;
/// Every hit on it counts this many times (through the ball's `guard`).
pub(crate) const FRAIL: f64 = 2.9;
const DMG_TRAP: f64 = 1.2 * TUNE;
const DMG_KICK: f64 = 5.0 * TUNE;
const DMG_NET: f64 = 6.0 * TUNE;
const DMG_POST: f64 = 3.5 * TUNE;
const DMG_WIDE: f64 = 3.0 * TUNE;
const DMG_BICYCLE: f64 = 6.0 * TUNE;
/// What the enemy does to it by coming down on its head.
const DMG_BONK: f64 = 2.0;
/// How much a hit differs from one time to the next (this much more or less).
const SWING: f64 = 0.4;
/// Hurt this much (before the fight's handicaps) while it plants its foot, it kicks air.
const SPOILS: f64 = 4.0;
/// How often the enemy steps aside in time (never on the first kick, nor when the last one missed).
const ASIDE: f64 = 0.14;
/// How often it gets the enemy on the head after the post (never when the last one missed).
const BONK: f64 = 0.33;
/// The knocks: out of the net, off the ropes.
const KNOCK_OUT: f64 = 0.5;
const KNOCK_WIDE: f64 = 0.9;
/// Seconds of daze given each step to an enemy that must not do anything.
const DAZE: f64 = 0.05;
/// Beats from the end of a special to the next one at the earliest, and how long one that is due may hold a play up.
const BREATH: f64 = 4.0;
const HOPES: f64 = 1.0;
/// How many beats its first special lets the second go before it.
const TURNS: f64 = 24.0;

/// How a [`Leg`] is gone: at one pace, easing in and out, rushing off and easing out, or falling (slow, then fast).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Even = 0,
    Ease = 1,
    Out = 2,
    In = 3,
}

/// What it is doing, for the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    /// It runs about by itself (or stands).
    Free = 0,
    /// The inside of its boot takes the enemy along, on the way to its place.
    Trap = 1,
    /// It stands on one leg, the other drawn back.
    Plant = 2,
    /// It has kicked: the leg up in front.
    Kick = 3,
    /// Along the floor, boots first.
    Slide = 4,
    /// It runs off, arms out, eyes shut: it knows that one is in.
    Fly = 5,
    /// On its knees along the floor, arms up: a goal.
    Knees = 6,
    /// It kicked air: round it whirls, and sits down.
    Air = 7,
    /// Its gloves on its head: wide.
    Oh = 8,
    /// It clutches its shin and rolls about.
    Hurt = 9,
    /// It lies there, one eye open.
    Peek = 10,
    /// It hops up, perfectly fine.
    Fine = 11,
    /// Over backwards in the air, its boots above it.
    Bicycle = 12,
    /// The enemy came down on its head: it sits there, seeing stars.
    Dazed = 13,
    /// It strolls, its hands behind it.
    Stroll = 14,
    /// It stands and taps its boot.
    Tap = 15,
    /// It looks up and heads the ball.
    Header = 16,
    /// It stands outside the ropes and stares; only the leg moves, back and up.
    Stare = 17,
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
    /// How far to the left of the straight way it swings out in the middle.
    pub bow: f64,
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
            bow: 0.0,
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
        let way = geom::sub(self.b, self.a);
        let side = geom::scale(perp(unit(way)), self.bow * dmath::sin(PI * e));
        geom::add(geom::add(self.a, geom::scale(way, e)), side)
    }
}

/// Somebody it has hold of: their leg, and whether their weapon sleeps too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    leg: Leg,
    whole: bool,
}

/// The answer to a kick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Goal,
    Post,
    Wide,
}

/// Where a play is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// It slides at them along `u`, until `t1` at the latest.
    Slide {
        u: V2,
        t1: f64,
    },
    /// They are on their way to the spot, and it to its place; then its foot is planted.
    Trap,
    Plant,
    /// They fly.
    Flight,
    /// The net has them, from `t`.
    Net {
        t: f64,
        scored: bool,
        out: bool,
    },
    /// They fly back from the post, to its boot at `t`.
    Back {
        t: f64,
    },
    /// Over: it stands again at `t`.
    Rest {
        t: f64,
    },
}

/// One play: trap, plant, kick, answer.
#[derive(Clone, Copy, Debug)]
struct Play {
    no: i64,
    phase: Phase,
    /// The spot, its own place, and where the shot is aimed (the enemy's middle as it gets there).
    spot: V2,
    place: V2,
    aim: V2,
    answer: Answer,
    /// When it plants its foot, kicks, and knows.
    plant: f64,
    kick: f64,
    knows: f64,
    /// How much it was hurt while it planted its foot; whether they step aside.
    hurt: f64,
    aside: bool,
    /// The shot came from over its head: always in, and the last of the play.
    over_head: bool,
}

/// What a BASS DRUM of form 2 remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The first beat of the fight.
    zero: f64,
    /// Which far rope the goal stands on, and from when.
    pub end: usize,
    /// Its goals, its kicks, the kicks since the last goal, the goals in a row.
    pub goals: i64,
    kicks: i64,
    dry: i64,
    run: i64,
    /// Which hand it goes round the enemy.
    side: f64,
    play: Option<Play>,
    /// When it may start the next play, and since when a special that is due has kept it from doing so.
    next: f64,
    hopes: Option<f64>,
    /// Whom it has hold of: itself, the enemy.
    me: Option<Pin>,
    foe: Option<Pin>,
    /// The fight's events it has read.
    seen: usize,
    /// When its last special was over.
    t_done: Option<f64>,
    /// The cards shown so far, and whether its last special was one.
    pub cards: i64,
    carded: bool,
    foul: Option<foul::Foul>,
    head: Option<head::Head>,
    penalty: Option<penalty::Penalty>,
}

pub(crate) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(crate) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a BASS DRUM in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// The point `u` across the screen and `d` toward the camera, on the ring's floor.
pub(crate) fn ud(u: f64, d: f64) -> V2 {
    geom::add(geom::scale(U2, u), geom::scale(D2, d))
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
        grapple::release(f, o, "kick");
    }
    let whole = whole || footloose(f, o);
    f.brain.bdrum[k].foe = Some(Pin { leg, whole });
    f.balls[o].carried = true;
    f.balls[o].p = leg.at(f.t);
    tell_leg(f, k, 1, &leg);
}

/// Goes along `leg` itself.
pub(crate) fn go(f: &mut Fight, k: usize, leg: Leg) {
    f.brain.bdrum[k].me = Some(Pin { leg, whole: false });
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
    f.ev("bd_leg", k as i64, data);
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
pub(crate) fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    if f.brain.bdrum[k].foe.take().is_none() {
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
    b.boost = boost;
    f.ev("bd_off", k as i64, vec![iv(1)]);
}

/// It is on its own feet again.
pub(crate) fn set_down(f: &mut Fight, k: usize) {
    if f.brain.bdrum[k].me.take().is_none() {
        return;
    }
    let (v, lim) = (f.rules.v, f.rules.a - radius(f, k));
    let to = unit(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let b = &mut f.balls[k];
    b.carried = false;
    b.p = inside(b.p, lim);
    b.v = geom::scale(if geom::norm(to) > 0.5 { to } else { U2 }, v);
    b.boost = 0.0;
    f.ev("bd_off", k as i64, vec![iv(0)]);
}

/// What it does from `t0` to `t1`, facing `way`.
pub(crate) fn act(f: &mut Fight, k: usize, what: Do, t0: f64, t1: f64, way: V2) {
    f.ev(
        "bd_do",
        k as i64,
        vec![iv(what as i64), fv(t0), fv(t1), fv(way[0]), fv(way[1])],
    );
}

/// After every step's weapons: whoever a BASS DRUM has hold of is on its leg. An enemy that something of its own moved
/// meanwhile has a weapon that moves its feet, and that sleeps too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        let t = f.t;
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.bdrum[k];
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

/// Whether BASS DRUM `k` has its enemy in hand: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && f.brain.bdrum[k].foe.is_some()
}

/// Its goal stands on far rope `end` from `t` on, `half` wide to either side.
pub(crate) fn set_goal(f: &mut Fight, k: usize, end: usize, t: f64, half: f64) {
    f.brain.bdrum[k].end = end;
    f.ev("bd_goal", k as i64, vec![iv(end as i64), fv(t), fv(half)]);
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.bdrum[k].ready {
        return;
    }
    let (t, seen) = (f.t, f.events.len());
    // it stands behind the enemy, as seen from where the fighter starts
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let end = usize::from(geom::dot(to, OUT[1]) > geom::dot(to, OUT[0]));
    let side = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let s = &mut f.brain.bdrum[k];
    s.ready = true;
    s.zero = t;
    s.seen = seen;
    s.side = side;
    set_goal(f, k, end, t, HALF);
}

/// How much it was hurt since it last asked, before the fight's handicaps and its own frailty.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.bdrum[k].seen.min(f.events.len());
    let sum: f64 = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .sum();
    f.brain.bdrum[k].seen = f.events.len();
    let guard = f.balls[k].guard.max(1e-6);
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * guard;
    if scale > 1e-9 { sum / scale } else { sum }
}

/// Whether a special of its is under way.
pub fn special(f: &Fight, k: usize) -> bool {
    let s = &f.brain.bdrum[k];
    s.foul.is_some() || s.head.is_some() || s.penalty.is_some()
}

/// Whether nothing of its own is under way.
fn idle(f: &Fight, k: usize) -> bool {
    f.brain.bdrum[k].play.is_none() && !special(f, k)
}

/// Whether one of its specials is due.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    (!b.low_done && b.hp < f.rules.low_hp) || b.ready.iter().flatten().any(|&r| f.t >= r - 1e-6)
}

/// The time of the beat the fight is on (a step may come a hair after it), and of the next beat at least `least` beats on.
pub(crate) fn on_beat(f: &Fight, k: usize) -> f64 {
    let (zero, beat) = (f.brain.bdrum[k].zero, f.rules.beat);
    zero + ((f.t - zero) / beat).round() * beat
}

fn next_beat(f: &Fight, k: usize, least: f64) -> f64 {
    let (zero, beat) = (f.brain.bdrum[k].zero, f.rules.beat);
    zero + ((f.t - zero) / beat + least - 1e-6).ceil() * beat
}

/// Whether this form fires a special of this kind (its three are its own; it has no other). The roster keeps the kinds of
/// its first form: HEARTBEAT is FOUL PLAY, DRUM ROLL is DRUM HEAD, 1812 OVERTURE is SUDDEN DEATH.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k)
        && matches!(
            kind,
            AbilityKind::Heartbeat | AbilityKind::DrumRoll | AbilityKind::Cannons
        )
}

/// Whether its special `ab` cannot start now, so that it waits for a later beat.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let s = &f.brain.bdrum[k];
    let o = 1 - k;
    let low = ab.kind == AbilityKind::Cannons;
    !idle(f, k)
        || f.winner.is_some()
        || lost(f, k)
        || f.balls[k].carried
        || stunned(f, k)
        || f.balls[k].boost > super::STAGGER
        || reaching(f, o)
        || (!low
            && s.t_done
                .is_some_and(|t0| f.t + 1e-6 < t0 + BREATH * f.rules.beat))
        // it has shown what it can do before it shows anything else
        || (!low && s.goals == 0 && s.kicks < 2)
        || (ab.kind != AbilityKind::Heartbeat && !free(f, o))
        || (ab.kind == AbilityKind::DrumRoll && !head::near(f, k))
        // its two specials take turns, unless the other cannot get at them for long
        || (ab.kind == AbilityKind::Heartbeat
            && s.carded
            && f.balls[k].ready[1].is_some_and(|r| f.t >= r - 1e-6 && f.t < r + TURNS * f.rules.beat))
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
        drop_play(f, k);
    }
    f.brain.bdrum[k].carded = ab.kind == AbilityKind::Heartbeat;
    match ab.kind {
        AbilityKind::Heartbeat => foul::start(f, k),
        AbilityKind::DrumRoll => head::start(f, k),
        _ => penalty::start(f, k),
    }
    true
}

/// A special is over: a while before the next, and before the next play.
pub(crate) fn done(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    release(f, k, geom::sub(f.balls[1 - k].p, f.balls[k].p), 0.0);
    set_down(f, k);
    act(f, k, Do::Free, t, t, U2);
    let s = &mut f.brain.bdrum[k];
    s.t_done = Some(t);
    s.next = t + REST[0] * beat;
    s.hopes = None;
}

/// A hit of its on the enemy it has in hand, `SWING` harder or softer; a shield is no help from so near.
pub(crate) fn land(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2) -> bool {
    let o = 1 - k;
    let dmg = dmg * f.rng.uniform(1.0 - SWING, 1.0 + SWING);
    let shield = std::mem::replace(&mut f.balls[o].shield, 0.0);
    let hurt = f.damage(k, o, dmg, how, at, 0);
    f.balls[o].shield = shield;
    hurt
}

/// [`land`], but it leaves them on their feet: nobody goes down out of the picture, a beat before the blow that shows it.
pub(crate) fn land_light(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2) -> bool {
    let b = &f.balls[1 - k];
    let guard = if b.resting { b.guard } else { 1.0 };
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * guard * (1.0 + SWING);
    let most = (b.hp - 0.5) / scale.max(1e-9);
    if most <= 0.0 {
        return false;
    }
    land(f, k, dmg.min(most), how, at)
}

/// Everything it was doing ends: something took hold of it or of them.
fn drop_play(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    f.brain.bdrum[k].play = None;
    release(f, k, geom::sub(f.balls[1 - k].p, f.balls[k].p), 0.0);
    set_down(f, k);
    act(f, k, Do::Free, t, t, U2);
    f.brain.bdrum[k].next = t + REST[0] * beat;
}

/// The fighter's beat: the next play starts on one.
pub fn beat(f: &mut Fight, k: usize, _kb: i64) {
    ready(f, k);
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let s = &f.brain.bdrum[k];
    if !idle(f, k)
        || t + 1e-6 < s.next
        || f.winner.is_some()
        || lost(f, k)
        || !free(f, o)
        || f.balls[k].boost > super::STAGGER
    {
        return;
    }
    if due(f, k) && (s.goals > 0 || s.kicks >= 2) {
        // a special that is due goes first, but it does not keep the boot from the ball for long
        let since = *f.brain.bdrum[k].hopes.get_or_insert(t);
        if t + 1e-6 < since + HOPES * beat {
            return;
        }
    }
    f.brain.bdrum[k].hopes = None;
    let gap = geom::sub(f.balls[o].p, f.balls[k].p);
    let d = geom::norm(gap);
    if d <= TAP {
        play(f, k, false);
    } else if d <= SLIDE_FROM {
        let u = unit(gap);
        let t1 = t + SLIDE_MOST * beat;
        let s = &mut f.brain.bdrum[k];
        s.kicks += 1;
        s.play = Some(Play {
            no: s.kicks,
            phase: Phase::Slide { u, t1 },
            spot: [0.0; 2],
            place: [0.0; 2],
            aim: [0.0; 2],
            answer: Answer::Goal,
            plant: t1,
            kick: t1,
            knows: t1,
            hurt: 0.0,
            aside: false,
            over_head: false,
        });
        let me = f.balls[k].p;
        go(f, k, Leg::still(me, t));
        act(f, k, Do::Slide, t, t1, u);
        f.ev("bd_slide", k as i64, vec![fv(u[0]), fv(u[1]), fv(t1)]);
        tells::publish(
            f,
            k,
            Shape::Line {
                p0: me,
                u,
                len: d + 0.6,
                half: 0.7,
            },
            t1,
        );
    }
}

/// What this kick will come to: a goal until it has one; never two misses in a row; now and then a goal has to wait.
fn answer(f: &mut Fight, k: usize) -> Answer {
    let s = &f.brain.bdrum[k];
    let (goal, post) = if s.goals == 0 {
        (1.0, 0.0)
    } else if s.dry > 0 {
        (0.7, 0.3)
    } else if s.run >= 2 {
        (0.25, 0.45)
    } else {
        (0.45, 0.33)
    };
    let u = f.rng.random();
    if u < goal {
        Answer::Goal
    } else if u < goal + post {
        Answer::Post
    } else {
        Answer::Wide
    }
}

/// Where the enemy's middle goes for `answer` when it is kicked from `spot` at the goal on rope `end`.
fn aim(f: &mut Fight, end: usize, spot: V2, answer: Answer) -> V2 {
    let a = f.rules.a;
    let out = OUT[end];
    let along = perp(out);
    // the nearer half of the goal, or the other
    let near = if geom::dot(spot, along) >= 0.0 { 1.0 } else { -1.0 };
    let hand = if f.rng.random() < 0.35 { -near } else { near };
    let (far, s) = match answer {
        Answer::Goal => (a, f.rng.uniform(-0.85, 0.85)),
        Answer::Post => (a - POST_IN, hand * POST_AT),
        Answer::Wide => (a - 0.6, near * f.rng.uniform(2.2, 2.35)),
    };
    geom::add(geom::scale(out, far), geom::scale(along, s))
}

/// Finds the spot to put the enemy on, and its own place behind it, for a shot at the goal on rope `end`: as little of a way for both
/// as can be, not too near the goal, the drum not on the goal's side of them.
fn spots(f: &mut Fight, k: usize, end: usize) -> (V2, V2) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let (a, lim, lim_me) = (f.rules.a, f.rules.a - radius(f, o) - 0.05, f.rules.a - radius(f, k));
    let out = OUT[end];
    let mouth = geom::scale(out, a);
    let turn = f.rng.uniform(0.0, 1.0);
    let mut best: Option<(f64, V2, V2)> = None;
    for i in 0..24 {
        let ang = (f64::from(i) + turn) * PI / 12.0;
        let u = [dmath::cos(ang), dmath::sin(ang)];
        for far in [0.35, 0.8, 1.2, 1.6, 2.1, 2.7, 3.4] {
            let spot = geom::add(foe, geom::scale(u, far));
            let to = geom::sub(mouth, spot);
            let range = geom::dot(to, out);
            if spot[0].abs().max(spot[1].abs()) > lim || range < RANGE {
                continue;
            }
            let way = unit(to);
            let place = geom::sub(spot, geom::scale(way, STAND_OFF));
            let over = (place[0].abs().max(place[1].abs()) - lim_me).max(0.0);
            // it shows best when the kick goes up the screen, and when the enemy is not kicked along the front ropes
            let cost =
                far + 0.6 * geom::norm(geom::sub(place, me)) + 4.0 * over + 1.5 * (0.75 - geom::dot(way, out)).max(0.0);
            if best.is_none_or(|(c, ..)| cost < c) {
                best = Some((cost, spot, inside(place, lim_me)));
            }
        }
    }
    best.map_or_else(
        || {
            (
                inside(geom::scale(out, -0.2), lim),
                inside(geom::scale(out, -2.2), lim_me),
            )
        },
        |(_, spot, place)| (spot, place),
    )
}

/// It has them at its boot: they go to the spot and it to its place, by the next beat but a little.
fn play(f: &mut Fight, k: usize, slid: bool) {
    let o = 1 - k;
    let (t, beat, end) = (f.t, f.rules.beat, f.brain.bdrum[k].end);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let answer = answer(f, k);
    let (spot, place) = spots(f, k, end);
    let aim = aim(f, end, spot, answer);
    let plant = next_beat(f, k, TRAP_LEAST);
    let sure = f.brain.bdrum[k].goals == 0 || f.brain.bdrum[k].dry > 0;
    let aside = f.rng.random() < ASIDE && !sure && !footloose(f, o);
    let s = &mut f.brain.bdrum[k];
    if !slid {
        s.kicks += 1;
    }
    let no = s.kicks;
    s.play = Some(Play {
        no,
        phase: Phase::Trap,
        spot,
        place,
        aim,
        answer,
        plant,
        kick: plant + beat,
        knows: plant + (1.0 + FLIGHT) * beat,
        hurt: 0.0,
        aside,
        over_head: false,
    });
    let at = geom::scale(geom::add(me, foe), 0.5);
    f.ev("bd_tap", k as i64, vec![fv(at[0]), fv(at[1]), iv(i64::from(slid))]);
    f.ev(
        "bd_play",
        k as i64,
        vec![
            iv(no),
            iv(end as i64),
            fv(spot[0]),
            fv(spot[1]),
            fv(aim[0]),
            fv(aim[1]),
            fv(plant),
            fv(plant + beat),
            fv(plant + (1.0 + FLIGHT) * beat),
        ],
    );
    let mut leg = Leg::floor(foe, spot, t, plant, if slid { How::Even } else { How::Ease });
    leg.h = if slid { 1.1 } else { 0.35 };
    take(f, k, leg, true);
    land(f, k, DMG_TRAP, "trap", at);
    // it goes round them, not through them
    let mut own = Leg::floor(me, place, t, plant, How::Ease);
    let way = geom::sub(place, me);
    let len = geom::norm(way);
    if len > 0.2 {
        let u = geom::div(way, len);
        let rel = geom::sub(geom::scale(geom::add(foe, spot), 0.5), me);
        let along = geom::dot(rel, u);
        let off = geom::dot(rel, perp(u));
        if along > 0.0 && along < len && off.abs() < 1.3 {
            own.bow = if off > 0.0 { off - 1.3 } else { off + 1.3 };
            own.bow = clamp(own.bow, -1.3, 1.3);
        }
    }
    let lim = f.rules.a - radius(f, k);
    let mid = own.at(0.5 * (t + plant));
    if mid[0].abs().max(mid[1].abs()) > lim {
        own.bow = 0.0;
    }
    go(f, k, own);
    act(f, k, Do::Trap, t, plant, unit(geom::sub(aim, spot)));
}

/// Its step: whatever is under way goes on.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = if f.brain.bdrum[k].penalty.is_some() {
        penalty::GUARD
    } else if f.brain.bdrum[k].foul.is_some() {
        foul::GUARD
    } else {
        FRAIL
    };
    let hurt = hurt(f, k);
    if f.winner.is_some() {
        return;
    }
    if lost(f, k) && !holding_lost(f, k) && foul::waits(f, k) {
        return;
    }
    if (f.brain.bdrum[k].play.is_some() || special(f, k)) && (lost(f, k) || holding_lost(f, k)) {
        let s = &mut f.brain.bdrum[k];
        let sp = s.foul.is_some() || s.head.is_some() || s.penalty.is_some();
        (s.foul, s.head, s.penalty) = (None, None, None);
        if sp {
            f.ev("bd_break", k as i64, Vec::new());
            done(f, k);
        }
        drop_play(f, k);
        return;
    }
    foul::step(f, k);
    head::step(f, k);
    penalty::step(f, k);
    kick_drum(f, k, dt, hurt);
}

/// Whether something else has taken the enemy it has in hand.
fn holding_lost(f: &Fight, k: usize) -> bool {
    f.brain.bdrum[k].foe.is_some() && gripped(f, 1 - k)
}

/// The step of a play.
#[allow(clippy::too_many_lines)]
fn kick_drum(f: &mut Fight, k: usize, dt: f64, hurt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(p) = f.brain.bdrum[k].play else {
        return;
    };
    let set = |f: &mut Fight, phase: Phase| {
        if let Some(q) = f.brain.bdrum[k].play.as_mut() {
            q.phase = phase;
        }
    };
    match p.phase {
        Phase::Slide { u, t1 } => {
            let (me, foe) = (f.balls[k].p, f.balls[o].p);
            let gap = geom::sub(foe, me);
            if geom::norm(gap) <= TAKES && free(f, o) {
                play(f, k, true);
                return;
            }
            if t + 1e-9 >= t1 || geom::dot(gap, u) < -0.2 {
                // past them: it sits there
                f.brain.bdrum[k].dry += 1;
                f.ev("bd_air", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(2)]);
                sit(f, k, u);
                return;
            }
            // it bends after them a little
            let want = geom::wrap(dmath::atan2(gap[1], gap[0]) - dmath::atan2(u[1], u[0]));
            let most = geom::radians(BEND) * dt;
            let a = clamp(want, -most, most);
            let (c, s) = (dmath::cos(a), dmath::sin(a));
            let u = [c * u[0] - s * u[1], s * u[0] + c * u[1]];
            let lim = f.rules.a - radius(f, k);
            let at = inside(geom::add(me, geom::scale(u, SLIDE_V * dt)), lim);
            if let Some(pin) = f.brain.bdrum[k].me.as_mut() {
                pin.leg = Leg::still(at, t);
            }
            set(f, Phase::Slide { u, t1 });
        }
        Phase::Trap => {
            if t + 1e-9 < p.plant {
                return;
            }
            take(f, k, Leg::still(p.spot, t), false);
            go(f, k, Leg::still(p.place, t));
            act(f, k, Do::Plant, t, p.kick, unit(geom::sub(p.aim, p.spot)));
            set(f, Phase::Plant);
        }
        Phase::Plant => {
            if let Some(q) = f.brain.bdrum[k].play.as_mut() {
                q.hurt += hurt;
            }
            let way = unit(geom::sub(p.aim, p.spot));
            if p.aside && t + 1e-9 >= p.kick - 0.3 * beat {
                // they step aside just in time
                let lim = f.rules.a - radius(f, o);
                let hand = if geom::dot(p.spot, perp(way)) > 0.0 { -1.0 } else { 1.0 };
                let to = inside(geom::add(p.spot, geom::scale(perp(way), 1.25 * hand)), lim);
                let mut leg = Leg::floor(p.spot, to, t, p.kick + 0.1 * beat, How::Out);
                leg.h = 0.3;
                take(f, k, leg, false);
                if let Some(q) = f.brain.bdrum[k].play.as_mut() {
                    q.aside = false;
                    q.hurt = f64::INFINITY;
                }
                return;
            }
            if t + 1e-9 < p.kick {
                return;
            }
            let hurt = p.hurt + hurt;
            if hurt >= SPOILS {
                f.brain.bdrum[k].dry += 1;
                let foe = f.balls[o].p;
                f.ev(
                    "bd_air",
                    k as i64,
                    vec![fv(foe[0]), fv(foe[1]), iv(if hurt.is_infinite() { 2 } else { 1 })],
                );
                release(f, k, perp(way), 0.0);
                sit(f, k, way);
                return;
            }
            kick(f, k, &p, DMG_KICK, "kick", 0.0);
            // it runs off to be cheered before the ball is there: down the screen, clear of the goal
            let (me, lim) = (f.balls[k].p, f.rules.a - radius(f, k) - 0.05);
            let across = clamp(geom::dot(me, U2) + 0.9 * f.brain.bdrum[k].side, -1.5, 1.5);
            f.brain.bdrum[k].side *= -1.0;
            let to = inside(ud(across, 1.7), lim);
            let t0 = t + 0.4 * beat;
            act(f, k, Do::Kick, t, t0, way);
            act(f, k, Do::Fly, t0, p.knows + BACK * beat, D2);
            go(f, k, Leg::floor(me, to, t0, p.knows + 0.5 * beat, How::Ease));
            set(f, Phase::Flight);
        }
        Phase::Flight => {
            if t + 1e-9 >= p.knows {
                knows(f, k, &p);
            }
        }
        Phase::Net { t: t0, scored, out } => {
            if !scored && t + 1e-9 >= t0 + beat {
                let goals = f.brain.bdrum[k].goals;
                f.ev("bd_score", k as i64, vec![iv(goals)]);
                set(
                    f,
                    Phase::Net {
                        t: t0,
                        scored: true,
                        out,
                    },
                );
            } else if !out && t + 1e-9 >= t0 + HOLD * beat {
                let end = f.brain.bdrum[k].end;
                let at = f.balls[o].p;
                let side = f.rng.uniform(-0.6, 0.6);
                let to = geom::add(
                    geom::scale(OUT[end], f.rules.a - RANGE - f.rng.uniform(0.0, 0.5)),
                    geom::scale(perp(OUT[end]), side),
                );
                let mut leg = Leg::floor(at, to, t, t0 + (HOLD + SPIT) * beat, How::Even);
                leg.h = 1.0;
                take(f, k, leg, true);
                f.ev("bd_out", k as i64, vec![fv(at[0]), fv(at[1])]);
                set(
                    f,
                    Phase::Net {
                        t: t0,
                        scored,
                        out: true,
                    },
                );
            } else if out && t + 1e-9 >= t0 + (HOLD + SPIT) * beat {
                let end = f.brain.bdrum[k].end;
                release(f, k, geom::scale(OUT[end], -1.0), KNOCK_OUT);
                // the goal changes ends
                set_goal(f, k, 1 - end, t + beat, HALF);
                over(f, k, 0.0);
            }
        }
        Phase::Back { t: t1 } => {
            if t + 1e-9 < t1 {
                return;
            }
            let (me, foe) = (f.balls[k].p, f.balls[o].p);
            if f.rng.random() < BONK && f.brain.bdrum[k].dry == 0 {
                // on its head
                f.damage(o, k, DMG_BONK, "bonk", me, 0);
                f.ev("bd_bonk", k as i64, vec![fv(me[0]), fv(me[1])]);
                act(f, k, Do::Dazed, t, t + 1.5 * beat, D2);
                go(f, k, Leg::still(me, t));
                let lim = f.rules.a - radius(f, o);
                let side = if geom::dot(me, U2) > 0.0 { -1.6 } else { 1.6 };
                let to = inside(
                    geom::add(geom::add(me, geom::scale(U2, side)), geom::scale(D2, -0.5)),
                    lim,
                );
                let mut leg = Leg::floor(foe, to, t, t + beat, How::Even);
                (leg.z0, leg.h) = (HEAD_Z, 0.5);
                take(f, k, leg, false);
                f.brain.bdrum[k].dry += 1;
                set(f, Phase::Rest { t: t + 1.5 * beat });
                return;
            }
            // over its own head
            let end = f.brain.bdrum[k].end;
            let to = {
                let s = f.rng.uniform(-0.5, 0.5);
                geom::add(geom::scale(OUT[end], f.rules.a), geom::scale(perp(OUT[end]), s))
            };
            let q = Play {
                spot: foe,
                aim: to,
                answer: Answer::Goal,
                kick: t,
                knows: t + FLIGHT * beat,
                over_head: true,
                phase: Phase::Flight,
                ..p
            };
            f.brain.bdrum[k].play = Some(q);
            kick(f, k, &q, DMG_BICYCLE, "bicycle", BOOT_Z);
        }
        Phase::Rest { t: t1 } => {
            if t + 1e-9 >= t1 {
                over(f, k, 0.0);
            }
        }
    }
}

/// How high the enemy is on its boot as it turns over in the air, on its head, and as it heads them.
pub const BOOT_Z: f64 = 2.6;
pub const HEAD_Z: f64 = 2.0;
pub const BASE_Z: f64 = 1.15;

/// The boot meets them: hurt, everything stands still for a moment, and they fly at the aim.
fn kick(f: &mut Fight, k: usize, p: &Play, dmg: f64, how: &str, z: f64) {
    let t = f.t;
    let foe = f.balls[1 - k].p;
    let way = unit(geom::sub(p.aim, foe));
    let at = geom::sub(foe, geom::scale(way, 0.55));
    land(f, k, dmg, how, at);
    f.ev(
        "bd_kick",
        k as i64,
        vec![
            fv(at[0]),
            fv(at[1]),
            fv(way[0]),
            fv(way[1]),
            iv(i64::from(p.over_head)),
            iv(p.no),
        ],
    );
    let far = geom::norm(geom::sub(p.aim, foe));
    let mut leg = Leg::floor(foe, p.aim, t + STOP, p.knows, How::Even);
    (leg.z0, leg.z1) = (z, 0.35);
    leg.h = clamp(1.5 - 0.3 * far, 0.35, 0.9);
    take(f, k, leg, true);
}

/// The ball is there: a goal, the post, or wide.
fn knows(f: &mut Fight, k: usize, p: &Play) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let end = f.brain.bdrum[k].end;
    let foe = f.balls[o].p;
    let (me, lim) = (f.balls[k].p, f.rules.a - radius(f, k));
    match p.answer {
        Answer::Goal => {
            let s = &mut f.brain.bdrum[k];
            s.goals += 1;
            s.run += 1;
            s.dry = 0;
            let goals = s.goals;
            f.ev(
                "bd_in",
                k as i64,
                vec![fv(foe[0]), fv(foe[1]), iv(end as i64), iv(goals)],
            );
            let mut leg = Leg::floor(
                foe,
                geom::add(foe, geom::scale(OUT[end], NET)),
                t,
                t + 0.25 * beat,
                How::Out,
            );
            (leg.z0, leg.z1) = (0.35, 0.25);
            take(f, k, leg, true);
            // on its knees along the floor
            let way = unit(ud(-0.55 * geom::dot(me, U2).signum(), 0.15));
            let to = inside(geom::add(me, geom::scale(way, 1.1)), lim);
            act(f, k, Do::Knees, t, t + (HOLD + SPIT) * beat, way);
            go(f, k, Leg::floor(me, to, t, t + 1.25 * beat, How::Out));
            if let Some(q) = f.brain.bdrum[k].play.as_mut() {
                q.phase = Phase::Net {
                    t: p.knows,
                    scored: false,
                    out: false,
                };
            }
            land(f, k, DMG_NET, "net", foe);
        }
        Answer::Post => {
            f.brain.bdrum[k].run = 0;
            let post = if geom::dot(foe, perp(OUT[end])) > 0.0 { 1 } else { -1 };
            f.ev("bd_post", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(post)]);
            // they sail back over the ring to where it is running to by then
            let at = f.brain.bdrum[k].me.map_or(me, |pin| pin.leg.b);
            let to = inside(geom::add(at, geom::scale(OUT[end], 0.25)), f.rules.a - radius(f, o));
            let t1 = p.knows + BACK * beat;
            let mut leg = Leg::floor(foe, to, t + CLANG, t1, How::Even);
            (leg.z0, leg.z1, leg.h) = (0.35, BOOT_Z, 1.5);
            take(f, k, leg, true);
            act(f, k, Do::Bicycle, t1 - 0.5 * beat, t1 + 0.9 * beat, OUT[end]);
            if let Some(q) = f.brain.bdrum[k].play.as_mut() {
                q.phase = Phase::Back { t: t1 };
            }
            land(f, k, DMG_POST, "post", foe);
        }
        Answer::Wide => {
            let s = &mut f.brain.bdrum[k];
            s.run = 0;
            s.dry += 1;
            f.ev("bd_wide", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            let back = unit(geom::add(geom::scale(OUT[end], -1.0), geom::scale(foe, -0.25)));
            release(f, k, back, KNOCK_WIDE);
            land(f, k, DMG_WIDE, "wide", foe);
            act(f, k, Do::Oh, t, t + 1.5 * beat, D2);
            if let Some(q) = f.brain.bdrum[k].play.as_mut() {
                q.phase = Phase::Rest { t: t + 1.5 * beat };
            }
        }
    }
}

/// It kicked air (or slid past): it whirls round and sits down for a beat.
fn sit(f: &mut Fight, k: usize, way: V2) {
    let (t, beat, me) = (f.t, f.rules.beat, f.balls[k].p);
    let lim = f.rules.a - radius(f, k);
    act(f, k, Do::Air, t, t + 1.6 * beat, way);
    let to = inside(geom::add(me, geom::scale(way, 0.5)), lim);
    go(f, k, Leg::floor(me, to, t, t + 0.6 * beat, How::Out));
    if let Some(q) = f.brain.bdrum[k].play.as_mut() {
        q.phase = Phase::Rest { t: t + 1.6 * beat };
    }
}

/// A play is over: `more` beats and its rest until the next.
fn over(f: &mut Fight, k: usize, more: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let foe = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    release(f, k, foe, 0.0);
    set_down(f, k);
    act(f, k, Do::Free, t, t, U2);
    let rest = REST[(f.balls[k].level.clamp(1, 3) - 1) as usize];
    let s = &mut f.brain.bdrum[k];
    s.play = None;
    s.next = t + (rest + more) * beat - 1e-3;
}

/// What it wants for this step (`None`: the fighter is not one): it runs round to the enemy's far side from the goal, near enough
/// for its boot, and keeps out of their reach until it is time.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let s = &f.brain.bdrum[k];
    let left = (s.next - t) / beat;
    let goal = geom::scale(OUT[s.end], f.rules.a);
    let behind = unit(geom::sub(v.foe, goal));
    // it closes in for the next play; before that it stands off
    let near = if left < 1.0 || due(f, k) { 1.75 } else { 2.7 };
    let ahead = geom::add(v.foe, geom::scale(v.foe_v, 0.12));
    let place = inside(geom::add(ahead, geom::scale(behind, near)), v.lim);
    let mut to = geom::sub(place, v.me);
    // round them, not through them
    let u = unit(to);
    let off = geom::dot(geom::sub(v.foe, v.me), perp(u));
    let along = geom::dot(geom::sub(v.foe, v.me), u);
    if along > 0.0 && along < geom::norm(to) && off.abs() < 1.5 {
        let hand = if off > 0.0 { -1.0 } else { 1.0 };
        to = geom::add(to, geom::scale(perp(u), hand * 1.6 * (1.5 - off.abs())));
    }
    let d = geom::norm(to);
    Some(Want {
        dir: if d > 0.08 { unit(to) } else { v.u },
        pace: clamp(d / 0.45, 0.05, if left < 1.0 { 1.7 } else { 1.25 }),
        turn: 640.0,
        accel: 12.0,
        ropes: true,
    })
}

//! FLUGELHORN's second form, its rework of Dec 23, 2026 (`docs/studio/2026-12-23-flugelhorn-rework-design.md`): THE MOTH.
//! *Flügel* is a wing, and this one only wants the LAMP, which its enemy is wearing. A FLUGELHORN fights this way in a
//! rework fight whose `forms` gives it form 2; form 1 (its starter, the wing sweep) and every fight without `rework` keep
//! the roster's weapon and abilities. A form is frozen once it is merged: a later rework of it is a form 3 beside this file.
//!
//! Its standard attack is **LAMP**, a bar long ([`Bar`]): CLICK, the enemy lights up; the moth slides to its launch spot, folds
//! its wings, and goes; BONK on the bar's last beat ([`HIT`]), its fore wings clap shut round the glass, and both are thrown.
//! The ladder climbs with every bar that lands: amber (one BONK), yellow (*bonk* BONK, or one and a half laps round the
//! lamp first), white (a HUG, then POP). After the POP the lamp is out for a bar, and the moth creeps over the floor ([`Dark`]).
//! Now and then the light has a loose contact ([`Way::Loose`]). Whoever is not there any more sends it into a corner post,
//! and it comes back off it for a second try.
//!
//! The three specials have their own modules: LOOSE THREAD ([`thread`], level 2, form 1's FLANKING CALL), GLOW UP
//! ([`glow`], level 3, FEATHER SHOWER) and BIG LAMP ([`moon`], below a quarter of its health, TAKE WING). The roster keeps
//! form 1's names, and `bf_core::roster::shown_move` shows these from form 2 on.
//!
//! Its events start with `fh_`, and the specials' with `fha_`, `fhb_` and `fhc_`; the design's table says what each carries.
//! Hits: `bonk`, `wing`, `pop`, `clap`, `sleeve`, `ping`, `hatch`, `bzzt`, `thud`, `slab`, `lamp`, `rope_slam`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod glow;
pub mod moon;
#[cfg(test)]
mod tests;
pub mod thread;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "FLUGELHORN";
pub const FORM: i64 = 2;

/// The beats of a bar: its last is the hit's.
const BEATS: f64 = 4.0;
pub const HIT: f64 = 3.0;
/// The beat the slide to the launch spot begins, and the latest a bar can still be begun.
const LOAD: f64 = 1.0;
const LATEST: f64 = 2.0;
/// Beats before the hit: it goes; from here on it cannot turn any more.
const GO: f64 = 0.62;
const LOCK: f64 = 0.36;
/// Beats from the click to the hit when it was kept from its last lamp: it has seen it all along, and goes at once.
const KEEN: f64 = 0.72;
/// How far to the lamp's side it launches from, and the least that will do.
const SPOT: f64 = 2.05;
const SPOT_LEAST: f64 = 1.55;
/// Its fastest flight (ring units a second).
const FASTEST: f64 = 17.0;
/// How much further than the two balls' radii a head still finds its lamp.
const NEAR: f64 = 0.42;
/// Seconds both are still, head on glass.
const FREEZE: f64 = 0.085;
/// How far the lamp is thrown (its dice add a little) and for how many beats; how far the moth goes back, for how many.
const THROWN: f64 = 2.7;
const THROWN_BEATS: f64 = 1.05;
const BACK: f64 = 1.0;
const BACK_BEATS: f64 = 0.7;
/// The POP throws further.
const POP_FAR: f64 = 3.9;
/// The laps round the lamp (in turns), how far out, and the beats before the hit a wing's edge slaps it.
const LAPS: f64 = 1.5;
const ORBIT: f64 = 1.5;
const SLAPS: [f64; 3] = [1.5, 1.0, 0.5];
/// Beats before the hit: it goes toward a lamp with a loose contact; the light dies; it comes on again.
const LOOSE_GO: f64 = 1.55;
const LOOSE: f64 = 1.2;
const LOOSE_ON: f64 = 0.24;
/// How far in front of the lamp it stops in the air.
const LOOSE_AT: f64 = 1.75;
/// Beats after a miss: it is at the post; it comes back off it; the second try lands.
const POST: f64 = 0.55;
const POST_GO: f64 = 0.85;
const POST_HIT: f64 = 1.5;
/// Beats a post stays lit.
const POST_LIT: f64 = 4.0;
/// The dark bar: beats after the POP until it claps shut from below, and how far that reaches.
const CLAP: f64 = 2.5;
const CLAP_REACH: f64 = 1.85;
/// The odds of the laps on the yellow rung, and of a loose contact.
const ORBITS: f64 = 0.5;
const LOOSES: f64 = 0.17;
/// The share of a knock it takes while it loads.
const ROOTED: f64 = 0.35;
/// Bars between two of its earned specials.
const BETWEEN: i64 = 2;
/// Beats a due special may keep the standard attack waiting.
const PATIENCE: f64 = 3.0;
/// Beats the low special leaves the enemy for a special of its own.
const THEIRS: f64 = 7.0;
/// The smallest ring its specials fit in (SOPRILLO SAX's SMALL WORLD shrinks it).
const ROOM: f64 = 2.95;
/// An enemy that was let go in the middle of a move of its own catches up with that move no faster than this (ring units
/// a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// Seconds of daze given each step while something of its own carries the enemy whole.
const DAZE: f64 = 0.05;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it counts
/// [`FRAIL`] times.
pub(crate) const TUNE: f64 = 2.36;
pub(crate) const FRAIL: f64 = 1.6;
const DMG_BONK: f64 = 3.0;
const DMG_SMALL: f64 = 1.2;
const DMG_SECOND: f64 = 3.4;
const DMG_AGAIN: f64 = 2.0;
const DMG_WING: f64 = 1.0;
const DMG_LOOSE: f64 = 4.0;
const DMG_POP: f64 = 6.0;
const DMG_CLAP: f64 = 2.0;
const DMG_SLAM: f64 = 1.1;
/// How much harder or softer an attack can come out ([`roll`]), and all of a fight's.
const SWAY: f64 = 0.4;
const DAY: f64 = 0.16;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];

/// How a bar's attack comes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Way {
    #[default]
    Straight,
    Orbit,
    Loose,
}

/// A bar of the standard attack, from the CLICK to the hit.
#[derive(Clone, Copy, Debug)]
struct Bar {
    /// When the hit lands.
    t_hit: f64,
    /// When the CLICK was.
    t_click: f64,
    rung: i64,
    way: Way,
    /// The launch spot's side of the lamp on the screen.
    side: f64,
    loaded: bool,
    /// On its way: from where, since when, to where, and whether it can still turn.
    from: Option<(V2, f64)>,
    to: V2,
    locked: bool,
    /// The contact it is on its way to: the first, small one of two (yellow), or the last.
    small: bool,
    /// Laps: the angle it began at, which way round; the slaps so far.
    a0: f64,
    turn: f64,
    slaps: usize,
    /// The light has died, and come on again.
    died: bool,
    back_on: bool,
    /// How hard it is.
    force: f64,
}

/// What it is doing apart from its specials.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    #[default]
    Idle,
    Bar(Bar),
    /// Both stand still, head on glass, until `t1`; then both are thrown along `u` for `far`, or (a white lamp) the wings stay shut
    /// until then and it goes POP.
    Shut {
        t1: f64,
        u: V2,
        far: f64,
        hug: bool,
        force: f64,
    },
    /// It is thrown back, from `from` to `to`; the lamp was white if `dark`.
    Thrown {
        from: V2,
        to: V2,
        t0: f64,
        t1: f64,
        dark: Option<f64>,
    },
    /// Past the lamp, into a corner post, and back.
    Post {
        from: V2,
        post: V2,
        t0: f64,
        there: bool,
        back: Option<V2>,
        force: f64,
    },
    /// No lamp: flat on the floor until `t1`; it claps shut at `t_clap`.
    Dark {
        t_clap: f64,
        t1: f64,
        clapped: bool,
    },
}

/// The enemy flies.
#[derive(Clone, Debug)]
struct Flight {
    way: Vec<V2>,
    t0: f64,
    t1: f64,
    /// The points of the way at which it meets a rope, and how many of them it has met.
    ropes: Vec<usize>,
    met: usize,
    /// What it takes at a rope, how high it flies, and whether it keeps its pace to the end.
    dmg: f64,
    high: f64,
    even: bool,
    /// Whether it is still in a special's hands when it lands.
    kept: bool,
}

/// Whoever it carries: where, and whether something of the enemy's own moves its ball, so that its weapon has to wait too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a FLUGELHORN in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    mode: Mode,
    /// How bright the next lamp is (1 amber, 2 yellow, 3 white); bars begun; how many the next earned special waits for.
    rung: i64,
    n: i64,
    owed: i64,
    t_free: f64,
    /// Whether something kept it from the last lamp (a wave, a fist, a hook): then the next one comes as soon as it is free.
    kept: bool,
    /// Since when a special of its has been due.
    t_due: Option<f64>,
    /// How hard its attacks are in this fight.
    day: f64,
    mood: f64,
    flight: Option<Flight>,
    foe: Option<Pin>,
    me: Option<Pin>,
    leash: Option<(V2, f64)>,
    /// When the enemy's last special began, and how far the events are read.
    t_theirs: f64,
    seen: usize,
    /// For the picture: the heights, the wings (0 open, 1 shut), the enemy's spin (turns), what it does; whether the moth is not in the ring.
    foe_z: f64,
    me_z: f64,
    wings: f64,
    spin: f64,
    does: i64,
    gone: bool,
    t_pose: f64,
    /// Its specials, one at a time, and how many of each there have been.
    thread: Option<thread::Thread>,
    glow: Option<glow::Glow>,
    moon: Option<moon::Moon>,
    threads: i64,
    glows: i64,
    earned: Option<Special>,
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Thread,
    Glow,
    Moon,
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

fn lerp(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

fn mix(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Fast at first, then slower and slower.
fn settle(u: f64) -> f64 {
    let v = 1.0 - clamp(u, 0.0, 1.0);
    1.0 - v * v * v
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn angle(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn inside(p: V2, lim: f64) -> V2 {
    let lim = lim.max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// The place `x` to the right and `y` toward the camera of the ring's middle, as it is seen on the screen.
fn seen_at(x: f64, y: f64) -> V2 {
    geom::add(geom::scale(U2, x), geom::scale(D2, y))
}

/// How far it is from `p` along `u` until a ball's middle is at the ropes.
fn to_rope(p: V2, u: V2, lim: f64) -> f64 {
    let mut far = f64::MAX;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            far = far.min((lim.copysign(u[ax]) - p[ax]) / u[ax]);
        }
    }
    far.max(0.0)
}

/// Whether fighter `k` is a FLUGELHORN in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(kind: &AbilityKind) -> bool {
    matches!(kind, AbilityKind::Flank | AbilityKind::Arc | AbilityKind::TakeWing)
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

/// Whether its own weapon moves fighter `o`'s feet: a hop, a step, a roll, an anchor.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether the enemy can be taken hold of (it may be in this moth's own hands already).
fn free(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    !gripped(f, o) && (!f.balls[o].carried || f.brain.flugel[k].foe.is_some())
}

/// Whether the enemy has hold of fighter `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.flugel[k].me.is_none())
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and waits with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let loose = footloose(f, o);
    if f.brain.flugel[k].foe.is_none() && f.grapple.gr[o].is_some() {
        grapple::release(f, o, "moth");
    }
    let b = &mut f.balls[o];
    let was = f.brain.flugel[k].foe;
    let whole = was.is_some_and(|q| q.whole || geom::norm(geom::sub(b.p, q.p)) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.flugel[k].foe = Some(Pin { p, whole });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.flugel[k];
    if s.foe.take().is_none() {
        return;
    }
    s.foe_z = 0.0;
    s.does = 0;
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts the moth itself at `p`, as fast as it can fly.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    let lim = f.rules.a - radius(f, k);
    let most = FASTEST * f.rules.dt;
    let was = f.balls[k].p;
    let gap = geom::sub(inside(p, lim), was);
    let d = geom::norm(gap);
    let p = if d > most {
        geom::add(was, geom::scale(gap, most / d))
    } else {
        geom::add(was, gap)
    };
    f.brain.flugel[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// The moth flies by itself again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.flugel[k];
    s.gone = false;
    s.me_z = 0.0;
    if s.me.take().is_none() {
        return;
    }
    let v = f.rules.v;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.v = geom::scale(unit(to), v);
    b.boost = 0.0;
}

/// After every step's weapons: whoever a moth carries is where it carries it.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.flugel[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.flugel[k].foe.is_none() && !f.balls[1 - k].carried;
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.flugel[k].leash = on.then_some((to, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.flugel[k];
            let Some(mut pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            let ball = &mut f.balls[b];
            if !own && geom::norm(geom::sub(ball.p, pin.p)) > 1e-6 {
                pin.whole = true;
            }
            ball.p = pin.p;
            let n = geom::norm(ball.v);
            if n > 1e-9 {
                ball.v = geom::scale(ball.v, 1e-3 / n);
            }
            if pin.whole && !own {
                ball.stun = ball.stun.max(DAZE);
            }
            if !own {
                f.brain.flugel[k].foe = Some(pin);
            }
        }
    }
}

/// The share of a knock fighter `k` takes: a moth that is loading keeps its head where it is.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) && matches!(f.brain.flugel[k].mode, Mode::Bar(_)) {
        ROOTED
    } else {
        1.0
    }
}

/// Whether nothing can hit fighter `k` now: a moth that sits on the moon.
pub fn gone(f: &Fight, k: usize) -> bool {
    on(f, k) && f.brain.flugel[k].gone
}

/// Whether one of its specials is under way, or it has its enemy in hand: whoever wants to take hold of it waits.
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.flugel[k];
    on(f, k) && (special(s) || s.foe.is_some())
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.flugel[k].ready {
        return;
    }
    let seen = f.events.len();
    let mood = f.rng.uniform(-1.0, 1.0);
    let day = 1.0 + f.rng.uniform(-DAY, DAY);
    let s = &mut f.brain.flugel[k];
    *s = State {
        ready: true,
        zero: s.zero,
        day,
        mood,
        rung: 1,
        seen,
        t_pose: -1.0,
        t_theirs: f64::NEG_INFINITY,
        ..State::default()
    };
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.thread.is_some() || s.glow.is_some() || s.moon.is_some()
}

/// Whether nothing of its is under way (its enemy may still be flying).
fn idle(s: &State) -> bool {
    matches!(s.mode, Mode::Idle) && !special(s)
}

/// The beat of its bar at the fight's time (0 to 4).
fn in_bar(f: &Fight, k: usize) -> Option<f64> {
    let zero = f.brain.flugel[k].zero?;
    Some(((f.t - zero) / f.rules.beat + 1e-6).rem_euclid(BEATS))
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.flugel[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp && !their_turn(f, k);
    let s = &f.brain.flugel[k];
    f.rules.a >= ROOM && (low || (s.n >= s.owed && b.ready.iter().flatten().any(|r| f.t + 0.5 * f.rules.beat >= *r)))
}

/// `fire`'s branch for it: LOOSE THREAD ([`thread`]), GLOW UP ([`glow`]) and BIG LAMP ([`moon`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) || !takes(&ab.kind) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::Flank => Special::Thread,
        AbilityKind::Arc => Special::Glow,
        _ => Special::Moon,
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.flugel[k].zero.get_or_insert(zero);
    if special(&f.brain.flugel[k]) || lost(f, k) || f.rules.a < ROOM {
        // (only the workbench fires a special without asking [`taken`])
        return true;
    }
    cut(f, k);
    let s = &mut f.brain.flugel[k];
    s.owed = s.n + BETWEEN;
    s.t_due = None;
    match sp {
        Special::Thread => {
            s.earned = Some(sp);
            thread::start(f, k);
        }
        Special::Glow => {
            s.earned = Some(sp);
            glow::start(f, k);
        }
        Special::Moon => moon::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, LOOSE THREAD first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r))
}

/// Whether its special `ab` cannot start now: it is busy, or it is not that special's beat of the bar, or the enemy cannot be taken hold
/// of, or the ring is too small for it.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) || !takes(&ab.kind) {
        return false;
    }
    let s = &f.brain.flugel[k];
    if special(s) || lost(f, k) || f.rules.a < ROOM || stunned(f, k) {
        return true;
    }
    let Some(b) = in_bar(f, k) else { return true };
    let b = b.round() as i64 % 4;
    let clear = idle(s) && s.n >= s.owed && !gripped(f, 1 - k);
    match ab.kind {
        AbilityKind::TakeWing => their_turn(f, k) || matches!(s.mode, Mode::Shut { .. }),
        AbilityKind::Flank => !clear || b % 2 != 0 || (both_due(f, k) && s.earned == Some(Special::Thread)),
        _ => !clear || b % 2 != 0 || (both_due(f, k) && s.earned != Some(Special::Thread)),
    }
}

/// Whether the enemy's own special is still going on: a picture as long as BIG LAMP wants the ring to itself. (Nobody says when
/// a special is over, so it is given [`THEIRS`] beats; and nobody waits who is all but beaten.)
fn their_turn(f: &Fight, k: usize) -> bool {
    f.balls[k].hp > 0.45 * f.rules.low_hp && f.t < f.brain.flugel[k].t_theirs + THEIRS * f.rules.beat
}

/// Whether moth `k` has its enemy in hand, or its shadow over the ring: its enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.flugel[k];
    on(f, k) && (s.foe.is_some() || special(s))
}

/// How hard an attack comes out: one roll of its dice for all of it (on every small hit they would average out, and the app's
/// Auto-balance finds no handicap that makes some pairs even).
fn roll(f: &mut Fight, k: usize) -> f64 {
    f.brain.flugel[k].day * (1.0 + f.rng.uniform(-SWAY, SWAY))
}

/// A blow of `dmg` on the enemy at `p` that leaves it alive: the joke is always finished.
fn soft_blow(f: &mut Fight, k: usize, p: V2, dmg: f64, how: &str) -> bool {
    let o = 1 - k;
    let mut dmg = dmg * TUNE;
    let b = &f.balls[o];
    let scale =
        f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
    if scale > 1e-9 {
        dmg = dmg.min((b.hp - 0.4) / scale);
    }
    dmg > 0.0 && f.damage(k, o, dmg, how, p, 0)
}

/// Where its middle is when its head is on the lamp, coming along `u`.
fn at_glass(f: &Fight, lamp: V2, u: V2) -> V2 {
    let d = radius(f, 0) + radius(f, 1) - 0.04;
    geom::sub(lamp, geom::scale(u, d))
}

/// Its launch spot beside the lamp, on the side `side` of it.
fn spot(f: &Fight, k: usize, side: f64) -> V2 {
    let foe = f.balls[1 - k].p;
    inside(geom::add(foe, geom::scale(U2, SPOT * side)), f.rules.a - radius(f, k))
}

/// The fighter's beat: the bars count from the fight's first.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let zero = ((f.t / f.rules.beat).round() - kb as f64) * f.rules.beat;
    f.brain.flugel[k].zero.get_or_insert(zero);
}

/// Begins a bar if it can: on the bar's first beat, or, if something kept it, on a later half beat; the hit stays where it is.
/// If its last lamp was taken from it on the way, it does not wait for a bar at all ([`KEEN`]): an enemy that takes it along in every
/// bar (the UKULELE's waves) would never see it come.
fn begin(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let Some(b) = in_bar(f, k) else { return };
    let step = f.rules.dt / beat;
    let keen = f.brain.flugel[k].kept;
    let on_time = if keen {
        (b * 4.0).fract() <= 4.4 * step
    } else {
        b <= LATEST + step && (b * 2.0).fract() <= 2.2 * step
    };
    if !on_time {
        return;
    }
    let waits = due(f, k);
    let s = &mut f.brain.flugel[k];
    if waits {
        // a special of its waits for its moment; but not for ever
        let since = *s.t_due.get_or_insert(t);
        if t < since + PATIENCE * beat {
            return;
        }
    } else {
        s.t_due = None;
    }
    let o = 1 - k;
    if t + 1e-6 < f.brain.flugel[k].t_free
        || lost(f, k)
        || stunned(f, k)
        || f.balls[k].boost > super::STAGGER
        || (gripped(f, o) && !f.balls[o].grabbed)
    {
        return;
    }
    let (dice, orbit) = (f.rng.random(), f.rng.random());
    let turn = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let force = roll(f, k);
    let gap = geom::sub(f.balls[k].p, f.balls[o].p);
    let near = geom::dot(gap, U2);
    let s = &mut f.brain.flugel[k];
    s.n += 1;
    s.kept = false;
    let late = keen || b > LOAD + 0.1;
    let way = if s.n > 2 && !late && dice < LOOSES {
        Way::Loose
    } else if s.rung == 2 && !late && orbit < ORBITS {
        Way::Orbit
    } else {
        Way::Straight
    };
    let (rung, n) = (s.rung, s.n);
    // the side it is on; if there is no room for a run on that side, the other
    let mut side = if near >= 0.0 { 1.0 } else { -1.0 };
    let foe = f.balls[o].p;
    let room = |side: f64| geom::norm(geom::sub(spot(f, k, side), foe));
    if room(side) < SPOT_LEAST && room(-side) > room(side) {
        side = -side;
    }
    let t_click = t - b.fract().min(0.5).min(step * 2.0) * beat;
    // (a keen one is there on the next half beat that leaves it the time)
    let at = if keen {
        ((b + KEEN) * 2.0 - 0.02).ceil() / 2.0
    } else {
        HIT
    };
    let t_hit = t + (at - b) * beat;
    f.brain.flugel[k].mode = Mode::Bar(Bar {
        t_hit,
        t_click,
        rung,
        way,
        side,
        loaded: false,
        from: None,
        to: foe,
        locked: false,
        small: rung == 2 && way == Way::Straight && !late,
        a0: 0.0,
        turn,
        slaps: 0,
        died: false,
        back_on: false,
        force,
    });
    let code = match way {
        Way::Straight => 0,
        Way::Orbit => 1,
        Way::Loose => 2,
    };
    f.ev(
        "fh_click",
        k as i64,
        vec![
            iv(rung),
            fv(t_click),
            fv(t_hit),
            fv(foe[0]),
            fv(foe[1]),
            iv(code),
            iv(n),
        ],
    );
}

/// On its way to the lamp: from `c.from`, to be there at `t1`; it can turn until `lock` seconds before.
fn dive(f: &mut Fight, k: usize, t1: f64, lock: f64, c: &mut Bar) {
    let (t, o) = (f.t, 1 - k);
    let me = f.balls[k].p;
    let (from, t0) = *c.from.get_or_insert((me, t));
    if !c.locked {
        let foe = f.balls[o].p;
        let left = (t1 - t).max(0.0);
        // where the lamp will be
        let v = if f.balls[o].carried { [0.0; 2] } else { f.balls[o].v };
        let to = inside(
            geom::add(foe, geom::scale(v, (left * 0.8).min(0.16))),
            f.rules.a - radius(f, o),
        );
        let gap = geom::sub(to, from);
        let u = if geom::norm(gap) > 1e-6 { unit(gap) } else { U2 };
        c.to = at_glass(f, to, u);
        // (whoever hops is only there when it lands)
        let lock = if footloose(f, o) { lock.min(0.05) } else { lock };
        if t + 1e-9 >= t1 - lock {
            c.locked = true;
            f.ev(
                "fh_go",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(c.to[0]), fv(c.to[1]), fv(t1)],
            );
        }
    }
    let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
    // slow, and then not
    let p = lerp(from, c.to, u * u * (0.4 + 0.6 * u));
    carry_me(f, k, p);
    let s = &mut f.brain.flugel[k];
    s.me_z = 0.5 * dmath::sin(PI * u);
    s.wings = 0.85 - 0.5 * u;
}

/// Its head is where the lamp was to be: is it there?
fn touches(f: &Fight, k: usize) -> bool {
    let gap = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    geom::norm(gap) < radius(f, 0) + radius(f, 1) + NEAR
}

/// A bar, this step.
fn bar(f: &mut Fight, k: usize, mut c: Bar) {
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    if lost(f, k) || (f.brain.flugel[k].me.is_none() && f.balls[k].boost > super::STAGGER && t > c.t_hit - GO * beat) {
        f.brain.flugel[k].kept = true;
        off(f, k);
        return;
    }
    let left = (c.t_hit - t) / beat;
    if !c.loaded && left <= HIT - LOAD + 1e-6 && t > c.t_click + 0.2 * beat {
        c.loaded = true;
        let p = spot(f, k, c.side);
        f.ev("fh_load", k as i64, vec![fv(p[0]), fv(p[1]), fv(c.side)]);
        c.a0 = angle(geom::sub(f.balls[k].p, f.balls[o].p));
    }
    match c.way {
        Way::Straight => {
            if c.small {
                // the first of two: half a head, a beat before the other
                if left <= 1.0 + GO {
                    dive(f, k, c.t_hit - beat, LOCK * beat, &mut c);
                }
                if t + 1e-9 >= c.t_hit - beat {
                    let (me, foe) = (f.balls[k].p, f.balls[o].p);
                    let u = unit(geom::sub(foe, me));
                    if touches(f, k) && f.damage(k, o, DMG_SMALL * c.force * TUNE, "bonk", foe, 0) {
                        f.ev(
                            "fh_bonk",
                            k as i64,
                            vec![fv(foe[0]), fv(foe[1]), fv(u[0]), fv(u[1]), iv(0), iv(c.rung)],
                        );
                        if !f.balls[o].carried {
                            f.knock(o, u, 0.35);
                        }
                    }
                    c.small = false;
                    c.locked = false;
                    c.from = None;
                    f.brain.flugel[k].me_z = 0.0;
                }
            } else if left <= GO + 1e-6 {
                dive(f, k, c.t_hit, LOCK * beat, &mut c);
            } else if f.brain.flugel[k].me.is_some() {
                // off the glass again, for a second run
                let foe = f.balls[o].p;
                let u = unit(geom::sub(f.balls[k].p, foe));
                let v = settle((1.0 - left) / (1.0 - GO));
                carry_me(f, k, geom::add(foe, geom::scale(u, 1.16 + 0.95 * v)));
                f.brain.flugel[k].wings = v;
            }
        }
        Way::Orbit => {
            if c.loaded && t + 1e-9 < c.t_hit - 0.3 * beat {
                let from = *c.from.get_or_insert((f.balls[k].p, t));
                let u = clamp((t - from.1) / (c.t_hit - 0.3 * beat - from.1), 0.0, 1.0);
                let foe = f.balls[o].p;
                let r0 = geom::norm(geom::sub(from.0, foe)).min(2.6);
                let r = mix(r0, ORBIT, smooth(2.2 * u));
                let a = c.a0 + c.turn * TAU * LAPS * (0.25 * u + 0.75 * u * u);
                carry_me(f, k, geom::add(foe, geom::scale(dirv(a), r)));
                let s = &mut f.brain.flugel[k];
                s.me_z = 0.35;
                s.wings = 0.15;
                while c.slaps < SLAPS.len() && left <= SLAPS[c.slaps] + 1e-6 {
                    c.slaps += 1;
                    let near = geom::norm(geom::sub(f.balls[k].p, foe)) < 2.2;
                    if near && soft_blow(f, k, foe, DMG_WING * c.force, "wing") {
                        f.ev("fh_slap", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(c.slaps as i64)]);
                    }
                }
            } else if c.loaded {
                if t + 1e-9 < c.t_hit && left > 0.27 {
                    c.from = None;
                    c.locked = false;
                }
                dive(f, k, c.t_hit, 0.12 * beat, &mut c);
            }
        }
        Way::Loose => {
            if !c.died && left <= LOOSE_GO {
                // off it goes, wings shut
                let (from, t0) = *c.from.get_or_insert((f.balls[k].p, t));
                let foe = f.balls[o].p;
                let u = unit(geom::sub(from, foe));
                let to = geom::add(foe, geom::scale(u, LOOSE_AT));
                let v = clamp((t - t0) / ((LOOSE_GO - LOOSE) * beat), 0.0, 1.0);
                carry_me(f, k, lerp(from, to, v * v));
                f.brain.flugel[k].me_z = 0.35 * v;
                if left <= LOOSE + 1e-6 {
                    c.died = true;
                    f.ev("fh_loose", k as i64, vec![fv(c.t_hit - LOOSE_ON * beat)]);
                }
            } else if c.died && !c.back_on {
                let p = f.balls[k].p;
                // hanging there, in front of a lamp that is not lit; never quite in its way
                let foe = f.balls[o].p;
                let gap = geom::sub(p, foe);
                let d = geom::norm(gap);
                let p = if d < 1.5 {
                    geom::add(foe, geom::scale(unit(gap), 1.5))
                } else if d > 2.4 {
                    geom::add(foe, geom::scale(unit(gap), 2.4))
                } else {
                    p
                };
                carry_me(f, k, p);
                let s = &mut f.brain.flugel[k];
                s.me_z = 0.35;
                s.wings = 0.2;
                if left <= LOOSE_ON {
                    c.back_on = true;
                    c.from = None;
                    f.ev(
                        "fh_click",
                        k as i64,
                        vec![iv(c.rung), fv(t), fv(c.t_hit), fv(foe[0]), fv(foe[1]), iv(3), iv(0)],
                    );
                }
            }
            if c.back_on {
                dive(f, k, c.t_hit, 0.08 * beat, &mut c);
            }
        }
    }
    f.brain.flugel[k].mode = Mode::Bar(c);
    if t + 1e-9 >= c.t_hit {
        let dmg = match c.way {
            Way::Loose => DMG_LOOSE,
            Way::Straight if c.rung == 2 => DMG_SECOND,
            _ => DMG_BONK,
        };
        contact(f, k, c.rung, c.force, dmg, 1);
    }
}

/// Head on glass (or not): the hit of a bar, or of its second try (`big` 2).
fn contact(f: &mut Fight, k: usize, rung: i64, force: f64, dmg: f64, big: i64) {
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let u = unit(geom::sub(foe, me));
    if !touches(f, k) {
        if big == 2 {
            thrown(f, k, geom::scale(u, -1.0), None);
        } else {
            miss(f, k, u, force);
        }
        return;
    }
    let hugs = rung == 3 && big == 1 && free(f, k);
    // (a hug is not a blow: what it costs comes with the POP)
    let hit = hugs || f.damage(k, o, dmg * force * TUNE, "bonk", foe, 0);
    let tilt = f.rng.uniform(-0.3, 0.3);
    let way = dirv(angle(u) + tilt);
    f.ev(
        "fh_bonk",
        k as i64,
        vec![fv(foe[0]), fv(foe[1]), fv(way[0]), fv(way[1]), iv(big), iv(rung)],
    );
    if hit && big == 1 {
        let s = &mut f.brain.flugel[k];
        s.rung = rung % 3 + 1;
    }
    if !free(f, k) || !hit {
        if hit {
            f.knock(o, u, 0.9);
        }
        thrown(f, k, geom::scale(u, -1.0), None);
        return;
    }
    let force_far = 0.85 + 0.15 * force.min(1.5);
    let far = THROWN * force_far + f.rng.uniform(-0.3, 0.3);
    unhand(f, k);
    take(f, k, foe);
    carry_me(f, k, me);
    let t1 = if hugs { t + beat } else { t + FREEZE };
    let s = &mut f.brain.flugel[k];
    s.wings = 1.0;
    s.me_z = 0.0;
    s.does = if hugs { 2 } else { 1 };
    s.mode = Mode::Shut {
        t1,
        u: way,
        far,
        hug: hugs,
        force,
    };
    if hugs {
        f.ev("fh_hug", k as i64, vec![fv(t1)]);
    }
}

/// The enemy's flight, if there is one, is over: it is wherever it is.
fn unhand(f: &mut Fight, k: usize) {
    f.brain.flugel[k].flight = None;
}

/// Head on glass, until both are thrown.
fn shut(f: &mut Fight, k: usize, t1: f64, u: V2, far: f64, hug: bool, force: f64) {
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    if gripped(f, o) || lost(f, k) {
        let away = geom::sub(f.balls[o].p, f.balls[k].p);
        release(f, k, away, 0.0);
        off(f, k);
        return;
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    take(f, k, foe);
    carry_me(f, k, me);
    if t + 1e-9 < t1 {
        return;
    }
    let mut u = u;
    if hug {
        // the way with the most room
        let lim = f.rules.a - radius(f, o);
        let mut best = f64::MIN;
        for i in -4..=4_i32 {
            let w = dirv(angle(geom::sub(foe, me)) + 0.3 * f64::from(i));
            let room = to_rope(foe, w, lim).min(4.0) - 0.3 * f64::from(i.abs());
            if room > best + 1e-9 {
                best = room;
                u = w;
            }
        }
        f.damage(k, o, DMG_POP * force * TUNE, "pop", foe, 0);
        f.ev("fh_pop", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(u[0]), fv(u[1])]);
    }
    let bend = f.rng.uniform(-0.5, 0.5);
    let lim = f.rules.a - radius(f, o);
    let (far, beats) = if hug {
        (POP_FAR, THROWN_BEATS + 0.25)
    } else {
        (far, THROWN_BEATS)
    };
    let (way, ropes) = curve(foe, angle(u), far, bend, lim);
    f.brain.flugel[k].does = 3;
    fly(f, k, way, ropes, beats, DMG_SLAM * force, 0.45, false, false);
    let back = unit(geom::sub(me, foe));
    thrown(f, k, back, hug.then_some(on_beat(f, k) + CLAP * beat));
}

/// The moth goes back along `u` and shakes its head; after a POP (`dark`: when it claps) there is no lamp any more.
fn thrown(f: &mut Fight, k: usize, u: V2, dark: Option<f64>) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let to = inside(geom::add(me, geom::scale(u, BACK)), f.rules.a - radius(f, k));
    let s = &mut f.brain.flugel[k];
    s.me_z = 0.0;
    s.mode = Mode::Thrown {
        from: me,
        to,
        t0: t,
        t1: t + BACK_BEATS * beat,
        dark,
    };
    carry_me(f, k, me);
}

/// The lamp is not there any more: on it goes, into the post that lies nearest its way.
fn miss(f: &mut Fight, k: usize, u: V2, force: f64) {
    let me = f.balls[k].p;
    f.ev("fh_miss", k as i64, vec![fv(me[0]), fv(me[1])]);
    let lim = f.rules.a - radius(f, k);
    let u = match f.brain.flugel[k].mode {
        Mode::Bar(c) => c.from.map_or(u, |(from, _)| {
            let d = geom::sub(c.to, from);
            if geom::norm(d) > 0.2 { unit(d) } else { u }
        }),
        _ => u,
    };
    let mut post = [lim, lim];
    let mut best = f64::MIN;
    for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let p = [lim * x, lim * y];
        let gap = geom::sub(p, me);
        let worth = 2.0 * geom::dot(unit(gap), u) - 0.25 * geom::norm(gap);
        if worth > best {
            best = worth;
            post = p;
        }
    }
    let t0 = f.t;
    f.brain.flugel[k].mode = Mode::Post {
        from: me,
        post,
        t0,
        there: false,
        back: None,
        force,
    };
    carry_me(f, k, me);
}

/// Into the post, and off it again.
fn post(f: &mut Fight, k: usize) {
    let (t, beat, o) = (f.t, f.rules.beat, 1 - k);
    let Mode::Post {
        from,
        post,
        t0,
        mut there,
        mut back,
        force,
    } = f.brain.flugel[k].mode
    else {
        return;
    };
    if lost(f, k) {
        off(f, k);
        return;
    }
    let b = (t - t0) / beat;
    if b < POST_GO {
        carry_me(f, k, lerp(from, post, clamp(b / POST, 0.0, 1.0)));
        f.brain.flugel[k].wings = 0.3;
        if b >= POST && !there {
            there = true;
            f.ev(
                "fh_post",
                k as i64,
                vec![
                    fv(f.rules.a.copysign(post[0])),
                    fv(f.rules.a.copysign(post[1])),
                    fv(t + POST_LIT * beat),
                ],
            );
        }
    } else {
        let me = f.balls[k].p;
        let start = *back.get_or_insert(me);
        let foe = f.balls[o].p;
        let u = unit(geom::sub(foe, start));
        let v = clamp((b - POST_GO) / (POST_HIT - POST_GO), 0.0, 1.0);
        let to = at_glass(f, foe, u);
        carry_me(f, k, lerp(start, to, v * v));
        f.brain.flugel[k].me_z = 0.5 * dmath::sin(PI * v);
    }
    f.brain.flugel[k].mode = Mode::Post {
        from,
        post,
        t0,
        there,
        back,
        force,
    };
    if b + 1e-9 >= POST_HIT {
        contact(f, k, 1, force, DMG_AGAIN, 2);
    }
}

/// Flat on the floor, in the floor's colours, after a lamp that is out.
fn dark(f: &mut Fight, k: usize, t_clap: f64, t1: f64, clapped: bool) {
    let (t, o) = (f.t, 1 - k);
    f.brain.flugel[k].wings = 0.0;
    if t + 1e-9 >= t_clap && !clapped {
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let gap = geom::sub(foe, me);
        let near = geom::norm(gap) < CLAP_REACH && !lost(f, k) && !stunned(f, k);
        let dmg = DMG_CLAP * roll(f, k) * TUNE;
        let hit = near && f.damage(k, o, dmg, "clap", foe, 0);
        if hit && !f.balls[o].carried {
            f.knock(o, gap, 0.6);
        }
        f.ev("fh_clap", k as i64, vec![fv(foe[0]), fv(foe[1]), bv(hit)]);
        f.brain.flugel[k].mode = Mode::Dark {
            t_clap,
            t1,
            clapped: true,
        };
    }
    if t + 1e-9 >= t1 {
        f.brain.flugel[k].mode = Mode::Idle;
    }
}

/// A way `l` long from `p` in the direction `a`, bending by `bend` on the whole, off the ropes like a ball: a point every
/// twentieth of a unit, and the points at which it meets a rope.
fn curve(p: V2, a: f64, l: f64, bend: f64, lim: f64) -> (Vec<V2>, Vec<usize>) {
    const D: f64 = 0.05;
    let n = (l / D).ceil().max(2.0) as usize;
    let (mut q, mut v, mut b) = (inside(p, lim), dirv(a), bend / n as f64);
    let mut pts = vec![q];
    let mut ropes: Vec<usize> = Vec::new();
    for i in 1..=n {
        let (c, s) = (dmath::cos(b), dmath::sin(b));
        v = [c * v[0] - s * v[1], s * v[0] + c * v[1]];
        q = geom::add(q, geom::scale(v, D));
        let mut met = false;
        for ax in 0..2 {
            if q[ax].abs() > lim {
                q[ax] = lim.copysign(q[ax]);
                if v[ax] * q[ax] > 0.0 {
                    v[ax] = -v[ax];
                    met = true;
                }
            }
        }
        if met {
            b = -b;
            // (a rope it slides along is one meeting, not twenty)
            if ropes.last().is_none_or(|&j| i - j > 8) {
                ropes.push(i);
            }
        }
        pts.push(q);
    }
    (pts, ropes)
}

/// The enemy is off along `way` for `beats` beats.
#[allow(clippy::too_many_arguments)]
fn fly(
    f: &mut Fight,
    k: usize,
    way: Vec<V2>,
    ropes: Vec<usize>,
    beats: f64,
    dmg: f64,
    high: f64,
    even: bool,
    kept: bool,
) {
    let (t, o) = (f.t, 1 - k);
    let t1 = t + beats * f.rules.beat;
    let from = way[0];
    f.brain.flugel[k].flight = Some(Flight {
        way,
        t0: t,
        t1,
        ropes,
        met: 0,
        dmg,
        high,
        even,
        kept,
    });
    f.balls[o].slow = 0.0;
    f.balls[o].boost = 0.0;
    take(f, k, from);
    f.ev("fh_fly", k as i64, vec![fv(t), fv(t1)]);
}

/// The enemy's flight, this step.
fn flight(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut w) = f.brain.flugel[k].flight.take() else {
        return;
    };
    if gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        return;
    }
    let t = f.t;
    let u = clamp((t - w.t0) / (w.t1 - w.t0).max(1e-6), 0.0, 1.0);
    let go = if w.even { u } else { u * (2.0 - u) };
    let i = go * (w.way.len() - 1) as f64;
    let j = (i.floor() as usize).min(w.way.len() - 1);
    let p = lerp(w.way[j], w.way[(j + 1).min(w.way.len() - 1)], i - j as f64);
    take(f, k, p);
    let s = &mut f.brain.flugel[k];
    s.foe_z = w.high * dmath::sin(PI * u);
    s.spin += (1.0 - 0.7 * u) * 2.4 * f.rules.dt;
    while w.met < w.ropes.len() && i + 1e-6 >= w.ropes[w.met] as f64 {
        let at = w.way[w.ropes[w.met]];
        w.met += 1;
        slam(f, k, at, w.met as i64, w.dmg, w.kept);
    }
    if t + 1e-9 < w.t1 && f.winner.is_none() {
        f.brain.flugel[k].flight = Some(w);
        return;
    }
    let n = w.way.len();
    let last = geom::sub(w.way[n - 1], w.way[n - 3.min(n)]);
    f.ev("fh_land", k as i64, vec![fv(p[0]), fv(p[1])]);
    f.brain.flugel[k].foe_z = 0.0;
    if !w.kept {
        release(f, k, last, 0.15);
    }
}

/// The enemy meets a rope at `at`, in flight, for `dmg`: the move's own slam (the engine's comes once in a dozen beats).
fn slam(f: &mut Fight, k: usize, at: V2, leg: i64, dmg: f64, soft: bool) {
    let o = 1 - k;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    let hit = if soft {
        soft_blow(f, k, at, dmg, "rope_slam")
    } else {
        f.damage(k, o, dmg * TUNE, "rope_slam", at, 0)
    };
    if hit {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    f.ev("fh_slam", k as i64, vec![fv(at[0]), fv(at[1]), iv(leg)]);
}

/// Something broke off whatever it was at.
fn off(f: &mut Fight, k: usize) {
    let s = &mut f.brain.flugel[k];
    s.mode = Mode::Idle;
    set_down(f, k);
    f.ev("fh_off", k as i64, Vec::<Value>::new());
}

/// Whatever it is doing apart from its specials ends here: whoever is in flight is let go.
fn cut(f: &mut Fight, k: usize) {
    f.brain.flugel[k].flight = None;
    let p = f.balls[1 - k].p;
    release(f, k, geom::scale(p, -1.0), 0.0);
    if !matches!(f.brain.flugel[k].mode, Mode::Idle) {
        off(f, k);
    }
}

/// Reads when the enemy last began a special.
fn read(f: &mut Fight, k: usize) {
    let from = f.brain.flugel[k].seen.min(f.events.len());
    let theirs = f.events[from..]
        .iter()
        .rev()
        .find(|e| e.kind == "ability" && e.who() == Some(1 - k))
        .map(|e| e.t);
    f.brain.flugel[k].seen = f.events.len();
    if let Some(t) = theirs {
        f.brain.flugel[k].t_theirs = t;
    }
}

/// What it does this step apart from its specials.
fn act(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    match f.brain.flugel[k].mode {
        Mode::Idle => {
            f.brain.flugel[k].wings = 0.0;
            begin(f, k);
        }
        Mode::Bar(c) => {
            f.brain.flugel[k].wings = if c.loaded { 1.0 } else { 0.0 };
            bar(f, k, c);
        }
        Mode::Shut { t1, u, far, hug, force } => shut(f, k, t1, u, far, hug, force),
        Mode::Thrown { from, to, t0, t1, dark } => {
            if lost(f, k) {
                off(f, k);
                return;
            }
            let u = clamp((t - t0) / (t1 - t0), 0.0, 1.0);
            carry_me(f, k, lerp(from, to, settle(u)));
            let s = &mut f.brain.flugel[k];
            s.wings = 0.8 * (1.0 - u);
            s.me_z = 0.3 * dmath::sin(PI * u);
            if t + 1e-9 >= t1 {
                let mood = f.rng.uniform(-1.0, 1.0);
                let s = &mut f.brain.flugel[k];
                s.mood = mood;
                s.mode = Mode::Idle;
                set_down(f, k);
                if let Some(t_clap) = dark {
                    let t_end = t_clap + (BEATS - CLAP - 0.15) * beat;
                    f.brain.flugel[k].mode = Mode::Dark {
                        t_clap,
                        t1: t_end,
                        clapped: false,
                    };
                    f.ev("fh_dark", k as i64, vec![fv(t_clap), fv(t_end)]);
                }
            }
        }
        Mode::Post { .. } => post(f, k),
        Mode::Dark { t_clap, t1, clapped } => dark(f, k, t_clap, t1, clapped),
    }
}

/// What it is doing, as the picture reads it: 0 nothing, 1 the CLICK, 2 it loads, 3 it flies at the lamp, 4 round it, 5 it hangs there in the
/// dark, 6 shut round the glass, 7 thrown back, 8 at the post, 9 flat on the floor, 10 LOOSE THREAD, 11 GLOW UP, 12 BIG LAMP.
fn doing(s: &State) -> i64 {
    if s.thread.is_some() {
        10
    } else if s.glow.is_some() {
        11
    } else if s.moon.is_some() {
        12
    } else {
        match s.mode {
            Mode::Idle => 0,
            Mode::Bar(c) if !c.loaded => 1,
            Mode::Bar(c) => match (c.way, c.from) {
                (_, None) if !c.died => 2,
                (Way::Orbit, _) if !c.locked => 4,
                (Way::Loose, _) if c.died && !c.back_on => 5,
                _ => 3,
            },
            Mode::Shut { .. } => 6,
            Mode::Thrown { .. } => 7,
            Mode::Post { .. } => 8,
            Mode::Dark { .. } => 9,
        }
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.flugel[k].t_pose {
        return;
    }
    let s = &mut f.brain.flugel[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let does = if s.foe.is_some() { s.does } else { 0 };
    let data = vec![
        iv(doing(s)),
        fv(s.wings),
        fv(s.me_z),
        fv(s.foe_z),
        iv(does),
        fv(s.spin),
        bv(s.gone),
    ];
    f.ev("fh_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, _dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL * moon::guard(f, k);
    read(f, k);
    if f.winner.is_none() {
        thread::step(f, k);
        glow::step(f, k);
        moon::step(f, k);
        flight(f, k);
        if !special(&f.brain.flugel[k]) {
            act(f, k);
        }
    } else if f.brain.flugel[k].foe.is_some() || f.brain.flugel[k].me.is_some() {
        // it is over: everybody on their own feet
        f.brain.flugel[k].flight = None;
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        set_down(f, k);
    }
    pose(f, k);
}

/// How it moves (`None`: the fighter is not one in this form).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.flugel[k];
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    Some(match s.mode {
        _ if special(s) => still,
        Mode::Bar(c) if c.loaded => {
            let to = geom::sub(spot(f, k, c.side), v.me);
            let d = geom::norm(to);
            if d < 0.12 {
                still
            } else {
                Want {
                    dir: unit(to),
                    pace: clamp(d / (v.v * 0.13), 0.1, 2.1),
                    turn: 1080.0,
                    accel: 16.0,
                    ropes: true,
                }
            }
        }
        Mode::Bar(_) | Mode::Shut { .. } | Mode::Thrown { .. } | Mode::Post { .. } => still,
        Mode::Dark { clapped, .. } if !clapped => blocks::approach(v, 1.25, 1.5),
        Mode::Dark { .. } => still,
        Mode::Idle => {
            // figures of eight, never in a hurry
            let w = blocks::keep(v, 2.3 + 0.35 * s.mood, 0.6);
            Want {
                pace: w.pace.min(0.8),
                ..w
            }
        }
    })
}

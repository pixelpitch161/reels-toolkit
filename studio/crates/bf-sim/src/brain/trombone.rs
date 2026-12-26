//! TROMBONE's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-trombone-rework-design.md`): **THE
//! ARTIST**. It paints its masterpiece on the ring floor, and its enemy is the brush. A TROMBONE fights this way in a
//! rework fight whose `forms` gives it form 2; form 1 (its starter, the thrusting slide) and every fight without
//! `rework` keep the roster's weapon and abilities untouched. A form is frozen once it is merged: a later rework of the
//! Trombone is a form 3 beside this file.
//!
//! It carries one tool, a giant paintbrush whose handle is the slide: bristles at one end, the slide's U-bend at the
//! other, and either end slides out to whoever is far and in to whoever is near.
//!
//! - **The gesture** ([`Gesture`]), its standard attack, four beats: it walks beside its enemy and turns the wrong way (0), comes round
//!   with the bristles, SPLAT (1), looks at that and does nothing at all (2), and turns on, so that the hard end comes round:
//!   BONK (3). The enemy flies, and its flight is the next stroke of the painting ([`Flight`]). Every third BONK is the
//!   **full brush**: rope to rope to rope, a beat a leg.
//! - Bristles that find nobody paint the floor all the same: a wet arc ([`Wet`]), sticky for whoever stands in it.
//! - Hit it hard while it strolls and the brush comes round and clips you ([`clip`]).
//! - **SAD TROMBONE** ([`face`]), **LOOK DOWN** ([`hole`]) and, low, **JUST PAINT** ([`train`]). They go one at a time, and the
//!   low one cuts whatever it was doing.
//!
//! Whoever it carries (the enemy on its brush, in flight or in the hole; itself, on its way to the middle or in the tunnel)
//! is put where it belongs after every step of the engine ([`hold`]).
//!
//! Events: `tb_pose` (30 a second: what it is doing ([`doing`]), where the bristles point, how far out they are, how far out
//! the U-bend is, which paint is on them, how loaded they are (0 to 1), what the enemy is doing (0 its own thing, 1 dripping,
//! 2 flying, 3 on the brush, 4 over the hole, 5 falling, 6 dropping in, 7 flat on the canvas, 8 on the train's nose, 9 rolling away from
//! the canvas), its height, the Trombone's own height, 1 if the Trombone is not to be seen); `tb_wind` (when it begins, which way round, from
//! which angle to which the bristles will come, how far out, when they land, the paint, which gesture of the fight);
//! `tb_splat` (x, y, the way round, the paint); `tb_wet` (its number, middle x, y, radius, from angle, to angle, the paint,
//! until when it is sticky); `tb_look` (x, y, 1 if it thinks twice about it); `tb_bonk` (x, y, way x, y, 1 if it is the full brush, the
//! paint); `tb_stroke` (its number, the paint, how wide, when it began, when it will end); `tb_dry` (its number, where it
//! ended x, y, how long it is); `tb_slam` (x, y, which leg, 1 if it is the full brush); `tb_verdict` (0 good, 1 not enough of the
//! paint, 2 a great one, x, y, the paint); `tb_clip` (x, y, 1 if it hit); `tb_off` (the gesture was broken off). The specials'
//! events are in their files. Hits: `splat`, `bonk`, `rope_slam`, `clip`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod face;
pub mod hole;
#[cfg(test)]
mod tests;
pub mod train;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "TROMBONE";
pub const FORM: i64 = 2;

/// How far from its middle the bristles are when nothing is going on, how far in they go, and how far out the slide lets
/// them; what a landed pair of blows adds to that, and at most.
pub const REACH: f64 = 1.4;
const REACH_IN: f64 = 1.12;
const REACH_OUT: f64 = 2.3;
const GROW: f64 = 0.05;
const GROWN: f64 = 0.35;
/// The same for the U-bend at the other end.
pub const BUTT: f64 = 1.25;
const BUTT_IN: f64 = 1.05;
const BUTT_OUT: f64 = 2.65;
/// The first gesture of a fight finds its enemy across half the ring.
const FIRST_OUT: f64 = 3.3;
/// How much further than its own radius a ball is touched by the bristles (their half width) and by the U-bend.
const BRISTLES: f64 = 0.42;
const BEND: f64 = 0.14;
/// Seconds the bristles take to come round, and the hard end.
const SWING: f64 = 0.27;
const TURN: f64 = 0.2;
/// Beats of a gesture: the SPLAT, the look, the BONK.
pub const SPLAT: f64 = 1.0;
pub const LOOK: f64 = 2.0;
pub const BONK: f64 = 3.0;
/// Beats an enemy drips, and what is left of its speed.
const STICK: f64 = 2.0;
const STICKY: f64 = 0.3;
/// Beats a flight takes, how long a stroke it paints (a fight's first, and what is added to it as the fight goes on), and how
/// much it bends.
const FLY: f64 = 1.5;
const STROKE: f64 = 3.0;
const STROKE_MORE: f64 = 1.2;
const BEND_MOST: f64 = 0.6;
/// How wide a stroke is, and the full brush's.
pub const WIDE: f64 = 0.36;
pub const FULL_WIDE: f64 = 0.56;
/// Which BONK is the full brush: every third.
const FULL: i64 = 3;
/// A stroke shorter than this is not enough: once more in the same paint.
const ENOUGH: f64 = 3.3;
/// Beats a wet arc is sticky, and how much of its speed an enemy keeps in it.
const WET: f64 = 4.0;
const WET_SLOW: f64 = 0.6;
/// The share of a knock it takes in the middle of a gesture (it is concentrating).
const ROOTED: f64 = 0.3;
/// A hit on it this hard (points of 100) turns the brush, at most once in so many beats.
const CLIP_AT: f64 = 2.4;
const CLIP_GAP: f64 = 9.0;
const CLIP_S: f64 = 0.16;
/// Beats of strolling after a gesture (its own dice add a little).
const REST: f64 = 0.4;
/// Gestures between two of its earned specials, so that the brush stays what it is known for.
const BETWEEN: i64 = 2;
/// Beats the low special leaves the enemy for a special of its own.
const THEIRS: f64 = 7.0;
/// The smallest ring its specials fit in (SOPRILLO SAX's SMALL WORLD shrinks it).
pub const ROOM: f64 = 2.95;
/// An enemy that was let go in the middle of a move of its own catches up with that move no faster than this (ring units
/// a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// An enemy that was further away than this (ring units) a step ago has leapt; seconds in which the brush still finds it.
const LEAP: f64 = 0.5;
const LEAP_S: f64 = 0.06;
/// Seconds of daze given each step while something of its own carries the enemy whole.
const DAZE: f64 = 0.05;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it
/// counts [`FRAIL`] times.
pub(crate) const TUNE: f64 = 1.85;
pub(crate) const FRAIL: f64 = 1.42;
const DMG_SPLAT: f64 = 2.4;
const DMG_BONK: f64 = 4.4;
const DMG_SLAM: f64 = 1.8;
const DMG_FULL: f64 = 2.8;
const DMG_CLIP: f64 = 1.4;
/// How much harder or softer a hit can come out ([`sway`]), and all of a fight's: an artist has good days and bad days.
const SWAY: f64 = 0.4;
const DAY: f64 = 0.15;

/// The attack, from the wrong turn to the BONK.
#[derive(Clone, Copy, Debug)]
struct Gesture {
    t0: f64,
    /// Which way round it turns (+1 is counter-clockwise on the ring frame), and by how much it winds up.
    side: f64,
    /// Where the bristles were when it began, where they wait, where they landed, and where they came to rest.
    th0: f64,
    wound: f64,
    aim: f64,
    rest: f64,
    /// How far out they landed; how far out the hard end goes.
    out: f64,
    butt: f64,
    /// Whether it has been announced, whether they have landed and hit, whether it has looked, and struck.
    told: bool,
    landed: bool,
    hit: bool,
    looked: bool,
    struck: bool,
    /// Whether it thinks twice about the splat this time.
    ponders: bool,
}

/// What it is doing apart from its specials.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    #[default]
    Stroll,
    Gesture(Gesture),
    /// It holds its pose after the BONK until then.
    Pose {
        t1: f64,
    },
    /// The brush comes round at whoever hit it, from where, which way, landing when.
    Clip {
        th0: f64,
        side: f64,
        t1: f64,
        done: bool,
    },
}

/// The enemy flies, and paints: a leg of the way.
#[derive(Clone, Debug)]
pub(super) struct Flight {
    /// The stroke's number, and its paint.
    id: i64,
    paint: i64,
    /// The way, a point every step of it, with when it is there.
    way: Vec<V2>,
    t0: f64,
    t1: f64,
    /// The points of the way (their numbers) at which it meets a rope, and how many of them it has met.
    ropes: Vec<usize>,
    met: usize,
    full: bool,
    /// What it takes at a rope.
    dmg: f64,
    /// Whether it eases out, or is as fast at its end as at its start.
    even: bool,
}

/// A wet arc the bristles left where nobody was.
#[derive(Clone, Copy, Debug)]
struct Wet {
    c: V2,
    r: f64,
    a0: f64,
    a1: f64,
    until: f64,
}

/// Whoever it carries: where, and whether something of the enemy's own moves its ball, so that its weapon has to wait too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a TROMBONE in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    mode: Mode,
    /// Where the bristles point, how far out they are, and the hard end.
    th: f64,
    len: f64,
    butt: f64,
    /// Which paint is on them: 0, 1 or 2, and 3 for the face's blue, 4 for black.
    paint: i64,
    /// It asked for more of it.
    more: bool,
    /// The paint a special dips it in.
    dip: Option<i64>,
    /// Gestures begun, BONKs landed, strokes painted, both blows of a gesture landed; how many gestures the next earned
    /// special waits for.
    n: i64,
    bonks: i64,
    strokes: i64,
    pairs: i64,
    owed: i64,
    t_free: f64,
    t_clip: f64,
    /// How hard its blows are in this fight ([`DAY`]).
    day: f64,
    /// How it strolls until its next gesture, from -1 to 1, and which way round it leans: its own dice.
    mood: f64,
    lean: f64,
    /// The enemy's flight.
    flight: Option<Flight>,
    wet: Vec<Wet>,
    wets: i64,
    /// A gesture was broken off after its SPLAT: the BONK is still to come, on the first beat it can.
    again: bool,
    /// Until when the enemy drips.
    t_drip: f64,
    /// What it carries: the enemy, itself.
    foe: Option<Pin>,
    me: Option<Pin>,
    /// Where the enemy it let go was a step ago, and until when that matters ([`LEASH`]).
    leash: Option<(V2, f64)>,
    /// Where the enemy was a step ago, and when it last leapt ([`LEAP`]).
    foe_was: V2,
    t_leapt: f64,
    /// When the enemy's last special began.
    t_theirs: f64,
    /// The heights the picture draws them at, in ring units; whether it is not to be seen.
    foe_z: f64,
    me_z: f64,
    gone: bool,
    /// What the enemy is doing for the picture, while a special has it.
    does: i64,
    t_pose: f64,
    seen: usize,
    /// Its specials, one at a time, and how many of each there have been.
    face: Option<face::Face>,
    hole: Option<hole::Hole>,
    train: Option<train::Train>,
    faces: i64,
    holes: i64,
    /// Which of its two earned specials came last.
    earned: Option<Special>,
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Face,
    Hole,
    Train,
}

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];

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

/// Whether fighter `k` is a TROMBONE in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Shockwave | AbilityKind::Haste | AbilityKind::Slam)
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

/// Whether fighter `o` can be taken hold of.
fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried
}

/// Whether the enemy has hold of fighter `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.trombone[k].me.is_none())
}

/// Whether nothing but the enemy's arms has hold of fighter `k`.
fn hugged(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.grabbed && !(b.held || b.pinned || b.smashed > 0.0 || b.carried || rewinding(f, k))
}

/// The enemy's arms let go of fighter `k`, or of whatever they reach for.
fn unhug(f: &mut Fight, k: usize) {
    if f.grapple.gr[1 - k].is_some() {
        grapple::release(f, 1 - k, "paint");
    }
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and waits with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let loose = footloose(f, o);
    if f.brain.trombone[k].foe.is_none() {
        unhug(f, k);
    }
    let b = &mut f.balls[o];
    let was = f.brain.trombone[k].foe;
    let whole = was.is_some_and(|q| q.whole || geom::norm(geom::sub(b.p, q.p)) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.trombone[k].foe = Some(Pin { p, whole });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.trombone[k];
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

/// Puts the Trombone itself at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    f.brain.trombone[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// The Trombone is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.trombone[k];
    s.gone = false;
    if s.me.take().is_none() {
        return;
    }
    s.me_z = 0.0;
    let v = f.rules.v;
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let b = &mut f.balls[k];
    b.carried = false;
    b.v = geom::scale(unit(to), v);
    b.boost = 0.0;
}

/// After every step's weapons: whoever a TROMBONE carries is where it carries it. An enemy that something of its own
/// moved meanwhile has a weapon that moves its feet, and that waits too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.trombone[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.trombone[k].foe.is_none() && !f.balls[1 - k].carried;
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.trombone[k].leash = on.then_some((to, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.trombone[k];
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
                f.brain.trombone[k].foe = Some(pin);
            }
        }
    }
}

/// The share of a knock fighter `k` takes: a TROMBONE in the middle of a gesture stands its ground, more or less.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) && matches!(f.brain.trombone[k].mode, Mode::Gesture(_)) {
        ROOTED
    } else {
        1.0
    }
}

/// Whether nothing can hit fighter `k` now: a TROMBONE that has walked into its own painting.
pub fn gone(f: &Fight, k: usize) -> bool {
    on(f, k) && f.brain.trombone[k].gone
}

/// Whether one of its specials is under way, or it has its enemy in hand: whoever wants to take hold of it waits.
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.trombone[k];
    on(f, k) && (special(s) || s.foe.is_some())
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.trombone[k].ready {
        return;
    }
    let seen = f.events.len();
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let (mood, lean) = (f.rng.uniform(-1.0, 1.0), f.rng.random());
    let day = 1.0 + f.rng.uniform(-DAY, DAY);
    let s = &mut f.brain.trombone[k];
    *s = State {
        ready: true,
        day,
        zero: s.zero,
        mood,
        lean: if lean < 0.5 { -1.0 } else { 1.0 },
        seen,
        t_pose: -1.0,
        t_clip: f64::NEG_INFINITY,
        t_leapt: f64::NEG_INFINITY,
        t_theirs: f64::NEG_INFINITY,
        foe_was: f.balls[1 - k].p,
        len: REACH,
        butt: BUTT,
        ..State::default()
    };
    s.th = angle(to) + 0.75 * PI * s.lean;
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.face.is_some() || s.hole.is_some() || s.train.is_some()
}

/// Whether it strolls: no gesture and no special under way, and nobody in flight.
fn idle(s: &State) -> bool {
    matches!(s.mode, Mode::Stroll) && !special(s) && s.flight.is_none()
}

/// The beat of its bar at the fight's time (0 to 3).
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    let zero = f.brain.trombone[k].zero?;
    let kb = ((f.t - zero) / f.rules.beat).round() as i64;
    Some(kb.rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.trombone[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp && !their_turn(f, k);
    let s = &f.brain.trombone[k];
    f.rules.a >= ROOM && (low || (s.n >= s.owed && b.ready.iter().flatten().any(|r| f.t + 0.5 * f.rules.beat >= *r)))
}

/// `fire`'s branch for it: SAD TROMBONE ([`face`]), LOOK DOWN ([`hole`]) and JUST PAINT ([`train`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::Shockwave => Special::Face,
        AbilityKind::Haste => Special::Hole,
        _ => Special::Train,
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.trombone[k].zero.get_or_insert(zero);
    if special(&f.brain.trombone[k]) || lost(f, k) || f.rules.a < ROOM {
        // (only the workbench fires a special without asking [`taken`])
        return true;
    }
    cut(f, k);
    let s = &mut f.brain.trombone[k];
    s.owed = s.n + BETWEEN;
    match sp {
        Special::Face => {
            s.earned = Some(sp);
            face::start(f, k);
        }
        Special::Hole => {
            s.earned = Some(sp);
            hole::start(f, k);
        }
        Special::Train => train::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, SAD TROMBONE first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r))
}

/// Whether its special `ab` cannot start now: it is busy, or it is not that special's beat of the bar, or the enemy
/// cannot be taken hold of, or the ring is too small for it.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let s = &f.brain.trombone[k];
    if special(s) || lost(f, k) || f.rules.a < ROOM || stunned(f, k) {
        return true;
    }
    let Some(b) = beat_of_bar(f, k) else { return true };
    match ab.kind {
        // the low one cuts whatever it is doing, and brings its own wall; it lets the enemy finish its number first
        AbilityKind::Slam => their_turn(f, k),
        AbilityKind::Shockwave => {
            !idle(s)
                || b != face::START
                || s.n < s.owed
                || !free(f, 1 - k)
                || (both_due(f, k) && s.earned == Some(Special::Face))
        }
        _ => {
            !idle(s)
                || b.rem_euclid(2) != 0
                || s.n < s.owed
                || !free(f, 1 - k)
                || (both_due(f, k) && s.earned != Some(Special::Face))
        }
    }
}

/// Whether the enemy's own special is still going on: a picture as long as JUST PAINT wants the ring to itself. (Nobody says
/// when a special is over, so it is given [`THEIRS`] beats; and nobody waits who is all but beaten.)
fn their_turn(f: &Fight, k: usize) -> bool {
    f.balls[k].hp > 0.45 * f.rules.low_hp && f.t < f.brain.trombone[k].t_theirs + THEIRS * f.rules.beat
}

/// Whether TROMBONE `k` has its enemy on the brush, in the air or in the hole, or has a train on the way: its enemy's own
/// specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.trombone[k];
    on(f, k) && (s.foe.is_some() || s.train.is_some_and(|c| c.comes(f)))
}

/// How hard a blow comes out: its own dice. Without them every fight of a pair ends much alike, and the app's Auto-balance
/// finds no handicap that makes some pairs even.
fn sway(f: &mut Fight, k: usize) -> f64 {
    f.brain.trombone[k].day * (1.0 + f.rng.uniform(-SWAY, SWAY))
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

/// How far out the slide lets the bristles, and the hard end.
fn most(s: &State) -> (f64, f64) {
    let grown = (GROW * s.pairs as f64).min(GROWN);
    let out = if s.n <= 1 { FIRST_OUT } else { REACH_OUT + grown };
    (out, BUTT_OUT + grown)
}

/// The fighter's beat: the bars count from the fight's first, and on any beat it may begin a gesture.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.trombone[k].zero.get_or_insert(zero);
    let s = &f.brain.trombone[k];
    if !idle(s)
        || t + 1e-6 < s.t_free
        || due(f, k)
        || f.winner.is_some()
        || (lost(f, k) && !hugged(f, k))
        || f.balls[k].boost > super::STAGGER
    {
        return;
    }
    // (the low special may come in the middle of it; it is not asked for here)
    let o = 1 - k;
    let me = f.balls[k].p;
    let foe = inside(
        geom::add(f.balls[o].p, super::lead(f, me, o, SPLAT * beat)),
        f.rules.a - radius(f, o),
    );
    let gap = geom::sub(foe, me);
    // it walks on meanwhile, a little faster if it has to
    let walk = 0.75 * f.rules.v * beat * SPLAT;
    let first = s.n == 0;
    if s.again && geom::norm(gap) - walk < BUTT_OUT && (!gripped(f, o) || hugged(f, k)) {
        // no thinking about it this time
        let t0 = on_beat(f, k) - LOOK * beat;
        let s = &mut f.brain.trombone[k];
        s.again = false;
        let side = -s.lean;
        s.mode = Mode::Gesture(Gesture {
            t0,
            side,
            th0: s.th,
            wound: s.th,
            aim: s.th - side * 1.05,
            rest: s.th,
            out: s.len,
            butt: BUTT,
            told: true,
            landed: true,
            hit: true,
            looked: true,
            struck: false,
            ponders: false,
        });
        return;
    }
    let far = if first { FIRST_OUT } else { REACH_OUT + 0.3 };
    if geom::norm(gap) - walk > far || (gripped(f, o) && !hugged(f, k)) {
        return;
    }
    let (w, h) = (f.rng.uniform(1.95, 2.75), f.rng.random());
    let to = angle(gap);
    let s = &mut f.brain.trombone[k];
    // whichever way round is the wrong one: the bristles go on away from the enemy
    let off = geom::wrap(s.th - to);
    let side = if off.abs() < 2.6 { -off.signum() } else { -s.lean };
    let side = if side == 0.0 { 1.0 } else { side };
    s.n += 1;
    let n = s.n;
    s.lean = -s.lean;
    let g = Gesture {
        t0: on_beat(f, k),
        side,
        th0: f.brain.trombone[k].th,
        wound: to - side * w,
        aim: to,
        rest: to,
        out: REACH,
        butt: BUTT,
        told: false,
        landed: false,
        hit: false,
        looked: false,
        struck: false,
        // the first shows everything; after that it shows one thing at a time
        ponders: n == 1 || (n % 2 == 0) != (h < 0.15),
    };
    let s = &mut f.brain.trombone[k];
    s.mode = Mode::Gesture(g);
    s.again = false;
    let paint = s.paint;
    let len = clamp(geom::norm(gap), REACH_IN, most(s).0);
    f.ev(
        "tb_wind",
        k as i64,
        vec![
            fv(g.t0),
            fv(side),
            fv(g.wound),
            fv(to),
            fv(len),
            fv(g.t0 + SPLAT * beat),
            iv(paint),
            iv(n),
        ],
    );
}

/// The angle at which something `half` wide at the distance `d` from the Trombone touches a ball of radius `r` that far
/// away: short of the ball's own.
fn short(d: f64, r: f64, half: f64) -> f64 {
    2.0 * dmath::asin(clamp((r + half) / (2.0 * d.max(0.6)), 0.0, 0.95))
}

/// What the gesture does this step.
fn gesture(f: &mut Fight, k: usize, mut g: Gesture) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (t1, t2, t3) = (g.t0 + SPLAT * beat, g.t0 + LOOK * beat, g.t0 + BONK * beat);
    // (arms round it do not stop it: the BONK is what makes them let go)
    if lost(f, k) && !hugged(f, k) {
        f.brain.trombone[k].again = g.landed;
        broken(f, k);
        return;
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let ro = radius(f, o);
    let (out_most, butt_most) = most(&f.brain.trombone[k]);
    if !g.landed {
        // the bristles wait behind, and creep; then they come
        let left = t1 - t;
        let lead = if left > 0.06 {
            super::lead(f, me, o, left)
        } else {
            [0.0; 2]
        };
        let there = inside(geom::add(foe, lead), f.rules.a - ro);
        let gap = geom::sub(there, me);
        let d = geom::norm(gap);
        let reach = clamp(d, REACH_IN, out_most);
        if left > 0.05 {
            g.aim = angle(gap) - g.side * short(d, ro, BRISTLES);
            g.out = reach;
        }
        let u = clamp((t - g.t0) / (0.62 * beat), 0.0, 1.0);
        // (the way back to where they wait, the long way if that is the wrong way)
        let back = geom::wrap(g.wound - g.th0);
        let waits = g.th0 + back * smooth(u) - g.side * 0.12 * u;
        let s = &mut f.brain.trombone[k];
        if left > SWING {
            s.th = waits;
            s.len = mix(REACH, REACH_IN, smooth(u));
        } else {
            let v = 1.0 - clamp(left / SWING, 0.0, 1.0);
            // it starts slowly and arrives at full speed
            let v = v * v;
            let from = g.wound - g.side * 0.12;
            let sweep = (g.side * (g.aim - from)).rem_euclid(TAU);
            s.th = from + g.side * sweep * v;
            s.len = mix(REACH_IN, g.out, v);
        }
        s.butt = mix(s.butt, BUTT, 0.2);
        if left <= SWING && !g.told {
            g.told = true;
            tells::publish(f, k, Shape::Circle { c: there, r: 0.55 }, t1);
        }
        if t + 1e-9 >= t1 {
            g.landed = true;
            if t - f.brain.trombone[k].t_leapt < LEAP_S && geom::norm(geom::sub(foe, me)) < g.out + ro + BRISTLES {
                // it leaps on the beat, and right into the paint
                let gap = geom::sub(foe, me);
                g.aim = angle(gap) - g.side * short(geom::norm(gap), ro, BRISTLES);
                f.brain.trombone[k].th = g.aim;
            }
            splat(f, k, &mut g, d);
        }
    } else if !g.struck {
        let s = &mut f.brain.trombone[k];
        if t + TURN < t3 {
            // on past it, and to rest
            let u = settle((t - t1) / (0.6 * beat));
            s.th = g.aim + g.side * 1.05 * u;
            s.len = mix(g.out, REACH + 0.12, smooth((t - t1) / (0.8 * beat)));
            g.rest = s.th;
        } else {
            // the hard end comes round
            let gap = geom::sub(foe, me);
            let d = geom::norm(gap);
            if t3 - t > 0.04 {
                g.butt = clamp(d, BUTT_IN, butt_most);
                g.aim = angle(gap) - g.side * short(d, ro, BEND) + PI;
            }
            let u = 1.0 - clamp((t3 - t) / TURN, 0.0, 1.0);
            let sweep = (g.side * (g.aim - g.rest)).rem_euclid(TAU);
            // (if it is all but there already it goes a little back)
            let sweep = if sweep > 1.7 * PI { sweep - TAU } else { sweep };
            s.th = g.rest + g.side * sweep * u * u;
            s.butt = mix(BUTT, g.butt, u * u);
            s.len = mix(REACH + 0.12, REACH, u);
        }
        if t + 1e-9 >= t2 && !g.looked {
            g.looked = true;
            let twice = g.ponders;
            f.ev("tb_look", k as i64, vec![fv(me[0]), fv(me[1]), bv(twice)]);
        }
        if t + 1e-9 >= t3 {
            g.struck = true;
            bonk(f, k, &mut g);
        }
    }
    if g.struck {
        let s = &mut f.brain.trombone[k];
        s.mode = Mode::Pose { t1: t3 + 1.0 * beat };
        return;
    }
    f.brain.trombone[k].mode = Mode::Gesture(g);
}

/// The bristles land: on the enemy, or on the floor. `d` is how far away it is.
fn splat(f: &mut Fight, k: usize, g: &mut Gesture, d: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let ro = radius(f, o);
    let paint = f.brain.trombone[k].paint;
    let off = geom::wrap(angle(geom::sub(foe, me)) - g.side * short(d, ro, BRISTLES) - g.aim);
    let far = geom::norm(geom::sub(foe, me));
    let touched = far <= g.out + ro + BRISTLES && off.abs() * far < 0.75;
    let dmg = DMG_SPLAT * sway(f, k) * TUNE;
    g.hit = touched && f.damage(k, o, dmg, "splat", foe, 0);
    if g.hit {
        // it is spun almost on the spot, dripping, and its feet stick
        if !f.balls[o].carried {
            let way = geom::scale(perp(unit(geom::sub(foe, me))), g.side);
            f.knock(o, way, 0.35);
            let b = &mut f.balls[o];
            b.slow = b.slow.max(STICK * beat);
            b.slow_mult = STICKY;
        }
        f.brain.trombone[k].t_drip = t + STICK * beat;
        f.ev(
            "tb_splat",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), fv(g.side), iv(paint)],
        );
        return;
    }
    // the floor has it: from a little before to a little behind where the enemy would have been
    let (a0, a1) = (g.aim - g.side * 1.0, g.aim + g.side * 0.95);
    let until = t + WET * beat;
    let s = &mut f.brain.trombone[k];
    s.wets += 1;
    let id = s.wets;
    s.wet.push(Wet {
        c: me,
        r: g.out,
        a0,
        a1,
        until,
    });
    f.ev(
        "tb_wet",
        k as i64,
        vec![
            iv(id),
            fv(me[0]),
            fv(me[1]),
            fv(g.out),
            fv(a0),
            fv(a1),
            iv(paint),
            fv(until),
        ],
    );
}

/// The hard end lands, or goes by.
fn bonk(f: &mut Fight, k: usize, g: &mut Gesture) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let gap = geom::sub(foe, me);
    let far = geom::norm(gap);
    let touched = far <= g.butt + radius(f, o) + BEND + 0.12;
    let dmg = DMG_BONK * sway(f, k) * TUNE;
    if !(touched && f.damage(k, o, dmg, "bonk", foe, 0)) {
        let s = &mut f.brain.trombone[k];
        s.t_free = t + REST * beat;
        f.ev("tb_off", k as i64, Vec::<Value>::new());
        return;
    }
    let s = &mut f.brain.trombone[k];
    s.bonks += 1;
    if g.hit {
        s.pairs += 1;
    }
    let full = s.bonks % FULL == 0;
    let paint = s.paint;
    unhug(f, k);
    // away from it, and a little on round
    let lim = f.rules.a - radius(f, o);
    let tilt = f.rng.uniform(-0.35, 0.35) + 0.3 * g.side;
    let base = angle(gap) + tilt;
    // of the ways near that one, one with room for a stroke
    let mut way = base;
    let mut best = f64::MIN;
    for i in -3..=3_i32 {
        let a = base + 0.22 * f64::from(i);
        let room = to_rope(foe, dirv(a), lim).min(4.0) - 0.35 * f64::from(i.abs());
        if room > best + 1e-9 {
            best = room;
            way = a;
        }
    }
    let u = dirv(way);
    f.ev(
        "tb_bonk",
        k as i64,
        vec![fv(foe[0]), fv(foe[1]), fv(u[0]), fv(u[1]), bv(full), iv(paint)],
    );
    if !free(f, o) {
        f.knock(o, u, 1.4);
        next_paint(&mut f.brain.trombone[k], full);
        f.brain.trombone[k].t_free = t + (1.0 + REST) * beat;
        return;
    }
    if full {
        fly_full(f, k, foe, u, paint);
    } else {
        let more = (0.15 * f.brain.trombone[k].bonks as f64).min(1.0) * STROKE_MORE;
        let l = STROKE + more + f.rng.uniform(-0.4, 0.4);
        let bend = f.rng.uniform(-BEND_MOST, BEND_MOST);
        let (pts, ropes) = curve(foe, way, l, bend, lim);
        fly(f, k, pts, ropes, FLY, paint, WIDE, false, DMG_SLAM, false);
    }
}

/// A way `l` long from `p` in the direction `a`, bending by `bend` on the whole, off the ropes like a ball: a point every
/// twentieth of a unit, and the points at which it meets a rope.
fn curve(p: V2, a: f64, l: f64, bend: f64, lim: f64) -> (Vec<V2>, Vec<usize>) {
    const D: f64 = 0.05;
    let n = (l / D).ceil().max(2.0) as usize;
    let (mut q, mut v, mut b) = (inside(p, lim), dirv(a), bend / n as f64);
    let mut pts = vec![q];
    let mut ropes = Vec::new();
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

/// The enemy is off along `way`, for `beats` beats, and paints.
#[allow(clippy::too_many_arguments)]
fn fly(
    f: &mut Fight,
    k: usize,
    way: Vec<V2>,
    ropes: Vec<usize>,
    beats: f64,
    paint: i64,
    wide: f64,
    full: bool,
    dmg: f64,
    even: bool,
) {
    let (t, beat) = (f.t, f.rules.beat);
    let from = way[0];
    let s = &mut f.brain.trombone[k];
    s.strokes += 1;
    let id = s.strokes;
    s.t_drip = 0.0;
    let t1 = t + beats * beat;
    s.flight = Some(Flight {
        id,
        paint,
        way,
        t0: t,
        t1,
        ropes,
        met: 0,
        full,
        dmg,
        even,
    });
    s.t_free = t1 + (REST + 0.3 * s.mood) * beat;
    let o = 1 - k;
    f.balls[o].slow = 0.0;
    f.balls[o].boost = 0.0;
    take(f, k, from);
    f.brain.trombone[k].does = 2;
    f.ev("tb_stroke", k as i64, vec![iv(id), iv(paint), fv(wide), fv(t), fv(t1)]);
}

/// The full brush: from the enemy to a rope, to another, to a third, a beat each.
fn fly_full(f: &mut Fight, k: usize, from: V2, u: V2, paint: i64) {
    const N: usize = 40;
    let lim = f.rules.a - radius(f, 1 - k);
    let mut pts = vec![inside(from, lim)];
    let mut ropes = Vec::new();
    let mut at = pts[0];
    let mut v = u;
    for leg in 0..3 {
        let mut to = geom::add(at, geom::scale(v, to_rope(at, v, lim)));
        if leg > 0 || geom::norm(geom::sub(to, at)) < 1.6 {
            // across the ring: the longest of a few throws that the rope allows
            let mut best = f64::MIN;
            for _ in 0..5 {
                let a = angle(geom::scale(at, -1.0)) + f.rng.uniform(-0.75, 0.75);
                let w = dirv(a);
                let there = geom::add(at, geom::scale(w, to_rope(at, w, lim)));
                let l = geom::norm(geom::sub(there, at));
                // (never the way it came)
                let same = geom::dot(w, geom::scale(v, -1.0)).max(0.0);
                let worth = l.min(5.0) - 1.5 * same * same;
                if worth > best {
                    best = worth;
                    to = there;
                }
            }
        }
        for i in 1..=N {
            pts.push(lerp(at, to, i as f64 / N as f64));
        }
        ropes.push(pts.len() - 1);
        v = unit(geom::sub(to, at));
        at = to;
    }
    fly(f, k, pts, ropes, 3.0, paint, FULL_WIDE, true, DMG_FULL, true);
}

/// The enemy's flight, this step.
fn flight(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut w) = f.brain.trombone[k].flight.take() else {
        return;
    };
    if gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        dry(f, k, &w, p);
        return;
    }
    let t = f.t;
    let u = clamp((t - w.t0) / (w.t1 - w.t0).max(1e-6), 0.0, 1.0);
    let go = if w.even { u } else { u * (2.1 - 1.1 * u) };
    let i = go * (w.way.len() - 1) as f64;
    let j = (i.floor() as usize).min(w.way.len() - 1);
    let p = lerp(w.way[j], w.way[(j + 1).min(w.way.len() - 1)], i - j as f64);
    take(f, k, p);
    f.brain.trombone[k].foe_z = if w.full { 0.0 } else { 0.35 * dmath::sin(PI * u) };
    while w.met < w.ropes.len() && i + 1e-6 >= w.ropes[w.met] as f64 {
        let at = w.way[w.ropes[w.met]];
        w.met += 1;
        slam(f, k, at, w.met as i64, w.full, w.dmg);
    }
    if t + 1e-9 < w.t1 && f.winner.is_none() {
        f.brain.trombone[k].flight = Some(w);
        return;
    }
    let n = w.way.len();
    let last = geom::sub(w.way[n - 1], w.way[n - 3.min(n)]);
    let last = if w.full { geom::scale(p, -1.0) } else { last };
    release(f, k, last, if w.full { 0.5 } else { 0.25 });
    dry(f, k, &w, p);
}

/// The stroke is done, at `p`: what it thinks of that.
fn dry(f: &mut Fight, k: usize, w: &Flight, p: V2) {
    let u = clamp((f.t - w.t0) / (w.t1 - w.t0).max(1e-6), 0.0, 1.0);
    let far = (w.way.len() - 1) as f64 * u;
    let long = w
        .way
        .windows(2)
        .take(far as usize)
        .map(|q| geom::norm(geom::sub(q[1], q[0])))
        .sum::<f64>();
    f.ev("tb_dry", k as i64, vec![iv(w.id), fv(p[0]), fv(p[1]), fv(long)]);
    if w.paint > 2 {
        // (thrown off the face: that was no stroke)
        return;
    }
    let s = &mut f.brain.trombone[k];
    let judges = matches!(s.n, 1) || !quiet(s.n);
    // more of it is really more of it: the same paint once again, and then it is enough
    s.more = judges && !w.full && long < ENOUGH && !s.more;
    let verdict = if w.full { 2 } else { i64::from(s.more) };
    if !s.more {
        next_paint(s, w.full);
    }
    if judges || w.full {
        let me = f.balls[k].p;
        f.ev(
            "tb_verdict",
            k as i64,
            vec![iv(verdict), fv(me[0]), fv(me[1]), iv(w.paint)],
        );
    }
}

/// The next paint; after a full brush it skips one, so that not every full brush is the same colour.
fn next_paint(s: &mut State, full: bool) {
    s.paint = (s.paint + if full { 2 } else { 1 }).rem_euclid(3);
}

/// Whether gesture `n` keeps its verdict to itself (it has thought twice already).
fn quiet(n: i64) -> bool {
    n % 2 == 0
}

/// The enemy meets a rope at `at`, in flight, for `dmg`: the move's own slam (the engine's comes once in a dozen beats).
fn slam(f: &mut Fight, k: usize, at: V2, leg: i64, full: bool, dmg: f64) {
    let o = 1 - k;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    let dmg = dmg * sway(f, k) * TUNE;
    if f.damage(k, o, dmg, "rope_slam", at, 0) {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    f.ev("tb_slam", k as i64, vec![fv(at[0]), fv(at[1]), iv(leg), bv(full)]);
}

/// Something broke the gesture off.
fn broken(f: &mut Fight, k: usize) {
    let t = f.t;
    let s = &mut f.brain.trombone[k];
    s.mode = Mode::Stroll;
    s.t_free = t + REST * f.rules.beat;
    f.ev("tb_off", k as i64, Vec::<Value>::new());
}

/// Whatever it is doing apart from its specials ends here: whoever is in flight is let go.
fn cut(f: &mut Fight, k: usize) {
    if let Some(w) = f.brain.trombone[k].flight.take() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        dry(f, k, &w, p);
    }
    let s = &mut f.brain.trombone[k];
    if matches!(s.mode, Mode::Gesture(_)) {
        s.mode = Mode::Stroll;
        f.ev("tb_off", k as i64, Vec::<Value>::new());
    }
    f.brain.trombone[k].mode = Mode::Stroll;
}

/// The hardest blow the Trombone took since it last looked, and whether the enemy has begun a special (before the fight's handicaps and its own frailty).
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.trombone[k].seen.min(f.events.len());
    let most = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .fold(0.0, f64::max);
    let theirs = f.events[from..]
        .iter()
        .rev()
        .find(|e| e.kind == "ability" && e.who() == Some(1 - k))
        .map(|e| e.t);
    f.brain.trombone[k].seen = f.events.len();
    if let Some(t) = theirs {
        f.brain.trombone[k].t_theirs = t;
    }
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * FRAIL;
    if scale > 1e-9 { most / scale } else { most }
}

/// A hard blow on a strolling Trombone turns it, and the brush comes round to whoever struck it.
fn clip(f: &mut Fight, k: usize, hurt: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let s = &f.brain.trombone[k];
    if hurt < CLIP_AT || !idle(s) || t - s.t_clip < CLIP_GAP * beat || lost(f, k) || gripped(f, o) {
        return;
    }
    let gap = geom::sub(f.balls[o].p, f.balls[k].p);
    if geom::norm(gap) > REACH_OUT + 0.6 {
        return;
    }
    let s = &mut f.brain.trombone[k];
    s.t_clip = t;
    let off = geom::wrap(angle(gap) - s.th);
    s.mode = Mode::Clip {
        th0: s.th,
        side: if off >= 0.0 { 1.0 } else { -1.0 },
        t1: t + CLIP_S,
        done: false,
    };
}

/// What it does this step apart from its specials.
fn act(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    match f.brain.trombone[k].mode {
        Mode::Stroll => {
            // its back to the enemy, the brush over its shoulder, swaying with its steps
            let to = geom::sub(f.balls[o].p, f.balls[k].p);
            let s = &mut f.brain.trombone[k];
            if geom::norm(to) > 0.2 {
                let want = angle(to) + s.lean * (2.45 + 0.18 * dmath::sin(PI * t / beat));
                let d = geom::wrap(want - s.th);
                s.th += clamp(d, -3.4 * dt, 3.4 * dt);
            }
            let k_ = 1.0 - dmath::exp(-9.0 * dt);
            s.len += (REACH - s.len) * k_;
            s.butt += (BUTT - s.butt) * k_;
        }
        Mode::Gesture(g) => gesture(f, k, g),
        Mode::Pose { t1 } => {
            // the brush runs out of its turn, and it watches the stroke
            let s = &mut f.brain.trombone[k];
            let left = clamp((t1 - t) / beat, 0.0, 1.0);
            s.th += -s.lean * 2.2 * left * left * left * dt * 2.0;
            let k_ = 1.0 - dmath::exp(-7.0 * dt);
            s.len += (REACH - s.len) * k_;
            s.butt += (BUTT - s.butt) * k_;
            if t + 1e-9 >= t1 {
                let mood = f.rng.uniform(-1.0, 1.0);
                let s = &mut f.brain.trombone[k];
                s.mood = mood;
                s.mode = Mode::Stroll;
            }
        }
        Mode::Clip { th0, side, t1, done } => {
            if lost(f, k) {
                broken(f, k);
                return;
            }
            let gap = geom::sub(f.balls[o].p, f.balls[k].p);
            let d = geom::norm(gap);
            let u = 1.0 - clamp((t1 - t) / CLIP_S, 0.0, 1.0);
            let aim = angle(gap) - side * short(d, radius(f, o), BRISTLES);
            let sweep = (side * (aim - th0)).rem_euclid(TAU);
            let sweep = if sweep > 1.6 * PI { sweep - TAU } else { sweep };
            let s = &mut f.brain.trombone[k];
            if !done {
                s.th = th0 + side * sweep * u;
                s.len = mix(REACH, clamp(d, REACH_IN, REACH_OUT), u);
            }
            if t + 1e-9 < t1 {
                return;
            }
            if !done {
                let at = f.balls[o].p;
                let dmg = DMG_CLIP * sway(f, k) * TUNE;
                let hit = d < REACH_OUT + 0.9 && f.damage(k, o, dmg, "clip", at, 0);
                if hit && !f.balls[o].carried {
                    f.knock(o, gap, 0.6);
                }
                f.ev("tb_clip", k as i64, vec![fv(at[0]), fv(at[1]), bv(hit)]);
                f.brain.trombone[k].mode = Mode::Clip {
                    th0,
                    side,
                    t1,
                    done: true,
                };
            } else if t >= t1 + 0.3 * beat {
                f.brain.trombone[k].mode = Mode::Stroll;
            }
        }
    }
}

/// Whoever stands in a wet arc sticks.
fn puddles(f: &mut Fight, k: usize) {
    let t = f.t;
    let o = 1 - k;
    let (p, r) = (f.balls[o].p, radius(f, o));
    let s = &mut f.brain.trombone[k];
    s.wet.retain(|w| t < w.until);
    let sticks = s.wet.iter().any(|w| {
        let rel = geom::sub(p, w.c);
        let d = geom::norm(rel);
        let mid = 0.5 * (w.a0 + w.a1);
        let off = geom::wrap(angle(rel) - mid).abs();
        (d - w.r).abs() < r + 0.2 && (off - 0.5 * (w.a1 - w.a0).abs()) * d < r
    });
    if sticks && f.balls[o].slow <= 0.0 {
        let b = &mut f.balls[o];
        b.slow = 0.1;
        b.slow_mult = WET_SLOW;
    }
}

/// What it is doing, as the picture reads it: 0 strolls, 1 a gesture, 2 its pose after it, 3 clips, 4 SAD TROMBONE, 5 LOOK
/// DOWN, 6 JUST PAINT.
fn doing(s: &State) -> i64 {
    if s.face.is_some() {
        4
    } else if s.hole.is_some() {
        5
    } else if s.train.is_some() {
        6
    } else {
        match s.mode {
            Mode::Stroll => 0,
            Mode::Gesture(_) => 1,
            Mode::Pose { .. } => 2,
            Mode::Clip { .. } => 3,
        }
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.trombone[k].t_pose {
        return;
    }
    let s = &mut f.brain.trombone[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let load = (s.bonks % FULL) as f64 / (FULL - 1) as f64;
    let does = if s.does != 0 { s.does } else { i64::from(t < s.t_drip) };
    let data = vec![
        iv(doing(s)),
        fv(s.th),
        fv(s.len),
        fv(s.butt),
        iv(s.dip.unwrap_or(s.paint)),
        fv(load),
        iv(does),
        fv(s.foe_z),
        fv(s.me_z),
        bv(s.gone),
    ];
    f.ev("tb_pose", k as i64, data);
}

/// Points the brush at the place `p`, its bristles on it (as far as the slide lets them).
fn reach_for(f: &mut Fight, k: usize, p: V2, most: f64) {
    let to = geom::sub(p, f.balls[k].p);
    let d = geom::norm(to);
    let s = &mut f.brain.trombone[k];
    if d > 0.05 {
        let want = angle(to);
        s.th += geom::wrap(want - s.th);
    }
    s.len = clamp(d, 0.9, most);
}

/// The fighter's step. `true`: the thrusting slide of its first form is off (this form is on).
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL * train::guard(f, k);
    let hurt = hurt(f, k);
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.trombone[k];
    if geom::norm(geom::sub(p, s.foe_was)) > LEAP {
        s.t_leapt = t;
    }
    s.foe_was = p;
    if f.winner.is_none() {
        face::step(f, k, hurt);
        hole::step(f, k);
        train::step(f, k);
        if !special(&f.brain.trombone[k]) {
            flight(f, k);
            clip(f, k, hurt);
            act(f, k, dt);
        }
        puddles(f, k);
    }
    let th = f.brain.trombone[k].th;
    f.balls[k].th = th.rem_euclid(TAU);
    pose(f, k);
    true
}

/// How it moves (`None`: the fighter is not one in this form).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.trombone[k];
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    if let Some(w) = hole::want(f, k, v) {
        return Some(w);
    }
    let s_free = s.t_free;
    Some(match s.mode {
        _ if special(s) => still,
        Mode::Gesture(g) => {
            let b = (f.t - g.t0) / v.beat;
            if b < SPLAT {
                // on beside it, whatever it has turned its back for
                blocks::approach(v, 1.55, 0.95)
            } else if b > BONK - 0.6 && b < BONK && v.dist > 1.9 {
                blocks::approach(v, 1.6, 1.3)
            } else {
                still
            }
        }
        Mode::Pose { .. } | Mode::Clip { .. } => still,
        Mode::Stroll => {
            let soon = f.t > s_free - 1.0 * v.beat && s.flight.is_none();
            if soon {
                let w = blocks::approach(v, 1.7 + 0.2 * s.mood, 1.25);
                Want { turn: 420.0, ..w }
            } else {
                let w = blocks::keep(v, 2.3 + 0.35 * s.mood, 0.62);
                Want {
                    pace: w.pace.min(0.8),
                    ..w
                }
            }
        }
    })
}

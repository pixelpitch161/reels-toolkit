//! ACCORDION's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-accordion-rework-design.md`):
//! **IT HUGS YOU INTO AN ACCORDION, AND THEN IT PLAYS YOU**. An ACCORDION fights this way in a rework fight whose
//! `forms` gives it form 2; form 1 (its starter, BELLOWS BITE) and every fight without `rework` keep the roster's
//! weapon and abilities untouched. A form is frozen once it is merged: a later rework of the Accordion is a form 3
//! beside this file.
//!
//! It has two hands, a board of piano keys and a board of buttons, on arms that are its bellows ([`Hand`]). Whoever
//! it hugs is pleated ([`Fold`]).
//!
//! - **The squeeze** ([`Hug`]), its standard attack, a bar: both arms fly open and stay open (0), it runs at its
//!   enemy (1), CLAP (2), and lets go half a beat later. The clap reads the enemy: a round one FOLDS, a folded one
//!   SPRINGS out of its hands, off a rope and back ([`Flight`]), and with a sprung one it does not let go: it PLAYS
//!   him ([`play`]), a bar long (or folds him up again, if it has had him in its hands too long already
//!   ([`may_play`])).
//! - No two claps alike ([`Kind`]): to his face, round his back, from above like a paper lantern, one board shot
//!   across the ring that reels him in, against a rope; and when he runs into its open arms it is just glad.
//! - A clap that finds nobody is a hug of its own: it is thin and rocks itself for a beat and a half ([`Mode::Sulk`]).
//! - **PAPER DOLLS** ([`dolls`], in POLKA's place), **DOWNSTAIRS** ([`stairs`], in SQUEEZEBOX's) and, low, **THE BIG
//!   SQUEEZE** ([`big`], in FULL BELLOWS'). The roster keeps form 1's names, and `bf_core::roster::shown_move` shows
//!   these from form 2 on.
//!
//! It holds its enemy for less than a third of a fight: no hold starts that would take it past [`HELD_MOST`]
//! ([`may_hold`]). Whoever it carries is put where it belongs after every step of the engine ([`hold`]).
//!
//! Events: `acc_pose` (30 a second: what it is doing ([`doing`]), the board of keys x, y, height, the way across it
//! from its back to its face as an angle on the screen, the same of the board of buttons (its face to its back), the
//! ball's height, how much air is out of it (0 to 1), the way it faces); `acc_foe` (30 a second: how its enemy looks
//! ([`Is`]), how many pleats, his one end x, y, height, his other end x, y, height, how high he arches, how far he
//! has turned); `acc_open` (when it began, the kind of clap ([`Kind::code`]), how folded he is (0 round, 1 folded, 2
//! sprung), when it claps, where x, y, which clap of the fight); `acc_tap` (x, y); `acc_reel` (from x, y, to x, y,
//! when the board is there); `acc_catch` (x, y); `acc_clap` (x, y, what it did (0 folds, 1 springs, 2 plays), the
//! axis as an angle on the screen, the kind, when it lets go, how many times it rocks); `acc_miss` (x, y, 0 nobody
//! there, 1 a shield); `acc_let` (x, y, way x, y, how folded he is now); `acc_spring` (way x, y, when he is off, when
//! he lands); `acc_rope` (x, y, which rope of it); `acc_play` (when it began, which tune of the fight, 1 if it hangs
//! him from one hand, when he snaps, when he is at the rope); `acc_snap` (x, y, way x, y); `acc_round` (x, y, 0 at a
//! rope, 1 by himself): he is a ball again; `acc_off` (something broke it off). The specials' events are in their
//! files. Hits: `fold`, `spring`, `rope_slam`, `tune`, `snap`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod big;
pub mod dolls;
pub mod play;
pub mod stairs;
#[cfg(test)]
mod tests;

/// The fighter, and the form of it this file is.
pub const NAME: &str = "ACCORDION";
pub const FORM: i64 = 2;

/// Beats of a squeeze: it runs; CLAP; it lets go.
pub const RUN: f64 = 1.0;
pub const CLAP: f64 = 2.0;
pub const LET: f64 = 2.5;
/// The first hug of a fight is a long one: beats more, and it rocks meanwhile.
const LONG: f64 = 1.0;
/// Seconds the boards take to meet, and how long before that it stops looking where he goes.
const SHUTS: f64 = 0.13;
const LOCK: f64 = 0.21;
/// How far from its own middle his is when it holds him, and how fast it runs at him (ring units a second).
pub const NEAR: f64 = 0.96;
const RUNS: f64 = 4.4;
/// Half the way between its hands: hanging, wide open, running, shut round a packet; and what every tune played adds
/// to the open arms, at most.
const IDLE_W: f64 = 0.98;
const OPEN_W: f64 = 1.45;
const RUN_W: f64 = 1.2;
pub const SHUT_W: f64 = 0.4;
const GROW: f64 = 0.12;
const GROWN: f64 = 0.4;
/// How far from where it claps he may be: half the depth of the clap, and how much more after two misses.
const BOX: f64 = 0.78;
const BOX_MORE: f64 = 1.5;
/// After so many misses in a row the next clap is meant.
const SURE: i64 = 2;
/// How fast its closing hands take him along (ring units a second).
const PULLS_IN: f64 = 14.0;
/// Seconds until whoever was clapped is right between its hands.
const IN_HAND: f64 = 0.08;
/// How far away he is when a board flies out for him instead, how far it goes, the beat it is there.
const FAR: f64 = 2.75;
const REEL_MOST: f64 = 5.4;
const THERE: f64 = 1.5;
/// Beats he stays folded or sprung when it leaves him alone.
const POPS: f64 = 8.0;
/// Beats it hugs itself when nobody was there.
const SULK: f64 = 1.5;
/// Beats of strolling after a squeeze, and after a tune (its own dice add a little).
const REST: f64 = 0.1;
/// The share of a knock it takes with its arms open.
const ROOTED: f64 = 0.35;
/// Squeezes between two of its earned specials.
const BETWEEN: i64 = 2;
/// Beats the low special leaves the enemy for a special of its own.
const THEIRS: f64 = 7.0;
/// Beats an earned one waits after the enemy has begun one of his, and after it had him in its hands for long.
const AFTER_THEIRS: f64 = 4.0;
const BREATH: f64 = 4.0;
/// The smallest ring its specials fit in (SOPRILLO SAX's SMALL WORLD shrinks it).
pub const ROOM: f64 = 2.95;
/// The share of a fight it may hold its enemy, and the beats a fight is taken to last at least when that is counted.
pub const HELD_MOST: f64 = 0.30;
const FIGHT_BEATS: f64 = 80.0;
/// An enemy that was let go in the middle of a move of its own catches up with that move no faster than this (ring
/// units a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// Seconds of daze given each step while something of its own carries the enemy whole.
const DAZE: f64 = 0.05;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it
/// counts [`FRAIL`] times.
pub(crate) const TUNE: f64 = 2.2;
pub(crate) const FRAIL: f64 = 1.45;
const DMG_FOLD: f64 = 3.0;
const DMG_SPRING: f64 = 2.6;
const DMG_ROPE: f64 = 2.6;
/// How much harder or softer a hit can come out ([`sway`]), and all of a fight's: it has good days and bad days.
const SWAY: f64 = 0.35;
const DAY: f64 = 0.2;

/// How folded its enemy is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fold {
    #[default]
    Round,
    Folded,
    Sprung,
}

impl Fold {
    fn code(self) -> i64 {
        match self {
            Fold::Round => 0,
            Fold::Folded => 1,
            Fold::Sprung => 2,
        }
    }
}

/// How its enemy looks: what the picture draws in his place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Is {
    /// Himself: a ball.
    #[default]
    Round,
    /// Folded, on his own feet.
    Walks,
    /// Folded more loosely, on his own feet.
    Wobbles,
    /// Between two ends, a straight line: a packet, or a tune.
    Line,
    /// Between two ends, an arch.
    Arch,
    /// Rolled up, falling.
    Wheel,
    /// Not to be seen: shut in.
    Shut,
    /// A ball, between two paper dolls.
    Doll,
}

impl Is {
    fn code(self) -> i64 {
        match self {
            Is::Round => 0,
            Is::Walks => 1,
            Is::Wobbles => 2,
            Is::Line => 3,
            Is::Arch => 4,
            Is::Wheel => 5,
            Is::Shut => 6,
            Is::Doll => 7,
        }
    }
}

/// What kind of clap it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// To his face.
    #[default]
    Face,
    /// Round his back, after a tap on the far shoulder.
    Back,
    /// One board from above, one from below.
    Lantern,
    /// One board flies out and reels him in.
    Reel,
    /// Against a rope.
    Rope,
    /// He runs into its arms.
    Glad,
}

impl Kind {
    pub fn code(self) -> i64 {
        match self {
            Kind::Face => 0,
            Kind::Back => 1,
            Kind::Lantern => 2,
            Kind::Reel => 3,
            Kind::Rope => 4,
            Kind::Glad => 5,
        }
    }
}

/// A place with a height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct At {
    p: V2,
    z: f64,
}

fn at(p: V2, z: f64) -> At {
    At { p, z }
}

/// One of its two hands: where, how high, and the way across it as an angle on the screen (for the keys from the back
/// of the board to its face, for the buttons from the face to the back, so that in a clap both are the clap's own
/// axis).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hand {
    at: At,
    a: f64,
}

/// The attack: from the open arms to the clap.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hug {
    t0: f64,
    kind: Kind,
    /// When it claps.
    t_clap: f64,
    /// The way from him to where it stands when it claps.
    side: V2,
    /// Whether it has announced where; and where he is then.
    aim: Option<V2>,
    /// It has tapped his shoulder.
    tapped: bool,
    /// The board that flies out: whether it is off, from where, whether it has him, and where it got him.
    off: Option<V2>,
    has: Option<V2>,
}

/// It has him.
#[derive(Clone, Copy, Debug)]
pub(super) struct Clasp {
    t0: f64,
    /// When it lets go.
    t1: f64,
    kind: Kind,
    /// What it does to him: he folds, or he springs.
    springs: bool,
    /// Where he was, his middle between its hands, and how many times it rocks.
    from: V2,
    c: V2,
    rocks: i64,
}

/// What it is doing apart from its specials.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    #[default]
    Stroll,
    Hug(Hug),
    Clasp(Clasp),
    Play(play::Play),
    /// It has let go, and its arms stay open after him, until then.
    After {
        t1: f64,
    },
    /// It hugs itself, until then.
    Sulk {
        t1: f64,
    },
}

/// The enemy in the air: the way, when it began and when he is down, the ropes he meets on it, and what he is at its
/// end.
#[derive(Clone, Debug)]
pub(super) struct Flight {
    way: Vec<V2>,
    t0: f64,
    t1: f64,
    ropes: Vec<usize>,
    met: usize,
    /// How high its first arch is.
    high: f64,
    /// What he takes at a rope, and what he is after it.
    dmg: f64,
    then: Fold,
    /// Whether he is a ball again from the first rope on.
    pops: bool,
}

/// Whoever it carries: where, and whether something of the enemy's own moves its ball, so that its weapon has to wait
/// too.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What an ACCORDION in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    mode: Mode,
    /// The way it faces, and its arms: how far ahead of it and how far apart its hands are, and how high.
    th: f64,
    ahead: f64,
    wide: f64,
    high: f64,
    hands: [Hand; 2],
    /// Hands that are somewhere of their own this step.
    own: [Option<Hand>; 2],
    /// How folded he is, and since when.
    pub(super) fold: Fold,
    t_fold: f64,
    /// Squeezes begun, claps that landed, tunes played, misses in a row; how many squeezes the next earned special
    /// waits for.
    n: i64,
    claps: i64,
    tunes: i64,
    misses: i64,
    owed: i64,
    last: Kind,
    /// Whether its last clap was one he ran into.
    glad: bool,
    t_free: f64,
    /// How hard its blows are in this fight ([`DAY`]).
    day: f64,
    /// How it strolls until its next squeeze, from -1 to 1: its own dice.
    mood: f64,
    flight: Option<Flight>,
    /// What it carries: the enemy, itself.
    foe: Option<Pin>,
    me: Option<Pin>,
    /// Seconds it has had him in its hands.
    pub(super) held: f64,
    /// Where the enemy it let go was a step ago, and until when that matters ([`LEASH`]).
    leash: Option<(V2, f64)>,
    /// When the enemy's last special began; when it last let go of him after a tune or a special.
    t_theirs: f64,
    t_let: f64,
    /// How he looks: his two ends, his arch, his turn, how many pleats; the heights; how much air is out of it.
    is: Is,
    ends: [At; 2],
    arch: f64,
    turned: f64,
    pleats: i64,
    foe_z: f64,
    me_z: f64,
    sag: f64,
    t_pose: f64,
    seen: usize,
    /// Its specials, one at a time, and how many of each there have been.
    dolls: Option<dolls::Dolls>,
    stairs: Option<stairs::Stairs>,
    big: Option<big::Big>,
    rows: i64,
    falls: i64,
    /// Which of its two earned specials came last.
    earned: Option<Special>,
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Dolls,
    Stairs,
    Big,
}

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub(crate) const U2: V2 = [S2, -S2];
pub(crate) const D2: V2 = [S2, S2];
/// Pixels a ring unit is across the screen, toward the camera, and up.
const PX: [f64; 3] = [36.0, 31.0, 18.5];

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

fn mix_at(a: At, b: At, u: f64) -> At {
    at(lerp(a.p, b.p, u), mix(a.z, b.z, u))
}

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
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

/// The way from `p` to `q` as an angle on the screen (0 to the right, a quarter turn down).
fn screen_angle(p: At, q: At) -> f64 {
    let d = geom::sub(q.p, p.p);
    let (x, y) = (geom::dot(d, U2) * PX[0], geom::dot(d, D2) * PX[1] - (q.z - p.z) * PX[2]);
    if x.abs() + y.abs() < 1e-9 {
        0.0
    } else {
        dmath::atan2(y, x)
    }
}

/// Its left, when it faces along `u`: where its keys are. (Facing the camera the keys are on the viewer's left.)
fn keys_side(u: V2) -> V2 {
    geom::scale(perp(u), 1.0)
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

/// Whether fighter `k` is an ACCORDION in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == NAME
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Haste | AbilityKind::Shield | AbilityKind::Clamp)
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
        || (b.carried && f.brain.accordion[k].me.is_none())
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and waits with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let o = 1 - k;
    let loose = footloose(f, o);
    if f.brain.accordion[k].foe.is_none() && f.grapple.gr[o].is_some() {
        grapple::release(f, o, "hug");
    }
    let was = f.brain.accordion[k].foe;
    let p = inside(p, f.rules.a - 0.3 * radius(f, o));
    let b = &mut f.balls[o];
    let whole = was.is_some_and(|q| q.whole || geom::norm(geom::sub(b.p, q.p)) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    b.boost = 0.0;
    f.brain.accordion[k].foe = Some(Pin { p, whole });
}

/// Where the enemy is: where it carries him, whatever his own weapon does with his feet meanwhile.
fn whereabouts(f: &Fight, k: usize) -> V2 {
    f.brain.accordion[k].foe.map_or(f.balls[1 - k].p, |q| q.p)
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let lim = f.rules.a - radius(f, 1 - k);
    let t = f.t;
    let s = &mut f.brain.accordion[k];
    if s.foe.take().is_none() {
        return;
    }
    s.foe_z = 0.0;
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.p = inside(b.p, lim);
    let p = b.p;
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
    f.brain.accordion[k].leash = Some((p, t + LEASH_S));
}

/// Puts the Accordion itself at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    let p = inside(p, f.rules.a - radius(f, k));
    f.brain.accordion[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// The Accordion is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.accordion[k];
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

/// After every step's weapons: whoever an ACCORDION carries is where it carries it. An enemy that something of its own
/// moved meanwhile has a weapon that moves its feet, and that waits too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.accordion[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.accordion[k].foe.is_none() && !f.balls[1 - k].carried;
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.accordion[k].leash = on.then_some((to, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.accordion[k];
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
                f.brain.accordion[k].foe = Some(pin);
            }
        }
    }
}

/// The share of a knock fighter `k` takes: an ACCORDION with its arms open stands its ground, more or less.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) && !matches!(f.brain.accordion[k].mode, Mode::Stroll) {
        ROOTED
    } else {
        1.0
    }
}

/// Whether one of its specials is under way, or it has its enemy in hand: whoever wants to take hold of it waits.
pub(super) fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.accordion[k];
    on(f, k) && (special(s) || s.foe.is_some())
}

/// Whether its THE BIG SQUEEZE is under way: it lies flat on the floor, or is the clasp of the video.
pub(super) fn squeezes(f: &Fight, k: usize) -> bool {
    on(f, k) && f.brain.accordion[k].big.is_some()
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.accordion[k].ready {
        return;
    }
    let seen = f.events.len();
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let mood = f.rng.uniform(-1.0, 1.0);
    let day = 1.0 + f.rng.uniform(-DAY, DAY);
    let s = &mut f.brain.accordion[k];
    *s = State {
        ready: true,
        day,
        zero: s.zero,
        mood,
        seen,
        t_pose: -1.0,
        t_theirs: f64::NEG_INFINITY,
        t_let: f64::NEG_INFINITY,
        ahead: 0.35,
        wide: IDLE_W,
        th: angle(to),
        ..State::default()
    };
    arms(f, k, 1.0);
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.dolls.is_some() || s.stairs.is_some() || s.big.is_some()
}

/// Whether it strolls: no squeeze and no special under way, and nobody in the air.
fn idle(s: &State) -> bool {
    matches!(s.mode, Mode::Stroll | Mode::After { .. }) && !special(s) && s.flight.is_none() && s.foe.is_none()
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.accordion[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp && !their_turn(f, k);
    let s = &f.brain.accordion[k];
    let earned = s.n >= s.owed && b.ready.iter().flatten().any(|r| f.t + 0.5 * f.rules.beat >= *r);
    f.rules.a >= ROOM && (low || (earned && rested(f, k) && may_hold(f, k, dolls::HELD)))
}

/// Whether an earned special may come now: not right after one of the enemy's, nor right after a long hold of its own.
fn rested(f: &Fight, k: usize) -> bool {
    let (s, beat) = (&f.brain.accordion[k], f.rules.beat);
    f.t + 1e-6 >= (s.t_theirs + AFTER_THEIRS * beat).max(s.t_let + BREATH * beat)
}

/// Whether it may have its enemy in hand for `beats` more: less than [`HELD_MOST`] of the fight.
pub(super) fn may_hold(f: &Fight, k: usize, beats: f64) -> bool {
    let beat = f.rules.beat;
    let gone = (f.t - f.rules.t_fight).max(0.0) / beat + beats;
    f.brain.accordion[k].held / beat + beats <= HELD_MOST * gone.max(FIGHT_BEATS)
}

/// Whether there is time for a tune: the first of a fight always, and after it only what its two earned specials
/// leave if they have not been yet.
fn may_play(f: &Fight, k: usize) -> bool {
    let s = &f.brain.accordion[k];
    let kept = |n: i64, beats: f64| if n == 0 && f.rules.a >= ROOM { beats } else { 0.0 };
    s.tunes == 0
        || may_hold(
            f,
            k,
            play::HELD + kept(s.rows, dolls::HELD) + kept(s.falls, stairs::HELD),
        )
}

/// `fire`'s branch for it: PAPER DOLLS ([`dolls`]), DOWNSTAIRS ([`stairs`]) and THE BIG SQUEEZE ([`big`]); says
/// whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::Haste => Special::Dolls,
        AbilityKind::Shield => Special::Stairs,
        _ => Special::Big,
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.accordion[k].zero.get_or_insert(zero);
    if special(&f.brain.accordion[k]) || lost(f, k) || f.rules.a < ROOM {
        // (only the workbench fires a special without asking [`taken`])
        return true;
    }
    cut(f, k);
    let s = &mut f.brain.accordion[k];
    s.owed = s.n + BETWEEN;
    match sp {
        Special::Dolls => {
            s.earned = Some(sp);
            dolls::start(f, k);
        }
        Special::Stairs => {
            s.earned = Some(sp);
            stairs::start(f, k);
        }
        Special::Big => big::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, PAPER DOLLS first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r))
}

/// Whether its special `ab` cannot start now: it is busy, or the enemy cannot be taken hold of, or the ring is too
/// small for it, or it has held him enough.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let s = &f.brain.accordion[k];
    if special(s) || lost(f, k) || f.rules.a < ROOM || stunned(f, k) || s.zero.is_none() {
        return true;
    }
    match ab.kind {
        // the low one cuts whatever it is doing, but not a tune; it lets the enemy finish its number first
        AbilityKind::Clamp => their_turn(f, k) || s.foe.is_some() || s.flight.is_some(),
        AbilityKind::Haste => {
            !idle(s)
                || s.n < s.owed
                || !free(f, 1 - k)
                || !rested(f, k)
                || !may_hold(f, k, dolls::HELD)
                || (both_due(f, k) && s.earned == Some(Special::Dolls))
        }
        _ => {
            !idle(s)
                || s.n < s.owed
                || !free(f, 1 - k)
                || !rested(f, k)
                || !may_hold(f, k, stairs::HELD)
                || (both_due(f, k) && s.earned != Some(Special::Dolls))
        }
    }
}

/// Whether the enemy's own special is still going on: a picture as big as THE BIG SQUEEZE wants the phone to itself.
/// (Nobody says when a special is over, so it is given [`THEIRS`] beats; and nobody waits who is all but beaten.)
fn their_turn(f: &Fight, k: usize) -> bool {
    f.balls[k].hp > 0.45 * f.rules.low_hp && f.t < f.brain.accordion[k].t_theirs + THEIRS * f.rules.beat
}

/// Whether ACCORDION `k` has its enemy in its hands, in the air or in a special: its enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    busy(f, k)
}

/// How hard a blow comes out: its own dice. Without them every fight of a pair ends much alike, and the app's
/// Auto-balance finds no handicap that makes some pairs even.
fn sway(f: &mut Fight, k: usize) -> f64 {
    f.brain.accordion[k].day * (1.0 + f.rng.uniform(-SWAY, SWAY))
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

/// A blow of `dmg` on the enemy at `p`.
fn blow(f: &mut Fight, k: usize, p: V2, dmg: f64, how: &str) -> bool {
    let dmg = dmg * sway(f, k) * TUNE;
    f.damage(k, 1 - k, dmg, how, p, 0)
}

/// He is folded like that from now on.
fn set_fold(f: &mut Fight, k: usize, fold: Fold) {
    let t = f.t;
    let s = &mut f.brain.accordion[k];
    s.fold = fold;
    s.t_fold = t;
    s.is = match fold {
        Fold::Round => Is::Round,
        Fold::Folded => Is::Walks,
        Fold::Sprung => Is::Wobbles,
    };
    s.pleats = match fold {
        Fold::Round => 0,
        Fold::Folded => 4,
        Fold::Sprung => 7,
    };
    s.arch = 0.0;
}

/// He is a ball again: at a rope (0), or by himself (1).
fn pop(f: &mut Fight, k: usize, why: i64) {
    set_fold(f, k, Fold::Round);
    let p = f.balls[1 - k].p;
    f.ev("acc_round", k as i64, vec![fv(p[0]), fv(p[1]), iv(why)]);
}

/// He lies between the places `a` and `b`, in `n` pleats, `arch` high in the middle.
fn between(f: &mut Fight, k: usize, a: At, b: At, n: i64, arch: f64) {
    let s = &mut f.brain.accordion[k];
    s.is = if arch > 1e-6 { Is::Arch } else { Is::Line };
    s.ends = [a, b];
    s.pleats = n;
    s.arch = arch;
}

/// The fighter's beat: on any beat it may open its arms.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.accordion[k].zero.get_or_insert(zero);
    let o = 1 - k;
    if !idle(&f.brain.accordion[k])
        || t + 1e-6 < f.brain.accordion[k].t_free
        || due(f, k)
        || f.winner.is_some()
        || lost(f, k)
        || !free(f, o)
        || f.balls[k].boost > super::STAGGER
    {
        return;
    }
    open(f, k);
}

/// What kind of clap comes next: what fits, by its own dice, and never the last one again.
fn choose(f: &mut Fight, k: usize) -> Kind {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let d = geom::norm(geom::sub(foe, me));
    let lim = f.rules.a - radius(f, o);
    let rope = foe.iter().any(|x| x.abs() > lim - 0.1);
    let (die, s) = (f.rng.random(), &f.brain.accordion[k]);
    let (last, first) = (s.last, s.n == 0);
    if first {
        // the first one shows what it is
        return if d > FAR + 0.6 { Kind::Reel } else { Kind::Face };
    }
    if d > FAR && last != Kind::Reel {
        return Kind::Reel;
    }
    if rope && last != Kind::Rope && die < 0.6 {
        return Kind::Rope;
    }
    let all = [Kind::Face, Kind::Back, Kind::Lantern];
    let mut i = ((die * 3.0) as usize).min(2);
    if all[i] == last {
        i = (i + 1 + usize::from(die * 6.0 % 2.0 >= 1.0)) % 3;
    }
    all[i]
}

/// It opens its arms.
fn open(f: &mut Fight, k: usize) {
    let kind = choose(f, k);
    let o = 1 - k;
    let t0 = on_beat(f, k);
    let beat = f.rules.beat;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let was = unit(geom::sub(me, foe));
    // where it will stand: on its own side of him, a quarter turn round, behind him, or between him and the middle
    let turn = f.rng.uniform(-1.0, 1.0);
    let side = match kind {
        Kind::Back => dirv(angle(was) + PI + 0.5 * turn),
        Kind::Rope => {
            let lim = f.rules.a - radius(f, o);
            let mut n = [0.0; 2];
            for ax in 0..2 {
                if foe[ax].abs() > lim - 0.35 {
                    n[ax] = -foe[ax].signum();
                }
            }
            if geom::norm(n) < 0.5 { was } else { unit(n) }
        }
        Kind::Reel => was,
        _ => dirv(angle(was) + (0.5 + 0.5 * turn.abs()).copysign(turn)),
    };
    let s = &mut f.brain.accordion[k];
    s.n += 1;
    s.last = kind;
    let (n, fold) = (s.n, s.fold);
    let t_clap = t0 + CLAP * beat;
    s.mode = Mode::Hug(Hug {
        t0,
        kind,
        t_clap,
        side,
        aim: None,
        tapped: false,
        off: None,
        has: None,
    });
    f.ev(
        "acc_open",
        k as i64,
        vec![
            fv(t0),
            iv(kind.code()),
            iv(fold.code()),
            fv(t_clap),
            fv(foe[0]),
            fv(foe[1]),
            iv(n),
        ],
    );
}

/// The share of the way its arms go this step at the rate `rate` (a second).
fn share(f: &Fight, rate: f64) -> f64 {
    1.0 - dmath::exp(-rate * f.rules.dt)
}

/// Moves its arms: how far ahead of it, how far apart, how high; `rate` a second.
fn reach(f: &mut Fight, k: usize, ahead: f64, wide: f64, high: f64, rate: f64) {
    let u = share(f, rate);
    let s = &mut f.brain.accordion[k];
    s.ahead += (ahead - s.ahead) * u;
    s.wide += (wide - s.wide) * u;
    s.high += (high - s.high) * u;
}

/// Turns it to face along `to`, at most `most` radians a second.
fn face(f: &mut Fight, k: usize, to: V2, most: f64) {
    if geom::norm(to) < 0.05 {
        return;
    }
    let most = most * f.rules.dt;
    let s = &mut f.brain.accordion[k];
    let d = geom::wrap(angle(to) - s.th);
    s.th += clamp(d, -most, most);
}

/// Where its two hands are when they do nothing of their own: ahead of it, one on each side.
fn natural(f: &Fight, k: usize) -> [Hand; 2] {
    let s = &f.brain.accordion[k];
    let me = f.balls[k].p;
    let u = dirv(s.th);
    let c = geom::add(me, geom::scale(u, s.ahead));
    let e = geom::scale(keys_side(u), s.wide);
    let z = s.high + s.me_z;
    // what they face: him when they are shut, somewhere ahead when they hang
    let mark = at(
        geom::add(me, geom::scale(u, (s.ahead + 0.9 * (s.wide - SHUT_W)).max(s.ahead))),
        z,
    );
    let keys = at(geom::add(c, e), z);
    let buttons = at(geom::sub(c, e), z);
    [
        Hand {
            at: keys,
            a: screen_angle(keys, mark),
        },
        Hand {
            at: buttons,
            a: screen_angle(mark, buttons),
        },
    ]
}

/// Puts its hands where they are this step; a hand with a place of its own goes there.
fn arms(f: &mut Fight, k: usize, u: f64) {
    let to = natural(f, k);
    let s = &mut f.brain.accordion[k];
    for (i, there) in to.into_iter().enumerate() {
        let there = s.own[i].take().unwrap_or(there);
        let h = &mut s.hands[i];
        h.at = mix_at(h.at, there.at, u);
        h.a += geom::wrap(there.a - h.a) * u;
    }
}

/// A hand goes to a place of its own this step.
fn hand(f: &mut Fight, k: usize, i: usize, to: At, a: f64) {
    f.brain.accordion[k].own[i] = Some(Hand { at: to, a });
}

/// The way it runs at the place `to` this step, round the enemy at `foe` if he is in the way.
fn run_to(f: &mut Fight, k: usize, to: V2, foe: V2, speed: f64) {
    let me = f.balls[k].p;
    let gap = geom::sub(to, me);
    let d = geom::norm(gap);
    let step = speed * f.rules.dt;
    if d <= step {
        carry_me(f, k, to);
        return;
    }
    let mut u = geom::scale(gap, 1.0 / d);
    let rel = geom::sub(foe, me);
    let near = geom::norm(rel);
    let along = geom::dot(rel, u);
    let across = geom::dot(rel, perp(u));
    if along > 0.0 && along < d + 0.2 && across.abs() < 1.05 && near > 1e-6 {
        // round him, on the side that is nearer
        let n = geom::scale(rel, 1.0 / near);
        let side = if across > 0.0 { -1.0 } else { 1.0 };
        let round = geom::scale(perp(n), side);
        let pull = clamp((near - 0.95) / 0.5, -1.0, 1.0);
        u = unit(geom::add(round, geom::scale(n, pull)));
    }
    carry_me(f, k, geom::add(me, geom::scale(u, step)));
}

/// What the squeeze does this step, until it claps.
fn hug(f: &mut Fight, k: usize, mut g: Hug) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if lost(f, k) {
        broken(f, k);
        return;
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = f.rules.a - radius(f, o);
    let gap = geom::sub(foe, me);
    let d = geom::norm(gap);
    let b = (t - g.t0) / beat;
    let left = g.t_clap - t;
    let grown = (GROW * f.brain.accordion[k].tunes as f64).min(GROWN);
    // he runs into its arms: it is just glad
    let again = f.brain.accordion[k].glad;
    if g.off.is_none() && g.kind != Kind::Glad && !again && b > 0.4 && left > 0.75 * beat && d < 1.35 && free(f, o) {
        let half = 0.5 * beat;
        let t1 = g.t0 + (((t + SHUTS - g.t0) / half).ceil()) * half;
        if t1 < g.t_clap - 1e-6 {
            g.kind = Kind::Glad;
            g.t_clap = t1;
            g.side = unit(geom::sub(me, foe));
            f.brain.accordion[k].last = Kind::Glad;
            g.has = Some(foe);
        }
    }
    let left = left.min(g.t_clap - t);
    if g.kind == Kind::Reel {
        reel(f, k, g, b, left);
        return;
    }
    // (whoever has got away twice does not a third time)
    let sure = f.brain.accordion[k].misses >= SURE;
    if sure && g.has.is_none() && left <= SHUTS && d < NEAR + BOX_MORE * BOX && free(f, o) {
        g.has = Some(foe);
    }
    if g.has.is_some() {
        if gripped(f, o) {
            broken(f, k);
            return;
        }
        // its hands are round him already: he comes along
        let foe = whereabouts(f, k);
        let gap = geom::sub(foe, me);
        let to = geom::sub(geom::add(me, geom::scale(unit(gap), NEAR)), foe);
        let far = geom::norm(to);
        let step = if left <= SHUTS { PULLS_IN * f.rules.dt } else { 0.0 };
        take(f, k, geom::add(foe, geom::scale(to, (step / far.max(1e-6)).min(1.0))));
    }
    let foe = f.balls[o].p;
    let gap = geom::sub(foe, me);
    let runs = b >= RUN || g.kind == Kind::Glad;
    if !runs {
        // its arms wide open, and a walk toward him
        face(f, k, gap, 9.0);
        let grown = grown + if b < 0.25 { 0.12 } else { 0.0 };
        reach(f, k, 0.75, OPEN_W + grown, 0.25, 26.0);
    } else {
        // where he will be, and where that puts it
        let lead = super::lead(f, me, o, left.max(0.0));
        let there = inside(geom::add(foe, lead), lim);
        let there = *g.aim.get_or_insert(there);
        // (a sure one sees nothing but him until its hands are shut)
        if left > if sure { 0.02 } else { LOCK } {
            g.aim = None;
        } else if f.brain.tells.iter().all(|q| q.who != k || q.t_hit < t) {
            tells::publish(f, k, Shape::Circle { c: there, r: BOX }, g.t_clap);
        }
        let to = inside(geom::add(there, geom::scale(g.side, NEAR)), f.rules.a - radius(f, k));
        let far = geom::norm(geom::sub(to, me));
        let speed = RUNS.max(far / left.max(0.05)).min(RUNS * if sure { 3.0 } else { 1.6 });
        run_to(f, k, to, foe, speed);
        let me = f.balls[k].p;
        let to_him = geom::sub(there, me);
        face(f, k, to_him, 22.0);
        let ahead = geom::norm(to_him).min(1.5);
        if left <= SHUTS {
            let u = 1.0 - clamp(left / SHUTS, 0.0, 1.0);
            let s = &mut f.brain.accordion[k];
            s.ahead = mix(s.ahead, ahead, 0.5);
            s.wide = s.wide.min(mix(RUN_W, SHUT_W, u * u));
        } else {
            reach(f, k, ahead, RUN_W + grown, 0.25, 16.0);
        }
        if g.kind == Kind::Back && !g.tapped {
            // a tap on the far shoulder, from the side it is not coming from
            let from = geom::sub(there, geom::scale(g.side, 0.62));
            let p = at(from, 0.75);
            hand(f, k, 1, p, screen_angle(p, at(there, 0.6)) + PI);
            if b >= RUN + 0.35 {
                g.tapped = true;
                f.ev("acc_tap", k as i64, vec![fv(from[0]), fv(from[1])]);
            }
        }
        if g.kind == Kind::Lantern {
            // one from above, one from below
            let u = smooth((b - RUN) / 0.6);
            let shut = 1.0 - clamp(left / SHUTS, 0.0, 1.0);
            let (hi, lo) = (
                at(there, mix(2.6, 1.05, shut * shut)),
                at(there, mix(-0.9, -0.25, shut)),
            );
            let nat = natural(f, k);
            let q = PI / 2.0;
            for (i, to) in [(0, hi), (1, lo)] {
                let a = nat[i].a + geom::wrap(q - nat[i].a) * u;
                hand(f, k, i, mix_at(nat[i].at, to, u), a);
            }
        }
    }
    if t + 1e-9 < g.t_clap {
        f.brain.accordion[k].mode = Mode::Hug(g);
        return;
    }
    let me = f.balls[k].p;
    let foe = whereabouts(f, k);
    let deep = BOX
        * if f.brain.accordion[k].misses >= SURE {
            BOX_MORE
        } else {
            1.0
        };
    let mark = g.aim.unwrap_or(foe);
    let there =
        geom::norm(geom::sub(foe, mark)) < deep && geom::norm(geom::sub(foe, me)) < NEAR + deep + grown && free(f, o);
    if there || g.has.is_some() {
        clasp(f, k, g.kind);
    } else {
        let u = dirv(f.brain.accordion[k].th);
        miss(f, k, geom::add(me, geom::scale(u, NEAR)), 0);
    }
}

/// One board flies out right across the ring, hooks him, and reels him in for the clap.
fn reel(f: &mut Fight, k: usize, mut g: Hug, b: f64, left: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let gap = geom::sub(foe, me);
    let there_at = g.t0 + THERE * beat;
    // (the buttons do it: the strap is on that hand)
    const ARM: usize = 1;
    face(f, k, gap, 12.0);
    if b < RUN {
        reach(f, k, 0.75, OPEN_W, 0.25, 26.0);
        // it draws the arm back
        let u = smooth((b - 0.45) / 0.55);
        if u > 0.0 {
            let nat = natural(f, k)[ARM];
            let back = geom::sub(me, geom::scale(unit(gap), 0.7 * u));
            hand(f, k, ARM, at(lerp(nat.at.p, back, 0.6 * u), nat.at.z + 0.2 * u), nat.a);
        }
        f.brain.accordion[k].mode = Mode::Hug(g);
        return;
    }
    carry_me(f, k, me);
    reach(f, k, 0.8, 1.1, 0.25, 16.0);
    let lim = f.rules.a - radius(f, o);
    if g.off.is_none() {
        let from = f.brain.accordion[k].hands[ARM].at.p;
        g.off = Some(from);
        let to = inside(geom::add(foe, super::lead(f, me, o, there_at - t)), lim);
        g.aim = Some(to);
        tells::publish(f, k, Shape::Circle { c: to, r: BOX }, there_at);
        f.ev(
            "acc_reel",
            k as i64,
            vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(there_at)],
        );
    }
    let (from, to) = (g.off.unwrap_or(me), g.aim.unwrap_or(foe));
    let out = unit(geom::sub(to, me));
    if g.has.is_none() {
        // it comes in from behind him: a hook
        let u = clamp((b - RUN) / (THERE - RUN), 0.0, 1.0);
        let end = geom::add(to, geom::scale(out, 0.55));
        let p = lerp(from, end, u * (1.6 - 0.6 * u));
        let p = geom::add(me, {
            let r = geom::sub(p, me);
            let n = geom::norm(r);
            if n > REEL_MOST {
                geom::scale(r, REEL_MOST / n)
            } else {
                r
            }
        });
        let h = at(p, 0.3 + 0.5 * dmath::sin(PI * u));
        hand(f, k, ARM, h, screen_angle(at(me, 0.3), at(to, 0.3)));
        if t + 1e-9 >= there_at {
            if geom::norm(geom::sub(foe, to)) < BOX * 1.35 && free(f, o) && geom::norm(geom::sub(to, me)) < REEL_MOST {
                g.has = Some(foe);
                f.ev("acc_catch", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            } else {
                miss(f, k, to, 0);
                return;
            }
        }
    }
    if let Some(got) = g.has {
        if gripped(f, o) {
            broken(f, k);
            return;
        }
        let u = 1.0 - clamp(left / (g.t_clap - there_at), 0.0, 1.0);
        let end = geom::add(me, geom::scale(out, NEAR));
        let p = lerp(got, end, u * u * (2.2 - 1.2 * u));
        take(f, k, p);
        f.brain.accordion[k].foe_z = 0.5 * dmath::sin(PI * u);
        let h = at(geom::add(p, geom::scale(out, 0.55 * (1.0 - 0.6 * u))), 0.3);
        if left > SHUTS {
            hand(f, k, ARM, h, screen_angle(at(me, 0.3), h));
        } else {
            let v = 1.0 - clamp(left / SHUTS, 0.0, 1.0);
            let s = &mut f.brain.accordion[k];
            s.ahead = NEAR;
            s.wide = mix(1.1, SHUT_W, v * v);
        }
        if t + 1e-9 >= g.t_clap {
            clasp(f, k, Kind::Reel);
            return;
        }
    }
    f.brain.accordion[k].mode = Mode::Hug(g);
}

/// The clap finds him: he folds, he springs, or it plays him.
fn clasp(f: &mut Fight, k: usize, kind: Kind) {
    let (t, beat) = (f.t, f.rules.beat);
    let foe = whereabouts(f, k);
    let fold = f.brain.accordion[k].fold;
    // (a sprung one it has no time to play is folded up again)
    let plays = fold == Fold::Sprung && may_play(f, k);
    let springs = fold == Fold::Folded;
    let (dmg, how) = match fold {
        Fold::Folded => (DMG_SPRING, "spring"),
        _ if plays => (play::DMG_SQUEEZE, "tune"),
        _ => (DMG_FOLD, "fold"),
    };
    if !blow(f, k, foe, dmg, how) {
        miss(f, k, foe, 1);
        return;
    }
    let s = &mut f.brain.accordion[k];
    s.claps += 1;
    s.misses = 0;
    s.glad = kind == Kind::Glad;
    let first = s.claps == 1;
    if s.me.is_none() {
        let me = f.balls[k].p;
        carry_me(f, k, me);
    }
    let me = f.balls[k].p;
    let u = {
        let g = geom::sub(foe, me);
        if geom::norm(g) > 0.1 {
            unit(g)
        } else {
            dirv(f.brain.accordion[k].th)
        }
    };
    let c = geom::add(me, geom::scale(u, NEAR));
    take(f, k, foe);
    let s = &mut f.brain.accordion[k];
    s.th = angle(u);
    s.ahead = NEAR;
    s.wide = SHUT_W;
    s.foe_z = 0.0;
    let rocks = if first && !plays { 2 } else { 0 };
    let half = if rocks > 0 { 0.5 + LONG } else { LET - CLAP };
    let t0 = t;
    let t1 = t0 + half * beat;
    let hands = natural(f, k);
    let axis = if kind == Kind::Lantern {
        PI / 2.0
    } else {
        screen_angle(hands[0].at, hands[1].at)
    };
    let did = if plays { 2 } else { i64::from(springs) };
    f.ev(
        "acc_clap",
        k as i64,
        vec![
            fv(c[0]),
            fv(c[1]),
            iv(did),
            fv(axis),
            iv(kind.code()),
            fv(t1),
            iv(rocks),
        ],
    );
    if plays {
        play::start(f, k, c, foe);
        return;
    }
    f.brain.accordion[k].mode = Mode::Clasp(Clasp {
        t0,
        t1,
        kind,
        springs,
        from: foe,
        c,
        rocks,
    });
    packet(f, k, c, kind == Kind::Lantern, if springs { 7 } else { 4 });
}

/// He is a packet between its hands.
fn packet(f: &mut Fight, k: usize, c: V2, lantern: bool, n: i64) {
    if lantern {
        between(f, k, at(c, 0.95), at(c, -0.15), n, 0.0);
        let q = PI / 2.0;
        hand(f, k, 0, at(c, 1.2), q);
        hand(f, k, 1, at(c, -0.4), q);
    } else {
        let h = natural(f, k);
        let (a, b) = (h[0].at, h[1].at);
        between(f, k, mix_at(a, b, 0.16), mix_at(b, a, 0.16), n, 0.0);
    }
}

/// It has him, and in a moment it lets go.
fn clasped(f: &mut Fight, k: usize, c: Clasp) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if gripped(f, o) || lost(f, k) {
        broken(f, k);
        return;
    }
    let mut mid = lerp(c.from, c.c, smooth((t - c.t0) / IN_HAND));
    if c.rocks > 0 {
        // left, and right
        let b = (t - c.t0) / beat;
        let sway = dmath::sin(PI * (b - 0.25).max(0.0) * 1.0) * smooth((c.t1 - t) / (0.25 * beat));
        let s = &mut f.brain.accordion[k];
        let th = s.th;
        s.high = 0.12 * sway.abs();
        mid = geom::add(mid, geom::scale(keys_side(dirv(th)), 0.2 * sway));
    }
    let me = f.balls[k].p;
    carry_me(f, k, me);
    take(f, k, mid);
    let n = if c.springs { 7 } else { 4 };
    f.brain.accordion[k].wide = SHUT_W;
    packet(f, k, mid, c.kind == Kind::Lantern, n);
    if t + 1e-9 < c.t1 {
        return;
    }
    let me = f.balls[k].p;
    let away = unit(geom::sub(mid, me));
    if c.springs {
        spring(f, k, mid, away);
    } else {
        set_fold(f, k, Fold::Folded);
        f.brain.accordion[k].claps = f.brain.accordion[k].claps.max(1);
        if c.kind == Kind::Rope {
            // the rope throws both back into the ring
            release(f, k, geom::scale(away, -1.0), 1.0);
            let side = geom::scale(perp(away), if f.rng.random() < 0.5 { 1.0 } else { -1.0 });
            let way = geom::add(geom::scale(away, -0.8), side);
            f.balls[o].v = geom::scale(unit(way), f.rules.v);
            set_down(f, k);
            f.balls[k].v = geom::scale(geom::scale(away, -1.0), f.rules.v);
            f.balls[k].boost = 0.6;
        } else {
            release(f, k, away, 0.55);
        }
        f.ev(
            "acc_let",
            k as i64,
            vec![fv(mid[0]), fv(mid[1]), fv(away[0]), fv(away[1]), iv(1)],
        );
    }
    set_down(f, k);
    after(f, k, 1.0);
}

/// It has let go: its arms stay open after him for `beats`.
fn after(f: &mut Fight, k: usize, beats: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let mood = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.accordion[k];
    s.mood = mood;
    s.mode = Mode::After { t1: t + beats * beat };
    s.t_free = t + (REST + 0.25 * (mood + 1.0)) * beat;
}

/// He springs out of its hands at `p`, in an arch, off a rope and back.
fn spring(f: &mut Fight, k: usize, p: V2, away: V2) {
    let o = 1 - k;
    let lim = f.rules.a - radius(f, o);
    let beat = f.rules.beat;
    // of the ways near straight ahead, one with room before its rope
    let base = angle(away) + f.rng.uniform(-0.35, 0.35);
    let mut way = base;
    let mut best = f64::MIN;
    for i in -4..=4_i32 {
        let a = base + 0.25 * f64::from(i);
        let room = to_rope(p, dirv(a), lim);
        let worth = -(room - 2.2).abs() - 0.25 * f64::from(i.abs());
        if worth > best + 1e-9 {
            best = worth;
            way = a;
        }
    }
    let u = dirv(way);
    let room = to_rope(p, u, lim);
    let l = room + f.rng.uniform(1.5, 2.3);
    let (pts, ropes) = curve(p, way, l, lim);
    let (t0, t1) = (f.t, f.t + (1.0 + 0.12 * l) * beat);
    f.ev("acc_spring", k as i64, vec![fv(u[0]), fv(u[1]), fv(t0), fv(t1)]);
    fly(f, k, pts, ropes, t1, 2.6, DMG_ROPE, Fold::Sprung, false);
}

/// A way `l` long from `p` in the direction `a`, off the ropes like a ball: a point every twentieth of a unit, and
/// the points at which it meets a rope.
fn curve(p: V2, a: f64, l: f64, lim: f64) -> (Vec<V2>, Vec<usize>) {
    const D: f64 = 0.05;
    let n = (l / D).ceil().max(2.0) as usize;
    let (mut q, mut v) = (inside(p, lim), dirv(a));
    let mut pts = vec![q];
    let mut ropes: Vec<usize> = Vec::new();
    for i in 1..=n {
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
        // (a rope it slides along is one meeting, not twenty)
        if met && ropes.last().is_none_or(|&j| i - j > 8) {
            ropes.push(i);
        }
        pts.push(q);
    }
    (pts, ropes)
}

/// He is off along `way` until `t1`.
#[allow(clippy::too_many_arguments)]
fn fly(f: &mut Fight, k: usize, way: Vec<V2>, ropes: Vec<usize>, t1: f64, high: f64, dmg: f64, then: Fold, pops: bool) {
    let t = f.t;
    let from = way[0];
    f.brain.accordion[k].flight = Some(Flight {
        way,
        t0: t,
        t1,
        ropes,
        met: 0,
        high,
        dmg,
        then,
        pops,
    });
    f.balls[1 - k].slow = 0.0;
    take(f, k, from);
}

/// His flight, this step.
fn flight(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut w) = f.brain.accordion[k].flight.take() else {
        return;
    };
    if gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        pop(f, k, 1);
        return;
    }
    let t = f.t;
    let n = w.way.len();
    let u = clamp((t - w.t0) / (w.t1 - w.t0).max(1e-6), 0.0, 1.0);
    let go = u * (1.45 - 0.45 * u);
    let i = go * (n - 1) as f64;
    let j = (i.floor() as usize).min(n - 1);
    let p = lerp(w.way[j], w.way[(j + 1).min(n - 1)], i - j as f64);
    take(f, k, p);
    // an arch to each rope, and a lower one after it
    let mut from = 0.0;
    let mut to = (n - 1) as f64;
    let mut high = w.high;
    for (m, &r) in w.ropes.iter().enumerate() {
        if i + 1e-6 >= r as f64 {
            from = r as f64;
            high = w.high * if m == 0 { 0.62 } else { 0.4 };
        } else {
            to = r as f64;
            break;
        }
    }
    let v = clamp((i - from) / (to - from).max(1.0), 0.0, 1.0);
    let hop = 4.0 * v * (1.0 - v);
    if f.brain.accordion[k].fold == Fold::Round {
        f.brain.accordion[k].is = Is::Round;
        f.brain.accordion[k].foe_z = 0.45 * high * hop;
    } else {
        // he bends right over: the front end lands while the back one still leaves
        let look = |x: f64| -> V2 {
            let x = clamp(x, 0.0, (n - 1) as f64);
            let j = (x.floor() as usize).min(n - 1);
            lerp(w.way[j], w.way[(j + 1).min(n - 1)], x - j as f64)
        };
        let half = (8.0 + 9.0 * hop).min(to - from);
        let (a, b) = (look((i - half).max(from)), look((i + half).min(to)));
        between(f, k, at(a, 0.0), at(b, 0.0), 7, high * (0.35 + 0.65 * hop));
        f.brain.accordion[k].foe_z = 0.35 * high * hop;
    }
    while w.met < w.ropes.len() && i + 1e-6 >= w.ropes[w.met] as f64 {
        let there = w.way[w.ropes[w.met]];
        w.met += 1;
        slam(f, k, there, w.met as i64, w.dmg);
        if w.pops && w.met == 1 && f.brain.accordion[k].fold != Fold::Round {
            pop(f, k, 0);
        }
    }
    if t + 1e-9 < w.t1 && f.winner.is_none() {
        f.brain.accordion[k].flight = Some(w);
        return;
    }
    let last = geom::sub(w.way[n - 1], w.way[n - 3.min(n)]);
    release(f, k, last, 0.25);
    if w.pops {
        if f.brain.accordion[k].fold != Fold::Round {
            pop(f, k, 0);
        }
    } else {
        set_fold(f, k, w.then);
    }
}

/// The enemy meets a rope at `p`, in flight, for `dmg`: the move's own slam (the engine's comes once in a dozen beats).
fn slam(f: &mut Fight, k: usize, p: V2, leg: i64, dmg: f64) {
    let o = 1 - k;
    let t = f.t;
    let q = &mut f.brain.pacing;
    q.t_slam[o] = t;
    q.t_flown[o] = t;
    q.slam_armed[o] = false;
    let dmg = if leg == 1 { dmg } else { 0.5 * dmg };
    if blow(f, k, p, dmg, "rope_slam") {
        f.ev("rope_slam", o as i64, vec![fv(p[0]), fv(p[1])]);
    }
    f.ev("acc_rope", k as i64, vec![fv(p[0]), fv(p[1]), iv(leg)]);
}

/// The clap finds nobody at `p`, or a shield: it hugs itself.
fn miss(f: &mut Fight, k: usize, p: V2, why: i64) {
    let (t, beat) = (f.t, f.rules.beat);
    if f.brain.accordion[k].foe.is_some() {
        let me = f.balls[k].p;
        let way = geom::sub(f.balls[1 - k].p, me);
        release(f, k, way, 0.4);
    }
    set_down(f, k);
    let s = &mut f.brain.accordion[k];
    s.misses += 1;
    s.mode = Mode::Sulk { t1: t + SULK * beat };
    s.t_free = t + SULK * beat;
    f.ev("acc_miss", k as i64, vec![fv(p[0]), fv(p[1]), iv(why)]);
}

/// Something broke it off.
fn broken(f: &mut Fight, k: usize) {
    let t = f.t;
    if f.brain.accordion[k].foe.is_some() {
        let me = f.balls[k].p;
        let way = geom::sub(f.balls[1 - k].p, me);
        release(f, k, way, 0.2);
        let fold = f.brain.accordion[k].fold;
        set_fold(f, k, fold);
    }
    set_down(f, k);
    let s = &mut f.brain.accordion[k];
    s.mode = Mode::Stroll;
    s.t_free = t + REST * f.rules.beat;
    f.ev("acc_off", k as i64, Vec::<Value>::new());
}

/// Whatever it is doing apart from its specials ends here: whoever it holds is let go.
fn cut(f: &mut Fight, k: usize) {
    if f.brain.accordion[k].flight.take().is_some() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        let fold = f.brain.accordion[k].fold;
        set_fold(f, k, fold);
    }
    if !matches!(
        f.brain.accordion[k].mode,
        Mode::Stroll | Mode::After { .. } | Mode::Sulk { .. }
    ) {
        broken(f, k);
    }
    f.brain.accordion[k].mode = Mode::Stroll;
}

/// The enemy of `k`, folded or sprung, needs all of itself for what it begins now (BASS CLARINET's leg, its tree): it takes a
/// breath and is round again. In its hands or in the air it stays as it is.
pub(super) fn unfold(f: &mut Fight, k: usize) {
    let s = &f.brain.accordion[k];
    if on(f, k) && s.fold != Fold::Round && s.foe.is_none() && s.flight.is_none() {
        pop(f, k, 1);
    }
}

/// Looks at what has happened since it last looked: whether the enemy has begun a special.
fn listen(f: &mut Fight, k: usize) {
    let from = f.brain.accordion[k].seen.min(f.events.len());
    let theirs = f.events[from..]
        .iter()
        .rev()
        .find(|e| e.kind == "ability" && e.who() == Some(1 - k))
        .map(|e| e.t);
    f.brain.accordion[k].seen = f.events.len();
    if let Some(t) = theirs {
        let s = &mut f.brain.accordion[k];
        s.t_theirs = t;
        // he takes a deep breath for it, and is round again
        if s.fold == Fold::Folded && s.foe.is_none() && s.flight.is_none() {
            pop(f, k, 1);
        }
    }
}

/// What it does this step apart from its specials.
fn act(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let gap = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    match f.brain.accordion[k].mode {
        Mode::Stroll => {
            // it breathes: its arms hang, a little open
            face(f, k, gap, 6.0);
            let breath = dmath::sin(PI * t / (2.0 * beat));
            reach(f, k, 0.34 + 0.05 * breath, IDLE_W + 0.09 * breath, 0.12, 8.0);
        }
        Mode::Hug(g) => hug(f, k, g),
        Mode::Clasp(c) => clasped(f, k, c),
        Mode::Play(p) => play::step(f, k, p),
        Mode::After { t1 } => {
            // after him, both of them
            face(f, k, gap, 7.0);
            reach(f, k, 0.95, 1.08, 0.3, 14.0);
            if t + 1e-9 >= t1 {
                f.brain.accordion[k].mode = Mode::Stroll;
            }
        }
        Mode::Sulk { t1 } => {
            // round itself: a square little parcel
            reach(f, k, 0.0, 0.62, 0.1, 30.0);
            if t + 1e-9 >= t1 {
                f.brain.accordion[k].mode = Mode::Stroll;
            }
        }
    }
}

/// What it is doing, as the picture reads it: 0 strolls, 1 its arms open, 2 runs, 3 has him, 4 plays him, 5 reaches
/// after him, 6 hugs itself, 7 PAPER DOLLS, 8 DOWNSTAIRS, 9 THE BIG SQUEEZE.
fn doing(s: &State, t: f64, beat: f64) -> i64 {
    if s.dolls.is_some() {
        7
    } else if s.stairs.is_some() {
        8
    } else if s.big.is_some() {
        9
    } else {
        match s.mode {
            Mode::Stroll => 0,
            Mode::Hug(g) => {
                if t < g.t0 + RUN * beat {
                    1
                } else {
                    2
                }
            }
            Mode::Clasp(_) => 3,
            Mode::Play(_) => 4,
            Mode::After { .. } => 5,
            Mode::Sulk { .. } => 6,
        }
    }
}

/// Tells the picture what it is doing and how its enemy looks, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    if t < f.brain.accordion[k].t_pose {
        return;
    }
    let s = &mut f.brain.accordion[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let [keys, buttons] = s.hands;
    let u = dirv(s.th);
    let faces = screen_angle(At::default(), at(u, 0.0));
    let data = vec![
        iv(doing(s, t, beat)),
        fv(keys.at.p[0]),
        fv(keys.at.p[1]),
        fv(keys.at.z),
        fv(keys.a),
        fv(buttons.at.p[0]),
        fv(buttons.at.p[1]),
        fv(buttons.at.z),
        fv(buttons.a),
        fv(s.me_z),
        fv(s.sag),
        fv(faces),
    ];
    let [a, b] = s.ends;
    let foe = vec![
        iv(s.is.code()),
        iv(s.pleats),
        fv(a.p[0]),
        fv(a.p[1]),
        fv(a.z),
        fv(b.p[0]),
        fv(b.p[1]),
        fv(b.z),
        fv(s.arch),
        fv(s.turned),
        fv(s.foe_z),
    ];
    f.ev("acc_pose", k as i64, data);
    f.ev("acc_foe", k as i64, foe);
}

/// The fighter's step (its first form's bite is off).
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL * big::guard(f, k);
    listen(f, k);
    if f.winner.is_none() {
        dolls::step(f, k);
        stairs::step(f, k);
        big::step(f, k);
        if !special(&f.brain.accordion[k]) {
            flight(f, k);
            act(f, k);
        } else if f.brain.accordion[k].flight.is_some() {
            flight(f, k);
        }
        // left alone he pops round by himself
        let s = &f.brain.accordion[k];
        if s.fold != Fold::Round && idle(s) && f.t > s.t_fold + POPS * f.rules.beat {
            pop(f, k, 1);
        }
        let s = &mut f.brain.accordion[k];
        if s.foe.is_some() && s.flight.is_none() {
            s.held += dt;
        }
    }
    let quick = share(f, 60.0);
    arms(f, k, quick);
    let th = f.brain.accordion[k].th;
    f.balls[k].th = th.rem_euclid(TAU);
    pose(f, k);
}

/// How it moves (`None`: the fighter is not one in this form).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.accordion[k];
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    let s_free = s.t_free;
    Some(match s.mode {
        _ if special(s) => still,
        // slowly on, its arms wide open
        Mode::Hug(g) if g.kind != Kind::Reel => blocks::approach(v, 1.7, 0.75),
        Mode::Hug(_) | Mode::Clasp(_) | Mode::Play(_) | Mode::Sulk { .. } => still,
        Mode::After { .. } => blocks::approach(v, 1.7, 0.7),
        Mode::Stroll => {
            let soon = f.t > s_free - 0.5 * v.beat && s.flight.is_none();
            if soon {
                let w = blocks::approach(v, 1.9 + 0.3 * s.mood, 1.15);
                Want { turn: 420.0, ..w }
            } else {
                let w = blocks::keep(v, 2.2 + 0.4 * s.mood, 0.7);
                Want {
                    pace: w.pace.min(0.95),
                    ..w
                }
            }
        }
    })
}

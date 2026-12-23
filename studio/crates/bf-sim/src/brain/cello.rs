//! CELLO's second form, its rework of Dec 23, 2026 (design `docs/studio/2026-12-23-cello-rework-design.md`): **WILLIAM
//! TELL**. A cello has a bow, so it is an archer. A fruit sits on the enemy's head, the Cello aims at the fruit, and it
//! hits the enemy, every time. A CELLO fights this way in a rework fight whose `forms` gives it form 2; form 1 (THE
//! EMBRACE, VIBRATO, PRELUDE and SWAN SONG) and every fight without `rework` keep what they had. A form is frozen once it
//! is merged.
//!
//! **HOLD STILL**, the standard attack, counts from the beat its spike goes into the floor ([`Mode::Draw`]): for a beat
//! and a half it draws its bow, and the enemy is slowed ([`HOLD`]); half a beat of nothing, the line locked
//! ([`HUSH`]); on beat 2 the arrow is in the enemy and takes it along. If there is a rope within its flight it hangs
//! there, nailed ([`Mode::Nailed`]); else it runs about with the arrow in it, the Cello on the other end
//! ([`Mode::Runaway`]). It owns one arrow, so it has to go and pull it out ([`Mode::Pop`]), and that throws the two
//! apart, which makes room for the next shot. A solid hit while it draws lets the arrow go straight up; it comes down
//! again ([`Mode::Up`]). An arrow that hits nobody has to be fetched from where it stuck ([`Mode::Miss`]). Whoever stands
//! too close gets the wood of the bow ([`Mode::Wood`]).
//!
//! The fruit grows with every second arrow it looses ([`fruit`]), so the shot gets easier and easier. Nothing ever
//! touches it before its low special.
//!
//! Its level 2 special is LOVE AT FIRST SHOT ([`love`]), its level 3 TAKE A BOW ([`bow`]), its low LAST TRY, HONEST
//! ([`last`]). They go one at a time and never into a shot. Whoever it carries is put where it belongs after every step
//! of the engine ([`hold`]).
//!
//! Events, all places in the ring's frame, all times the fight's: `ce_pose` (30 a second: what it does ([`Mode::code`];
//! 10 to 12 are its specials), where it aims, how far its bow is open (0 a cello bow on its back, 0.35 strung, 1 drawn),
//! where its arrow is (0 on its back, 1 on the string, 2 flying, 3 in the enemy, 4 stuck somewhere, 5 up out of the
//! picture, 6 in its hand), the arrow's point x, y and angle, what the enemy does ([`Foe`]), the enemy's height, its own
//! height, the fruit (0 apple, 1 pineapple, 2 watermelon, 3 cherry), fruit hit, arrows loosed); `ce_plant` (when, x, y,
//! which arrow, the fruit, when the note stops, when it hits, 1 if it is blindfolded); `ce_lock` (x, y, way x, y, when it
//! hits); `ce_loose` (x, y, way x, y, when it hits, which arrow); `ce_thunk` (where x, y, way x, y, to x, y, when it is
//! there, 1 if it will be nailed, which arrow, the fruit); `ce_nail` (x, y, way x, y, when it is pulled out); `ce_tick`
//! (x, y, 1 if it is nailed); `ce_caught` (x, y: it has the arrow's end); `ce_pop` (the enemy x, y, way x, y, 1 if it
//! was nailed, the Cello lands x, y, when, which pull); `ce_miss` (where the fruit hangs x, y, way x, y, where the arrow
//! sticks x, y, 1 if in the ropes, when); `ce_heave` (0, 1 it pulls, 2 it is out, x, y); `ce_up` (x, y, when it comes
//! down, on whom: 0 the enemy, 1 itself); `ce_shadow` (x, y, when); `ce_down` (x, y, on whom, 1 if it hit); `ce_wood`
//! (0, 1, x, y, way x, y, 1 if it hit); `ce_blocked` (x, y); `ce_off` (why: 0 something took hold of it, 1 the enemy
//! cannot be held). Hits: `arrow`, `nail`, `quiver`, `mine`, `arrow_down`, `wood`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod bow;
pub mod last;
pub mod love;
#[cfg(test)]
mod tests;

/// The form of the Cello this file is.
pub const FORM: i64 = 2;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it counts
/// [`FRAIL`] times.
pub(crate) const TUNE: f64 = 2.15;
pub(crate) const FRAIL: f64 = 1.75;
/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_ARROW: f64 = 4.5;
const DMG_NAIL: f64 = 2.0;
const DMG_QUIVER: f64 = 0.4;
const DMG_DRAG: f64 = 0.5;
const DMG_MINE: f64 = 2.5;
const DMG_MINE_RUN: f64 = 3.0;
const DMG_DOWN: f64 = 5.0;
const DMG_WOOD: [f64; 2] = [1.2, 1.8];
/// How much harder or softer a hit can come out.
const SWAY: f64 = 0.35;

/// Beats from the plant: the note stops and the line locks, the arrow is in.
pub const HUSH: f64 = 1.5;
pub const THUNK: f64 = 2.0;
/// The same for a snap shot: an enemy that keeps taking it by the collar while it aims gets its next arrows in one beat.
const SNAP: f64 = 1.0;
/// How many of its next shots are snap shots after it was grabbed out of one, and at most.
const RATTLED: (i64, i64) = (2, 4);
/// Beats from the plant until it pulls the arrow out of an enemy that is nailed, when it sets out to do it, and beats the
/// two then fly apart.
const PULL: f64 = 4.0;
const SET_OUT: f64 = 2.75;
const APART: f64 = 0.75;
/// Beats from the plant after a miss: it has seen it, it is there, it is out, it is over.
const SEEN: f64 = 3.0;
const THERE: f64 = 4.5;
const OUT: f64 = 6.0;
const MISSED: f64 = 6.75;
/// How far it likes to stand from the enemy when it plants, and the least distance in the picture (pixels: the bow and
/// the arrow on it have to fit between the two).
const STAND: f64 = 3.4;
const ROOM: f64 = 90.0;
/// The nearest shot: closer than that it uses the wood.
const NEAR: f64 = 1.9;
const WOOD_REACH: f64 = 2.2;
/// How often an enemy within its reach gets the wood instead of an arrow, and how far it can hop.
const WOODEN: f64 = 0.4;
const HOP: f64 = 3.2;
/// How fast an arrow is (ring units a second), and how far in front of the Cello its point is on the drawn bow.
const ARROW: f64 = 16.0;
const POINT: f64 = 2.7;
/// How far off the line the enemy may be.
const WIDE: f64 = 0.8;
/// How fast the enemy is while the bow is on it, by the fruit.
const HOLD: [f64; 4] = [0.35, 0.3, 0.28, 0.3];
/// How far an arrow takes the enemy (its own dice), and how fast.
const CARRY: (f64, f64) = (1.2, 3.2);
const CARRY_SPEED: f64 = 10.0;
/// A hit on it of this size while it draws lets the arrow go up, once in so many arrows.
const JOLT: f64 = 3.0;
const UP_EVERY: i64 = 3;
/// The share of a knock it takes with its spike in the floor.
const SPIKED: f64 = 0.4;
/// How far behind the enemy it hangs on the arrow, and how fast it runs after it.
const TAIL: f64 = 1.65;
const CHASE: f64 = 7.0;
/// An enemy that moves further than this in a step has changed places.
const JUMP: f64 = 1.2;
/// Arrows between two of its earned specials.
const BETWEEN: i64 = 2;
/// The one it shoots with a scarf round its glass.
const BLIND: i64 = 6;
/// An enemy that was let go catches up with a move of its own no faster than this, for so long.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
const DAZE: f64 = 0.05;

/// What it is doing.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    /// It walks to its next line.
    #[default]
    Walk,
    /// The spike is in, the bow opens. `u`: the way of the shot, once it is locked. `late`: beats it has waited.
    Draw {
        t0: f64,
        hit: f64,
        u: Option<V2>,
        loosed: bool,
        late: i64,
        /// The hop it lands from, spike first, on the beat `t0`: from where, to where.
        hop: Option<(V2, V2)>,
    },
    /// The arrow takes the enemy along, from when to when, from where to where.
    Carry {
        t0: f64,
        zero: f64,
        t1: f64,
        from: V2,
        to: V2,
        u: V2,
        nailed: bool,
    },
    /// The enemy hangs on the ropes until `pull`. `from`: where the Cello set out.
    Nailed {
        zero: f64,
        pull: f64,
        at: V2,
        u: V2,
        from: Option<(V2, f64)>,
        ticks: i64,
    },
    /// The enemy runs about with the arrow in it. `u`: the way the arrow points.
    Runaway {
        zero: f64,
        pull: f64,
        u: V2,
        caught: bool,
        leap: Option<(V2, f64)>,
        ticks: i64,
    },
    /// The arrow is out, and it flies backwards with it.
    Pop { t0: f64, t1: f64, from: V2, to: V2 },
    /// The arrow is in the floor or in the ropes at `at`.
    Miss {
        zero: f64,
        at: V2,
        from: Option<V2>,
        heaves: i64,
        back: V2,
    },
    /// The wood of the bow.
    Wood { t0: f64, from: V2, u: V2, knocks: i64 },
    /// The arrow is up there. `own`: it comes down on the Cello.
    Up { land: f64, own: bool, lock: Option<V2> },
}

impl Mode {
    /// Its number in `ce_pose` (10 to 12 are its specials).
    fn code(&self, hush: bool) -> i64 {
        match self {
            Mode::Walk => 0,
            Mode::Draw { loosed: true, .. } => 3,
            Mode::Draw { .. } => 1 + i64::from(hush),
            Mode::Carry { .. } | Mode::Nailed { .. } => 4,
            Mode::Runaway { .. } => 5,
            Mode::Pop { .. } => 6,
            Mode::Miss { .. } => 7,
            Mode::Wood { .. } => 8,
            Mode::Up { .. } => 9,
        }
    }
}

/// What the enemy does, as far as it is the Cello's work: the numbers of `ce_pose`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Foe {
    #[default]
    Own = 0,
    /// Told to hold still.
    Slowed = 1,
    /// It flies on the arrow.
    Carried = 2,
    Nailed = 3,
    /// It runs about with the arrow in it.
    Stuck = 4,
    /// In love, on its way to the post.
    Skips = 5,
    /// Slapped back by it.
    Slapped = 6,
    /// Over the corner and out of the ring.
    Outside = 7,
    /// Flat: rolled out by the bow, or under the apple.
    Flat = 8,
    /// It bows.
    Bows = 9,
    /// It stands up, proud.
    Proud = 10,
    /// It hops about, unhurt.
    Relieved = 11,
    /// It flies off a blow.
    Thrown = 12,
    /// It climbs back into the ring.
    Climbs = 13,
}

/// Its specials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Love,
    Bow,
    Last,
}

/// Whoever it carries: where, and whether its weapon sleeps.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    whole: bool,
}

/// What a CELLO in its second form remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat, and the last beat it has looked at.
    zero: Option<f64>,
    kb: i64,
    mode: Mode,
    /// Arrows loosed at the fruit, fruit hit, pulls so far.
    tries: i64,
    hits: i64,
    pulls: i64,
    /// After its low special the fruit is a cherry.
    cherry: bool,
    /// The earliest beat's time it plants again, and strong beats it has let pass.
    t_free: f64,
    refused: i64,
    waited: i64,
    /// So many snap shots are left ([`RATTLED`]).
    rattled: i64,
    /// Whether the last thing it did was the wood; nails in a row; the arrow count at which one may go up again.
    wooden: bool,
    nails: i64,
    up_from: i64,
    /// Where it walks to, until when that stands, and its dice for this walk.
    spot: Option<V2>,
    t_spot: f64,
    mood: f64,
    /// What it carries: the enemy, itself; where the enemy it let go was, until when that matters.
    foe: Option<Pin>,
    me: Option<Pin>,
    leash: Option<(V2, f64)>,
    /// For the picture.
    foe_does: Foe,
    foe_z: f64,
    me_z: f64,
    open: f64,
    th: f64,
    arrow: (i64, V2, f64),
    t_pose: f64,
    /// How many of the fight's events it has read, and where the enemy was a step ago.
    seen: usize,
    foe_was: V2,
    /// Arrows a next earned special waits for, the last of the two, and the one under way.
    owed: i64,
    earned: Option<Special>,
    love: Option<love::Love>,
    bow: Option<bow::Bow>,
    last: Option<last::Last>,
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

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Fast at first, slow at the end.
fn ease_out(u: f64) -> f64 {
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

/// How long `v` is in the picture, in pixels.
fn pixels(v: V2) -> f64 {
    let (x, y) = (36.0 * geom::dot(v, U2), 31.0 * geom::dot(v, D2));
    geom::norm([x, y])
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

/// Whether fighter `k` is a CELLO in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == "CELLO"
}

/// Which fruit sits on the enemy's head when it draws for its next arrow: every second arrow a bigger one.
fn fruit(s: &State) -> i64 {
    if s.cherry { 3 } else { (s.tries / 2).min(2) }
}

/// Whether something has hold of fighter `o` that nothing may take it from.
fn gripped(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.held || b.grabbed || b.pinned || gone(f, o) || b.strut.is_some()
}

/// Whether nothing can hit fighter `o` where it is.
fn gone(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    rewinding(f, o) || b.shadow > 0.0 || b.smashed > 0.0 || b.swan.is_some() || b.dive.is_some()
}

/// Whether its own weapon moves fighter `o`'s feet.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether fighter `o` can be taken hold of by CELLO `k`.
fn free(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    !gripped(f, o) && (!f.balls[o].carried || f.brain.cello[k].foe.is_some())
}

/// Whether an arrow does not take fighter `o` along: a bass that walks, a drum that rolls, or one in the middle of a move
/// of its own that takes its body along.
fn heavy_feet(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.walking || b.walker || b.rolling || b.march.is_some() || super::glockenspiel::moving(f, o)
}

/// Whether something has hold of the Cello `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held
        || b.grabbed
        || b.pinned
        || b.smashed > 0.0
        || rewinding(f, k)
        || (b.carried && f.brain.cello[k].me.is_none())
}

/// Whether enemy `o` is already reaching for the Cello: a breath being drawn, a rush, a hold.
fn reaching(f: &Fight, o: usize) -> bool {
    f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Enemy `o` lets go of whatever its arms hold, or reach for.
fn hands_off(f: &mut Fight, o: usize) {
    if f.grapple.gr[o].is_some() {
        grapple::release(f, o, "arrow");
    }
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it meanwhile, its weapon moves its feet,
/// and sleeps with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let loose = footloose(f, 1 - k);
    let b = &mut f.balls[1 - k];
    let was = f.brain.cello[k].foe;
    let whole = was.is_some_and(|q| q.whole || geom::norm(geom::sub(b.p, q.p)) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.cello[k].foe = Some(Pin { p, whole });
}

/// Takes the enemy and puts its weapon to sleep too.
fn take_whole(f: &mut Fight, k: usize, p: V2) {
    let b = &mut f.balls[1 - k];
    b.carried = true;
    b.p = p;
    f.brain.cello[k].foe = Some(Pin { p, whole: true });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.cello[k];
    s.foe_z = 0.0;
    s.foe_does = Foe::Own;
    if s.foe.take().is_none() {
        return;
    }
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts the Cello itself at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    let p = inside(p, f.rules.a - radius(f, k));
    f.brain.cello[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// The Cello is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.cello[k];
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

/// After every step's weapons: whoever a CELLO carries is where it carries it, inside the ropes as they are now.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.cello[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.cello[k].foe.is_none() && !gripped(f, 1 - k);
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.cello[k].leash = on.then_some((to, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.cello[k];
            let Some(mut pin) = (if own { s.me } else { s.foe }) else {
                continue;
            };
            let lim = f.rules.a - radius(f, b);
            let ball = &mut f.balls[b];
            if !own && geom::norm(geom::sub(ball.p, pin.p)) > 1e-6 {
                pin.whole = true;
            }
            pin.p = inside(pin.p, lim);
            ball.p = pin.p;
            let n = geom::norm(ball.v);
            if n > 1e-9 {
                ball.v = geom::scale(ball.v, 1e-3 / n);
            }
            if pin.whole && !own {
                ball.stun = ball.stun.max(DAZE);
            }
            let s = &mut f.brain.cello[k];
            if own {
                s.me = Some(pin);
            } else {
                s.foe = Some(pin);
            }
        }
    }
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.cello[k].ready {
        return;
    }
    let seen = f.events.len();
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let mood = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.cello[k];
    s.ready = true;
    s.mood = mood;
    s.seen = seen;
    s.kb = -1;
    s.t_pose = -1.0;
    s.th = angle(geom::sub(foe, me));
    s.foe_was = foe;
    s.up_from = 1;
}

/// The fighter's beat: the bars count from the fight's first.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.cello[k].zero.get_or_insert(zero);
}

/// The time of beat `kb` of the fight.
fn time_of(f: &Fight, k: usize, kb: i64) -> f64 {
    f.brain.cello[k].zero.unwrap_or(0.0) + kb as f64 * f.rules.beat
}

/// The beat that is half a beat away, when the fight has just come to that half.
fn next_beat(f: &mut Fight, k: usize) -> Option<i64> {
    let zero = f.brain.cello[k].zero?;
    let kb = ((f.t - zero) / f.rules.beat + 0.5 + 1e-6).floor() as i64;
    let s = &mut f.brain.cello[k];
    let new = kb > s.kb;
    s.kb = s.kb.max(kb);
    new.then_some(kb)
}

/// How hard a hit comes out: its own dice, or every fight of a pair ends much alike.
fn sway(f: &mut Fight, by: f64) -> f64 {
    1.0 + f.rng.uniform(-by, by)
}

/// A blow of its own at `p`: the engine's knock and rope slam for a heavy hit are not wanted, the move throws the enemy
/// itself. `spare`: it cannot take the last of the enemy's health (the joke is finished first).
fn blow(f: &mut Fight, k: usize, dmg: f64, how: &str, p: V2, spare: bool) -> bool {
    let o = 1 - k;
    let mut dmg = dmg * TUNE;
    if spare {
        let b = &f.balls[o];
        let scale =
            f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
        if scale > 1e-9 {
            dmg = dmg.min((b.hp - 0.4) / scale);
        }
        if dmg <= 0.0 {
            return true;
        }
    }
    let (v, boost) = (f.balls[o].v, f.balls[o].boost);
    let landed = f.damage(k, o, dmg, how, p, 0);
    let t = f.t;
    let pace = &mut f.brain.pacing;
    pace.slam_armed[o] = false;
    pace.t_slam[o] = t;
    pace.t_flown[o] = t;
    f.balls[o].v = v;
    f.balls[o].boost = boost;
    landed
}

/// The damage the Cello took since it last looked: all of it, and the biggest single hit.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.cello[k].seen.min(f.events.len());
    let most = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .fold(0.0, f64::max);
    f.brain.cello[k].seen = f.events.len();
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * FRAIL;
    if scale > 1e-9 { most / scale } else { most }
}

/// The share of a knock fighter `k` takes: less with its spike in the floor.
pub fn steady(f: &Fight, k: usize) -> f64 {
    if on(f, k) && matches!(f.brain.cello[k].mode, Mode::Draw { .. }) {
        SPIKED
    } else {
        1.0
    }
}

/// Whether one of its specials is under way.
pub fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.cello[k];
    s.love.is_some() || s.bow.is_some() || s.last.is_some()
}

/// Whether it walks: no shot and no special under way.
fn idle(f: &Fight, k: usize) -> bool {
    matches!(f.brain.cello[k].mode, Mode::Walk) && !busy(f, k)
}

/// Whether CELLO `k` has its enemy on its arrow or in a special: the enemy's own specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    on(f, k) && (f.brain.cello[k].foe.is_some() || busy(f, k))
}

/// Which special an ability is, for this form.
fn special_of(kind: &AbilityKind) -> Option<Special> {
    match kind {
        AbilityKind::Vibrato => Some(Special::Love),
        AbilityKind::Prelude => Some(Special::Bow),
        AbilityKind::Swan => Some(Special::Last),
        _ => None,
    }
}

/// The beat of its bar at the fight's time, when it is on one.
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    let zero = f.brain.cello[k].zero?;
    Some((((f.t - zero) / f.rules.beat).round() as i64).rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid.
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.cello[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether special `sp` cannot go now, whatever the beat: the Cello is not free, the enemy cannot be taken hold of, or
/// the ring is too small (SOPRILLO SAX's SMALL WORLD).
fn cannot(f: &Fight, k: usize, sp: Special) -> bool {
    let s = &f.brain.cello[k];
    lost(f, k)
        || f.balls[k].carried
        || stunned(f, k)
        || f.rules.a < 2.9
        || !free(f, k)
        || reaching(f, 1 - k)
        || super::glockenspiel::moving(f, 1 - k)
        || (sp != Special::Last && s.tries < s.owed)
}

/// The beats of the bar on which special `sp` starts.
fn starts(sp: Special) -> &'static [i64] {
    match sp {
        Special::Love => &love::STARTS,
        Special::Bow => &bow::STARTS,
        Special::Last => &last::STARTS,
    }
}

/// Whether its special `ab` cannot start now ([`crate::abilities::in_the_way`]).
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = special_of(&ab.kind) else {
        return false;
    };
    !idle(f, k)
        || cannot(f, k, sp)
        || beat_of_bar(f, k).is_none_or(|b| !starts(sp).contains(&b))
        || (sp != Special::Last && next_of_two(f, k).is_some_and(|n| n != sp))
}

/// When both earned specials wait they take turns: which one is next.
fn next_of_two(f: &Fight, k: usize) -> Option<Special> {
    let both = f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-6 >= r));
    both.then(|| {
        if f.brain.cello[k].earned == Some(Special::Love) {
            Special::Bow
        } else {
            Special::Love
        }
    })
}

/// The special that waits for its moment, if one does.
fn due(f: &Fight, k: usize) -> Option<Special> {
    let b = &f.balls[k];
    if !b.low_done && b.hp < f.rules.low_hp {
        return Some(Special::Last);
    }
    if f.brain.cello[k].tries < f.brain.cello[k].owed {
        return None;
    }
    next_of_two(f, k).or_else(|| {
        let at = |i: usize| b.ready[i].is_some_and(|r| f.t + 1e-6 >= r);
        if at(0) {
            Some(Special::Love)
        } else if at(1) {
            Some(Special::Bow)
        } else {
            None
        }
    })
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && special_of(kind).is_some()
}

/// `fire`'s branch for this form: starts the special, and says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(sp) = special_of(&ab.kind) else {
        return false;
    };
    ready(f, k);
    let zero = (f.t / f.rules.beat).round() * f.rules.beat;
    f.brain.cello[k].zero.get_or_insert(zero);
    if !idle(f, k) || lost(f, k) {
        return true;
    }
    let s = &mut f.brain.cello[k];
    s.owed = s.tries + BETWEEN;
    s.waited = 0;
    s.wooden = false;
    s.arrow.0 = 0;
    if sp != Special::Last {
        s.earned = Some(sp);
    }
    match sp {
        Special::Love => love::start(f, k),
        Special::Bow => bow::start(f, k),
        Special::Last => last::start(f, k),
    }
    true
}

// ------------------------------------------------------------------ the standard attack

/// It is over: it walks to its next line, and plants again `rest` beats from now at the earliest.
fn over(f: &mut Fight, k: usize, rest: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let mood = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.cello[k];
    s.mode = Mode::Walk;
    s.mood = mood;
    s.spot = None;
    s.t_spot = 0.0;
    s.refused = 0;
    s.t_free = t + rest * beat;
    s.arrow.0 = 0;
}

/// Something broke the shot off: whoever it held is free, and the arrow is back.
fn broken(f: &mut Fight, k: usize, why: i64) {
    let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    release(f, k, way, 0.0);
    set_down(f, k);
    over(f, k, 0.5);
    f.ev("ce_off", k as i64, vec![iv(why)]);
}

/// Half a beat before beats 1 and 3 of a bar, while it walks: the wood, or the hop into its next shot.
fn gate(f: &mut Fight, k: usize, kb: i64) {
    let t0 = time_of(f, k, kb);
    let s = &f.brain.cello[k];
    let strong = kb.rem_euclid(2) == 0 || s.rattled > 0;
    if kb < 2 || !strong || !idle(f, k) || t0 + 1e-6 < s.t_free || lost(f, k) || stunned(f, k) {
        return;
    }
    if let Some(sp) = due(f, k)
        && !cannot(f, k, sp)
        && s.waited < 2
    {
        // it starts on this beat, or on the next strong one
        f.brain.cello[k].waited += 1;
        return;
    }
    // it flies off a blow: it lands on its spike the next time
    if f.balls[k].boost > super::STAGGER && s.refused == 0 {
        f.brain.cello[k].refused += 1;
        return;
    }
    let to = line(f, k);
    let d = geom::norm(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let tight = geom::norm(geom::sub(to, ahead(f, k, 0.5 * f.rules.beat))) < NEAR;
    let near = d < WOOD_REACH && !f.brain.cello[k].wooden && !gone(f, 1 - k);
    if near && (tight || f.rng.uniform(0.0, 1.0) < WOODEN) {
        wood(f, k, t0);
    } else {
        plant(f, k, t0, to);
    }
}

/// Where it hops to for a shot at the next strong beat: far enough off for the bow, a rope a short flight behind the
/// enemy, not into the ropes itself, and no further than it can hop.
fn line(f: &Fight, k: usize) -> V2 {
    let s = &f.brain.cello[k];
    let (me, foe) = (f.balls[k].p, ahead(f, k, 0.5 * f.rules.beat));
    let (lim, foe_lim) = (f.rules.a - radius(f, k), f.rules.a - radius(f, 1 - k));
    let away = geom::sub(me, foe);
    let a0 = if geom::norm(away) > 0.2 { angle(away) } else { s.th + PI };
    let mut best: Option<(f64, V2)> = None;
    for i in -12..=12_i32 {
        let u = dirv(a0 + geom::radians(12.0) * f64::from(i));
        for len in [STAND, STAND + 0.5] {
            let p = geom::add(foe, geom::scale(u, len));
            let way = geom::sub(p, me);
            let n = geom::norm(way);
            let p = if n > HOP {
                geom::add(me, geom::scale(way, HOP / n))
            } else {
                p
            };
            let q = inside(p, lim);
            let gap = geom::sub(foe, q);
            let d = geom::norm(gap);
            let room = to_rope(foe, unit(gap), foe_lim);
            let cost = 2.6 * (STAND - d).max(0.0)
                + 0.04 * (ROOM - pixels(gap)).max(0.0)
                + 0.6 * ((0.4 - room).max(0.0) + (room - 2.0).max(0.0))
                + 0.15 * geom::norm(geom::sub(q, me));
            if best.is_none_or(|(b, _)| cost < b - 1e-12) {
                best = Some((cost, q));
            }
        }
    }
    best.map_or(me, |(_, p)| p)
}

/// It hops to `to` and lands on the beat `t0`, spike first; the bow opens.
fn plant(f: &mut Fight, k: usize, t0: f64, to: V2) {
    let beat = f.rules.beat;
    let from = f.balls[k].p;
    let s = &mut f.brain.cello[k];
    let fr = fruit(s);
    let hit = t0 + if s.rattled > 0 { SNAP } else { THUNK } * beat;
    s.wooden = false;
    s.waited = 0;
    s.refused = 0;
    s.mode = Mode::Draw {
        t0,
        hit,
        u: None,
        loosed: false,
        late: 0,
        hop: Some((from, to)),
    };
    let n = s.tries + 1;
    f.balls[k].boost = 0.0;
    f.ev(
        "ce_plant",
        k as i64,
        vec![
            fv(t0),
            fv(to[0]),
            fv(to[1]),
            iv(n),
            iv(fr),
            fv(hit - (THUNK - HUSH) * beat),
            fv(hit),
            bv(n == BLIND),
        ],
    );
}

/// The enemy is told to hold still: it is slowed for as long as the bow is on it.
fn slowed(f: &mut Fight, o: usize, mult: f64) {
    let dt = f.rules.dt;
    let b = &mut f.balls[o];
    b.slow_mult = if b.slow > 1e-9 { b.slow_mult.min(mult) } else { mult };
    b.slow = b.slow.max(2.0 * dt);
}

/// Where the enemy will be `secs` from now, for the arrow: inside the ropes.
fn ahead(f: &Fight, k: usize, secs: f64) -> V2 {
    let o = 1 - k;
    let lim = f.rules.a - radius(f, o);
    if let Some(h) = f.tiptoe.hop[o]
        && f.balls[o].air
    {
        return inside(h.p1, lim);
    }
    let me = f.balls[k].p;
    inside(geom::add(f.balls[o].p, super::lead(f, me, o, secs)), lim)
}

/// The bow is drawn: it creeps back from an enemy that comes, the line locks, the arrow goes.
fn draw(f: &mut Fight, k: usize, jolt: f64) {
    let Mode::Draw {
        t0,
        mut hit,
        mut u,
        mut loosed,
        mut late,
        hop,
    } = f.brain.cello[k].mode
    else {
        return;
    };
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let fr = fruit(&f.brain.cello[k]);
    if let Some((from, to)) = hop {
        let q = clamp(1.0 - (t0 - t) / (0.5 * beat), 0.0, 1.0);
        let far = geom::norm(geom::sub(to, from));
        f.brain.cello[k].me_z = (0.25 + 0.2 * far) * dmath::sin(PI * q);
        carry_me(f, k, lerp(from, to, q));
        if q < 1.0 {
            return;
        }
        set_down(f, k);
        if let Mode::Draw { hop, .. } = &mut f.brain.cello[k].mode {
            *hop = None;
        }
    }
    if jolt >= JOLT && !loosed && t > t0 + 0.3 * beat && f.brain.cello[k].tries >= f.brain.cello[k].up_from {
        up(f, k);
        return;
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    // an enemy that has just changed places, one that cannot be hit now, or a daze: the arrow waits a beat, twice at most
    let jumped = geom::norm(geom::sub(foe, f.brain.cello[k].foe_was)) > JUMP;
    if !loosed && late < 2 && t > hit - 0.6 * beat && (jumped || gone(f, o) || stunned(f, k)) {
        late += 1;
        hit += beat;
        u = None;
    } else if !loosed && stunned(f, k) && t > hit - 0.2 * beat {
        broken(f, k, 0);
        return;
    }
    // in the half beat of nothing it hardly moves at all
    slowed(f, o, HOLD[fr as usize] * if u.is_some() { 0.45 } else { 1.0 });
    f.brain.cello[k].foe_does = Foe::Slowed;
    if u.is_none() {
        let gap = geom::sub(foe, me);
        let d = geom::norm(gap);
        // it keeps its distance, as far as the ropes let it
        let back = clamp(3.0 * (STAND - 0.2 - d), 0.0, 1.7);
        if back > 0.0 && d > 1e-6 && !stunned(f, k) {
            let lim = f.rules.a - radius(f, k);
            f.balls[k].p = inside(geom::sub(me, geom::scale(gap, back * dt / d)), lim);
        }
        if t + 1e-9 >= hit - (THUNK - HUSH) * beat {
            let at = ahead(f, k, hit - t);
            let me = f.balls[k].p;
            let to = geom::sub(at, me);
            let way = if geom::norm(to) > 0.2 {
                unit(to)
            } else {
                dirv(f.brain.cello[k].th)
            };
            u = Some(way);
            f.ev(
                "ce_lock",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(way[0]), fv(way[1]), fv(hit)],
            );
            let shape = Shape::Line {
                p0: me,
                u: way,
                len: 2.0 * f.rules.a,
                half: 0.3,
            };
            tells::publish(f, k, shape, hit);
        }
    }
    if !loosed && u.is_some() && footloose(f, o) && geom::norm(geom::sub(foe, me)) > 0.2 {
        // one that swings on its own weapon has no line of its own: the bow follows it
        u = Some(unit(geom::sub(foe, f.balls[k].p)));
    }
    if let Some(way) = u {
        let me = f.balls[k].p;
        let far = (geom::dot(geom::sub(f.balls[o].p, me), way) - radius(f, o) - POINT).max(0.0);
        if !loosed && t + 1e-9 >= hit - (far / ARROW).min(0.4 * beat) {
            loosed = true;
            f.brain.cello[k].tries += 1;
            let left = &mut f.brain.cello[k].rattled;
            *left = (*left - 1).max(0);
            let n = f.brain.cello[k].tries;
            f.ev(
                "ce_loose",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(way[0]), fv(way[1]), fv(hit), iv(n)],
            );
        }
        if t + 1e-9 >= hit {
            // whatever was late, the rest counts from two beats before the hit
            strike(f, k, hit - THUNK * beat, way, fr);
            return;
        }
    }
    f.brain.cello[k].mode = Mode::Draw {
        t0,
        hit,
        u,
        loosed,
        late,
        hop: None,
    };
}

/// The arrow is where the enemy should be.
fn strike(f: &mut Fight, k: usize, zero: f64, u: V2, fr: i64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let rel = geom::sub(foe, me);
    let (along, off) = (geom::dot(rel, u), geom::dot(rel, super::perp(u)).abs());
    f.brain.cello[k].foe_does = Foe::Own;
    // the shot throws it back: its spike slips
    f.balls[k].walker = false;
    let shield = f.balls[o].shield > 0.0;
    if off > WIDE || along < 0.0 || gone(f, o) {
        miss(f, k, zero, u, foe);
        return;
    }
    let dmg = DMG_ARROW * sway(f, SWAY);
    if !blow(f, k, dmg, "arrow", foe, false) {
        if shield {
            f.ev("ce_blocked", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
        miss(f, k, zero, u, geom::sub(foe, geom::scale(u, 1.2)));
        return;
    }
    let n = f.brain.cello[k].tries;
    let lim = f.rules.a - radius(f, o);
    let room = to_rope(foe, u, lim);
    let mut c = f.rng.uniform(CARRY.0, CARRY.1) + 0.2 * fr.min(2) as f64;
    if f.brain.cello[k].nails >= 3 && room > 0.8 {
        c = 0.6 * room;
    }
    let light = free(f, k) && !heavy_feet(f, o);
    let nailed = light && c >= room;
    let to = if light {
        geom::add(foe, geom::scale(u, c.min(room)))
    } else {
        foe
    };
    let t1 = if light {
        t + (c.min(room) / CARRY_SPEED).max(0.12)
    } else {
        t
    };
    f.ev(
        "ce_thunk",
        k as i64,
        vec![
            fv(foe[0]),
            fv(foe[1]),
            fv(u[0]),
            fv(u[1]),
            fv(to[0]),
            fv(to[1]),
            fv(t1),
            bv(nailed),
            iv(n),
            iv(fr),
        ],
    );
    if f.winner.is_some() {
        return;
    }
    let s = &mut f.brain.cello[k];
    s.nails = if nailed { s.nails + 1 } else { 0 };
    // it skids back on its spike
    let (v, b) = (f.rules.v, &mut f.balls[k]);
    b.v = geom::scale(u, -v);
    b.boost = 0.4;
    if light {
        hands_off(f, o);
        f.balls[o].boost = 0.0;
        take(f, k, foe);
        f.brain.cello[k].foe_does = Foe::Carried;
        f.brain.cello[k].mode = Mode::Carry {
            t0: t,
            zero,
            t1,
            from: foe,
            to,
            u,
            nailed,
        };
    } else {
        runaway(f, k, zero, u, beat);
    }
}

/// The enemy runs about with the arrow in it.
fn runaway(f: &mut Fight, k: usize, zero: f64, u: V2, beat: f64) {
    let long = f.rng.uniform(0.0, 1.0) < 0.35;
    let s = &mut f.brain.cello[k];
    s.foe_does = Foe::Stuck;
    s.mode = Mode::Runaway {
        zero,
        pull: zero + if long { 6.0 } else { 5.0 } * beat,
        u,
        caught: false,
        leap: None,
        ticks: 0,
    };
}

/// The enemy flies on the arrow.
fn carried(f: &mut Fight, k: usize) {
    let Mode::Carry {
        t0,
        zero,
        t1,
        from,
        to,
        u,
        nailed,
    } = f.brain.cello[k].mode
    else {
        return;
    };
    let (t, beat) = (f.t, f.rules.beat);
    let q = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
    take(f, k, lerp(from, to, q * (1.4 - 0.4 * q)));
    if t + 1e-9 < t1 {
        return;
    }
    if nailed {
        // as far away as it is now, it may need a beat more to get there
        let way = geom::norm(geom::sub(to, f.balls[k].p));
        let late = way - 1.25 > 7.5 * (PULL - 0.35 - SET_OUT) * beat;
        let pull = zero + (PULL + if late { 1.0 } else { 0.0 }) * beat;
        let dmg = DMG_NAIL * sway(f, SWAY);
        blow(f, k, dmg, "nail", to, false);
        f.ev(
            "ce_nail",
            k as i64,
            vec![fv(to[0]), fv(to[1]), fv(u[0]), fv(u[1]), fv(pull)],
        );
        let s = &mut f.brain.cello[k];
        s.foe_does = Foe::Nailed;
        s.mode = Mode::Nailed {
            zero,
            pull,
            at: to,
            u,
            from: None,
            ticks: 0,
        };
    } else {
        release(f, k, u, 0.5);
        runaway(f, k, zero, u, beat);
    }
}

/// It hangs on the ropes: the arrow quivers, and the Cello comes for it.
fn nailed(f: &mut Fight, k: usize) {
    let Mode::Nailed {
        zero,
        pull,
        at,
        u,
        mut from,
        mut ticks,
    } = f.brain.cello[k].mode
    else {
        return;
    };
    let (t, beat) = (f.t, f.rules.beat);
    take(f, k, at);
    let tick = pull - (1.0 - 0.5 * ticks as f64) * beat;
    if ticks < 2 && t + 1e-9 >= tick {
        ticks += 1;
        blow(f, k, DMG_QUIVER, "quiver", at, true);
        f.ev("ce_tick", k as i64, vec![fv(at[0]), fv(at[1]), iv(1)]);
    }
    if t + 1e-9 >= zero + SET_OUT * beat && !stunned(f, k) {
        let me = f.balls[k].p;
        let (p0, ts) = *from.get_or_insert((me, t));
        let q = clamp((t - ts) / (pull - 0.35 * beat - ts).max(0.05), 0.0, 1.0);
        let to = geom::sub(at, geom::scale(u, 1.27));
        f.brain.cello[k].me_z = 0.12 * dmath::sin(PI * q * 5.0).abs();
        carry_me(f, k, lerp(p0, to, smooth(q)));
    }
    f.brain.cello[k].mode = Mode::Nailed {
        zero,
        pull,
        at,
        u,
        from,
        ticks,
    };
    if t + 1e-9 >= pull {
        pop(f, k, at, u, true);
    }
}

/// The enemy runs, and the Cello after it, until it has the arrow's end and hangs on.
fn runs(f: &mut Fight, k: usize) {
    let Mode::Runaway {
        zero,
        pull,
        mut u,
        mut caught,
        mut leap,
        mut ticks,
    } = f.brain.cello[k].mode
    else {
        return;
    };
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if gone(f, o) {
        // it is somewhere else: the arrow drops where it was
        miss(f, k, t - SEEN * beat, u, geom::sub(foe, geom::scale(u, 1.6)));
        return;
    }
    slowed(f, o, 0.7);
    if t + 1e-9 >= zero + (3.0 + ticks as f64) * beat && t + 0.5 * beat < pull {
        ticks += 1;
        blow(f, k, DMG_DRAG, "quiver", foe, true);
        f.ev("ce_tick", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(0)]);
    }
    if t + 1e-9 >= zero + (THUNK + 0.4) * beat {
        let gap = geom::sub(foe, me);
        let d = geom::norm(gap);
        let behind = geom::sub(foe, geom::scale(u, TAIL));
        if caught {
            // it is dragged along behind, like a trailer
            let way = if d > 1e-6 { geom::scale(gap, 1.0 / d) } else { u };
            u = way;
            carry_me(f, k, geom::sub(foe, geom::scale(way, TAIL)));
        } else if let Some((p0, ts)) = leap {
            let q = clamp((t - ts) / (0.45 * beat), 0.0, 1.0);
            f.brain.cello[k].me_z = 0.7 * dmath::sin(PI * q);
            carry_me(f, k, lerp(p0, behind, smooth(q)));
            caught = q >= 1.0;
        } else if t + 1e-9 >= pull - 0.95 * beat {
            leap = Some((me, t));
        } else {
            let to = geom::sub(behind, me);
            let n = geom::norm(to);
            let step = CHASE * dt;
            f.brain.cello[k].me_z = 0.12 * dmath::sin(PI * (t - zero) / beat * 4.0).abs();
            if n <= step {
                caught = true;
                carry_me(f, k, behind);
            } else {
                carry_me(f, k, geom::add(me, geom::scale(to, step / n)));
            }
        }
        if caught && f.brain.cello[k].me_z != 0.0 {
            f.brain.cello[k].me_z = 0.0;
            f.ev("ce_caught", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
    }
    f.brain.cello[k].mode = Mode::Runaway {
        zero,
        pull,
        u,
        caught,
        leap,
        ticks,
    };
    if t + 1e-9 >= pull {
        pop(f, k, f.balls[o].p, u, false);
    }
}

/// MINE!: the arrow comes out, and the two fly apart.
fn pop(f: &mut Fight, k: usize, at: V2, u: V2, nailed: bool) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let dmg = if nailed { DMG_MINE } else { DMG_MINE_RUN } * sway(f, SWAY);
    blow(f, k, dmg, "mine", at, false);
    let me = f.balls[k].p;
    // it lands where the next shot has its distance
    let lim = f.rules.a - radius(f, k);
    let back = angle(geom::scale(u, -1.0));
    let mut best: Option<(f64, V2)> = None;
    for i in -5..=5_i32 {
        for len in [2.0, 2.4, 2.8] {
            let p = geom::add(me, geom::scale(dirv(back + geom::radians(10.0) * f64::from(i)), len));
            let out = (p[0].abs().max(p[1].abs()) - lim).max(0.0);
            let far = geom::norm(geom::sub(p, at));
            let cost = (far - STAND).abs() + 4.0 * out + 0.03 * f64::from(i.abs());
            if best.is_none_or(|(b, _)| cost < b - 1e-12) {
                best = Some((cost, p));
            }
        }
    }
    let to = inside(best.map_or(me, |(_, p)| p), lim);
    let t1 = t + APART * beat;
    if nailed {
        // it peels off the ropes along them, to the side with more room
        let along = if at[0].abs() > at[1].abs() {
            [0.0, 1.0]
        } else {
            [1.0, 0.0]
        };
        let side = if geom::dot(along, at) > 0.0 { -1.0 } else { 1.0 };
        let way = geom::add(geom::scale(along, side), geom::scale(unit(geom::scale(at, -1.0)), 0.5));
        release(f, k, way, 0.3);
        let b = &mut f.balls[o];
        b.stun = b.stun.max(0.4 * beat);
    } else {
        f.brain.cello[k].foe_does = Foe::Own;
        if !gripped(f, o) && !footloose(f, o) {
            let v = f.rules.v;
            let b = &mut f.balls[o];
            b.v = geom::scale(unit(u), v);
            b.boost = b.boost.max(0.9);
        }
    }
    let s = &mut f.brain.cello[k];
    s.pulls += 1;
    s.mode = Mode::Pop {
        t0: t,
        t1,
        from: me,
        to,
    };
    let n = s.pulls;
    f.ev(
        "ce_pop",
        k as i64,
        vec![
            fv(at[0]),
            fv(at[1]),
            fv(u[0]),
            fv(u[1]),
            bv(nailed),
            fv(to[0]),
            fv(to[1]),
            fv(t1),
            iv(n),
        ],
    );
}

/// The arrow goes by. `foe`: where the fruit hangs.
fn miss(f: &mut Fight, k: usize, zero: f64, u: V2, foe: V2) {
    let (me, a) = (f.balls[k].p, f.rules.a);
    let past = geom::dot(geom::sub(foe, me), u).max(1.0) + 1.5;
    let edge = to_rope(me, u, a);
    let wall = past >= edge;
    let at = geom::add(me, geom::scale(u, past.min(edge)));
    release(f, k, u, 0.0);
    let s = &mut f.brain.cello[k];
    s.nails = 0;
    s.mode = Mode::Miss {
        zero,
        at,
        from: None,
        heaves: 0,
        back: geom::scale(u, -1.0),
    };
    let t = f.t;
    f.ev(
        "ce_miss",
        k as i64,
        vec![
            fv(foe[0]),
            fv(foe[1]),
            fv(u[0]),
            fv(u[1]),
            fv(at[0]),
            fv(at[1]),
            bv(wall),
            fv(t),
        ],
    );
}

/// It fetches the arrow from where it stuck.
fn fetch(f: &mut Fight, k: usize) {
    let Mode::Miss {
        zero,
        at,
        mut from,
        mut heaves,
        back,
    } = f.brain.cello[k].mode
    else {
        return;
    };
    let (t, beat) = (f.t, f.rules.beat);
    let since = (t - zero) / beat;
    let lim = f.rules.a - radius(f, k);
    let by = inside(geom::add(at, geom::scale(back, 0.95)), lim);
    if since >= SEEN && since < OUT {
        let me = f.balls[k].p;
        let p0 = *from.get_or_insert(me);
        let q = clamp((since - SEEN) / (THERE - SEEN), 0.0, 1.0);
        f.brain.cello[k].me_z = if q < 1.0 {
            0.12 * dmath::sin(PI * q * 6.0).abs()
        } else {
            0.0
        };
        carry_me(f, k, lerp(p0, by, smooth(q)));
        if heaves < 2 && since + 1e-9 >= THERE + 0.5 * (1 + heaves) as f64 {
            f.ev("ce_heave", k as i64, vec![iv(heaves), fv(at[0]), fv(at[1])]);
            heaves += 1;
        }
    }
    if since + 1e-9 >= OUT {
        if heaves < 3 {
            heaves = 3;
            f.ev("ce_heave", k as i64, vec![iv(2), fv(at[0]), fv(at[1])]);
        }
        let q = clamp((since - OUT) / (MISSED - OUT), 0.0, 1.0);
        let to = inside(geom::add(by, geom::scale(back, 1.2)), lim);
        f.brain.cello[k].me_z = 0.6 * dmath::sin(PI * q);
        carry_me(f, k, lerp(by, to, q));
        if q >= 1.0 {
            set_down(f, k);
            over(f, k, 0.5);
            return;
        }
    }
    f.brain.cello[k].mode = Mode::Miss {
        zero,
        at,
        from,
        heaves,
        back,
    };
}

/// It flies back with its arrow.
fn popped(f: &mut Fight, k: usize) {
    let Mode::Pop { t0, t1, from, to } = f.brain.cello[k].mode else {
        return;
    };
    let q = clamp((f.t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
    f.brain.cello[k].me_z = 0.9 * dmath::sin(PI * q);
    carry_me(f, k, lerp(from, to, 1.0 - (1.0 - q) * (1.0 - q)));
    if q >= 1.0 {
        set_down(f, k);
        over(f, k, 0.2);
    }
}

/// The wood of the bow: two knocks on whoever stands too close, and a hop back.
fn wood(f: &mut Fight, k: usize, t0: f64) {
    let from = f.balls[k].p;
    let u = unit(geom::sub(f.balls[1 - k].p, from));
    let s = &mut f.brain.cello[k];
    s.wooden = true;
    s.refused = 0;
    s.mode = Mode::Wood { t0, from, u, knocks: 0 };
}

fn knocks(f: &mut Fight, k: usize) {
    let Mode::Wood {
        t0,
        from,
        u,
        mut knocks,
    } = f.brain.cello[k].mode
    else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let since = (t - t0) / beat;
    if since < 0.0 {
        // the stick goes up, and it goes along with the enemy
        let gap = geom::sub(f.balls[o].p, f.balls[k].p);
        let to = geom::sub(f.balls[o].p, geom::scale(unit(gap), 1.3));
        let step = geom::sub(to, f.balls[k].p);
        let n = geom::norm(step);
        let p = geom::add(
            f.balls[k].p,
            geom::scale(step, (CHASE * f.rules.dt / n.max(1e-6)).min(1.0)),
        );
        carry_me(f, k, p);
        let from = f.balls[k].p;
        f.brain.cello[k].mode = Mode::Wood {
            t0,
            from,
            u: unit(gap),
            knocks,
        };
        return;
    }
    if knocks < 2 && since + 1e-9 >= 0.5 * knocks as f64 {
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let gap = geom::sub(foe, me);
        let way = unit(gap);
        let near = geom::norm(gap) < WOOD_REACH;
        let dmg = DMG_WOOD[knocks as usize] * sway(f, 0.2);
        let hit = near && blow(f, k, dmg, "wood", foe, false);
        if hit {
            f.knock(o, way, if knocks == 0 { 0.3 } else { 0.75 });
        }
        f.ev(
            "ce_wood",
            k as i64,
            vec![iv(knocks), fv(foe[0]), fv(foe[1]), fv(way[0]), fv(way[1]), bv(hit)],
        );
        knocks += 1;
    }
    // a step in with each knock, and away
    let lunge = if since < 1.0 {
        let gap = geom::norm(geom::sub(f.balls[o].p, from));
        0.7 * (gap - 1.25).clamp(0.0, 0.8) * dmath::sin(PI * clamp(since, 0.0, 1.0)).max(0.0)
    } else {
        -0.9 * smooth((since - 1.0) / 0.5)
    };
    f.brain.cello[k].me_z = if since >= 1.0 {
        0.3 * dmath::sin(PI * clamp((since - 1.0) / 0.5, 0.0, 1.0))
    } else {
        0.0
    };
    carry_me(f, k, geom::add(from, geom::scale(u, lunge)));
    f.brain.cello[k].mode = Mode::Wood { t0, from, u, knocks };
    if since + 1e-9 >= 1.5 {
        set_down(f, k);
        over(f, k, 0.0);
    }
}

/// A solid hit: the arrow goes straight up.
fn up(f: &mut Fight, k: usize) {
    let beat = f.rules.beat;
    let own = f.rng.uniform(0.0, 1.0) < 0.25;
    let zero = f.brain.cello[k].zero.unwrap_or(0.0);
    // it comes down on a strong beat, two to four from now
    let now = (f.t - zero) / beat;
    let land = zero + (((now + 2.0) / 2.0).ceil() * 2.0) * beat;
    let p = f.balls[k].p;
    let s = &mut f.brain.cello[k];
    s.tries += 1;
    s.up_from = s.tries + UP_EVERY;
    s.foe_does = Foe::Own;
    s.nails = 0;
    s.mode = Mode::Up { land, own, lock: None };
    f.balls[k].walker = false;
    f.ev(
        "ce_up",
        k as i64,
        vec![fv(p[0]), fv(p[1]), fv(land), iv(i64::from(own))],
    );
}

/// The arrow is up there, and comes down.
fn falls(f: &mut Fight, k: usize) {
    let Mode::Up { land, own, mut lock } = f.brain.cello[k].mode else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let whom = if own { k } else { o };
    if lock.is_none() && t + 1e-9 >= land - 0.5 * beat {
        let p = if own { f.balls[k].p } else { ahead(f, k, land - t) };
        lock = Some(p);
        f.ev("ce_shadow", k as i64, vec![fv(p[0]), fv(p[1]), fv(land)]);
        if !own {
            tells::publish(f, k, Shape::Circle { c: p, r: 0.5 }, land);
        }
    }
    f.brain.cello[k].mode = Mode::Up { land, own, lock };
    if t + 1e-9 < land {
        return;
    }
    let at = lock.unwrap_or(f.balls[whom].p);
    let near = geom::norm(geom::sub(f.balls[whom].p, at)) < 1.0 && !gone(f, whom);
    let hit = if own {
        near
    } else {
        let dmg = DMG_DOWN * sway(f, SWAY);
        near && blow(f, k, dmg, "arrow_down", f.balls[o].p, false)
    };
    f.ev(
        "ce_down",
        k as i64,
        vec![fv(at[0]), fv(at[1]), iv(i64::from(own)), bv(hit)],
    );
    if f.winner.is_some() {
        return;
    }
    if own && hit {
        let b = &mut f.balls[k];
        b.stun = b.stun.max(0.5 * beat);
        over(f, k, 1.0);
    } else if hit {
        let way = unit(geom::sub(f.balls[o].p, f.balls[k].p));
        runaway(f, k, land - THUNK * beat, way, beat);
    } else {
        miss(f, k, land - THUNK * beat, [0.0, 0.0], at);
        // it stands in the floor where it came down
        let back = unit(geom::sub(f.balls[k].p, at));
        if let Mode::Miss {
            at: stuck, back: way, ..
        } = &mut f.brain.cello[k].mode
        {
            *stuck = at;
            *way = back;
        }
    }
}

/// What the standard attack does this step.
fn act(f: &mut Fight, k: usize, jolt: f64) {
    let o = 1 - k;
    let mode = f.brain.cello[k].mode;
    if matches!(mode, Mode::Walk) {
        return;
    }
    if lost(f, k) {
        if matches!(mode, Mode::Draw { .. }) {
            let s = &mut f.brain.cello[k];
            s.rattled = (s.rattled + RATTLED.0).min(RATTLED.1);
        }
        broken(f, k, 0);
        return;
    }
    if f.brain.cello[k].foe.is_some() && gripped(f, o) {
        // somebody else has it now: the arrow stays in it
        release(f, k, [0.0, 0.0], 0.0);
        broken(f, k, 1);
        return;
    }
    match mode {
        Mode::Walk => {}
        Mode::Draw { .. } => draw(f, k, jolt),
        Mode::Carry { .. } => carried(f, k),
        Mode::Nailed { .. } => nailed(f, k),
        Mode::Runaway { .. } => runs(f, k),
        Mode::Pop { .. } => popped(f, k),
        Mode::Miss { .. } => fetch(f, k),
        Mode::Wood { .. } => knocks(f, k),
        Mode::Up { .. } => falls(f, k),
    }
}

// ------------------------------------------------------------------ its step

/// How far its bow is open, and where its arrow is: its point and the way it points.
fn bow_and_arrow(f: &Fight, k: usize) -> (f64, (i64, V2, f64)) {
    let (t, beat) = (f.t, f.rules.beat);
    let s = &f.brain.cello[k];
    let (me, foe, r) = (f.balls[k].p, f.balls[1 - k].p, radius(f, 1 - k));
    let from = |u: V2| (geom::sub(foe, geom::scale(u, 0.35 * r)), angle(u));
    match s.mode {
        Mode::Walk => (0.0, (0, me, s.th)),
        Mode::Draw { t0, hit, u, loosed, .. } => {
            let full = hit - (THUNK - HUSH) * beat - t0;
            let q = clamp(HUSH * (t - t0 + 0.2 * beat) / (full + 0.2 * beat).max(1e-6), 0.0, HUSH);
            let open = if q < 0.5 {
                0.35 * smooth(q / 0.5)
            } else {
                0.35 + 0.65 * ease_out(q - 0.5)
            };
            let way = u.unwrap_or(dirv(s.th));
            let tip = geom::add(me, geom::scale(way, POINT));
            if loosed {
                let left = (hit - t).max(0.0) * ARROW;
                let p = geom::sub(foe, geom::scale(way, r + left));
                (0.35, (2, p, angle(way)))
            } else {
                (open.min(1.0), (1, tip, angle(way)))
            }
        }
        Mode::Carry { u, .. } | Mode::Nailed { u, .. } | Mode::Runaway { u, .. } => {
            let (p, a) = from(u);
            (0.35, (3, p, a))
        }
        Mode::Pop { .. } => (0.35, (6, me, s.th)),
        Mode::Miss { at, back, heaves, .. } => {
            let a = angle(geom::scale(back, -1.0));
            (0.35, (if heaves >= 3 { 6 } else { 4 }, at, a))
        }
        Mode::Wood { .. } => (0.0, (0, me, s.th)),
        Mode::Up { lock, .. } => (0.35, (5, lock.unwrap_or(foe), 0.0)),
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.cello[k].t_pose {
        return;
    }
    let (open, arrow) = bow_and_arrow(f, k);
    let beat = f.rules.beat;
    let s = &mut f.brain.cello[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let mode = if s.love.is_some() {
        10
    } else if s.bow.is_some() {
        11
    } else if s.last.is_some() {
        12
    } else {
        s.open = open;
        s.arrow = arrow;
        let hush = matches!(s.mode, Mode::Draw { hit, .. } if t + 1e-9 >= hit - (THUNK - HUSH) * beat);
        s.mode.code(hush)
    };
    let a = s.arrow;
    let data = vec![
        iv(mode),
        fv(s.th),
        fv(s.open),
        iv(a.0),
        fv(a.1[0]),
        fv(a.1[1]),
        fv(a.2),
        iv(s.foe_does as i64),
        fv(s.foe_z),
        fv(s.me_z),
        iv(fruit(s)),
        iv(s.hits),
        iv(s.tries),
    ];
    f.ev("ce_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = if f.brain.cello[k].last.is_some() {
        FRAIL * 0.1
    } else {
        FRAIL
    };
    let jolt = hurt(f, k);
    if f.winner.is_none() {
        if let Some(kb) = next_beat(f, k) {
            gate(f, k, kb);
        }
        love::step(f, k);
        bow::step(f, k);
        last::step(f, k);
        act(f, k, jolt);
    }
    // its spike is in the floor while it draws: nothing pushes it about
    f.balls[k].walker = matches!(f.brain.cello[k].mode, Mode::Draw { .. });
    let foe = f.balls[1 - k].p;
    let to = geom::sub(foe, f.balls[k].p);
    let s = &mut f.brain.cello[k];
    s.foe_was = foe;
    let look = match s.mode {
        Mode::Draw { u: Some(u), .. } => u,
        Mode::Nailed { u, .. } | Mode::Runaway { u, .. } => u,
        Mode::Miss { at, .. } => geom::sub(at, f.balls[k].p),
        _ => to,
    };
    if geom::norm(look) > 0.2 {
        let most = geom::radians(420.0) * dt;
        let turn = clamp(geom::wrap(angle(look) - s.th), -most, most);
        s.th += if matches!(s.mode, Mode::Draw { u: Some(_), .. }) {
            geom::wrap(angle(look) - s.th)
        } else {
            turn
        };
    }
    let th = s.th;
    f.balls[k].th = th.rem_euclid(dmath::TAU);
    pose(f, k);
}

/// The best place for its next shot: far enough off for the bow, a rope a short flight behind the enemy, off the ropes
/// itself, and not far to go.
fn spot(f: &Fight, k: usize, v: &View) -> V2 {
    let stand = STAND + 0.2 * f.brain.cello[k].mood;
    let mut best: Option<(f64, V2)> = None;
    for i in 0..24 {
        let u = dirv(f64::from(i) * PI / 12.0);
        let p = geom::sub(v.foe, geom::scale(u, stand));
        let out = (p[0].abs().max(p[1].abs()) - (v.lim - 0.35)).max(0.0);
        let q = inside(p, v.lim);
        let room = to_rope(v.foe, u, v.foe_lim);
        let px = pixels(geom::sub(v.foe, q));
        let cost = geom::norm(geom::sub(q, v.me))
            + 1.5 * out
            + 0.6 * ((0.5 - room).max(0.0) + (room - 2.2).max(0.0))
            + 0.05 * (100.0 - px).max(0.0);
        if best.is_none_or(|(b, _)| cost < b - 1e-12) {
            best = Some((cost, q));
        }
    }
    best.map_or(v.me, |(_, p)| p)
}

/// How it moves (`None`: the fighter is not one): to its next line, quick little steps.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    };
    if busy(f, k) {
        return Some(stand);
    }
    match f.brain.cello[k].mode {
        Mode::Walk => {
            if f.t + 1e-9 >= f.brain.cello[k].t_spot || f.brain.cello[k].spot.is_none() {
                let p = spot(f, k, v);
                let s = &mut f.brain.cello[k];
                s.spot = Some(p);
                s.t_spot = f.t + 0.25 * v.beat;
            }
            let s = &f.brain.cello[k];
            let gap = geom::sub(s.spot.unwrap_or(v.me), v.me);
            let d = geom::norm(gap);
            Some(Want {
                dir: if d > 0.05 { unit(gap) } else { v.u },
                pace: (1.35 + 0.1 * s.mood) * clamp(d / 0.5, 0.0, 1.0),
                turn: 900.0,
                accel: 14.0,
                ropes: true,
            })
        }
        Mode::Up { .. } => Some(blocks::keep(v, STAND, 1.3)),
        _ => Some(stand),
    }
}

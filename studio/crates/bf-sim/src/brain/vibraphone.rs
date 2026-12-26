//! VIBRAPHONE, a fighter born reworked (design `docs/studio/2026-12-22-vibraphone-design.md`): **THE SANDMAN**,
//! the calmest thing in the ring. It never chases: it puts the enemy to sleep and the enemy walks to it. Its standard
//! attack is **SLEEPWALK**: on beat 1 or 3 of a bar it lays a road of three to five bars under the enemy, one a 16th,
//! and flicks the nightcap off its second mallet at it. An enemy on any bar when the cap comes down is asleep: it hops
//! up the road, a bar an 8th, its feet playing the tune, to where the club waits. Half a beat, or a whole one, in which
//! nothing moves; then **SMACK**, the tune's missing last note, and it flies back over the bars into the ropes.
//!
//! There are three swings ([`Swing`]). The sleeper's feet sleep, its weapon does not (where the weapon moves the feet, it
//! sleeps too): every [`Z_HURT`] damage on the Vibraphone pops one of the three z's over its head, at most one in
//! three 16ths, and with the last it wakes: the Vibraphone looks up at its own raised club, bonks itself, and the cap
//! lands on it. It learns from that: until a swing hits again, the next sleeper sleeps deeper, one more z for every
//! bonk ([`DEEPER`]). A road nobody steps on: it fetches its cap from the last bar, playing the tune with its own slippers, and
//! jabs.
//!
//! Its level 2 special is COUNTING SHEEP ([`sheep`]), its level 3 VIBE CHECK ([`plate`]), its low SWEET DREAMS
//! ([`dream`]). They go one at a time and never into a sleepwalk, and no road is laid while one waits.
//!
//! Its footwork ([`want`]): a stroll on two slippers, one step a beat, at a road's length from the enemy. Whoever it
//! carries (asleep, in flight, or itself on tiptoe, on its post or in the dream) is put where it belongs after every step
//! of the engine ([`hold`]).
//!
//! Events: `vb_pose` (30 a second: what it is doing ([`Mode::code`]), which way it faces, where its cap is (0 on its
//! mallet, 1 in the air, 2 on the enemy, 3 on its own head, 4 on the floor, 5 gone) and that place x, y, height, what
//! the enemy is doing (0 its own thing, 1 asleep, 2 flying flat, 3 flying high, 4 flat as a pancake, 5 in the wolf's
//! jaws, 6 thrown up by the plate, 7 in the dream), its height, its z's, the Vibraphone's own height); `vb_road` (when
//! it starts, bar 0 x, y, the way out x, y, the bars, the time the cap lands, which road of the fight); `vb_catch` (x, y, which bar, the hops, the swing, when it swings, how many z's); `vb_step` (which hop,
//! how many, the bar, x, y); `vb_pop` (z's left, x, y); `vb_wake` (why: 0 the z's, 1 something broke it off, x, y);
//! `vb_bonk` (x, y); `vb_smack` (x, y, way x, y, hops, swing, when it slams, there x, y); `vb_slam` (x, y, swing);
//! `vb_yarn` (its number, from x, y to x, y, when it lies); `vb_miss` (the bar the cap lies on, x, y); `vb_tip` (which
//! step, how many, x, y); `vb_jab` (x, y, 1 if it hit); `vb_off` (the road is gone). Hits: `smack`, `rope_slam`, `jab`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, perp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::kinds::grapple;
use crate::roster::{AbilityCfg, AbilityKind};

pub mod dream;
pub mod plate;
pub mod sheep;
#[cfg(test)]
mod tests;

/// The fighter.
pub const NAME: &str = "VIBRAPHONE";

/// From one bar's middle to the next, and half a bar's length across the road as a foot finds it.
pub const STEP: f64 = 0.65;
pub const HALF: f64 = 1.15;
/// How far in front of the Vibraphone the first bar lies: its club's length.
pub const REACH: f64 = 1.55;
/// The most bars of a road.
const BARS: usize = 5;
/// Beats from the road's start: the cap leaves the mallet, it lands, the window closes, the first hop lands.
pub const FLICK: f64 = 0.5;
pub const LAND: f64 = 1.0;
pub const SHUT: f64 = 1.5;
/// The last beat of the road at which anybody is caught: the first hop needs its time.
const CATCH: f64 = 1.25;
/// Beats a hop is in the air, and how high it goes.
pub const HOP: f64 = 0.38;
pub const HOP_Z: f64 = 0.5;
/// Beats of the leap that brings the Vibraphone to its place in time for the swing.
const LEAP: f64 = 0.5;
/// How much further than its own radius a ball still touches a bar.
const TOUCH: f64 = 0.15;
/// Damage on the Vibraphone that pops a z, and the beats between two pops.
pub const Z_HURT: f64 = 1.8;
const Z_GAP: f64 = 0.75;
/// How many z's a sleeper has, and how many more it can get, one for every bonk since the last swing that hit. An enemy
/// that never stops hitting would wake from every road; with two more nobody can.
const ZS: i64 = 3;
const DEEPER: i64 = 2;
/// Beats it looks up at its own club before the bonk, and beats it then sleeps.
pub const LOOK_UP: f64 = 0.5;
pub const NAP: f64 = 1.0;
/// Beats a pancake stays flat.
pub const FLAT: f64 = 2.0;
/// A flight longer than this takes two beats, not one.
const FAR: f64 = 3.0;
/// Beats of strolling between two attacks, and after two swings that hit in a row.
const REST: f64 = 2.0;
const REST_TWO: f64 = 4.0;
/// The longest walk to a road's end it takes on (ring units, with what is wrong with the road on top): it has three beats
/// for it.
const WALK: f64 = 3.6;
/// Roads it lays between two of its earned specials, so that the sleepwalk stays what it is known for.
const BETWEEN: i64 = 2;
/// How near the enemy must be for the jab at the end of its own road.
const JAB_REACH: f64 = 1.0;
/// An enemy that was let go in the middle of a move of its own catches up with that move no faster than this (ring units
/// a second), for so many seconds.
const LEASH: f64 = 13.0;
const LEASH_S: f64 = 0.6;
/// Seconds of daze given each step while something of its own carries the enemy whole.
const DAZE: f64 = 0.05;
/// The most yarn balls that lie at the ropes, and where.
pub const YARN: [V2; 4] = [[-1.35, -2.74], [-2.74, -0.6], [0.75, -2.74], [-2.74, 1.3]];

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it
/// counts [`FRAIL`] times.
pub(crate) const TUNE: f64 = 2.65;
pub(crate) const FRAIL: f64 = 1.5;
/// What is left of a hit on it in the dream: whatever still flies about there was dreamt.
const DREAMT: f64 = 0.1;
const DMG_SMACK: f64 = 6.0;
const DMG_HOP: f64 = 1.0;
const DMG_SLAM: f64 = 3.0;
const DMG_JAB: f64 = 3.6;
/// How much harder or softer a hit can come out ([`sway`]).
const SWAY: f64 = 0.45;
/// Its stroll: how far from the enemy, and its pace on the average.
const STAND: f64 = 2.85;
const STROLL: f64 = 0.78;

/// The three ways its club comes round, the laugh in a different place each time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swing {
    /// Half a beat in which nothing moves, then a baseball swing: the enemy slides back over the bars.
    Flat,
    /// Two waggles beside the sleeper, then it goes up and over.
    Golf,
    /// The club goes up, and comes down on top: a pancake.
    Nail,
}

impl Swing {
    /// Its number in the events.
    pub fn code(self) -> i64 {
        match self {
            Swing::Flat => 0,
            Swing::Golf => 1,
            Swing::Nail => 2,
        }
    }
}

/// A road: when it was begun, its first bar's middle, the way out along it, how many bars, and where the Vibraphone
/// stands to swing.
#[derive(Clone, Copy, Debug)]
struct Road {
    t0: f64,
    b0: V2,
    u: V2,
    n: usize,
    post: V2,
}

impl Road {
    /// The middle of bar `i`.
    fn bar(&self, i: usize) -> V2 {
        geom::add(self.b0, geom::scale(self.u, STEP * i as f64))
    }
}

/// An enemy that walks in its sleep.
#[derive(Clone, Copy, Debug)]
struct Sleep {
    /// Where and when it was caught, and the bar it stood on.
    from: V2,
    tc: f64,
    bar: usize,
    /// How many hops it takes, how many have landed, the swing at the end and when.
    hops: usize,
    landed: usize,
    swing: Swing,
    ts: f64,
    /// Its z's, the damage towards the next pop, whether the Vibraphone was dazed a step ago (a daze pops one too), and
    /// when the last one popped.
    zs: i64,
    hurt: f64,
    dazed: bool,
    t_pop: f64,
    /// Where the Vibraphone was half a beat before the swing, if it has to leap to its place.
    leap: Option<V2>,
}

impl Sleep {
    /// When hop `j` lands.
    fn lands(&self, r: &Road, beat: f64, j: usize) -> f64 {
        r.t0 + (SHUT + 0.5 * j as f64) * beat
    }

    /// The bar hop `j` lands on: the ones it has too many are on the spot, at the start.
    fn bar_at(&self, j: usize) -> usize {
        self.bar.min(self.hops - 1 - j)
    }

    /// Where the sleeper is at `t`, and how high.
    fn at(&self, r: &Road, beat: f64, t: f64) -> (V2, f64) {
        let mut from = self.from;
        let mut before = self.tc;
        for j in 0..self.hops {
            let (t1, to) = (self.lands(r, beat, j), r.bar(self.bar_at(j)));
            if t < t1 {
                let t0 = (t1 - HOP * beat).max(before);
                if t <= t0 {
                    return (from, 0.0);
                }
                let u = (t - t0) / (t1 - t0).max(1e-6);
                return (lerp(from, to, smooth(u)), HOP_Z * dmath::sin(PI * u));
            }
            from = to;
            before = t1;
        }
        (from, 0.0)
    }
}

/// What it is doing.
#[derive(Clone, Copy, Debug, Default)]
enum Mode {
    #[default]
    Stroll,
    /// The road rolls out and the cap is in the air.
    Road,
    /// The enemy comes, asleep.
    Walk(Sleep),
    /// The enemy flies off the club: from when to when, from where to where.
    Fly {
        t0: f64,
        t1: f64,
        from: V2,
        to: V2,
        swing: Swing,
    },
    /// The enemy is a pancake until then.
    Pancake { t1: f64 },
    /// It goes down its own road for its cap: the steps landed, how many, and when the first lands.
    Tiptoe { done: usize, n: usize, t0: f64 },
    /// The jab at the end of it is over then.
    Jab { t1: f64 },
    /// It looks up at its own club until then.
    LookUp { t1: f64 },
    /// It is asleep itself until then.
    Nap { t1: f64 },
}

impl Mode {
    /// Its number in `vb_pose` (8 to 10 are its specials: the sheep, the plate, the dream).
    fn code(&self) -> i64 {
        match self {
            Mode::Stroll => 0,
            Mode::Road => 1,
            Mode::Walk(_) => 2,
            Mode::Fly { .. } => 3,
            Mode::Pancake { .. } => 3,
            Mode::Tiptoe { .. } => 4,
            Mode::Jab { .. } => 5,
            Mode::LookUp { .. } => 6,
            Mode::Nap { .. } => 7,
        }
    }
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Sheep,
    Plate,
    Dream,
}

/// Whoever it carries: where, and whether something else moved it off that place in the last step.
#[derive(Clone, Copy, Debug)]
struct Pin {
    p: V2,
    /// Something of the enemy's own moves its ball, so its weapon has to sleep too.
    whole: bool,
}

/// What a VIBRAPHONE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    mode: Mode,
    road: Option<Road>,
    /// Roads laid so far, how many a next earned special waits for, and roads on which the enemy walked.
    roads: i64,
    owed: i64,
    walked: i64,
    /// The last of its two earned specials.
    earned: Option<Special>,
    /// Swings that hit in a row, sleepers that woke in a row, and when it may lay a road again.
    streak: usize,
    woken: i64,
    t_free: f64,
    last: Option<Swing>,
    /// How it strolls until its next attack, from -1 (near and slow) to 1 (far and quick): its own dice, so that no two
    /// fights of the same two go alike.
    mood: f64,
    /// How many yarn balls lie at the ropes, and how many it ever lost.
    yarn: usize,
    lost: i64,
    /// What it carries: the enemy, itself.
    foe: Option<Pin>,
    me: Option<Pin>,
    /// Where the enemy it let go was a step ago, and until when that matters ([`LEASH`]).
    leash: Option<(V2, f64)>,
    /// The heights the picture draws them at, in ring units.
    foe_z: f64,
    me_z: f64,
    /// When it last told the picture, and how many of the fight's events it has read.
    t_pose: f64,
    seen: usize,
    /// Which way it faces.
    th: f64,
    /// Its cap: what it is doing, where, how high.
    cap: (i64, V2, f64),
    /// Its specials, one at a time.
    sheep: Option<sheep::Sheep>,
    plate: Option<plate::Plate>,
    dream: Option<dream::Dream>,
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

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn inside(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// Whether fighter `k` is a VIBRAPHONE.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// Whether something has hold of fighter `o` that nothing may take it from: a grab or a pin, a strut, a dive or a
/// flight, a smash or a rewind.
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

/// Whether its own weapon moves fighter `o`'s feet: a hop, a step, a roll, an anchor. A sleeper stays where it is put all
/// the same, and that weapon sleeps with it.
fn footloose(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.air || b.walking || b.rolling || b.anc.is_some()
}

/// Whether something else drives fighter `o`, so that nothing may take hold of it.
fn driven(f: &Fight, o: usize) -> bool {
    gripped(f, o) || footloose(f, o)
}

/// Whether fighter `o` can be taken hold of. (One in the middle of a hop of its own can: it comes down asleep.)
fn free(f: &Fight, o: usize) -> bool {
    !gripped(f, o) && !f.balls[o].carried
}

/// Whether the enemy has hold of fighter `k` itself, so that it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Whether enemy `o` is already reaching for the Vibraphone: a breath being drawn, a rush, a hold.
fn reaching(f: &Fight, o: usize) -> bool {
    f.grapple.gr[o].is_some() || f.swallow.sw[o].as_ref().is_some_and(|s| !s.done)
}

/// Enemy `o` lets go of whatever its arms hold, or reach for.
fn hands_off(f: &mut Fight, o: usize) {
    if f.grapple.gr[o].is_some() {
        grapple::release(f, o, "sleep");
    }
}

/// Whether the Vibraphone `k` is out of what it has begun: grabbed by somebody's arms, smashed or rewound. A mere hold is
/// not enough, whoever's blow was under way when it began: where a special puts it, there it is.
fn torn_off(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Takes the enemy: from now on it is at `p`. If something of its own has moved it off its place meanwhile, its weapon
/// moves its feet, and sleeps with them.
fn take(f: &mut Fight, k: usize, p: V2) {
    let loose = footloose(f, 1 - k);
    let b = &mut f.balls[1 - k];
    let was = f.brain.vibraphone[k].foe;
    let whole = was.is_some_and(|q| q.whole || geom::norm(geom::sub(b.p, q.p)) > 1e-6) || loose;
    b.carried = true;
    b.p = p;
    f.brain.vibraphone[k].foe = Some(Pin { p, whole });
}

/// Takes the enemy and puts its weapon to sleep too.
fn take_whole(f: &mut Fight, k: usize, p: V2) {
    let b = &mut f.balls[1 - k];
    b.carried = true;
    b.p = p;
    f.brain.vibraphone[k].foe = Some(Pin { p, whole: true });
}

/// Lets the enemy go: the fight moves it again, along `way`, with the knockback boost `boost`.
fn release(f: &mut Fight, k: usize, way: V2, boost: f64) {
    let (t, p) = (f.t, f.balls[1 - k].p);
    let s = &mut f.brain.vibraphone[k];
    s.foe = None;
    s.foe_z = 0.0;
    s.leash = Some((p, t + LEASH_S));
    let v = f.rules.v;
    let b = &mut f.balls[1 - k];
    b.carried = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
    b.boost = boost;
}

/// Puts the Vibraphone itself at `p`.
fn carry_me(f: &mut Fight, k: usize, p: V2) {
    f.brain.vibraphone[k].me = Some(Pin { p, whole: false });
    let b = &mut f.balls[k];
    b.carried = true;
    b.p = p;
}

/// The Vibraphone is on its own feet again.
fn set_down(f: &mut Fight, k: usize) {
    let s = &mut f.brain.vibraphone[k];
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

/// After every step's weapons: whoever a VIBRAPHONE carries is where it carries it. An enemy that something of its own
/// moved meanwhile has a weapon that moves its feet, and that sleeps too.
pub fn hold(f: &mut Fight) {
    for k in 0..2 {
        if !on(f, k) {
            continue;
        }
        if let Some((was, until)) = f.brain.vibraphone[k].leash {
            let p = f.balls[1 - k].p;
            let (gap, most) = (geom::sub(p, was), LEASH * f.rules.dt);
            let d = geom::norm(gap);
            let to = if d > most {
                geom::add(was, geom::scale(gap, most / d))
            } else {
                p
            };
            let on = f.t < until && f.brain.vibraphone[k].foe.is_none();
            if on && d > most {
                f.balls[1 - k].p = to;
            }
            f.brain.vibraphone[k].leash = on.then_some((to, until));
        }
        for (own, b) in [(false, 1 - k), (true, k)] {
            let s = &f.brain.vibraphone[k];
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
                f.brain.vibraphone[k].foe = Some(pin);
            }
        }
    }
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.vibraphone[k].ready {
        return;
    }
    let seen = f.events.len();
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let mood = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.vibraphone[k];
    s.ready = true;
    s.mood = mood;
    s.seen = seen;
    s.t_pose = -1.0;
    s.t_free = 0.0;
    s.th = dmath::atan2(to[1], to[0]);
}

/// Whether a special of its is under way.
fn special(s: &State) -> bool {
    s.sheep.is_some() || s.plate.is_some() || s.dream.is_some()
}

/// Whether it strolls: no attack and no special under way.
fn idle(s: &State) -> bool {
    matches!(s.mode, Mode::Stroll) && !special(s)
}

/// The beat of its bar at the fight's time (0 to 3), when it is on one.
fn beat_of_bar(f: &Fight, k: usize) -> Option<i64> {
    let zero = f.brain.vibraphone[k].zero?;
    let kb = ((f.t - zero) / f.rules.beat).round() as i64;
    Some(kb.rem_euclid(4))
}

/// The time of the beat the fight is on, on the grid (a step may come a hair after it).
fn on_beat(f: &Fight, k: usize) -> f64 {
    let (t, beat) = (f.t, f.rules.beat);
    let zero = f.brain.vibraphone[k].zero.unwrap_or(0.0);
    zero + ((t - zero) / beat).round() * beat
}

/// Whether one of its specials is due: it has been earned and waits for its moment.
fn due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp;
    let s = &f.brain.vibraphone[k];
    low || (s.roads >= s.owed && b.ready.iter().flatten().any(|r| f.t + 0.5 * f.rules.beat >= *r))
}

/// `fire`'s branch for it: COUNTING SHEEP ([`sheep`]), VIBE CHECK ([`plate`]) and SWEET DREAMS ([`dream`]); says
/// whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::CountingSheep => Special::Sheep,
        AbilityKind::VibeCheck => Special::Plate,
        AbilityKind::SweetDreams => Special::Dream,
        _ => return false,
    };
    ready(f, k);
    let zero = {
        let (t, beat) = (f.t, f.rules.beat);
        (t / beat).round() * beat
    };
    f.brain.vibraphone[k].zero.get_or_insert(zero);
    if !idle(&f.brain.vibraphone[k]) || lost(f, k) {
        // (only the first edition of the ground rules fires a special without asking [`taken`])
        return true;
    }
    let s = &mut f.brain.vibraphone[k];
    s.owed = s.roads + BETWEEN;
    if sp != Special::Dream {
        s.earned = Some(sp);
    }
    match sp {
        Special::Sheep => sheep::start(f, k),
        Special::Plate => plate::start(f, k),
        Special::Dream => dream::start(f, k),
    }
    true
}

/// Whether both of its earned specials wait: then they take turns, COUNTING SHEEP first.
fn both_due(f: &Fight, k: usize) -> bool {
    f.balls[k].ready.iter().all(|r| r.is_some_and(|r| f.t + 1e-9 >= r))
}

/// Whether COUNTING SHEEP is the next of the two when both wait.
fn sheep_next(s: &State) -> bool {
    s.earned != Some(Special::Sheep)
}

/// Whether its special `ab` cannot start now: it is busy, or it is not that special's beat of the bar, or the enemy
/// cannot be taken hold of.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let starts: &[i64] = match ab.kind {
        AbilityKind::CountingSheep => &sheep::STARTS,
        AbilityKind::VibeCheck => &[plate::START],
        AbilityKind::SweetDreams => &[dream::START],
        _ => return false,
    };
    let s = &f.brain.vibraphone[k];
    !idle(s)
        || lost(f, k)
        || f.balls[k].carried
        || stunned(f, k)
        || beat_of_bar(f, k).is_none_or(|b| !starts.contains(&b))
        || (ab.kind != AbilityKind::SweetDreams && s.roads < s.owed)
        || (sheep_next(s) != (ab.kind == AbilityKind::CountingSheep)
            && ab.kind != AbilityKind::SweetDreams
            && both_due(f, k))
        || (ab.kind != AbilityKind::VibeCheck && !free(f, 1 - k))
        || reaching(f, 1 - k)
}

/// Whether VIBRAPHONE `k` has its enemy asleep, in the wolf's jaws, on the plate or in the dream: its enemy's own
/// specials wait.
pub fn holds(f: &Fight, k: usize) -> bool {
    let s = &f.brain.vibraphone[k];
    on(f, k) && (s.foe.is_some() || s.plate.is_some())
}

/// The fighter's beat: the bars count from the fight's first, and on their first and third beat it may lay a road.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.vibraphone[k].zero.get_or_insert(zero);
    let s = &f.brain.vibraphone[k];
    if kb.rem_euclid(2) != 0
        || kb < 2
        || !idle(s)
        || t + 1e-6 < s.t_free
        || due(f, k)
        || f.winner.is_some()
        || lost(f, k)
        || f.balls[k].boost > super::STAGGER
    {
        return;
    }
    if let Some(r) = plan(f, k) {
        lay(f, k, r);
    }
}

/// Where the next road goes: from where the enemy will be when the cap comes down, two to four bars from the club, with
/// a rope behind it to fly into, and as little of a walk for the Vibraphone as that allows. The first road that anybody
/// has walked is still to come: it lies across the screen.
fn plan(f: &Fight, k: usize) -> Option<Road> {
    let o = 1 - k;
    let (me, lim, lim_me) = (f.balls[k].p, f.rules.a - radius(f, o), f.rules.a - radius(f, k));
    let secs = LAND * f.rules.beat;
    let foe = inside(
        geom::add(f.balls[o].p, geom::scale(super::lead(f, me, o, secs), 0.8)),
        lim,
    );
    let first = f.brain.vibraphone[k].walked == 0;
    let to = geom::sub(foe, me);
    let base = if geom::norm(to) > 0.1 {
        dmath::atan2(to[1], to[0])
    } else {
        0.0
    };
    let mut best: Option<(f64, Road)> = None;
    for i in -12..=12_i32 {
        let u = dirv(base + f64::from(i) * PI / 24.0);
        for c in 2..BARS {
            let b0 = geom::sub(foe, geom::scale(u, STEP * c as f64));
            let post = geom::sub(b0, geom::scale(u, REACH));
            let out = post[0].abs().max(post[1].abs()) - lim_me;
            let mut n = c + 1;
            let next = geom::add(foe, geom::scale(u, STEP));
            if n < BARS && next[0].abs().max(next[1].abs()) <= lim {
                n += 1;
            }
            let rope = to_rope(foe, u, lim);
            let mut cost = geom::norm(geom::sub(post, me)) + 0.04 * f64::from(i.abs()) + 6.0 * out.max(0.0);
            cost += 0.7 * (0.9 - rope).max(0.0) + 0.5 * (rope - 3.0).max(0.0);
            if first {
                // level across the screen, and three hops
                cost += 4.0 * (geom::dot(u, D2).abs() - 0.5).max(0.0) + if c == BARS - 1 { 1.0 } else { 0.0 };
            }
            if best.is_none_or(|(b, _)| cost < b - 1e-12) {
                best = Some((
                    cost,
                    Road {
                        t0: on_beat(f, k),
                        b0,
                        u,
                        n,
                        post: inside(post, lim_me),
                    },
                ));
            }
        }
    }
    best.filter(|(cost, _)| *cost < WALK).map(|(_, r)| r)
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

/// Lays road `r`.
fn lay(f: &mut Fight, k: usize, r: Road) {
    let beat = f.rules.beat;
    let s = &mut f.brain.vibraphone[k];
    s.roads += 1;
    s.road = Some(r);
    s.mode = Mode::Road;
    let n = s.roads;
    f.ev(
        "vb_road",
        k as i64,
        vec![
            fv(r.t0),
            fv(r.b0[0]),
            fv(r.b0[1]),
            fv(r.u[0]),
            fv(r.u[1]),
            iv(r.n as i64),
            fv(r.t0 + LAND * beat),
            iv(n),
        ],
    );
    let shape = Shape::Line {
        p0: r.b0,
        u: r.u,
        len: STEP * (r.n - 1) as f64,
        half: 0.4,
    };
    tells::publish(f, k, shape, r.t0 + SHUT * beat);
}

/// The bar of `r` under a ball of radius `rad` at `p`, if it touches one.
fn under(r: &Road, p: V2, rad: f64) -> Option<usize> {
    let rel = geom::sub(p, r.b0);
    let (along, across) = (geom::dot(rel, r.u), geom::dot(rel, perp(r.u)).abs());
    let i = clamp((along / STEP).round(), 0.0, (r.n - 1) as f64);
    let off = [(along - i * STEP).abs(), (across - HALF).max(0.0)];
    (geom::norm(off) <= rad + TOUCH).then_some(i as usize)
}

/// The enemy is on bar `bar` when the cap comes down: how it will walk, and how the walk ends.
fn catch(f: &mut Fight, k: usize, r: &Road, bar: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let at = f.balls[1 - k].p;
    let s = &mut f.brain.vibraphone[k];
    // three hops and half a beat of nothing, or two (or four) and a whole beat of it; never the same swing twice while
    // there is a choice
    let swing = if s.walked == 0 {
        Swing::Flat
    } else {
        let order = match s.last {
            Some(Swing::Flat) => [Swing::Golf, Swing::Nail],
            Some(Swing::Golf) => [Swing::Nail, Swing::Flat],
            _ => [Swing::Flat, Swing::Golf],
        };
        // a third of the time its second choice, by the road's number
        order[usize::from(s.roads % 3 == 0)]
    };
    let swing = if bar > 3 && swing == Swing::Flat {
        Swing::Golf
    } else {
        swing
    };
    let hops = match swing {
        Swing::Flat => 3,
        _ if bar <= 2 => 2,
        _ => 4,
    };
    let still = if hops == 3 { 0.5 } else { 1.0 };
    let bar = bar.min(hops);
    let ts = r.t0 + (SHUT + 0.5 * (hops - 1) as f64 + still) * beat;
    let zs = ZS + s.woken.min(DEEPER);
    s.walked += 1;
    s.last = Some(swing);
    s.mode = Mode::Walk(Sleep {
        from: at,
        tc: t,
        bar,
        hops,
        landed: 0,
        swing,
        ts,
        zs,
        hurt: 0.0,
        dazed: false,
        t_pop: f64::NEG_INFINITY,
        leap: None,
    });
    f.balls[1 - k].boost = 0.0;
    hands_off(f, 1 - k);
    take(f, k, at);
    f.ev(
        "vb_catch",
        k as i64,
        vec![
            fv(at[0]),
            fv(at[1]),
            iv(bar as i64),
            iv(hops as i64),
            iv(swing.code()),
            fv(ts),
            iv(zs),
        ],
    );
}

/// The attack is over: it strolls for a while.
fn over(f: &mut Fight, k: usize, rest: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let mood = f.rng.uniform(-1.0, 1.0);
    let s = &mut f.brain.vibraphone[k];
    s.mode = Mode::Stroll;
    s.mood = mood;
    s.road = None;
    s.t_free = t + rest * beat;
}

/// Something broke the attack off: whoever it held is free.
fn broken(f: &mut Fight, k: usize) {
    if f.brain.vibraphone[k].foe.is_some() {
        let p = f.balls[1 - k].p;
        let way = geom::sub(p, f.balls[k].p);
        release(f, k, way, 0.0);
        f.ev("vb_wake", k as i64, vec![iv(1), fv(p[0]), fv(p[1])]);
    }
    set_down(f, k);
    f.brain.vibraphone[k].streak = 0;
    over(f, k, REST);
    f.ev("vb_off", k as i64, Vec::<Value>::new());
}

/// The damage the Vibraphone took since it last looked.
fn hurt(f: &mut Fight, k: usize) -> f64 {
    let from = f.brain.vibraphone[k].seen.min(f.events.len());
    let sum = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64)
        .map(|e| e.f(4))
        .sum();
    f.brain.vibraphone[k].seen = f.events.len();
    // (counted before the fight's handicaps and its own frailty, or a balanced fight would wake the sleeper sooner)
    let scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[1 - k]) * FRAIL;
    if scale > 1e-9 { sum / scale } else { sum }
}

/// What the standard attack does this step.
#[allow(clippy::too_many_lines)]
fn act(f: &mut Fight, k: usize, hurt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let mode = f.brain.vibraphone[k].mode;
    if matches!(mode, Mode::Stroll) {
        return;
    }
    // (a road that lies there works by itself: only at its end does it matter that something holds the Vibraphone)
    let asleep = f.brain.vibraphone[k].foe.is_some();
    // (the cap keeps the enemy asleep whatever its last blow did to the Vibraphone, which is wanted only when the club
    // comes round; one that flies needs nothing more)
    let needed = match mode {
        Mode::Road | Mode::Fly { .. } | Mode::Pancake { .. } => false,
        Mode::Walk(s) => t + 1e-9 >= s.ts - LEAP * beat,
        _ => true,
    };
    if (needed && lost(f, k)) || (asleep && gripped(f, o)) {
        broken(f, k);
        return;
    }
    let Some(r) = f.brain.vibraphone[k].road else {
        return;
    };
    match mode {
        Mode::Stroll => {}
        Mode::Road => {
            if t + 1e-9 < r.t0 + LAND * beat {
                return;
            }
            let bar = under(&r, f.balls[o].p, radius(f, o));
            if let Some(bar) = bar
                && free(f, o)
                && t < r.t0 + CATCH * beat
            {
                catch(f, k, &r, bar);
            } else if t + 1e-9 >= r.t0 + SHUT * beat && lost(f, k) {
                broken(f, k);
            } else if t + 1e-9 >= r.t0 + SHUT * beat {
                let p = r.bar(r.n - 1);
                f.brain.vibraphone[k].mode = Mode::Tiptoe {
                    done: 0,
                    n: r.n,
                    t0: r.t0 + (SHUT + 0.5) * beat,
                };
                f.brain.vibraphone[k].streak = 0;
                f.ev("vb_miss", k as i64, vec![iv(r.n as i64 - 1), fv(p[0]), fv(p[1])]);
            }
        }
        Mode::Walk(s) => walk(f, k, &r, s, hurt),
        Mode::Fly {
            t0,
            t1,
            from,
            to,
            swing,
        } => {
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            // off the club fast, and still fast at the ropes
            let p = lerp(from, to, u * (1.3 - 0.3 * u));
            f.brain.vibraphone[k].foe_z = if swing == Swing::Golf {
                3.2 * 4.0 * u * (1.0 - u)
            } else {
                0.25 * dmath::sin(PI * u)
            };
            take_whole(f, k, p);
            if t + 1e-9 >= t1 {
                slam(f, k, to, r.u, swing);
            }
        }
        Mode::Pancake { t1 } => {
            if t + 1e-9 >= t1 {
                let p = f.balls[o].p;
                release(f, k, r.u, 0.6);
                f.ev("vb_slam", k as i64, vec![fv(p[0]), fv(p[1]), iv(Swing::Nail.code())]);
                rested(f, k);
            }
        }
        Mode::Tiptoe { done, n, t0 } => {
            let lands = |i: usize| t0 + 0.5 * i as f64 * beat;
            let start = f.brain.vibraphone[k].me.map_or(f.balls[k].p, |p| p.p);
            let i = done.min(n - 1);
            let (t1, to) = (lands(i), r.bar(i));
            let left = t1 - t;
            // the step it is in: quick feet, a little up and down
            let u = 1.0 - clamp(left / (0.42 * beat), 0.0, 1.0);
            let dt = f.rules.dt;
            let p = if left <= dt {
                to
            } else {
                lerp(start, to, (dt / left).min(1.0))
            };
            f.brain.vibraphone[k].me_z = 0.22 * dmath::sin(PI * u);
            carry_me(f, k, p);
            if t + 1e-9 >= t1 {
                f.ev(
                    "vb_tip",
                    k as i64,
                    vec![iv(i as i64), iv(n as i64), fv(to[0]), fv(to[1])],
                );
                if done + 1 >= n {
                    f.brain.vibraphone[k].mode = Mode::Jab { t1: t1 + 0.5 * beat };
                    f.brain.vibraphone[k].me_z = 0.0;
                } else {
                    f.brain.vibraphone[k].mode = Mode::Tiptoe { done: done + 1, n, t0 };
                }
            }
        }
        Mode::Jab { t1 } => {
            if t + 1e-9 >= t1 {
                let (me, foe) = (f.balls[k].p, f.balls[o].p);
                let gap = geom::sub(foe, me);
                let near = geom::norm(gap) < radius(f, k) + radius(f, o) + JAB_REACH;
                let hit = near && f.damage(k, o, DMG_JAB * TUNE, "jab", foe, 0);
                if hit {
                    f.knock(o, gap, 0.5);
                }
                f.ev("vb_jab", k as i64, vec![fv(foe[0]), fv(foe[1]), bv(hit)]);
                set_down(f, k);
                over(f, k, REST);
            }
        }
        Mode::LookUp { t1 } => {
            if t + 1e-9 >= t1 {
                let p = f.balls[k].p;
                f.brain.vibraphone[k].mode = Mode::Nap { t1: t1 + NAP * beat };
                f.ev("vb_bonk", k as i64, vec![fv(p[0]), fv(p[1])]);
            }
        }
        Mode::Nap { t1 } => {
            if t + 1e-9 >= t1 {
                set_down(f, k);
                over(f, k, REST);
            }
        }
    }
}

/// The walk: the hops land, the z's pop, the club comes round.
fn walk(f: &mut Fight, k: usize, r: &Road, mut s: Sleep, hurt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (p, z) = s.at(r, beat, t);
    f.brain.vibraphone[k].foe_z = z;
    take(f, k, p);
    while s.landed < s.hops && t + 1e-9 >= s.lands(r, beat, s.landed) {
        let bar = s.bar_at(s.landed);
        let at = r.bar(bar);
        f.ev(
            "vb_step",
            k as i64,
            vec![
                iv(s.landed as i64),
                iv(s.hops as i64),
                iv(bar as i64),
                fv(at[0]),
                fv(at[1]),
            ],
        );
        s.landed += 1;
    }
    // the z's are the fuse
    let dazed = stunned(f, k);
    s.hurt += hurt + if dazed && !s.dazed { Z_HURT } else { 0.0 };
    s.dazed = dazed;
    if s.hurt >= Z_HURT - 1e-9 && t - s.t_pop >= Z_GAP * beat - 1e-9 {
        s.hurt -= Z_HURT;
        s.t_pop = t;
        s.zs -= 1;
        f.ev("vb_pop", k as i64, vec![iv(s.zs), fv(p[0]), fv(p[1])]);
        if s.zs == 0 {
            f.ev("vb_wake", k as i64, vec![iv(0), fv(p[0]), fv(p[1])]);
            release(f, k, geom::sub(p, f.balls[k].p), 0.35);
            let me = f.balls[k].p;
            carry_me(f, k, me);
            let st = &mut f.brain.vibraphone[k];
            st.streak = 0;
            st.woken += 1;
            st.mode = Mode::LookUp { t1: t + LOOK_UP * beat };
            return;
        }
    }
    // it is at its place when the club comes round, whatever knocked it about: half a beat before, it leaps
    if t + 1e-9 >= s.ts - LEAP * beat {
        let from = *s.leap.get_or_insert(f.balls[k].p);
        let u = 1.0 - clamp((s.ts - t) / (LEAP * beat), 0.0, 1.0);
        let far = geom::norm(geom::sub(r.post, from));
        f.brain.vibraphone[k].me_z = if far > 0.3 { 0.8 * dmath::sin(PI * u) } else { 0.0 };
        carry_me(f, k, lerp(from, r.post, smooth(u)));
    }
    f.brain.vibraphone[k].mode = Mode::Walk(s);
    if t + 1e-9 < s.ts {
        return;
    }
    // SMACK
    let lim = f.rules.a - radius(f, o);
    let from = r.b0;
    let to = geom::add(from, geom::scale(r.u, to_rope(from, r.u, lim)));
    let far = geom::norm(geom::sub(to, from));
    let t1 = match s.swing {
        Swing::Nail => s.ts + FLAT * beat,
        _ => s.ts + if far > FAR { 2.0 } else { 1.0 } * beat,
    };
    f.ev(
        "vb_smack",
        k as i64,
        vec![
            fv(from[0]),
            fv(from[1]),
            fv(r.u[0]),
            fv(r.u[1]),
            iv(s.hops as i64),
            iv(s.swing.code()),
            fv(t1),
            fv(to[0]),
            fv(to[1]),
        ],
    );
    let mut dmg = DMG_SMACK + DMG_HOP * s.hops as f64;
    if s.swing == Swing::Nail {
        // (a pancake has no ropes to fly into)
        dmg += 0.7 * DMG_SLAM;
    }
    let dmg = dmg * sway(f);
    f.damage(k, o, dmg * TUNE, "smack", from, 0);
    set_down(f, k);
    f.brain.vibraphone[k].streak += 1;
    f.brain.vibraphone[k].woken = 0;
    lose_yarn(f, k, from);
    take_whole(f, k, from);
    f.brain.vibraphone[k].mode = match s.swing {
        Swing::Nail => Mode::Pancake { t1 },
        swing => Mode::Fly {
            t0: s.ts,
            t1,
            from,
            to,
            swing,
        },
    };
}

/// How hard a swing, a bite or a heave comes out: its own dice. Without them every fight of a pair ends much alike, and
/// the app's Auto-balance finds no handicap that makes some pairs even.
fn sway(f: &mut Fight) -> f64 {
    1.0 + f.rng.uniform(-SWAY, SWAY)
}

/// The enemy meets the ropes at `at`.
fn slam(f: &mut Fight, k: usize, at: V2, u: V2, swing: Swing) {
    slam_with(f, k, at, u, swing, DMG_SLAM);
    rested(f, k);
}

/// The enemy meets the ropes at `at`, flying along `u`, for `dmg`: the move's own slam (the engine's comes once in a
/// dozen beats).
fn slam_with(f: &mut Fight, k: usize, at: V2, u: V2, swing: Swing, dmg: f64) {
    let o = 1 - k;
    let t = f.t;
    let p = &mut f.brain.pacing;
    p.t_slam[o] = t;
    p.t_flown[o] = t;
    p.slam_armed[o] = false;
    if f.damage(k, o, dmg * TUNE, "rope_slam", at, 0) {
        f.ev("rope_slam", o as i64, vec![fv(at[0]), fv(at[1])]);
    }
    f.ev("vb_slam", k as i64, vec![fv(at[0]), fv(at[1]), iv(swing.code())]);
    // back off the ropes, a little to the side with more room
    let side = if geom::dot(perp(u), at) > 0.0 { -0.45 } else { 0.45 };
    let back = geom::add(geom::scale(u, -1.0), geom::scale(perp(u), side));
    release(f, k, back, 0.55);
}

/// After a swing that hit: the rest, longer after the second in a row.
fn rested(f: &mut Fight, k: usize) {
    let s = &mut f.brain.vibraphone[k];
    let two = s.streak >= 2;
    if two {
        s.streak = 0;
    }
    over(f, k, if two { REST_TWO } else { REST });
}

/// A ball of yarn comes off the club at `at` and rolls to the ropes, where at most four lie.
fn lose_yarn(f: &mut Fight, k: usize, at: V2) {
    let (t, beat) = (f.t, f.rules.beat);
    let s = &mut f.brain.vibraphone[k];
    s.lost += 1;
    let to = YARN[(s.lost - 1).rem_euclid(4) as usize];
    s.yarn = (s.yarn + 1).min(YARN.len());
    let id = s.lost;
    f.ev(
        "vb_yarn",
        k as i64,
        vec![iv(id), fv(at[0]), fv(at[1]), fv(to[0]), fv(to[1]), fv(t + 1.5 * beat)],
    );
}

// ------------------------------------------------------------------ its step

/// Where its cap is: what it is doing, the place, how high.
fn cap(f: &Fight, k: usize) -> (i64, V2, f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let s = &f.brain.vibraphone[k];
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let own = (0, me, 0.0);
    if let Some(c) = dream::cap(s, foe).or_else(|| sheep::cap(s, foe)) {
        return c;
    }
    let Some(r) = s.road else {
        return own;
    };
    match s.mode {
        Mode::Road => {
            let (a, b) = (r.t0 + FLICK * beat, r.t0 + LAND * beat);
            if t < a {
                return own;
            }
            // it comes down on the enemy, or on the road where it would have to be
            let u = clamp((t - a) / (b - a), 0.0, 1.0);
            let rel = geom::sub(foe, r.b0);
            let i = clamp(geom::dot(rel, r.u) / STEP, 0.0, (r.n - 1) as f64);
            let over = geom::add(r.b0, geom::scale(r.u, STEP * i));
            let to = if under(&r, foe, radius(f, 1 - k)).is_some() {
                foe
            } else {
                over
            };
            // after that it sinks on to the road
            let late = clamp((t - b) / ((SHUT - LAND) * beat), 0.0, 1.0);
            let end = lerp(to, r.bar(r.n - 1), smooth(late));
            (1, lerp(me, end, u), 1.9 * dmath::sin(PI * u) + (1.0 - late) * u)
        }
        Mode::Walk(_) => (2, foe, 1.0),
        Mode::Fly { .. } | Mode::Pancake { .. } => (2, foe, 1.0),
        Mode::Tiptoe { .. } | Mode::Jab { .. } => (4, r.bar(r.n - 1), 0.0),
        Mode::LookUp { t1 } => {
            let u = clamp(1.0 - (t1 - t) / (LOOK_UP * beat), 0.0, 1.0);
            (1, lerp(foe, me, u), 1.0 + 2.6 * dmath::sin(PI * u))
        }
        Mode::Nap { .. } => (3, me, 1.0),
        Mode::Stroll => own,
    }
}

/// What the enemy is doing, as far as it is the Vibraphone's work, and its z's.
fn foe_does(s: &State) -> (i64, i64) {
    if let Some(d) = plate::foe_does(s)
        .or_else(|| dream::foe_does(s))
        .or_else(|| sheep::foe_does(s))
    {
        return d;
    }
    match s.mode {
        Mode::Walk(w) => (1, w.zs),
        Mode::Fly { swing: Swing::Golf, .. } => (3, 1),
        Mode::Fly { .. } => (2, 1),
        Mode::Pancake { .. } => (4, 1),
        _ => (0, 0),
    }
}

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    if t < f.brain.vibraphone[k].t_pose {
        return;
    }
    let (cap, c, cz) = cap(f, k);
    let s = &mut f.brain.vibraphone[k];
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    s.cap = (cap, c, cz);
    let mode = if s.sheep.is_some() {
        8
    } else if s.plate.is_some() {
        9
    } else if s.dream.is_some() {
        10
    } else {
        s.mode.code()
    };
    let (does, zs) = foe_does(s);
    let data = vec![
        iv(mode),
        fv(s.th),
        iv(cap),
        fv(c[0]),
        fv(c[1]),
        fv(cz),
        iv(does),
        fv(s.foe_z),
        iv(zs),
        fv(s.me_z),
    ];
    f.ev("vb_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = if f.brain.vibraphone[k].dream.is_some() {
        DREAMT
    } else {
        FRAIL
    };
    let hurt = hurt(f, k);
    if f.winner.is_none() {
        sheep::step(f, k, hurt);
        plate::step(f, k, hurt);
        dream::step(f, k);
        act(f, k, hurt);
    }
    // it faces the enemy, slowly: nothing hurries it
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let s = &mut f.brain.vibraphone[k];
    let look = match (&s.road, &s.mode) {
        (Some(r), Mode::Road | Mode::Walk(_) | Mode::Fly { .. }) => r.u,
        _ => to,
    };
    if geom::norm(look) > 0.2 {
        let want = dmath::atan2(look[1], look[0]);
        s.th += geom::wrap(want - s.th) * (1.0 - dmath::exp(-9.0 * dt));
    }
    let th = s.th;
    f.balls[k].th = th.rem_euclid(dmath::TAU);
    pose(f, k);
}

/// The pace of its slippers: a step a beat, quick off the floor and a rest at the end of it, `avg` on the average.
fn slippers(v: &View, avg: f64) -> f64 {
    let ph = v.cyc - v.cyc.floor();
    // (a half sine over the first 0.7 of the beat has a mean of 0.4456)
    if ph < 0.7 {
        avg * dmath::sin(PI * ph / 0.7) / 0.4456
    } else {
        0.0
    }
}

/// What it wants for this step (`None`: the fighter is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        // its enemy, when the floor is a plate: it runs for the nearest line
        return plate::run(f, k, v);
    }
    let s = &f.brain.vibraphone[k];
    let go = |to: V2, avg: f64| {
        let gap = geom::sub(inside(to, v.lim), v.me);
        let d = geom::norm(gap);
        Want {
            dir: if d > 0.05 { unit(gap) } else { v.u },
            pace: if d > 0.05 { slippers(v, avg).min(d / 0.12) } else { 0.0 },
            turn: 1440.0,
            accel: 60.0,
            ropes: true,
        }
    };
    if let Some(at) = sheep::stand(s, v) {
        return Some(go(at, 0.8));
    }
    if matches!(s.mode, Mode::Fly { .. } | Mode::Pancake { .. }) {
        // it holds its pose, and watches
        return Some(go(v.me, 0.0));
    }
    if let (Some(r), Mode::Road | Mode::Walk(_)) = (&s.road, &s.mode) {
        // to its place at the road's end, a little faster when it is late
        let d = geom::norm(geom::sub(r.post, v.me));
        return Some(go(r.post, clamp(d / 0.9, 0.7, 1.25)));
    }
    let mut w = blocks::keep(v, STAND + 0.35 * s.mood, 1.0);
    w.pace = slippers(v, STROLL * (1.0 + 0.12 * s.mood)) * w.pace.min(1.0);
    w.accel = 60.0;
    Some(w)
}

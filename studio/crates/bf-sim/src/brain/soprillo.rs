//! SOPRILLO SAX's try-out workbench (brainstorm of Dec 9, 2026): a new fighter whose move set is not picked yet.
//! It is a developer fighter (never offered in the app): its roster entry has no weapon and no abilities of its
//! own (kind `dummy`), and everything it does is here, switched by the pair rule `lab` (pick codes that start
//! with `Q`, see [`super::lab`]). It fights only in a rework fight whose `forms` gives it form 2 or more. This file
//! goes when the picks are built as the fighter's real kinds.
//!
//! - **Style** (pick one; none: it circles): `QS1` flyweight (it bobs in and out on a two-beat count and jabs on
//!   the way in), `QS2` pest (it lives on the enemy's back and nips), `QS3` dart and freeze (one dash on every
//!   8th note, then dead still).
//! - **Main attack** (none: `QA1`; several: they take turns): `QA1` EARWORM (it darts in, latches on and trills
//!   into the enemy's ear; a rope scrapes it off), `QA2` POCKET ROCKET (it fires itself through the enemy and off
//!   two ropes), `QA3` RUN RINGS (it runs a ring round the enemy; the closed ring snaps shut).
//! - **Add-ons**: `QB1` pocket size (a ball 0.6 of the size, light and quick), `QB2` comes right back (sent flying
//!   into a rope, it springs off it straight at the enemy).
//! - **First special**: `QU1` YOUR OWN SIZE (default; the enemy is shrunk), `QU2` EARS RINGING (the enemy's
//!   footwork wobbles and it reads no tells). **Second**: `QV1` OCTAVE LEAP (default; three hops on the enemy's
//!   head), `QV2` THE WHOLE FAMILY (six saxes sweep the ring lane by lane). **Low HP**: `QL1` 33 CENTIMETRES
//!   (default; a speck that zips through the enemy), `QL2` WALTZING (it waltzes the enemy into four ropes), `QL3`
//!   DAVID AND GOLIATH (up to three sling stones).
//! - **Round 2** (Dec 9): second specials `QV3` SMALL WORLD (the ropes close in to a ring its own size),
//!   `QV4` WIND-UP TOY (it winds the enemy up and the enemy marches into the ropes), `QV5` HELIUM (a bubble lifts
//!   the enemy off its feet and every hit bats it about), `QV6` ON REPEAT (the enemy is rewound along its own last
//!   four beats). The low move, many times faster: `QL4` with tripwires (every leg stays on the floor), `QL5`
//!   with a tally (every pass is a mark, and all of them go off at the end), `QL6` batting (every pass knocks the
//!   enemy the way it flew).
//!
//! Events (all its own; the picture's and the sound's try-out files read them): `fx_size` (scale, seconds),
//! `latch` (x, y, seconds), `unlatch` (x, y, why: 0 it let go, 1 scraped off, 2 knocked off), `worm_miss`,
//! `fx_rocket` (seconds to launch), `rocket_lock` (x, y, aim), `rocket` (x, y, aim, leg), `rocket_end` (x, y),
//! `fx_lap` (hand, radius, seconds, centre x, y), `fx_lap_pt` (x, y), `ring_snap` (x, y, radius, 1 when it hit), `ring_break`,
//! `spring` (x, y, dx, dy, power), `spring_end` (x, y), `fx_shrink` (seconds, reach), `shrink` (1 when it hit,
//! seconds, scale), `shrink_end`, `fx_blast` (seconds), `blast_lock` (x, y, aim, half-width, reach, seconds to it), `blast` (x, y, aim, 1 when it
//! hit, seconds), `ringing_end`, `fx_crouch` (seconds), `fx_leap` (seconds, height, which, x, y, radius), `stomp`
//! (x, y, radius, 1 when it hit, which), `family` (axis, side, first lane, step, seconds to the first, gap),
//! `fam_fire` (lane, order, 1 when it hit), `tiny` (seconds, scale, x, y), `fx_zip` (x, y, dx, dy), `tiny_end` (x, y),
//! `waltz_go`, `waltz` (bar seconds, bars), `waltz_slam` (x, y, which), `waltz_end` (x, y), `waltz_miss`, `sling`
//! (which, whirl seconds), `sling_lock` (x, y, aim), `sling_shot` (x, y, aim), `sling_hit` (x, y, 1 when it hit),
//! `fx_dart` (x0, y0, x1, y1). Round 2: `world` (seconds closing, held, opening, small half-size, full half-size),
//! `world_squeeze` (x, y), `world_zap` (x, y), `world_end`, `toy_go`, `toy_wind` (x, y, seconds), `toy` (seconds,
//! dx, dy), `toy_bonk` (x, y, which), `toy_end`, `toy_miss`, `fx_bubble` (seconds), `bubble` (x, y, seconds),
//! `fx_bub_pt` (x, y), `bubble_miss` (x, y), `float` (seconds, x, y), `pop` (x, y), `fx_repeat` (seconds),
//! `repeat` (seconds, then the path's points x, y from now back), `repeat_end` (x, y, how far), `repeat_break`,
//! `tiny` gains a fifth value (the variant: 0 the first, 4, 5, 6), `wire` (x0, y0, x1, y1, seconds), `wire_hit`
//! (x, y), `mark` (how many), `marks_pop` (x, y, how many). Hits: `worm`, `kick`, `scrape` (the enemy's, on it), `rocket`, `ring`, `spring`,
//! `jab`, `nip`, `shrink`, `blast`, `stomp`, `family`, `zip`, `waltz`, `sling`, `squeeze`, `wire`, `bonk`, `pop`,
//! `repeat`, `tally`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{STAGGER, Want, clamp, lab, lead, perp, unit};
use crate::ball::Slot;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::AbilityCfg;

/// The fighter.
pub const NAME: &str = "SOPRILLO SAX";

// ---- the main attacks
/// EARWORM: the dart's pace and how long it tries (beats), how long it stays on (beats), the beats between two
/// trills, a trill's damage, the parting kick, what a rope scrape costs it, and how long it is dazed after (beats).
const WORM_PACE: f64 = 2.8;
const WORM_TRY: f64 = 2.0;
const WORM_BEATS: f64 = 3.0;
const WORM_GAP: f64 = 0.5;
const DMG_WORM: f64 = 2.7;
const DMG_KICK: f64 = 5.0;
const KICK_KNOCK: f64 = 0.85;
const DMG_SCRAPE: f64 = 3.5;
const DAZE_BEATS: f64 = 1.0;
/// How much of a hit it takes while it rides (the enemy cannot reach its own back), the hit that still throws it
/// off, and how long it rides before a rope can scrape it off (beats).
const WORM_GUARD: f64 = 0.25;
const WORM_OFF: f64 = 2.4;
const WORM_GRACE: f64 = 1.0;
/// How many beats the enemy takes to carry it from the middle of the ring to a rope.
const WORM_CARRY: f64 = 8.0;
/// POCKET ROCKET: the beats to its lock and to its launch, how fast its aim creeps, its speed, its legs, how far a
/// bounce bends toward the enemy (degrees), a leg's damage and what each later leg adds, its knock, and the beats
/// it skids after.
const ROCKET_LOCK: f64 = 0.7;
const ROCKET_GO: f64 = 1.0;
const ROCKET_CREEP: f64 = 2.2;
const ROCKET_SPEED: f64 = 10.5;
const ROCKET_LEGS: i64 = 3;
const ROCKET_BEND: f64 = 32.0;
const DMG_ROCKET: f64 = 6.8;
const DMG_ROCKET_MORE: f64 = 1.5;
const ROCKET_KNOCK: f64 = 0.5;
const SKID_BEATS: f64 = 1.0;
/// RUN RINGS: the ring's radius past the two bodies, its pace, how long it may take (beats), the share of a lap that
/// closes the ring, the knock that breaks it, its damage and the beats the enemy is held.
const LAP_GAP: f64 = 0.3;
const LAP_BREAK: f64 = 0.8;
const LAP_PACE: f64 = 2.5;
const LAP_BEATS: f64 = 5.0;
const LAP_CLOSE: f64 = 0.94;
const DMG_RING: f64 = 20.0;
const RING_HOLD: f64 = 0.5;
// ---- the styles and add-ons
/// Flyweight: its far and near distance, its pace, and its small hit's damage.
const FLY_FAR: f64 = 2.3;
const FLY_NEAR: f64 = 1.45;
const FLY_PACE: f64 = 1.35;
const DMG_JAB: f64 = 3.0;
/// The blink that took the jab's place: beats between two, how near the enemy must be, how far past it it lands.
const BLINK_BEATS: f64 = 4.0;
const BLINK_RANGE: f64 = 2.6;
const BLINK_PAST: f64 = 0.8;
/// It only goes from a little way off, so the way it went can be seen.
const BLINK_ROOM: f64 = 0.5;
/// Pest: its pace, and a nip's damage and the beats between two.
const PEST_PACE: f64 = 1.9;
const DMG_NIP: f64 = 1.8;
const NIP_GAP: f64 = 1.0;
/// Dart and freeze: the share of an 8th it dashes for, its pace, and its near and far distance.
const DART_SHARE: f64 = 0.55;
const DART_PACE: f64 = 3.3;
const DART_NEAR: f64 = 1.7;
const DART_FAR: f64 = 2.5;
/// Pocket size: its radius as a multiple of the shared one, its weight, how much farther a knock sends it, and its
/// pace.
const POCKET: f64 = 0.6;
const POCKET_MASS: f64 = 0.5;
const POCKET_KNOCK: f64 = 1.15;
const POCKET_PACE: f64 = 1.25;
/// Comes right back: the knock that arms it, for how long, its speed, and its damage (and what the knock adds).
const SPRING_KNOCK: f64 = 1.0;
const SPRING_SECS: f64 = 1.2;
const SPRING_SPEED: f64 = 9.5;
/// How long the rope stretches before it throws it (seconds).
const SPRING_STRETCH: f64 = 0.16;
const DMG_SPRING: f64 = 4.0;
const DMG_SPRING_MORE: f64 = 2.0;
// ---- the specials
/// YOUR OWN SIZE: its wind-up (beats), reach, length (beats), the enemy's size, how much of the enemy's damage is
/// lands, and its own hit.
const SHRINK_WIND: f64 = 1.0;
const SHRINK_REACH: f64 = 3.3;
const SHRINK_BEATS: f64 = 8.0;
const SHRINK_X: f64 = 0.6;
const SHRINK_WEAK: f64 = 0.6;
const DMG_SHRINK: f64 = 4.5;
/// EARS RINGING: its wind-up (beats), the lane's reach and half-width, its length (beats), how far the enemy's
/// footwork swings (radians) and how fast, and its hit.
const BLAST_WIND: f64 = 1.0;
const BLAST_LOCK: f64 = 0.3;
const BLAST_REACH: f64 = 3.6;
const BLAST_HALF: f64 = 0.95;
const RINGING_BEATS: f64 = 8.0;
const RINGING_SWING: f64 = 1.05;
const RINGING_HZ: f64 = 1.7;
const DMG_BLAST: f64 = 9.0;
/// OCTAVE LEAP: its crouch and a hop's air time (beats), how high (for the picture), how fast its shadow chases,
/// how long before the landing it locks (beats), the landing's radius past its own, the damages of the three hops
/// and its knock.
const LEAP_CROUCH: f64 = 0.5;
const LEAP_AIR: f64 = 1.0;
const LEAP_HEIGHT: f64 = 1.9;
const LEAP_CHASE: f64 = 3.0;
const LEAP_LOCK: f64 = 0.3;
const LEAP_R: f64 = 0.55;
const DMG_LEAP: [f64; 3] = [9.0, 12.0, 15.0];
const LEAP_KNOCK: f64 = 0.6;
/// THE WHOLE FAMILY: the lanes, the beats to the first and between two, and the smallest and biggest lane's damage.
const FAM_LANES: i64 = 6;
const FAM_WIND: f64 = 1.5;
const FAM_GAP: f64 = 0.5;
const DMG_FAM: (f64, f64) = (4.5, 12.0);
const FAM_KNOCK: f64 = 0.6;
/// 33 CENTIMETRES: its length (beats), its size, its speed, how fast it homes (radians a second), how far a bounce
/// bends (degrees), the seconds between two hits, and its damage.
const TINY_BEATS: f64 = 8.0;
const TINY_X: f64 = 0.38;
const TINY_SPEED: f64 = 8.5;
const TINY_HOME: f64 = 1.1;
const TINY_BEND: f64 = 45.0;
const TINY_GAP: f64 = 0.3;
const DMG_ZIP: f64 = 3.0;
/// WALTZING: how long it tries to take the enemy's hand (beats), a bar's length (beats), the bars, and a slam.
const WALTZ_TRY: f64 = 2.5;
const WALTZ_BAR: f64 = 2.0;
const WALTZ_BARS: i64 = 4;
const DMG_WALTZ: f64 = 5.0;
/// DAVID AND GOLIATH: the stones, a whirl's length and its lock before the release (beats), how fast its aim
/// creeps, the stone's speed and size, its damage, knock and the beats it stuns.
const STONES: i64 = 3;
const SLING_WHIRL: f64 = 2.0;
const SLING_LOCK: f64 = 0.45;
const SLING_CREEP: f64 = 2.6;
const STONE_SPEED: f64 = 15.0;
const STONE_R: f64 = 0.24;
const DMG_SLING: f64 = 24.0;
const SLING_KNOCK: f64 = 1.6;
const SLING_STUN: f64 = 1.0;

// ---- round 2
/// SMALL WORLD: the ring's half-size while it lasts, the beats the ropes take to close, stay and open, what the
/// closing ropes do to an enemy they push, what a touch of them costs it after and the beats between two touches.
const WORLD_A: f64 = 1.85;
const WORLD_CLOSE: f64 = 1.0;
const WORLD_BEATS: f64 = 8.0;
const WORLD_OPEN: f64 = 0.3;
/// While the ring is small the Soprillo runs rings round it: a lap's length (beats), how far inside the ropes its
/// circle lies, how fast it is drawn onto the circle, the beats between two clips of the enemy on the way past,
/// their damage and their knock.
const ORBIT_BEATS: f64 = 1.0;
const ORBIT_IN: f64 = 0.1;
const ORBIT_PULL: f64 = 5.0;
const ORBIT_GAP: f64 = 0.5;
const DMG_ORBIT: f64 = 1.2;
const ORBIT_KNOCK: f64 = 0.7;
const DMG_SQUEEZE: f64 = 6.0;
const DMG_WIRE: f64 = 2.5;
const WORLD_GAP: f64 = 0.75;
/// WIND-UP TOY: the beats its dart tries, the beats of winding, the beats and pace of the march, a bonk on a rope
/// and the beats between two.
const TOY_TRY: f64 = 2.5;
const TOY_WIND: f64 = 0.75;
const TOY_BEATS: f64 = 8.0;
const TOY_PACE: f64 = 1.7;
const DMG_BONK: f64 = 4.0;
const TOY_GAP: f64 = 0.3;
/// HELIUM: the beats it blows, the bubble's speed, turn (radians a second), size and life (beats); the beats the
/// enemy floats, its weight meanwhile, the knock every hit of the soprillo gives it, and the pop.
const BUB_WIND: f64 = 0.5;
const BUB_SPEED: f64 = 3.0;
const BUB_TURN: f64 = 2.2;
const BUB_R: f64 = 0.5;
const BUB_BEATS: f64 = 4.0;
/// The beats the fresh bubble only swells and drifts, and its drift.
const BUB_ARM: f64 = 1.0;
const BUB_DRIFT: f64 = 1.1;
const FLOAT_BEATS: f64 = 6.0;
const FLOAT_MASS: f64 = 0.35;
const FLOAT_KNOCK: f64 = 1.3;
const DMG_POP: f64 = 9.0;
/// ON REPEAT: the beats of its own past the enemy is dragged back through, the beats of warning, how many times
/// faster than it happened, the damage at the end (a floor, more for every ring unit of the way, and a cap), and
/// the stun (beats).
const REP_BEATS: f64 = 4.0;
const REP_WIND: f64 = 0.75;
const REP_FAST: f64 = 3.0;
const DMG_REP: (f64, f64, f64) = (4.0, 1.8, 14.0);
const REP_STUN: f64 = 0.5;
/// The fast speck (the low move's round 2): its speed, turn, the bend of a bounce and the seconds between two
/// passes that count; a pass; a tripwire's life (beats), when it arms (beats) and its hit; a tally mark's hit at
/// the end; the knock of a batting pass.
const FAST_SPEED: f64 = 52.0;
const FAST_HOME: f64 = 2.4;
const FAST_BEND: f64 = 65.0;
const FAST_GAP: f64 = 0.06;
const DMG_FAST: f64 = 2.2;
const WIRE_BEATS: f64 = 2.5;
const WIRE_ARM: f64 = 0.3;
const DMG_TRIP: f64 = 1.2;
const DMG_MARK: f64 = 1.45;
const DMG_TALLY_PASS: f64 = 0.4;
const BAT_KNOCK: f64 = 1.6;

/// SMALL WORLD under way.
#[derive(Clone, Debug)]
struct World {
    t0: f64,
    t_end: f64,
    a0: f64,
    t_zap: f64,
    squeezed: bool,
    /// Its laps of the small ring: which way round, whether it is on them, and its last clip of the enemy.
    spin: f64,
    on: bool,
    t_pass: f64,
}

/// WIND-UP TOY: the dart, the winding (until), and the march (until, heading, last bonk, bonks).
#[derive(Clone, Debug)]
struct Toy {
    t_try: f64,
    wind: Option<f64>,
    march: Option<(f64, V2, f64, i64)>,
    dodged: bool,
}

/// HELIUM's bubble: when it leaves the bell, where it is and where it heads, until when, its last drawn point.
#[derive(Clone, Debug)]
struct Bubble {
    t_go: f64,
    at: Option<(V2, V2)>,
    t_end: f64,
    t_pt: f64,
}

/// ON REPEAT: when the rewind starts, and once it has: since when, for how long, the path back and its length.
#[derive(Clone, Debug)]
struct Repeat {
    t_go: f64,
    back: Option<(f64, f64, Vec<V2>, f64)>,
    hp: f64,
}

/// A tripwire: its ends, when it arms and dies, and whether it has gone off.
#[derive(Clone, Debug)]
struct Wire {
    a: V2,
    b: V2,
    t_arm: f64,
    t_end: f64,
    used: bool,
}

/// An earworm: the dart, then the ride.
#[derive(Clone, Debug)]
struct Worm {
    t_end: f64,
    /// Latched: the angle it sits at round the enemy, until when, and its next trill.
    on: Option<(f64, f64, f64)>,
}

/// A flight of its own (the rocket, the spring, the speck).
#[derive(Clone, Debug)]
struct Flight {
    t_lock: f64,
    t_go: f64,
    aim: f64,
    locked: bool,
    going: bool,
    leg: i64,
    hit: bool,
}

/// A lap round the enemy: a ring drawn round where it stood.
#[derive(Clone, Debug)]
struct Lap {
    c: V2,
    r: f64,
    /// The angle the line starts at.
    a0: f64,
    hand: f64,
    last: f64,
    swept: f64,
    t_end: f64,
    t_pt: f64,
    pts: Vec<V2>,
    told: bool,
}

/// The octave leap.
#[derive(Clone, Debug)]
struct Leap {
    n: usize,
    t_up: f64,
    t_land: f64,
    at: V2,
    up: bool,
    locked: bool,
}

/// The family's sweep.
#[derive(Clone, Debug)]
struct Family {
    ax: usize,
    side: f64,
    first: i64,
    step: i64,
    t0: f64,
    fired: i64,
    told: i64,
}

/// The speck.
#[derive(Clone, Debug)]
struct Tiny {
    t_end: f64,
    dir: V2,
    t_hit: f64,
    /// The variant (0 the first; 4 tripwires, 5 tally, 6 batting), where this leg began, and the tally.
    kind: u8,
    from: V2,
    marks: i64,
}

/// A waltz under way: when it began, where the enemy was, and the rope points it is led to (point, rope, when).
type Dance = (f64, V2, Vec<(V2, usize, f64)>);

/// The waltz.
#[derive(Clone, Debug)]
struct Waltz {
    t_try: f64,
    /// Dancing: when it began, where the enemy was, and the rope points it is led to.
    dance: Option<Dance>,
    slams: i64,
}

/// The sling.
#[derive(Clone, Debug)]
struct Sling {
    n: i64,
    t_lock: f64,
    t_go: f64,
    aim: f64,
    locked: bool,
    /// The stone in the air: where, its direction, how far it has gone.
    stone: Option<(V2, V2, f64)>,
}

/// What a SOPRILLO SAX on the workbench remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// Its own radius (the shared one, or pocket size).
    rad: f64,
    n_att: i64,
    /// Until when it is dazed (after a scrape) or skids (after a rocket).
    dazed: f64,
    /// Its hit points and knockback boost after the last step, and where the fight's events ended then.
    hp: f64,
    boost: f64,
    ev_i: usize,
    worm: Option<Worm>,
    rocket: Option<Flight>,
    lap: Option<Lap>,
    /// Comes right back: armed until, by how hard a knock; and the spring under way (direction, until, hit).
    armed: (f64, f64),
    spring: Option<(V2, f64, f64, bool)>,
    /// When the rope lets it go.
    spring_go: f64,
    /// Styles: the two-beat count it last jabbed in, its last nip, the 8th it last darted in and where to.
    jab: i64,
    t_nip: f64,
    dart: (i64, V2),
    /// YOUR OWN SIZE: when it lands; and while the enemy is shrunk: until, and the enemy's own radius.
    shrink_at: Option<f64>,
    shrunk: Option<(f64, Option<f64>)>,
    /// EARS RINGING: when it lands, its aim and whether that has locked; and the enemy's ears ring until (and
    /// whether it dodged before).
    blast_at: Option<(f64, f64, bool)>,
    ringing: Option<(f64, bool)>,
    leap: Option<Leap>,
    family: Option<Family>,
    tiny: Option<Tiny>,
    waltz: Option<Waltz>,
    sling: Option<Sling>,
    world: Option<World>,
    toy: Option<Toy>,
    bubble: Option<Bubble>,
    /// HELIUM: the enemy floats until, its own weight, and whether it dodged before.
    float: Option<(f64, Option<f64>, bool)>,
    /// ON REPEAT: where the enemy has been lately (time, place), and the rewind.
    trail: Vec<(f64, V2)>,
    repeat: Option<Repeat>,
    wires: Vec<Wire>,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn dir(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// `th` turned toward `to` by at most `max`.
fn turn(th: f64, to: f64, max: f64) -> f64 {
    th + clamp(geom::wrap(to - th), -max, max)
}

/// `v` turned by `a` radians.
fn rot(v: V2, a: f64) -> V2 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    [c * v[0] - s * v[1], s * v[0] + c * v[1]]
}

/// Whether fighter `k` is a SOPRILLO SAX on the workbench.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].cfg.name == NAME
}

/// The main attacks switched on, in their order (EARWORM alone when none is).
fn attacks(f: &Fight) -> Vec<usize> {
    let on: Vec<usize> = (0..3).filter(|i| lab::has(f, ["QA1", "QA2", "QA3"][*i])).collect();
    if on.is_empty() { vec![0] } else { on }
}

/// The style switched on: 1 flyweight, 2 pest, 3 dart and freeze, 0 none.
fn style(f: &Fight) -> u8 {
    (1..=3u8)
        .find(|i| lab::has(f, ["QS1", "QS2", "QS3"][usize::from(*i) - 1]))
        .unwrap_or(0)
}

/// The special of a slot: its code's number, its name and its kind.
fn special(f: &Fight, slot: Slot) -> (u8, &'static str, &'static str) {
    match slot {
        Slot::Unlock1 if lab::has(f, "QU2") => (2, "EARS RINGING", "ringing"),
        Slot::Unlock1 => (1, "YOUR OWN SIZE", "shrink"),
        Slot::Unlock2 if lab::has(f, "QV2") => (2, "THE WHOLE FAMILY", "family"),
        Slot::Unlock2 if lab::has(f, "QV3") => (3, "SMALL WORLD", "world"),
        Slot::Unlock2 if lab::has(f, "QV4") => (4, "WIND-UP TOY", "toy"),
        Slot::Unlock2 if lab::has(f, "QV5") => (5, "HELIUM", "helium"),
        Slot::Unlock2 if lab::has(f, "QV6") => (6, "ON REPEAT", "repeat"),
        Slot::Unlock2 => (1, "OCTAVE LEAP", "leap"),
        Slot::Low if lab::has(f, "QL2") => (2, "WALTZING", "waltz"),
        Slot::Low if lab::has(f, "QL3") => (3, "DAVID AND GOLIATH", "sling"),
        Slot::Low if lab::has(f, "QL4") => (4, "33 CENTIMETRES", "tiny"),
        Slot::Low if lab::has(f, "QL5") => (5, "33 CENTIMETRES", "tiny"),
        Slot::Low if lab::has(f, "QL6") => (6, "33 CENTIMETRES", "tiny"),
        Slot::Low => (1, "33 CENTIMETRES", "tiny"),
    }
}

/// What the `ability` event of fighter `k`'s slot says (its name and kind): the try-out's, for a soprillo on the
/// workbench.
pub fn title(f: &Fight, k: usize, slot: Slot) -> Option<(String, String)> {
    on(f, k).then(|| {
        let (_, name, kind) = special(f, slot);
        (name.to_string(), kind.to_string())
    })
}

/// A hit of the soprillo on its enemy. `QD15` in the fight's `lab` makes every one of them 1.5 times as hard (the
/// workbench's tuning knob).
fn hurt(f: &mut Fight, k: usize, dmg: f64, kind: &str, at: V2, sub: i64) -> bool {
    let amp = f
        .rules
        .lab
        .iter()
        .find_map(|c| c.strip_prefix("QD").and_then(|n| n.parse::<f64>().ok()))
        .map_or(1.0, |n| n / 10.0);
    f.damage(k, 1 - k, dmg * amp, kind, at, sub)
}

/// A point held inside the ropes, `pad` from them.
fn inside(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = (f.rules.a - pad).max(0.0);
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// The first step of a fight: pocket size.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.soprillo[k].ready {
        return;
    }
    let small = lab::has(f, "QB1");
    let rad = f.rules.r * if small { POCKET } else { 1.0 };
    let hp = f.balls[k].hp;
    let s = &mut f.brain.soprillo[k];
    s.ready = true;
    s.rad = rad;
    s.hp = hp;
    s.jab = i64::MIN;
    s.t_nip = f64::NEG_INFINITY;
    s.dart = (i64::MIN, [0.0, 0.0]);
    s.armed = (f64::NEG_INFINITY, 0.0);
    if small {
        f.balls[k].rad = Some(rad);
        f.balls[k].mass = Some(POCKET_MASS);
        f.ev("fx_size", k as i64, vec![fv(POCKET), fv(0.0)]);
    }
}

/// Whether its body is taken by something that leaves no room for a main attack.
fn busy(s: &State) -> bool {
    s.worm.is_some()
        || s.rocket.is_some()
        || s.lap.is_some()
        || s.spring.is_some()
        || s.shrink_at.is_some()
        || s.blast_at.is_some()
        || s.leap.is_some()
        || s.tiny.is_some()
        || s.waltz.is_some()
        || s.sling.is_some()
        || s.toy.as_ref().is_some_and(|x| x.march.is_none())
        || s.world.as_ref().is_some_and(|w| w.on)
}

/// Whether it flies or rides by itself (the engine's own movement leaves it alone).
fn carried(s: &State) -> bool {
    s.worm.as_ref().is_some_and(|w| w.on.is_some())
        || s.rocket.as_ref().is_some_and(|r| r.going)
        || s.spring.is_some()
        || s.leap.as_ref().is_some_and(|l| l.up)
        || s.tiny.is_some()
        || s.waltz.as_ref().is_some_and(|w| w.dance.is_some())
        || s.world.as_ref().is_some_and(|w| w.on)
}

/// The fighter's beat: its main attack starts.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    if busy(&f.brain.soprillo[k]) || t < f.brain.soprillo[k].dazed || kb.rem_euclid(4) != 0 {
        return;
    }
    if f.balls[k].boost > STAGGER {
        return;
    }
    let atts = attacks(f);
    let n = f.brain.soprillo[k].n_att;
    let att = atts[(n.rem_euclid(atts.len() as i64)) as usize];
    let o = 1 - k;
    let me = f.balls[k].p;
    match att {
        0 => {
            f.brain.soprillo[k].worm = Some(Worm {
                t_end: t + WORM_TRY * beat,
                on: None,
            });
            f.ev("tell", k as i64, vec![fv(0.4 * beat)]);
        }
        1 => {
            let a = ang(geom::sub(f.balls[o].p, me));
            f.balls[k].th = a;
            f.brain.soprillo[k].rocket = Some(Flight {
                t_lock: t + ROCKET_LOCK * beat,
                t_go: t + ROCKET_GO * beat,
                aim: a,
                locked: false,
                going: false,
                leg: 0,
                hit: false,
            });
            f.ev("fx_rocket", k as i64, vec![fv(ROCKET_GO * beat)]);
            f.ev("tell", k as i64, vec![fv(ROCKET_GO * beat)]);
        }
        _ => {
            // the ring: round where the enemy stands now, kept inside the ropes
            let rad = f.brain.soprillo[k].rad;
            let r = radius(f, o) + rad + LAP_GAP;
            let c = inside(f, f.balls[o].p, r + rad + 0.02);
            let rel = geom::sub(me, c);
            let hand = f.brain.minds[k].side;
            f.brain.soprillo[k].lap = Some(Lap {
                c,
                r,
                a0: ang(rel),
                hand,
                last: ang(rel),
                swept: 0.0,
                t_end: t + LAP_BEATS * beat,
                t_pt: f64::NEG_INFINITY,
                pts: Vec::new(),
                told: false,
            });
            f.ev(
                "fx_lap",
                k as i64,
                vec![fv(hand), fv(r), fv(LAP_BEATS * beat), fv(c[0]), fv(c[1])],
            );
        }
    }
    f.brain.soprillo[k].n_att = n + 1;
}

/// Flies ball `k` by itself for one step: straight along `d` at `speed`, off the ropes like a ray. Returns its new
/// direction and the rope it met (axis, side), with the `rope` event written.
fn fly(f: &mut Fight, k: usize, d: V2, speed: f64, dt: f64) -> (V2, Option<(usize, f64)>) {
    let lim = f.rules.a - radius(f, k);
    let mut d = unit(d);
    let mut p = geom::add(f.balls[k].p, geom::scale(d, speed * dt));
    let mut met = None;
    for ax in 0..2 {
        if p[ax].abs() > lim {
            p[ax] = lim.copysign(p[ax]) * 2.0 - p[ax];
            d[ax] = -d[ax];
            met = Some((ax, 1.0f64.copysign(p[ax])));
        }
    }
    p = inside(f, p, radius(f, k));
    f.balls[k].p = p;
    f.balls[k].v = geom::scale(d, f.rules.v);
    if let Some((ax, side)) = met {
        let data = vec![iv(ax as i64), iv(side as i64), fv(p[0]), fv(p[1]), fv(speed)];
        f.ev("rope", k as i64, data);
    }
    (d, met)
}

/// A new leg's direction off a rope: the bounce `d`, bent toward the enemy by at most `bend` degrees.
fn bent(f: &Fight, k: usize, d: V2, bend: f64, speed: f64) -> V2 {
    let o = 1 - k;
    let me = f.balls[k].p;
    let far = geom::norm(geom::sub(f.balls[o].p, me));
    let to = geom::add(f.balls[o].p, lead(f, me, o, far / speed));
    let want = ang(geom::sub(to, me));
    dir(turn(ang(d), want, geom::radians(bend)))
}

/// Whether the step from `p0` to the ball's place now passed through the enemy.
fn through(f: &Fight, k: usize, p0: V2, pad: f64) -> bool {
    let o = 1 - k;
    let q = geom::seg_pt(f.balls[o].p, p0, f.balls[k].p);
    geom::norm(geom::sub(f.balls[o].p, q)) < radius(f, o) + pad && !f.balls[o].held
}

/// The rope fighter `who` met since the events at `from`, if any: where.
fn roped(f: &Fight, from: usize, who: usize) -> Option<V2> {
    f.events[from.min(f.events.len())..]
        .iter()
        .find(|e| e.kind == "rope" && e.fields[0] == Value::Int(who as i64))
        .map(|e| match (&e.fields[3], &e.fields[4]) {
            (Value::Float(x), Value::Float(y)) => [*x, *y],
            _ => [0.0, 0.0],
        })
}

/// The fighter's step: everything it has under way.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let mut s = std::mem::take(&mut f.brain.soprillo[k]);
    let r_o = radius(f, o);
    let lost = s.hp - f.balls[k].hp;
    let was_carried = carried(&s);

    // ---- pocket size: a knock sends it farther
    let boost = f.balls[k].boost;
    let knocked = boost > s.boost + 1e-9;
    if knocked && lab::has(f, "QB1") {
        f.balls[k].boost = boost * POCKET_KNOCK;
    }
    // ---- comes right back: sent flying, the first rope it meets is its springboard
    if lab::has(f, "QB2") {
        if knocked && f.balls[k].boost >= SPRING_KNOCK {
            s.armed = (t + SPRING_SECS, f.balls[k].boost);
        }
        if t < s.armed.0
            && !was_carried
            && let Some(at) = roped(f, s.ev_i, k)
        {
            let me = f.balls[k].p;
            let to = geom::add(f.balls[o].p, lead(f, me, o, 0.25));
            let d = unit(geom::sub(to, me));
            let far = geom::norm(geom::sub(to, me)) + 1.2;
            s.spring_go = t + SPRING_STRETCH;
            s.spring = Some((d, s.spring_go + far / SPRING_SPEED, s.armed.1, false));
            s.armed.0 = f64::NEG_INFINITY;
            s.worm = None;
            s.lap = None;
            s.rocket = None;
            f.balls[k].held = true;
            f.balls[k].boost = 0.0;
            f.ev(
                "spring",
                k as i64,
                vec![fv(at[0]), fv(at[1]), fv(d[0]), fv(d[1]), fv(s.armed.1)],
            );
        }
    }
    if t < s.spring_go {
        // the rope stretches under it, and it takes its aim
        if let Some(sp) = &mut s.spring {
            let me = f.balls[k].p;
            let to = geom::add(f.balls[o].p, lead(f, me, o, 0.1));
            if geom::norm(geom::sub(to, me)) > 0.2 {
                sp.0 = unit(geom::sub(to, me));
            }
        }
    } else if let Some((d, t_end, power, mut hit)) = s.spring.take() {
        let p0 = f.balls[k].p;
        let (d, met) = fly(f, k, d, SPRING_SPEED, dt);
        if !hit && through(f, k, p0, s.rad * 0.8) {
            hit = true;
            let at = f.balls[o].p;
            if hurt(f, k, DMG_SPRING + DMG_SPRING_MORE * power.min(2.5), "spring", at, 0) {
                f.knock(o, d, 0.6);
            }
        }
        if t >= t_end || met.is_some() {
            f.balls[k].held = false;
            let at = f.balls[k].p;
            f.ev("spring_end", k as i64, vec![fv(at[0]), fv(at[1])]);
        } else {
            s.spring = Some((d, t_end, power, hit));
        }
    }

    // ---- the styles' own small hits
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let rel = geom::sub(foe, me);
    let gap = geom::norm(rel) - r_o - s.rad;
    let free = !busy(&s) && t >= s.dazed && !f.balls[o].held;
    match style(f) {
        1 => {
            // the blink: once in every four beats it is gone from where it stood and stands on the far
            // side of the enemy, which is cut on the way through
            let cyc = (t - f.rules.t_fight) / beat;
            let n = (cyc / BLINK_BEATS).floor() as i64;
            let own = !f.balls[k].held && s.tiny.is_none();
            // where it would land: straight through the enemy if there is room behind it, else a little to one
            // side, as long as the way there still goes through the enemy. With no such place it waits.
            let mut land = None;
            if free && own && n != s.jab && cyc - BLINK_BEATS * n as f64 >= 0.5 && gap < BLINK_RANGE && gap > BLINK_ROOM
            {
                let lim = (f.rules.a - s.rad).max(0.0);
                let a0 = ang(unit(rel));
                'find: for past in [BLINK_PAST, 0.5 * BLINK_PAST] {
                    let far = r_o + s.rad + past;
                    for turn in [0.0, 0.35, -0.35, 0.7, -0.7] {
                        let q = geom::add(foe, geom::scale(dir(a0 + turn), far));
                        let leg = geom::sub(q, me);
                        let along = clamp(geom::dot(rel, leg) / geom::dot(leg, leg).max(1e-9), 0.0, 1.0);
                        let miss = geom::norm(geom::sub(rel, geom::scale(leg, along)));
                        if q[0].abs() <= lim && q[1].abs() <= lim && miss <= r_o + 0.6 * s.rad {
                            land = Some(q);
                            break 'find;
                        }
                    }
                }
            }
            if let Some(to) = land {
                s.jab = n;
                let u = unit(rel);
                let onward = unit(geom::sub(to, me));
                f.balls[k].p = to;
                f.balls[k].v = geom::scale(onward, f.rules.v);
                let at = geom::sub(foe, geom::scale(u, r_o));
                let hit = hurt(f, k, DMG_JAB, "jab", at, 0);
                if hit {
                    f.knock(o, onward, 0.25);
                }
                // for the picture: where it left, where it stands now, where the enemy was, whether it cut
                f.ev(
                    "fx_blink",
                    k as i64,
                    vec![
                        fv(me[0]),
                        fv(me[1]),
                        fv(to[0]),
                        fv(to[1]),
                        fv(foe[0]),
                        fv(foe[1]),
                        fv(if hit { 1.0 } else { 0.0 }),
                    ],
                );
            }
        }
        2 => {
            // the nip: from behind, where the enemy is not heading
            let behind = geom::dot(unit(f.balls[o].v), unit(rel)) > 0.2;
            if free && behind && gap < 0.16 && t > s.t_nip + NIP_GAP * beat {
                s.t_nip = t;
                let at = geom::add(me, geom::scale(unit(rel), s.rad));
                hurt(f, k, DMG_NIP, "nip", at, 0);
            }
        }
        _ => {}
    }

    // ---- EARWORM
    if let Some(mut w) = s.worm.take() {
        let mut keep = true;
        match w.on {
            None => {
                if gap < 0.2 && !f.balls[o].held && f.balls[k].boost <= STAGGER {
                    let a = ang(geom::sub(me, foe));
                    w.on = Some((a, t + WORM_BEATS * beat, t + 0.25 * beat));
                    f.balls[k].held = true;
                    f.ev("latch", k as i64, vec![fv(me[0]), fv(me[1]), fv(WORM_BEATS * beat)]);
                } else if t >= w.t_end || f.balls[k].boost > STAGGER {
                    f.ev("worm_miss", k as i64, vec![]);
                    keep = false;
                }
            }
            Some((mut a, t_off, mut t_tick)) => {
                // it rides on the side the enemy is not heading for
                let back = ang(geom::scale(f.balls[o].v, -1.0));
                a = turn(a, back, 2.0 * dt);
                let at = geom::add(foe, geom::scale(dir(a), r_o + s.rad * 0.8));
                let lim = f.rules.a - s.rad * 0.4;
                let on_for = t - (t_off - WORM_BEATS * beat);
                let scraped = on_for > WORM_GRACE * beat
                    && (roped(f, s.ev_i, o).is_some() || at[0].abs() > lim || at[1].abs() > lim);
                let hit_off = lost > WORM_OFF * WORM_GUARD * f.rules.dmg_scale;
                f.balls[k].p = inside(f, at, s.rad);
                if scraped || hit_off {
                    let me = f.balls[k].p;
                    f.balls[k].held = false;
                    f.balls[k].v = geom::scale(unit(geom::scale(me, -1.0)), f.rules.v);
                    if scraped {
                        f.damage(o, k, DMG_SCRAPE, "scrape", me, 0);
                        s.dazed = t + DAZE_BEATS * beat;
                    }
                    f.knock(k, geom::sub(me, foe), 0.7);
                    f.ev(
                        "unlatch",
                        k as i64,
                        vec![fv(me[0]), fv(me[1]), iv(if scraped { 1 } else { 2 })],
                    );
                    keep = false;
                } else if t >= t_off {
                    let me = f.balls[k].p;
                    f.balls[k].held = false;
                    let away = geom::sub(me, foe);
                    f.balls[k].v = geom::scale(unit(away), f.rules.v);
                    let at = geom::add(foe, geom::scale(dir(a), r_o));
                    if hurt(f, k, DMG_KICK, "kick", at, 0) {
                        f.knock(o, geom::scale(away, -1.0), KICK_KNOCK);
                    }
                    f.balls[k].boost = f.balls[k].boost.max(0.4);
                    f.ev("unlatch", k as i64, vec![fv(me[0]), fv(me[1]), iv(0)]);
                    keep = false;
                } else {
                    if t + 1e-9 >= t_tick {
                        t_tick += WORM_GAP * beat;
                        let at = geom::add(foe, geom::scale(dir(a), r_o));
                        hurt(f, k, DMG_WORM, "worm", at, 0);
                    }
                    w.on = Some((a, t_off, t_tick));
                }
            }
        }
        if keep {
            s.worm = Some(w);
        }
    }

    // ---- POCKET ROCKET
    if let Some(mut q) = s.rocket.take() {
        let mut keep = true;
        if !q.going {
            if t > q.t_go + beat {
                // knocked about for too long: the fuse fizzles
                f.ev("rocket_end", k as i64, vec![fv(me[0]), fv(me[1])]);
                keep = false;
            } else {
                if !q.locked {
                    let to = geom::add(foe, lead(f, me, o, 0.3));
                    q.aim = turn(q.aim, ang(geom::sub(to, me)), ROCKET_CREEP * dt);
                    if t + 1e-9 >= q.t_lock {
                        q.locked = true;
                        let lane = Shape::Line {
                            p0: me,
                            u: dir(q.aim),
                            len: 2.0 * f.rules.a,
                            half: 0.55,
                        };
                        tells::publish(f, k, lane, q.t_go + 0.35);
                        f.ev("rocket_lock", k as i64, vec![fv(me[0]), fv(me[1]), fv(q.aim)]);
                    }
                }
                f.balls[k].th = q.aim;
                if t + 1e-9 >= q.t_go && f.balls[k].boost <= STAGGER && q.locked {
                    q.going = true;
                    q.leg = 1;
                    q.t_lock = t;
                    f.balls[k].held = true;
                    f.balls[k].boost = 0.0;
                    f.ev("rocket", k as i64, vec![fv(me[0]), fv(me[1]), fv(q.aim), iv(1)]);
                }
            }
        } else {
            let p0 = f.balls[k].p;
            let (d, met) = fly(f, k, dir(q.aim), ROCKET_SPEED, dt);
            q.aim = ang(d);
            if !q.hit && through(f, k, p0, s.rad * 0.8) {
                q.hit = true;
                let at = f.balls[o].p;
                if hurt(
                    f,
                    k,
                    DMG_ROCKET + DMG_ROCKET_MORE * (q.leg - 1) as f64,
                    "rocket",
                    at,
                    q.leg,
                ) {
                    f.knock(o, perp(d), ROCKET_KNOCK);
                }
            }
            if met.is_some() && t - q.t_lock < 0.12 {
                // a corner: both ropes are one bounce
                q.aim = ang(bent(f, k, d, ROCKET_BEND, ROCKET_SPEED));
            } else if met.is_some() {
                q.t_lock = t;
                if q.leg >= ROCKET_LEGS {
                    f.balls[k].held = false;
                    let at = f.balls[k].p;
                    s.dazed = t + SKID_BEATS * beat;
                    f.ev("rocket_end", k as i64, vec![fv(at[0]), fv(at[1])]);
                    keep = false;
                } else {
                    q.leg += 1;
                    q.hit = false;
                    let d = bent(f, k, d, ROCKET_BEND, ROCKET_SPEED);
                    q.aim = ang(d);
                    let at = f.balls[k].p;
                    let lane = Shape::Line {
                        p0: at,
                        u: d,
                        len: 2.0 * f.rules.a,
                        half: 0.55,
                    };
                    tells::publish(f, k, lane, t + 0.6);
                    f.ev("rocket", k as i64, vec![fv(at[0]), fv(at[1]), fv(q.aim), iv(q.leg)]);
                }
            }
        }
        if keep {
            s.rocket = Some(q);
        }
    }

    // ---- RUN RINGS
    if let Some(mut lp) = s.lap.take() {
        let a = ang(geom::sub(me, lp.c));
        lp.swept += geom::wrap(a - lp.last);
        lp.last = a;
        if t >= lp.t_pt + 0.035 {
            lp.t_pt = t;
            lp.pts.push(me);
            f.ev("fx_lap_pt", k as i64, vec![fv(me[0]), fv(me[1])]);
        }
        // the line it has drawn is a fence: the enemy cannot cross it, only leave by the gap still open
        let rel_o = geom::sub(foe, lp.c);
        let (d_o, a_o) = (geom::norm(rel_o), ang(rel_o));
        let along = geom::wrap(a_o - lp.a0) * lp.swept.signum();
        let along = if along < 0.0 { along + dmath::TAU } else { along };
        let reach_in = lp.r - r_o * 0.55;
        if !f.balls[o].held && along < lp.swept.abs() - 0.12 && d_o > reach_in && d_o < lp.r + r_o * 0.5 {
            let p = geom::add(lp.c, geom::scale(unit(rel_o), reach_in));
            f.balls[o].p = p;
            if !lp.told {
                // and it knows it is being fenced in
                lp.told = true;
                tells::publish(f, k, Shape::Circle { c: lp.c, r: lp.r }, t + 0.7 * beat);
            }
        }
        let full = dmath::TAU * LAP_CLOSE;
        if lp.swept.abs() >= full {
            let foe = f.balls[o].p;
            let hit = geom::norm(geom::sub(foe, lp.c)) < lp.r && !f.balls[o].held;
            f.ev(
                "ring_snap",
                k as i64,
                vec![fv(lp.c[0]), fv(lp.c[1]), fv(lp.r), iv(i64::from(hit))],
            );
            if hit && hurt(f, k, DMG_RING, "ring", foe, 0) {
                let b = &mut f.balls[o];
                b.stun = b.stun.max(RING_HOLD * beat);
            }
        } else if t >= lp.t_end || f.balls[k].boost > LAP_BREAK {
            f.ev("ring_break", k as i64, vec![]);
        } else {
            s.lap = Some(lp);
        }
    }

    // ---- YOUR OWN SIZE
    if let Some(t_hit) = s.shrink_at
        && t + 1e-9 >= t_hit
    {
        s.shrink_at = None;
        let hit = geom::norm(rel) - r_o < SHRINK_REACH && !f.balls[o].held;
        let secs = SHRINK_BEATS * beat;
        f.ev("shrink", k as i64, vec![iv(i64::from(hit)), fv(secs), fv(SHRINK_X)]);
        if hit && hurt(f, k, DMG_SHRINK, "shrink", foe, 0) {
            let own = f.balls[o].rad;
            f.balls[o].rad = Some(r_o * SHRINK_X);
            s.shrunk = Some((t + secs, own));
        }
    }
    if let Some((t_end, own)) = s.shrunk
        && t >= t_end
    {
        f.balls[o].rad = own;
        let p = inside(f, f.balls[o].p, radius(f, o));
        f.balls[o].p = p;
        s.shrunk = None;
        f.ev("shrink_end", k as i64, vec![]);
    }

    // ---- EARS RINGING
    if let Some((t_hit, mut aim, mut locked)) = s.blast_at {
        if !locked {
            let to = geom::add(foe, lead(f, me, o, 0.2));
            aim = turn(aim, ang(geom::sub(to, me)), 4.0 * dt);
            if t + 1e-9 >= t_hit - BLAST_LOCK * beat {
                locked = true;
                let lane = Shape::Line {
                    p0: me,
                    u: dir(aim),
                    len: BLAST_REACH,
                    half: BLAST_HALF,
                };
                tells::publish(f, k, lane, t_hit);
                let data = vec![
                    fv(me[0]),
                    fv(me[1]),
                    fv(aim),
                    fv(BLAST_HALF),
                    fv(BLAST_REACH),
                    fv(t_hit - t),
                ];
                f.ev("blast_lock", k as i64, data);
            }
        }
        f.balls[k].th = aim;
        s.blast_at = Some((t_hit, aim, locked));
        if t + 1e-9 >= t_hit {
            s.blast_at = None;
            let u = dir(aim);
            let along = geom::dot(rel, u);
            let across = geom::dot(rel, perp(u)).abs();
            let hit = along > -0.2 && along - r_o < BLAST_REACH && across < BLAST_HALF + r_o * 0.6 && !f.balls[o].held;
            let secs = RINGING_BEATS * beat;
            f.ev(
                "blast",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(aim), iv(i64::from(hit)), fv(secs)],
            );
            if hit && hurt(f, k, DMG_BLAST, "blast", foe, 0) {
                let dodged = f.brain.minds[o].dodges;
                f.brain.minds[o].dodges = false;
                s.ringing = Some((t + secs, dodged));
            }
        }
    }
    if let Some((t_end, dodged)) = s.ringing
        && t >= t_end
    {
        f.brain.minds[o].dodges = dodged;
        s.ringing = None;
        f.ev("ringing_end", k as i64, vec![]);
    }

    // ---- OCTAVE LEAP
    if let Some(mut l) = s.leap.take() {
        let mut keep = true;
        if t + 1e-9 >= l.t_up {
            if !l.up {
                l.up = true;
                l.locked = false;
                l.at = f.balls[k].p;
                f.balls[k].held = true;
                let data = vec![
                    fv(l.t_land - l.t_up),
                    fv(LEAP_HEIGHT),
                    iv(l.n as i64),
                    fv(l.at[0]),
                    fv(l.at[1]),
                    fv(LEAP_R + s.rad),
                ];
                f.ev("fx_leap", k as i64, data);
            }
            if t < l.t_land - LEAP_LOCK * beat {
                let to = geom::sub(f.balls[o].p, l.at);
                let go = (LEAP_CHASE * dt).min(geom::norm(to));
                l.at = inside(f, geom::add(l.at, geom::scale(unit(to), go)), s.rad + 1e-3);
            } else if !l.locked {
                l.locked = true;
                tells::publish(
                    f,
                    k,
                    Shape::Circle {
                        c: l.at,
                        r: LEAP_R + s.rad,
                    },
                    l.t_land,
                );
            }
            f.balls[k].p = l.at;
            if t + 1e-9 >= l.t_land {
                let away = geom::sub(f.balls[o].p, l.at);
                let d = geom::norm(away);
                let hit = d < LEAP_R + s.rad + r_o * 0.6 && !f.balls[o].held;
                let data = vec![
                    fv(l.at[0]),
                    fv(l.at[1]),
                    fv(LEAP_R + s.rad),
                    iv(i64::from(hit)),
                    iv(l.n as i64),
                ];
                f.ev("stomp", k as i64, data);
                if hit {
                    let at = f.balls[o].p;
                    if hurt(f, k, DMG_LEAP[l.n.min(2)], "stomp", at, l.n as i64) {
                        f.knock(o, if d > 1e-3 { away } else { f.balls[o].v }, LEAP_KNOCK);
                    }
                }
                if l.n >= 2 {
                    f.balls[k].held = false;
                    f.balls[k].v = geom::scale(unit(geom::scale(away, -1.0)), f.rules.v);
                    keep = false;
                } else {
                    // off the floor (or its head) again, a shorter hop each time
                    l.n += 1;
                    l.up = false;
                    l.t_up = t;
                    l.t_land = t + LEAP_AIR * beat * (1.0 - 0.15 * l.n as f64);
                }
            }
        }
        if keep {
            s.leap = Some(l);
        }
    }

    // ---- THE WHOLE FAMILY
    if let Some(mut fam) = s.family.take() {
        let other = 1 - fam.ax;
        let w = 2.0 * f.rules.a / FAM_LANES as f64;
        let half = f.rules.a;
        let centre = |i: i64| -half + w * (i as f64 + 0.5);
        let t_fire = |j: i64| fam.t0 + (FAM_WIND + FAM_GAP * j as f64) * beat;
        while fam.told < FAM_LANES && t + 1e-9 >= t_fire(fam.told) - beat {
            let i = fam.first + fam.step * fam.told;
            let mut p0 = [0.0, 0.0];
            p0[fam.ax] = fam.side * f.rules.a;
            p0[other] = centre(i);
            let mut u = [0.0, 0.0];
            u[fam.ax] = -fam.side;
            let lane = Shape::Line {
                p0,
                u,
                len: 2.0 * f.rules.a,
                half: w / 2.0,
            };
            tells::publish(f, k, lane, t_fire(fam.told));
            fam.told += 1;
        }
        while fam.fired < FAM_LANES && t + 1e-9 >= t_fire(fam.fired) {
            let j = fam.fired;
            let i = fam.first + fam.step * j;
            let foe = f.balls[o].p;
            let hit = (foe[other] - centre(i)).abs() < w / 2.0 + r_o * 0.35 && !f.balls[o].held;
            f.ev("fam_fire", k as i64, vec![iv(i), iv(j), iv(i64::from(hit))]);
            if hit {
                let dmg = DMG_FAM.0 + (DMG_FAM.1 - DMG_FAM.0) * j as f64 / (FAM_LANES - 1) as f64;
                if hurt(f, k, dmg, "family", foe, j) {
                    let mut away = [0.0, 0.0];
                    away[fam.ax] = -fam.side;
                    f.knock(o, away, FAM_KNOCK);
                }
            }
            fam.fired += 1;
        }
        if fam.fired < FAM_LANES {
            s.family = Some(fam);
        }
    }

    // ---- 33 CENTIMETRES
    if let Some(mut ty) = s.tiny.take() {
        let me = f.balls[k].p;
        let fast = ty.kind >= 4;
        let (speed, home, bend, gap) = if fast {
            (FAST_SPEED, FAST_HOME, FAST_BEND, FAST_GAP)
        } else {
            (TINY_SPEED, TINY_HOME, TINY_BEND, TINY_GAP)
        };
        let to = geom::sub(
            geom::add(f.balls[o].p, lead(f, me, o, if fast { 0.06 } else { 0.15 })),
            me,
        );
        let d = dir(turn(ang(ty.dir), ang(to), home * dt));
        let (mut d, met) = fly(f, k, d, speed, dt);
        if met.is_some() {
            d = bent(f, k, d, bend, speed);
            let at = f.balls[k].p;
            f.ev("fx_zip", k as i64, vec![fv(at[0]), fv(at[1]), fv(d[0]), fv(d[1])]);
            if ty.kind == 4 {
                // the leg it just flew stays on the floor
                let secs = WIRE_BEATS * beat;
                s.wires.push(Wire {
                    a: ty.from,
                    b: at,
                    t_arm: t + WIRE_ARM * beat,
                    t_end: t + secs,
                    used: false,
                });
                let data = vec![fv(ty.from[0]), fv(ty.from[1]), fv(at[0]), fv(at[1]), fv(secs)];
                f.ev("wire", k as i64, data);
            }
            ty.from = at;
        }
        ty.dir = d;
        if t > ty.t_hit + gap && through(f, k, me, s.rad * 0.5 + 0.1) {
            ty.t_hit = t;
            let at = f.balls[o].p;
            let dmg = match ty.kind {
                5 => DMG_TALLY_PASS,
                4 | 6 => DMG_FAST,
                _ => DMG_ZIP,
            };
            if hurt(f, k, dmg, "zip", at, 0) {
                if ty.kind == 5 {
                    ty.marks += 1;
                    f.ev("mark", k as i64, vec![iv(ty.marks)]);
                }
                if ty.kind == 6 {
                    f.knock(o, d, BAT_KNOCK);
                }
            }
        }
        if t >= ty.t_end {
            let rad = s.rad;
            f.balls[k].rad = (rad < f.rules.r).then_some(rad);
            f.balls[k].held = false;
            let at = inside(f, f.balls[k].p, rad);
            f.balls[k].p = at;
            f.ev("tiny_end", k as i64, vec![fv(at[0]), fv(at[1])]);
            if ty.kind == 5 && ty.marks > 0 {
                // every mark goes off at once
                let foe = f.balls[o].p;
                f.ev("marks_pop", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(ty.marks)]);
                if hurt(f, k, DMG_MARK * ty.marks as f64, "tally", foe, ty.marks) {
                    f.knock(o, geom::sub(foe, at), 0.9);
                }
            }
        } else {
            s.tiny = Some(ty);
        }
    }
    // the tripwires it left: one that has armed goes off under the enemy, once
    if !s.wires.is_empty() {
        let foe = f.balls[o].p;
        let mut wires = std::mem::take(&mut s.wires);
        for w in &mut wires {
            if !w.used && t >= w.t_arm && t < w.t_end && !f.balls[o].held {
                let q = geom::seg_pt(foe, w.a, w.b);
                if geom::norm(geom::sub(foe, q)) < r_o * 0.55 {
                    w.used = true;
                    f.ev("wire_hit", k as i64, vec![fv(q[0]), fv(q[1])]);
                    hurt(f, k, DMG_TRIP, "wire", q, 0);
                }
            }
        }
        wires.retain(|w| t < w.t_end && !w.used);
        s.wires = wires;
    }

    // ---- WALTZING
    if let Some(mut wz) = s.waltz.take() {
        let mut keep = true;
        let a = f.rules.a;
        match wz.dance.take() {
            None => {
                if gap < 0.14 && !f.balls[o].held && f.balls[k].boost <= STAGGER {
                    // the rope points it leads the enemy to, one a bar: the nearest rope first, then round the ring
                    let lim = a - r_o;
                    let near = |ax: usize, sg: f64| lim - sg * foe[ax];
                    let sides = [(0usize, 1.0f64), (1, 1.0), (0, -1.0), (1, -1.0)];
                    let first =
                        (0..4).min_by(|x, y| near(sides[*x].0, sides[*x].1).total_cmp(&near(sides[*y].0, sides[*y].1)));
                    let first = first.unwrap_or(0);
                    let mut stops = Vec::new();
                    for b in 0..WALTZ_BARS as usize {
                        let (ax, sg) = sides[(first + b) % 4];
                        let mut p = [0.0, 0.0];
                        p[ax] = sg * lim;
                        p[1 - ax] = if b == 0 {
                            clamp(foe[1 - ax], -lim * 0.6, lim * 0.6)
                        } else {
                            0.0
                        };
                        stops.push((p, ax, sg));
                    }
                    wz.dance = Some((t, foe, stops));
                    f.balls[k].held = true;
                    f.balls[o].held = true;
                    f.ev("waltz", k as i64, vec![fv(WALTZ_BAR * beat), iv(WALTZ_BARS)]);
                } else if t >= wz.t_try {
                    f.ev("waltz_miss", k as i64, vec![]);
                    keep = false;
                }
            }
            Some((t0, from, stops)) => {
                let bar = WALTZ_BAR * beat;
                let x = (t - t0) / bar;
                let b = (x.floor() as usize).min(stops.len() - 1);
                let u = clamp(x - b as f64, 0.0, 1.0);
                let p0 = if b == 0 { from } else { stops[b - 1].0 };
                let (p1, ax, sg) = stops[b];
                // the enemy is led along a curve that bows toward the middle, and the soprillo turns once round
                // it in the bar: on the count of one it is on the ring's side, pressing the enemy into the rope
                let ease = u * u * (3.0 - 2.0 * u);
                let bow = dmath::sin(dmath::PI * u) * 0.9;
                let mid = geom::scale(geom::add(p0, p1), 0.5);
                let pull = geom::scale(unit(geom::scale(mid, -1.0)), bow * (geom::norm(mid) / a).min(1.0));
                let e_at = inside(
                    f,
                    geom::add(geom::add(p0, geom::scale(geom::sub(p1, p0), ease)), pull),
                    r_o,
                );
                let mut inward = [0.0, 0.0];
                inward[ax] = -sg;
                let turn_a = ang(inward) + dmath::TAU * (1.0 - u);
                f.balls[o].p = e_at;
                let mine = geom::add(e_at, geom::scale(dir(turn_a), r_o + s.rad));
                f.balls[k].p = inside(f, mine, s.rad);
                if x >= (wz.slams + 1) as f64 {
                    let (p, ax, sg) = stops[wz.slams as usize];
                    wz.slams += 1;
                    let mut at = p;
                    at[ax] = sg * a;
                    f.ev(
                        "rope",
                        o as i64,
                        vec![iv(ax as i64), iv(sg as i64), fv(at[0]), fv(at[1]), fv(6.0)],
                    );
                    f.ev("waltz_slam", k as i64, vec![fv(at[0]), fv(at[1]), iv(wz.slams)]);
                    hurt(f, k, DMG_WALTZ, "waltz", at, wz.slams);
                }
                if wz.slams >= WALTZ_BARS || f.winner.is_some() {
                    f.balls[k].held = false;
                    f.balls[o].held = false;
                    let e_at = f.balls[o].p;
                    let away = geom::scale(e_at, -1.0);
                    f.balls[o].v = geom::scale(unit(away), f.rules.v);
                    f.balls[k].v = geom::scale(unit(geom::sub(f.balls[k].p, e_at)), f.rules.v);
                    f.knock(o, away, 1.0);
                    f.ev("waltz_end", k as i64, vec![fv(e_at[0]), fv(e_at[1])]);
                    keep = false;
                } else {
                    wz.dance = Some((t0, from, stops));
                }
            }
        }
        if keep {
            s.waltz = Some(wz);
        }
    }

    // ---- DAVID AND GOLIATH
    if let Some(mut sl) = s.sling.take() {
        let mut keep = true;
        if let Some((p, d, gone)) = sl.stone.take() {
            let go = STONE_SPEED * dt;
            let p1 = geom::add(p, geom::scale(d, go));
            let q = geom::seg_pt(f.balls[o].p, p, p1);
            let hit = geom::norm(geom::sub(f.balls[o].p, q)) < r_o + STONE_R && !f.balls[o].held;
            let out = p1[0].abs() > f.rules.a || p1[1].abs() > f.rules.a;
            if hit {
                let at = f.balls[o].p;
                f.ev("sling_hit", k as i64, vec![fv(at[0]), fv(at[1]), iv(1)]);
                if hurt(f, k, DMG_SLING, "sling", at, sl.n) {
                    f.knock(o, d, SLING_KNOCK);
                    let b = &mut f.balls[o];
                    b.stun = b.stun.max(SLING_STUN * beat);
                }
                keep = false;
            } else if out || gone > 9.0 {
                f.ev("sling_hit", k as i64, vec![fv(p1[0]), fv(p1[1]), iv(0)]);
                if sl.n >= STONES {
                    keep = false;
                } else {
                    sl.n += 1;
                    sl.locked = false;
                    sl.t_go = t + SLING_WHIRL * beat;
                    sl.t_lock = sl.t_go - SLING_LOCK * beat;
                    f.ev("sling", k as i64, vec![iv(sl.n), fv(SLING_WHIRL * beat)]);
                }
            } else {
                sl.stone = Some((p1, d, gone + go));
            }
        } else if f.balls[k].boost <= STAGGER {
            let me = f.balls[k].p;
            if !sl.locked {
                let far = geom::norm(rel);
                let to = geom::add(foe, lead(f, me, o, far / STONE_SPEED + SLING_LOCK * beat * 0.5));
                sl.aim = turn(sl.aim, ang(geom::sub(to, me)), SLING_CREEP * dt);
                if t + 1e-9 >= sl.t_lock {
                    sl.locked = true;
                    let lane = Shape::Line {
                        p0: me,
                        u: dir(sl.aim),
                        len: 3.0 * f.rules.a,
                        half: 0.45,
                    };
                    tells::publish(f, k, lane, sl.t_go + 0.3);
                    f.ev("sling_lock", k as i64, vec![fv(me[0]), fv(me[1]), fv(sl.aim)]);
                }
            }
            f.balls[k].th = sl.aim;
            if t + 1e-9 >= sl.t_go {
                let d = dir(sl.aim);
                let p = geom::add(me, geom::scale(d, s.rad));
                sl.stone = Some((p, d, 0.0));
                f.ev("sling_shot", k as i64, vec![fv(p[0]), fv(p[1]), fv(sl.aim)]);
            }
        } else if t + SLING_LOCK * beat > sl.t_go {
            // knocked as it takes aim: it has to take aim again
            sl.locked = false;
            sl.t_go = t + SLING_LOCK * beat * 1.5;
            sl.t_lock = t + SLING_LOCK * beat * 0.5;
        }
        if keep {
            s.sling = Some(sl);
        }
    }

    // ---- SMALL WORLD
    if let Some(mut w) = s.world.take() {
        let close = WORLD_CLOSE * beat;
        let open = WORLD_OPEN * beat;
        let small = WORLD_A.min(w.a0);
        let a_now = if t < w.t0 + close {
            w.a0 + (small - w.a0) * ((t - w.t0) / close)
        } else if t < w.t_end {
            small
        } else {
            small + (w.a0 - small) * ((t - w.t_end) / open).min(1.0)
        };
        f.rules.a = a_now;
        for b in 0..2 {
            let lim = (a_now - radius(f, b)).max(0.0);
            let p = f.balls[b].p;
            let q = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
            let pushed = geom::norm(geom::sub(p, q)) > 1e-6;
            f.balls[b].p = q;
            let moving = t > w.t0 + 0.35 * close && t < w.t0 + close;
            if b == o && pushed && moving && !w.squeezed && !f.balls[o].held {
                // the closing ropes carry it in a way, then catch it
                w.squeezed = true;
                f.ev("world_squeeze", k as i64, vec![fv(q[0]), fv(q[1])]);
                if hurt(f, k, DMG_SQUEEZE, "squeeze", q, 0) {
                    f.knock(o, geom::scale(q, -1.0), 0.9);
                }
            }
        }
        if t >= w.t0 + close && t < w.t_end && t > w.t_zap + WORLD_GAP * beat && !f.balls[o].held {
            // the ropes are live while the ring is small
            let p = f.balls[o].p;
            let lim = a_now - radius(f, o);
            if p[0].abs().max(p[1].abs()) > lim - 0.06 {
                w.t_zap = t;
                f.ev("world_zap", k as i64, vec![fv(p[0]), fv(p[1])]);
                if hurt(f, k, DMG_WIRE, "wire", p, 1) {
                    f.knock(o, geom::scale(p, -1.0), 0.8);
                }
            }
        }
        // it runs rings round the small ring, and nothing in there stops it: not the ropes, not the enemy
        if t < w.t_end && s.tiny.is_none() && s.spring.is_none() {
            let p0 = f.balls[k].p;
            let lim = (a_now - s.rad).max(0.0);
            let want_r = (small - s.rad - ORBIT_IN).max(0.3);
            let r0 = geom::norm(p0);
            let th0 = if r0 > 1e-6 { ang(p0) } else { 0.0 };
            let r = r0 + clamp(want_r - r0, -ORBIT_PULL * dt, ORBIT_PULL * dt);
            // it gathers speed as the ropes come in
            let up = clamp((t - w.t0) / close, 0.25, 1.0);
            let th = th0 + w.spin * dmath::TAU / (ORBIT_BEATS * beat) * up * dt;
            let q = geom::scale(dir(th), r);
            let p = [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)];
            let along = dir(th + w.spin * dmath::PI / 2.0);
            f.balls[k].p = p;
            f.balls[k].v = geom::scale(along, f.rules.v);
            f.balls[k].held = true;
            f.balls[k].boost = 0.0;
            if t > w.t_pass + ORBIT_GAP * beat && t > w.t0 + 0.5 * close && through(f, k, p0, s.rad * 0.4) {
                w.t_pass = t;
                let at = f.balls[o].p;
                f.ev(
                    "fx_orbit",
                    k as i64,
                    vec![fv(at[0]), fv(at[1]), fv(along[0]), fv(along[1])],
                );
                if hurt(f, k, DMG_ORBIT, "orbit", at, 0) {
                    // on its way past it sends the enemy at the live ropes
                    let out = if geom::norm(at) > 0.05 { unit(at) } else { along };
                    f.knock(o, geom::add(out, geom::scale(along, 0.6)), ORBIT_KNOCK);
                }
            }
        } else if w.on && t >= w.t_end {
            w.on = false;
            if s.tiny.is_none() {
                f.balls[k].held = false;
            }
        }
        if t >= w.t_end + open {
            f.rules.a = w.a0;
            f.ev("world_end", k as i64, vec![]);
        } else {
            s.world = Some(w);
        }
    }

    // ---- WIND-UP TOY
    if let Some(mut ty) = s.toy.take() {
        let mut keep = true;
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        if let Some((t_end, mut d, mut t_bonk, mut n)) = ty.march {
            let lim = f.rules.a - radius(f, o) - 0.04;
            let mut bonk = false;
            for ax in 0..2 {
                if foe[ax].abs() >= lim && foe[ax] * d[ax] > 0.0 {
                    d[ax] = -d[ax];
                    bonk = true;
                }
            }
            if bonk && t > t_bonk + TOY_GAP * beat {
                t_bonk = t;
                n += 1;
                f.ev("toy_bonk", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(n)]);
                hurt(f, k, DMG_BONK, "bonk", foe, n);
            }
            ty.march = Some((t_end, d, t_bonk, n));
            if t >= t_end {
                keep = false;
                f.brain.minds[o].dodges = ty.dodged;
                f.ev("toy_end", k as i64, vec![]);
            }
        } else if let Some(t_w) = ty.wind {
            if t >= t_w {
                // it lets go: the toy marches off, away from it, on a slant that takes it round the ring
                let away = geom::sub(foe, me);
                let sx = if away[0] >= 0.0 { 1.0 } else { -1.0 };
                let sy = if away[1] >= 0.0 { 1.0 } else { -1.0 };
                let d = if away[0].abs() >= away[1].abs() {
                    unit([sx * 0.8, sy * 0.6])
                } else {
                    unit([sx * 0.6, sy * 0.8])
                };
                let secs = TOY_BEATS * beat;
                ty.dodged = f.brain.minds[o].dodges;
                f.brain.minds[o].dodges = false;
                ty.march = Some((t + secs, d, f64::NEG_INFINITY, 0));
                f.ev("toy", k as i64, vec![fv(secs), fv(d[0]), fv(d[1])]);
            }
        } else {
            let gap = geom::norm(geom::sub(foe, me)) - radius(f, o) - s.rad;
            if gap < 0.2 && !f.balls[o].held && f.balls[k].boost <= STAGGER {
                let secs = TOY_WIND * beat;
                ty.wind = Some(t + secs);
                let b = &mut f.balls[o];
                b.stun = b.stun.max(secs);
                f.ev("toy_wind", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(secs)]);
            } else if t >= ty.t_try {
                keep = false;
                f.ev("toy_miss", k as i64, vec![]);
            }
        }
        if keep {
            s.toy = Some(ty);
        }
    }

    // ---- HELIUM
    if let Some(mut bb) = s.bubble.take() {
        let mut keep = true;
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        if bb.at.is_none() && t + 1e-9 >= bb.t_go {
            let d = unit(geom::sub(foe, me));
            let p = inside(f, geom::add(me, geom::scale(d, s.rad + BUB_R)), BUB_R);
            bb.at = Some((p, d));
            bb.t_pt = t;
            f.ev("bubble", k as i64, vec![fv(p[0]), fv(p[1]), fv(bb.t_end - t)]);
        }
        if let Some((mut p, mut d)) = bb.at {
            d = dir(turn(ang(d), ang(geom::sub(foe, p)), BUB_TURN * dt));
            let armed = t >= bb.t_go + BUB_ARM * beat;
            p = geom::add(p, geom::scale(d, if armed { BUB_SPEED } else { BUB_DRIFT } * dt));
            let lim = f.rules.a - BUB_R;
            for ax in 0..2 {
                if p[ax].abs() > lim {
                    p[ax] = lim.copysign(p[ax]);
                    d[ax] = -d[ax];
                }
            }
            bb.at = Some((p, d));
            if t >= bb.t_pt + 0.05 {
                bb.t_pt = t;
                f.ev("fx_bub_pt", k as i64, vec![fv(p[0]), fv(p[1])]);
            }
            if armed && geom::norm(geom::sub(foe, p)) < r_o + BUB_R * 0.5 && !f.balls[o].held && s.float.is_none() {
                // caught: it floats
                keep = false;
                let secs = FLOAT_BEATS * beat;
                let own = f.balls[o].mass;
                f.balls[o].mass = Some(FLOAT_MASS);
                let dodged = f.brain.minds[o].dodges;
                f.brain.minds[o].dodges = false;
                s.float = Some((t + secs, own, dodged));
                f.ev("float", k as i64, vec![fv(secs), fv(foe[0]), fv(foe[1])]);
            } else if t >= bb.t_end {
                keep = false;
                f.ev("bubble_miss", k as i64, vec![fv(p[0]), fv(p[1])]);
            }
        }
        if keep {
            s.bubble = Some(bb);
        }
    }
    if let Some((t_end, own, dodged)) = s.float {
        // every hit of the soprillo bats the balloon away
        let hits = f.events[s.ev_i.min(f.events.len())..]
            .iter()
            .filter(|e| e.kind == "hit" && e.fields[0] == Value::Int(k as i64))
            .count();
        if hits > 0 {
            let (me, foe) = (f.balls[k].p, f.balls[o].p);
            f.knock(o, geom::sub(foe, me), FLOAT_KNOCK);
        }
        if t >= t_end {
            s.float = None;
            f.balls[o].mass = own;
            f.brain.minds[o].dodges = dodged;
            let foe = f.balls[o].p;
            f.ev("pop", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            hurt(f, k, DMG_POP, "pop", foe, 0);
        }
    }

    // ---- ON REPEAT
    if special(f, Slot::Unlock2).2 == "repeat" {
        // where the enemy has been, these last beats
        if s.repeat.as_ref().is_none_or(|r| r.back.is_none()) {
            s.trail.push((t, f.balls[o].p));
        }
        let from = t - REP_BEATS * beat;
        let old = s.trail.iter().take_while(|x| x.0 < from).count();
        s.trail.drain(..old);
    }
    if let Some(mut rp) = s.repeat.take() {
        let mut keep = true;
        if let Some((t0, secs, path, far)) = &rp.back {
            let n = path.len();
            let u = clamp((t - t0) / secs, 0.0, 1.0) * (n - 1) as f64;
            let i = (u as usize).min(n - 2);
            let fr = u - i as f64;
            let p = geom::add(geom::scale(path[i], 1.0 - fr), geom::scale(path[i + 1], fr));
            f.balls[o].p = inside(f, p, radius(f, o));
            if t >= t0 + secs {
                keep = false;
                f.balls[o].held = false;
                let at = f.balls[o].p;
                let dmg = (DMG_REP.0 + DMG_REP.1 * far).min(DMG_REP.2);
                f.ev("repeat_end", k as i64, vec![fv(at[0]), fv(at[1]), fv(*far)]);
                if hurt(f, k, dmg, "repeat", at, 0) {
                    let b = &mut f.balls[o];
                    b.stun = b.stun.max(REP_STUN * beat);
                }
                s.trail.clear();
            }
        } else if rp.hp - f.balls[k].hp >= WORM_OFF {
            // a real hit while it winds the tape back, and the tape snaps
            keep = false;
            f.ev("repeat_break", k as i64, vec![]);
        } else if t + 1e-9 >= rp.t_go && !f.balls[o].held && s.trail.len() >= 8 {
            // the tape runs back: the enemy's last beats, newest first
            let path: Vec<V2> = s.trail.iter().rev().map(|x| x.1).collect();
            let far: f64 = path.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum();
            let secs = (s.trail[s.trail.len() - 1].0 - s.trail[0].0) / REP_FAST;
            f.balls[o].held = true;
            f.balls[o].boost = 0.0;
            let mut data = vec![fv(secs)];
            let stride = (path.len() / 14).max(1);
            for q in path.iter().step_by(stride) {
                data.push(fv(q[0]));
                data.push(fv(q[1]));
            }
            f.ev("repeat", k as i64, data);
            rp.back = Some((t, secs, path, far));
        } else if t >= rp.t_go + beat {
            keep = false;
            f.ev("repeat_break", k as i64, vec![]);
        }
        if keep {
            s.repeat = Some(rp);
        }
    }

    // its bell follows the enemy when nothing else aims it
    if s.rocket.is_none() && s.sling.is_none() && s.blast_at.is_none() {
        let th = f.balls[k].th;
        f.balls[k].th = turn(th, ang(geom::sub(f.balls[o].p, f.balls[k].p)), 6.0 * dt);
    }
    // how much of a hit lands on it: a rider is out of the enemy's reach, and a shrunk enemy hits like its size
    let mut guard = 1.0;
    if s.worm.as_ref().is_some_and(|w| w.on.is_some()) {
        guard *= WORM_GUARD;
    }
    if s.shrunk.is_some() {
        guard *= SHRINK_WEAK;
    }
    f.balls[k].resting = guard < 1.0;
    f.balls[k].guard = guard;
    s.hp = f.balls[k].hp;
    s.boost = f.balls[k].boost;
    s.ev_i = f.events.len();
    f.brain.soprillo[k] = s;
}

/// A special move of a soprillo on the workbench fires. `false`: fighter `k` is not one.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    ready(f, k);
    let cfg = f.balls[k].cfg;
    let slot = if std::ptr::eq(ab, &cfg.unlock1) {
        Slot::Unlock1
    } else if std::ptr::eq(ab, &cfg.unlock2) {
        Slot::Unlock2
    } else {
        Slot::Low
    };
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let (_, _, kind) = special(f, slot);
    let me = f.balls[k].p;
    let to_foe = ang(geom::sub(f.balls[o].p, me));
    // a special that takes its whole body cuts the main attack short
    let cut = |f: &mut Fight| {
        let s = &mut f.brain.soprillo[k];
        let riding = carried(s) && s.tiny.is_none();
        let had_lap = s.lap.take().is_some();
        let on_back = s.worm.as_ref().is_some_and(|w| w.on.is_some());
        s.worm = None;
        s.rocket = None;
        s.spring = None;
        if riding {
            f.balls[k].held = false;
        }
        if had_lap {
            f.ev("ring_break", k as i64, vec![]);
        }
        if on_back {
            let at = f.balls[k].p;
            f.ev("unlatch", k as i64, vec![fv(at[0]), fv(at[1]), iv(0)]);
        }
    };
    match kind {
        "shrink" => {
            let secs = SHRINK_WIND * beat;
            cut(f);
            f.brain.soprillo[k].shrink_at = Some(t + secs);
            f.ev("fx_shrink", k as i64, vec![fv(secs), fv(SHRINK_REACH)]);
            f.ev("tell", k as i64, vec![fv(secs)]);
        }
        "ringing" => {
            let secs = BLAST_WIND * beat;
            cut(f);
            f.brain.soprillo[k].blast_at = Some((t + secs, to_foe, false));
            f.ev("fx_blast", k as i64, vec![fv(secs)]);
            f.ev("tell", k as i64, vec![fv(secs)]);
        }
        "leap" => {
            cut(f);
            f.brain.soprillo[k].leap = Some(Leap {
                n: 0,
                t_up: t + LEAP_CROUCH * beat,
                t_land: t + (LEAP_CROUCH + LEAP_AIR) * beat,
                at: me,
                up: false,
                locked: false,
            });
            f.ev("fx_crouch", k as i64, vec![fv(LEAP_CROUCH * beat)]);
        }
        "family" => {
            // they stand along the rope nearest to it, and the sweep starts at the end far from the enemy
            let ax = usize::from(me[1].abs() > me[0].abs());
            let side = if me[ax] >= 0.0 { 1.0 } else { -1.0 };
            let up = f.balls[o].p[1 - ax] >= 0.0;
            let (first, step) = if up { (0, 1) } else { (FAM_LANES - 1, -1) };
            f.brain.soprillo[k].family = Some(Family {
                ax,
                side,
                first,
                step,
                t0: t,
                fired: 0,
                told: 0,
            });
            let data = vec![
                iv(ax as i64),
                fv(side),
                iv(first),
                iv(step),
                fv(FAM_WIND * beat),
                fv(FAM_GAP * beat),
            ];
            f.ev("family", k as i64, data);
        }
        "tiny" => {
            cut(f);
            let secs = TINY_BEATS * beat;
            let rad = f.brain.soprillo[k].rad * TINY_X;
            f.balls[k].rad = Some(rad);
            f.balls[k].held = true;
            f.balls[k].boost = 0.0;
            let (num, _, _) = special(f, slot);
            let kind = if num >= 4 { num } else { 0 };
            f.brain.soprillo[k].tiny = Some(Tiny {
                t_end: t + secs,
                dir: dir(to_foe),
                t_hit: f64::NEG_INFINITY,
                kind,
                from: me,
                marks: 0,
            });
            let data = vec![fv(secs), fv(TINY_X), fv(me[0]), fv(me[1]), iv(i64::from(kind))];
            f.ev("tiny", k as i64, data);
        }
        "world" => {
            if f.brain.soprillo[k].world.is_none() {
                cut(f);
                let a0 = f.rules.a;
                // round the way that meets the enemy sooner
                let foe = f.balls[o].p;
                let spin = if me[0] * foe[1] - me[1] * foe[0] >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                let (close, hold, open) = (WORLD_CLOSE * beat, WORLD_BEATS * beat, WORLD_OPEN * beat);
                f.brain.soprillo[k].world = Some(World {
                    t0: t,
                    t_end: t + close + hold,
                    a0,
                    t_zap: f64::NEG_INFINITY,
                    squeezed: false,
                    spin,
                    on: true,
                    t_pass: f64::NEG_INFINITY,
                });
                // the enemy knows the strip along every rope is closing
                let half = (a0 - WORLD_A) / 2.0;
                for (ax, side) in [(0usize, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
                    let mut p0 = [0.0, 0.0];
                    let mut u = [0.0, 0.0];
                    p0[ax] = side * (a0 - half);
                    p0[1 - ax] = -a0;
                    u[1 - ax] = 1.0;
                    let strip = Shape::Line {
                        p0,
                        u,
                        len: 2.0 * a0,
                        half,
                    };
                    tells::publish(f, k, strip, t + close);
                }
                f.ev(
                    "world",
                    k as i64,
                    vec![fv(close), fv(hold), fv(open), fv(WORLD_A), fv(a0), fv(spin)],
                );
            }
        }
        "toy" => {
            cut(f);
            f.brain.soprillo[k].toy = Some(Toy {
                t_try: t + TOY_TRY * beat,
                wind: None,
                march: None,
                dodged: true,
            });
            f.ev("toy_go", k as i64, vec![]);
        }
        "helium" => {
            if f.brain.soprillo[k].bubble.is_none() && f.brain.soprillo[k].float.is_none() {
                let secs = BUB_WIND * beat;
                f.brain.soprillo[k].bubble = Some(Bubble {
                    t_go: t + secs,
                    at: None,
                    t_end: t + secs + (BUB_ARM + BUB_BEATS) * beat,
                    t_pt: t,
                });
                f.ev("fx_bubble", k as i64, vec![fv(secs)]);
            }
        }
        "repeat" => {
            if f.brain.soprillo[k].repeat.is_none() {
                let secs = REP_WIND * beat;
                let hp = f.balls[k].hp;
                f.brain.soprillo[k].repeat = Some(Repeat {
                    t_go: t + secs,
                    back: None,
                    hp,
                });
                f.ev("fx_repeat", k as i64, vec![fv(secs)]);
            }
        }
        "waltz" => {
            cut(f);
            f.brain.soprillo[k].waltz = Some(Waltz {
                t_try: t + WALTZ_TRY * beat,
                dance: None,
                slams: 0,
            });
            f.ev("waltz_go", k as i64, vec![]);
        }
        _ => {
            cut(f);
            f.balls[k].th = to_foe;
            let t_go = t + SLING_WHIRL * beat;
            f.brain.soprillo[k].sling = Some(Sling {
                n: 1,
                t_lock: t_go - SLING_LOCK * beat,
                t_go,
                aim: to_foe,
                locked: false,
                stone: None,
            });
            f.ev("sling", k as i64, vec![iv(1), fv(SLING_WHIRL * beat)]);
        }
    }
    true
}

/// Standing where it is, facing the enemy.
fn stand(v: &View, pace: f64) -> Want {
    Want {
        dir: v.u,
        pace,
        turn: 900.0,
        accel: 30.0,
        ropes: true,
    }
}

/// Going toward `to` at `pace`.
fn go(to: V2, pace: f64, turn: f64) -> Want {
    Want {
        dir: unit(to),
        pace,
        turn,
        accel: 40.0,
        ropes: true,
    }
}

/// What a SOPRILLO SAX on the workbench wants for this step (`None`: the fighter is not one, and its starter's
/// footwork goes).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let t = f.t;
    let o = 1 - k;
    let s = &f.brain.soprillo[k];
    let rad = if s.rad > 0.0 { s.rad } else { f.rules.r };
    let quick = if lab::has(f, "QB1") { POCKET_PACE } else { 1.0 };
    if t < s.dazed {
        return Some(stand(v, 0.12));
    }
    if s.blast_at.is_some_and(|b| b.2) || s.sling.as_ref().is_some_and(|x| x.locked && x.stone.is_none()) {
        // the shriek and the sling plant their feet once they have locked
        return Some(stand(v, 0.0));
    }
    if s.sling.is_some() {
        // it whirls out of reach
        return Some(blocks::keep(v, 2.7, 1.15));
    }
    if let Some(l) = &s.leap
        && !l.up
    {
        return Some(stand(v, 0.0));
    }
    if s.waltz.is_some() {
        return Some(go(v.u, 2.6, 900.0));
    }
    if let Some(ty) = &s.toy
        && ty.march.is_none()
    {
        if ty.wind.is_some() {
            // it turns the key
            return Some(stand(v, 0.0));
        }
        let to = geom::sub(geom::add(v.foe, geom::scale(v.foe_v, 0.08)), v.me);
        return Some(go(to, WORM_PACE * quick, 900.0));
    }
    if s.worm.is_some() {
        // the dart: straight at it
        let to = geom::sub(geom::add(v.foe, geom::scale(v.foe_v, 0.08)), v.me);
        return Some(go(to, WORM_PACE * quick, 900.0));
    }
    if let Some(q) = &s.rocket {
        // the fuse burns: it backs off to take its run-up, and plants once it has locked
        if q.locked {
            return Some(stand(v, 0.0));
        }
        return Some(blocks::keep(v, 2.5, 1.2));
    }
    if let Some(lp) = &s.lap {
        // round the ring it is drawing
        let rel = geom::sub(lp.c, v.me);
        let far = geom::norm(rel);
        let radial = clamp((far - lp.r) / 0.3, -1.0, 1.0);
        let tg = geom::scale(perp(unit(rel)), -lp.hand);
        let to = geom::add(geom::scale(unit(rel), radial), tg);
        return Some(go(to, LAP_PACE * quick, 1400.0));
    }
    let mut w = match style(f) {
        1 => {
            // the flyweight: out of reach on one and two, in on three and four, never the same hand for long
            let n = v.cyc.floor() as i64;
            if n != f.brain.minds[k].cycle {
                f.brain.minds[k].cycle = n;
                if f.rng.random() < 0.45 {
                    f.brain.minds[k].side = -f.brain.minds[k].side;
                }
            }
            let v = View::of(f, k);
            let ph = v.cyc - 2.0 * (v.cyc / 2.0).floor();
            let d = if ph < 1.0 { FLY_FAR } else { FLY_NEAR - 0.6 + rad };
            let mut w = blocks::keep(&v, d, FLY_PACE);
            w.turn = 700.0;
            w.accel = 20.0;
            w
        }
        2 => {
            // the pest: the spot behind the enemy, where it is not heading
            let back = if geom::norm(v.foe_v) > 0.2 { unit(v.foe_v) } else { v.u };
            let spot = geom::sub(v.foe, geom::scale(back, radius(f, o) + rad + 0.04));
            let spot = inside(f, spot, rad);
            let to = geom::sub(spot, v.me);
            let far = geom::norm(to);
            // go round the body, not through it
            let through = geom::dot(unit(to), v.u) > 0.8 && far > v.dist;
            let to = if through {
                geom::add(unit(to), geom::scale(v.tg, 1.2))
            } else {
                to
            };
            go(to, clamp(far / 0.25, 0.3, PEST_PACE), 800.0)
        }
        3 => {
            // dart and freeze: one dash on every 8th, to a new spot round the enemy
            let i8 = (v.cyc * 2.0).floor() as i64;
            if i8 != f.brain.soprillo[k].dart.0 {
                let swing = geom::radians(45.0 + 50.0 * f.rng.random()) * f.brain.minds[k].side;
                if f.rng.random() < 0.3 {
                    f.brain.minds[k].side = -f.brain.minds[k].side;
                }
                let d = if i8.rem_euclid(4) == 3 { DART_FAR } else { DART_NEAR };
                let from = ang(geom::sub(v.me, v.foe));
                let to = inside(f, geom::add(v.foe, geom::scale(dir(from + swing), d)), rad + 0.05);
                f.brain.soprillo[k].dart = (i8, to);
                f.ev(
                    "fx_dart",
                    k as i64,
                    vec![fv(v.me[0]), fv(v.me[1]), fv(to[0]), fv(to[1])],
                );
            }
            let to = geom::sub(f.brain.soprillo[k].dart.1, v.me);
            let frac = v.cyc * 2.0 - i8 as f64;
            if frac < DART_SHARE && geom::norm(to) > 0.08 {
                Want {
                    dir: unit(to),
                    pace: DART_PACE,
                    turn: 3000.0,
                    accel: 90.0,
                    ropes: true,
                }
            } else {
                Want {
                    dir: v.u,
                    pace: 0.0,
                    turn: 3000.0,
                    accel: 90.0,
                    ropes: true,
                }
            }
        }
        _ => blocks::circle(v, 1.9, 1.1),
    };
    w.pace *= quick;
    // it reads the enemy's tells like everyone (a dart is already a sidestep)
    if style(f) != 3 && f.brain.minds[k].dodges {
        let v = View::of(f, k);
        w = blocks::dodge(f, k, &v, w);
    }
    Some(w)
}

/// What the soprillo's enemy `k` wants, given what its own brain wanted: with the soprillo on its back it makes
/// for the nearest rope to scrape it off, and with its ears ringing its footwork swings from side to side.
pub fn foe_want(f: &mut Fight, k: usize, w: Want) -> Want {
    let o = 1 - k;
    if !on(f, o) {
        return w;
    }
    let s = &f.brain.soprillo[o];
    if s.worm.as_ref().is_some_and(|x| x.on.is_some()) {
        let me = f.balls[k].p;
        let ax = usize::from(me[1].abs() > me[0].abs());
        let mut d = [0.0, 0.0];
        d[ax] = if me[ax] >= 0.0 { 1.0 } else { -1.0 };
        let pace = (f.rules.a - f.rules.r) / (WORM_CARRY * f.rules.beat) / f.rules.v;
        return Want {
            dir: d,
            pace,
            turn: 420.0,
            accel: 10.0,
            ropes: false,
        };
    }
    if let Some(ty) = &s.toy
        && let Some((t_end, d, _, _)) = ty.march
    {
        // a wound-up toy marches straight on, and runs down over its last beat
        let left = (t_end - f.t) / f.rules.beat;
        return Want {
            dir: d,
            pace: TOY_PACE * clamp(left, 0.35, 1.0),
            turn: 3000.0,
            accel: 60.0,
            ropes: false,
        };
    }
    if s.float.is_some() {
        // a balloon does not walk
        return Want {
            pace: 0.0,
            accel: 30.0,
            ..w
        };
    }
    if s.ringing.is_some() {
        let a = RINGING_SWING * dmath::sin(dmath::TAU * RINGING_HZ * f.t);
        return Want {
            dir: rot(w.dir, a),
            ..w
        };
    }
    w
}

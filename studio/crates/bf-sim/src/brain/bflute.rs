//! BASS FLUTE (a fighter of Dec 22, 2026), **the umbrella**: turn a bass flute over and it is an umbrella, a long
//! silver shaft with a J for a handle, carried by a polite gentleman in a bowler hat. Design:
//! `docs/studio/2026-12-22-bass-flute-design.md`.
//!
//! Its standard attack is **HOOK AND POP**, a loop of one bar with its blow on the bar's first beat:
//!
//! - beat 1, the pop: the canopy bursts open in the enemy's face and throws it off the cloth ([`pop`]);
//! - beat 2: it strolls behind the open canopy, which takes a third of what comes from the front and bounces whoever
//!   runs into it, and furls it on the half ([`FURL`]);
//! - beat 3: it flips the flute over, the J forward, and draws back; the lane it will take follows the enemy, is fixed
//!   a quarter of a beat before it goes, and shows on the floor. Nobody sidesteps the J (there is no time: a fighter
//!   that announced a dodge would only be caught all the same); what stops it is a heavy hit before it goes;
//! - beat 4: the J shoots out ([`CAST`]) and is there a quarter of a beat later. Near by ([`NEAR`], the usual case) it
//!   swings the enemy round the flute, far off it drags it in; if it meets nobody it catches the ropes beyond and
//!   pulls the flute there. The next bar's pop comes where they end up.
//!
//! The canopy has eight panels. A pop that lands loads [`PER_POP`] of them, a blow the canopy takes one (at most
//! [`TOKS`] a bar); with all eight loaded the next pop is the BIG POP, and it takes them all when it lands.
//!
//! Its level 2 special is JUST YOU ([`cloud`]), its level 3 UP AND AWAY ([`flight`]), its low-HP special ONE DROP
//! ([`storm`]). They start on a bar's first beat, one at a time, and the hook rests while they run. Puddles and, from
//! the first UP AND AWAY on, the wet floor make the enemy slide further when it is knocked ([`slide`]).
//!
//! Its cost: between the furl and the pop it has no guard at all, a heavy hit then breaks off the hook, and it is
//! frail ([`FRAIL`]).
//!
//! The engine holds what the J carries (`Ball::held`: the fight does not move it and nothing clashes with it); how high
//! anything is, is the picture's. Events, its own: `bf_open`; `bf_furl`; `bf_aim` (x, y); `bf_lane` (x, y, way x, y,
//! reach, seconds until it goes); `bf_cast` (x, y, way x, y, reach); `bf_catch` (0 a drag or 1 a swing, the enemy's
//! x, y, where it is brought x, y, the flute's x, y, where the flute goes x, y, seconds of the pull, and for a swing the
//! angle it starts at and the angle it turns); `bf_zip` (from x, y, to x, y, the rope x, y, seconds); `bf_slip` (the
//! hook lost it); `bf_break` (the hook broken off); `bf_pop` (x, y, way x, y, radius, 1 for the big one, 1 when it
//! hit, panels loaded before, panels loaded after); `bf_tok` (x, y, panels loaded, 1 for a bounce); `bf_puddle` (x, y,
//! radius, seconds it lasts). Hits: `pop`, `bigpop`, `bump` (off the canopy).

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::{Want, clamp, unit};
use crate::ball::Slot;
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod cloud;
pub mod flight;
pub mod storm;
#[cfg(test)]
mod tests;

/// The fighter.
pub const NAME: &str = "BASS FLUTE";

/// Beats in its loop: a bar.
pub const BAR: f64 = 4.0;
/// Beats after the pop that it furls the canopy, flips the flute over and draws back, fixes the lane, and lets the J
/// go; and the beats the J takes to get there.
pub const FURL: f64 = 1.5;
pub const AIM: f64 = 2.0;
pub const LOCK: f64 = 2.75;
pub const CAST: f64 = 3.0;
pub const OUT: f64 = 0.25;
/// Until when the J stays out for an enemy that hops over its line.
const LATE: f64 = 3.65;
/// Beats from the J's catch until what it pulls has come to a stop (it then hangs there until the pop).
pub const PULL: f64 = 0.5;

/// How far the J reaches, centre to centre: from rope to rope.
pub const REACH: f64 = 7.0;
/// How near its line the enemy's centre must be for the J to catch it.
const CATCH: f64 = 0.8;
/// Where the J brings the enemy, centre to centre.
pub const TIP: f64 = 1.42;
/// Nearer than this the J swings the enemy round instead: the usual hook, from where the flute strolls.
const NEAR: f64 = 2.4;
/// How long a swing takes, in drags.
const ROUND: f64 = 1.35;
/// The floor a swing leaves behind the enemy, for the pop's throw to be seen and end in the ropes: a pop's, the BIG
/// POP's.
const RUN: f64 = 1.3;
const RUN_BIG: f64 = 2.2;
/// How far the ropes can pull the flute when the J meets nobody.
const ZIP: f64 = 2.5;

/// The canopy's reach, centre to centre: the pop's, the BIG POP's, and the guard's.
pub const POP_R: f64 = 2.0;
pub const BIG_R: f64 = 2.8;
pub const GUARD_R: f64 = 1.5;
/// Half the angle the open canopy covers (its cosine), for its guard.
const FRONT: f64 = 0.5;

/// Balance (Dec 22): every hit of its own times this. It lands one blow a bar where others land four, so each is big.
pub(crate) const TUNE: f64 = 2.42;
/// How much of a hit lands on it: with nothing between, and through the canopy.
pub(crate) const FRAIL: f64 = 2.0;
const COVER: f64 = 0.7;
/// Damage: the pop, the BIG POP, and running into the canopy.
const DMG_POP: f64 = 4.2 * TUNE;
const DMG_BIG: f64 = 8.0 * TUNE;
const DMG_BUMP: f64 = 0.8 * TUNE;
/// The speed boost a pop throws the enemy with, and the BIG POP.
const THROW: f64 = 2.4;
const THROW_BIG: f64 = 4.2;
const BUMP_BOOST: f64 = 1.1;

/// Panels in the canopy, the ones a landed pop loads, and the most blows a bar that load one each.
pub const PANELS: i64 = 8;
pub const PER_POP: i64 = 3;
const TOKS: i64 = 2;

/// A knock above this breaks off the hook.
const SHAKEN: f64 = 1.2;
/// Bars UP AND AWAY waits for the hook to bring it the enemy.
const KEEP: i64 = 2;
/// Bars of its hook that JUST YOU and UP AND AWAY leave after another special.
const BETWEEN: f64 = 2.0;
/// Beats before a bar's first beat that its specials are over, so that the pop is always there on the beat.
pub(crate) const EARLY: f64 = 0.1;
/// Beats a special that could not start waits for its moment (fights without the rework's ground rules).
pub const WAIT: f64 = 8.0;
/// Seconds of daze the enemy is given each step it is held up in the air (so it ends just after it is let go).
pub(crate) const DAZE: f64 = 0.05;

/// The distance it strolls at, and its steps' pace.
const STAND: f64 = 2.7;
const STEP_PACE: f64 = 1.15;
/// How far off it waits while its umbrella is lent and the big drop is on its way.
const ASIDE: f64 = 2.25;

/// How much slower a knock fades on a puddle and on the wet floor (the share of the usual fading left).
const SLICK: f64 = 0.45;
const WET: f64 = 0.8;
/// A puddle's radius, and the beats it lasts; the most on the floor.
pub const PUDDLE_R: f64 = 0.72;
const PUDDLE_BEATS: f64 = 20.0;
const PUDDLES: usize = 4;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub const U: V2 = [S2, -S2];
pub const D: V2 = [S2, S2];

/// What the J has hold of and where it is bringing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    /// When it caught, and when the pop comes.
    pub t0: f64,
    pub t1: f64,
    /// The enemy's way: from, to.
    pub from: V2,
    pub to: V2,
    /// The flute's way: from, to.
    pub me0: V2,
    pub me1: V2,
    /// A swing: the angle it starts at and turns by, and how far out it starts (`None`: a straight drag).
    pub swing: Option<(f64, f64, f64)>,
}

/// What a BASS FLUTE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The last quarter beat it has seen.
    mark: Option<i64>,
    /// Panels loaded.
    pub loaded: i64,
    /// Whether the canopy is open in front of it, and whether it is about to throw the J (furled and flipped).
    pub open: bool,
    aiming: bool,
    /// Whether the J stays out on its lane for an enemy that is in the middle of a hop.
    stays: bool,
    /// The lane it has fixed: where from, which way.
    lane: Option<(V2, V2)>,
    /// What the J carries, or the flute's own flight to the ropes (when, until when, from, to).
    pub pull: Option<Pull>,
    zip: Option<(f64, f64, V2, V2)>,
    /// Blows the canopy took this bar, how many of the fight's events it has looked at, and its last bounce.
    toks: i64,
    seen: usize,
    t_bump: Option<f64>,
    /// Puddles: where, and until when. Whether the whole floor is wet.
    puddles: Vec<(V2, f64)>,
    pub wet: bool,
    /// How many UP AND AWAYs it has started.
    pub ups: usize,
    /// Its specials under way, and one that waits for its moment, since when.
    pub cloud: Option<cloud::Cloud>,
    pub flight: Option<flight::Flight>,
    pub storm: Option<storm::Storm>,
    waiting: Option<(Special, f64)>,
    /// Bars UP AND AWAY has been ready with nobody on the J.
    kept: i64,
    /// The last moment one of its specials was under way.
    t_busy: Option<f64>,
}

/// Its specials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Cloud,
    Flight,
    Storm,
}

impl Special {
    fn of(kind: &AbilityKind) -> Option<Special> {
        match kind {
            AbilityKind::PrivateCloud => Some(Special::Cloud),
            AbilityKind::UpAndAway => Some(Special::Flight),
            AbilityKind::OneDrop => Some(Special::Storm),
            _ => None,
        }
    }
}

pub(crate) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(crate) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// The angle of a way.
pub(crate) fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// The way of an angle.
pub(crate) fn way(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

/// `u` from 0 to 1, slow at both ends.
pub(crate) fn ease(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `p` kept inside `lim` on both axes.
pub(crate) fn inside(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// A point `u` of the way from `a` to `b`.
pub(crate) fn mix(a: V2, b: V2, u: f64) -> V2 {
    geom::add(a, geom::scale(geom::sub(b, a), u))
}

/// Whether fighter `k` is a BASS FLUTE.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// Whether something besides a hold drives fighter `o` now: grabbed or pinned, in a hop, a step, a strut, a dive or
/// a flight of its own, anchored, smashed, sunk in shadow or rewinding.
pub(crate) fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.air
        || b.walking
        || b.smashed > 0.0
        || b.shadow > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether nothing drives or holds fighter `o` now: the J can take it.
pub(crate) fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o) && !super::accordion::busy(f, o) && !super::piano::special(f, o)
}

/// Whether one of fighter `k`'s specials is under way.
pub fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.bflute[k];
    s.cloud.is_some() || s.flight.is_some() || s.storm.is_some()
}

/// Whether fighter `k` hangs from its own umbrella high above the ring, or out of the picture, where nothing down there
/// can hit it.
pub fn aloft(f: &Fight, k: usize) -> bool {
    on(f, k)
        && f.brain.bflute[k]
            .flight
            .as_ref()
            .is_some_and(|s| s.aloft(f.t, f.rules.beat))
}

/// Whether the enemy of a BASS FLUTE, fighter `k`, keeps its specials for later: while it hangs from the umbrella, or
/// the sky has gone dark for ONE DROP, there is one thing to look at.
pub fn hushes(f: &Fight, k: usize) -> bool {
    let o = 1 - k;
    on(f, o) && (f.brain.bflute[o].flight.is_some() || f.brain.bflute[o].storm.is_some())
}

/// Beats since the fight started.
fn cyc(f: &Fight) -> f64 {
    (f.t - f.rules.t_fight) / f.rules.beat
}

/// Whether this step is a bar's first beat.
fn on_the_one(f: &Fight) -> bool {
    let c = cyc(f) + 1e-6;
    let into = c - BAR * (c / BAR).floor();
    into < 2.0 * f.rules.dt / f.rules.beat
}

/// Whether nothing stops fighter `k` from starting `what` now.
fn may(f: &Fight, k: usize, what: Special) -> bool {
    let me = &f.balls[k];
    f.winner.is_none()
        && !busy(f, k)
        && !me.held
        && !driven(f, k)
        && !stunned(f, k)
        && (what == Special::Cloud || free(f, 1 - k) || carries(f, k))
}

/// Whether the J has hold of the enemy.
fn carries(f: &Fight, k: usize) -> bool {
    f.brain.bflute[k].pull.is_some()
}

/// Whether another special was over so lately that the hook has not had its bars yet.
fn soon(f: &Fight, k: usize) -> bool {
    f.brain.bflute[k]
        .t_busy
        .is_some_and(|t| f.t - t < (BETWEEN * BAR - 0.5) * f.rules.beat)
}

/// Whether its special `ab` cannot start now: they go one at a time, on a bar's first beat, and the two that take the
/// enemy along wait until nothing else drives it. One that waits is announced (its banner up) only when it starts.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(what) = Special::of(&ab.kind) else {
        return false;
    };
    // UP AND AWAY starts with the enemy on the J, or, when the hook has come back without it for a few bars, by
    // catching it wherever it is
    let empty = what == Special::Flight && !carries(f, k) && f.brain.bflute[k].kept <= KEEP;
    !on_the_one(f) || empty || (what != Special::Storm && soon(f, k)) || !may(f, k, what)
}

/// `fire`'s branch for the BASS FLUTE: says whether it took the special. One that cannot start now (a fight without the
/// rework's ground rules fires it whatever the moment) waits for the next bar where it can, up to [`WAIT`] beats.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let Some(what) = Special::of(&ab.kind) else {
        return false;
    };
    if on_the_one(f) && may(f, k, what) {
        begin(f, k, what);
    } else {
        f.brain.bflute[k].waiting = Some((what, f.t));
    }
    true
}

/// Starts a special.
fn begin(f: &mut Fight, k: usize, what: Special) {
    f.brain.bflute[k].waiting = None;
    match what {
        Special::Cloud => cloud::start(f, k),
        Special::Flight => flight::start(f, k),
        Special::Storm => storm::start(f, k),
    }
}

/// Whether fighter `k`'s special in `slot` is due.
fn ready(f: &Fight, k: usize, slot: Slot) -> bool {
    f.balls[k].ready[slot.index()].is_some_and(|r| f.t >= r - 1e-6)
}

/// Whether the engine is about to fire UP AND AWAY at the end of this step (a bar's first beat): the J then keeps what
/// it carries instead of popping it.
fn flight_due(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    let low = !b.low_done && b.hp < f.rules.low_hp;
    f.rules.edition() >= 2
        && b.cfg.unlock2.kind == AbilityKind::UpAndAway
        && ready(f, k, Slot::Unlock2)
        && !ready(f, k, Slot::Unlock1)
        && !low
        && on_the_one(f)
        && !soon(f, k)
        && carries(f, k)
        && may(f, k, Special::Flight)
}

/// Lets fighter `o` go: the fight moves it again, along `to`.
pub(crate) fn release(f: &mut Fight, o: usize, to: V2) {
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.held = false;
    b.v = if geom::norm(to) > 1e-9 {
        geom::scale(unit(to), v)
    } else {
        geom::scale(U, v)
    };
}

/// Sends fighter `o` flying along `to` with a speed boost of at least `boost`.
pub(crate) fn throw(f: &mut Fight, o: usize, to: V2, knock: f64, boost: f64) {
    f.knock(o, to, knock);
    let b = &f.balls[o];
    if b.walking || b.swan.is_some() || b.strut.is_some() || b.dive.is_some() {
        return;
    }
    let b = &mut f.balls[o];
    b.boost = b.boost.max(boost);
}

/// Whether a hit of `dmg` by fighter `k` leaves the enemy on its feet. The small blows on the way to a special's last one
/// do not knock out: nobody should go down out of the picture, or under a wall, one beat before the big one.
pub(crate) fn leaves_standing(f: &Fight, k: usize, dmg: f64) -> bool {
    let o = 1 - k;
    let b = &f.balls[o];
    let side = f.rules.dmg_side.map_or(1.0, |side| side[k]);
    let guard = if b.resting { b.guard } else { 1.0 };
    b.hp > dmg * f.rules.dmg_scale * side * guard + 0.5
}

/// A puddle at `p`.
pub(crate) fn puddle(f: &mut Fight, k: usize, p: V2, r: f64) {
    let until = f.t + PUDDLE_BEATS * f.rules.beat;
    let s = &mut f.brain.bflute[k];
    s.puddles.push((p, until));
    if s.puddles.len() > PUDDLES {
        s.puddles.remove(0);
    }
    f.ev(
        "bf_puddle",
        k as i64,
        vec![fv(p[0]), fv(p[1]), fv(r), fv(PUDDLE_BEATS * f.rules.beat)],
    );
}

/// The enemy slides on wet ground: while it flies from a knock over a puddle, or anywhere once the floor is wet, some of
/// the fading its speed boost just had is given back.
fn slide(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, p) = (f.t, f.balls[o].p);
    let s = &mut f.brain.bflute[k];
    s.puddles.retain(|&(_, until)| t < until);
    let over = s
        .puddles
        .iter()
        .any(|&(q, _)| geom::norm(geom::sub(p, q)) < PUDDLE_R + 0.2);
    let keeps = if over {
        SLICK
    } else if s.wet {
        WET
    } else {
        return;
    };
    if f.balls[o].boost > super::STAGGER && !f.balls[o].held && f.balls[o].stun <= 0.0 {
        let back = dmath::exp((1.0 - keeps) * dt / f.rules.knock_t);
        f.balls[o].boost *= back;
    }
}

/// The canopy opens on a bar's first beat: the enemy in front of it is hit in the face, thrown off the cloth and hurt;
/// with all eight panels loaded it is the BIG POP. What the enemy has in the air just in front of it is blown away.
fn pop(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let pulled = f.brain.bflute[k].pull.take();
    let zipped = f.brain.bflute[k].zip.take();
    if zipped.is_some() {
        f.balls[k].air = false;
    }
    if let Some(p) = pulled {
        // the last of the way
        let (lim, lim_me) = (f.rules.a - radius(f, o), f.rules.a - radius(f, k));
        f.balls[o].p = inside(p.to, lim);
        f.balls[k].p = inside(p.me1, lim_me);
    }
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let d = geom::sub(foe, me);
    let dist = geom::norm(d);
    let dir = if dist > 1e-6 { unit(d) } else { way(f.balls[k].th) };
    f.balls[k].th = ang(dir).rem_euclid(dmath::TAU);
    let before = f.brain.bflute[k].loaded;
    let big = before >= PANELS;
    let r = if big { BIG_R } else { POP_R };
    if pulled.is_some() {
        release(f, o, dir);
    }
    let there = pulled.is_some() || (dist < r && !f.balls[o].held);
    let at = geom::sub(foe, geom::scale(dir, radius(f, o)));
    let (dmg, how) = if big { (DMG_BIG, "bigpop") } else { (DMG_POP, "pop") };
    let hit = there && {
        if big {
            // the BIG POP always sends its victim into the ropes for a slam, however lately it flew
            f.brain.pacing.t_flown[o] = f64::NEG_INFINITY;
        }
        f.damage(k, o, dmg, how, at, before)
    };
    let after = match (hit, big) {
        (true, true) => 0,
        (true, false) => (before + PER_POP).min(PANELS),
        _ => before,
    };
    let s = &mut f.brain.bflute[k];
    s.loaded = after;
    s.open = true;
    s.aiming = false;
    s.lane = None;
    s.toks = 0;
    f.ev(
        "bf_pop",
        k as i64,
        vec![
            fv(me[0]),
            fv(me[1]),
            fv(dir[0]),
            fv(dir[1]),
            fv(r),
            iv(i64::from(big)),
            iv(i64::from(hit)),
            iv(before),
            iv(after),
        ],
    );
    if hit {
        throw(f, o, dir, 1.0, if big { THROW_BIG } else { THROW });
    }
    // what it had in the air in front of the cloth
    let mask: Vec<bool> = f
        .keys
        .iter()
        .map(|key| {
            let q = geom::sub(key.p, me);
            key.own != k && geom::norm(q) < r && geom::dot(q, dir) > 0.0
        })
        .collect();
    f.kill_keys(&mask, "parry", k as i64);
}

/// The canopy opens with nobody near.
fn unfold(f: &mut Fight, k: usize) {
    let s = &mut f.brain.bflute[k];
    s.open = true;
    s.aiming = false;
    s.lane = None;
    s.toks = 0;
    f.ev("bf_open", k as i64, Vec::<Value>::new());
}

/// Drops what the J carries, or the flute's flight to the ropes, where it is; the hook starts again next bar.
fn drop_it(f: &mut Fight, k: usize, why: &str) {
    let s = &mut f.brain.bflute[k];
    let (pull, zip, was) = (s.pull.take(), s.zip.take(), s.aiming);
    s.aiming = false;
    s.stays = false;
    s.lane = None;
    if pull.is_some() {
        let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        release(f, 1 - k, to);
    }
    if zip.is_some() {
        f.balls[k].air = false;
    }
    if pull.is_some() || zip.is_some() || was {
        f.ev(why, k as i64, Vec::<Value>::new());
    }
}

/// How far from `p` along `u` the square of half-size `lim` is (`p` inside it).
fn to_rope(p: V2, u: V2, lim: f64) -> f64 {
    let mut s = f64::INFINITY;
    for ax in 0..2 {
        if u[ax].abs() > 1e-9 {
            let wall = if u[ax] > 0.0 { lim } else { -lim };
            s = s.min((wall - p[ax]) / u[ax]);
        }
    }
    s.max(0.0)
}

/// How far the flute itself gives way when it pulls fighter `o`, as a share of the way between them: a heavy enemy
/// pulls the flute along.
fn gives(f: &Fight, o: usize) -> f64 {
    let w = f.brain.minds[o].row.body().weight * f.balls[o].mass.unwrap_or(1.0);
    w / (w + 6.0)
}

/// The ways round the flute the J can swing the enemy, from angle `a0` at `r0`: the turn it takes and where the flute
/// steps meanwhile (toward the middle, if it needs the room), the best by how near half a turn it is and how near `run`
/// the floor behind the enemy is at its end. The ropes give a little.
fn swing(me: V2, a0: f64, r0: f64, lim: f64, run: f64) -> Option<(f64, V2)> {
    const GIVE: f64 = 0.2;
    let mut best: Option<(f64, f64, V2)> = None;
    let far = geom::norm(me);
    for step in [0.0, 0.5, 1.0] {
        if step > far {
            break;
        }
        let me1 = if step > 0.0 {
            geom::sub(me, geom::scale(me, step / far))
        } else {
            me
        };
        for deg in [180.0_f64, 150.0, 210.0, 120.0, 240.0] {
            for side in [1.0, -1.0] {
                let turn = side * geom::radians(deg);
                let clear = (0..=12).all(|i| {
                    let u = f64::from(i) / 12.0;
                    let r = r0 + (TIP - r0) * u;
                    let q = geom::add(mix(me, me1, u), geom::scale(way(a0 + turn * u), r));
                    q[0].abs() <= lim + GIVE && q[1].abs() <= lim + GIVE
                });
                if !clear {
                    continue;
                }
                let end = way(a0 + turn);
                let room = to_rope(geom::add(me1, geom::scale(end, TIP)), end, lim);
                let cost = (deg - 180.0).abs() / 60.0 + 0.5 * (room - run).abs() + 0.4 * step;
                if best.is_none_or(|(c, _, _)| cost < c) {
                    best = Some((cost, turn, me1));
                }
            }
        }
    }
    best.map(|(_, turn, me1)| (turn, me1))
}

/// The J is there: it has the enemy (a drag, or a swing round the flute), or the ropes beyond (the flute goes there).
fn reach(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some((from, dir)) = f.brain.bflute[k].lane else {
        return;
    };
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let t1 = t + (BAR - cyc(f).rem_euclid(BAR)) * beat;
    let rel = geom::sub(foe, from);
    let along = geom::dot(rel, dir);
    let off = (rel[0] * dir[1] - rel[1] * dir[0]).abs();
    let dist = geom::norm(geom::sub(foe, me));
    let near = dist < NEAR;
    let there = near || (along > 0.0 && along < REACH && off < CATCH);
    let lim = f.rules.a - radius(f, o) - 0.03;
    let lim_me = f.rules.a - radius(f, k) - 0.03;
    if there && free(f, o) {
        let u = if dist > 1e-6 {
            geom::div(geom::sub(foe, me), dist)
        } else {
            dir
        };
        let a0 = ang(u);
        let run = if f.brain.bflute[k].loaded >= PANELS {
            RUN_BIG
        } else {
            RUN
        };
        let round = if near { swing(me, a0, dist, lim, run) } else { None };
        let give = gives(f, o);
        let (to, me1, sw) = if let Some((turn, me1)) = round {
            let to = inside(geom::add(me1, geom::scale(way(a0 + turn), TIP)), lim);
            (to, me1, Some((a0, turn, dist)))
        } else {
            // the two come together, the light one more than the heavy one (nearer than the tip they come apart)
            let gap = dist - TIP;
            let me1 = inside(geom::add(me, geom::scale(u, gap * give)), lim_me);
            let to = inside(geom::add(me1, geom::scale(u, TIP)), lim);
            (to, me1, None)
        };
        let ball = &mut f.balls[o];
        ball.held = true;
        ball.boost = 0.0;
        ball.v = geom::scale(u, -1e-3);
        f.brain.bflute[k].stays = false;
        f.brain.bflute[k].pull = Some(Pull {
            t0: t,
            t1,
            from: foe,
            to,
            me0: me,
            me1,
            swing: sw,
        });
        let (a0, turn, _) = sw.unwrap_or((a0, 0.0, 0.0));
        f.ev(
            "bf_catch",
            k as i64,
            vec![
                iv(i64::from(sw.is_some())),
                fv(foe[0]),
                fv(foe[1]),
                fv(to[0]),
                fv(to[1]),
                fv(me[0]),
                fv(me[1]),
                fv(me1[0]),
                fv(me1[1]),
                fv(t1 - t),
                fv(a0),
                fv(turn),
            ],
        );
        return;
    }
    // in the middle of a hop on its line: the J stays out a moment, and has it when it lands
    if f.balls[o].air && !f.balls[o].held && cyc(f).rem_euclid(BAR) < LATE {
        f.brain.bflute[k].stays = true;
        return;
    }
    f.brain.bflute[k].stays = false;
    // nobody on its line: the ropes beyond, and the flute after it, to where its canopy still reaches the enemy if it
    // comes that near
    let far = to_rope(me, dir, lim_me);
    let rope = geom::add(me, geom::scale(dir, to_rope(me, dir, f.rules.a)));
    let len = far.min(ZIP);
    let to = geom::add(me, geom::scale(dir, len));
    let ball = &mut f.balls[k];
    ball.air = true;
    ball.v = geom::scale(dir, f.rules.v);
    f.brain.bflute[k].zip = Some((t, t1, me, to));
    f.ev(
        "bf_zip",
        k as i64,
        vec![
            fv(me[0]),
            fv(me[1]),
            fv(to[0]),
            fv(to[1]),
            fv(rope[0]),
            fv(rope[1]),
            fv(t1 - t),
        ],
    );
}

/// What it carries, and the flute after its J, this step.
fn carry(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if let Some(p) = f.brain.bflute[k].pull {
        if driven(f, o) {
            drop_it(f, k, "bf_slip");
            return;
        }
        // fast off the mark, easing to the tip; a swing takes a little longer than a drag
        let secs = (if p.swing.is_some() { ROUND * PULL } else { PULL } * beat).min(0.9 * (p.t1 - p.t0));
        let u = clamp((t - p.t0) / secs, 0.0, 1.0);
        let e = 1.0 - (1.0 - u) * (1.0 - u);
        let me = mix(p.me0, p.me1, e);
        let q = match p.swing {
            Some((a0, turn, r0)) => {
                let e = ease(u);
                geom::add(me, geom::scale(way(a0 + turn * e), r0 + (TIP - r0) * e))
            }
            None => mix(p.from, p.to, e),
        };
        // (the ropes can come in meanwhile)
        let (lim, lim_me) = (f.rules.a - radius(f, o), f.rules.a - radius(f, k));
        f.balls[o].p = inside(q, lim);
        f.balls[k].p = inside(me, lim_me);
        f.balls[k].v = geom::scale(U, 1e-3);
        f.balls[k].th = ang(geom::sub(q, me)).rem_euclid(dmath::TAU);
    }
    if let Some((t0, t1, a, b)) = f.brain.bflute[k].zip {
        let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
        f.balls[k].p = inside(mix(a, b, ease(u)), f.rules.a - radius(f, k));
    }
}

/// The blows the open canopy took since the last step: each loads a panel (at most [`TOKS`] a bar).
fn blows(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let from = f.brain.bflute[k].seen.min(f.events.len());
    let hits: Vec<V2> = f.events[from..]
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.first() == Some(&Value::Int(o as i64)))
        .filter_map(|e| match (e.fields.get(3), e.fields.get(4)) {
            (Some(Value::Float(x)), Some(Value::Float(y))) => Some([*x, *y]),
            _ => None,
        })
        .collect();
    f.brain.bflute[k].seen = f.events.len();
    for at in hits {
        let s = &mut f.brain.bflute[k];
        if s.open && s.toks < TOKS {
            s.toks += 1;
            s.loaded = (s.loaded + 1).min(PANELS);
            let n = s.loaded;
            f.ev("bf_tok", k as i64, vec![fv(at[0]), fv(at[1]), iv(n), iv(0)]);
        }
    }
    f.brain.bflute[k].seen = f.events.len();
}

/// An enemy that runs into the open canopy bounces off it.
fn bump(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let t = f.t;
    let s = &f.brain.bflute[k];
    if !s.open || s.cloud.is_some() || s.t_bump.is_some_and(|tb| t - tb < f.rules.beat) || !free(f, o) {
        return;
    }
    let d = geom::sub(f.balls[o].p, f.balls[k].p);
    let dist = geom::norm(d);
    if dist > GUARD_R || dist < 1e-6 || f.balls[o].boost > super::STAGGER {
        return;
    }
    let u = geom::div(d, dist);
    // it has to come at the cloth
    if geom::dot(u, way(f.balls[k].th)) < FRONT || geom::dot(f.balls[o].v, u) > -0.4 {
        return;
    }
    let at = geom::sub(f.balls[o].p, geom::scale(u, radius(f, o)));
    let s = &mut f.brain.bflute[k];
    s.t_bump = Some(t);
    if s.toks < TOKS {
        s.toks += 1;
        s.loaded = (s.loaded + 1).min(PANELS);
    }
    let n = s.loaded;
    f.ev("bf_tok", k as i64, vec![fv(at[0]), fv(at[1]), iv(n), iv(1)]);
    if f.damage(k, o, DMG_BUMP, "bump", at, 0) {
        throw(f, o, u, 0.5, BUMP_BOOST);
    }
}

/// How much of a hit lands on it now: all of it and more (it is frail), half through the open canopy, a third in its
/// last stand.
fn guard(f: &mut Fight, k: usize) {
    let s = &f.brain.bflute[k];
    let u = unit(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let front = geom::dot(u, way(f.balls[k].th)) > FRONT;
    let share = if s.storm.is_some() {
        storm::GUARD
    } else if s.open && front {
        FRAIL * COVER
    } else {
        FRAIL
    };
    let b = &mut f.balls[k];
    b.resting = true;
    b.guard = share;
}

/// The loop's marks, on the quarter beat: `q` quarters since the fight started.
fn at_mark(f: &mut Fight, k: usize, q: i64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let quarter = |b: f64| (b * 4.0) as i64;
    let m = q.rem_euclid(quarter(BAR));
    let shaken = f.balls[k].held || driven(f, k) || stunned(f, k) || f.balls[k].boost > SHAKEN;
    if m == 0 {
        // a special that could not start when it was called
        if let Some((what, since)) = f.brain.bflute[k].waiting {
            if f.t > since + WAIT * beat || f.winner.is_some() {
                f.brain.bflute[k].waiting = None;
            } else if may(f, k, what) {
                if what != Special::Flight && !busy(f, k) {
                    first(f, k);
                }
                begin(f, k, what);
                return;
            }
        }
        if ready(f, k, Slot::Unlock2) && !busy(f, k) {
            let s = &mut f.brain.bflute[k];
            s.kept = if s.pull.is_some() { 0 } else { s.kept + 1 };
        }
        if !busy(f, k) && !flight_due(f, k) {
            first(f, k);
        }
        return;
    }
    if busy(f, k) {
        return;
    }
    if shaken && !carries(f, k) && f.brain.bflute[k].zip.is_none() {
        return;
    }
    if m == quarter(FURL) {
        // an enemy in the middle of a move of its own: the canopy stays up as a shield this bar
        if free(f, o) && f.brain.bflute[k].open {
            f.brain.bflute[k].open = false;
            f.brain.bflute[k].aiming = true;
            f.ev("bf_furl", k as i64, Vec::<Value>::new());
        }
    } else if !f.brain.bflute[k].aiming {
    } else if m == quarter(AIM) {
        let p = f.balls[k].p;
        f.ev("bf_aim", k as i64, vec![fv(p[0]), fv(p[1])]);
    } else if m == quarter(LOCK) {
        let me = f.balls[k].p;
        let secs = (CAST - LOCK + OUT) * beat;
        let ahead = super::lead(f, me, o, secs);
        let lim = f.rules.a - radius(f, o);
        let aim = inside(geom::add(f.balls[o].p, ahead), lim);
        let dir = unit(geom::sub(aim, me));
        f.brain.bflute[k].lane = Some((me, dir));
        f.brain.bflute[k].stays = false;
        f.balls[k].th = ang(dir).rem_euclid(dmath::TAU);
        let len = to_rope(me, dir, f.rules.a).min(REACH);
        f.ev(
            "bf_lane",
            k as i64,
            vec![
                fv(me[0]),
                fv(me[1]),
                fv(dir[0]),
                fv(dir[1]),
                fv(len),
                fv((CAST - LOCK) * beat),
            ],
        );
    } else if m == quarter(CAST) {
        if let Some((_, dir)) = f.brain.bflute[k].lane {
            let me = f.balls[k].p;
            f.brain.bflute[k].lane = Some((me, dir));
            let len = to_rope(me, dir, f.rules.a).min(REACH);
            f.ev(
                "bf_cast",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(dir[0]), fv(dir[1]), fv(len)],
            );
        }
    } else if m == quarter(CAST + OUT) {
        reach(f, k);
    }
}

/// A bar's first beat: the pop, wherever the hook has brought them; with nobody near and nothing hooked the canopy just
/// opens.
fn first(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let s = &f.brain.bflute[k];
    let hooked = s.pull.is_some() || s.zip.is_some();
    if stunned(f, k) || (!hooked && (f.balls[k].held || driven(f, k))) {
        return;
    }
    let dist = geom::norm(geom::sub(f.balls[o].p, f.balls[k].p));
    let r = if s.loaded >= PANELS { BIG_R } else { POP_R };
    if hooked || (dist < r && !f.balls[o].held && !f.balls[o].air) {
        pop(f, k);
    } else {
        unfold(f, k);
    }
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    if f.winner.is_some() {
        // let go of whatever it holds
        cloud::over(f, k);
        flight::over(f, k);
        storm::over(f, k);
        drop_it(f, k, "bf_slip");
        return;
    }
    blows(f, k);
    // a heavy hit while it has no guard, a stun or a hold breaks off the hook (not the pull once it has one)
    let s = &f.brain.bflute[k];
    let shaken = f.balls[k].held || stunned(f, k) || f.balls[k].boost > SHAKEN;
    if s.aiming && !busy(f, k) && shaken {
        let s = &mut f.brain.bflute[k];
        s.loaded = (s.loaded - 1).max(0);
        drop_it(f, k, "bf_break");
    }
    cloud::step(f, k, dt);
    flight::step(f, k);
    storm::step(f, k);
    if busy(f, k) {
        f.brain.bflute[k].t_busy = Some(f.t);
    }
    let now = ((cyc(f) + 1e-6) * 4.0).floor() as i64;
    let last = f.brain.bflute[k].mark.unwrap_or(-1);
    for q in last + 1..=now {
        f.brain.bflute[k].mark = Some(q);
        at_mark(f, k, q);
    }
    if f.brain.bflute[k].stays {
        reach(f, k);
    }
    carry(f, k);
    // a pop kept for UP AND AWAY that the engine did not fire after all
    if let Some(p) = f.brain.bflute[k].pull
        && f.t > p.t1 + 1.5 * dt
        && !busy(f, k)
    {
        pop(f, k);
    }
    // the canopy turns with the enemy while it strolls
    let s = &f.brain.bflute[k];
    if s.pull.is_none() && s.lane.is_none() && s.zip.is_none() && !busy(f, k) || s.cloud.is_some() {
        let want = ang(geom::sub(f.balls[o].p, f.balls[k].p));
        let turn = geom::wrap(want - f.balls[k].th);
        let most = 7.0 * dt;
        let b = &mut f.balls[k];
        b.th = (b.th + clamp(turn, -most, most)).rem_euclid(dmath::TAU);
    }
    bump(f, k);
    guard(f, k);
    slide(f, k, dt);
}

/// What a BASS FLUTE wants for this step (`None`: the fighter is not one): between its hooks it strolls, half a beat of
/// steps and half a beat still, to a spot [`STAND`] from the enemy on the side of the middle, so that its pops throw the
/// enemy at near ropes; it stands while it aims; while its umbrella is lent it walks up to the enemy.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.bflute[k];
    let still = |dir: V2| Want {
        dir,
        pace: 0.04,
        turn: 900.0,
        accel: 16.0,
        ropes: true,
    };
    if let Some(c) = &s.cloud
        && c.walks_up(f.t)
    {
        // beside the cloud's towel, not under its drop; then up to the soaked enemy for the pop
        let near = if c.wrung(f.t) { TIP + 0.05 } else { ASIDE };
        let mut w = blocks::approach(v, near, 1.7);
        if (v.dist - near).abs() < 0.12 {
            w = still(v.u);
        }
        return Some(w);
    }
    if s.aiming && v.cyc.rem_euclid(BAR) >= AIM - 0.02 || s.pull.is_some() {
        return Some(still(way(f.balls[k].th)));
    }
    // the middle's side of the enemy, or where it already is when the enemy stands in the middle
    let out = if geom::norm(v.foe) > 0.7 {
        geom::scale(unit(v.foe), -1.0)
    } else {
        geom::scale(v.u, -1.0)
    };
    let spot = inside(geom::add(v.foe, geom::scale(out, STAND)), v.lim - 0.1);
    let to = geom::sub(spot, v.me);
    let gap = geom::norm(to);
    let stepping = v.cyc.rem_euclid(1.0) < 0.5;
    let w = if gap < 0.15 || !stepping {
        still(if gap > 0.05 { unit(to) } else { v.u })
    } else {
        Want {
            dir: unit(to),
            pace: clamp(gap / (v.v * 0.12), 0.3, STEP_PACE),
            turn: 900.0,
            accel: 14.0,
            ropes: true,
        }
    };
    Some(blocks::dodge(f, k, v, w))
}

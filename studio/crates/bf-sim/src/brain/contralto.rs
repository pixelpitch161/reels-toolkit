//! CONTRA-ALTO CLARINET, the 52nd fighter, born reworked (design
//! `docs/studio/2026-12-22-contra-alto-clarinet-design.md`): **THE PAPERCLIP**, the real nickname of the folded metal
//! instrument. Its standard attack is **SEE ATTACHED**: on beats 1, 2-and and 4 of the bar it flicks a paperclip along
//! the floor. A clip that meets the enemy bites on, and every next one hangs on the last, so the enemy drags a growing
//! chain about the ring ([`Chain`], a real chain: it swings, whips round and shakes a clip off on a hard bounce). A
//! clip that misses lies on the floor and bites when the enemy rolls over it. With [`NEED`] on, the fighter runs after
//! the chain's end, jumps on it on a beat and sits there. The enemy runs on; the chain straightens; it runs on the spot;
//! and on the beat it is **yanked** off its feet, over the fighter at the chain's full length, and slammed down on the
//! far side. All its clips fly off and lie there as the next traps.
//!
//! Its level 2 special is TAKE A NUMBER ([`stamp`]), its level 3 PULLED INTO A MEETING ([`meeting`]), its low NO
//! PAPERCLIPS ([`shredder`]). They go one at a time, never during a jump, a sit or a yank, and the standard attack
//! rests while one runs (the chain stays on).
//!
//! Its footwork ([`want`]): it keeps a flick's distance until the chain is long enough, then hunts the chain's end.
//! While it sits it is planted; a knock that lifts its boost over [`KNOCKED`] throws it off the chain.
//!
//! Events: `ca_pose` (30 a second: what it is doing (0 free, 1 jumping, 2 sitting, 3 taut, 4 yanking, 5 in a special),
//! which way it faces, the chain's red clips as bits, how many clips, each clip's far end x, y); `ca_wind` (when it
//! lets go, from x, y, way x, y, how many linked clips, 1 if the first is red); `ca_bite` (where x, y, which clip of
//! the chain it became, how many bit, 1 if it was a trap); `ca_loose` (its number, x, y, velocity x, y, 1 if red; it
//! slides to a stop with [`SLIDE`]) and `ca_pick` (its number, why: 0 it bit, 1 it is swept up, 2 the magnet has it, 3
//! the shredder spits it out, 4 it leaps at the enemy); `ca_jump` (when it lands); `ca_stomp` (x, y, clips); `ca_reel`
//! (clips left between them); `ca_taut` (when it yanks, way to the enemy x, y, the chain's length); `ca_yank` (when it
//! lands, way there x, y, that length, way over x, y, how far it lands, clips); `ca_land` (x, y, clips, 1 if it hurt);
//! `ca_break` (knocked off the chain). Hits: `clip` (a bite), `yank` (the snatch), `yankland` (the slam).

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius, rewinding, stunned};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod meeting;
pub mod shredder;
pub mod stamp;
#[cfg(test)]
mod tests;

/// The fighter.
pub const NAME: &str = "CONTRA-ALTO CLARINET";

/// A clip's length along the chain, centre to centre; the most clips a chain may have; how many it takes to hunt.
pub const LINK: f64 = 0.95;
pub const CAP: usize = 4;
pub const NEED: usize = 3;
/// How many linked clips its first flick throws (until one has bitten).
pub const FIRST: usize = 3;
/// The eighths of the bar it flicks on: 3 + 3 + 2.
const SLOTS: [i64; 3] = [0, 3, 6];
/// Seconds it shows its aim before it lets go, a clip's speed and its reach.
pub const LOCK: f64 = 0.17;
pub const FLICK_V: f64 = 10.0;
pub const REACH: f64 = 3.6;
/// How far in front of its middle a clip starts.
pub const FRONT: f64 = 0.75;
/// A loose clip slides to a stop: its speed falls as e to the minus this times the time.
pub const SLIDE: f64 = 6.0;
/// The most loose clips on the floor, the beats one lies there, and the seconds before it can bite.
const LOOSE_MAX: usize = 7;
const LOOSE_BEATS: f64 = 12.0;
const LOOSE_WAIT: f64 = 0.4;
/// The chain: how fast its swing dies, and the passes that keep its links' length.
const DRAG: f64 = 4.0;
const PASSES: usize = 8;
/// The fastest a chain's clip goes, in units a second.
const WHIP: f64 = 16.0;
/// How near the chain's end must be for it to jump.
const JUMP_REACH: f64 = 2.5;
/// Beats it sits before it starts to reel a slack chain in, a clip every half beat.
const PATIENCE: f64 = 1.5;
/// An enemy this near a ball that has sat this many beats comes to wrestle, not to run: it is held off at one clip's
/// length and goes over all the same.
const HUG: f64 = 1.5;
const HUG_WAIT: f64 = 0.5;
/// Beats the enemy runs on the spot at least, before the yank's beat.
const SPOT: f64 = 0.45;
/// Beats the yank carries the enemy over.
pub const OVER: f64 = 1.0;
/// How far behind the fighter it comes down: at least, at most.
const DOWN_MIN: f64 = 1.45;
const DOWN_MAX: f64 = 2.8;
/// However short the chain is held, it runs out again on the way over: it is thrown at least this far where there is
/// room.
const THROW: f64 = 2.4;
/// A boost above this throws it off the chain it sits on.
pub const KNOCKED: f64 = 1.5;
/// The rope speed boost that shakes a clip off.
const SHAKE: f64 = 1.1;
/// Seconds of daze given each step while something of its own carries the enemy.
const DAZE: f64 = 0.05;

/// Balance: see the numbers in `docs/studio/HANDOFF.md`. Every damage number times [`TUNE`], and every hit on it
/// counts [`FRAIL`] times.
pub(crate) const TUNE: f64 = 1.7;
pub(crate) const FRAIL: f64 = 1.72;
const DMG_CLIP: f64 = 1.6;
const DMG_TRAP: f64 = 1.2;
const DMG_YANK: f64 = 2.5;
const DMG_LAND: f64 = 4.0;
const DMG_LAND_CLIP: f64 = 1.5;
const KNOCK_LAND: f64 = 0.7;
const KNOCK_LAND_FULL: f64 = 1.3;
/// Its footwork: how far from the enemy it flicks, and its pace on the hunt.
const STAND: f64 = 2.45;
const HUNT: f64 = 1.55;

/// The chain of clips that hangs on the enemy: each clip's far end (the near end is the last clip's, the first bites
/// the enemy's rim), where it was a step ago, and whether it is a red one.
#[derive(Clone, Debug, Default)]
pub struct Chain {
    pub(super) q: Vec<V2>,
    old: Vec<V2>,
    red: Vec<bool>,
}

/// A clip that lies on the floor.
#[derive(Clone, Copy, Debug)]
pub struct Loose {
    id: i64,
    /// Where it comes to lie, and when it got there or will.
    pub(super) at: V2,
    t0: f64,
    red: bool,
}

/// A flick: aimed, then flying.
#[derive(Clone, Copy, Debug)]
struct Flick {
    t_go: f64,
    p: V2,
    u: V2,
    links: usize,
    red: bool,
}

/// What it is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Mode {
    #[default]
    Free,
    /// Jumping onto the chain's end: from where, from when to when.
    Jump { from: V2, t0: f64, t1: f64 },
    /// Sitting on it: since when, and how many clips it has reeled in.
    Sit { t0: f64, reeled: usize },
    /// The chain is taut: where it sits (it holds that spot, or whatever drags it would take the enemy along too), since
    /// when, from how far, when it yanks, the way to the enemy, the chain's length.
    Taut {
        at: V2,
        t0: f64,
        d0: f64,
        t1: f64,
        u: V2,
        len: f64,
    },
    /// The enemy is on its way over: where it sits, from when to when, the way to where the enemy was, how far, the way
    /// to where it comes down, how far, and the clips.
    Yank {
        at: V2,
        t0: f64,
        t1: f64,
        u: V2,
        len: f64,
        u2: V2,
        down: f64,
        n: usize,
    },
}

/// A special of its.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Stamp,
    Meeting,
    Shredder,
}

/// What a CONTRA-ALTO CLARINET remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The time of the fight's first beat (the bars count from it).
    zero: Option<f64>,
    /// The eighth it last looked at.
    i8: i64,
    mode: Mode,
    chain: Chain,
    flick: Option<Flick>,
    loose: Vec<Loose>,
    /// Clips flicked so far (every second one is red) and the loose ones' numbers.
    made: i64,
    ids: i64,
    /// Whether a flick has bitten yet.
    bitten: bool,
    /// When it last told the picture, and how many of the fight's events it has read.
    t_pose: f64,
    seen: usize,
    /// Which way it faces.
    th: f64,
    /// Its specials: the ones that wait, and the one under way.
    wait: Vec<Special>,
    /// The one the enemy broke off before it touched anyone, which it gives once more.
    again: Option<Special>,
    stamp: Option<stamp::Stamp>,
    meeting: Option<meeting::Meeting>,
    shredder: Option<shredder::Shredder>,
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

/// Whether fighter `k` is a CONTRA-ALTO CLARINET.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// Whether fighter `k` has its enemy on the taut chain, or in the air over its head: nothing drags it off its spot.
pub fn hauls(f: &Fight, k: usize) -> bool {
    on(f, k) && matches!(f.brain.contralto[k].mode, Mode::Taut { .. } | Mode::Yank { .. })
}

/// Whether fighter `k` sits on the end of its chain and waits for the enemy to run: it can be taken from there.
pub fn sits(f: &Fight, k: usize) -> bool {
    on(f, k) && matches!(f.brain.contralto[k].mode, Mode::Sit { .. })
}

/// Whether something of its own, or of the other fighter's, drives fighter `o` so that nothing else may take hold
/// of it: grabbed or pinned, in a hop, a step, a strut, a dive or a flight, anchored, smashed or rewinding.
fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.air
        || b.walking
        || b.smashed > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether nothing else drives fighter `o` and nobody holds it.
fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o) && !super::accordion::busy(f, o) && !super::piano::special(f, o)
}

/// Whether the enemy has hold of fighter `k` itself: it can do nothing.
fn lost(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || rewinding(f, k)
}

/// Lets the enemy go: the fight moves it again, along `way` at the shared speed.
fn release(f: &mut Fight, o: usize, way: V2) {
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.held = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 { geom::scale(way, v / n) } else { [v, 0.0] };
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.contralto[k].ready {
        return;
    }
    let seen = f.events.len();
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let s = &mut f.brain.contralto[k];
    s.ready = true;
    s.i8 = i64::MIN;
    s.seen = seen;
    s.t_pose = f64::NEG_INFINITY;
    s.th = dmath::atan2(to[1], to[0]);
}

/// Whether a special of its is under way.
pub(super) fn special(s: &State) -> bool {
    s.stamp.is_some() || s.meeting.is_some() || s.shredder.is_some()
}

/// `fire`'s branch for it: TAKE A NUMBER ([`stamp`]), PULLED INTO A MEETING ([`meeting`]) and NO PAPERCLIPS
/// ([`shredder`]); says whether it took it. One that cannot start now waits for the next beat it can.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    let sp = match ab.kind {
        AbilityKind::TakeANumber => Special::Stamp,
        AbilityKind::Magnet => Special::Meeting,
        AbilityKind::Shredder => Special::Shredder,
        _ => return false,
    };
    ready(f, k);
    if !f.brain.contralto[k].wait.contains(&sp) {
        f.brain.contralto[k].wait.push(sp);
    }
    start(f, k);
    true
}

/// Whether its special `ab` cannot start now: another is under way, or it is on the chain or its enemy in the air.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    on(f, k)
        && matches!(
            ab.kind,
            AbilityKind::TakeANumber | AbilityKind::Magnet | AbilityKind::Shredder
        )
        && {
            let s = &f.brain.contralto[k];
            special(s) || s.mode != Mode::Free || !s.wait.is_empty() || lost(f, k)
        }
}

/// Starts the special that has waited longest, if it can start now.
fn start(f: &mut Fight, k: usize) {
    let s = &f.brain.contralto[k];
    if f.winner.is_some() || special(s) || s.mode != Mode::Free || lost(f, k) || s.wait.is_empty() {
        return;
    }
    let sp = f.brain.contralto[k].wait.remove(0);
    f.brain.contralto[k].flick = None;
    if f.brain.contralto[k].again.is_some_and(|s| s != sp) {
        f.brain.contralto[k].again = None;
    }
    match sp {
        Special::Stamp => stamp::start(f, k),
        Special::Meeting => meeting::start(f, k),
        Special::Shredder => shredder::start(f, k),
    }
}

/// The enemy took hold of it before its special `sp` had done anything (both can start on one beat): it gives it again
/// as soon as it is let go, once.
fn put_off(f: &mut Fight, k: usize, sp: Special) {
    let held = lost(f, k);
    let s = &mut f.brain.contralto[k];
    s.again = if held && s.again.is_none() {
        s.wait.insert(0, sp);
        Some(sp)
    } else {
        None
    };
}

/// The fighter's beat: the bars count from the fight's first, and a special that waits starts.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let zero = ((t / beat).round() - kb as f64) * beat;
    f.brain.contralto[k].zero.get_or_insert(zero);
    start(f, k);
}

/// The next beat at or after `t` (within a hair).
fn beat_after(f: &Fight, t: f64) -> f64 {
    let beat = f.rules.beat;
    ((t / beat) - 1e-6).ceil() * beat
}

// ------------------------------------------------------------------ the chain

/// The way from the enemy's middle `foe` that a clip should hang: away from where it is going.
fn trailing(f: &Fight, o: usize) -> V2 {
    let v = f.balls[o].v;
    if geom::norm(v) > 0.05 {
        geom::scale(unit(v), -1.0)
    } else {
        [1.0, 0.0]
    }
}

/// Hangs `n` clips on the chain's end (at most to [`CAP`]), trailing along `way`; says how many it took.
fn hang(f: &mut Fight, k: usize, n: usize, way: V2, red: bool) -> usize {
    let o = 1 - k;
    let (foe, r) = (f.balls[o].p, radius(f, o));
    let c = &mut f.brain.contralto[k].chain;
    let room = CAP.saturating_sub(c.q.len()).min(n);
    let mut red = red;
    for _ in 0..room {
        let end =
            c.q.last()
                .copied()
                .unwrap_or_else(|| geom::add(foe, geom::scale(way, r)));
        let q = geom::add(end, geom::scale(way, LINK));
        // alternating along the chain, whatever flew in
        if let Some(&last) = c.red.last() {
            red = !last;
        }
        c.q.push(q);
        c.old.push(q);
        c.red.push(red);
        red = !red;
    }
    room
}

/// Moves the chain one step: each clip keeps its swing, the links keep their length, the first hangs on the enemy's
/// rim, and the ones from `pin` on lie under the fighter at `me`.
fn swing(f: &mut Fight, k: usize, dt: f64, pin: Option<usize>) {
    let o = 1 - k;
    let (foe, r_o, me, r_k) = (f.balls[o].p, radius(f, o), f.balls[k].p, radius(f, k));
    let edge = f.rules.a - 0.12;
    let keep = dmath::exp(-DRAG * dt);
    let c = &mut f.brain.contralto[k].chain;
    let n = c.q.len();
    if n == 0 {
        return;
    }
    for i in 0..n {
        let was = c.q[i];
        let mut v = geom::scale(geom::sub(was, c.old[i]), keep);
        let len = geom::norm(v);
        if len > WHIP * dt {
            v = geom::scale(v, WHIP * dt / len);
        }
        c.old[i] = was;
        c.q[i] = geom::add(was, v);
    }
    let hold = |c: &mut Chain| {
        if let Some(p) = pin {
            for q in c.q.iter_mut().skip(p) {
                *q = me;
            }
        }
    };
    hold(c);
    for _ in 0..PASSES {
        for i in 0..n {
            let from = if i == 0 { foe } else { c.q[i - 1] };
            let len = if i == 0 { r_o + LINK } else { LINK };
            let gap = geom::sub(c.q[i], from);
            let d = geom::norm(gap);
            let u = if d > 1e-6 { geom::div(gap, d) } else { [1.0, 0.0] };
            if i == 0 {
                c.q[0] = geom::add(foe, geom::scale(u, len));
            } else {
                let half = geom::scale(u, 0.5 * (d - len));
                c.q[i] = geom::sub(c.q[i], half);
                c.q[i - 1] = geom::add(c.q[i - 1], half);
            }
        }
        // off the two balls, and inside the ropes
        for (i, q) in c.q.iter_mut().enumerate() {
            if pin.is_some_and(|p| i >= p) {
                continue;
            }
            for (ball, r, skip) in [(foe, r_o + 0.22, i == 0), (me, r_k + 0.05, pin.is_some())] {
                let gap = geom::sub(*q, ball);
                let d = geom::norm(gap);
                if !skip && d < r && d > 1e-6 {
                    *q = geom::add(ball, geom::scale(gap, r / d));
                }
            }
            *q = inside(*q, edge);
        }
        hold(c);
    }
}

/// Lets a clip go at `p` with velocity `v`: it slides to a stop and lies there as a trap.
fn drop_clip(f: &mut Fight, k: usize, p: V2, v: V2, red: bool) {
    let t = f.t;
    let edge = f.rules.a - 0.25;
    let s = &mut f.brain.contralto[k];
    s.ids += 1;
    let id = s.ids;
    let at = inside(geom::add(p, geom::scale(v, 1.0 / SLIDE)), edge);
    // it stops at the ropes: its speed is what takes it there
    let v = geom::scale(geom::sub(at, p), SLIDE);
    s.loose.push(Loose { id, at, t0: t, red });
    f.ev(
        "ca_loose",
        k as i64,
        vec![iv(id), fv(p[0]), fv(p[1]), fv(v[0]), fv(v[1]), bv(red)],
    );
    while f.brain.contralto[k].loose.len() > LOOSE_MAX {
        let old = f.brain.contralto[k].loose.remove(0);
        f.ev("ca_pick", k as i64, vec![iv(old.id), iv(1)]);
    }
}

/// Every clip of the chain flies off, fanned out along `way`.
fn scatter(f: &mut Fight, k: usize, way: V2) {
    let c = std::mem::take(&mut f.brain.contralto[k].chain);
    let n = c.q.len();
    let base = dmath::atan2(way[1], way[0]);
    for (i, (q, red)) in c.q.iter().zip(&c.red).enumerate() {
        let a = base + (i as f64 - 0.5 * (n as f64 - 1.0)) * 0.75;
        drop_clip(f, k, *q, geom::scale(dirv(a), 7.0 + 1.5 * (i % 2) as f64), *red);
    }
}

// ------------------------------------------------------------------ the flicks and the traps

/// The time of the next flick after `t`: the bar's [`SLOTS`].
fn next_slot(zero: f64, beat: f64, t: f64) -> f64 {
    let e = 0.5 * beat;
    let i = ((t - zero) / e - 1e-6).ceil() as i64;
    let i = (i..i + 8).find(|i| SLOTS.contains(&i.rem_euclid(8))).unwrap_or(i);
    zero + i as f64 * e
}

/// The flicks: it aims [`LOCK`] before each slot, lets go on it, and the clips fly until they bite or lie down.
fn flicks(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let s = &f.brain.contralto[k];
    if let Some(fl) = s.flick {
        if t < fl.t_go {
            return;
        }
        let run = FLICK_V * (t - fl.t_go);
        let tip = geom::add(fl.p, geom::scale(fl.u, FRONT + run));
        let foe = f.balls[o].p;
        let r = radius(f, o);
        let on_foe = geom::norm(geom::sub(tip, foe)) < r + 0.2 + 0.5 * FLICK_V * dt;
        let on_chain = s.chain.q.iter().any(|q| geom::norm(geom::sub(tip, *q)) < 0.4);
        if (on_foe || on_chain) && free(f, o) {
            f.brain.contralto[k].flick = None;
            bite(f, k, tip, fl.links, geom::scale(fl.u, -1.0), fl.red, false);
            return;
        }
        let edge = f.rules.a - 0.15;
        if run > REACH || tip[0].abs() > edge || tip[1].abs() > edge {
            f.brain.contralto[k].flick = None;
            let mut red = fl.red;
            for i in 0..fl.links {
                let back = geom::add(tip, geom::scale(fl.u, -(i as f64) * LINK));
                let side = (i % 2) as f64 * 1.6 - 0.8;
                let v = [0.8 * fl.u[0] - side * fl.u[1], 0.8 * fl.u[1] + side * fl.u[0]];
                drop_clip(f, k, inside(back, edge), v, red);
                red = !red;
            }
        }
        return;
    }
    let Some(zero) = s.zero else {
        return;
    };
    let hanging = s.chain.q.len();
    if s.mode != Mode::Free || special(s) || hanging >= CAP || stunned(f, k) || lost(f, k) || f.winner.is_some() {
        return;
    }
    let slot = next_slot(zero, beat, t);
    if t < slot - LOCK {
        return;
    }
    // aimed where the enemy will be when the clip gets there
    let foe = f.balls[o].p;
    let far = geom::norm(geom::sub(foe, me));
    let secs = slot - t + ((far - FRONT - 0.6) / FLICK_V).max(0.0);
    let aim = geom::add(foe, geom::scale(super::lead(f, me, o, secs), 0.9));
    let u = unit(geom::sub(inside(aim, f.rules.a - 0.6), me));
    let s = &mut f.brain.contralto[k];
    let links = if s.bitten { 1 } else { FIRST };
    let red = s.made % 2 == 1;
    s.made += links as i64;
    s.th = dmath::atan2(u[1], u[0]);
    s.flick = Some(Flick {
        t_go: slot,
        p: me,
        u,
        links,
        red,
    });
    let t_hit = slot + (REACH / FLICK_V).min((far + 0.6) / FLICK_V);
    tells::publish(
        f,
        k,
        Shape::Line {
            p0: me,
            u,
            len: REACH + FRONT,
            half: 0.25,
        },
        t_hit,
    );
    f.ev(
        "ca_wind",
        k as i64,
        vec![
            fv(slot),
            fv(me[0]),
            fv(me[1]),
            fv(u[0]),
            fv(u[1]),
            iv(links as i64),
            bv(red),
        ],
    );
}

/// `n` clips bite at `at`, trailing along `way`.
fn bite(f: &mut Fight, k: usize, at: V2, n: usize, way: V2, red: bool, trap: bool) {
    let o = 1 - k;
    let first = f.brain.contralto[k].chain.q.len();
    let got = hang(f, k, n, way, red);
    if got == 0 {
        return;
    }
    if !trap {
        f.brain.contralto[k].bitten = true;
    }
    f.ev(
        "ca_bite",
        k as i64,
        vec![fv(at[0]), fv(at[1]), iv(first as i64), iv(got as i64), bv(trap)],
    );
    let dmg = if trap {
        DMG_TRAP
    } else {
        DMG_CLIP * (1.0 + 0.35 * (got as f64 - 1.0))
    };
    f.damage(k, o, dmg * TUNE, "clip", at, 0);
}

/// The clips on the floor: the old ones are swept up, and one bites the enemy that rolls over it.
fn traps(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let foe = f.balls[o].p;
    let r = radius(f, o);
    let s = &f.brain.contralto[k];
    let old = s.loose.iter().position(|l| t - l.t0 > LOOSE_BEATS * beat);
    if let Some(i) = old {
        let l = f.brain.contralto[k].loose.remove(i);
        f.ev("ca_pick", k as i64, vec![iv(l.id), iv(1)]);
        return;
    }
    if s.mode != Mode::Free || s.chain.q.len() >= CAP || !free(f, o) || special(s) {
        return;
    }
    let over = s
        .loose
        .iter()
        .position(|l| t - l.t0 > LOOSE_WAIT && geom::norm(geom::sub(l.at, foe)) < r + 0.1);
    if let Some(i) = over {
        let l = f.brain.contralto[k].loose.remove(i);
        f.ev("ca_pick", k as i64, vec![iv(l.id), iv(0)]);
        let way = trailing(f, o);
        bite(f, k, l.at, 1, way, l.red, true);
    }
}

/// A hard bounce off the ropes shakes the chain's last clip off.
fn shaken(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let from = f.brain.contralto[k].seen;
    let hard = f.events[from.min(f.events.len())..]
        .iter()
        .any(|e| e.kind == "rope" && e.who() == Some(o));
    f.brain.contralto[k].seen = f.events.len();
    let s = &f.brain.contralto[k];
    if !hard || f.balls[o].boost < SHAKE || s.mode != Mode::Free || special(s) {
        return;
    }
    let c = &mut f.brain.contralto[k].chain;
    let (Some(q), Some(old), Some(red)) = (c.q.pop(), c.old.pop(), c.red.pop()) else {
        return;
    };
    let v = geom::scale(geom::sub(q, old), 1.0 / f.rules.dt);
    let speed = geom::norm(v);
    let v = if speed > 7.0 { geom::scale(v, 7.0 / speed) } else { v };
    drop_clip(f, k, q, v, red);
}

// ------------------------------------------------------------------ the sit and the yank

/// It is off the chain: knocked away, or something else took over.
fn off(f: &mut Fight, k: usize) {
    let mode = f.brain.contralto[k].mode;
    if mode == Mode::Free {
        return;
    }
    f.brain.contralto[k].mode = Mode::Free;
    let b = &mut f.balls[k];
    b.air = false;
    b.walker = false;
    if geom::norm(b.v) < 0.5 {
        b.v = [f.rules.v, 0.0];
    }
    if matches!(mode, Mode::Taut { .. } | Mode::Yank { .. }) {
        let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        release(f, 1 - k, way);
    }
    f.ev("ca_break", k as i64, Vec::<Value>::new());
}

/// The way the enemy goes over: straight back over the fighter at `me` when there is room behind it, else turned as
/// little as it takes, and rather towards the camera (behind the fighter, a slam is hardly seen); and how far from the
/// fighter it comes down.
fn over_way(me: V2, u: V2, len: f64, lim: f64) -> (V2, f64) {
    let base = dmath::atan2(-u[1], -u[0]);
    let far = len.clamp(DOWN_MIN, DOWN_MAX);
    let mut best: Option<(f64, V2, f64)> = None;
    for i in -12..=12_i32 {
        let a = f64::from(i) * PI / 16.0;
        // where it would come down that way, kept off the ropes
        let to = geom::sub(inside(geom::add(me, geom::scale(dirv(base + a), far)), lim), me);
        let room = geom::norm(to);
        let up = 1.0 - geom::dot(geom::scale(to, 1.0 / room.max(1e-6)), D2);
        let cost = 0.6 * a.abs() + 0.5 * up + 3.0 * (far - room).max(0.0) + if room < DOWN_MIN { 10.0 } else { 0.0 };
        if room > 0.1 && best.is_none_or(|(c, ..)| cost < c - 1e-12) {
            best = Some((cost, geom::scale(to, 1.0 / room), room));
        }
    }
    best.map_or((geom::scale(u, -1.0), DOWN_MIN), |(_, w, room)| (w, room))
}

/// Where the enemy is on its way over at `u` of it (0 the snatch, 1 down), and how high (the picture's): half a circle
/// over the fighter at the chain's length, quick off the floor, slow at the top, quick down.
pub fn over_at(me: V2, u0: V2, len: f64, u2: V2, down: f64, u: f64) -> (V2, f64) {
    let u = clamp(u, 0.0, 1.0);
    let w = u + 0.115 * dmath::sin(2.0 * PI * u);
    let a = PI * w;
    let c = dmath::cos(a);
    let p = if c >= 0.0 {
        geom::add(me, geom::scale(u0, len * c))
    } else {
        geom::add(me, geom::scale(u2, -down * c))
    };
    (p, (len + (down - len) * w) * dmath::sin(a))
}

/// The enemy keeps away from a ball that sits on its chain: it runs, and pulls the chain of `left` clips straight.
fn scare(f: &mut Fight, k: usize, left: usize) {
    let r = radius(f, 1 - k) + LINK * left as f64 + 0.1;
    let (c, t) = (f.balls[k].p, f.t + 2.0 * f.rules.beat);
    tells::publish(f, k, Shape::Circle { c, r }, t);
}

/// What it does about the chain's end: the hunt's jump, the sit, the reel, the yank.
#[allow(clippy::too_many_lines)]
fn act(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let mode = f.brain.contralto[k].mode;
    if mode != Mode::Free && (lost(f, k) || f.winner.is_some() || f.balls[k].boost > KNOCKED || stunned(f, k)) {
        off(f, k);
        return;
    }
    if matches!(mode, Mode::Taut { .. } | Mode::Yank { .. }) && driven(f, o) {
        off(f, k);
        return;
    }
    let n = f.brain.contralto[k].chain.q.len();
    let me = f.balls[k].p;
    match mode {
        Mode::Free => {
            let s = &f.brain.contralto[k];
            let Some(zero) = s.zero else {
                return;
            };
            // on a half beat, with the chain's end near enough, it jumps to land on it on the beat
            let i8 = ((t - zero) / (0.5 * beat) + 1e-6).floor() as i64;
            let due = i8 != s.i8;
            f.brain.contralto[k].i8 = i8;
            if !due || i8.rem_euclid(2) == 0 || n < NEED || stunned(f, k) || lost(f, k) || !free(f, o) {
                return;
            }
            let s = &f.brain.contralto[k];
            if special(s) || f.balls[k].boost > super::STAGGER || f.winner.is_some() {
                return;
            }
            let end = s.chain.q[n - 1];
            if geom::norm(geom::sub(end, me)) > JUMP_REACH {
                return;
            }
            let t1 = zero + (i8 + 1) as f64 * 0.5 * beat;
            f.brain.contralto[k].flick = None;
            f.brain.contralto[k].mode = Mode::Jump { from: me, t0: t, t1 };
            f.balls[k].air = true;
            f.ev("ca_jump", k as i64, vec![fv(t1)]);
        }
        Mode::Jump { from, t0, t1 } => {
            if n == 0 {
                off(f, k);
                return;
            }
            let lim = f.rules.a - radius(f, k);
            let end = inside(f.brain.contralto[k].chain.q[n - 1], lim);
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            f.balls[k].p = lerp(from, end, u);
            if t + 1e-9 >= t1 {
                let b = &mut f.balls[k];
                b.p = end;
                b.air = false;
                b.walker = true;
                f.brain.contralto[k].mode = Mode::Sit { t0: t, reeled: 0 };
                scare(f, k, n);
                f.ev("ca_stomp", k as i64, vec![fv(end[0]), fv(end[1]), iv(n as i64)]);
            }
        }
        Mode::Sit { t0, mut reeled } => {
            if n == 0 {
                off(f, k);
                return;
            }
            let left = n - reeled.min(n - 1);
            // slack too long: it reels the chain in, a clip every half beat
            let due = ((t - t0) / (0.5 * beat) + 1e-6 - 2.0 * PATIENCE).floor() as i64;
            // (the last two only when nothing else helps: a short chain is hardly seen)
            let most = if due >= 3 { n - 1 } else { n.saturating_sub(2).max(1) };
            if due >= 0 && reeled < (due as usize + 1).min(most) {
                reeled += 1;
                f.brain.contralto[k].mode = Mode::Sit { t0, reeled };
                scare(f, k, n - reeled);
                f.ev("ca_reel", k as i64, vec![iv((n - reeled) as i64)]);
                return;
            }
            let gap = geom::sub(f.balls[o].p, me);
            let d = geom::norm(gap);
            let hug = d < HUG && t - t0 > HUG_WAIT * beat;
            let len = radius(f, o) + LINK * if hug { 1.0 } else { left as f64 };
            if (d < len - 0.02 && !hug) || !free(f, o) {
                return;
            }
            // taut: the enemy runs on the spot until the beat
            let u = unit(gap);
            let t1 = beat_after(f, t + SPOT * beat);
            f.brain.contralto[k].mode = Mode::Taut {
                at: me,
                t0: t,
                d0: d,
                t1,
                u,
                len,
            };
            let b = &mut f.balls[o];
            b.held = true;
            b.v = geom::scale(u, 1e-3);
            f.ev("ca_taut", k as i64, vec![fv(t1), fv(u[0]), fv(u[1]), fv(len)]);
        }
        Mode::Taut { at, t0, d0, t1, u, len } => {
            f.balls[k].p = at;
            let q = smooth((t - t0) / 0.12);
            let b = &mut f.balls[o];
            b.p = geom::add(at, geom::scale(u, d0 + (len - d0) * q));
            b.stun = b.stun.max(DAZE);
            if t + 1e-9 < t1 {
                return;
            }
            let lim = f.rules.a - radius(f, o) - 0.02;
            let (u2, down) = over_way(at, u, len.max(THROW), lim);
            let t2 = t1 + OVER * beat;
            f.brain.contralto[k].mode = Mode::Yank {
                at,
                t0: t1,
                t1: t2,
                u,
                len,
                u2,
                down,
                n,
            };
            f.ev(
                "ca_yank",
                k as i64,
                vec![
                    fv(t2),
                    fv(u[0]),
                    fv(u[1]),
                    fv(len),
                    fv(u2[0]),
                    fv(u2[1]),
                    fv(down),
                    iv(n as i64),
                ],
            );
            let p = f.balls[o].p;
            f.damage(k, o, DMG_YANK * TUNE, "yank", p, 0);
        }
        Mode::Yank {
            at,
            t0,
            t1,
            u,
            len,
            u2,
            down,
            n,
        } => {
            f.balls[k].p = at;
            let (p, _) = over_at(at, u, len, u2, down, (t - t0) / (t1 - t0).max(1e-6));
            let b = &mut f.balls[o];
            b.p = p;
            b.stun = b.stun.max(DAZE);
            if t + 1e-9 < t1 {
                return;
            }
            f.brain.contralto[k].mode = Mode::Free;
            let b = &mut f.balls[k];
            b.walker = false;
            b.v = geom::scale(u2, f.rules.v);
            f.balls[o].stun = 0.0;
            release(f, o, u2);
            let dmg = DMG_LAND + DMG_LAND_CLIP * n as f64;
            let hurt = f.damage(k, o, dmg * TUNE, "yankland", p, 0);
            if hurt {
                f.knock(o, u2, if n >= CAP { KNOCK_LAND_FULL } else { KNOCK_LAND });
            }
            f.ev("ca_land", k as i64, vec![fv(p[0]), fv(p[1]), iv(n as i64), bv(hurt)]);
            scatter(f, k, u2);
        }
    }
}

// ------------------------------------------------------------------ its step

/// Tells the picture what it is doing, 30 times a second.
fn pose(f: &mut Fight, k: usize) {
    let t = f.t;
    let s = &mut f.brain.contralto[k];
    if t < s.t_pose {
        return;
    }
    s.t_pose = t + 1.0 / 30.0 - 1e-9;
    let mode = match s.mode {
        Mode::Free if s.stamp.is_some() || s.meeting.is_some() || s.shredder.is_some() => 5,
        Mode::Free => 0,
        Mode::Jump { .. } => 1,
        Mode::Sit { .. } => 2,
        Mode::Taut { .. } => 3,
        Mode::Yank { .. } => 4,
    };
    let bits = s
        .chain
        .red
        .iter()
        .enumerate()
        .fold(0, |b, (i, &r)| b | (i64::from(r) << i));
    let mut data = vec![iv(mode), fv(s.th), iv(bits), iv(s.chain.q.len() as i64)];
    for q in &s.chain.q {
        data.push(fv(q[0]));
        data.push(fv(q[1]));
    }
    f.ev("ca_pose", k as i64, data);
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL;
    let o = 1 - k;
    stamp::step(f, k);
    meeting::step(f, k, dt);
    shredder::step(f, k, dt);
    shaken(f, k);
    flicks(f, k, dt);
    traps(f, k);
    act(f, k);
    let s = &f.brain.contralto[k];
    let pin = match s.mode {
        Mode::Sit { reeled, .. } => Some(s.chain.q.len().saturating_sub(1 + reeled)),
        Mode::Taut { .. } | Mode::Yank { .. } => Some(s.chain.q.len().saturating_sub(1)),
        _ => None,
    };
    if !meeting::drives_chain(s) {
        swing(f, k, dt, pin);
    }
    // it faces the clip it aims, the chain's end it hunts, else the enemy
    let s = &f.brain.contralto[k];
    if s.flick.is_none() {
        let look = match s.chain.q.last() {
            Some(q) if s.chain.q.len() >= NEED && s.mode == Mode::Free && !special(s) => *q,
            _ => f.balls[o].p,
        };
        let to = geom::sub(look, f.balls[k].p);
        if geom::norm(to) > 0.2 {
            let want = dmath::atan2(to[1], to[0]);
            let s = &mut f.brain.contralto[k];
            s.th += geom::wrap(want - s.th) * (1.0 - dmath::exp(-14.0 * dt));
        }
    }
    let th = f.brain.contralto[k].th;
    f.balls[k].th = th.rem_euclid(dmath::TAU);
    pose(f, k);
}

/// What it wants for this step (`None`: the fighter is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.contralto[k];
    if let Some(w) = shredder::want(s, v).or_else(|| meeting::want(s, v)) {
        return Some(w);
    }
    if let Some(w) = stamp::want(s, v) {
        return Some(blocks::dodge(f, k, v, w));
    }
    let still = Want {
        dir: v.u,
        pace: 0.0,
        turn: 0.0,
        accel: 40.0,
        ropes: true,
    };
    if s.mode != Mode::Free {
        return Some(still);
    }
    let n = s.chain.q.len();
    if n >= NEED && !special(s) {
        // the hunt: to the chain's end, a little ahead of it
        let end = s.chain.q[n - 1];
        let lead = geom::scale(geom::sub(end, s.chain.old[n - 1]), 0.12 / f.rules.dt);
        let to = geom::sub(inside(geom::add(end, lead), v.lim), v.me);
        let gap = geom::norm(to);
        return Some(Want {
            dir: if gap > 0.05 { unit(to) } else { v.tg },
            pace: clamp(gap / 0.35, 0.3, HUNT),
            turn: 720.0,
            accel: 14.0,
            ropes: true,
        });
    }
    let w = blocks::keep(v, STAND, 1.0);
    Some(blocks::dodge(f, k, v, w))
}

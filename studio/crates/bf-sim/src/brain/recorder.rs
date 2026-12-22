//! BASS RECORDER, the 51st fighter, born reworked (design: `docs/studio/2026-12-22-bass-recorder-design.md`). The word is the
//! fighter: it **tapes** whatever the enemy does and plays it back at it, to one tune, Hot Cross Buns (four bars: mi re
//! do, mi re do, do do do do re re re re, mi re do).
//!
//! Its standard attack is PLAYBACK. The last [`TAPE`] units of the enemy's own path always stand on the floor as a
//! ribbon of tape, from the enemy to the recorder, which walks at the ribbon's tail and reels it in. A **take**, a
//! double of the enemy wound out of tape, is wound up at the recorder's window, leaves so that it lands on its note,
//! runs along the tape (fixed when it leaves), and off the tape's end goes on after the enemy, turning only so fast
//! ([`HOMING`]): an enemy that turns hard gets away from itself. It lands on every bar's *do*; from level 2 a small one
//! lands on *re* too, from level 3 a tiny one on *mi*. In the tune's third bar the take that landed on the second bar's
//! *do* stays with its owner and slaps it eight times (STOP HITTING YOURSELF); the fourth bar's *do* is a giant. A take that
//! misses flies on into the ropes and bursts.
//!
//! Its level 2 special is STUCK ON REPEAT ([`stuck`]), its level 3 special BAD EDIT ([`edit`]), its low special GREATEST
//! HITS ([`hits`]). They go one at a time and start on a bar line of the tune; the tune starts again after them.
//!
//! Events (its own):
//! - `br_tape` (1 on or 0 off, then when on the seed points x, y ...): the tape is (re)laid from the recorder to the enemy, or
//!   reeled in; between the two it follows the enemy (the picture lays it from the recorded path by the same rule).
//! - `br_note` (the phrase's beat 0 to 15, the eighth 0 or 1, the degree 0 do, 1 re, 2 mi, what happened: 0 its own note, 1
//!   a take landed on it, 2 a take missed it, the note's time): the tune.
//! - `br_wind` (take id, size, the time it is due, its kind): a take is being wound at the window. Kinds: 0 a *do*, 1 a small one,
//!   2 the *do* that stays to slap, 3 the giant.
//! - `br_go` (take id, then the polyline x, y ...): it leaves along the tape.
//! - `br_at` (take id, x, y): where a take is, sixty times a second and at its turns.
//! - `br_hit` (take id, x, y, the way it went x, y, size, kind, 1 when head on): it lands (the slaps too, kind 4).
//! - `br_miss` (take id): its note has passed without it.
//! - `br_burst` (take id, x, y, vx, vy, why: 0 landed, 1 a rope, 2 called back): it comes apart into curls of tape.
//!
//! Hits: `take`, `small`, `slap`, `giant`, and its specials' own.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::View;
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod edit;
pub mod hits;
pub mod stuck;
#[cfg(test)]
mod tests;

/// The fighter.
pub const NAME: &str = "BASS RECORDER";

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame), and toward the camera.
pub const U: V2 = [S2, -S2];
pub const D: V2 = [S2, S2];

/// The tape on the floor: its longest, and how short the recorder reels it when the enemy stands still.
pub const TAPE: f64 = 3.3;
const TAPE_MIN: f64 = 2.5;
/// A new point is laid when the enemy has gone this far.
const LAY: f64 = 0.06;
/// The bow of the tape it starts with (it has been taping since before the bell).
const SEED_BOW: f64 = 0.45;

/// Beats a take is wound before its note at the earliest, and the least it is wound before it may leave.
const WIND: f64 = 2.0;
const WIND_MIN: f64 = 0.3;
/// How fast a take likes to run, and the slowest and fastest it may to be on time.
const RUN: f64 = 5.4;
const RUN_MIN: f64 = 1.4;
const RUN_MAX: f64 = 9.5;
/// How fast a take turns after the enemy off the end of the tape, in radians a second.
const HOMING: f64 = 3.4;
/// Beats after its note at which a take that has not landed is a miss, and at which it can no longer hurt.
const LATE: f64 = 0.12;
const WILD: f64 = 0.7;
/// How often a take's place is told, in seconds.
const TELL: f64 = 1.0 / 60.0;

/// The sizes of the takes, as a share of the enemy's own: tiny, small, the *do*, the giant.
pub const TINY: f64 = 0.48;
pub const SMALL: f64 = 0.66;
pub const FULL: f64 = 1.0;
pub const GIANT: f64 = 1.4;

/// Damage: a tiny and a small take, a *do*, one slap of eight, the giant; and their knocks.
const DMG_TINY: f64 = 2.0;
const DMG_SMALL: f64 = 2.8;
const DMG_TAKE: f64 = 9.0;
const DMG_SLAP: f64 = 1.4;
const DMG_GIANT: f64 = 13.0;
/// A take met head on (the enemy turned back into its own past) hits this much harder.
const HEAD_ON: f64 = 1.3;
const KNOCK_SMALL: f64 = 0.35;
const KNOCK_TAKE: f64 = 0.95;
const KNOCK_SLAP: f64 = 0.4;
const KNOCK_GIANT: f64 = 1.3;
/// How far a slapping take springs back between two slaps.
const SPRING: f64 = 0.75;

/// Balance: every hit on it counts this many times (through the ball's `guard`).
pub(crate) const FRAIL: f64 = 1.0;

/// Its footwork: it likes to be this far from the enemy (the tape needs the room), and looks at so many places round it.
const ROOM: f64 = 3.0;
const SPOTS: i32 = 24;

/// The tune, in eighths of its four bars: the degree sung there (0 do, 1 re, 2 mi).
pub const TUNE: [Option<i64>; 32] = {
    let mut t = [None; 32];
    let mut bar = 0;
    while bar < 4 {
        if bar != 2 {
            t[bar * 8] = Some(2);
            t[bar * 8 + 2] = Some(1);
            t[bar * 8 + 4] = Some(0);
        }
        bar += 1;
    }
    let mut i = 0;
    while i < 8 {
        t[16 + i] = Some(if i < 4 { 0 } else { 1 });
        i += 1;
    }
    t
};

/// What a take is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// Lands on a *do*.
    Do,
    /// A small one ahead of it, on *mi* or *re*.
    Small,
    /// The second bar's *do*: it stays and slaps through the third bar.
    Stay,
    /// The last *do*.
    Giant,
}

impl Job {
    fn code(self) -> i64 {
        match self {
            Job::Do => 0,
            Job::Small => 1,
            Job::Stay => 2,
            Job::Giant => 3,
        }
    }
}

/// What a take is doing.
#[derive(Clone, Debug)]
enum Phase {
    /// Being wound at the window.
    Wind,
    /// Running along the tape: the polyline and how far along it is.
    Rail(Vec<V2>, f64),
    /// Off the end of the tape.
    Free,
    /// Slapping its owner: which slap comes next.
    Slap(usize),
}

/// A take: a double of the enemy wound out of tape.
#[derive(Clone, Debug)]
pub struct Take {
    id: i64,
    job: Job,
    size: f64,
    /// When it was started, and when it is due (its note).
    t0: f64,
    t_due: f64,
    p: V2,
    v: V2,
    phase: Phase,
    missed: bool,
    t_told: f64,
}

/// What a BASS RECORDER remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// When the fight's beat 0 was, and the last beat seen.
    t_beat0: f64,
    kb: i64,
    /// The beat the tune's phrase starts on (it comes round every 16).
    phrase: i64,
    /// The next eighth of the tune to sound, counted from beat 0, and the next beat to wind takes for.
    eighth: i64,
    wound: i64,
    /// The tape: the enemy's path, the tail first; whether it is laid.
    tape: Vec<V2>,
    taping: bool,
    takes: Vec<Take>,
    next_id: i64,
    /// Which *do* last landed on time (the beat it was due), for the tune.
    landed: Vec<f64>,
    /// Its biggest hits so far: the damage before the fight's scales, and the way each went.
    pub(crate) best: Vec<hits::Hit>,
    stuck: Option<stuck::Stuck>,
    edit: Option<edit::Edit>,
    hits: Option<hits::Hits>,
    /// Which of its two level specials went last: from level 3 on they take turns.
    last: Option<AbilityKind>,
    /// Until when the enemy skips after a BAD EDIT.
    skip: Option<edit::Skip>,
}

pub(crate) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(crate) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a BASS RECORDER.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// Whether one of its specials is under way.
fn busy(f: &Fight, k: usize) -> bool {
    let s = &f.brain.recorder[k];
    s.stuck.is_some() || s.edit.is_some() || s.hits.is_some()
}

/// `fire`'s branch for the BASS RECORDER: its three specials; says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    if ab.kind != AbilityKind::GreatestHits {
        f.brain.recorder[k].last = Some(ab.kind.clone());
    }
    match ab.kind {
        AbilityKind::StuckLoop => stuck::fire(f, k),
        AbilityKind::BadEdit => edit::fire(f, k),
        AbilityKind::GreatestHits => hits::fire(f, k),
        _ => return false,
    }
    true
}

/// Whether its special `ab` cannot start now: they go one at a time, not while the enemy is in someone else's hands, and it
/// plays its song to the end first (the low one only waits for a bar line); STUCK ON REPEAT and BAD EDIT take turns. (It is announced only when it starts.)
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    on(f, k)
        && matches!(
            ab.kind,
            AbilityKind::StuckLoop | AbilityKind::BadEdit | AbilityKind::GreatestHits
        )
        && (busy(f, k) || !free(f, 1 - k) || held(f, k) || {
            let s = &f.brain.recorder[k];
            let sung = s.kb - s.phrase;
            if ab.kind == AbilityKind::GreatestHits {
                sung.rem_euclid(4) != 0
            } else {
                let again = f.balls[k].level >= 3 && s.last.as_ref() == Some(&ab.kind);
                again || sung < 16 || sung.rem_euclid(16) != 0
            }
        })
}

/// Whether something else holds fighter `k` (swallowed, grabbed, pinned, in pieces, rewinding).
pub(crate) fn held(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || crate::fight::rewinding(f, k)
}

/// Whether something besides a hold drives fighter `o` now: grabbed or pinned, in a hop, a step, a strut, a dive or
/// a flight of its own, anchored, smashed or rewinding.
pub(crate) fn driven(f: &Fight, o: usize) -> bool {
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
        || crate::fight::rewinding(f, o)
}

/// Whether nothing else drives or holds fighter `o` now.
pub(crate) fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o)
}

/// Lets fighter `o` go again: the fight moves it, at the shared speed along `way`.
pub(crate) fn release(f: &mut Fight, o: usize, way: V2) {
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.held = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 {
        geom::scale(way, v / n)
    } else {
        geom::scale(U, v)
    };
}

/// A hit of its own: the damage, remembered for GREATEST HITS.
pub(crate) fn strike(f: &mut Fight, k: usize, dmg: f64, kind: &str, at: V2, way: V2, keep: bool) -> bool {
    let landed = f.damage(k, 1 - k, dmg, kind, at, 0);
    if landed && keep {
        hits::remember(&mut f.brain.recorder[k].best, hits::Hit { dmg, way });
    }
    landed
}

/// The length of a polyline.
fn length(p: &[V2]) -> f64 {
    p.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum()
}

/// The point `s` along a polyline, and the way it goes there.
fn along(p: &[V2], s: f64) -> (V2, V2) {
    let mut left = s.max(0.0);
    for w in p.windows(2) {
        let d = geom::sub(w[1], w[0]);
        let n = geom::norm(d);
        if n < 1e-9 {
            continue;
        }
        if left <= n {
            return (geom::add(w[0], geom::scale(d, left / n)), geom::div(d, n));
        }
        left -= n;
    }
    let end = p.last().copied().unwrap_or([0.0; 2]);
    let way = p
        .windows(2)
        .rev()
        .map(|w| geom::sub(w[1], w[0]))
        .find(|d| geom::norm(*d) > 1e-9)
        .map_or(U, unit);
    (end, way)
}

/// How far a take `s` along the rail still has to run until it touches an enemy that stays at `foe`: along the rail to
/// the first place that near, or to the rail's end and straight on.
fn reach(rail: &[V2], s: f64, foe: V2, touch: f64) -> f64 {
    let long = length(rail);
    let mut x = s;
    while x < long {
        if geom::norm(geom::sub(along(rail, x).0, foe)) < touch {
            return x - s;
        }
        x += 0.08;
    }
    let end = rail.last().copied().unwrap_or(foe);
    (long - s).max(0.0) + (geom::norm(geom::sub(foe, end)) - touch).max(0.0)
}

/// The tape it starts with, from the recorder at `me` to the enemy at `foe`: a lazy S across the ring.
pub fn seed(me: V2, foe: V2) -> Vec<V2> {
    let d = geom::sub(foe, me);
    let side = unit([-d[1], d[0]]);
    (0..=24)
        .map(|i| {
            let u = f64::from(i) / 24.0;
            let bow = SEED_BOW * dmath::sin(dmath::TAU * u);
            geom::add(geom::add(me, geom::scale(d, u)), geom::scale(side, bow))
        })
        .collect()
}

/// Lays the tape afresh from the recorder to the enemy.
fn lay(f: &mut Fight, k: usize) {
    let pts = seed(f.balls[k].p, f.balls[1 - k].p);
    let mut data = vec![iv(1)];
    for p in &pts {
        data.push(fv(p[0]));
        data.push(fv(p[1]));
    }
    let s = &mut f.brain.recorder[k];
    s.tape = pts;
    s.taping = true;
    f.ev("br_tape", k as i64, data);
}

/// Reels the tape in and calls its takes back (a special starts).
pub(crate) fn unlay(f: &mut Fight, k: usize) {
    let takes = std::mem::take(&mut f.brain.recorder[k].takes);
    for t in &takes {
        burst(f, k, t, 2);
    }
    let s = &mut f.brain.recorder[k];
    s.tape.clear();
    s.taping = false;
    f.ev("br_tape", k as i64, vec![iv(0)]);
}

/// The tune starts again after a special: the tape is laid, and the phrase begins on the next bar line.
pub(crate) fn again(f: &mut Fight, k: usize) {
    if f.winner.is_some() {
        return;
    }
    lay(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let s = &mut f.brain.recorder[k];
    let at = (t - s.t_beat0) / beat - 1e-6;
    let bar = (at / 4.0).ceil() as i64;
    s.phrase = 4 * bar;
    s.eighth = 8 * bar;
    s.wound = 4 * bar;
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.recorder[k].ready {
        return;
    }
    let t = f.t;
    let s = &mut f.brain.recorder[k];
    s.ready = true;
    s.t_beat0 = t;
    lay(f, k);
}

/// The fighter's beat: it sets its clock by it.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    let s = &mut f.brain.recorder[k];
    s.t_beat0 = t - kb as f64 * beat;
    s.kb = kb;
}

/// The take due on beat `b` of the phrase, by the recorder's level.
fn due(b: i64, level: i64) -> Option<(Job, f64)> {
    match b.rem_euclid(16) {
        2 => Some((Job::Do, FULL)),
        6 => Some((Job::Stay, FULL)),
        14 => Some((Job::Giant, GIANT)),
        1 | 5 | 13 if level >= 2 => Some((Job::Small, SMALL)),
        0 | 4 | 12 if level >= 3 => Some((Job::Small, TINY)),
        _ => None,
    }
}

/// The fighter's step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    // how much of a hit lands on it
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL;
    // its own beat counter (a stunned fighter is told of no beat)
    let (t, beat) = (f.t, f.rules.beat);
    let now = (t - f.brain.recorder[k].t_beat0) / beat;
    f.brain.recorder[k].kb = (now + 1e-6).floor() as i64;
    stuck::step(f, k);
    edit::step(f, k);
    hits::step(f, k);
    if !busy(f, k) {
        tape(f, k);
        wind(f, k);
    }
    takes(f, k, dt);
    tune(f, k);
}

/// The tape follows the enemy, and the recorder reels in its tail.
fn tape(f: &mut Fight, k: usize) {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let s = &mut f.brain.recorder[k];
    if !s.taping {
        return;
    }
    if s.tape.last().is_none_or(|p| geom::norm(geom::sub(foe, *p)) > LAY) {
        s.tape.push(foe);
    }
    let mut long = length(&s.tape);
    while s.tape.len() > 2 {
        let first = geom::norm(geom::sub(s.tape[1], s.tape[0]));
        let near = geom::norm(geom::sub(s.tape[0], me)) < 0.35;
        if long > TAPE || (near && long > TAPE_MIN) {
            s.tape.remove(0);
            long -= first;
        } else {
            break;
        }
    }
}

/// Starts the takes that are due [`WIND`] beats from now.
fn wind(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    if f.winner.is_some() || held(f, k) {
        return;
    }
    let level = f.balls[k].level;
    let me = f.balls[k].p;
    loop {
        let s = &mut f.brain.recorder[k];
        let b = s.wound;
        let t_due = s.t_beat0 + (b as f64 + WIND) * beat;
        if t + 1e-9 < s.t_beat0 + b as f64 * beat {
            return;
        }
        s.wound += 1;
        let Some((job, size)) = due(b + WIND as i64 - s.phrase, level) else {
            continue;
        };
        // (nothing before the phrase starts)
        if b + (WIND as i64) < s.phrase {
            continue;
        }
        let id = s.next_id;
        s.next_id += 1;
        s.takes.push(Take {
            id,
            job,
            size,
            t0: t,
            t_due,
            p: me,
            v: [0.0; 2],
            phase: Phase::Wind,
            missed: false,
            t_told: t,
        });
        f.ev("br_wind", k as i64, vec![iv(id), fv(size), fv(t_due), iv(job.code())]);
    }
}

/// A take comes apart.
fn burst(f: &mut Fight, k: usize, t: &Take, why: i64) {
    f.ev(
        "br_burst",
        k as i64,
        vec![iv(t.id), fv(t.p[0]), fv(t.p[1]), fv(t.v[0]), fv(t.v[1]), iv(why)],
    );
}

/// Every take's step.
fn takes(f: &mut Fight, k: usize, dt: f64) {
    let list = std::mem::take(&mut f.brain.recorder[k].takes);
    let mut kept = Vec::with_capacity(list.len());
    for mut tk in list {
        if f.winner.is_some() {
            burst(f, k, &tk, 2);
            continue;
        }
        if fly(f, k, &mut tk, dt) {
            if !matches!(tk.phase, Phase::Wind) && f.t - tk.t_told >= TELL - 1e-9 {
                tk.t_told = f.t;
                f.ev("br_at", k as i64, vec![iv(tk.id), fv(tk.p[0]), fv(tk.p[1])]);
            }
            kept.push(tk);
        }
    }
    f.brain.recorder[k].takes.append(&mut kept);
}

/// One take's step; false when it is gone.
fn fly(f: &mut Fight, k: usize, tk: &mut Take, dt: f64) -> bool {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let (foe, foe_v) = (f.balls[o].p, f.balls[o].v);
    let touch = radius(f, o) * (0.92 + 0.92 * tk.size);
    match tk.phase.clone() {
        Phase::Wind => {
            tk.p = f.balls[k].p;
            // it leaves when a good run is just long enough to land on its note
            let mut rail = vec![tk.p];
            rail.extend(f.brain.recorder[k].tape.iter().copied());
            let run = reach(&rail, 0.0, foe, touch);
            let closing = (RUN - 0.6 * geom::norm(foe_v)).max(2.4);
            let left = tk.t_due - t;
            if t - tk.t0 >= WIND_MIN * beat && left <= run / closing {
                let mut data = vec![iv(tk.id)];
                for p in &rail {
                    data.push(fv(p[0]));
                    data.push(fv(p[1]));
                }
                f.ev("br_go", k as i64, data);
                tk.phase = Phase::Rail(rail, 0.0);
            }
            return true;
        }
        Phase::Rail(rail, s) => {
            let long = length(&rail);
            let end = rail.last().copied().unwrap_or(tk.p);
            let away = geom::dot(foe_v, unit(geom::sub(foe, end))).max(0.0) * clamp(1.0 - (long - s), 0.0, 1.0);
            let v = pace(reach(&rail, s, foe, touch), tk.t_due - t, away);
            let s = s + v * dt;
            let (p, way) = along(&rail, s);
            tk.p = p;
            tk.v = geom::scale(way, v);
            tk.phase = if s >= long { Phase::Free } else { Phase::Rail(rail, s) };
        }
        Phase::Free => {
            let to = geom::sub(foe, tk.p);
            let d = geom::norm(to);
            let have = dmath::atan2(tk.v[1], tk.v[0]);
            let turn = if tk.missed && tk.job != Job::Stay {
                0.0
            } else {
                let want = dmath::atan2(to[1], to[0]);
                let most = HOMING * dt * if tk.missed { 4.0 } else { 1.0 };
                clamp(geom::wrap(want - have), -most, most)
            };
            let way = [dmath::cos(have + turn), dmath::sin(have + turn)];
            let away = geom::dot(foe_v, way).max(0.0);
            let v = if tk.missed {
                geom::norm(tk.v).clamp(RUN_MIN, RUN)
            } else {
                pace((d - touch).max(0.0), tk.t_due - t, away)
            };
            tk.v = geom::scale(way, v);
            tk.p = geom::add(tk.p, geom::scale(tk.v, dt));
            // the ropes: it bursts on them (the one that stays bounces and comes back)
            let lim = f.rules.a - 0.5 * radius(f, o) * tk.size;
            if tk.p[0].abs() > lim || tk.p[1].abs() > lim {
                if tk.job != Job::Stay {
                    if !tk.missed {
                        f.ev("br_miss", k as i64, vec![iv(tk.id)]);
                    }
                    burst(f, k, tk, 1);
                    return false;
                }
                for ax in 0..2 {
                    if tk.p[ax].abs() > lim {
                        tk.p[ax] = lim.copysign(tk.p[ax]);
                        tk.v[ax] = -tk.v[ax];
                    }
                }
            }
        }
        Phase::Slap(i) => return slap(f, k, tk, i, touch),
    }
    // it meets its owner
    let q = geom::sub(foe, tk.p);
    let d = geom::norm(q);
    let wild = t > tk.t_due + WILD * beat;
    if d < touch && !wild && !(tk.missed && tk.job == Job::Stay) {
        return land(f, k, tk, d);
    }
    if !tk.missed && t > tk.t_due + LATE * beat {
        tk.missed = true;
        f.ev("br_miss", k as i64, vec![iv(tk.id)]);
    }
    // the one that stays is with its owner by the third bar, whatever happened
    if tk.job == Job::Stay && t + 1e-9 >= tk.t_due + 2.0 * beat {
        tk.phase = Phase::Slap(0);
    }
    true
}

/// How fast to run `rest` so as to land in `left` seconds, for an enemy going away at `away`.
fn pace(rest: f64, left: f64, away: f64) -> f64 {
    if left < 0.02 {
        return clamp(RUN + away, RUN_MIN, RUN_MAX);
    }
    clamp(rest / left + away, RUN_MIN, RUN_MAX)
}

/// A take lands on its owner; false when it is gone.
fn land(f: &mut Fight, k: usize, tk: &mut Take, d: f64) -> bool {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let way = unit(tk.v);
    let n = if d > 1e-6 {
        geom::div(geom::sub(foe, tk.p), d)
    } else {
        way
    };
    let v = f.balls[o].v;
    let head_on = geom::norm(v) > 0.5 && geom::dot(unit(v), way) < -0.4;
    let at = geom::sub(foe, geom::scale(n, radius(f, o)));
    let (dmg, kind, knock) = match tk.job {
        Job::Small if tk.size < 0.55 => (DMG_TINY, "small", KNOCK_SMALL),
        Job::Small => (DMG_SMALL, "small", KNOCK_SMALL),
        Job::Do | Job::Stay => (DMG_TAKE, "take", KNOCK_TAKE),
        Job::Giant => (DMG_GIANT, "giant", KNOCK_GIANT),
    };
    let dmg = dmg * if head_on && tk.job != Job::Small { HEAD_ON } else { 1.0 };
    let push = geom::add(geom::scale(n, 0.7), geom::scale(way, 0.6));
    if strike(f, k, dmg, kind, at, push, tk.job != Job::Small) {
        f.knock(o, push, knock);
    }
    if tk.job != Job::Small && !tk.missed {
        f.brain.recorder[k].landed.push(tk.t_due);
    }
    f.ev(
        "br_hit",
        k as i64,
        vec![
            iv(tk.id),
            fv(at[0]),
            fv(at[1]),
            fv(way[0]),
            fv(way[1]),
            fv(tk.size),
            iv(tk.job.code()),
            iv(i64::from(head_on)),
        ],
    );
    if tk.job == Job::Stay {
        // it springs off and hangs round for the third bar
        tk.phase = Phase::Slap(0);
        return true;
    }
    burst(f, k, tk, 0);
    false
}

/// The third bar: the take springs round its owner and slaps it on every eighth; false when it is gone.
fn slap(f: &mut Fight, k: usize, tk: &mut Take, i: usize, touch: f64) -> bool {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let foe = f.balls[o].p;
    let first = tk.t_due + 2.0 * beat;
    let half = 0.5 * beat;
    let at = |j: usize| first + j as f64 * half;
    // where it touches on slap `j`: a third of a turn on each time
    let side = |j: usize| {
        let a = 0.6 + 2.25 * j as f64 + tk.id as f64;
        [dmath::cos(a), dmath::sin(a)]
    };
    let (from, to, u) = if i == 0 {
        (side(0), side(0), clamp((t - (first - half)) / half, 0.0, 1.0))
    } else {
        (side(i - 1), side(i), clamp((t - at(i - 1)) / half, 0.0, 1.0))
    };
    let e = u * u * (3.0 - 2.0 * u);
    let mut dir = geom::add(geom::scale(from, 1.0 - e), geom::scale(to, e));
    if geom::norm(dir) < 0.2 {
        dir = geom::add(dir, geom::scale([-to[1], to[0]], 0.4));
    }
    let dir = unit(dir);
    let out = touch * 0.97 + SPRING * 4.0 * u * (1.0 - u) * if i == 0 { 1.4 } else { 1.0 };
    let goal = geom::add(foe, geom::scale(dir, out));
    // it eases onto its orbit from wherever the *do* left it
    let ease = if i == 0 { 0.16 } else { 0.55 };
    let was = tk.p;
    tk.p = geom::add(tk.p, geom::scale(geom::sub(goal, tk.p), ease));
    tk.v = geom::scale(geom::sub(tk.p, was), 1.0 / f.rules.dt);
    let lim = f.rules.a - 0.35;
    tk.p = [clamp(tk.p[0], -lim, lim), clamp(tk.p[1], -lim, lim)];
    if t + 1e-9 < at(i) {
        return true;
    }
    let way = geom::scale(side(i), -1.0);
    let hit = geom::add(foe, geom::scale(side(i), radius(f, o)));
    if strike(f, k, DMG_SLAP, "slap", hit, way, false) {
        f.knock(o, way, KNOCK_SLAP);
    }
    f.ev(
        "br_hit",
        k as i64,
        vec![
            iv(tk.id),
            fv(hit[0]),
            fv(hit[1]),
            fv(way[0]),
            fv(way[1]),
            fv(tk.size),
            iv(4),
            iv(0),
        ],
    );
    if i + 1 == 8 {
        burst(f, k, tk, 0);
        return false;
    }
    tk.phase = Phase::Slap(i + 1);
    true
}

/// The tune: each eighth that has a note tells of it, a *do* a moment late, once it is known whether its take landed.
fn tune(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let quiet = busy(f, k) || f.winner.is_some();
    loop {
        let s = &mut f.brain.recorder[k];
        let e = s.eighth;
        let due = s.t_beat0 + e as f64 * 0.5 * beat;
        if t + 1e-9 < due + LATE * beat + 1e-6 {
            return;
        }
        s.eighth += 1;
        let b = e - 2 * s.phrase;
        if quiet || b < 0 {
            continue;
        }
        let i = b.rem_euclid(32) as usize;
        let Some(degree) = TUNE[i] else {
            continue;
        };
        let what = if degree == 0 && i / 8 != 2 {
            if s.landed.iter().any(|x| (x - due).abs() < 0.1 * beat) {
                1
            } else {
                2
            }
        } else {
            0
        };
        let data = vec![iv(i as i64 / 2), iv(i as i64 % 2), iv(degree), iv(what), fv(due)];
        f.ev("br_note", k as i64, data);
    }
}

/// What a BASS RECORDER wants for this step (`None`: the fighter is not one): to walk at the tail of its tape, a tape's
/// length from the enemy; or to stand where its special needs it.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.recorder[k];
    if let Some(spot) = stuck::stand(s).or_else(|| edit::stand(s, v)).or_else(|| hits::stand(s, v)) {
        let to = geom::sub(spot, v.me);
        let gap = geom::norm(to);
        return Some(Want {
            dir: if gap > 0.03 { unit(to) } else { v.u },
            pace: clamp(gap * 2.2, 0.0, 1.8),
            turn: 1080.0,
            accel: 14.0,
            ropes: true,
        });
    }
    // of the places a tape's length from the enemy, the one that is nearest, by the tail of the tape and not past the enemy
    let tail = s.tape.first().copied().unwrap_or(v.me);
    let from = dmath::atan2(-v.u[1], -v.u[0]);
    let mut best = (f64::MAX, v.me);
    for i in 0..SPOTS {
        let a = from + dmath::TAU * f64::from(i) / f64::from(SPOTS);
        let p = geom::add(v.foe, geom::scale([dmath::cos(a), dmath::sin(a)], ROOM));
        let q = [clamp(p[0], -v.lim, v.lim), clamp(p[1], -v.lim, v.lim)];
        let gap = geom::norm(geom::sub(q, v.foe));
        // walking through the enemy is no way there
        let way = geom::sub(q, v.me);
        let u = clamp(
            geom::dot(geom::sub(v.foe, v.me), way) / geom::dot(way, way).max(1e-9),
            0.0,
            1.0,
        );
        let miss = geom::norm(geom::sub(geom::add(v.me, geom::scale(way, u)), v.foe));
        let cost = geom::norm(way)
            + 0.5 * geom::norm(geom::sub(q, tail))
            + 3.0 * (ROOM - gap).max(0.0)
            + 3.0 * (1.5 - miss).max(0.0);
        if cost < best.0 - 1e-9 {
            best = (cost, q);
        }
    }
    let to = geom::sub(best.1, v.me);
    let n = geom::norm(to);
    Some(Want {
        dir: if n > 0.04 { unit(to) } else { v.tg },
        pace: clamp(0.15 + 1.2 * n, 0.15, if v.dist < 2.0 { 1.5 } else { 1.2 }),
        turn: 620.0,
        accel: 8.0,
        ropes: true,
    })
}

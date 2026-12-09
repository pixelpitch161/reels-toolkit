//! SUB-CONTRABASS SAX's try-out workbench (brainstorm of Dec 9, 2026): a new fighter whose move set is not picked
//! yet. It is a developer fighter (never offered in the app): its roster entry has no weapon and no abilities of
//! its own (kind `dummy`), and everything it does is here, switched by the pair rule `lab` (pick codes that start
//! with `Z`, see [`super::lab`]). It fights only in a rework fight whose `forms` gives it form 2 or more. This file
//! goes when the picks are built as the fighter's real kinds.
//!
//! - **Style** (pick one, none: it walks to its distance on the centre side): `ZS1` giant steps (one stride a beat,
//!   every footfall a stomp), `ZS2` long breath (three beats in while it backs off, five beats out while it
//!   advances), `ZS3` back to the ropes (it slides along a rope, bell to the ring, and is not moved by a light
//!   knock).
//! - **Main attack** (none: `ZA1`; several: they take turns, and TIMBER beside another falls only on a near enemy): `ZA1` 26 HERTZ (wavefronts out of the bell, in a
//!   cone), `ZA2` FAULT LINE (a crack runs at the enemy, erupts and stays open), `ZA3` TIMBER (the whole horn
//!   falls on the enemy and gets up where its bell landed).
//! - **Add-ons**: `ZB1` biggest ball, `ZB2` the ropes hum after each of its notes.
//! - **First special**: `ZU1` OCTAVE DOWN (default), `ZU2` 13 METRES. **Second**: `ZV1` WORLD RECORD (default),
//!   `ZV2` PATENT DRAWING. **Low HP**: `ZL1` 164 YEARS (default), `ZL2` TIMBER! three falls.
//!
//! Events (all its own; the picture's and the sound's try-out files read them): `fx_size` (scale, seconds),
//! `fx_aim` (x, y, aim, half-angle, seconds, fronts), `fx_front` (x, y, aim, half-angle, speed, reach, which),
//! `crack` (id, run seconds, glow seconds, open seconds, then its points), `erupt` (id, 1 when it hit),
//! `crack_end` (id), `fx_timber` (to lock, to fall, to land, to up, length, half-width, 1 for the big one),
//! `timber_lock` (x, y, aim, length, half-width), `timber` (x, y, aim, length, 1 when it hit, seconds it lies),
//! `fx_timber_end`, `fx_step` (x, y, foot, reach), `fx_air` (1 in / 0 out, seconds), `shrug` (x, y), `fx_hum`
//! (seconds), `hum_hit` (x, y), `fx_octave` (seconds), `octave` (1 when it hit, seconds, aim, half-angle, reach),
//! `far` (seconds, radius), `record` (seconds, scale), `record_end`, `patent` (which, x, y, radius, seconds),
//! `patent_at` (which, x, y), `patent_lock` (which, x, y), `patent_built` (which, x, y, 1 when it hit), `years`
//! (seconds, half-width), `years_lock` (aim), `built` (x, y, aim, 1 when it hit, half-width). Hits: `front`,
//! `erupt`, `crack`, `timber`, `stomp`, `hum`, `octave`, `rumble`, `patent`, `years`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lab, lead, perp, unit};
use crate::ball::Slot;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::AbilityCfg;

/// The fighter.
pub const NAME: &str = "SUB-CONTRABASS SAX";

// ---- the main attacks
/// How fast the bell turns after the enemy when nothing holds it, while a volley winds up, and during a long note.
const AIM_FREE: f64 = 3.0;
const AIM_CREEP: f64 = 1.1;
const AIM_NOTE: f64 = 0.75;
/// 26 HERTZ: a wavefront's half-angle in degrees, speed, reach, how thick it is, its damage and knock; how many
/// leave in a volley and in a long note.
const FRONT_HALF: f64 = 38.0;
const FRONT_SPEED: f64 = 3.3;
const FRONT_REACH: f64 = 5.4;
const FRONT_THICK: f64 = 0.3;
const DMG_FRONT: f64 = 3.4;
const FRONT_KNOCK: f64 = 0.55;
const FRONTS: i64 = 4;
const FRONTS_NOTE: i64 = 8;
/// FAULT LINE: the crack's speed, how fast it steers (degrees a second), how long it runs, glows and stays open
/// (beats), how near it erupts and trips, its damages and knock, and how many stay open.
const CRACK_SPEED: f64 = 8.0;
const CRACK_STEER: f64 = 70.0;
const CRACK_RUN: f64 = 1.0;
const CRACK_GLOW: f64 = 0.4;
const CRACK_OPEN: f64 = 6.0;
const CRACK_HIT: f64 = 0.9;
const CRACK_TRIP: f64 = 0.3;
const DMG_ERUPT: f64 = 9.0;
const DMG_CRACK: f64 = 1.5;
const ERUPT_KNOCK: f64 = 0.9;
const CRACKS: usize = 3;
/// TIMBER: its length and half-width, how near the enemy must be, the beats to its lock, fall, landing and getting
/// up, how fast its aim creeps, its damage and knock; then the same for the low-HP falls.
const TIMBER_LEN: f64 = 2.9;
const TIMBER_HALF: f64 = 0.6;
const TIMBER_NEAR: f64 = 3.3;
/// With a second main attack beside it, the horn falls only on an enemy this near.
const TIMBER_CLOSE: f64 = 2.5;
const TIMBER_BEATS: [f64; 4] = [0.6, 1.0, 1.25, 2.25];
const TIMBER_CREEP: f64 = 1.6;
const DMG_TIMBER: f64 = 13.5;
const TIMBER_KNOCK: f64 = 1.6;
const BIG_LEN: f64 = 3.5;
const BIG_HALF: f64 = 0.72;
const BIG_BEATS: [f64; 4] = [0.5, 0.9, 1.15, 1.75];
const DMG_BIG: f64 = 11.0;
// ---- the styles and add-ons
/// Where it stands from the enemy with each main attack.
const STAND: [f64; 3] = [2.3, 2.3, 1.9];
/// Giant steps: the share of a beat a stride lurches for, its pace, how far past its body a footfall reaches, its
/// damage and knock, and the beats between two stomps that hit.
const LURCH: f64 = 0.45;
const LURCH_PACE: f64 = 2.3;
const STOMP_GAP: f64 = 0.45;
const DMG_STOMP: f64 = 2.4;
const STOMP_KNOCK: f64 = 0.5;
const STOMP_REST: f64 = 2.0;
/// Long breath: the cycle and how much of it is breathing in (beats), and its distances.
const BREATH: (i64, i64) = (8, 3);
const BREATH_OUT: f64 = 3.2;
const BREATH_IN: f64 = 1.7;
/// Back to the ropes: a knock under this does not move it.
const WALL_KNOCK: f64 = 1.5;
/// Biggest ball: its radius as a multiple of the shared one, its weight and its pace.
const BIG_BALL: f64 = 1.3;
const BIG_MASS: f64 = 4.0;
const BIG_PACE: f64 = 0.85;
/// The ropes hum: for how many beats after a note, how near a rope, its damage and knock.
const HUM_BEATS: f64 = 2.0;
const HUM_NEAR: f64 = 0.1;
const DMG_HUM: f64 = 2.2;
const HUM_KNOCK: f64 = 1.0;
// ---- the specials
/// OCTAVE DOWN: its wind-up and length in beats, its cone (degrees, reach), the enemy's pace and the share of its
/// damage it loses, and the hit that delivers it.
const OCTAVE_WIND: f64 = 1.0;
const OCTAVE_BEATS: f64 = 8.0;
const OCTAVE_HALF: f64 = 32.0;
const OCTAVE_REACH: f64 = 4.8;
const OCTAVE_PACE: f64 = 0.6;
const OCTAVE_WEAK: f64 = 0.5;
const DMG_OCTAVE: f64 = 2.4;
/// 13 METRES: its length in beats, the calm radius round the sax, and what the floor does past it every 8th.
const FAR_BEATS: f64 = 6.0;
const FAR_R: f64 = 2.3;
const DMG_RUMBLE: f64 = 1.3;
const FAR_SLOW: f64 = 0.65;
/// WORLD RECORD: its length in beats, how much it grows (and the biggest radius), its weight, and its footfalls.
const RECORD_BEATS: f64 = 8.0;
const RECORD_X: f64 = 1.8;
const RECORD_MAX: f64 = 1.25;
const RECORD_MASS: f64 = 8.0;
const RECORD_GAP: f64 = 0.6;
const DMG_RECORD: f64 = 4.0;
const RECORD_KNOCK: f64 = 0.9;
/// PATENT DRAWING: how many outlines, a beat apart; an outline's radius, how fast it follows, the beats until it
/// is built and how long it is locked before; its damage and stun (beats).
const PATENTS: i64 = 3;
const PATENT_R: f64 = 1.0;
const PATENT_CHASE: f64 = 1.8;
const PATENT_BEATS: f64 = 2.0;
const PATENT_LOCK: f64 = 0.5;
const DMG_PATENT: f64 = 7.0;
const PATENT_STUN: f64 = 0.5;
/// 164 YEARS: its length in beats, how long it is locked before it is built, how fast the outline turns (degrees a
/// second), its half-width, its damage and stun (beats).
const YEARS_BEATS: f64 = 6.0;
const YEARS_LOCK: f64 = 0.5;
const YEARS_TURN: f64 = 52.0;
const YEARS_HALF: f64 = 1.0;
const DMG_YEARS: f64 = 28.0;
const YEARS_STUN: f64 = 1.0;

/// A volley of wavefronts.
#[derive(Clone, Debug)]
struct Volley {
    t_lock: f64,
    n: i64,
    sent: i64,
    gap: f64,
    /// How fast the bell still turns once the fronts leave (0: locked).
    turn: f64,
    locked: bool,
}

/// One wavefront.
#[derive(Clone, Debug)]
struct Front {
    c: V2,
    aim: f64,
    r: f64,
    hit: bool,
}

/// A crack on its run.
#[derive(Clone, Debug)]
struct Run {
    pts: Vec<V2>,
    head: V2,
    dir: f64,
    t0: f64,
    t_end: f64,
}

/// A crack in the floor.
#[derive(Clone, Debug)]
struct Crack {
    id: i64,
    pts: Vec<V2>,
    t_erupt: f64,
    t_end: f64,
    erupted: bool,
    t_trip: f64,
}

/// A fall of the whole horn.
#[derive(Clone, Debug)]
struct Timber {
    t_lock: f64,
    t_land: f64,
    t_up: f64,
    aim: f64,
    len: f64,
    half: f64,
    dmg: f64,
    from: V2,
    to: V2,
    locked: bool,
    landed: bool,
}

/// One outline of the patent drawing.
#[derive(Clone, Debug)]
struct Patent {
    i: i64,
    t_place: f64,
    t_lock: f64,
    t_build: f64,
    c: V2,
    placed: bool,
    locked: bool,
    n: i64,
}

/// What a SUB-CONTRABASS SAX on the workbench remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// Its own radius (the shared one, or the biggest ball's).
    rad: f64,
    /// How many main attacks it has started.
    n_att: i64,
    volley: Option<Volley>,
    fronts: Vec<Front>,
    run: Option<Run>,
    cracks: Vec<Crack>,
    n_crack: i64,
    timber: Option<Timber>,
    /// Falls still to come (the low-HP three).
    falls: i64,
    /// Giant steps: the beat it last stepped in, whether it lurched in it, and when a stomp last hit.
    foot: i64,
    lurched: bool,
    t_stomp: f64,
    /// Long breath: the phase it last announced (1 in, 2 out).
    breath: i64,
    /// Back to the ropes: its rope (axis, side), its knockback boost after the last step, and its last shrug.
    wall: Option<(usize, f64)>,
    boost: f64,
    t_shrug: f64,
    /// The ropes hum until, and when they last hit.
    hum: f64,
    t_hum: f64,
    /// OCTAVE DOWN: when it lands, and whether its aim has locked (half a beat before).
    octave: Option<(f64, bool)>,
    /// 13 METRES: until, and its next 8th.
    far: Option<(f64, f64)>,
    /// WORLD RECORD until.
    record: Option<f64>,
    patents: Vec<Patent>,
    /// 164 YEARS: its lock, when it is built, its aim, and whether it has locked.
    years: Option<(f64, f64, f64, bool)>,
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

/// Whether fighter `k` is a SUB-CONTRABASS SAX on the workbench.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].cfg.name == NAME
}

/// The main attacks switched on, in their order (26 HERTZ alone when none is).
fn attacks(f: &Fight) -> Vec<usize> {
    let on: Vec<usize> = (0..3).filter(|i| lab::has(f, ["ZA1", "ZA2", "ZA3"][*i])).collect();
    if on.is_empty() { vec![0] } else { on }
}

/// The style switched on: 1 giant steps, 2 long breath, 3 back to the ropes, 0 none.
fn style(f: &Fight) -> u8 {
    (1..=3u8)
        .find(|i| lab::has(f, ["ZS1", "ZS2", "ZS3"][usize::from(*i) - 1]))
        .unwrap_or(0)
}

/// The special of a slot: its code's number (1 or 2), its name and its kind.
fn special(f: &Fight, slot: Slot) -> (u8, &'static str, &'static str) {
    match slot {
        Slot::Unlock1 if lab::has(f, "ZU2") => (2, "13 METRES", "far"),
        Slot::Unlock1 => (1, "OCTAVE DOWN", "octave"),
        Slot::Unlock2 if lab::has(f, "ZV2") => (2, "PATENT DRAWING", "patent"),
        Slot::Unlock2 => (1, "WORLD RECORD", "record"),
        Slot::Low if lab::has(f, "ZL2") => (2, "TIMBER!", "timber3"),
        Slot::Low => (1, "164 YEARS", "years"),
    }
}

/// What the `ability` event of fighter `k`'s slot says (its name and kind): the try-out's, for a sax on the
/// workbench.
pub fn title(f: &Fight, k: usize, slot: Slot) -> Option<(String, String)> {
    on(f, k).then(|| {
        let (_, name, kind) = special(f, slot);
        (name.to_string(), kind.to_string())
    })
}

/// A hit of the sax on its enemy. `ZD15` in the fight's `lab` makes every one of them 1.5 times as hard (the
/// workbench's tuning knob).
fn hurt(f: &mut Fight, k: usize, dmg: f64, kind: &str, at: V2) -> bool {
    let amp = f
        .rules
        .lab
        .iter()
        .find_map(|c| c.strip_prefix("ZD").and_then(|n| n.parse::<f64>().ok()))
        .map_or(1.0, |n| n / 10.0);
    f.damage(k, 1 - k, dmg * amp, kind, at, 0)
}

/// The bell's mouth: a ball's radius out along its aim.
fn mouth(f: &Fight, k: usize) -> V2 {
    geom::add(f.balls[k].p, geom::scale(dir(f.balls[k].th), radius(f, k)))
}

/// A point held inside the ropes, `pad` from them.
fn inside(f: &Fight, p: V2, pad: f64) -> V2 {
    let lim = f.rules.a - pad;
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// How far `p` is from the line of points `pts`, and the nearest point on it.
fn off_line(p: V2, pts: &[V2]) -> (f64, V2) {
    let mut best = (f64::INFINITY, p);
    for w in pts.windows(2) {
        let q = geom::seg_pt(p, w[0], w[1]);
        let d = geom::norm(geom::sub(p, q));
        if d < best.0 {
            best = (d, q);
        }
    }
    best
}

/// The first step of a fight: the biggest ball.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.subsax[k].ready {
        return;
    }
    let big = lab::has(f, "ZB1");
    let rad = f.rules.r * if big { BIG_BALL } else { 1.0 };
    let s = &mut f.brain.subsax[k];
    s.ready = true;
    s.rad = rad;
    s.foot = i64::MIN;
    s.t_stomp = f64::NEG_INFINITY;
    s.t_shrug = f64::NEG_INFINITY;
    s.t_hum = f64::NEG_INFINITY;
    if big {
        f.balls[k].rad = Some(rad);
        f.balls[k].mass = Some(BIG_MASS);
        f.ev("fx_size", k as i64, vec![fv(BIG_BALL), fv(0.0)]);
    }
}

/// One of its notes has sounded: the ropes hum (`ZB2`).
fn note(f: &mut Fight, k: usize, s: &mut State) {
    if lab::has(f, "ZB2") {
        let secs = HUM_BEATS * f.rules.beat;
        if f.t + secs > s.hum + 0.2 * f.rules.beat {
            f.ev("fx_hum", k as i64, vec![fv(secs)]);
        }
        s.hum = f.t + secs;
    }
}

/// Whether its body is taken by something that leaves no room for a main attack.
fn busy(s: &State) -> bool {
    s.years.is_some()
        || s.record.is_some()
        || s.timber.is_some()
        || s.volley.is_some()
        || s.run.is_some()
        || s.falls > 0
        || s.octave.is_some()
}

/// The fighter's beat: its main attack starts.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    if busy(&f.brain.subsax[k]) {
        return;
    }
    let atts = attacks(f);
    let n = f.brain.subsax[k].n_att;
    let mut att = atts[(n.rem_euclid(atts.len() as i64)) as usize];
    if atts.len() > 1 && atts.contains(&2) {
        // TIMBER beside another attack: the horn falls on an enemy that is near, and the other reaches a far one
        let near = geom::norm(geom::sub(f.balls[1 - k].p, f.balls[k].p)) < TIMBER_CLOSE;
        let others: Vec<usize> = atts.iter().copied().filter(|a| *a != 2).collect();
        att = if near {
            2
        } else {
            others[(n.rem_euclid(others.len() as i64)) as usize]
        };
    }
    let long = style(f) == 2;
    let due = if long {
        let c = kb.rem_euclid(BREATH.0);
        if att == 0 && atts.len() == 1 {
            c == BREATH.1
        } else {
            c >= BREATH.1 && (c - BREATH.1) % 2 == 0
        }
    } else {
        kb.rem_euclid(4) == 0
    };
    if !due {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let me = f.balls[k].p;
    match att {
        0 => {
            // 26 HERTZ: the bell creeps for a beat, locks, and the fronts leave on the 8ths. A long breath is
            // one long note: the fronts keep coming and the bell keeps turning, slowly.
            let note = long && atts.len() == 1;
            let (wind, n_fronts, rate) = if note {
                (0.5, FRONTS_NOTE, AIM_NOTE)
            } else {
                (1.0, FRONTS, 0.0)
            };
            f.brain.subsax[k].volley = Some(Volley {
                t_lock: t + wind * beat,
                n: n_fronts,
                sent: 0,
                gap: 0.5 * beat,
                turn: rate,
                locked: false,
            });
            let m = mouth(f, k);
            let data = vec![
                fv(m[0]),
                fv(m[1]),
                fv(f.balls[k].th),
                fv(geom::radians(FRONT_HALF)),
                fv(wind * beat),
                iv(n_fronts),
            ];
            f.ev("fx_aim", k as i64, data);
        }
        1 => {
            // FAULT LINE: the crack sets off from the bell at where the enemy will be
            let to = geom::add(f.balls[o].p, lead(f, me, o, 0.3));
            let a = ang(geom::sub(to, me));
            f.balls[k].th = a;
            let head = mouth(f, k);
            f.brain.subsax[k].run = Some(Run {
                pts: vec![head],
                head,
                dir: a,
                t0: t,
                t_end: t + CRACK_RUN * beat,
            });
            f.ev("tell", k as i64, vec![fv(CRACK_RUN * beat)]);
        }
        _ => {
            // TIMBER: only at an enemy it can reach
            if geom::norm(geom::sub(f.balls[o].p, me)) > TIMBER_NEAR {
                return;
            }
            fall(f, k, false);
        }
    }
    f.brain.subsax[k].n_att = n + 1;
}

/// A fall starts: the tower rises, its aim creeping after the enemy.
fn fall(f: &mut Fight, k: usize, big: bool) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let a = ang(geom::sub(f.balls[1 - k].p, me));
    f.balls[k].th = a;
    let (b, len, half, dmg) = if big {
        (BIG_BEATS, BIG_LEN, BIG_HALF, DMG_BIG)
    } else {
        (TIMBER_BEATS, TIMBER_LEN, TIMBER_HALF, DMG_TIMBER)
    };
    f.brain.subsax[k].timber = Some(Timber {
        t_lock: t + b[0] * beat,
        t_land: t + b[2] * beat,
        t_up: t + b[3] * beat,
        aim: a,
        len,
        half,
        dmg,
        from: me,
        to: me,
        locked: false,
        landed: false,
    });
    let data = vec![
        fv(b[0] * beat),
        fv(b[1] * beat),
        fv(b[2] * beat),
        fv(b[3] * beat),
        fv(len),
        fv(half),
        iv(i64::from(big)),
    ];
    f.ev("fx_timber", k as i64, data);
    f.ev("tell", k as i64, vec![fv(b[0] * beat)]);
}

/// The fighter's step: everything it has under way.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let r_o = radius(f, o);
    let mut s = std::mem::take(&mut f.brain.subsax[k]);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let rel = geom::sub(foe, me);
    let to_foe = ang(rel);

    // ---- back to the ropes: a light knock does not move it
    if style(f) == 3 {
        let boost = f.balls[k].boost;
        if boost > s.boost + 1e-9 && boost < WALL_KNOCK {
            f.balls[k].boost = 0.0;
            if boost >= 0.5 && t > s.t_shrug + beat {
                s.t_shrug = t;
                f.ev("shrug", k as i64, vec![fv(me[0]), fv(me[1])]);
            }
        }
        s.boost = f.balls[k].boost;
    }

    // ---- the bell
    let th = f.balls[k].th;
    let mut aim = turn(th, to_foe, AIM_FREE * dt);
    if let Some(v) = &s.volley {
        aim = if v.locked {
            turn(th, to_foe, v.turn * dt)
        } else {
            turn(th, to_foe, AIM_CREEP * dt)
        };
    }
    if let Some((t_hit, locked)) = s.octave {
        // its cone creeps after the enemy, and stands still for the last half beat
        aim = if locked { th } else { turn(th, to_foe, AIM_CREEP * dt) };
        if !locked && t + 1e-9 >= t_hit - 0.5 * beat {
            s.octave = Some((t_hit, true));
            let lane = Shape::Line {
                p0: me,
                u: dir(aim),
                len: OCTAVE_REACH,
                half: 1.1,
            };
            tells::publish(f, k, lane, t_hit);
        }
    }
    if s.run.is_some() {
        aim = th;
    }

    // ---- 26 HERTZ: the volley sends its fronts, and the fronts travel
    if let Some(mut v) = s.volley.take() {
        if !v.locked && t + 1e-9 >= v.t_lock {
            v.locked = true;
            let lane = Shape::Line {
                p0: me,
                u: dir(aim),
                len: FRONT_REACH,
                half: 1.3,
            };
            let last = v.t_lock + (v.n - 1) as f64 * v.gap;
            tells::publish(f, k, lane, if v.turn > 0.0 { v.t_lock + 2.0 * beat } else { last });
        }
        while v.locked && v.sent < v.n && t + 1e-9 >= v.t_lock + v.sent as f64 * v.gap {
            let c = geom::add(me, geom::scale(dir(aim), s.rad));
            s.fronts.push(Front {
                c,
                aim,
                r: 0.15,
                hit: false,
            });
            let data = vec![
                fv(c[0]),
                fv(c[1]),
                fv(aim),
                fv(geom::radians(FRONT_HALF)),
                fv(FRONT_SPEED),
                fv(FRONT_REACH),
                iv(v.sent),
            ];
            f.ev("fx_front", k as i64, data);
            v.sent += 1;
            note(f, k, &mut s);
            if v.turn > 0.0 && v.sent % 4 == 0 && v.sent < v.n {
                // a long note: its lane is announced again as the bell turns
                let lane = Shape::Line {
                    p0: me,
                    u: dir(aim),
                    len: FRONT_REACH,
                    half: 1.3,
                };
                tells::publish(f, k, lane, t + 2.0 * beat);
            }
        }
        if v.sent < v.n {
            s.volley = Some(v);
        }
    }
    let half = geom::radians(FRONT_HALF);
    for fr in &mut s.fronts {
        fr.r += FRONT_SPEED * dt;
        if fr.hit {
            continue;
        }
        let q = geom::sub(f.balls[o].p, fr.c);
        let d = geom::norm(q);
        let wide = half + dmath::asin((0.4 / d.max(0.4)).min(1.0));
        if (d - fr.r).abs() < FRONT_THICK && geom::wrap(ang(q) - fr.aim).abs() < wide && !f.balls[o].held {
            fr.hit = true;
            let at = f.balls[o].p;
            if hurt(f, k, DMG_FRONT, "front", at) {
                f.knock(o, q, FRONT_KNOCK);
            }
        }
    }
    s.fronts.retain(|fr| fr.r < FRONT_REACH);

    // ---- FAULT LINE: the crack runs, glows, erupts and stays open
    if let Some(mut run) = s.run.take() {
        let to = geom::add(f.balls[o].p, lead(f, run.head, o, 0.12));
        let want = ang(geom::sub(to, run.head));
        // it steers only while the enemy is still ahead of it
        if geom::dot(geom::sub(to, run.head), dir(run.dir)) > 0.2 {
            run.dir = turn(run.dir, want, geom::radians(CRACK_STEER) * dt);
        }
        run.head = geom::add(run.head, geom::scale(dir(run.dir), CRACK_SPEED * dt));
        let lim = f.rules.a - 0.12;
        let out = run.head[0].abs() > lim || run.head[1].abs() > lim;
        run.head = inside(f, run.head, 0.12);
        let last = *run.pts.last().expect("a crack has its first point");
        if geom::norm(geom::sub(run.head, last)) > 0.22 || out {
            run.pts.push(run.head);
        }
        if out || t + 1e-9 >= run.t_end {
            if run.pts.len() < 2 {
                run.pts.push(run.head);
            }
            s.n_crack += 1;
            let id = s.n_crack;
            let (glow, open) = (CRACK_GLOW * beat, CRACK_OPEN * beat);
            let mut data = vec![iv(id), fv(t - run.t0), fv(glow), fv(open)];
            for q in &run.pts {
                data.push(fv(q[0]));
                data.push(fv(q[1]));
            }
            f.ev("crack", k as i64, data);
            let (a, b) = (run.pts[0], run.head);
            let lane = Shape::Line {
                p0: a,
                u: unit(geom::sub(b, a)),
                len: geom::norm(geom::sub(b, a)),
                half: 0.45,
            };
            tells::publish(f, k, lane, t + glow);
            if s.cracks.len() >= CRACKS {
                let old = s.cracks.remove(0);
                f.ev("crack_end", k as i64, vec![iv(old.id)]);
            }
            s.cracks.push(Crack {
                id,
                pts: run.pts,
                t_erupt: t + glow,
                t_end: t + glow + open,
                erupted: false,
                t_trip: f64::NEG_INFINITY,
            });
        } else {
            s.run = Some(run);
        }
    }
    let mut sounded = false;
    for c in &mut s.cracks {
        let (d, q) = off_line(f.balls[o].p, &c.pts);
        if !c.erupted && t + 1e-9 >= c.t_erupt {
            c.erupted = true;
            sounded = true;
            let hit = d < CRACK_HIT && !f.balls[o].held;
            f.ev("erupt", k as i64, vec![iv(c.id), iv(i64::from(hit))]);
            if hit {
                let at = f.balls[o].p;
                if hurt(f, k, DMG_ERUPT, "erupt", at) {
                    // thrown off the crack sideways
                    let side = geom::sub(at, q);
                    let away = if geom::norm(side) > 0.05 {
                        side
                    } else {
                        perp(geom::sub(c.pts[c.pts.len() - 1], c.pts[0]))
                    };
                    f.knock(o, away, ERUPT_KNOCK);
                }
                c.t_trip = t;
            }
        } else if c.erupted && d < CRACK_TRIP && t - c.t_trip > 1.0 && !f.balls[o].held {
            c.t_trip = t;
            let at = f.balls[o].p;
            if hurt(f, k, DMG_CRACK, "crack", at) {
                let b = &mut f.balls[o];
                b.slow = b.slow.max(0.6);
                b.slow_mult = 0.5;
            }
        }
    }
    if sounded {
        note(f, k, &mut s);
    }
    s.cracks.retain(|c| t < c.t_end);

    // ---- TIMBER: the tower rises, locks, falls, lies and gets up at its bell
    if let Some(mut tb) = s.timber.take() {
        let mut keep = true;
        if !tb.locked {
            let to = geom::add(foe, lead(f, me, o, 0.2));
            tb.aim = turn(tb.aim, ang(geom::sub(to, me)), TIMBER_CREEP * dt);
            if t + 1e-9 >= tb.t_lock {
                tb.locked = true;
                // it cannot fall through the ropes
                let u = dir(tb.aim);
                let lim = f.rules.a - 0.1;
                let mut len = tb.len;
                for ax in 0..2 {
                    if u[ax].abs() > 1e-6 {
                        let room = (lim * u[ax].signum() - me[ax]) / u[ax];
                        len = len.min(room.max(1.2));
                    }
                }
                tb.len = len;
                tb.from = me;
                tb.to = inside(f, geom::add(me, geom::scale(u, len - 0.3)), s.rad + 0.02);
                let lane = Shape::Line {
                    p0: me,
                    u,
                    len: len + 0.2,
                    half: tb.half,
                };
                tells::publish(f, k, lane, tb.t_land);
                let data = vec![fv(me[0]), fv(me[1]), fv(tb.aim), fv(len), fv(tb.half)];
                f.ev("timber_lock", k as i64, data);
            }
        }
        aim = tb.aim;
        if tb.locked && !tb.landed && t + 1e-9 >= tb.t_land {
            tb.landed = true;
            let u = dir(tb.aim);
            let q = geom::sub(f.balls[o].p, tb.from);
            let (along, side) = (geom::dot(q, u), geom::dot(q, perp(u)));
            let hit = along > 0.2 && along < tb.len + 0.45 && side.abs() < tb.half + 0.35 && !f.balls[o].held;
            let data = vec![
                fv(tb.from[0]),
                fv(tb.from[1]),
                fv(tb.aim),
                fv(tb.len),
                iv(i64::from(hit)),
                fv(tb.t_up - tb.t_land),
            ];
            f.ev("timber", k as i64, data);
            if hit {
                let at = f.balls[o].p;
                if hurt(f, k, tb.dmg, "timber", at) {
                    let away = geom::add(u, geom::scale(perp(u), 0.6 * side.signum()));
                    f.knock(o, away, TIMBER_KNOCK);
                }
            }
            note(f, k, &mut s);
        }
        if tb.landed {
            // it hauls itself along its own length to where the bell fell
            let w = clamp((t - tb.t_land) / (tb.t_up - tb.t_land).max(1e-6), 0.0, 1.0);
            let w = w * w * (3.0 - 2.0 * w);
            f.balls[k].p = geom::add(tb.from, geom::scale(geom::sub(tb.to, tb.from), w));
            if t + 1e-9 >= tb.t_up {
                keep = false;
            }
        }
        if keep {
            s.timber = Some(tb);
        } else if s.falls > 0 {
            s.falls -= 1;
            if s.falls > 0 {
                f.brain.subsax[k] = s;
                fall(f, k, true);
                s = std::mem::take(&mut f.brain.subsax[k]);
                aim = f.balls[k].th;
            }
        }
    }

    // ---- 164 YEARS: the outline turns after the enemy, locks and is built
    if let Some((t_lock, t_build, mut a, mut locked)) = s.years.take() {
        if !locked {
            a = turn(a, to_foe, geom::radians(YEARS_TURN) * dt);
            if t + 1e-9 >= t_lock {
                locked = true;
                let lane = Shape::Line {
                    p0: me,
                    u: dir(a),
                    len: 9.0,
                    half: YEARS_HALF,
                };
                tells::publish(f, k, lane, t_build);
                f.ev("years_lock", k as i64, vec![fv(a)]);
            }
        }
        aim = a;
        if t + 1e-9 >= t_build {
            let u = dir(a);
            let q = geom::sub(f.balls[o].p, me);
            let (along, side) = (geom::dot(q, u), geom::dot(q, perp(u)));
            let hit = along > 0.0 && side.abs() < YEARS_HALF + 0.3 && !f.balls[o].held;
            let data = vec![fv(me[0]), fv(me[1]), fv(a), iv(i64::from(hit)), fv(YEARS_HALF)];
            f.ev("built", k as i64, data);
            if hit {
                let at = f.balls[o].p;
                if hurt(f, k, DMG_YEARS, "years", at) {
                    f.balls[o].stun = f.balls[o].stun.max(YEARS_STUN * beat);
                }
            }
            note(f, k, &mut s);
        } else {
            s.years = Some((t_lock, t_build, a, locked));
        }
    }
    f.balls[k].th = aim.rem_euclid(dmath::TAU);

    // ---- the footfalls of the giant steps and of the world record
    let cyc = (t - f.rules.t_fight) / beat;
    let foot = (cyc - LURCH).floor() as i64;
    if foot != s.foot {
        s.foot = foot;
        let record = s.record.is_some();
        if s.lurched && (record || style(f) == 1) {
            let me = f.balls[k].p;
            let (gap, dmg, knock, rest) = if record {
                (RECORD_GAP, DMG_RECORD, RECORD_KNOCK, 0.9)
            } else {
                (STOMP_GAP, DMG_STOMP, STOMP_KNOCK, STOMP_REST)
            };
            let reach = radius(f, k) + gap;
            f.ev("fx_step", k as i64, vec![fv(me[0]), fv(me[1]), iv(foot & 1), fv(reach)]);
            let q = geom::sub(f.balls[o].p, me);
            if geom::norm(q) < reach + r_o && t > s.t_stomp + rest * beat - 1e-6 && !f.balls[o].held {
                s.t_stomp = t;
                let at = geom::add(me, geom::scale(unit(q), reach));
                if hurt(f, k, dmg, "stomp", at) {
                    f.knock(o, q, knock);
                }
            }
        }
        s.lurched = false;
    }

    // ---- long breath: the picture's air gauge
    if style(f) == 2 {
        let c = cyc.floor() as i64;
        let ph = if c.rem_euclid(BREATH.0) < BREATH.1 { 1 } else { 2 };
        if ph != s.breath && cyc >= 0.0 {
            s.breath = ph;
            let beats = if ph == 1 { BREATH.1 } else { BREATH.0 - BREATH.1 };
            f.ev(
                "fx_air",
                k as i64,
                vec![iv(i64::from(ph == 1)), fv(beats as f64 * beat)],
            );
        }
    }

    // ---- the ropes hum
    if t < s.hum && !f.balls[o].held {
        let lim = f.rules.a - r_o;
        let p = f.balls[o].p;
        let ax = usize::from(p[1].abs() > p[0].abs());
        if p[ax].abs() > lim - HUM_NEAR && t > s.t_hum + 2.0 * beat {
            s.t_hum = t;
            let mut at = p;
            at[ax] = f.rules.a * p[ax].signum();
            if hurt(f, k, DMG_HUM, "hum", at) {
                let mut back = [0.0, 0.0];
                back[ax] = -p[ax].signum();
                f.knock(o, back, HUM_KNOCK);
                f.ev("hum_hit", k as i64, vec![fv(at[0]), fv(at[1])]);
            }
        }
    }

    // ---- OCTAVE DOWN lands on whoever stands in front of the bell
    if let Some((t_hit, _)) = s.octave
        && t + 1e-9 >= t_hit
    {
        s.octave = None;
        let th = f.balls[k].th;
        let q = geom::sub(f.balls[o].p, f.balls[k].p);
        let half = geom::radians(OCTAVE_HALF);
        let hit = geom::norm(q) < OCTAVE_REACH && geom::wrap(ang(q) - th).abs() < half && !f.balls[o].held;
        let secs = OCTAVE_BEATS * beat;
        let landed = hit && {
            let at = f.balls[o].p;
            hurt(f, k, DMG_OCTAVE, "octave", at)
        };
        if landed {
            let b = &mut f.balls[o];
            b.slow = b.slow.max(secs);
            b.slow_mult = OCTAVE_PACE;
            b.detune_t = b.detune_t.max(secs);
            b.detune_w = 1.0;
            b.detune_d = OCTAVE_WEAK;
        }
        let data = vec![iv(i64::from(landed)), fv(secs), fv(th), fv(half), fv(OCTAVE_REACH)];
        f.ev("octave", k as i64, data);
        note(f, k, &mut s);
    }

    // ---- 13 METRES: the floor shakes everywhere but near the sax
    if let Some((t_end, mut next)) = s.far.take() {
        if t + 1e-9 >= next {
            next += 0.5 * beat;
            f.ev("fx_tick", k as i64, vec![]);
            let q = geom::sub(f.balls[o].p, f.balls[k].p);
            if geom::norm(q) > FAR_R && !f.balls[o].held {
                let at = f.balls[o].p;
                if hurt(f, k, DMG_RUMBLE, "rumble", at) {
                    let b = &mut f.balls[o];
                    b.slow = b.slow.max(0.55 * beat);
                    b.slow_mult = FAR_SLOW;
                }
            }
        }
        if t < t_end {
            s.far = Some((t_end, next));
        }
    }

    // ---- WORLD RECORD ends
    if let Some(t_end) = s.record
        && t >= t_end
    {
        s.record = None;
        let big = lab::has(f, "ZB1");
        f.balls[k].rad = big.then_some(s.rad);
        f.balls[k].mass = big.then_some(BIG_MASS);
        f.ev("record_end", k as i64, vec![fv(s.rad / f.rules.r)]);
    }

    // ---- PATENT DRAWING: each outline follows the enemy, locks and is built
    let mut patents = std::mem::take(&mut s.patents);
    for pt in &mut patents {
        if !pt.placed {
            if t + 1e-9 < pt.t_place {
                continue;
            }
            pt.placed = true;
            let to = geom::add(f.balls[o].p, lead(f, f.balls[k].p, o, 0.3));
            pt.c = inside(f, to, 0.3);
            let data = vec![iv(pt.i), fv(pt.c[0]), fv(pt.c[1]), fv(PATENT_R), fv(pt.t_build - t)];
            f.ev("patent", k as i64, data);
        }
        if !pt.locked {
            let to = geom::sub(f.balls[o].p, pt.c);
            let go = (PATENT_CHASE * dt).min(geom::norm(to));
            pt.c = inside(f, geom::add(pt.c, geom::scale(unit(to), go)), 0.3);
            pt.n += 1;
            if pt.n % 4 == 0 {
                f.ev("patent_at", k as i64, vec![iv(pt.i), fv(pt.c[0]), fv(pt.c[1])]);
            }
            if t + 1e-9 >= pt.t_lock {
                pt.locked = true;
                tells::publish(f, k, Shape::Circle { c: pt.c, r: PATENT_R }, pt.t_build);
                f.ev("patent_lock", k as i64, vec![iv(pt.i), fv(pt.c[0]), fv(pt.c[1])]);
            }
        }
        if t + 1e-9 >= pt.t_build {
            let d = geom::norm(geom::sub(f.balls[o].p, pt.c));
            let hit = d < PATENT_R + 0.25 && !f.balls[o].held;
            f.ev(
                "patent_built",
                k as i64,
                vec![iv(pt.i), fv(pt.c[0]), fv(pt.c[1]), iv(i64::from(hit))],
            );
            if hit {
                let at = f.balls[o].p;
                if hurt(f, k, DMG_PATENT, "patent", at) {
                    f.balls[o].stun = f.balls[o].stun.max(PATENT_STUN * beat);
                }
            }
            note(f, k, &mut s);
        }
    }
    patents.retain(|pt| t + 1e-9 < pt.t_build);
    s.patents = patents;

    f.brain.subsax[k] = s;
}

/// A special move of a SUB-CONTRABASS SAX on the workbench. `true`: it took it.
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
    let (which, _, kind) = special(f, slot);
    // a special that takes its whole body cuts the main attack short (fronts already out fly on)
    let cut = |f: &mut Fight| {
        let s = &mut f.brain.subsax[k];
        s.volley = None;
        s.run = None;
        if s.timber.take().is_some() {
            f.ev("fx_timber_end", k as i64, vec![]);
        }
    };
    match (kind, which) {
        ("octave", _) => {
            let s = &mut f.brain.subsax[k];
            s.volley = None;
            s.run = None;
            s.octave = Some((t + OCTAVE_WIND * beat, false));
            f.ev("fx_octave", k as i64, vec![fv(OCTAVE_WIND * beat)]);
            f.ev("tell", k as i64, vec![fv(OCTAVE_WIND * beat)]);
        }
        ("far", _) => {
            let secs = FAR_BEATS * beat;
            f.brain.subsax[k].far = Some((t + secs, t + 0.5 * beat));
            f.ev("far", k as i64, vec![fv(secs), fv(FAR_R)]);
        }
        ("record", _) => {
            cut(f);
            let secs = RECORD_BEATS * beat;
            let rad = (f.brain.subsax[k].rad * RECORD_X).min(RECORD_MAX);
            f.brain.subsax[k].record = Some(t + secs);
            f.balls[k].rad = Some(rad);
            f.balls[k].mass = Some(RECORD_MASS);
            let me = inside(f, f.balls[k].p, rad + 1e-3);
            f.balls[k].p = me;
            f.ev("record", k as i64, vec![fv(secs), fv(rad / f.rules.r)]);
        }
        ("patent", _) => {
            for i in 0..PATENTS {
                let t_place = t + i as f64 * beat;
                let t_build = t_place + PATENT_BEATS * beat;
                f.brain.subsax[k].patents.push(Patent {
                    i,
                    t_place,
                    t_lock: t_build - PATENT_LOCK * beat,
                    t_build,
                    c: [0.0, 0.0],
                    placed: false,
                    locked: false,
                    n: 0,
                });
            }
        }
        ("years", _) => {
            cut(f);
            let secs = YEARS_BEATS * beat;
            let a = f.balls[k].th;
            f.brain.subsax[k].years = Some((t + secs - YEARS_LOCK * beat, t + secs, a, false));
            f.ev("years", k as i64, vec![fv(secs), fv(YEARS_HALF)]);
        }
        _ => {
            // TIMBER! three falls: after the one under way, or now
            let s = &mut f.brain.subsax[k];
            s.volley = None;
            s.run = None;
            s.falls = 3;
            if s.timber.is_none() {
                fall(f, k, true);
            } else {
                f.brain.subsax[k].falls = 4;
            }
        }
    }
    true
}

fn stand(v: &View, pace: f64) -> Want {
    Want {
        dir: v.u,
        pace,
        turn: 720.0,
        accel: 40.0,
        ropes: true,
    }
}

/// The spot on the centre side of the enemy, `d` from it.
fn post(v: &View, d: f64) -> V2 {
    let out = if geom::norm(v.foe) > 0.4 { unit(v.foe) } else { v.u };
    geom::sub(geom::add(v.foe, geom::scale(v.foe_v, 0.1)), geom::scale(out, d))
}

/// One stride of the giant toward `to`: a lurch at the start of each beat, then it stands.
fn stride(f: &mut Fight, k: usize, v: &View, to: V2) -> Want {
    let d = geom::sub(to, v.me);
    let ph = v.cyc - v.cyc.floor();
    if geom::norm(d) > 0.2 && ph < LURCH {
        f.brain.subsax[k].lurched = true;
        Want {
            dir: unit(d),
            pace: LURCH_PACE,
            turn: 1400.0,
            accel: 80.0,
            ropes: true,
        }
    } else {
        Want {
            pace: 0.0,
            accel: 80.0,
            ..stand(v, 0.0)
        }
    }
}

/// What a SUB-CONTRABASS SAX on the workbench wants for this step (`None`: the fighter is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.subsax[k];
    if s.years.is_some() || s.timber.is_some() || s.octave.is_some() || s.run.is_some() {
        return Some(stand(v, 0.0));
    }
    if s.record.is_some() {
        // the record breaker strides straight at the enemy
        return Some(stride(f, k, v, v.foe));
    }
    let blowing = s.volley.as_ref().map(|vl| vl.turn > 0.0);
    let far = s.far.is_some();
    let att = attacks(f);
    let d = STAND[att[(s.n_att.rem_euclid(att.len() as i64)) as usize]];
    let mut w = match style(f) {
        1 => stride(f, k, v, post(v, d)),
        2 => {
            let c = (v.cyc.floor() as i64).rem_euclid(BREATH.0);
            if c < BREATH.1 {
                blocks::back_off(v, BREATH_OUT)
            } else {
                blocks::herd(v, BREATH_IN, 0.9)
            }
        }
        3 => {
            // its rope: the nearest, changed only for one clearly nearer; it slides along it across from the enemy
            let lim = v.lim;
            let near = |ax: usize, sg: f64| lim - sg * v.me[ax];
            let mut best = (0usize, 1.0f64);
            for cand in [(0usize, 1.0f64), (0, -1.0), (1, 1.0), (1, -1.0)] {
                if near(cand.0, cand.1) < near(best.0, best.1) {
                    best = cand;
                }
            }
            let wall = match f.brain.subsax[k].wall {
                Some(w) if near(w.0, w.1) < near(best.0, best.1) + 1.0 => w,
                _ => best,
            };
            f.brain.subsax[k].wall = Some(wall);
            let mut to = [0.0, 0.0];
            to[wall.0] = wall.1 * (lim - 0.08);
            to[1 - wall.0] = clamp(v.foe[1 - wall.0], -lim + 0.3, lim - 0.3);
            let go = geom::sub(to, v.me);
            let far = geom::norm(go);
            if far > 0.12 {
                Want {
                    dir: unit(go),
                    pace: (far * 2.5).min(1.25),
                    turn: 900.0,
                    accel: 30.0,
                    ropes: false,
                }
            } else {
                stand(v, 0.0)
            }
        }
        _ => blocks::herd(v, d, 1.0),
    };
    // it plants its feet to blow (a long note walks on, slowly), and crawls while the floor shakes
    match blowing {
        Some(true) => w.pace *= 0.6,
        Some(false) => w.pace *= 0.3,
        None => {}
    }
    if far {
        w.pace *= 0.5;
    }
    if lab::has(f, "ZB1") {
        w.pace *= BIG_PACE;
    }
    Some(w)
}

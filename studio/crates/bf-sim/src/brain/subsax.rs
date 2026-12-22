//! SUB-CONTRABASS SAX, the lowest saxophone there is: the whole fighter's engine. It was designed as a rework
//! fighter from the start (brainstorm and picks of Dec 9, 2026; the design is
//! `docs/studio/2026-12-09-sub-contrabass-sax-design.md`), so everything it does, and every number of it, is here;
//! its roster entry only names its weapon (kind `hertz`) and its three specials (kinds `far`, `record`, `years`).
//!
//! - **Giant steps** (its footwork, in a rework fight): one stride a beat toward its post on the centre side of the
//!   enemy, and every footfall is a stomp that hurts an enemy beside it.
//! - **26 HERTZ** (its main attack on every fourth beat, at an enemy further than [`TIMBER_CLOSE`]): the bell
//!   creeps after the enemy for a beat, locks, and four wavefronts leave it in a cone, one an 8th.
//! - **TIMBER** (the same beat, at an enemy nearer than that): the whole horn stands up, locks its lane, falls
//!   along it and gets up where its bell landed.
//! - **The ropes hum** for two beats after each of its notes: an enemy on a rope is bitten and thrown off it.
//! - **13 METRES** (first special): the whole floor shakes for six beats and hurts and slows the enemy on every
//!   8th, anywhere but in a calm patch round the sax.
//! - **WORLD RECORD** (second special): for eight beats it is record size and weight, strides straight at the
//!   enemy, and its footfalls are big stomps.
//! - **164 YEARS** (at low health): a lane turns after the enemy for six beats while the years count from 1846,
//!   locks half a beat before the end, and in 2010 the whole horn is built down it at once.
//!
//! Events (all its own; the picture and the sound read them): `fx_aim` (x, y, aim, half-angle, seconds, fronts),
//! `fx_front` (x, y, aim, half-angle, speed, reach, which), `fx_timber` (to lock, to fall, to land, to up, length,
//! half-width, 0), `timber_lock` (x, y, aim, length, half-width), `timber` (x, y, aim, length, 1 when it hit,
//! seconds it lies), `fx_timber_end`, `fx_step` (x, y, foot, reach), `fx_hum` (seconds), `hum_hit` (x, y), `far`
//! (seconds, radius), `fx_tick` (an 8th of 13 METRES), `record` (seconds, scale), `record_end` (scale), `years`
//! (seconds, half-width), `years_lock` (aim), `built` (x, y, aim, 1 when it hit, half-width). Hits: `front`,
//! `timber`, `stomp`, `hum`, `rumble`, `years`.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::View;
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// The fighter.
pub const NAME: &str = "SUB-CONTRABASS SAX";

// ---- the main attacks
/// How fast the bell turns after the enemy when nothing holds it, and while a volley winds up.
const AIM_FREE: f64 = 3.0;
const AIM_CREEP: f64 = 1.1;
/// 26 HERTZ: a wavefront's half-angle in degrees, speed, reach, how thick it is, its damage and knock, and how
/// many leave in a volley.
const FRONT_HALF: f64 = 38.0;
const FRONT_SPEED: f64 = 3.3;
const FRONT_REACH: f64 = 5.4;
const FRONT_THICK: f64 = 0.3;
const DMG_FRONT: f64 = 3.4;
const FRONT_KNOCK: f64 = 0.55;
const FRONTS: i64 = 4;
/// TIMBER: its length and half-width, the beats to its lock, fall, landing and getting up, how fast its aim
/// creeps, its damage and knock.
const TIMBER_LEN: f64 = 2.9;
const TIMBER_HALF: f64 = 0.6;
/// The horn falls on an enemy this near; 26 HERTZ reaches one further off.
pub const TIMBER_CLOSE: f64 = 2.5;
const TIMBER_BEATS: [f64; 4] = [0.6, 1.0, 1.25, 2.25];
const TIMBER_CREEP: f64 = 1.6;
const DMG_TIMBER: f64 = 13.5;
const TIMBER_KNOCK: f64 = 1.6;
// ---- the footwork and the ropes
/// Where it stands from the enemy: before a 26 HERTZ beat and before a TIMBER beat (they alternate).
const STAND: [f64; 2] = [2.3, 1.9];
/// Giant steps: the share of a beat a stride lurches for, its pace, how far past its body a footfall reaches, its
/// damage and knock, and the beats between two stomps that hit.
const LURCH: f64 = 0.45;
const LURCH_PACE: f64 = 2.3;
const STOMP_GAP: f64 = 0.45;
const DMG_STOMP: f64 = 2.4;
const STOMP_KNOCK: f64 = 0.5;
const STOMP_REST: f64 = 2.0;
/// The ropes hum: for how many beats after a note, how near a rope, its damage and knock.
const HUM_BEATS: f64 = 2.0;
const HUM_NEAR: f64 = 0.1;
const DMG_HUM: f64 = 2.2;
const HUM_KNOCK: f64 = 1.0;
// ---- the specials
/// 13 METRES: its length in beats, the calm radius round the sax, and what the floor does past it every 8th.
const FAR_BEATS: f64 = 6.0;
pub const FAR_R: f64 = 2.3;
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
    sent: i64,
    gap: f64,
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

/// A fall of the whole horn.
#[derive(Clone, Debug)]
struct Timber {
    t_lock: f64,
    t_land: f64,
    t_up: f64,
    aim: f64,
    len: f64,
    from: V2,
    to: V2,
    locked: bool,
    landed: bool,
}

/// What a SUB-CONTRABASS SAX remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// Its own radius (the shared one).
    rad: f64,
    /// How many main attacks it has started.
    n_att: i64,
    volley: Option<Volley>,
    fronts: Vec<Front>,
    timber: Option<Timber>,
    /// Giant steps: the beat it last stepped in, whether it lurched in it, and when a stomp last hit.
    foot: i64,
    lurched: bool,
    t_stomp: f64,
    /// The ropes hum until, and when they last hit.
    hum: f64,
    t_hum: f64,
    /// 13 METRES: until, and its next 8th.
    far: Option<(f64, f64)>,
    /// WORLD RECORD until.
    record: Option<f64>,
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

/// Whether fighter `k` is a SUB-CONTRABASS SAX. (In a fight without brains it attacks the same; only its footwork,
/// and so its footfalls, need the rework.)
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// The balance check's one knob: every hit of the sax is its try-out number times this. 0.7 wins 57% of its fights
/// against the other 46 (`ballfight pairs --only "SUB-CONTRABASS SAX" --dmg 0.45 --seeds 3`; 1.0 wins 84%, 0.65 51%,
/// 0.75 61%).
const BALANCE: f64 = 0.7;

/// A hit of the sax on its enemy.
fn hurt(f: &mut Fight, k: usize, dmg: f64, kind: &str, at: V2) -> bool {
    f.damage(k, 1 - k, dmg * BALANCE, kind, at, 0)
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

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.subsax[k].ready {
        return;
    }
    let rad = f.rules.r;
    let s = &mut f.brain.subsax[k];
    s.ready = true;
    s.rad = rad;
    s.foot = i64::MIN;
    s.t_stomp = f64::NEG_INFINITY;
    s.t_hum = f64::NEG_INFINITY;
}

/// One of its notes has sounded: the ropes hum.
fn note(f: &mut Fight, k: usize, s: &mut State) {
    let secs = HUM_BEATS * f.rules.beat;
    if f.t + secs > s.hum + 0.2 * f.rules.beat {
        f.ev("fx_hum", k as i64, vec![fv(secs)]);
    }
    s.hum = f.t + secs;
}

/// Whether its body is taken by something that leaves no room for a main attack.
pub(super) fn busy(s: &State) -> bool {
    s.years.is_some() || s.record.is_some() || s.timber.is_some() || s.volley.is_some()
}

/// The fighter's beat: on every fourth, its main attack starts. The horn falls on an enemy that is near, and
/// 26 HERTZ reaches a far one.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    if busy(&f.brain.subsax[k]) || kb.rem_euclid(4) != 0 {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let o = 1 - k;
    let me = f.balls[k].p;
    let far = geom::norm(geom::sub(f.balls[o].p, me));
    if far < TIMBER_CLOSE {
        fall(f, k);
    } else {
        // 26 HERTZ: the bell creeps for a beat, locks, and the fronts leave on the 8ths
        f.brain.subsax[k].volley = Some(Volley {
            t_lock: t + beat,
            sent: 0,
            gap: 0.5 * beat,
            locked: false,
        });
        let m = mouth(f, k);
        let data = vec![
            fv(m[0]),
            fv(m[1]),
            fv(f.balls[k].th),
            fv(geom::radians(FRONT_HALF)),
            fv(beat),
            iv(FRONTS),
        ];
        f.ev("fx_aim", k as i64, data);
    }
    f.brain.subsax[k].n_att += 1;
}

/// A fall starts: the tower rises, its aim creeping after the enemy.
fn fall(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let a = ang(geom::sub(f.balls[1 - k].p, me));
    f.balls[k].th = a;
    let b = TIMBER_BEATS;
    f.brain.subsax[k].timber = Some(Timber {
        t_lock: t + b[0] * beat,
        t_land: t + b[2] * beat,
        t_up: t + b[3] * beat,
        aim: a,
        len: TIMBER_LEN,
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
        fv(TIMBER_LEN),
        fv(TIMBER_HALF),
        iv(0),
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

    // ---- the bell: free, creeping while a volley winds up, still once its fronts leave
    let th = f.balls[k].th;
    let mut aim = match &s.volley {
        Some(v) if v.locked => th,
        Some(_) => turn(th, to_foe, AIM_CREEP * dt),
        None => turn(th, to_foe, AIM_FREE * dt),
    };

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
            tells::publish(f, k, lane, v.t_lock + (FRONTS - 1) as f64 * v.gap);
        }
        while v.locked && v.sent < FRONTS && t + 1e-9 >= v.t_lock + v.sent as f64 * v.gap {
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
        }
        if v.sent < FRONTS {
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
                    half: TIMBER_HALF,
                };
                tells::publish(f, k, lane, tb.t_land);
                let data = vec![fv(me[0]), fv(me[1]), fv(tb.aim), fv(len), fv(TIMBER_HALF)];
                f.ev("timber_lock", k as i64, data);
            }
        }
        aim = tb.aim;
        if tb.locked && !tb.landed && t + 1e-9 >= tb.t_land {
            tb.landed = true;
            let u = dir(tb.aim);
            let q = geom::sub(f.balls[o].p, tb.from);
            let (along, side) = (geom::dot(q, u), geom::dot(q, perp(u)));
            let hit = along > 0.2 && along < tb.len + 0.45 && side.abs() < TIMBER_HALF + 0.35 && !f.balls[o].held;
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
                if hurt(f, k, DMG_TIMBER, "timber", at) {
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

    // ---- the footfalls of the giant steps, and the big ones of the world record
    let cyc = (t - f.rules.t_fight) / beat;
    let foot = (cyc - LURCH).floor() as i64;
    if foot != s.foot {
        s.foot = foot;
        if s.lurched {
            let me = f.balls[k].p;
            let (gap, dmg, knock, rest) = if s.record.is_some() {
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
        f.balls[k].rad = None;
        f.balls[k].mass = None;
        f.ev("record_end", k as i64, vec![fv(s.rad / f.rules.r)]);
    }

    f.brain.subsax[k] = s;
}

/// A special move of a SUB-CONTRABASS SAX. `true`: it took it. (Another fighter that copies one of them gets
/// nothing: they are this fighter's body.)
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) || !matches!(ab.kind, AbilityKind::Far | AbilityKind::Record | AbilityKind::Years) {
        return false;
    }
    ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    // a special that takes its whole body cuts the main attack short (fronts already out fly on)
    let cut = |f: &mut Fight| {
        let s = &mut f.brain.subsax[k];
        s.volley = None;
        if s.timber.take().is_some() {
            f.ev("fx_timber_end", k as i64, vec![]);
        }
    };
    match ab.kind {
        AbilityKind::Far => {
            let secs = FAR_BEATS * beat;
            f.brain.subsax[k].far = Some((t + secs, t + 0.5 * beat));
            f.ev("far", k as i64, vec![fv(secs), fv(FAR_R)]);
        }
        AbilityKind::Record => {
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
        _ => {
            cut(f);
            let secs = YEARS_BEATS * beat;
            let a = f.balls[k].th;
            f.brain.subsax[k].years = Some((t + secs - YEARS_LOCK * beat, t + secs, a, false));
            f.ev("years", k as i64, vec![fv(secs), fv(YEARS_HALF)]);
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

/// What a SUB-CONTRABASS SAX wants for this step (`None`: the fighter is not one).
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let s = &f.brain.subsax[k];
    if s.years.is_some() || s.timber.is_some() {
        return Some(stand(v, 0.0));
    }
    if s.record.is_some() {
        // the record breaker strides straight at the enemy
        return Some(stride(f, k, v, v.foe));
    }
    let (blowing, far) = (s.volley.is_some(), s.far.is_some());
    let d = STAND[s.n_att.rem_euclid(2) as usize];
    let mut w = stride(f, k, v, post(v, d));
    // it plants its feet to blow, and crawls while the floor shakes
    if blowing {
        w.pace *= 0.3;
    }
    if far {
        w.pace *= 0.5;
    }
    Some(w)
}

#[cfg(test)]
mod tests;

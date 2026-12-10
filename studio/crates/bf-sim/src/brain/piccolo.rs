//! PICCOLO's rework try-outs, round 1: six new standard attacks, each with its own way of moving. A PICCOLO in a form
//! past its merged one, in a fight whose `lab` rule names one of these codes, fights with that idea in place of its
//! bank-shot needles, and its specials are off. Nothing here is the PICCOLO's form 2 yet.
//!
//! Every idea is made from the piccolo itself: the smallest, highest, fastest voice in the band, a note so thin it
//! cuts, breath blown across the lip plate, the flutter of the tongue, the overtones it climbs.
//!
//! - `PA1` the hummingbird: it hovers, then darts in, jabs and springs off, three darts in a row.
//! - `PA2` the bank shot: it stands, lines up a shot off a rope (the path shows), and a piercing note flies it.
//! - `PA3` the razor note: a note so high and thin it is a blade; the beam sweeps a fan across the ring.
//! - `PA4` flutter-tongue: a burst of twelve tiny notes in 32nds while it circles the enemy.
//! - `PA5` the gust: it fills its lungs and blows the enemy across the ring into the ropes.
//! - `PA6` the overtone ladder: four notes a bar up the harmonic series, each smaller and faster than the last.
//!
//! Every move the picture and the sound need is an event; `pc_pose` (30 a second) says where it faces.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, lead, perp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Round 2: the specials on PA2.
#[path = "piccolo2.rs"]
pub mod sp;
/// Round 2, take two: specials of their own, not built from the bank shot.
#[path = "piccolo2b.rs"]
pub mod sp2;

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_JAB: f64 = 4.8;
const DMG_SHOT: f64 = 6.5;
const DMG_SHOT_ROPE: f64 = 2.5;
const DMG_CUT: f64 = 6.0;
const DMG_CUT_ROPE: f64 = 2.5;
const DMG_PELLET: f64 = 0.65;
const DMG_GUST: f64 = 2.0;
const DMG_GUST_ROPE: f64 = 5.0;
const DMG_NOTES: [f64; 4] = [2.0, 2.4, 3.0, 4.4];

/// PA1: how fast a dart flies, how far at most, how many in a row.
pub const DART_SPEED: f64 = 9.0;
const DART_REACH: f64 = 3.4;
const DARTS: u8 = 3;
/// PA2: the shot's speed, its bounces after the first, its radius.
pub const SHOT_SPEED: f64 = 18.0;
const SHOT_R: f64 = 0.08;
/// PA3: the beam's reach, half the fan, its half-width.
pub const RAZOR_LEN: f64 = 4.2;
pub const RAZOR_FAN: f64 = 0.96;
const RAZOR_HALF: f64 = 0.1;
/// PA4: the burst.
const PELLETS: u8 = 12;
pub const PELLET_SPEED: f64 = 10.0;
const PELLET_R: f64 = 0.09;
/// PA5: the gust's cone.
pub const GUST_LEN: f64 = 3.1;
pub const GUST_HALF: f64 = 0.5;
/// PA6: the four notes of the ladder.
pub const NOTE_SPEED: [f64; 4] = [4.5, 7.0, 11.0, 18.0];
pub const NOTE_R: [f64; 4] = [0.3, 0.22, 0.15, 0.09];

#[derive(Clone, Copy, Debug)]
struct Dart {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
    u: V2,
}

/// Something it fired, in the air.
#[derive(Clone, Copy, Debug)]
struct Proj {
    id: i64,
    /// 0 the bank shot, 1 a pellet, 2 a note of the ladder.
    kind: i64,
    /// The harmonic, 1 to 4 (a note), else 0.
    h: i64,
    p: V2,
    v: V2,
    r: f64,
    dmg: f64,
    bounces: i64,
    pierce: bool,
    hit: bool,
    t_end: f64,
}

#[derive(Clone, Copy, Debug)]
struct Aim {
    t0: f64,
    lock: f64,
    fire: f64,
    u: V2,
    bounce: V2,
    tgt: V2,
}

#[derive(Clone, Copy, Debug)]
struct Razor {
    c: V2,
    a0: f64,
    a1: f64,
    t0: f64,
    ts: f64,
    t1: f64,
    hit: bool,
}

#[derive(Clone, Copy, Debug)]
struct Gust {
    c: V2,
    th: f64,
    t0: f64,
    tg: f64,
    t1: f64,
    hit: bool,
}

/// One PICCOLO's try-out state.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    k16: i64,
    t_fx: f64,
    next: f64,
    th: f64,
    next_id: i64,
    projs: Vec<Proj>,
    // PA1
    cock: Option<f64>,
    dart: Option<Dart>,
    chain: u8,
    rest_until: f64,
    // PA2
    aim: Option<Aim>,
    // PA3
    razor: Option<Razor>,
    // PA4
    burst: Option<(f64, u8)>,
    // PA5
    gust: Option<Gust>,
    spot: Option<V2>,
    t_spot: f64,
    // PA6
    rung: i64,
    /// A thrown enemy's rope hit to come: until, first event to look at, damage.
    rope: Option<(f64, usize, f64)>,
    /// Round 2's specials.
    sp: sp::Sp,
}

impl Lab {
    fn id(&mut self) -> i64 {
        self.next_id += 1;
        self.next_id
    }
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

fn dang(a: f64, b: f64) -> f64 {
    let mut d = dmath::fmod(b - a, dmath::TAU);
    if d > dmath::PI {
        d -= dmath::TAU;
    }
    if d < -dmath::PI {
        d += dmath::TAU;
    }
    d
}

fn turn_to(a: f64, to: f64, step: f64) -> f64 {
    a + clamp(dang(a, to), -step, step)
}

/// Which idea this fight's PICCOLO try-outs use, 1 to 6 (0: none).
pub fn which(f: &Fight) -> i64 {
    (1..=6)
        .find(|i| f.rules.lab.iter().any(|c| *c == format!("PA{i}")))
        .unwrap_or(0)
}

/// Whether fighter `k` is a PICCOLO with a try-out on.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) >= 2 && f.balls[k].name == "PICCOLO" && which(f) > 0
}

/// The enemy is thrown along `away`, and the rope it meets next (within 1.2 s) hits it again for `dmg`.
fn throw_to_rope(f: &mut Fight, k: usize, lab: &mut Lab, away: V2, boost: f64, dmg: f64) {
    let o = 1 - k;
    let v_shared = f.rules.v;
    let ball = &mut f.balls[o];
    if ball.held {
        return;
    }
    ball.v = geom::scale(unit(away), v_shared);
    ball.boost = boost;
    lab.rope = Some((f.t + 1.2, f.events.len(), dmg));
}

/// A thrown enemy's rope hit.
fn rope_step(f: &mut Fight, k: usize, lab: &mut Lab) {
    let Some((t_end, ev_i, dmg)) = lab.rope else { return };
    let o = 1 - k;
    let at = f.events[ev_i.min(f.events.len())..]
        .iter()
        .find(|e| e.kind == "rope" && e.who() == Some(o))
        .map(|e| [e.f(5), e.f(6)]);
    if let Some(at) = at {
        f.damage(k, o, dmg, "rope_throw", at, 0);
        f.ev("pc_rope_hit", k as i64, vec![fv(at[0]), fv(at[1])]);
        lab.rope = None;
    } else {
        lab.rope = if f.t > t_end {
            None
        } else {
            Some((t_end, f.events.len(), dmg))
        };
    }
}

/// Distance from `q` to the segment `a`..`b`.
fn seg_dist(q: V2, a: V2, b: V2) -> f64 {
    let ab = geom::sub(b, a);
    let l2 = geom::dot(ab, ab).max(1e-12);
    let s = clamp(geom::dot(geom::sub(q, a), ab) / l2, 0.0, 1.0);
    geom::norm(geom::sub(q, geom::add(a, geom::scale(ab, s))))
}

/// How far from `p` along `u` to the first rope (the line `lim` from the middle).
fn to_wall(p: V2, u: V2, lim: f64) -> f64 {
    let mut s = f64::MAX;
    for i in 0..2 {
        if u[i].abs() > 1e-9 {
            let w = if u[i] > 0.0 { lim } else { -lim };
            s = s.min(((w - p[i]) / u[i]).max(0.0));
        }
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn shoot(f: &mut Fight, k: usize, lab: &mut Lab, kind: i64, h: i64, p: V2, v: V2, r: f64, dmg: f64, bounces: i64) {
    let id = lab.id();
    let pierce = matches!(kind, 0 | 3..=7) || (kind == 2 && h == 4);
    lab.projs.push(Proj {
        id,
        kind,
        h,
        p,
        v,
        r,
        dmg,
        bounces,
        pierce,
        hit: false,
        t_end: f.t + 3.0,
    });
    f.ev(
        "pc_proj",
        k as i64,
        vec![iv(id), iv(kind), iv(h), fv(p[0]), fv(p[1]), fv(v[0]), fv(v[1]), fv(r)],
    );
}

/// The name of a hit by what it fired.
fn hit_name(kind: i64) -> &'static str {
    match kind {
        0 => "shot",
        3 => "trill",
        4 => "stitch",
        5 => "loop",
        6 => "split",
        7 => "glass",
        8 => "shard",
        _ => "note",
    }
}

/// The shots, pellets and notes fly; each hits once and bounces off the ropes while it has bounces. A stitch (kind 4)
/// may hit again after each rope; a splitting note (6) splits in two at each rope; a glass needle (7) shatters into
/// splinters (8) inside the enemy.
fn fly(f: &mut Fight, k: usize, lab: &mut Lab, dt: f64) {
    let o = 1 - k;
    let a = f.rules.a;
    let ro = radius(f, o);
    let mut keep = Vec::new();
    // (kind, gen, where, velocity, radius, damage, bounces)
    let mut spawn: Vec<(i64, i64, V2, V2, f64, f64, i64)> = Vec::new();
    for mut q in std::mem::take(&mut lab.projs) {
        let lim = a - q.r;
        q.p = geom::add(q.p, geom::scale(q.v, dt));
        let foe = f.balls[o].p;
        let mut gone = false;
        if !q.hit && !f.balls[o].held && geom::norm(geom::sub(foe, q.p)) < ro + q.r {
            q.hit = true;
            let u = unit(q.v);
            let landed = f.damage(k, o, q.dmg, hit_name(q.kind), foe, q.h);
            if landed {
                match (q.kind, q.h) {
                    (0, _) => throw_to_rope(f, k, lab, u, 3.2, DMG_SHOT_ROPE),
                    (6, 0) => throw_to_rope(f, k, lab, u, 2.6, DMG_SHOT_ROPE),
                    (1, _) => f.knock(o, u, 1.2),
                    (2, 1) => f.knock(o, u, 3.4),
                    (2, 4) => f.knock(o, u, 2.2),
                    (3, _) => f.knock(o, u, 1.3),
                    (4, _) => f.knock(o, u, 0.5),
                    (5, _) => f.knock(o, u, 0.8),
                    (6, _) => f.knock(o, u, 1.0),
                    (7, _) => f.knock(o, u, 2.0),
                    (8, _) => f.knock(o, u, 0.4),
                    _ => f.knock(o, u, 1.6),
                }
            }
            if landed {
                // PO6: a hit on a glass statue shatters it
                sp2::on_hit(f, k, lab, foe);
            }
            if q.kind == 7 {
                // the glass shatters inside them: splinters out the far side, in a cone
                let th = ang(u);
                let out = geom::add(foe, geom::scale(u, ro + 0.12));
                for i in 0..sp::SPLINTERS {
                    let s = (i as f64 / (sp::SPLINTERS - 1) as f64 - 0.5) * 1.2;
                    let spd = 9.0 + 3.0 * ((i * 7) % 5) as f64 / 4.0;
                    spawn.push((8, 0, out, geom::scale(dirv(th + s), spd), 0.07, sp::DMG_SPLINTER, 1));
                }
                f.ev("pg_shatter", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(u[0]), fv(u[1])]);
            }
            f.ev(
                "pc_hit",
                k as i64,
                vec![iv(q.id), iv(q.kind), iv(q.h), fv(foe[0]), fv(foe[1])],
            );
            if !q.pierce {
                gone = true;
            }
        }
        if !gone && (q.p[0].abs() > lim || q.p[1].abs() > lim) {
            if q.bounces > 0 {
                q.bounces -= 1;
                for i in 0..2 {
                    if q.p[i].abs() > lim {
                        q.p[i] = q.p[i].signum() * (2.0 * lim - q.p[i].abs());
                        q.v[i] = -q.v[i];
                    }
                }
                if q.kind == 4 {
                    q.hit = false;
                }
                if q.kind == 6 {
                    // the note splits: the half that bounces bends one way, a new half the other
                    let th = ang(q.v);
                    let spd = geom::norm(q.v);
                    q.v = geom::scale(dirv(th + sp::SPLIT_ANG), spd);
                    q.dmg *= sp::SPLIT_KEEP;
                    q.h += 1;
                    spawn.push((
                        6,
                        q.h,
                        q.p,
                        geom::scale(dirv(th - sp::SPLIT_ANG), spd),
                        q.r,
                        q.dmg,
                        q.bounces,
                    ));
                }
                f.ev(
                    "pc_bounce",
                    k as i64,
                    vec![iv(q.id), fv(q.p[0]), fv(q.p[1]), fv(q.v[0]), fv(q.v[1]), iv(q.bounces)],
                );
            } else {
                gone = true;
            }
        }
        if !gone && f.t > q.t_end {
            gone = true;
        }
        if gone {
            f.ev("pc_end", k as i64, vec![iv(q.id), fv(q.p[0]), fv(q.p[1])]);
        } else {
            keep.push(q);
        }
    }
    lab.projs = keep;
    for (kind, h, p, v, r, dmg, b) in spawn {
        shoot(f, k, lab, kind, h, p, v, r, dmg, b);
    }
}

/// The bank shot off rope `ax`/`sign` from `me` at an enemy at `foe` moving `fv_`: its length, the aim, the bounce
/// point and where it meets them; `None` if that rope has none.
fn bank_off(me: V2, foe: V2, fv_: V2, lim: f64, ax: usize, sign: f64) -> Option<(f64, V2, V2, V2)> {
    let mut tgt = foe;
    // lead by the flight's time, twice over to settle it
    for _ in 0..2 {
        let mut m = tgt;
        m[ax] = 2.0 * lim * sign - m[ax];
        let secs = geom::norm(geom::sub(m, me)) / SHOT_SPEED;
        tgt = [
            clamp(foe[0] + fv_[0] * secs, -lim, lim),
            clamp(foe[1] + fv_[1] * secs, -lim, lim),
        ];
    }
    let mut m = tgt;
    m[ax] = 2.0 * lim * sign - m[ax];
    let d = geom::sub(m, me);
    let len = geom::norm(d);
    let u = unit(d);
    if u[ax] * sign < 0.2 {
        return None;
    }
    let s = (sign * lim - me[ax]) / u[ax];
    let b = geom::add(me, geom::scale(u, s));
    if b[1 - ax].abs() > lim {
        return None;
    }
    Some((len, u, b, tgt))
}

/// The best bank shot from `me` at an enemy at `foe` moving `fv_`: the aim, the bounce point and where it meets them.
fn bank(me: V2, foe: V2, fv_: V2, lim: f64) -> (V2, V2, V2) {
    let mut best: Option<(f64, V2, V2, V2)> = None;
    for (ax, sign) in [(0, 1.0), (1, 1.0), (0, -1.0), (1, -1.0)] {
        // shorter is surer, and a steep bounce is a fair one
        if let Some(c) = bank_off(me, foe, fv_, lim, ax, sign)
            && best.is_none_or(|b| c.0 < b.0)
        {
            best = Some(c);
        }
    }
    match best {
        Some(b) => (b.1, b.2, b.3),
        None => (unit(geom::sub(foe, me)), me, foe),
    }
}

/// The step. `true`: the needles are off this step (a try-out is on).
#[allow(clippy::too_many_lines)]
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    let w = which(f);
    let o = 1 - k;
    let (t, beat, r, a) = (f.t, f.rules.beat, f.rules.r, f.rules.a);
    let lim = a - r;
    let mut lab = std::mem::take(&mut f.brain.piccolo[k]);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let foe_v = f.balls[o].v;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let stunned = f.balls[k].stun > 0.0;
    let to = geom::sub(foe, me);
    let dist = geom::norm(to);
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let k32 = (t / (beat / 8.0)).floor() as i64;
    let tick = k16 != lab.k16;
    lab.k16 = k16;
    let fx = t >= lab.t_fx;
    if fx {
        lab.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    let facing = ang(to);
    // 0 at rest, 1 cocked, 2 darting, 3 aiming, 4 the razor, 5 the burst, 6 the breath in, 7 the gust, 8 a note
    let mut pose = (0_i64, 0.0_f64);
    rope_step(f, k, &mut lab);
    fly(f, k, &mut lab, dt);
    match w {
        // ---- PA1 the hummingbird
        1 => {
            if let Some(d) = lab.dart {
                let q = clamp((t - d.t0) / (d.t1 - d.t0), 0.0, 1.0);
                let p = geom::add(d.from, geom::scale(geom::sub(d.to, d.from), q));
                let b = &mut f.balls[k];
                b.p = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
                b.v = geom::scale(d.u, DART_SPEED);
                b.boost = 0.0;
                lab.th = ang(d.u);
                pose = (2, q);
                let near = geom::norm(geom::sub(foe, f.balls[k].p)) < r + ro + 0.14;
                if (near || q >= 1.0) && !held {
                    let p = f.balls[k].p;
                    if near {
                        if f.damage(k, o, DMG_JAB, "jab", foe, i64::from(lab.chain)) {
                            f.knock(o, d.u, 1.8);
                        }
                        f.ev(
                            "pc_jab",
                            k as i64,
                            vec![fv(foe[0]), fv(foe[1]), iv(i64::from(lab.chain))],
                        );
                    } else {
                        f.ev("pc_dart_end", k as i64, vec![fv(p[0]), fv(p[1])]);
                    }
                    // it springs off, back and to one side
                    let side = if lab.chain.is_multiple_of(2) { 0.7 } else { -0.7 };
                    let back = geom::add(geom::scale(d.u, -0.75), geom::scale(perp(d.u), side));
                    let b = &mut f.balls[k];
                    b.v = geom::scale(unit(back), f.rules.v * 1.4);
                    b.boost = 2.2;
                    lab.dart = None;
                    lab.chain += 1;
                    if lab.chain >= DARTS {
                        lab.chain = 0;
                        lab.rest_until = t + beat;
                        lab.next = lab.rest_until;
                    } else {
                        lab.next = t + 0.45 * beat;
                    }
                } else if q >= 1.0 {
                    lab.dart = None;
                    lab.next = t + 0.3 * beat;
                }
            } else if let Some(c0) = lab.cock {
                // cocked: still, beak on the enemy, a breath before the dart
                lab.th = turn_to(lab.th, facing, 14.0 * dt);
                pose = (1, clamp((t - c0) / (0.3 * beat), 0.0, 1.0));
                if t - c0 >= 0.3 * beat {
                    lab.cock = None;
                    let secs = (dist / DART_SPEED).min(0.3);
                    let aim = geom::add(foe, geom::scale(foe_v, secs));
                    let u = unit(geom::sub(aim, me));
                    let reach = (geom::norm(geom::sub(aim, me)) - (r + ro) + 0.12).clamp(0.4, DART_REACH);
                    let mut end = geom::add(me, geom::scale(u, reach));
                    end = [clamp(end[0], -lim, lim), clamp(end[1], -lim, lim)];
                    let dur = (geom::norm(geom::sub(end, me)) / DART_SPEED).max(0.04);
                    lab.dart = Some(Dart {
                        from: me,
                        to: end,
                        t0: t,
                        t1: t + dur,
                        u,
                    });
                    f.ev(
                        "pc_dart",
                        k as i64,
                        vec![
                            fv(me[0]),
                            fv(me[1]),
                            fv(end[0]),
                            fv(end[1]),
                            fv(dur),
                            iv(i64::from(lab.chain)),
                        ],
                    );
                }
            } else if t >= lab.next && !stunned && dist < 4.0 && (dist > 1.9 || t - lab.next > beat) && !held {
                lab.cock = Some(t);
                f.ev("pc_cock", k as i64, vec![fv(facing), iv(i64::from(lab.chain))]);
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u: unit(to),
                        len: DART_REACH + r,
                        half: r + 0.1,
                    },
                    t + 0.3 * beat + 0.2,
                );
            } else {
                lab.th = turn_to(lab.th, facing, 10.0 * dt);
            }
        }
        // ---- PA2 the bank shot
        2 => {
            let split = t < lab.sp.split_until;
            if let Some(sp_pose) = sp::step(f, k, dt, &mut lab, fx) {
                pose = sp_pose;
            } else if let Some(mut am) = lab.aim {
                pose = (3, clamp((t - am.t0) / (am.fire - am.t0), 0.0, 1.0));
                if t < am.lock {
                    let (u, b, tgt) = bank(me, foe, foe_v, a - SHOT_R);
                    am.u = u;
                    am.bounce = b;
                    am.tgt = tgt;
                    if fx {
                        f.ev(
                            "pc_aim",
                            k as i64,
                            vec![fv(me[0]), fv(me[1]), fv(b[0]), fv(b[1]), fv(tgt[0]), fv(tgt[1]), iv(0)],
                        );
                    }
                } else if t - dt < am.lock {
                    f.ev(
                        "pc_aim",
                        k as i64,
                        vec![
                            fv(me[0]),
                            fv(me[1]),
                            fv(am.bounce[0]),
                            fv(am.bounce[1]),
                            fv(am.tgt[0]),
                            fv(am.tgt[1]),
                            iv(1),
                        ],
                    );
                }
                lab.th = turn_to(lab.th, ang(am.u), 12.0 * dt);
                if t >= am.fire {
                    let p0 = geom::add(me, geom::scale(am.u, r + 0.1));
                    shoot(
                        f,
                        k,
                        &mut lab,
                        if split { 6 } else { 0 },
                        0,
                        p0,
                        geom::scale(am.u, SHOT_SPEED),
                        SHOT_R,
                        DMG_SHOT,
                        3,
                    );
                    let b = &mut f.balls[k];
                    // the kick of the shot
                    b.v = geom::scale(am.u, -f.rules.v);
                    b.boost = 1.4;
                    lab.aim = None;
                    lab.next = t + beat;
                } else {
                    lab.aim = Some(am);
                }
            } else if t >= lab.next && !stunned && !held {
                let (u, b, tgt) = bank(me, foe, foe_v, a - SHOT_R);
                let am = Aim {
                    t0: t,
                    lock: t + if split { 0.3 } else { 0.6 } * beat,
                    fire: t + if split { 0.55 } else { 1.0 } * beat,
                    u,
                    bounce: b,
                    tgt,
                };
                lab.aim = Some(am);
                f.ev("pc_ready", k as i64, vec![fv(am.lock - t), fv(am.fire - t)]);
                let l1 = geom::norm(geom::sub(tgt, b));
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: b,
                        u: unit(geom::sub(tgt, b)),
                        len: l1 + 0.6,
                        half: 0.4,
                    },
                    am.fire + 0.3,
                );
            } else {
                lab.th = turn_to(lab.th, facing, 8.0 * dt);
            }
        }
        // ---- PA3 the razor note
        3 => {
            if let Some(mut rz) = lab.razor {
                let b = &mut f.balls[k];
                b.v = [0.0; 2];
                b.boost = 0.0;
                if t < rz.ts {
                    lab.th = turn_to(lab.th, rz.a0, 12.0 * dt);
                    pose = (4, -clamp((t - rz.t0) / (rz.ts - rz.t0), 0.0, 1.0));
                } else {
                    let q = clamp((t - rz.ts) / (rz.t1 - rz.ts), 0.0, 1.0);
                    let th = rz.a0 + dang(rz.a0, rz.a1) * q;
                    lab.th = th;
                    pose = (4, q);
                    let u = dirv(th);
                    let reach = to_wall(rz.c, u, a).min(RAZOR_LEN);
                    let tip = geom::add(rz.c, geom::scale(u, reach));
                    if !rz.hit && !held && seg_dist(foe, geom::add(rz.c, geom::scale(u, r)), tip) < ro + RAZOR_HALF {
                        rz.hit = true;
                        // shoved along the cut
                        let s = dang(rz.a0, rz.a1).signum();
                        let push = geom::add(geom::scale(perp(u), s), geom::scale(u, 0.35));
                        if f.damage(k, o, DMG_CUT, "razor", foe, 0) {
                            throw_to_rope(f, k, &mut lab, push, 3.0, DMG_CUT_ROPE);
                        }
                        f.ev("pc_cut", k as i64, vec![fv(foe[0]), fv(foe[1])]);
                    }
                    if t >= rz.t1 {
                        lab.razor = None;
                        lab.next = t + 1.1 * beat;
                        f.ev("pc_razor_end", k as i64, vec![]);
                    }
                }
                if lab.razor.is_some() {
                    lab.razor = Some(rz);
                }
            } else if t >= lab.next && !stunned && !held && dist < RAZOR_LEN - 0.3 {
                // the fan: from one side of the enemy to the other, the way that cuts toward the nearer rope
                let mid = facing;
                let s = if geom::dot(perp(unit(to)), foe) > 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let (a0, a1) = (mid - s * RAZOR_FAN, mid + s * RAZOR_FAN);
                let (ts, t1) = (t + 0.8 * beat, t + 0.8 * beat + 0.7 * beat);
                lab.razor = Some(Razor {
                    c: me,
                    a0,
                    a1,
                    t0: t,
                    ts,
                    t1,
                    hit: false,
                });
                f.ev(
                    "pc_razor",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(a0), fv(a1), fv(ts - t), fv(t1 - t)],
                );
                tells::publish(f, k, Shape::Circle { c: me, r: RAZOR_LEN }, t1 + 0.1);
            } else {
                lab.th = turn_to(lab.th, facing, 8.0 * dt);
            }
        }
        // ---- PA4 flutter-tongue
        4 => {
            lab.th = turn_to(lab.th, facing, 16.0 * dt);
            if let Some((t0, n)) = lab.burst {
                pose = (5, f64::from(n) / f64::from(PELLETS));
                let due = ((t - t0) / (beat / 8.0)).floor() as i64 + 1;
                if i64::from(n) < due.min(i64::from(PELLETS)) && !stunned {
                    let secs = dist / PELLET_SPEED;
                    let aim = geom::add(foe, lead(f, me, o, secs));
                    // the tongue rolls: a little scatter, in turn left and right
                    let wob = 0.09 * dmath::sin(f64::from(n) * 2.3) + 0.03 * if n % 2 == 0 { 1.0 } else { -1.0 };
                    let u = dirv(ang(geom::sub(aim, me)) + wob);
                    let p0 = geom::add(me, geom::scale(u, r + 0.08));
                    shoot(
                        f,
                        k,
                        &mut lab,
                        1,
                        0,
                        p0,
                        geom::scale(u, PELLET_SPEED),
                        PELLET_R,
                        DMG_PELLET,
                        0,
                    );
                    lab.burst = Some((t0, n + 1));
                    if n + 1 >= PELLETS {
                        lab.burst = None;
                        lab.next = t + 1.25 * beat;
                        f.ev("pc_burst_end", k as i64, vec![]);
                    }
                }
            } else if t >= lab.next && !stunned && !held && dist < 5.0 && k32 % 2 == 0 {
                lab.burst = Some((t, 0));
                f.ev("pc_burst", k as i64, vec![iv(i64::from(PELLETS)), fv(beat / 8.0)]);
                tells::publish(
                    f,
                    k,
                    Shape::Line {
                        p0: me,
                        u: unit(to),
                        len: dist + 1.0,
                        half: 0.45,
                    },
                    t + 1.5 * beat,
                );
            }
        }
        // ---- PA5 the gust
        5 => {
            if let Some(mut g) = lab.gust {
                let b = &mut f.balls[k];
                b.v = [0.0; 2];
                b.boost = 0.0;
                if t < g.tg {
                    // the breath in: it turns to keep the enemy in the cone until the last moment
                    g.th = turn_to(g.th, facing, 3.0 * dt);
                    lab.th = g.th;
                    pose = (6, clamp((t - g.t0) / (g.tg - g.t0), 0.0, 1.0));
                    if t + dt >= g.tg {
                        f.ev(
                            "pc_gust",
                            k as i64,
                            vec![fv(me[0]), fv(me[1]), fv(g.th), fv(g.t1 - g.tg)],
                        );
                        g.c = me;
                    }
                } else {
                    pose = (7, clamp((t - g.tg) / (g.t1 - g.tg), 0.0, 1.0));
                    lab.th = g.th;
                    let rel = geom::sub(foe, g.c);
                    let along = geom::dot(rel, dirv(g.th));
                    let off = dang(g.th, ang(rel)).abs();
                    let reach = GUST_LEN * clamp((t - g.tg) / (0.3 * (g.t1 - g.tg)), 0.0, 1.0);
                    let inside =
                        along > 0.0 && along < reach + ro && (off < GUST_HALF || geom::norm(rel) < r + ro + 0.2);
                    if !g.hit && !held && inside {
                        g.hit = true;
                        let u = unit(rel);
                        let push = unit(geom::add(geom::scale(u, 0.5), geom::scale(dirv(g.th), 0.5)));
                        if f.damage(k, o, DMG_GUST, "gust", foe, 0) {
                            throw_to_rope(f, k, &mut lab, push, 4.2, DMG_GUST_ROPE);
                        }
                        f.ev("pc_gust_hit", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(ang(push))]);
                    }
                    if t >= g.t1 {
                        lab.gust = None;
                        lab.spot = None;
                        lab.next = t + 0.75 * beat;
                    }
                }
                if lab.gust.is_some() {
                    lab.gust = Some(g);
                }
            } else {
                // where to blow from: the enemy between it and the rope nearest them
                let near = {
                    let mut best = (f64::MAX, [0.0, 0.0]);
                    for (ax, sign) in [(0, 1.0), (1, 1.0), (0, -1.0), (1, -1.0)] {
                        let d = sign * a - foe[ax];
                        if d.abs() < best.0 {
                            let mut n = [0.0; 2];
                            n[ax] = sign;
                            best = (d.abs(), n);
                        }
                    }
                    best.1
                };
                let spot = geom::sub(foe, geom::scale(near, 1.9));
                let spot = [clamp(spot[0], -lim, lim), clamp(spot[1], -lim, lim)];
                if lab.spot.is_none() {
                    lab.t_spot = t;
                }
                lab.spot = Some(spot);
                lab.th = turn_to(lab.th, facing, 10.0 * dt);
                let there = geom::norm(geom::sub(spot, me)) < 0.6 || t - lab.t_spot > 1.5 * beat;
                if t >= lab.next && there && !stunned && !held && dist < GUST_LEN {
                    let tg = t + 0.9 * beat;
                    lab.gust = Some(Gust {
                        c: me,
                        th: facing,
                        t0: t,
                        tg,
                        t1: tg + 0.4 * beat,
                        hit: false,
                    });
                    f.ev(
                        "pc_inhale",
                        k as i64,
                        vec![fv(me[0]), fv(me[1]), fv(facing), fv(tg - t)],
                    );
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: me,
                            u: unit(to),
                            len: GUST_LEN,
                            half: 0.9,
                        },
                        tg + 0.2,
                    );
                }
            }
        }
        // ---- PA6 the overtone ladder
        6 => {
            lab.th = turn_to(lab.th, facing, 12.0 * dt);
            let rung = k16.div_euclid(4);
            if tick && k16 % 4 == 0 && rung != lab.rung {
                lab.rung = rung;
                // four notes a bar, then a beat's breath: harmonics 1 2 3 4, rest
                let h = rung.rem_euclid(5) + 1;
                if h <= 4 && !stunned && !held && t >= lab.next {
                    let i = (h - 1) as usize;
                    let secs = dist / NOTE_SPEED[i];
                    let aim = geom::add(foe, lead(f, me, o, secs));
                    let u = unit(geom::sub(aim, me));
                    let p0 = geom::add(me, geom::scale(u, r + NOTE_R[i]));
                    shoot(
                        f,
                        k,
                        &mut lab,
                        2,
                        h,
                        p0,
                        geom::scale(u, NOTE_SPEED[i]),
                        NOTE_R[i],
                        DMG_NOTES[i],
                        i64::from(h == 4),
                    );
                    lab.th = ang(u);
                    if h == 1 {
                        tells::publish(
                            f,
                            k,
                            Shape::Line {
                                p0: me,
                                u,
                                len: 2.0 * a,
                                half: 0.5,
                            },
                            t + 4.0 * beat,
                        );
                    }
                }
            }
            pose = (8, (t / beat).rem_euclid(5.0));
        }
        _ => {}
    }
    if fx {
        f.ev("pc_pose", k as i64, vec![fv(lab.th), iv(pose.0), fv(pose.1)]);
    }
    f.brain.piccolo[k] = lab;
    true
}

/// How it moves.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let t = f.t;
    let lab = &f.brain.piccolo[k];
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    Some(match which(f) {
        1 => {
            if lab.dart.is_some() {
                stand
            } else if lab.cock.is_some() {
                Want { accel: 20.0, ..stand }
            } else if t < lab.rest_until {
                // after three darts it flits off and hovers out of reach
                Want {
                    accel: 14.0,
                    ..blocks::circle(v, 3.3, 1.2)
                }
            } else {
                // the hover: in close, side to side, never still
                let ph = dmath::sin(v.cyc * dmath::PI * 2.0);
                let mut w = blocks::circle(v, 2.6, 0.9 + 0.3 * ph);
                w.accel = 16.0;
                w
            }
        }
        2 => {
            if lab.aim.is_some() || lab.sp.holds() {
                stand
            } else if lab.sp.b.closes(t) {
                // the key ring: in close, so the keys brush them
                Want {
                    accel: 16.0,
                    ..blocks::keep(v, 1.55, 1.25)
                }
            } else {
                Want {
                    accel: 10.0,
                    ..blocks::keep(v, 3.6, 0.9)
                }
            }
        }
        3 => {
            if lab.razor.is_some() {
                stand
            } else {
                blocks::keep(v, 2.8, 1.05)
            }
        }
        4 => {
            let mut w = blocks::circle(v, 2.9, 1.0);
            w.accel = 12.0;
            w
        }
        5 => {
            if lab.gust.is_some() {
                stand
            } else if let Some(s) = lab.spot {
                let d = geom::sub(s, v.me);
                Want {
                    dir: unit(d),
                    pace: clamp(geom::norm(d) / 0.6, 0.3, 1.25),
                    turn: 540.0,
                    accel: 14.0,
                    ropes: true,
                }
            } else {
                blocks::keep(v, 2.0, 1.0)
            }
        }
        6 => Want {
            accel: 9.0,
            ..blocks::keep(v, 3.6, 0.95)
        },
        _ => return None,
    })
}

//! PICCOLO's second form, its rework of Dec 10, 2026 (design `docs/studio/2026-12-10-piccolo-rework-design.md`):
//! the bank shot. A PICCOLO fights this way in a rework fight whose `forms` gives it form 2; form 1 (its starter) and
//! every fight without `rework` keep the needles and the roster's abilities untouched. A form is frozen once it is
//! merged: a later rework of the Piccolo is a form 3 beside this file.
//!
//! - **The bank shot** ([`step`]): it stands, lines up a shot off a rope for a beat (the path shows, and locks at
//!   0.6 of the beat), and a piercing note flies it at 18 units a second: it pierces for 65, throws the enemy into
//!   the ropes (25 more if they hit one) and bounces off the ropes three times.
//! - **Its footwork** ([`want`]): it keeps its distance, about 3.6 units off, and stands still to aim.
//! - **TRILL, birdsong**, **OVER THE BAND, the echo canon** and **GLASS SHATTER, the shattered floor**:
//!   [`specials`].
//!
//! The needles are off for this form (the schedule's needle step asks [`step`], and the needle grid asks [`on`]).
//! Events: `pc_pose` (30 a second: where it faces, the pose, its progress), `pc_ready` (seconds to the lock, to the
//! shot), `pc_aim` (from, bounce, target, locked), `pc_proj` (id, kind 0, 0, x, z, velocity, radius), `pc_bounce`
//! (id, x, z, velocity, bounces left), `pc_hit` (id, kind, 0, x, z), `pc_end` (id, x, z), `pc_rope_hit` (x, z).
//! Hits: `shot`, `rope_throw`. The specials' events are listed in [`specials`]. The numbers above are before the
//! re-balance ([`TUNE`]).

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod specials;
#[cfg(test)]
mod tests;

/// The form of the Piccolo this file is.
pub const FORM: i64 = 2;
/// The re-balance after the build: every damage number of this form (the shot's and the specials') times this, to
/// put it inside the ground rules' band (rule 9, GH5: 35% to 65% of its fights against the other fighters at even
/// handicaps). `ballfight pairs --only PICCOLO --dmg 0.45 --seeds 6` at 0.53: it wins 60% of the fights that end in
/// a K.O. (12 seeds 61%), and 51% of them end without one. Untuned (1.0) it won 98%; 0.7 91%, 0.55 69%, 0.54 62%,
/// 0.52 54%, 0.5 37%, 0.47 9%. The Clarinet and the Bass Drum still beat it nearly every time. The try-outs'
/// numbers are the ones before it.
pub(crate) const TUNE: f64 = 0.53;

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_SHOT: f64 = 6.5 * TUNE;
const DMG_SHOT_ROPE: f64 = 2.5 * TUNE;

/// The shot's speed and its radius; it bounces off the ropes three times.
pub const SHOT_SPEED: f64 = 18.0;
const SHOT_R: f64 = 0.08;
const BOUNCES: i64 = 3;

/// A shot in the air.
#[derive(Clone, Copy, Debug)]
struct Proj {
    id: i64,
    p: V2,
    v: V2,
    r: f64,
    dmg: f64,
    bounces: i64,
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

/// What a PICCOLO in its second form remembers, per fighter, with its specials' part.
#[derive(Clone, Debug, Default)]
pub struct State {
    t_fx: f64,
    next: f64,
    /// Where it faces.
    th: f64,
    next_id: i64,
    projs: Vec<Proj>,
    aim: Option<Aim>,
    /// A thrown enemy's rope hit to come: until, first event to look at, damage.
    rope: Option<(f64, usize, f64)>,
    sp: specials::Sp,
}

impl State {
    fn id(&mut self) -> i64 {
        self.next_id += 1;
        self.next_id
    }
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

pub(super) fn dirv(a: f64) -> V2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(super) fn ang(v: V2) -> f64 {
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

pub(super) fn turn_to(a: f64, to: f64, step: f64) -> f64 {
    a + clamp(dang(a, to), -step, step)
}

/// Whether fighter `k` is a PICCOLO in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == "PICCOLO"
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Haste | AbilityKind::OverBand | AbilityKind::Shatter)
}

/// `fire`'s branch for this form: starts the special, and says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let mut st = std::mem::take(&mut f.brain.piccolo[k]);
    specials::fire(f, k, &mut st, &ab.kind);
    f.brain.piccolo[k] = st;
    true
}

/// Whether the form's own special `ab` cannot start now: it is still going, or another has the Piccolo's body.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    takes(f, k, &ab.kind) && f.brain.piccolo[k].sp.taken(&ab.kind)
}

/// The enemy is thrown along `away`, and the rope it meets next (within 1.2 s) hits it again for `dmg`.
fn throw_to_rope(f: &mut Fight, k: usize, st: &mut State, away: V2, boost: f64, dmg: f64) {
    let o = 1 - k;
    let v_shared = f.rules.v;
    let ball = &mut f.balls[o];
    if ball.held {
        return;
    }
    ball.v = geom::scale(unit(away), v_shared);
    ball.boost = boost;
    st.rope = Some((f.t + 1.2, f.events.len(), dmg));
}

/// A thrown enemy's rope hit.
fn rope_step(f: &mut Fight, k: usize, st: &mut State) {
    let Some((t_end, ev_i, dmg)) = st.rope else { return };
    let o = 1 - k;
    let at = f.events[ev_i.min(f.events.len())..]
        .iter()
        .find(|e| e.kind == "rope" && e.who() == Some(o))
        .map(|e| [e.f(5), e.f(6)]);
    if let Some(at) = at {
        f.damage(k, o, dmg, "rope_throw", at, 0);
        f.ev("pc_rope_hit", k as i64, vec![fv(at[0]), fv(at[1])]);
        st.rope = None;
    } else {
        st.rope = if f.t > t_end {
            None
        } else {
            Some((t_end, f.events.len(), dmg))
        };
    }
}

/// Distance from `q` to the segment `a`..`b`.
pub(super) fn seg_dist(q: V2, a: V2, b: V2) -> f64 {
    let ab = geom::sub(b, a);
    let l2 = geom::dot(ab, ab).max(1e-12);
    let s = clamp(geom::dot(geom::sub(q, a), ab) / l2, 0.0, 1.0);
    geom::norm(geom::sub(q, geom::add(a, geom::scale(ab, s))))
}

/// A shot flies: it pierces the enemy once, throws them into the ropes, and bounces off the ropes while it has
/// bounces.
fn shoot(f: &mut Fight, k: usize, st: &mut State, p: V2, v: V2) {
    let id = st.id();
    st.projs.push(Proj {
        id,
        p,
        v,
        r: SHOT_R,
        dmg: DMG_SHOT,
        bounces: BOUNCES,
        hit: false,
        t_end: f.t + 3.0,
    });
    f.ev(
        "pc_proj",
        k as i64,
        vec![iv(id), iv(0), iv(0), fv(p[0]), fv(p[1]), fv(v[0]), fv(v[1]), fv(SHOT_R)],
    );
}

/// The shots fly.
fn fly(f: &mut Fight, k: usize, st: &mut State, dt: f64) {
    let o = 1 - k;
    let a = f.rules.a;
    let ro = radius(f, o);
    let mut keep = Vec::new();
    for mut q in std::mem::take(&mut st.projs) {
        let lim = a - q.r;
        q.p = geom::add(q.p, geom::scale(q.v, dt));
        let foe = f.balls[o].p;
        let mut gone = false;
        if !q.hit && !f.balls[o].held && geom::norm(geom::sub(foe, q.p)) < ro + q.r {
            q.hit = true;
            let u = unit(q.v);
            if f.damage(k, o, q.dmg, "shot", foe, 0) {
                throw_to_rope(f, k, st, u, 3.2, DMG_SHOT_ROPE);
            }
            f.ev("pc_hit", k as i64, vec![iv(q.id), iv(0), iv(0), fv(foe[0]), fv(foe[1])]);
        }
        if q.p[0].abs() > lim || q.p[1].abs() > lim {
            if q.bounces > 0 {
                q.bounces -= 1;
                for i in 0..2 {
                    if q.p[i].abs() > lim {
                        q.p[i] = q.p[i].signum() * (2.0 * lim - q.p[i].abs());
                        q.v[i] = -q.v[i];
                    }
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
    st.projs = keep;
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

/// The step. `true`: the needles are off this step (this form is on).
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    let o = 1 - k;
    let (t, beat, r, a) = (f.t, f.rules.beat, f.rules.r, f.rules.a);
    let mut st = std::mem::take(&mut f.brain.piccolo[k]);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let foe_v = f.balls[o].v;
    let held = f.balls[o].held;
    let stunned = f.balls[k].stun > 0.0;
    let facing = ang(geom::sub(foe, me));
    let fx = t >= st.t_fx;
    if fx {
        st.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    // 0 at rest, 3 aiming; the specials' poses are theirs (`specials::step`)
    let mut pose = (0_i64, 0.0_f64);
    rope_step(f, k, &mut st);
    fly(f, k, &mut st, dt);
    if let Some(sp_pose) = specials::step(f, k, dt, &mut st) {
        pose = sp_pose;
    } else if let Some(mut am) = st.aim {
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
        st.th = turn_to(st.th, ang(am.u), 12.0 * dt);
        if t >= am.fire {
            let p0 = geom::add(me, geom::scale(am.u, r + 0.1));
            shoot(f, k, &mut st, p0, geom::scale(am.u, SHOT_SPEED));
            let b = &mut f.balls[k];
            // the kick of the shot
            b.v = geom::scale(am.u, -f.rules.v);
            b.boost = 1.4;
            st.aim = None;
            st.next = t + beat;
        } else {
            st.aim = Some(am);
        }
    } else if t >= st.next && !stunned && !held {
        let (u, b, tgt) = bank(me, foe, foe_v, a - SHOT_R);
        let am = Aim {
            t0: t,
            lock: t + 0.6 * beat,
            fire: t + beat,
            u,
            bounce: b,
            tgt,
        };
        st.aim = Some(am);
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
        st.th = turn_to(st.th, facing, 8.0 * dt);
    }
    if fx {
        f.ev("pc_pose", k as i64, vec![fv(st.th), iv(pose.0), fv(pose.1)]);
    }
    f.brain.piccolo[k] = st;
    true
}

/// How it moves: it stands still to aim and for a special that has the body, and keeps about 3.6 units off between.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let st = &f.brain.piccolo[k];
    Some(if st.aim.is_some() || st.sp.holds() {
        Want {
            dir: v.u,
            pace: 0.0,
            turn: 720.0,
            accel: 30.0,
            ropes: true,
        }
    } else {
        Want {
            accel: 10.0,
            ..blocks::keep(v, 3.6, 0.9)
        }
    })
}

//! VIOLIN's second form, its rework of Dec 9, 2026 (design `docs/studio/2026-12-09-violin-rework-design.md`): the
//! ring is the violin. A VIOLIN fights this way in a rework fight whose `forms` gives it form 2; form 1 (its starter)
//! and every fight without `rework` keep the spinning bow and the roster's abilities untouched. A form is frozen once
//! it is merged: a later rework of the Violin is a form 3 beside this file.
//!
//! - **The ring is the violin** ([`step`]): the ring's ropes are its strings. It bows a stretch of rope for a beat
//!   and a quarter; the bowed rope bites anyone leaning on it, and at the end of the stroke the note peels off the
//!   rope as a wave that crosses the whole ring and throws whoever it meets into the opposite rope. The wave covers
//!   only the stretch that was bowed, and its lane is shown while the stroke is drawn.
//! - **Its footwork** ([`want`]): it lives on the ropes. Between strokes it runs round the edge to the rope behind
//!   it, opposite the enemy, so the wave always crosses toward them, then plants its bow and draws.
//! - **PIZZICATO, the slingshot**, **TREMOLO, the tremolo storm** and **SCREECH, all four strings**: [`specials`].
//!
//! The spinning bow is off for this form (the schedule's blade step asks [`step`] first). Events: `vl_pose` (30 a
//! second: the bow's angle, the pose, its progress), `vl_seek` (rope axis, side, where along), `vl_stroke` (axis,
//! side, from, to, seconds), `vl_wave` (axis, side, lo, hi, speed, style: 0 the bowed note, 1 a tremolo ripple, 2
//! one of SCREECH's four), `vl_wave_hit` (x, z, style). Hits: `string`, `wave`; the throw's rope counts as the
//! flick's (`flick_rope`). The specials' events are listed in [`specials`].

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::tells::{self, Shape};
use super::{Want, clamp, unit};
use crate::abilities::flick;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod specials;
#[cfg(test)]
mod tests;

/// The form of the Violin this file is.
pub const FORM: i64 = 2;

/// The re-balance after the build: every damage number of this form (the bow's and the specials') times this, to
/// put it inside the ground rules' band (rule 9, GH5: 35% to 65% of its fights against the other fighters at even
/// handicaps). `ballfight pairs --only VIOLIN --dmg 0.45 --seeds 6` at 0.75: it wins 62% of the fights that end in a
/// K.O. (12 seeds 62%, 2 seeds 58%), and 63% of them end without one (it lives on the ropes, out of most reach).
/// Untuned (1.0) it won 93%; 0.85 86%, 0.8 77%, 0.74 59%, 0.72 48%, 0.7 25%, 0.6 4%. SCREECH comes in about two
/// fights in five. The try-outs' numbers are the ones before it.
pub(crate) const TUNE: f64 = 0.75;

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_STRING: f64 = 1.4 * TUNE;
const DMG_WAVE: f64 = 7.0 * TUNE;
const DMG_WAVE_ROPE: f64 = 3.0 * TUNE;

/// How fast the wave crosses, how long a stroke is (units), how far off the rope the string bites.
pub const WAVE_SPEED: f64 = 5.0;
pub const STROKE_LEN: f64 = 3.0;
const STRING_BITE: f64 = 0.3;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Stroke {
    ax: usize,
    side: f64,
    s0: f64,
    s1: f64,
    t0: f64,
    t1: f64,
    going: bool,
}

/// A wave crossing the ring from rope `ax`/`side`. `style`: 0 the bowed note, 1 a tremolo ripple, 2 one of the four
/// that close on the middle.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wave {
    ax: usize,
    side: f64,
    lo: f64,
    hi: f64,
    t0: f64,
    hit: bool,
    speed: f64,
    dmg: f64,
    style: i64,
}

/// What a VIOLIN in its second form remembers, per fighter (its specials' part is in [`specials::Sp`]).
#[derive(Clone, Debug, Default)]
pub struct State {
    k16: i64,
    t_fx: f64,
    pub(super) next: f64,
    /// Where the bow points.
    pub(super) th: f64,
    pub(super) stroke: Option<Stroke>,
    pub(super) goal: Option<(usize, f64, f64)>,
    t_goal: f64,
    waves: Vec<Wave>,
}

pub(super) fn fv(x: f64) -> Value {
    Value::Float(x)
}

pub(super) fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a VIOLIN in this form.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == "VIOLIN"
}

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    on(f, k) && matches!(kind, AbilityKind::Arc | AbilityKind::Haste | AbilityKind::Wave)
}

/// `fire`'s branch for this form: starts the special, and says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    takes(f, k, &ab.kind) && specials::fire(f, k, ab)
}

/// Whether the form's own special `ab` cannot start now: another has the Violin's body.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    takes(f, k, &ab.kind) && f.brain.violin_sp[k].going()
}

/// A wave leaves rope `ax`/`side` over `lo..hi` (event `vl_wave`: ax, side, lo, hi, speed, style).
#[allow(clippy::too_many_arguments)]
pub(super) fn launch(
    f: &mut Fight,
    k: usize,
    st: &mut State,
    ax: usize,
    side: f64,
    lo: f64,
    hi: f64,
    speed: f64,
    dmg: f64,
    style: i64,
) {
    st.waves.push(Wave {
        ax,
        side,
        lo,
        hi,
        t0: f.t,
        hit: false,
        speed,
        dmg,
        style,
    });
    f.ev(
        "vl_wave",
        k as i64,
        vec![iv(ax as i64), fv(side), fv(lo), fv(hi), fv(speed), iv(style)],
    );
}

/// The enemy is thrown along `away`, and the rope it meets counts.
pub(super) fn throw_to_rope(f: &mut Fight, k: usize, away: V2, boost: f64, dmg: f64) {
    let o = 1 - k;
    let v_shared = f.rules.v;
    let ball = &mut f.balls[o];
    if ball.held {
        return;
    }
    ball.v = geom::scale(unit(away), v_shared);
    ball.boost = boost;
    f.flick.rope[k] = Some(flick::Rope {
        t_end: f.t + 1.2,
        ev_i: f.events.len(),
        dmg,
    });
}

/// The step. `true`: the spinning bow is off this step (this form is on).
#[allow(clippy::too_many_lines)]
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    let o = 1 - k;
    let (t, beat, r, a) = (f.t, f.rules.beat, f.rules.r, f.rules.a);
    let lim = a - r;
    let mut lab = std::mem::take(&mut f.brain.violin[k]);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let stunned = f.balls[k].stun > 0.0;
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != lab.k16;
    lab.k16 = k16;
    let fx = t >= lab.t_fx;
    if fx {
        lab.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    // 0 at its side, 1 on a rope (a special's own poses are 7 the slingshot and 9 the tremolo)
    let mut pose = (0_i64, 0.0_f64);

    let special = specials::step(f, k, dt, &mut lab);
    if let Some(sp) = special {
        pose = sp;
    } else if let Some(mut s) = lab.stroke {
        if !s.going {
            s.going = true;
        }
        let q = clamp((t - s.t0) / (s.t1 - s.t0), 0.0, 1.0);
        let along = s.s0 + (s.s1 - s.s0) * q;
        let mut p = [0.0; 2];
        p[s.ax] = s.side * lim;
        p[1 - s.ax] = along;
        let b = &mut f.balls[k];
        let mut v = [0.0; 2];
        v[1 - s.ax] = (s.s1 - s.s0).signum() * f.rules.v;
        b.p = p;
        b.v = v;
        b.boost = 0.0;
        lab.th = if s.s1 > s.s0 { 0.0 } else { dmath::PI } + if s.ax == 0 { dmath::PI / 2.0 } else { 0.0 };
        pose = (1, q);
        // the string bites whoever leans on it where it is bowed
        if tick && k16 % 2 == 0 && !held {
            let (lo, hi) = (s.s0.min(along), s.s0.max(along));
            let off = (foe[s.ax] - s.side * a).abs();
            let sd = foe[1 - s.ax];
            if off < ro + STRING_BITE && sd > lo - ro && sd < hi + ro {
                f.damage(k, o, DMG_STRING, "string", foe, 0);
            }
        }
        if t >= s.t1 {
            let (lo, hi) = (s.s0.min(s.s1), s.s0.max(s.s1));
            launch(f, k, &mut lab, s.ax, s.side, lo, hi, WAVE_SPEED, DMG_WAVE, 0);
            lab.stroke = None;
            lab.next = t + 0.75 * beat;
        } else {
            lab.stroke = Some(s);
        }
    } else if t >= lab.next && !stunned {
        // which rope: the one behind it on the axis it is nearest, so the note crosses toward the enemy
        if lab.goal.is_none() {
            let mut best = (f64::MAX, 0, 1.0);
            for ax in 0..2 {
                let side = if foe[ax] >= me[ax] { -1.0 } else { 1.0 };
                let travel = (side * lim - me[ax]).abs();
                let gap = (foe[ax] - side * lim).abs();
                if gap < 2.2 {
                    continue;
                }
                if travel < best.0 {
                    best = (travel, ax, side);
                }
            }
            if best.0 == f64::MAX {
                let ax = if foe[0].abs() < foe[1].abs() { 0 } else { 1 };
                best = (
                    0.0,
                    ax,
                    -foe[ax].signum().max(-1.0) - if foe[ax] == 0.0 { 1.0 } else { 0.0 },
                );
                if best.2 == 0.0 {
                    best.2 = 1.0;
                }
            }
            let (_, ax, side) = best;
            let dir = if foe[1 - ax] >= me[1 - ax] { 1.0 } else { -1.0 };
            let s0 = clamp(foe[1 - ax] - dir * STROKE_LEN * 0.5, -lim, lim);
            lab.goal = Some((ax, side, s0));
            lab.t_goal = t;
            f.ev("vl_seek", k as i64, vec![iv(ax as i64), fv(side), fv(s0)]);
        }
        let (ax, side, s0) = lab.goal.unwrap_or((0, 1.0, 0.0));
        let mut g = [0.0; 2];
        g[ax] = side * lim;
        g[1 - ax] = s0;
        let there = geom::norm(geom::sub(g, me)) < 0.3;
        if there || t - lab.t_goal > 2.0 * beat {
            // the bow goes on the string where it is, and draws a full stroke toward the enemy's side
            let start = clamp(me[1 - ax], -lim, lim);
            let dir = if foe[1 - ax] >= start { 1.0 } else { -1.0 };
            let mut s1 = start + dir * STROKE_LEN;
            if s1.abs() > lim {
                s1 = dir * lim;
            }
            if (s1 - start).abs() < 1.2 {
                s1 = start - dir * STROKE_LEN.min(start.abs() + lim);
            }
            let dur = 1.25 * beat;
            lab.stroke = Some(Stroke {
                ax,
                side,
                s0: start,
                s1,
                t0: t,
                t1: t + dur,
                going: false,
            });
            lab.goal = None;
            f.ev(
                "vl_stroke",
                k as i64,
                vec![iv(ax as i64), fv(side), fv(start), fv(s1), fv(dur)],
            );
            let mut p0 = [0.0; 2];
            p0[ax] = side * a;
            p0[1 - ax] = 0.5 * (start + s1);
            let mut u = [0.0; 2];
            u[ax] = -side;
            tells::publish(
                f,
                k,
                Shape::Line {
                    p0,
                    u,
                    len: 2.0 * a,
                    half: 0.5 * (s1 - start).abs() + 0.3,
                },
                t + dur + 0.4,
            );
        }
    }
    // the waves cross the ring
    let mut keep = Vec::new();
    for mut wv in std::mem::take(&mut lab.waves) {
        let d = (t - wv.t0) * wv.speed;
        // the four that close on the middle meet there and are spent
        let end = if wv.style == 2 { a + 0.05 } else { 2.0 * a + 0.3 };
        if d > end {
            continue;
        }
        let front = wv.side * a - wv.side * d;
        if !wv.hit && !held {
            let sd = foe[1 - wv.ax];
            if (foe[wv.ax] - front).abs() < ro && sd > wv.lo - ro && sd < wv.hi + ro {
                wv.hit = true;
                let mut away = [0.0; 2];
                away[wv.ax] = -wv.side;
                if f.damage(k, o, wv.dmg, "wave", foe, 0) {
                    match wv.style {
                        0 => throw_to_rope(f, k, away, 2.8, DMG_WAVE_ROPE),
                        1 => f.knock(o, away, 0.9),
                        _ => f.knock(o, away, 2.2),
                    }
                }
                f.ev("vl_wave_hit", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(wv.style)]);
            }
        }
        keep.push(wv);
    }
    lab.waves = keep;
    if fx {
        f.ev("vl_pose", k as i64, vec![fv(lab.th), iv(pose.0), fv(pose.1)]);
    }
    f.brain.violin[k] = lab;
    true
}

/// How it moves: a special's footwork when one has the body, else the bow's.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    if let Some(w) = specials::want(f, k, v) {
        return Some(w);
    }
    let lab = &f.brain.violin[k];
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    Some(if lab.stroke.is_some() {
        stand
    } else if let Some((ax, side, s0)) = lab.goal {
        let lim = f.rules.a - f.rules.r;
        let mut g = [0.0; 2];
        g[ax] = side * lim;
        g[1 - ax] = s0;
        let d = geom::sub(g, v.me);
        Want {
            dir: unit(d),
            pace: clamp(geom::norm(d) / 0.5, 0.3, 1.25),
            turn: 540.0,
            accel: 14.0,
            ropes: false,
        }
    } else {
        blocks::keep(v, 2.6, 0.7)
    })
}

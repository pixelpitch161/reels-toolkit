//! ALTO SAX's second form, its rework of Dec 10 to 11, 2026 (design `docs/studio/2026-12-11-alto-sax-rework-design.md`):
//! AFTERGLOW. An ALTO SAX fights this way in a rework fight whose `forms` gives it form 2; form 1 (its starter) and
//! every fight without `rework` keep the spotlight solo and the roster's abilities untouched. A form is frozen once it
//! is merged: a later rework of the Alto is a form 3 beside this file.
//!
//! - **Afterglow** ([`step`], the owner's AL10N, second take): a spotlight runs a straight lane across the whole ring
//!   every other beat, and where it has been the floor stays lit: a neon stripe in the Alto's own colour. Four sweeps
//!   lay the four sides of a box round the enemy (a rope can be a side), then the box seals with a flare. Touching a
//!   stripe burns and throws them back off it, so the stripes are a fence.
//! - **Its footwork** ([`want`]): it hides behind its afterglow, on the far side of a stripe from them (a lit one or
//!   the next to light), going round them by a corner rather than past them.
//! - **CONSTELLATION** ([`sp`], level 2, form 1's OCTAVE KEY), **SATELLITE** ([`sat`], level 3, form 1's ALTISSIMO)
//!   and **LAST DANCE** ([`cols`], below a quarter of its health, form 1's ENCORE): the roster keeps form 1's names,
//!   and `bf_core::roster::shown_move` shows these from form 2 on.
//!
//! The spotlight solo is off for this form (the schedule's spotlight step asks [`step`], and the spotlight grid asks
//! [`on`]). Events: `al_pose` (30 a second: facing, mode), `al_box` (a box starts), `al_sweep` (a light runs a lane),
//! `al_burn` (the light caught them), `al_sizzle` (they touched a stripe), `al_seal` (the box flares); the specials'
//! events are listed in their files. The damage numbers below are before the re-balance ([`TUNE`]).

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::{self, View};
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

pub mod cols;
pub mod sat;
pub mod sp;
#[cfg(test)]
mod tests;

/// The form of the Alto this file is.
pub const FORM: i64 = 2;
/// The re-balance after the build: every damage number of this form (the standard attack's and the specials')
/// times this, to put it inside the ground rules' band (rule 9, GH5: 35% to 65% of its fights against the other
/// fighters at even handicaps). `ballfight pairs --only "ALTO SAX" --dmg 0.45 --seeds 6` at 0.56: it wins 63% of
/// the fights that end in a K.O. (12 seeds 62%), and 71% of them end without one. Untuned (1.0) it won 96%; 0.65
/// 86%, 0.6 77%, 0.58 73%, 0.55 58%, 0.45 4%. The Clarinet, the Soprillo, the Trombone, the Violin, the Bari Sax
/// and the Bass Drum beat it nearly every time. The try-outs' numbers are the ones before it.
pub(crate) const TUNE: f64 = 0.56;

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_SWEEP: f64 = 4.5 * TUNE;
const DMG_STRIPE: f64 = 1.0 * TUNE;
const DMG_SEAL: f64 = 16.0 * TUNE;

/// Half the box's side.
pub const BOX_H: f64 = 1.5;
/// Half a stripe's width.
pub const STRIPE_HW: f64 = 0.22;
/// The sweeping light's radius.
pub const LIGHT_R: f64 = 0.7;
/// How far behind a stripe it stands, and how far to the side of them along it.
const HIDE: f64 = 1.2;
const HIDE_SIDE: f64 = 1.3;
/// In beats: from one sweep to the next, a sweep's run, from the last run's end to the seal, the box's fade after
/// the seal, the rest before the next box.
const GAP: f64 = 2.0;
const RUN: f64 = 1.25;
const TO_SEAL: f64 = 0.75;
const FADE: f64 = 1.0;
const REST: f64 = 1.5;
/// A lane this near the line the enemy's centre can reach is a rope side instead.
const ROPE_IS_SIDE: f64 = 0.4;

#[derive(Clone, Copy, Debug)]
struct Stripe {
    a: V2,
    b: V2,
    t0: f64,
    t1: f64,
    ax: usize,
    lane: f64,
}

impl Stripe {
    /// Where its light is at `t` (the end of the lit part).
    fn head(&self, t: f64) -> V2 {
        let q = clamp((t - self.t0) / (self.t1 - self.t0), 0.0, 1.0);
        geom::add(self.a, geom::scale(geom::sub(self.b, self.a), q))
    }
}

#[derive(Clone, Debug, Default)]
struct Cycle {
    c: V2,
    t0: f64,
    /// The open sides in the order they are swept: (axis, sign).
    order: Vec<(usize, f64)>,
    stripes: Vec<Stripe>,
    hit: bool,
    seal_t: f64,
    end_t: f64,
    sealed: bool,
}

impl Cycle {
    fn lane(&self, side: (usize, f64)) -> f64 {
        self.c[side.0] + side.1 * BOX_H
    }
}

/// What an ALTO SAX in its second form remembers, per fighter, with its specials' parts.
#[derive(Clone, Debug, Default)]
pub struct State {
    k16: i64,
    t_fx: f64,
    th: f64,
    next: f64,
    started: bool,
    cyc: Option<Cycle>,
    /// CONSTELLATION.
    sky: sp::Sky,
    /// SATELLITE.
    sat: sat::Sat,
    /// LAST DANCE.
    cols: cols::Cols,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// The look `al_box` carries for the picture: 1, the neon tubes (the owner's pick; 0, 2 and 3 were the try-outs'
/// other looks).
const LOOK: i64 = 1;

/// Whether this form fires a special of this kind (its three are its own; it has no other).
pub fn takes(f: &Fight, k: usize, kind: &crate::roster::AbilityKind) -> bool {
    sp::takes(f, k, kind) || sat::takes(f, k, kind) || cols::takes(f, k, kind)
}

/// Whether fighter `k` is an ALTO SAX in this form in a rework fight.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.on && f.rules.form(k) == FORM && f.balls[k].name == "ALTO SAX"
}

/// Distance from `q` to the segment `a`..`b`, and the nearest point.
fn seg_near(q: V2, a: V2, b: V2) -> (f64, V2) {
    let ab = geom::sub(b, a);
    let l2 = geom::dot(ab, ab).max(1e-12);
    let s = clamp(geom::dot(geom::sub(q, a), ab) / l2, 0.0, 1.0);
    let p = geom::add(a, geom::scale(ab, s));
    (geom::norm(geom::sub(q, p)), p)
}

fn axis(ax: usize, s: f64) -> V2 {
    if ax == 0 { [s, 0.0] } else { [0.0, s] }
}

/// This form's step for fighter `k`: false when it is not on (form 1's spotlight runs instead).
#[allow(clippy::too_many_lines)]
pub fn step(f: &mut Fight, k: usize, dt: f64) -> bool {
    if !on(f, k) {
        return false;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let theme = LOOK;
    let mut st = std::mem::take(&mut f.brain.alto[k]);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let lim_e = a - ro;
    let edge = a - 0.05;
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != st.k16;
    st.k16 = k16;
    let fx = t >= st.t_fx;
    if fx {
        st.t_fx = t + 1.0 / 30.0 - 1e-9;
    }
    if !st.started {
        st.started = true;
        st.next = t + beat;
    }
    // ---- a new box round them
    if st.cyc.is_none() && t >= st.next && !held && !st.sky.on && !st.sat.on && !st.cols.on {
        let c = [clamp(foe[0], -lim_e, lim_e), clamp(foe[1], -lim_e, lim_e)];
        let mut open: Vec<((usize, f64), f64)> = Vec::new();
        let mut rope_mask = 0_i64;
        for (ax, &cx) in c.iter().enumerate() {
            for (j, s) in [-1.0, 1.0].into_iter().enumerate() {
                let lane = cx + s * BOX_H;
                if s * lane > lim_e - ROPE_IS_SIDE {
                    rope_mask |= 1 << (ax * 2 + j);
                } else {
                    // the room beyond it: the biggest open space is cut off first
                    open.push(((ax, s), a - s * lane));
                }
            }
        }
        open.sort_by(|x, y| y.1.total_cmp(&x.1));
        let order: Vec<(usize, f64)> = open.iter().map(|x| x.0).collect();
        let n = order.len().max(1) as f64;
        let seal_t = t + ((n - 1.0) * GAP + RUN + TO_SEAL) * beat;
        let end_t = seal_t + FADE * beat;
        let mut data = vec![fv(c[0]), fv(c[1]), fv(BOX_H), iv(theme), iv(order.len() as i64)];
        for i in 0..4 {
            data.push(iv(order
                .get(i)
                .map_or(-1, |&(ax, s)| ax as i64 * 2 + i64::from(s > 0.0))));
        }
        data.extend([iv(rope_mask), fv(seal_t), fv(end_t)]);
        f.ev("al_box", k as i64, data);
        st.cyc = Some(Cycle {
            c,
            t0: t,
            order,
            stripes: Vec::new(),
            hit: false,
            seal_t,
            end_t,
            sealed: false,
        });
        st.next = end_t + REST * beat;
    }
    let mut mode = 0_i64;
    let mut look_at = foe;
    if let Some(mut cy) = st.cyc.take() {
        // ---- the sweeps, one every other beat
        let due = cy.stripes.len();
        if due < cy.order.len() && t >= cy.t0 + due as f64 * GAP * beat {
            let side = cy.order[due];
            let lane = cy.lane(side);
            let (ax, other) = (side.0, 1 - side.0);
            // the light starts at the end nearer the Alto
            let mut p0 = [0.0; 2];
            let mut p1 = [0.0; 2];
            p0[ax] = lane;
            p1[ax] = lane;
            let s0 = if me[other] < 0.0 { -1.0 } else { 1.0 };
            p0[other] = s0 * edge;
            p1[other] = -s0 * edge;
            let sw = Stripe {
                a: p0,
                b: p1,
                t0: t,
                t1: t + RUN * beat,
                ax,
                lane,
            };
            f.ev(
                "al_sweep",
                k as i64,
                vec![
                    iv(due as i64),
                    iv(ax as i64),
                    fv(side.1),
                    fv(lane),
                    fv(p0[0]),
                    fv(p0[1]),
                    fv(p1[0]),
                    fv(p1[1]),
                    fv(RUN * beat),
                    fv(cy.end_t),
                ],
            );
            cy.stripes.push(sw);
            cy.hit = false;
        }
        // ---- the running light burns once a sweep, and pushes them into the box
        if let Some(sw) = cy.stripes.last().copied()
            && t <= sw.t1
        {
            mode = 1;
            let head = sw.head(t);
            look_at = head;
            if !cy.hit && !held && geom::norm(geom::sub(foe, head)) < LIGHT_R + 0.6 * ro {
                cy.hit = true;
                if f.damage(k, o, DMG_SWEEP, "sweep", foe, 0) {
                    let inside = if cy.c[sw.ax] > sw.lane { 1.0 } else { -1.0 };
                    f.knock(o, axis(sw.ax, inside), 2.4);
                }
                f.ev("al_burn", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            }
        }
        // ---- the stripes are a fence: touching one burns (once a 16th) and throws them back off it
        if t < cy.end_t && !held {
            let mut burned = false;
            for sw in &cy.stripes {
                let (d, near) = seg_near(foe, sw.a, sw.head(t));
                if d < ro + STRIPE_HW {
                    let n = if foe[sw.ax] >= sw.lane { 1.0 } else { -1.0 };
                    let b = &mut f.balls[o];
                    if b.v[sw.ax] * n < 0.0 {
                        b.v[sw.ax] = -b.v[sw.ax];
                    }
                    if tick && !burned {
                        burned = true;
                        if f.damage(k, o, DMG_STRIPE, "stripe", near, 0) {
                            f.knock(o, axis(sw.ax, n), 1.8);
                        }
                        f.ev("al_sizzle", k as i64, vec![fv(near[0]), fv(near[1]), iv(sw.ax as i64)]);
                    }
                }
            }
        }
        // ---- the seal: the box flares, and if they are inside it burns hard and stuns
        if !cy.sealed && t >= cy.seal_t {
            cy.sealed = true;
            let inside = cy
                .order
                .iter()
                .all(|&side| side.1 * (cy.lane(side) - foe[side.0]) > 0.0);
            if inside && !held && f.damage(k, o, DMG_SEAL, "seal", foe, 0) {
                let b = &mut f.balls[o];
                // a stunned ball is skipped by the mover; its velocity is kept (a zero one never turns again)
                b.stun = b.stun.max(0.6 * beat);
            }
            f.ev(
                "al_seal",
                k as i64,
                vec![
                    fv(cy.c[0]),
                    fv(cy.c[1]),
                    fv(BOX_H),
                    iv(i64::from(inside)),
                    fv(foe[0]),
                    fv(foe[1]),
                ],
            );
        }
        if t < cy.end_t {
            st.cyc = Some(cy);
        }
    }
    // ---- the first special
    let mut sky = std::mem::take(&mut st.sky);
    let ran = sky.on;
    if let Some(q) = sp::step(f, k, &mut sky) {
        look_at = q;
        mode = 2;
    }
    st.sky = sky;
    if ran && !st.sky.on {
        st.next = st.next.max(t + beat);
    }
    // ---- the second special
    let mut sa = std::mem::take(&mut st.sat);
    let ran = sa.on;
    if let Some(q) = sat::step(f, k, &mut sa, dt) {
        look_at = q;
        mode = 3;
    }
    st.sat = sa;
    if ran && !st.sat.on {
        st.next = st.next.max(t + beat);
    }
    // ---- the low special
    let mut cs = std::mem::take(&mut st.cols);
    let ran = cs.on;
    let busy = st.sky.on || st.sat.on;
    if let Some(q) = cols::step(f, k, &mut cs, busy) {
        look_at = q;
        mode = 4;
    }
    st.cols = cs;
    if ran && !st.cols.on {
        st.next = st.next.max(t + beat);
    }
    // ---- where it faces: the light it is playing, else them
    let to = geom::sub(look_at, me);
    if geom::norm(to) > 1e-6 {
        st.th = dmath::atan2(to[1], to[0]);
    }
    if fx {
        f.ev("al_pose", k as i64, vec![fv(st.th), iv(mode)]);
    }
    f.brain.alto[k] = st;
    true
}

/// Its footwork: round the outside of the box, to the side still open; between boxes it keeps its distance.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let a = f.rules.a;
    let lim = a - radius(f, k);
    let st = &f.brain.alto[k];
    if st.cols.on {
        // it stands on its dark tile between hops; its step flies the hops
        return Some(Want {
            dir: v.u,
            pace: 0.0,
            turn: 0.0,
            accel: 30.0,
            ropes: true,
        });
    }
    if st.sat.on {
        // it is up in the air: its step flies it
        return Some(Want {
            dir: v.u,
            pace: 0.0,
            turn: 0.0,
            accel: 1.0,
            ropes: true,
        });
    }
    if st.sky.on && st.cyc.is_none() {
        // it drifts slowly round the edge, never in a hurry
        let th = dmath::atan2(v.me[1], v.me[0]) + 0.6;
        let r = lim * 1.2;
        let goal = [
            clamp(r * dmath::cos(th), -lim + 0.1, lim - 0.1),
            clamp(r * dmath::sin(th), -lim + 0.1, lim - 0.1),
        ];
        let d = geom::sub(goal, v.me);
        return Some(Want {
            dir: unit(d),
            pace: 0.45,
            turn: 240.0,
            accel: 6.0,
            ropes: true,
        });
    }
    let Some(cy) = &st.cyc else {
        return Some(Want {
            accel: 12.0,
            ..blocks::keep(v, 2.8, 1.0)
        });
    };
    // it hides behind its afterglow: on the far side of a stripe from them (a lit one, or the one about to be lit),
    // as far from them as it can get without a long run
    let t = f.t;
    let mut lanes: Vec<(usize, f64)> = cy
        .stripes
        .iter()
        .filter(|sw| t >= sw.t0)
        .map(|sw| (sw.ax, sw.lane))
        .collect();
    if let Some(&side) = cy.order.get(cy.stripes.len()) {
        lanes.push((side.0, cy.lane(side)));
    }
    let foe = v.foe;
    let mut best: Option<(f64, V2)> = None;
    for (ax, lane) in lanes {
        let other = 1 - ax;
        let away = if foe[ax] >= lane { -1.0 } else { 1.0 };
        let Some(along) = [HIDE, HIDE * 0.6]
            .into_iter()
            .map(|g| lane + away * g)
            .find(|q| q.abs() <= lim)
        else {
            continue;
        };
        let mut spot = [0.0; 2];
        spot[ax] = along;
        let off = if v.me[other] >= foe[other] { 1.0 } else { -1.0 };
        spot[other] = clamp(foe[other] + off * HIDE_SIDE, -lim, lim);
        let score = geom::norm(geom::sub(spot, foe)) - 0.45 * geom::norm(geom::sub(spot, v.me));
        if best.is_none_or(|(b, _)| score > b) {
            best = Some((score, spot));
        }
    }
    let Some((_, goal)) = best else {
        return Some(Want {
            accel: 12.0,
            ..blocks::keep(v, 3.0, 1.0)
        });
    };
    // round them, not past them: by the corner of a square round them that makes the shorter way
    let out = 1.7;
    let (d_foe, _) = seg_near(foe, v.me, goal);
    let go = if d_foe < 1.3 && geom::norm(geom::sub(goal, v.me)) > 0.3 {
        let mut pick = goal;
        let mut cost = f64::INFINITY;
        for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let q = [clamp(foe[0] + sx * out, -lim, lim), clamp(foe[1] + sy * out, -lim, lim)];
            let c = geom::norm(geom::sub(q, v.me)) + geom::norm(geom::sub(goal, q));
            if c < cost {
                cost = c;
                pick = q;
            }
        }
        pick
    } else {
        goal
    };
    let d = geom::sub(go, v.me);
    let n = geom::norm(d);
    if n < 0.12 {
        return Some(Want {
            dir: v.u,
            pace: 0.0,
            turn: 540.0,
            accel: 14.0,
            ropes: true,
        });
    }
    Some(Want {
        dir: unit(d),
        pace: clamp(n / 0.6, 0.25, 1.25),
        turn: 540.0,
        accel: 14.0,
        ropes: true,
    })
}

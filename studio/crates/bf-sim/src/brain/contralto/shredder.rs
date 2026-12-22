//! Its low special, NO PAPERCLIPS: the floor becomes one long ruled sheet of paper that runs into a paper shredder as
//! wide as the rope at the front right. The enemy runs against the paper, which goes faster and faster ([`BELT0`],
//! [`BELT1`]), and loses: it is held at the teeth, goes in ([`TEETH`]), and comes out behind in strips, one a sixteenth,
//! each a hit. The fighter comes down the paper after it and sticks halfway: CRUNK ([`JAM`]). PAPER JAM! The machine
//! coughs the enemy back into the ring as strips of itself ([`COUGH`]), which slap together ([`SLAP`]); one is upside
//! down, and stays so for a while (the picture's).
//!
//! Events: `cp_start` (when, the beat, x of the teeth); `cp_lip` (x, y: the paper has brought the enemy to the teeth);
//! `cp_in` (y; its chain comes off); `cp_strip` (which, y); `cp_ride` (from x, y, to x, y: the fighter comes after it); `cp_jam` (x, y);
//! `cp_cough` (from x, y, to x, y); `cp_slap` (x, y, 1 if it hurt); `cp_end` (1 if it ran through). Hits: `strip`,
//! `slap`.

use super::{DAZE, State, TUNE, bv, clamp, driven, free, fv, inside, iv, lerp, lost, release, unit};
use crate::brain::Want;
use crate::brain::blocks::View;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from the start: the paper starts to run and runs fastest, the enemy is at the teeth at the latest, it goes in,
/// the fighter comes after it and sticks, the machine coughs, the strips slap together, it is over.
pub const BELT0: f64 = 1.0;
pub const BELT1: f64 = 4.0;
pub const LATE: f64 = 4.25;
pub const TEETH: f64 = 4.5;
pub const RIDE: f64 = 4.75;
pub const JAM: f64 = 6.0;
pub const COUGH: f64 = 7.5;
pub const SLAP: f64 = 8.5;
pub const END: f64 = 9.5;
/// The paper's speed when it starts and at its fastest; when it must have the enemy.
const V0: f64 = 2.0;
const V1: f64 = 8.0;
const V_LATE: f64 = 15.0;
/// The strips, and the beats between two.
pub const STRIPS: usize = 6;
pub const STRIP_GAP: f64 = 0.25;
/// How far behind the teeth's rope the enemy's middle goes, and where the fighter sticks.
const DEEP: f64 = 0.75;
const STUCK: f64 = 0.12;
/// How far inside the rope the teeth catch a clip.
const SPIT: f64 = 0.15;
/// Damage: a strip, the slap.
const DMG_STRIP: f64 = 1.0;
const DMG_SLAP: f64 = 11.0;
const KNOCK_SLAP: f64 = 0.5;

/// A NO PAPERCLIPS under way.
#[derive(Clone, Debug)]
pub struct Shredder {
    t0: f64,
    /// When the paper had the enemy at the teeth, and where along the rope.
    lip: Option<f64>,
    y: f64,
    went_in: bool,
    strips: usize,
    ride: Option<(V2, V2)>,
    jammed: bool,
    cough: Option<(V2, V2)>,
    slapped: bool,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    f.brain.contralto[k].shredder = Some(Shredder {
        t0: t,
        lip: None,
        y: 0.0,
        went_in: false,
        strips: 0,
        ride: None,
        jammed: false,
        cough: None,
        slapped: false,
    });
    f.ev("cp_start", k as i64, vec![fv(t), fv(beat), fv(a)]);
}

/// The paper's speed at beat `b` of it.
pub fn belt(b: f64) -> f64 {
    if b < BELT0 {
        0.0
    } else {
        V0 + (V1 - V0) * clamp((b - BELT0) / (BELT1 - BELT0), 0.0, 1.0)
    }
}

/// It is over: both are let go.
fn end(f: &mut Fight, k: usize, s: &Shredder, whole: bool) {
    let o = 1 - k;
    if s.lip.is_some() && f.balls[o].held {
        let lim = f.rules.a - radius(f, o);
        f.balls[o].p = inside(f.balls[o].p, lim);
        release(f, o, [-1.0, 0.2]);
    }
    if s.ride.is_some() && f.balls[k].air {
        let lim = f.rules.a - radius(f, k);
        f.balls[k].p = inside(f.balls[k].p, lim);
        f.balls[k].air = false;
        f.balls[k].v = [-f.rules.v, 0.0];
    }
    f.ev("cp_end", k as i64, vec![bv(whole)]);
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let Some(mut s) = f.brain.contralto[k].shredder.take() else {
        return;
    };
    let at = |x: f64| s.t0 + x * beat;
    let b = (t - s.t0) / beat;
    let gone = s.lip.is_some() && !s.slapped && driven(f, o);
    if f.winner.is_some() || lost(f, k) || gone {
        end(f, k, &s, false);
        if s.lip.is_none() {
            super::put_off(f, k, super::Special::Shredder);
        }
        return;
    }
    let lim = a - radius(f, o);
    let run = belt(b);
    // no paperclips: the ones on the floor ride the paper to the teeth, which spit them out
    if b < JAM {
        let loose = &mut f.brain.contralto[k].loose;
        for l in loose.iter_mut() {
            l.at[0] += run * dt;
        }
        let out: Vec<i64> = loose.iter().filter(|l| l.at[0] >= a - SPIT).map(|l| l.id).collect();
        loose.retain(|l| l.at[0] < a - SPIT);
        for id in out {
            f.ev("ca_pick", k as i64, vec![iv(id), iv(3)]);
        }
    }
    if s.lip.is_none() {
        // the paper carries the enemy to the teeth
        if free(f, o) {
            let late = b >= LATE - 0.5;
            let v = if late { V_LATE } else { run };
            let ball = &mut f.balls[o];
            ball.p[0] = (ball.p[0] + v * dt).min(lim);
            if ball.p[0] >= lim - 0.02 && b >= BELT0 + 0.5 {
                let y = ball.p[1];
                ball.held = true;
                ball.v = [-1e-3, 0.0];
                s.lip = Some(t);
                s.y = y;
                f.ev("cp_lip", k as i64, vec![fv(lim), fv(y)]);
            }
        } else if b >= TEETH + 1.0 {
            // it never got hold of it
            end(f, k, &s, false);
            return;
        }
    }
    // the fighter holds its own until it comes after the enemy
    if s.lip.is_some() {
        let ball = &mut f.balls[o];
        ball.stun = ball.stun.max(DAZE);
        if b < TEETH {
            // it runs at the teeth's edge
            ball.p = [lim - 0.06 * bf_core::dmath::sin((t - s.t0) * 24.0).abs(), s.y];
        } else if s.cough.is_none() {
            let u = clamp((b - TEETH) / (STRIPS as f64 * STRIP_GAP), 0.0, 1.0);
            ball.p = [lim + (a + DEEP - lim) * u, s.y];
        }
    }
    if s.lip.is_some() && !s.went_in && b + 1e-9 >= TEETH {
        s.went_in = true;
        // the teeth tear its chain off
        f.brain.contralto[k].chain = super::Chain::default();
        f.ev("cp_in", k as i64, vec![fv(s.y)]);
    }
    while s.went_in && s.strips < STRIPS && t + 1e-9 >= at(TEETH + STRIP_GAP * (s.strips as f64 + 1.0)) {
        f.ev("cp_strip", k as i64, vec![iv(s.strips as i64), fv(s.y)]);
        s.strips += 1;
        f.damage(k, o, DMG_STRIP * TUNE, "strip", [a, s.y], 0);
    }
    // the fighter comes down the paper after it
    if s.lip.is_some() && s.ride.is_none() && b + 1e-9 >= RIDE {
        let from = f.balls[k].p;
        // clear of where the enemy went in
        let y = if (from[1] - s.y).abs() >= 1.5 {
            from[1]
        } else if s.y > 0.0 {
            s.y - 1.6
        } else {
            s.y + 1.6
        };
        let to = [a + STUCK - 0.2, clamp(y, -1.9, 1.9)];
        s.ride = Some((from, to));
        f.balls[k].air = true;
        f.ev(
            "cp_ride",
            k as i64,
            vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1])],
        );
    }
    if let Some((from, to)) = s.ride {
        if b < COUGH {
            let u = clamp((b - RIDE) / (JAM - RIDE), 0.0, 1.0);
            f.balls[k].p = lerp(from, to, u * u);
            if !s.jammed && u >= 1.0 {
                s.jammed = true;
                f.ev("cp_jam", k as i64, vec![fv(to[0]), fv(to[1])]);
            }
        } else if f.balls[k].air {
            // popped out with the cough
            let u = clamp((b - COUGH) / (SLAP - COUGH), 0.0, 1.0);
            f.balls[k].p = lerp(to, [1.55, to[1]], u);
            if u >= 1.0 {
                f.balls[k].air = false;
                f.balls[k].v = [-f.rules.v, 0.0];
            }
        }
    }
    if s.lip.is_some() && s.cough.is_none() && b + 1e-9 >= COUGH {
        let from = [a + 0.1, s.y];
        let to = inside([-0.35, 0.55 * s.y], lim);
        s.cough = Some((from, to));
        f.ev(
            "cp_cough",
            k as i64,
            vec![fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1])],
        );
    }
    if let Some((from, to)) = s.cough
        && !s.slapped
    {
        let u = clamp((b - COUGH) / (SLAP - COUGH), 0.0, 1.0);
        f.balls[o].p = lerp(from, to, u);
        if u >= 1.0 {
            s.slapped = true;
            f.balls[o].stun = 0.0;
            release(f, o, [-1.0, 0.15]);
            let hurt = f.damage(k, o, DMG_SLAP * TUNE, "slap", to, 0);
            if hurt {
                f.knock(o, [-1.0, 0.15], KNOCK_SLAP);
                let ball = &mut f.balls[o];
                ball.stun = ball.stun.max(0.75 * beat);
            }
            f.ev("cp_slap", k as i64, vec![fv(to[0]), fv(to[1]), bv(hurt)]);
        }
    }
    if b + 1e-9 >= END {
        end(f, k, &s, true);
        return;
    }
    f.brain.contralto[k].shredder = Some(s);
}

/// Its footwork: up the paper, clear of the enemy, and it waits there.
pub(super) fn want(s: &State, v: &View) -> Option<Want> {
    let sh = s.shredder.as_ref()?;
    let y = if sh.lip.is_some() {
        if sh.y > 0.0 { sh.y - 1.7 } else { sh.y + 1.7 }
    } else if v.foe[1] > 0.0 {
        -1.2
    } else {
        1.2
    };
    let to = geom::sub([-1.7, y], v.me);
    let gap = geom::norm(to);
    Some(Want {
        dir: if gap > 0.05 { unit(to) } else { [-1.0, 0.0] },
        pace: clamp(1.6 * gap, 0.0, 1.5),
        turn: 720.0,
        accel: 14.0,
        ropes: true,
    })
}

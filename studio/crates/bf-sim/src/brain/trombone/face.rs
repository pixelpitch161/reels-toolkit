//! Its level 2 special, SAD TROMBONE, nine beats: it leaps to the middle of the ring and dips the brush in blue (0), the
//! slide shoots out and the enemy sticks to the bristles (1). From now on the enemy is the brush. Four falling notes, four
//! strokes: WAH, an eye (2); WAH, the other eye (3); WAH, a tear (4); WAAAAH, the long drooping mouth ([`MOUTH`]), dragged
//! from one corner to the other with a shake of the slide. Then it is flicked off into the ropes (8). One sad face right
//! across the ring, and the Trombone, in the middle of it, is its nose.
//!
//! The enemy's weapon works on while it is stuck. A hard hit on the Trombone jolts the line, and the face keeps the kink. If
//! the slide finds nobody it draws all the same, with the bristles, over whoever is in the way. No stroke before the last
//! can take the last of the enemy's health: the face is always finished, unless something tears the enemy off.
//!
//! Events: `tba_start` (when, the beat, which face of the fight); `tba_splat` (x, y, 1 if it sticks); `tba_mark` (0 and 1 the
//! eyes, 2 the tear, x, y, 1 if the enemy drew it); `tba_line` (where the mouth is, x, y; 30 a second); `tba_mouth` (when the
//! mouth begins and ends); `tba_off` (x, y, way x, y, 1 if the enemy drew it); `tba_torn` (x, y). Hits: `splat`, `wah`,
//! `waah`.

use bf_core::dmath::{self, PI, TAU};

use super::{
    Mode, State, V2, angle, bv, carry_me, clamp, curve, dirv, fly, free, fv, gripped, iv, lerp, on_beat, reach_for,
    release, seen_at, set_down, smooth, soft_blow, sway, take,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// The beat of the bar it starts on: the last, so that the enemy sticks on the one, and the long note is on the next.
pub const START: i64 = 3;
/// Beats from the start: it is in the middle; the enemy sticks; the eyes; the tear; the mouth begins, ends; off it goes.
pub const THERE: f64 = 0.85;
pub const STICKS: f64 = 1.0;
pub const EYES: [f64; 2] = [2.0, 3.0];
pub const TEAR: f64 = 4.0;
pub const MOUTH: [f64; 2] = [5.0, 7.5];
pub const OFF: f64 = 8.0;
/// Beats it stays where it is after that: it is the nose.
const NOSE: f64 = 3.4;
/// Where the marks are, seen from the camera: to the right of the ring's middle (or the left), and toward the camera.
pub const EYE: V2 = [1.5, -0.95];
pub const DROP: V2 = [1.72, 0.2];
pub const CORNER: V2 = [1.5, 1.85];
/// How far down the mouth's middle is: less than its corners.
pub const LIP: f64 = 1.38;
/// How far beyond the bristles the enemy sticks.
const BEYOND: f64 = 0.72;
/// How far the slide goes.
const FAR: f64 = 3.6;
/// How far a hit of its size (points of 100) jolts the line, and at most; seconds until it is over.
const JOLT: f64 = 0.11;
const JOLT_MOST: f64 = 0.38;
const JOLT_S: f64 = 0.3;

const DMG_STICK: f64 = 2.0;
const DMG_WAH: f64 = 2.5;
const DMG_WAAH: f64 = 1.5;
const DMG_OFF: f64 = 4.0;
const DMG_BARE: f64 = 1.6;

/// A SAD TROMBONE under way.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub(super) t0: f64,
    /// Where the Trombone and its enemy were when it began, or stuck.
    was: V2,
    foe: V2,
    /// Whether the slide has shot out, and the enemy sticks.
    shot: bool,
    stuck: bool,
    /// Which eye comes first: 1 the right one, -1 the left.
    side: f64,
    marks: usize,
    /// How many of the mouth's blows have landed, and when it last said where the mouth is.
    rubs: usize,
    t_line: f64,
    told: bool,
    /// The jolt of the last hit on it, and when that was.
    jolt: V2,
    t_jolt: f64,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let was = f.balls[k].p;
    let s = &mut f.brain.trombone[k];
    s.faces += 1;
    s.dip = Some(3);
    let n = s.faces;
    s.face = Some(Face {
        t0: t,
        was,
        foe: [0.0; 2],
        shot: false,
        stuck: false,
        side: 1.0,
        marks: 0,
        rubs: 0,
        t_line: 0.0,
        told: false,
        jolt: [0.0; 2],
        t_jolt: f64::NEG_INFINITY,
    });
    carry_me(f, k, was);
    f.ev("tba_start", k as i64, vec![fv(t), fv(beat), iv(n)]);
}

/// The mouth from its corner on side `m` (`u` 0) to the other (1).
pub fn mouth(m: f64, u: f64) -> V2 {
    let x = m * CORNER[0] * (1.0 - 2.0 * u);
    let w = x / CORNER[0];
    // an arch: its corners hang
    seen_at(x, LIP + (CORNER[1] - LIP) * w * w)
}

/// Where the brush's point is `b` beats after the start (from [`STICKS`] on), and how high.
fn drawn(c: &Face, b: f64) -> (V2, f64) {
    let m = c.side;
    let eye = |s: f64| seen_at(s * EYE[0], EYE[1]);
    // the first eye is on side `m`, the tear and the mouth's first corner under the second one
    let stops = [
        (STICKS, c.foe),
        (EYES[0], eye(m)),
        (EYES[1], eye(-m)),
        (TEAR, seen_at(-m * DROP[0], DROP[1])),
        (MOUTH[0], mouth(-m, 0.0)),
    ];
    for w in stops.windows(2) {
        let ((b0, p), (b1, q)) = (w[0], w[1]);
        if b < b1 {
            // it stays a moment where it was slammed down, then goes up and over, and comes down fast
            let u = clamp((b - b0 - 0.25) / (b1 - b0 - 0.25), 0.0, 1.0);
            let v = u * u * (1.7 - 0.7 * u);
            let high = if geom::norm(geom::sub(p, q)) > 1.5 { 1.5 } else { 0.8 };
            return (lerp(p, q, smooth(u * 1.1)), high * dmath::sin(PI * v));
        }
    }
    let u = clamp((b - MOUTH[0]) / (MOUTH[1] - MOUTH[0]), 0.0, 1.0);
    let p = mouth(-m, u);
    if b > MOUTH[1] {
        // drawn back, to be thrown
        let v = smooth((b - MOUTH[1]) / (OFF - MOUTH[1]));
        return (geom::scale(p, 1.0 - 0.16 * v), 0.25 * v);
    }
    // the slide shakes
    let shake = 0.045 * dmath::sin(TAU * 2.4 * (b - MOUTH[0])) * smooth(4.0 * u);
    (geom::scale(p, 1.0 + shake), 0.0)
}

/// Its end, whatever ended it.
fn end(f: &mut Fight, k: usize, t1: f64) {
    set_down(f, k);
    let s: &mut State = &mut f.brain.trombone[k];
    s.face = None;
    s.dip = None;
    s.mode = Mode::Pose { t1 };
    s.t_free = s.t_free.max(t1);
}

/// Its step. `hurt`: the hardest blow on the Trombone since the last one.
pub(super) fn step(f: &mut Fight, k: usize, hurt: f64) {
    let o = 1 - k;
    let (t, beat, dt) = (f.t, f.rules.beat, f.rules.dt);
    let Some(mut c) = f.brain.trombone[k].face else {
        return;
    };
    let b = (t - c.t0) / beat;
    // in one leap to the middle
    let u = clamp(b / THERE, 0.0, 1.0);
    let far = geom::norm(c.was);
    f.brain.trombone[k].me_z = if far > 0.3 { 0.9 * dmath::sin(PI * u) } else { 0.0 };
    carry_me(f, k, lerp(c.was, [0.0; 2], smooth(u)));
    if c.stuck && gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        c.stuck = false;
        f.ev("tba_torn", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if !c.shot {
        // it dips the brush, and points it
        let foe = f.balls[o].p;
        let to = geom::add(foe, super::super::lead(f, [0.0; 2], o, (STICKS - b).max(0.0) * beat));
        let to = super::inside(to, f.rules.a - radius(f, o));
        let me = f.balls[k].p;
        let gap = geom::sub(to, me);
        let v = clamp((b - 0.72) / (STICKS - 0.72), 0.0, 1.0);
        let s = &mut f.brain.trombone[k];
        let want = angle(gap);
        s.th += geom::wrap(want - s.th) * (1.0 - dmath::exp(-16.0 * dt)).max(v);
        s.len = super::mix(super::REACH, (geom::norm(gap) - 0.5).clamp(0.9, FAR), v * v);
        if b + 1e-9 >= STICKS {
            c.shot = true;
            let near = geom::norm(geom::sub(to, foe)) < 1.1;
            c.stuck = near && free(f, o);
            c.foe = if c.stuck { foe } else { to };
            // the nearer eye first
            let x = geom::dot(c.foe, super::U2);
            c.side = if x >= 0.0 { 1.0 } else { -1.0 };
            if c.stuck {
                soft_blow(f, k, foe, DMG_STICK, "splat");
                f.balls[o].slow = 0.0;
                f.balls[o].boost = 0.0;
            }
            f.ev("tba_splat", k as i64, vec![fv(c.foe[0]), fv(c.foe[1]), bv(c.stuck)]);
        } else {
            f.brain.trombone[k].face = Some(c);
            return;
        }
    }
    // the line jumps when it is hit
    if hurt > 0.8 && t - c.t_jolt > 0.2 {
        let w = f.rng.uniform(0.0, TAU);
        c.jolt = geom::scale(dirv(w), (JOLT * hurt).min(JOLT_MOST));
        c.t_jolt = t;
    }
    let left = 1.0 - clamp((t - c.t_jolt) / JOLT_S, 0.0, 1.0);
    let (p, z) = drawn(&c, b);
    let p = geom::add(p, geom::scale(c.jolt, left * left));
    let p = super::inside(p, f.rules.a - radius(f, o));
    if c.stuck {
        take(f, k, p);
        let s = &mut f.brain.trombone[k];
        s.foe_z = z;
        s.does = 3;
        let near = geom::scale(p, 1.0 - BEYOND / geom::norm(p).max(BEYOND + 0.1));
        reach_for(f, k, near, FAR);
    } else {
        reach_for(f, k, p, FAR);
    }
    // the marks
    let times = [EYES[0], EYES[1], TEAR];
    if c.marks < times.len() && b + 1e-9 >= times[c.marks] {
        let i = c.marks;
        c.marks += 1;
        let dmg = if i == 2 { 0.6 } else { 1.0 };
        blow(f, k, &c, p, DMG_WAH * dmg, "wah");
        f.ev(
            "tba_mark",
            k as i64,
            vec![iv(i as i64), fv(p[0]), fv(p[1]), bv(c.stuck)],
        );
    }
    if b + 1e-9 >= MOUTH[0] && !c.told {
        c.told = true;
        f.ev(
            "tba_mouth",
            k as i64,
            vec![fv(c.t0 + MOUTH[0] * beat), fv(c.t0 + MOUTH[1] * beat)],
        );
    }
    if b + 1e-9 >= MOUTH[0] && b <= MOUTH[1] + 0.02 {
        if t >= c.t_line {
            c.t_line = t + 1.0 / 30.0 - 1e-9;
            f.ev("tba_line", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        if c.rubs < 3 && b + 1e-9 >= MOUTH[0] + 1.0 * c.rubs as f64 {
            c.rubs += 1;
            blow(f, k, &c, p, DMG_WAAH, "waah");
        }
    }
    if b + 1e-9 >= OFF {
        // off with it, outward, into the nearest ropes
        let way = angle(p) + f.rng.uniform(-0.3, 0.3);
        let u = dirv(way);
        f.ev(
            "tba_off",
            k as i64,
            vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1]), bv(c.stuck)],
        );
        end(f, k, c.t0 + (OFF + NOSE) * beat);
        if c.stuck {
            let dmg = DMG_OFF * sway(f, k) * super::TUNE;
            release(f, k, u, 0.0);
            f.damage(k, o, dmg, "waah", p, 0);
            let lim = f.rules.a - radius(f, o);
            let (pts, ropes) = curve(p, way, 2.2, 0.0, lim);
            // (no paint: the face is done)
            fly(f, k, pts, ropes, 1.0, 3, 0.0, false, super::DMG_SLAM, false);
        }
        return;
    }
    f.brain.trombone[k].face = Some(c);
}

/// A stroke lands at `p`: on the enemy that draws it, or on whoever is in the way of the bare bristles.
fn blow(f: &mut Fight, k: usize, c: &Face, p: V2, dmg: f64, how: &str) {
    let o = 1 - k;
    if c.stuck {
        let dmg = dmg * sway(f, k);
        soft_blow(f, k, p, dmg, how);
        return;
    }
    let foe = f.balls[o].p;
    if geom::norm(geom::sub(foe, p)) < radius(f, o) + 0.55 && soft_blow(f, k, foe, DMG_BARE, how) {
        f.knock(o, geom::sub(foe, p), 0.6);
    }
}

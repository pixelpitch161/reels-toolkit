//! PULLED INTO A MEETING (`bf_sim::brain::contralto::meeting`) in the picture. A carton of paperclips tips over above
//! the enemy and pours. A red horseshoe magnet with a MEETING sign, bigger than a ball, comes up over the rope behind;
//! rings of its pull run into its steel ends. The loose clips turn to it and crawl (`clips.rs`); the enemy's chain lifts
//! and points; then the enemy flies, chain first: CLANG! on the ends, and every clip of the floor after it. The fighter
//! tiptoes away. The steel clip it carries turns round, and drags it back, skidding: CLONK. The magnet lets go.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::scene::R_BALL as R;

use super::clips::Clips;
use super::draw::{
    Clip, INK, P2, PAPER, PAPER_LIGHT, RED, STEEL, Sheet, W2, WHITE, clear_spot, dirv, dist, edge, fill, lerp, lerp_p,
    lerp2, line, puff, put, px, rnd, shadow, ss, star, word,
};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

const BOX: f64 = 1.0;
const UP: f64 = 2.0;
const LEAP: f64 = 2.5;
const POINT: f64 = 3.0;
const DRAG0: f64 = 5.75;
const CLONK: f64 = 7.0;
const END: f64 = 7.75;

// ------------------------------------------------------------------ the picture's

/// Beats from the start that the magnet begins to come up; beats it takes to go.
const RISE: f64 = 1.15;
const GO: f64 = 0.45;
/// The carton: how high it hangs, the beats it comes in, tips over, and leaves.
const CARTON_H: f64 = 3.6;
const COME: f64 = 0.4;
const TIP: f64 = 0.62;
const LEAVE: f64 = 1.5;
/// The magnet in pixels: half the gap between its arms (middle to middle), half an arm's width, how long the arms are,
/// how much of them is steel.
const ARM: f64 = 23.0;
const HALF: f64 = 10.5;
const LONG: f64 = 46.0;
const TIP_LEN: f64 = 17.0;
/// How far inside the rope its ends are, in units.
const ENDS: f64 = 0.24;
/// The most clips that stick round the enemy.
const STUCK: usize = 8;
const WORD_LIFE: f64 = 0.85;

/// One PULLED INTO A MEETING.
#[derive(Clone, Debug)]
pub(super) struct Run {
    t0: f64,
    beat: f64,
    mag: W2,
    into: W2,
    lock: Option<(f64, W2)>,
    boxed: Option<(f64, W2)>,
    /// The chain points: when, whether it has the enemy.
    point: Option<(f64, bool)>,
    fly: Option<(f64, W2, W2)>,
    /// When it hit, where the enemy hangs, how many clips it brought, whether it has the enemy.
    clang: Option<(f64, W2, usize, bool)>,
    drag: Option<(f64, W2, W2)>,
    clonk: Option<(f64, W2)>,
    end: Option<f64>,
}

/// Reads one event of the fighter's.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event) {
    let t = e.t;
    let w = |i: usize| [e.f(i), e.f(i + 1)];
    if e.kind == "cm_start" {
        runs.push(Run {
            t0: e.f(3),
            beat: e.f(4).max(0.1),
            mag: w(5),
            into: w(7),
            lock: None,
            boxed: None,
            point: None,
            fly: None,
            clang: None,
            drag: None,
            clonk: None,
            end: None,
        });
        return;
    }
    let Some(r) = runs.last_mut().filter(|r| r.end.is_none()) else {
        return;
    };
    match e.kind.as_str() {
        "cm_lock" => r.lock = Some((t, w(3))),
        "cm_box" => r.boxed = Some((t, w(3))),
        "cm_point" => r.point = Some((t, e.i(3) != 0)),
        "cm_fly" => r.fly = Some((t, w(3), w(5))),
        "cm_clang" => r.clang = Some((t, w(3), e.i(5).max(0) as usize, e.i(7) != 0)),
        "cm_drag" => r.drag = Some((t, w(3), w(5))),
        "cm_clonk" => r.clonk = Some((t, w(3))),
        "cm_end" => r.end = Some(t),
        _ => {}
    }
}

/// The K.O. stops the one under way: the magnet lets go when the hit-stop is over.
pub(super) fn finish(runs: &mut [Run], t_ko: f64, t_hs: f64) {
    if let Some(r) = runs.last_mut().filter(|r| r.end.is_none_or(|e| e >= t_ko)) {
        r.end = Some(t_hs);
    }
}

fn at_t(runs: &[Run], t: f64) -> Option<&Run> {
    runs.iter().rev().find(|r| r.t0 <= t)
}

impl Run {
    fn tb(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// When it let go.
    fn over(&self) -> f64 {
        self.end.unwrap_or(self.tb(END))
    }

    /// How far the magnet has come (0 away, 1 there, a little over on the way).
    fn there(&self, t: f64) -> f64 {
        let u = ((t - self.tb(RISE)) / (self.tb(UP) - self.tb(RISE))).clamp(0.0, 1.0);
        let left = u - 1.0;
        let come = 1.0 + 2.2 * left * left * left + 1.2 * left * left;
        let go = ((t - self.over() - 0.1) / (GO * self.beat)).clamp(0.0, 1.0);
        come * (1.0 - go * go)
    }

    /// The middle between its ends on the picture, and the way they point.
    fn ends(&self, f: &FrameCtx<'_>) -> (P2, P2) {
        let away = 1.0 - self.there(f.t);
        let at = |d: f64| {
            px(
                f.cam,
                [self.mag[0] + self.into[0] * d, self.mag[1] + self.into[1] * d],
                R,
            )
        };
        let (a, b) = (at(ENDS), at(ENDS + 1.0));
        let n = dist(a, b).max(1e-6);
        let d = ((b.0 - a.0) / n, (b.1 - a.1) / n);
        // it comes from outside the ring, and shivers while it pulls
        let shiver = if self.pulls(f.t) {
            0.8 * dmath::sin(f.t * 90.0)
        } else {
            0.0
        };
        (
            (
                a.0 - d.0 * 130.0 * away - d.1 * shiver,
                a.1 - d.1 * 130.0 * away + d.0 * shiver,
            ),
            d,
        )
    }

    /// Whether the magnet pulls.
    fn pulls(&self, t: f64) -> bool {
        t >= self.tb(UP) && t < self.over()
    }
}

// ------------------------------------------------------------------ the two balls

/// The enemy at `t`: its lift, width, height, and how far it is turned (degrees), if the magnet has it. `across`: how
/// far a way on the floor goes across the picture.
pub(super) fn foe(runs: &[Run], t: f64, across: impl Fn(W2) -> f64) -> Option<(f64, f64, f64, f64)> {
    let r = at_t(runs, t)?;
    let (tp, true) = r.point? else { return None };
    if t < tp {
        return None;
    }
    let side = 2.0 * across(r.into) - 1.0;
    if let Some((tc, .., true)) = r.clang.filter(|c| t >= c.0) {
        let te = r.over();
        if t >= te {
            // it drops off
            let u = (t - te) / 0.16;
            return (u < 1.0).then(|| (0.35 * (1.0 - u * u), 1.0, 1.0, -16.0 * (1.0 - u)));
        }
        let a = t - tc;
        let k = (1.0 - a / 0.3).max(0.0) * dmath::cos(a / 0.3 * 4.0);
        // and again when the fighter hits it
        let j = r
            .clonk
            .filter(|c| t >= c.0)
            .map_or(0.0, |c| (1.0 - (t - c.0) / 0.2).max(0.0));
        return Some((0.35, 1.0 - 0.3 * k - 0.16 * j, 1.0 + 0.26 * k + 0.1 * j, -16.0));
    }
    if r.end.is_some_and(|te| t >= te) {
        return None;
    }
    match r.fly.filter(|x| t >= x.0) {
        Some((tf, ..)) => {
            let u = ((t - tf) / (0.75 * r.beat)).clamp(0.0, 1.0);
            Some((
                0.15 + 0.2 * u + 0.5 * dmath::sin(PI * u),
                1.0 + 0.2 * side.max(-0.4) * u,
                1.0 - 0.18 * side.max(-0.4) * u,
                -16.0 * u - 40.0 * dmath::sin(PI * u),
            ))
        }
        None => {
            // its chain lifts it on its toes
            let u = ss(0.0, 0.8 * r.beat, t - tp);
            Some((
                0.15 * u + 0.03 * u * dmath::sin(t * 60.0),
                1.0 + 0.05 * side * u,
                1.0 + 0.05 * u,
                0.0,
            ))
        }
    }
}

/// The fighter at `t`: its lift, width and height, once the enemy hangs on the magnet.
pub(super) fn own(runs: &[Run], t: f64) -> Option<(f64, f64, f64)> {
    let r = at_t(runs, t)?;
    let (tc, ..) = r.clang.filter(|c| t >= c.0)?;
    if t >= r.over() {
        return None;
    }
    if let Some((tk, _)) = r.clonk.filter(|c| t >= c.0) {
        let a = t - tk;
        let k = (1.0 - a / 0.3).max(0.0) * dmath::cos(a / 0.3 * 4.5);
        return Some((0.18, 1.0 - 0.24 * k, 1.0 + 0.2 * k));
    }
    if let Some((td, ..)) = r.drag.filter(|d| t >= d.0) {
        // it digs in, leaning, and shakes
        let u = ((t - td) / ((CLONK - DRAG0) * r.beat)).clamp(0.0, 1.0);
        return Some((
            0.18 * u * u,
            1.08 + 0.02 * dmath::sin(t * 80.0),
            0.93 - 0.02 * dmath::sin(t * 80.0),
        ));
    }
    // on tiptoe, a step a quarter beat
    let b = (t - tc) / r.beat;
    let hop = if b < 0.2 { 0.0 } else { dmath::sin(PI * 4.0 * b).abs() };
    Some((0.2 * hop, 0.95, 1.07))
}

/// Which way the clip it carries points, when the magnet has turned it: the way on the floor, and how far it is turned
/// (0 to 1).
pub(super) fn carried(runs: &[Run], t: f64, me: W2) -> Option<(W2, f64)> {
    let r = at_t(runs, t)?;
    r.clang.filter(|c| t >= c.0)?;
    if t >= r.over() {
        return None;
    }
    let to = [r.mag[0] - me[0], r.mag[1] - me[1]];
    let n = dmath::hypot(to[0], to[1]).max(1e-6);
    Some(([to[0] / n, to[1] / n], ss(r.tb(DRAG0 - 0.55), r.tb(DRAG0 - 0.05), t)))
}

// ------------------------------------------------------------------ the floor

/// The carton's shadow, the fighter's skid marks and dust as it is dragged.
pub(super) fn floor(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    if let Some((c, _, near)) = carton(r, t, f.fs[1 - k].p) {
        let q = px(f.cam, c, 0.0);
        shadow(arr, q, 25.0 + 8.0 * near, 17.0 + 5.0 * near, 0.2 + 0.3 * near);
    }
    let Some((td, from, to)) = r.drag.filter(|d| t >= d.0) else {
        return;
    };
    let fade = 1.0 - ss(0.0, 0.8, t - r.over());
    if fade <= 0.0 {
        return;
    }
    let me = f.fs[k].p;
    let d = [to[0] - from[0], to[1] - from[1]];
    let n = dmath::hypot(d[0], d[1]).max(1e-6);
    let side = [-d[1] / n, d[0] / n];
    for s in [-0.2, 0.2] {
        let p = |q: W2| px(f.cam, [q[0] + side[0] * s, q[1] + side[1] * s], 0.0);
        line(arr, p(from), p(me), 2.6, INK, 0.5 * fade);
    }
    if r.clonk.is_none_or(|c| t < c.0) {
        for i in 0..8u64 {
            let a = ((t - td) / 0.28 + i as f64 / 8.0).rem_euclid(1.0);
            let s = i * 13 + ((t - td) / 0.28 + i as f64 / 8.0) as u64 * 5;
            let q = [
                me[0] - d[0] / n * (0.5 - 0.9 * a) + side[0] * 1.1 * (rnd(s, 1) - 0.5),
                me[1] - d[1] / n * (0.5 - 0.9 * a) + side[1] * 1.1 * (rnd(s, 1) - 0.5),
            ];
            puff(
                arr,
                px(f.cam, q, 0.1 + 0.5 * a),
                (3.0 + 4.0 * rnd(s, 2)) * (1.0 - a * a),
                1.0 - 0.5 * a,
            );
        }
    }
}

/// The carton at `t`: over which spot, how far it is tipped (radians), and how near it is to pouring (0 to 1).
fn carton(r: &Run, t: f64, foe: W2) -> Option<(W2, f64, f64)> {
    let b = (t - r.t0) / r.beat;
    if !(0.0..LEAVE).contains(&b) || r.end.is_some_and(|te| t >= te) {
        return None;
    }
    let c = match r.lock.filter(|l| t >= l.0) {
        Some((tl, c)) => lerp2(foe, c, ss(0.0, 0.08, t - tl)),
        None => foe,
    };
    let c = r.boxed.filter(|x| t >= x.0).map_or(c, |x| x.1);
    Some((c, 2.5 * ss(TIP, BOX - 0.05, b), ss(0.0, BOX, b)))
}

// ------------------------------------------------------------------ the magnet and the carton

/// The carton's front.
fn front() -> &'static Sheet {
    static S: OnceLock<Sheet> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = Sheet::new(54, 40, [86.0, 118.0, 190.0], 1.0);
        s.frame(0, 0, 54, 40, 2, INK, 1.0);
        s.rect(2, 2, 52, 4, [138.0, 170.0, 232.0], 1.0);
        s.rect(2, 34, 52, 38, [54.0, 76.0, 142.0], 1.0);
        s.rect(5, 9, 49, 31, PAPER_LIGHT, 1.0);
        s.frame(5, 9, 49, 31, 1, INK, 1.0);
        s.text_mid("CLIPS", 13, 1, INK, 1.0);
        s.rect(9, 23, 45, 24, RED[1], 1.0);
        s.rect(9, 26, 45, 27, RED[1], 1.0);
        s
    })
}

/// The sign on the magnet.
fn sign() -> &'static Sheet {
    static S: OnceLock<Sheet> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = Sheet::new(51, 15, PAPER_LIGHT, 1.0);
        s.frame(0, 0, 51, 15, 1, INK, 1.0);
        s.rect(1, 12, 50, 14, PAPER, 1.0);
        s.text_mid("MEETING", 4, 1, INK, 1.0);
        s
    })
}

/// A pixel of the horseshoe whose ends are at `tip` and point along `d`: how far from the middle of its bar, the way
/// from there, and how far back from the ends it is.
fn horseshoe(tip: P2, d: P2, reach: f64, mut each: impl FnMut(i64, i64, f64, P2, f64)) {
    let n = (-d.1, d.0);
    let r = LONG + ARM + reach + 2.0;
    for y in (tip.1 - r).floor().max(0.0) as i64..=(tip.1 + r).ceil() as i64 {
        for x in (tip.0 - r).floor().max(0.0) as i64..=(tip.0 + r).ceil() as i64 {
            let (dx, dy) = (x as f64 + 0.5 - tip.0, y as f64 + 0.5 - tip.1);
            let (u, v) = (-(dx * d.0 + dy * d.1), dx * n.0 + dy * n.1);
            // from the bar's middle line: (along, across)
            let e = if u > LONG {
                let (a, b) = (u - LONG, v);
                let l = dmath::hypot(a, b).max(1e-6);
                (a - a / l * ARM, b - b / l * ARM)
            } else {
                ((u).min(0.0), v - ARM.copysign(v))
            };
            let far = if u < 0.0 { reach + 1.0 } else { dmath::hypot(e.0, e.1) };
            let far = if u < 0.0 && -u <= reach - HALF && e.1.abs() <= HALF {
                HALF - u
            } else {
                far
            };
            if far <= reach {
                each(x, y, far, (-(e.0 * d.0) + e.1 * n.0, -(e.0 * d.1) + e.1 * n.1), u);
            }
        }
    }
}

/// The magnet, its pull, its sign and the clips that stick to it.
pub(super) fn magnet(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, clips: &Clips) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    if r.there(t) <= 0.01 {
        return;
    }
    let (tip, d) = r.ends(f);
    // its thickness, its outline, then its face
    let deep = (tip.0, tip.1 + 7.0);
    horseshoe(deep, d, HALF + 2.2, |x, y, _, _, _| put(arr, x, y, INK, 1.0));
    horseshoe(tip, d, HALF + 2.2, |x, y, _, _, _| put(arr, x, y, INK, 1.0));
    for i in (1..=6).rev() {
        horseshoe((tip.0, tip.1 + f64::from(i)), d, HALF, |x, y, _, _, u| {
            let c = if u < TIP_LEN { STEEL[3] } else { RED[3] };
            put(arr, x, y, c, 1.0);
        });
    }
    horseshoe(tip, d, HALF, |x, y, far, e, u| {
        let tones = if u < TIP_LEN { STEEL } else { RED };
        let s = -(0.5 * e.0 + 0.866 * e.1) / HALF;
        // a flat face with a rounded rim, and a long shine on it
        let col = if (TIP_LEN - 1.2..TIP_LEN + 0.6).contains(&u) {
            INK
        } else if far > 0.72 * HALF {
            if s > 0.25 {
                tones[0]
            } else if s > -0.4 {
                tones[1]
            } else {
                tones[2]
            }
        } else if (0.3..0.52).contains(&s) {
            tones[0]
        } else {
            tones[1]
        };
        put(arr, x, y, col, 1.0);
    });
    // the sign on its bend, upright
    let back = (tip.0 - d.0 * (LONG + ARM + 2.0), tip.1 - d.1 * (LONG + ARM + 2.0));
    sign().draw(arr, (back.0.clamp(30.0, 330.0), back.1), (1.0, 1.0), 0.0, 1.0);
    if r.pulls(t) && r.clang.is_none_or(|c| t < c.0) {
        pull(arr, tip, d, t);
    }
    stuck(r, arr, f, clips);
}

/// The magnet's pull: bent lines that run into its ends.
fn pull(arr: &mut Img<f32>, tip: P2, d: P2, t: f64) {
    let n = (-d.1, d.0);
    for j in 0..4 {
        let u = (t / 0.42 + f64::from(j) / 4.0).rem_euclid(1.0);
        let far = lerp(76.0, 8.0, u);
        let half = 15.0 + 0.3 * far;
        let a = ss(0.0, 0.25, u) * (1.0 - ss(0.85, 1.0, u));
        let p = |v: f64| {
            let bow = 0.42 * half * (1.0 - v * v);
            (
                tip.0 + d.0 * (far + bow) + n.0 * half * v,
                tip.1 + d.1 * (far + bow) + n.1 * half * v,
            )
        };
        for (w, col, k) in [(3.6, INK, 0.4), (1.8, WHITE, 0.95)] {
            for i in 0..8 {
                let v = f64::from(i) / 4.0 - 1.0;
                line(arr, p(v), p(v + 0.25), w, col, a * k);
            }
        }
    }
}

/// The clips of the floor and of the enemy's chain that fly after it and stick round it.
fn stuck(r: &Run, arr: &mut Img<f32>, f: &FrameCtx<'_>, clips: &Clips) {
    let t = f.t;
    let Some((tp, _)) = r.point.filter(|p| t >= p.0) else {
        return;
    };
    let (tip, d) = r.ends(f);
    let clang = r.clang.filter(|c| t >= c.0);
    let te = r.over();
    let fall = if t >= te { (t - te) / 0.3 } else { 0.0 };
    if fall >= 1.0 {
        return;
    }
    let has = clang.is_some_and(|c| c.3);
    // where clip `i` sticks: on the outside of the ends and round the enemy's far side, clear of its number
    let place = |i: usize| {
        let mid = if has {
            (tip.0 + d.0 * 24.0, tip.1 + d.1 * 24.0 - 3.0)
        } else {
            tip
        };
        let g = [2.0, -2.0, 1.45, -1.45, 2.6, -2.6, 0.95, -0.95][i % 8];
        let base = dmath::atan2(d.1, d.0) + g;
        let u = (dmath::cos(base), dmath::sin(base));
        let far = if has { 36.0 } else { 24.0 };
        ((mid.0 + u.0 * far, mid.1 + u.1 * far), base)
    };
    let mut i = 0;
    if let Some((.., n, _)) = clang {
        for j in 0..n {
            let (c, th) = place(i);
            draw_stuck(arr, c, th, j % 2 == 1, fall, i);
            i += 1;
        }
    }
    let flown = clips
        .loose
        .iter()
        .filter(|l| l.gone.is_some_and(|g| g.1 == 2 && (g.0 - tp).abs() < 0.02));
    for (j, l) in flown.enumerate() {
        if i >= STUCK {
            break;
        }
        // it holds on for a moment, then flies after the enemy, faster and faster
        let go = r.tb(POINT + 1.0 + 0.16 * j as f64);
        let u = ((t - go) / (0.85 * r.beat)).max(0.0);
        let (q, th) = clips.crawl(l, t.min(go));
        let from = px(f.cam, q, 0.05);
        if u >= 1.0 && clang.is_some() {
            let (c, th) = place(i);
            draw_stuck(arr, c, th, l.red, fall, i);
        } else {
            let (to, _) = place(i);
            let v = (u * u).min(1.0);
            let mut c = lerp_p(from, to, v);
            c.1 -= 26.0 * dmath::sin(PI * v);
            let th = if u > 0.0 {
                dmath::atan2(to.1 - from.1, to.0 - from.0)
            } else {
                th
            };
            let clip = Clip::new(c, th, l.red);
            if u <= 0.0 {
                clip.shadow(arr, 3.0);
            } else {
                let b = (c.0 - 34.0 * v * dmath::cos(th), c.1 - 34.0 * v * dmath::sin(th));
                line(arr, b, c, 1.6, WHITE, 0.6);
            }
            clip.draw(arr);
        }
        i += 1;
    }
}

/// A clip that sticks to the magnet, or falls off it.
fn draw_stuck(arr: &mut Img<f32>, c: P2, th: f64, red: bool, fall: f64, i: usize) {
    let mut clip = Clip::new(
        (c.0, c.1 + 34.0 * fall * fall),
        th + 2.0 * fall * if i.is_multiple_of(2) { 1.0 } else { -1.0 },
        red,
    );
    clip.a = 1.0 - ss(0.6, 1.0, fall);
    clip.mirror = i % 2 == 1;
    clip.draw(arr);
}

// ------------------------------------------------------------------ over everything

/// The clips that leap off the floor at an enemy the box missed: a high arc, over and over, onto its rim.
fn leapers(r: &Run, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, clips: &Clips) {
    let t = f.t;
    let t0 = r.tb(LEAP);
    if t < t0 || r.point.is_some_and(|p| t >= p.0) || t >= r.over() {
        return;
    }
    let flown = clips
        .loose
        .iter()
        .filter(|l| l.gone.is_some_and(|g| g.1 == 4 && (g.0 - t0).abs() < 0.05));
    let foe = &f.fs[1 - k];
    let to = [r.mag[0] - foe.p[0], r.mag[1] - foe.p[1]];
    let n = dmath::hypot(to[0], to[1]).max(1e-6);
    let rim = [foe.p[0] + to[0] / n * (R + 0.2), foe.p[1] + to[1] / n * (R + 0.2)];
    for (i, l) in flown.enumerate() {
        let u = ((t - t0) / ((POINT - LEAP) * r.beat)).clamp(0.0, 1.0);
        let (q, th) = clips.crawl(l, t0);
        let at = |u: f64| {
            let u = u.max(0.0);
            px(
                f.cam,
                lerp2(q, rim, u),
                0.05 + (3.2 + 0.7 * i as f64) * u * (1.0 - u) + R * u,
            )
        };
        let (a, c) = (at(u - 0.22), at(u));
        line(arr, a, c, 2.0, WHITE, 0.8 * (1.0 - u * u));
        let clip = Clip::new(c, th + (1.0 - u) * 9.0 * if i % 2 == 0 { 1.0 } else { -1.0 }, l.red);
        clip.shadow(arr, 6.0 + 40.0 * u * (1.0 - u));
        clip.draw(arr);
    }
}

/// The carton and what it pours, and the two blows.
pub(super) fn over(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, clips: &Clips) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    let b = (t - r.t0) / r.beat;
    leapers(r, arr, f, k, clips);
    if let Some((c, tip, _)) = carton(r, t, f.fs[1 - k].p) {
        // the clips it pours
        for i in 0..14u64 {
            let t1 = BOX + 0.02 * i as f64 - 0.06;
            let u = (b - (t1 - 0.42)) / 0.42;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let g = TAU * rnd(i, 3);
            let far = 0.75 * rnd(i, 4) * u;
            let d = dirv(g);
            let q = [c[0] + d[0] * far, c[1] + d[1] * far];
            let mut p = Clip::new(
                px(f.cam, q, (CARTON_H - 0.6) * (1.0 - u * u)),
                g + 7.0 * u * (rnd(i, 5) - 0.5),
                i % 3 == 0,
            );
            p.len = 31.0;
            p.wide = 15.0;
            p.wire = 1.3;
            p.draw(arr);
        }
        let come = 1.0 - ss(0.0, COME, b);
        let go = ss(BOX + 0.18, LEAVE, b);
        let mut q = px(f.cam, c, CARTON_H);
        q.1 -= 150.0 * come * come + 150.0 * go * go;
        q.1 = q.1.max(-60.0);
        // it shakes the last ones out
        let shake = if (BOX - 0.05..BOX + 0.3).contains(&b) {
            2.5 * dmath::sin(t * 75.0)
        } else {
            0.0
        };
        carton_box(arr, (q.0, q.1 + shake), tip);
    }
    if let Some((tc, c, _, has)) = r.clang.filter(|c| t >= c.0) {
        let a = t - tc;
        let q = px(f.cam, c, R);
        if a < 0.26 {
            let far = if has { 84.0 } else { 52.0 };
            star(arr, q, 30.0, far, 15, a / 0.26, (tc * 60.0) as u64, WHITE);
        }
    }
    if let Some((tk, c)) = r.clonk.filter(|c| t >= c.0) {
        let a = t - tk;
        let q = px(f.cam, [c[0] - r.into[0] * 0.55, c[1] - r.into[1] * 0.55], R);
        if a < 0.22 {
            star(arr, q, 14.0, 46.0, 9, a / 0.22, (tk * 60.0) as u64, WHITE);
        }
    }
}

/// CLANG! and CLONK, over the ropes, clear of both balls.
pub(super) fn words(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    let mut say = |t0: f64, s: &str, at: P2, sc: i64, tilt: f64, col| {
        let a = t - t0;
        if (0.0..WORD_LIFE).contains(&a) {
            let big = if a < 0.1 { lerp(1.7, 1.0, a / 0.1) } else { 1.0 };
            word(arr, s, at, sc, tilt, big, col, 1.0 - ss(0.8, 1.0, a / WORD_LIFE));
        }
    };
    if let Some((tc, c, _, true)) = r.clang {
        let q = px(f.cam, c, 0.0);
        // on the ring's side of it, clear of where the fighter stood
        let me = px(f.cam, r.drag.map_or(f.fs[k].p, |d| d.1), R);
        let s = r.side();
        let spots = [
            (56.0 * s, 58.0),
            (124.0 * s, 30.0),
            (124.0 * s, 74.0),
            (-10.0 * s, 74.0),
            (112.0 * s, -8.0),
            (40.0 * s, 104.0),
        ]
        .map(|(x, y)| (q.0 + x, q.1 + y));
        say(
            tc,
            "CLANG!",
            clear_spot(&spots, (58.0, 14.0), &[me]),
            3,
            0.08 * s,
            [STEEL[1], STEEL[2]],
        );
    }
    // (it goes with the magnet)
    if let Some((tk, _)) = r.clonk.filter(|_| t < r.over() + 0.1) {
        let q = px(f.cam, f.fs[k].p, 0.0);
        say(
            tk,
            "CLONK",
            (q.0 + 30.0 * r.side(), q.1 + 40.0),
            2,
            -0.1 * r.side(),
            [[255.0, 208.0, 244.0], [232.0, 160.0, 214.0]],
        );
    }
}

impl Run {
    /// Towards which side of the picture the ring lies from the magnet.
    fn side(&self) -> f64 {
        if self.into[0] > self.into[1] { 1.0 } else { -1.0 }
    }
}

/// The carton, tipped by `th`, its lid open.
fn carton_box(arr: &mut Img<f32>, c: P2, th: f64) {
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let at = |x: f64, y: f64| (c.0 + x * co - y * si, c.1 + x * si + y * co);
    // its open top: the inside, the flap behind it
    let flap = [at(-27.0, -20.0), at(-22.0, -34.0), at(22.0, -34.0), at(27.0, -20.0)];
    edge(arr, &flap, 3.0, INK, 1.0);
    fill(arr, &flap, [120.0, 152.0, 218.0], 1.0);
    let hole = [at(-25.0, -20.0), at(-21.0, -26.0), at(21.0, -26.0), at(25.0, -20.0)];
    fill(arr, &hole, [30.0, 34.0, 62.0], 1.0);
    front().draw(arr, c, (1.0, 1.0), th, 1.0);
    // the red clip on it, whichever way it hangs
    let mut p = Clip::new(at(0.0, 14.0), th, true);
    p.len = 26.0;
    p.wide = 12.0;
    p.wire = 1.2;
    p.draw(arr);
}

/// Whether the magnet is there at all at `t`.
pub(super) fn shows(runs: &[Run], t: f64) -> bool {
    at_t(runs, t).is_some_and(|r| r.there(t) > 0.01)
}

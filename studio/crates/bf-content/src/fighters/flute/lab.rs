//! FLUTE's rework try-outs in the bold picture: what the engine's workbench (`bf_sim::brain::flute`) sends, drawn
//! with the Flute's own cobras and wicker so each idea of its page looks as it would in the app. It goes with the
//! workbench once the picks are built.
//!
//! The cobras themselves are the look's own (the try-outs move and strike the striker's baskets). Here: the rear
//! and its lane, venom, spit and darts, thrown baskets, the coil, the bodyguard, the hatchlings, the four corners,
//! the dance's ring, the charm, the conga line, the daze, the needle and the great serpent's body.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::{FluteLook, SCALE_DK, SILVER, SILVER_HI, WICKER, WICKER_DK, WICKER_HI};

pub(super) type P2 = (f64, f64);
pub(super) type W2 = [f64; 2];

/// How far back the try-outs' events are looked for, in seconds.
const BACK: f64 = 9.0;
pub(super) const RED: V3 = [255.0, 78.0, 60.0];
const VENOM: V3 = [128.0, 236.0, 84.0];
const VENOM_DK: V3 = [44.0, 130.0, 40.0];
pub(super) const CHARM: V3 = [120.0, 250.0, 214.0];

/// The fighter's events of the last `back` seconds.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

pub(super) fn on_ball(drawn: &[DrawnBall], q: P2) -> bool {
    drawn
        .iter()
        .any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp * 0.96)
}

/// A line that lies on the floor: it is not drawn across the balls standing on it.
pub(super) fn floor_line(img: &mut Pic, drawn: &[DrawnBall], pts: &[P2], w: f64, col: V3, a: f64, ink: bool) {
    let mut run: Vec<P2> = Vec::new();
    let mut put = |run: &mut Vec<P2>| {
        if run.len() > 1 {
            if ink {
                px::ink_polyline(img, run, w, col, a);
            } else {
                px::polyline(img, run, w, col, a);
            }
        }
        run.clear();
    };
    for pair in pts.windows(2) {
        for i in 0..4 {
            let w0 = f64::from(i) / 4.0;
            let q = (
                pair[0].0 + (pair[1].0 - pair[0].0) * w0,
                pair[0].1 + (pair[1].1 - pair[0].1) * w0,
            );
            if on_ball(drawn, q) {
                put(&mut run);
            } else {
                run.push(q);
            }
        }
    }
    if let Some(&last) = pts.last()
        && !on_ball(drawn, last)
    {
        run.push(last);
    }
    put(&mut run);
}

pub(super) fn fl(cam: &Cam, p: W2) -> P2 {
    bold::at(cam, p[0], p[1], 0.02)
}

pub(super) fn lerp(a: W2, b: W2, s: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]
}

fn dist(a: W2, b: W2) -> f64 {
    dmath::hypot(a[0] - b[0], a[1] - b[1])
}

/// A flat ring of radius `r` round `c` on the floor, on the screen, from angle `a0` round to `a1`.
pub(super) fn world_arc(cam: &Cam, c: W2, r: f64, a0: f64, a1: f64, n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            fl(cam, [c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a)])
        })
        .collect()
}

/// A lane on the floor from `a` along the angle `aim`, `len` long and `half` to either side, with an arrowhead:
/// where something will strike.
#[allow(clippy::too_many_arguments)]
pub(super) fn lane(
    img: &mut Pic,
    drawn: &[DrawnBall],
    cam: &Cam,
    a: W2,
    aim: f64,
    len: f64,
    half: f64,
    u: f64,
    t: f64,
    col: V3,
) {
    let (c, s) = (dmath::cos(aim), dmath::sin(aim));
    let at = |along: f64, side: f64| fl(cam, [a[0] + c * along - s * side, a[1] + s * along + c * side]);
    let alpha = 0.45 + 0.55 * u;
    for side in [-half, half] {
        floor_line(
            img,
            drawn,
            &[at(0.25, side), at(len - 0.2, side)],
            2.0,
            col,
            alpha,
            true,
        );
    }
    // dashes run down the middle toward the tip
    let n = (len / 0.34) as i64;
    for i in 0..n {
        let s0 = ((i as f64 + (t * 5.0).fract()) * 0.34).min(len - 0.25);
        let s1 = (s0 + 0.16).min(len - 0.2);
        if s0 > 0.3 && s1 > s0 {
            floor_line(
                img,
                drawn,
                &[at(s0, 0.0), at(s1, 0.0)],
                2.0,
                bold::WHITE,
                alpha * 0.85,
                false,
            );
        }
    }
    let tip = [at(len, 0.0), at(len - 0.3, half + 0.1), at(len - 0.3, -half - 0.1)];
    if !on_ball(drawn, tip[0]) {
        px::ink_poly(img, &tip, col, alpha);
    }
}

/// A small outlined star burst at `c`.
pub(super) fn spark(img: &mut Pic, c: P2, r: f64, age: f64, life: f64, col: V3) {
    let u = age / life;
    if (0.0..1.0).contains(&u) {
        px::ink_star(
            img,
            c,
            r * (0.5 + 0.9 * bold::ease_out(u)),
            r * 0.35,
            6,
            age * 9.0,
            col,
            1.0 - u * u,
        );
    }
}

/// A banded snake lying on the floor along `pts` (head first), `w` pixels thick at the head and thinner at the tail.
fn body(img: &mut Pic, drawn: &[DrawnBall], pts: &[P2], w: f64) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let width = |j: usize| (w * (1.0 - 0.6 * j as f64 / n as f64)).max(2.0);
    for j in 0..n - 1 {
        floor_line(img, drawn, &pts[j..j + 2], width(j) + 2.5, bold::INK, 1.0, false);
    }
    for j in 0..n - 1 {
        let col = if (j / 2) % 2 == 0 {
            SILVER
        } else {
            SCALE_DK.map(|v| v * 1.45)
        };
        floor_line(img, drawn, &pts[j..j + 2], width(j), col, 1.0, false);
    }
}

impl FluteLook {
    /// Reads what the try-outs sent that changes how the baskets and cobras themselves are drawn.
    pub(super) fn lab_setup(&mut self, p: &PictureCtx, k: usize) {
        self.sizes.clear();
        self.rears.clear();
        self.guard = false;
        self.serpent = None;
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "fx_size" => {
                    self.sizes.insert(e.i(3), e.f(4));
                }
                "fx_rear" => self.rears.entry(e.i(3)).or_default().push((e.t, e.f(4))),
                "fx_basket_gone" => {
                    if let Some(slot) = self.baskets.iter_mut().find(|(id, _)| *id == e.i(3)) {
                        slot.1.t_gone = e.t;
                    }
                }
                "fx_guard_tell" | "guard" => self.guard = true,
                "serpent" => self.serpent = Some(e.i(3)),
                _ => {}
            }
        }
    }

    /// How far a cobra's rear is, 0 to 1, when a try-out has reared it.
    pub(super) fn rear_k(&self, bid: i64, t: f64) -> f64 {
        self.rears
            .get(&bid)
            .and_then(|v| v.iter().rev().find(|q| q.0 <= t && t < q.0 + q.1))
            .map_or(0.0, |q| ((t - q.0) / q.1.max(1e-6)).clamp(0.0, 1.0))
    }

    /// How much bigger than a cobra this one is drawn.
    pub(super) fn size_of(&self, bid: i64) -> f64 {
        self.sizes.get(&bid).copied().unwrap_or(1.0)
    }

    /// The needle: the ball is half its size while PICCOLO lasts.
    pub(super) fn lab_state(&self, p: &PictureCtx, st: &mut BallState, t: f64) {
        let mut small: f64 = 0.0;
        for e in recent(p, self.k, t, 12.0) {
            match e.kind.as_str() {
                "piccolo" => small = ((t - e.t) / 0.15).min(1.0),
                "fx_piccolo_end" => small = (1.0 - (t - e.t) / 0.15).max(0.0),
                _ => {}
            }
        }
        if small > 0.0 {
            st.scale *= 1.0 - 0.45 * small;
        }
    }

    /// The try-outs' marks in the floor's own light.
    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko));
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_toss" => {
                    // the thrown basket's shadow, and the spot it will land on
                    let s = age / e.f(7).max(1e-6);
                    if (0.0..1.0).contains(&s) {
                        let at = lerp([e.f(3), e.f(4)], [e.f(5), e.f(6)], s);
                        floor::shade(ic, c, at[0], at[1], 0.3, 0.3 + 0.25 * (2.0 * s - 1.0).abs());
                        floor::shade(ic, c, e.f(5), e.f(6), 0.42, 0.22 * s);
                    }
                }
                "king" => {
                    // the floor is broken where the king came up
                    let left = e.f(4) - age;
                    if left > 0.0 {
                        let k_in = (age / 0.2).min(1.0) * (left * 3.0).min(1.0);
                        floor::shade(ic, c, e.f(5), e.f(6), 0.95, 0.5 * k_in);
                        floor::shade(ic, c, e.f(5), e.f(6), 0.6, 0.35 * k_in);
                    }
                }
                "glob_hit" | "glob_out" if age < 1.6 && self.spit_ids.contains(&e.i(3)) => {
                    // a puddle where the venom came down
                    floor::shade(ic, c, e.f(4), e.f(5), 0.26, 0.4 * (1.0 - age / 1.6));
                }
                _ => {}
            }
        }
    }

    /// The try-outs on the finished picture.
    pub(super) fn lab_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let beat = self.beat;
        let me_w = p.run.p(p.sim_i(t), k);
        let foe_w = p.run.p(p.sim_i(t), 1 - k);
        let me = drawn.iter().find(|d| d.k == k);
        let foe = drawn.iter().find(|d| d.k != k);
        let col = p.col[k];
        let spot = |bid: i64| self.cobra_spot(p, f.i, bid);
        // ---- the great serpent's body, on the floor behind its head
        if let Some(id) = self.serpent
            && let Some(head) = spot(id)
        {
            let mut pts = vec![head];
            let mut left = 3.0;
            let mut i = f.i;
            while left > 0.0 && i > 0 {
                i = i.saturating_sub(2);
                let Some(q) = self.cobra_spot(p, i, id) else { break };
                let last = *pts.last().unwrap_or(&head);
                let d = dist(q, last);
                if d > 0.06 {
                    left -= d;
                    pts.push(q);
                }
                if f.i - i > 600 {
                    break;
                }
            }
            if pts.len() > 2 {
                // it weaves as it goes
                let n = pts.len();
                let wavy: Vec<P2> = pts
                    .iter()
                    .enumerate()
                    .map(|(j, q)| {
                        let nx = pts[(j + 1).min(n - 1)];
                        let pv = pts[j.saturating_sub(1)];
                        let (dx, dz) = (nx[0] - pv[0], nx[1] - pv[1]);
                        let m = dmath::hypot(dx, dz).max(1e-6);
                        let s = j as f64 / n as f64;
                        let wv = 0.13 * dmath::sin(j as f64 * 0.55 - t * 6.0) * (s * 6.0).min(1.0);
                        fl(cam, [q[0] - dz / m * wv, q[1] + dx / m * wv])
                    })
                    .collect();
                body(img, drawn, &wavy, 0.26 * bold::px_per_unit(cam, head[0], head[1], 0.0));
            }
        }
        // ---- which globs have ended, and when
        let mut ended: Vec<(i64, f64)> = Vec::new();
        for e in recent(p, k, t, 3.0) {
            if matches!(e.kind.as_str(), "glob_hit" | "glob_out") {
                ended.push((e.i(3), e.t));
            }
        }
        let live = |gid: i64| !ended.iter().any(|g| g.0 == gid);
        // ---- venom in the enemy
        let mut doses = 0;
        let mut corners: Vec<W2> = Vec::new();
        let mut corners_t: Option<f64> = None;
        let mut corners_end = 0.0;
        let mut brood: Vec<&Event> = Vec::new();
        let mut brood_on = false;
        let mut dance: Option<(f64, f64, f64)> = None;
        let mut dance_strike: Option<f64> = None;
        let mut charm: Option<(f64, f64)> = None;
        let mut conga: Option<(f64, f64)> = None;
        let mut locked: Vec<i64> = Vec::new();
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_venom" => doses = e.i(3),
                "fx_aim" => {
                    locked.push(e.i(3));
                    let secs = e.f(8);
                    if age < secs + 0.14 && self.vis.strike == 0 {
                        let u = (age / secs.max(1e-6)).min(1.0);
                        let a = [e.f(4), e.f(5)];
                        lane(img, drawn, cam, a, e.f(6), e.f(7), e.f(9).max(0.16), u, t, RED);
                        if age >= secs {
                            // the strike itself: a white slash down the lane
                            let to = [a[0] + dmath::cos(e.f(6)) * e.f(7), a[1] + dmath::sin(e.f(6)) * e.f(7)];
                            let w = 5.0 * (1.0 - (age - secs) / 0.14);
                            px::line(
                                img,
                                bold::at(cam, a[0], a[1], 0.5),
                                bold::at(cam, to[0], to[1], 0.5),
                                w,
                                bold::WHITE,
                                0.9,
                            );
                        }
                    }
                }
                "fx_bite" if age < 0.3 && self.vis.strike == 0 => {
                    let c = bold::at(cam, e.f(5), e.f(6), 0.5);
                    if e.i(4) == 1 {
                        spark(img, c, 9.0, age, 0.22, bold::WHITE);
                        px::chips(img, c, age, 0.3, 7, 20.0, (e.t * 1000.0) as u64, RED);
                    } else {
                        px::chips(
                            img,
                            fl(cam, [e.f(5), e.f(6)]),
                            age,
                            0.3,
                            5,
                            12.0,
                            (e.t * 1000.0) as u64,
                            bold::pale(col),
                        );
                    }
                }
                "fx_spit_tell" => {
                    let secs = e.f(4);
                    if age < secs
                        && let Some(q) = spot(e.i(3))
                    {
                        let c = bold::at(cam, q[0], q[1], 1.25);
                        px::ink_disc(img, c, 1.5 + 3.5 * age / secs, VENOM, 1.0);
                    }
                }
                "spit" if live(e.i(3)) || ended.iter().any(|g| g.0 == e.i(3) && g.1 > t) => {
                    let q = [e.f(4) + e.f(6) * e.f(8) * age, e.f(5) + e.f(7) * e.f(8) * age];
                    let y = (1.2 - 2.0 * age).max(0.45);
                    let c = bold::at(cam, q[0], q[1], y);
                    for j in 1..4 {
                        let b = f64::from(j) * 0.05;
                        let qb = [q[0] - e.f(6) * e.f(8) * b, q[1] - e.f(7) * e.f(8) * b];
                        if age > b {
                            px::ink_disc(
                                img,
                                bold::at(cam, qb[0], qb[1], y + 0.02),
                                3.2 - 0.7 * f64::from(j),
                                VENOM_DK,
                                0.9,
                            );
                        }
                    }
                    px::ink_disc(img, c, 4.6, VENOM, 1.0);
                    px::disc(img, (c.0 - 1.4, c.1 - 1.4), 1.4, bold::WHITE, 0.9);
                }
                "dart" if live(e.i(3)) && self.vis.pipe == 0 => {
                    let sp = e.f(8);
                    let q = [e.f(4) + e.f(6) * sp * age, e.f(5) + e.f(7) * sp * age];
                    let back = (age * sp).min(0.5);
                    let tail = [q[0] - e.f(6) * back, q[1] - e.f(7) * back];
                    let (a, b) = (bold::at(cam, q[0], q[1], 0.55), bold::at(cam, tail[0], tail[1], 0.55));
                    px::line(img, b, a, 5.0, bold::INK, 0.9);
                    px::line(img, b, a, 2.6, bold::light(col), 1.0);
                    px::line(img, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0), a, 1.4, bold::WHITE, 1.0);
                    px::disc(img, b, 2.4, RED, 1.0);
                    if age < 0.07
                        && let Some(d) = me
                    {
                        // the puff at the mouthpiece, and a note for every dart
                        px::ring(
                            img,
                            bold::at(cam, e.f(4), e.f(5), 0.55),
                            3.0 + 60.0 * age,
                            2.0,
                            bold::WHITE,
                            0.8,
                        );
                        let side = if e.i(9) % 2 == 0 { -1.0 } else { 1.0 };
                        px::note(
                            img,
                            (d.s.0 + side * d.rp * 0.9, d.s.1 - d.rp * 1.3),
                            bold::light(col),
                            1.0,
                        );
                    }
                }
                "glob_hit" if age < 0.28 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.5);
                    let venom = self.spit_ids.contains(&e.i(3));
                    spark(
                        img,
                        c,
                        if venom { 10.0 } else { 6.0 },
                        age,
                        0.2,
                        if venom { VENOM } else { bold::WHITE },
                    );
                    px::chips(
                        img,
                        c,
                        age,
                        0.28,
                        if venom { 8 } else { 3 },
                        16.0,
                        (e.t * 1000.0) as u64 + e.i(3) as u64,
                        if venom { VENOM } else { bold::GOLD },
                    );
                }
                "glob_out" if age < 0.3 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.4);
                    let venom = self.spit_ids.contains(&e.i(3));
                    px::chips(
                        img,
                        c,
                        age,
                        0.3,
                        if venom { 6 } else { 2 },
                        12.0,
                        (e.t * 1000.0) as u64 + e.i(3) as u64,
                        if venom { VENOM } else { bold::pale(col) },
                    );
                }
                "blowpipe" if age < e.f(3) => {
                    // it breathes in: air runs to the mouthpiece
                    if let Some(d) = me {
                        let u = age / e.f(3).max(1e-6);
                        for j in 0..7 {
                            let a = f64::from(j) * TAU / 7.0 + 0.4;
                            let (r0, r1) = (d.rp * (3.0 - 1.6 * u), d.rp * (2.2 - 1.1 * u));
                            let (ca, sa) = (dmath::cos(a), dmath::sin(a));
                            px::line(
                                img,
                                (d.s.0 + ca * r0, d.s.1 + sa * r0),
                                (d.s.0 + ca * r1, d.s.1 + sa * r1),
                                2.0,
                                bold::WHITE,
                                0.3 + 0.6 * u,
                            );
                        }
                    }
                }
                "fx_toss" if self.vis.toss == 0 => {
                    let s = age / e.f(7).max(1e-6);
                    if (0.0..1.0).contains(&s) {
                        let at = lerp([e.f(3), e.f(4)], [e.f(5), e.f(6)], s);
                        let y = 0.3 + 2.4 * 4.0 * s * (1.0 - s);
                        let c = bold::at(cam, at[0], at[1], y);
                        let rp = 0.34 * bold::px_per_unit(cam, at[0], at[1], y);
                        px::ink_disc(img, c, rp, WICKER, 1.0);
                        let spin = age * 14.0;
                        for j in 0..3 {
                            let a = spin + f64::from(j) * PI / 3.0;
                            let (ca, sa) = (dmath::cos(a) * rp * 0.92, dmath::sin(a) * rp * 0.92);
                            px::line(img, (c.0 - ca, c.1 - sa), (c.0 + ca, c.1 + sa), 1.6, WICKER_DK, 0.9);
                        }
                        px::disc(img, (c.0 - rp * 0.3, c.1 - rp * 0.35), rp * 0.28, WICKER_HI, 0.9);
                        // where it will land
                        let ring = world_arc(cam, [e.f(5), e.f(6)], 0.42, t * 4.0, t * 4.0 + TAU * 0.8, 20);
                        floor_line(img, drawn, &ring, 2.0, WICKER_DK, 0.4 + 0.5 * s, true);
                    } else if age - e.f(7) < 0.25 {
                        let c = fl(cam, [e.f(5), e.f(6)]);
                        px::chips(img, c, age - e.f(7), 0.25, 8, 16.0, (e.t * 1000.0) as u64, WICKER);
                    }
                }
                "coil" => {
                    let secs = e.f(4);
                    if let Some(d) = foe {
                        if age < secs {
                            // three bands of the cobra's body round the ball, pulled tighter, and its neck to them
                            let sq = 1.0 - 0.05 * dmath::sin(age * 24.0).abs();
                            if let Some(q) = spot(e.i(3)) {
                                let from = bold::at(cam, q[0], q[1], 0.5);
                                px::ink_line(img, from, (d.s.0, d.s.1 + d.rp * 0.2), 5.0, SILVER, 1.0);
                            }
                            for j in 0..3 {
                                let off = (f64::from(j) - 1.0) * d.rp * 0.52;
                                let w = d.rp * 1.07 * sq * (1.0 - 0.12 * (f64::from(j) - 1.0).abs());
                                let arc: Vec<P2> = (0..=14)
                                    .map(|i| {
                                        let a = PI * f64::from(i) / 14.0;
                                        (d.s.0 - w * dmath::cos(a), d.s.1 + off + d.rp * 0.2 * dmath::sin(a))
                                    })
                                    .collect();
                                px::ink_polyline(
                                    img,
                                    &arc,
                                    4.5,
                                    if j == 1 { SCALE_DK.map(|v| v * 1.45) } else { SILVER },
                                    1.0,
                                );
                            }
                        } else if age - secs < 0.25 {
                            px::chips(img, d.s, age - secs, 0.25, 9, d.rp * 2.0, (e.t * 1000.0) as u64, SILVER);
                        }
                    }
                }
                "guard" if age < 0.24 && self.vis.guard == 0 => {
                    // the bodyguard darts out of its coil and back
                    if let Some(d) = me {
                        let out = if age < 0.07 {
                            age / 0.07
                        } else {
                            (1.0 - (age - 0.07) / 0.17).max(0.0)
                        };
                        let far = bold::at(
                            cam,
                            me_w[0] + dmath::cos(e.f(3)) * 1.5,
                            me_w[1] + dmath::sin(e.f(3)) * 1.5,
                            0.6,
                        );
                        let top = (d.s.0, d.s.1 - d.rp * 0.8);
                        let head = (top.0 + (far.0 - top.0) * out, top.1 + (far.1 - top.1) * out);
                        px::ink_line(img, top, head, 5.0, SILVER, 1.0);
                        px::ink_disc(img, head, 5.0, SILVER_HI, 1.0);
                        if e.i(4) == 1 {
                            spark(img, far, 11.0, age - 0.05, 0.19, bold::WHITE);
                        }
                    }
                }
                "hatch" => {
                    let wait = e.f(4);
                    let n = e.i(3) as usize;
                    for j in 0..n {
                        let h = [e.f(6 + 2 * j), e.f(7 + 2 * j)];
                        let c = bold::at(cam, h[0], h[1], 0.4);
                        if age < wait {
                            // the baskets rattle before they burst
                            let jig = 2.0 * dmath::sin(age * 90.0 + j as f64);
                            px::ink_ring(img, (c.0 + jig, c.1), 9.0 + 14.0 * age / wait, 2.0, bold::WHITE, 0.8);
                        } else {
                            px::chips(
                                img,
                                c,
                                age - wait,
                                0.4,
                                12,
                                26.0,
                                (e.t * 1000.0) as u64 + j as u64,
                                WICKER_HI,
                            );
                        }
                    }
                    brood_on = true;
                    brood.clear();
                }
                "fx_brood" => brood.push(e),
                "fx_brood_end" => brood_on = false,
                "brood_hit" if age < 0.2 => {
                    spark(img, bold::at(cam, e.f(4), e.f(5), 0.3), 5.0, age, 0.2, RED);
                }
                "corners" => {
                    corners.clear();
                    corners_t = None;
                    corners_end = e.t + e.f(3) + 0.3;
                }
                "corner" => {
                    corners.push([e.f(4), e.f(5)]);
                    if age < 0.34 {
                        // the hop: a streak from where it stood
                        let from = p.run.p(p.sim_i(e.t), k);
                        let to = [e.f(4), e.f(5)];
                        let s = (age / e.f(6).max(1e-6)).min(1.0);
                        let head = lerp(from, to, s);
                        let tail = lerp(from, to, (age / 0.3).min(1.0));
                        let (a, b) = (
                            bold::at(cam, tail[0], tail[1], 0.6),
                            bold::at(cam, head[0], head[1], 0.6),
                        );
                        px::line(img, a, b, 9.0, bold::pale(col), 0.55 * (1.0 - age / 0.34));
                        px::line(img, a, b, 3.5, bold::WHITE, 0.9 * (1.0 - age / 0.34));
                    }
                }
                "corners_strike" => corners_t = Some(e.t),
                "dance" => {
                    dance = Some((e.t, e.f(3), e.f(4)));
                    dance_strike = None;
                }
                "dance_strike" => dance_strike = Some(e.t),
                "fx_dance_end" => dance = None,
                "charm" => charm = Some((e.t, e.f(3))),
                "charm_off" => {
                    charm = None;
                    if age < 0.3
                        && let Some(d) = foe
                    {
                        px::ink_ring(img, d.s, d.rp * (1.2 + 3.0 * age), 3.0, bold::WHITE, 1.0 - age / 0.3);
                        px::chips(img, d.s, age, 0.3, 10, d.rp * 2.4, (e.t * 1000.0) as u64, CHARM);
                    }
                }
                "fx_charm_end" => charm = None,
                "conga" => conga = Some((e.t, e.f(3))),
                "fx_conga_end" => conga = None,
                "conga_hit" if age < 0.24 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.6);
                    spark(img, c, 10.0, age, 0.22, bold::GOLD);
                    px::chips(img, c, age, 0.24, 6, 18.0, (e.t * 1000.0) as u64, bold::WHITE);
                }
                "daze" => {
                    let secs = e.f(3);
                    if age < secs
                        && let Some(d) = foe
                    {
                        // stars go round its head
                        for j in 0..3 {
                            let a = age * 7.0 + f64::from(j) * TAU / 3.0;
                            let c = (
                                d.s.0 + dmath::cos(a) * d.rp * 1.05,
                                d.s.1 - d.rp * 1.25 + dmath::sin(a) * d.rp * 0.28,
                            );
                            px::ink_star(img, c, 5.0, 2.2, 5, a, bold::GOLD, 1.0);
                        }
                    }
                }
                "needle_tell" => {
                    // a thin line from the Flute through the enemy, until it locks
                    let secs = e.f(3);
                    if age < secs * 0.42 {
                        let u = [foe_w[0] - me_w[0], foe_w[1] - me_w[1]];
                        let m = dmath::hypot(u[0], u[1]).max(1e-6);
                        let to = [foe_w[0] + u[0] / m * 1.2, foe_w[1] + u[1] / m * 1.2];
                        if (age * 30.0) as i64 % 2 == 0 {
                            floor_line(img, drawn, &[fl(cam, me_w), fl(cam, to)], 1.6, RED, 0.8, false);
                        }
                    }
                }
                "needle_lock" => {
                    let secs = e.f(7);
                    if age < secs {
                        let (a, b) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                        let aim = dmath::atan2(b[1] - a[1], b[0] - a[0]);
                        lane(img, drawn, cam, a, aim, dist(a, b), 0.22, age / secs, t, RED);
                    }
                }
                "needle" if age < 0.45 => {
                    let (a, b) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                    let s = (age / e.f(7).max(1e-6)).min(1.0);
                    let head = lerp(a, b, s);
                    let tail = lerp(a, b, (age / 0.4).min(1.0));
                    let fade = 1.0 - age / 0.45;
                    let (pa, pb) = (
                        bold::at(cam, tail[0], tail[1], 0.4),
                        bold::at(cam, head[0], head[1], 0.4),
                    );
                    px::line(img, pa, pb, 8.0, bold::pale(col), 0.6 * fade);
                    px::line(img, pa, pb, 3.0, bold::WHITE, fade);
                    if s < 1.0 {
                        px::speed_lines(img, pb, 8.0, (pb.0 - pa.0, pb.1 - pa.1), 26.0, 5, bold::WHITE, 0.8);
                    }
                }
                "needle_hit" if age < 0.25 => {
                    let c = bold::at(cam, e.f(3), e.f(4), 0.5);
                    spark(img, c, 13.0, age, 0.22, bold::WHITE);
                    px::chips(img, c, age, 0.25, 8, 22.0, (e.t * 1000.0) as u64, bold::light(col));
                }
                "piccolo" if age < 0.3 => {
                    if let Some(d) = me {
                        px::ink_ring(img, d.s, d.rp * (2.4 - 4.0 * age).max(0.6), 2.5, bold::WHITE, 0.9);
                    }
                }
                _ => {}
            }
        }
        // ---- a cobra that has reared but not locked watches the enemy
        for (bid, v) in &self.rears {
            if let Some(q) = v.iter().rev().find(|q| q.0 <= t && t < q.0 + q.1)
                && self.vis.strike == 0
                && !p.rec.events[p.ev_t.partition_point(|&te| te < q.0)..p.ev_t.partition_point(|&te| te <= t)]
                    .iter()
                    .any(|e| e.kind == "fx_aim" && e.who() == Some(k) && e.i(3) == *bid)
                && let Some(from) = spot(*bid)
                && (t * 24.0) as i64 % 3 != 0
            {
                let u = (t - q.0) / q.1.max(1e-6);
                let to = lerp(from, foe_w, 0.92);
                floor_line(
                    img,
                    drawn,
                    &[fl(cam, lerp(from, foe_w, 0.12)), fl(cam, to)],
                    1.5,
                    RED,
                    0.25 + 0.5 * u,
                    false,
                );
            }
        }
        let _ = locked;
        // ---- venom: the doses over the enemy, and bubbles
        if doses > 0
            && let Some(d) = foe
        {
            for j in 0..doses {
                let x = d.s.0 + (j as f64 - (doses - 1) as f64 / 2.0) * 7.5;
                let c = (x, d.s.1 - d.rp - 9.0 - 1.5 * dmath::sin(t * 8.0 + j as f64));
                px::ink_poly(
                    img,
                    &[(c.0, c.1 - 5.0), (c.0 + 3.2, c.1 + 1.0), (c.0 - 3.2, c.1 + 1.0)],
                    VENOM,
                    1.0,
                );
                px::ink_disc(img, (c.0, c.1 + 1.2), 3.2, VENOM, 1.0);
            }
            for j in 0..(doses.min(4) as u64) {
                let ph = (t * 1.3 + px::rnd(j + 7, 1)).fract();
                let a = px::rnd(j + 7, 2) * TAU;
                let c = (d.s.0 + dmath::cos(a) * d.rp * 0.8, d.s.1 + d.rp * 0.6 - ph * d.rp * 1.9);
                px::ring(img, c, 2.0 + 1.5 * ph, 1.4, VENOM, 1.0 - ph);
            }
            if doses >= 5 {
                // woozy: a wobbling green ring round it
                let ring: Vec<P2> = (0..=28)
                    .map(|i| {
                        let a = f64::from(i) * TAU / 28.0;
                        let r = d.rp * (1.28 + 0.09 * dmath::sin(a * 3.0 + t * 9.0));
                        (d.s.0 + r * dmath::cos(a), d.s.1 + r * dmath::sin(a))
                    })
                    .collect();
                px::ink_polyline(img, &ring, 2.5, VENOM, 0.9);
            }
        }
        for e in recent(p, k, t, 0.3) {
            if e.kind == "hit"
                && bold::how(e) == "venom"
                && let Some(d) = foe
            {
                let age = t - e.t;
                px::ring(img, d.s, d.rp * (1.0 + 2.2 * age), 3.0, VENOM, 1.0 - age / 0.3);
            }
        }
        // ---- the bodyguard, coiled on the Flute
        if self.guard
            && self.vis.guard == 0
            && let Some(d) = me
        {
            let busy = recent(p, k, t, 0.24).any(|e| e.kind == "guard");
            let tell = recent(p, k, t, 0.2)
                .filter(|e| e.kind == "fx_guard_tell")
                .last()
                .map(|e| ((t - e.t) / e.f(3).max(1e-6)).min(1.0));
            for j in 0..2 {
                let off = -d.rp * (0.42 + 0.26 * f64::from(j));
                let w = d.rp * (0.9 - 0.2 * f64::from(j));
                let arc: Vec<P2> = (0..=12)
                    .map(|i| {
                        let a = PI * f64::from(i) / 12.0;
                        (d.s.0 - w * dmath::cos(a), d.s.1 + off + d.rp * 0.16 * dmath::sin(a))
                    })
                    .collect();
                px::ink_polyline(
                    img,
                    &arc,
                    3.5,
                    if j == 0 { SILVER } else { SCALE_DK.map(|v| v * 1.45) },
                    1.0,
                );
            }
            if !busy {
                let up = tell.unwrap_or(0.0);
                let sway = 2.5 * dmath::sin(t * 5.0) * (1.0 - up);
                let neck = (d.s.0, d.s.1 - d.rp * 0.82);
                let head = (d.s.0 + sway, d.s.1 - d.rp * (1.3 + 0.3 * up));
                px::ink_line(img, neck, head, 4.0, SILVER, 1.0);
                let hw = 4.5 + 3.0 * up;
                px::ink_poly(
                    img,
                    &[
                        (head.0, head.1 - 5.5),
                        (head.0 + hw, head.1),
                        (head.0, head.1 + 4.0),
                        (head.0 - hw, head.1),
                    ],
                    SILVER_HI,
                    1.0,
                );
                px::disc(img, (head.0 - 1.6, head.1 - 0.5), 1.0, RED, 1.0);
                px::disc(img, (head.0 + 1.6, head.1 - 0.5), 1.0, RED, 1.0);
            }
        }
        // ---- the hatchlings, between the two places the engine last sent
        if brood_on && !brood.is_empty() {
            let last = brood[brood.len() - 1];
            let prev = if brood.len() > 1 { brood[brood.len() - 2] } else { last };
            let gap = (last.t - prev.t).max(1e-6);
            let s = ((t - last.t) / gap).clamp(0.0, 1.0);
            let n = (last.fields.len() - 1) / 2;
            for i in 0..n {
                let b = [last.f(3 + 2 * i), last.f(4 + 2 * i)];
                if b[0] > 50.0 {
                    continue;
                }
                let mut a = if prev.fields.len() == last.fields.len() {
                    [prev.f(3 + 2 * i), prev.f(4 + 2 * i)]
                } else {
                    b
                };
                if a[0] > 50.0 {
                    a = b;
                }
                // drawn one snapshot behind, so it moves smoothly between the two
                let q = lerp(a, b, s);
                let mut u = [b[0] - a[0], b[1] - a[1]];
                let m = dmath::hypot(u[0], u[1]);
                if m < 1e-4 {
                    u = [foe_w[0] - q[0], foe_w[1] - q[1]];
                }
                let m = dmath::hypot(u[0], u[1]).max(1e-6);
                let (ux, uz) = (u[0] / m, u[1] / m);
                let pts: Vec<P2> = (0..6)
                    .map(|j| {
                        let back = f64::from(j) * 0.11;
                        let wv =
                            0.07 * dmath::sin(t * 26.0 - f64::from(j) * 1.3 + i as f64) * (f64::from(j) / 2.0).min(1.0);
                        fl(cam, [q[0] - ux * back - uz * wv, q[1] - uz * back + ux * wv])
                    })
                    .collect();
                floor_line(img, drawn, &pts, 6.4, bold::INK, 1.0, false);
                floor_line(
                    img,
                    drawn,
                    &pts,
                    3.8,
                    if i % 2 == 0 { SILVER } else { SILVER_HI },
                    1.0,
                    false,
                );
                if !on_ball(drawn, pts[0]) {
                    px::disc(img, pts[0], 3.9, bold::INK, 1.0);
                    px::disc(img, pts[0], 2.8, SILVER_HI, 1.0);
                    px::disc(img, pts[0], 1.0, RED, 1.0);
                }
            }
        }
        // ---- four corners: the square closes round the enemy
        if !corners.is_empty() && t < corners_end {
            let hot = corners_t.map(|ts| ((t - ts) / (0.5 * beat)).min(1.0));
            let mut pts: Vec<P2> = corners.iter().map(|q| fl(cam, *q)).collect();
            if corners.len() == 4 {
                pts.push(pts[0]);
            }
            let c = if hot.is_some() { RED } else { WICKER_DK };
            floor_line(img, drawn, &pts, 2.2, c, 0.55 + 0.45 * hot.unwrap_or(0.0), true);
        }
        // ---- the dance done right: a ring round the enemy that the cobras take their places on
        if let Some((t0, gather, _)) = dance
            && self.vis.dance == 0
        {
            let u = ((t - t0) / gather.max(1e-6)).min(1.0);
            let shut = dance_strike.map_or(0.0, |ts| ((t - ts) / (0.5 * beat)).min(1.0));
            let r = 1.45 * (1.0 - 0.45 * shut);
            for j in 0..8 {
                let a0 = t * 1.6 + f64::from(j) * TAU / 8.0;
                let arc = world_arc(cam, foe_w, r, a0, a0 + TAU / 14.0, 5);
                floor_line(
                    img,
                    drawn,
                    &arc,
                    2.4,
                    if shut > 0.0 { RED } else { CHARM },
                    0.35 + 0.65 * u,
                    true,
                );
            }
        }
        // ---- charmed: rings turn round the enemy and notes go round it
        if let Some((t0, secs)) = charm
            && t < t0 + secs
            && let Some(d) = foe
        {
            let age = t - t0;
            let k_in = (age / 0.2).min(1.0);
            for j in 0..2 {
                let r = d.rp * (1.35 + 0.35 * f64::from(j));
                let a0 = age * (4.0 - 7.0 * f64::from(j));
                px::ink_arc(img, d.s, r, 2.2, a0, a0 + PI * 1.2, CHARM, k_in);
            }
            for j in 0..3 {
                let a = age * 3.2 + f64::from(j) * TAU / 3.0;
                let c = (
                    d.s.0 + dmath::cos(a) * d.rp * 1.9,
                    d.s.1 - d.rp * 0.4 + dmath::sin(a) * d.rp * 0.7,
                );
                px::note(img, c, CHARM, k_in);
            }
        }
        // ---- the conga line: the Flute and its cobras, nose to tail
        if let Some((t0, secs)) = conga
            && t < t0 + secs
        {
            let mut line: Vec<W2> = vec![me_w];
            for (bid, _) in &self.baskets {
                if let Some(q) = spot(*bid) {
                    line.push(q);
                }
            }
            if line.len() > 1 {
                let pts: Vec<P2> = line.iter().map(|q| fl(cam, *q)).collect();
                floor_line(img, drawn, &pts, 2.4, bold::GOLD, 0.9, true);
                let step = ((t - t0) / beat * 2.0).fract();
                for (j, q) in line.iter().enumerate().skip(1) {
                    let hop = 3.0 * (1.0 - step) * if j % 2 == 0 { 1.0 } else { 0.4 };
                    let c = bold::at(cam, q[0], q[1], 1.55);
                    px::note(img, (c.0, c.1 - hop), bold::GOLD, 1.0);
                }
            }
        }
    }
}

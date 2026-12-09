//! FRENCH HORN's rework try-outs in the bold picture: what the engine's workbench (`bf_sim::brain::horn`) sends,
//! drawn so each idea of its page looks as it would in the app. It goes with the workbench once the picks are
//! built.
//!
//! Here: the hounds, the banked shots, the hand that boxes, the lash, the off-stage horn and its line, the water,
//! the cracked note, the chord, the stopped notes, the mute, the plug, the rip, the wall of sound, the section and
//! the ride through the tubing.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::floor;
use bf_picture::bold::px;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::{BRASS, BRASS_DK, COPPER, COPPER_DK, Glove, HornLook};

type P2 = (f64, f64);
type W2 = [f64; 2];

/// How far back the try-outs' events are looked for, in seconds.
const BACK: f64 = 9.0;
const RED: V3 = [255.0, 78.0, 60.0];
const WATER: V3 = [150.0, 206.0, 255.0];
const WATER_DK: V3 = [58.0, 110.0, 190.0];
const LASH_R: f64 = 3.0;
const TIP_IN: f64 = 1.9;
const LASH_HALF: f64 = 0.96;

/// The fighter's events of the last `back` seconds.
fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

/// The fighter's next events, up to `fwd` seconds on.
fn soon(p: &PictureCtx, k: usize, t: f64, fwd: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te <= t);
    let i1 = p.ev_t.partition_point(|&te| te <= t + fwd).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

fn on_ball(drawn: &[DrawnBall], q: P2) -> bool {
    drawn
        .iter()
        .any(|d| dmath::hypot(q.0 - d.s.0, q.1 - d.s.1) < d.rp * 0.96)
}

/// A line that lies on the floor: it is not drawn across the balls standing on it.
fn floor_line(img: &mut Pic, drawn: &[DrawnBall], pts: &[P2], w: f64, col: V3, a: f64, ink: bool) {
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

fn fl(cam: &Cam, p: W2) -> P2 {
    bold::at(cam, p[0], p[1], 0.02)
}

fn lerp(a: W2, b: W2, s: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]
}

fn dist(a: W2, b: W2) -> f64 {
    dmath::hypot(a[0] - b[0], a[1] - b[1])
}

fn dirw(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn add(a: W2, u: W2, s: f64) -> W2 {
    [a[0] + u[0] * s, a[1] + u[1] * s]
}

/// A flat arc of radius `r` round `c` on the floor, on the screen, from angle `a0` round to `a1`.
fn world_arc(cam: &Cam, c: W2, r: f64, a0: f64, a1: f64, n: usize, y: f64) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            bold::at(cam, c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a), y)
        })
        .collect()
}

/// The way `u` points on the screen from `p`, as a unit vector.
fn scr_dir(cam: &Cam, p: W2, u: W2, y: f64) -> P2 {
    let a = bold::at(cam, p[0], p[1], y);
    let b = bold::at(cam, p[0] + u[0] * 0.4, p[1] + u[1] * 0.4, y);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let m = dmath::hypot(dx, dy).max(1e-6);
    (dx / m, dy / m)
}

/// A lane on the floor from `a` along the angle `aim`, `len` long and `half` to either side, with an arrowhead:
/// where something will strike.
#[allow(clippy::too_many_arguments)]
fn lane(img: &mut Pic, drawn: &[DrawnBall], cam: &Cam, a: W2, aim: f64, len: f64, half: f64, u: f64, t: f64, col: V3) {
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
fn spark(img: &mut Pic, c: P2, r: f64, age: f64, life: f64, col: V3) {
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

/// A ring that opens on the floor round `c`.
#[allow(clippy::too_many_arguments)]
fn puff(img: &mut Pic, drawn: &[DrawnBall], cam: &Cam, c: W2, r0: f64, r1: f64, age: f64, life: f64, col: V3) {
    let u = age / life;
    if (0.0..1.0).contains(&u) {
        let r = r0 + (r1 - r0) * bold::ease_out(u);
        floor_line(
            img,
            drawn,
            &world_arc(cam, c, r, 0.0, TAU, 28, 0.02),
            2.4 * (1.0 - u) + 0.6,
            col,
            1.0 - u,
            true,
        );
    }
}

/// The banked shot from `me` that comes back to `to`: the point on the rope it goes to (the engine's `bank`).
fn bank(me: W2, to: W2) -> W2 {
    let a = A - 0.1;
    let mut best: Option<(f64, W2)> = None;
    for (axis, side) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
        let w = side * a;
        let mut mirror = to;
        mirror[axis] = 2.0 * w - to[axis];
        let d = [mirror[0] - me[0], mirror[1] - me[1]];
        if d[axis].abs() < 1e-6 {
            continue;
        }
        let s = (w - me[axis]) / d[axis];
        if !(0.0..=1.0).contains(&s) {
            continue;
        }
        let at = add(me, d, s);
        if at[1 - axis].abs() > a {
            continue;
        }
        let behind = (at[0] - me[0]) * (to[0] - me[0]) + (at[1] - me[1]) * (to[1] - me[1]) < 0.0;
        let score = dmath::hypot(d[0], d[1]) + if behind { 0.0 } else { 100.0 };
        if best.is_none_or(|b| score < b.0) {
            best = Some((score, at));
        }
    }
    best.map_or([me[0], a], |b| b.1)
}

/// A hound of copper: a side view, `s` pixels to the unit, facing `face` (+1 right), its legs at `ph` of their
/// stride; `stretch` 0 to 1 is how far it is laid out in a pounce, `low` how far it is crouched.
#[allow(clippy::too_many_arguments)]
fn hound(img: &mut Pic, c: P2, s: f64, face: f64, ph: f64, stretch: f64, low: f64, hot: f64) {
    let at = |u: f64, v: f64| (c.0 + face * u * s, c.1 + v * s);
    let body: V3 = std::array::from_fn(|i| COPPER[i] + (255.0 - COPPER[i]) * 0.55 * hot);
    let dy = 0.22 * low;
    let len = 1.0 + 0.35 * stretch;
    // legs first (behind the body): two at the back, two at the front
    for (j, (hip, sign)) in [
        (-0.7 * len, 1.0),
        (-0.55 * len, -1.0),
        (0.55 * len, 1.0),
        (0.7 * len, -1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let fore = j >= 2;
        let swing = if stretch > 0.05 {
            if fore { 1.1 * stretch } else { -1.1 * stretch }
        } else {
            0.75 * dmath::sin(ph + if fore { 0.0 } else { PI } + if sign > 0.0 { 0.0 } else { 0.9 })
        };
        let leg = 0.78 - 0.3 * low;
        let knee = at(hip + 0.3 * swing, dy + 0.25 + 0.3 * leg);
        let foot = at(hip + 0.75 * swing, dy + 0.25 + leg * (1.0 - 0.25 * swing.abs()));
        let shade = if sign > 0.0 { body } else { COPPER_DK };
        px::ink_polyline(img, &[at(hip, dy + 0.2), knee, foot], 0.2 * s, shade, 1.0);
    }
    // tail, up and curled
    let wag = 0.2 * dmath::sin(ph * 0.7);
    px::ink_polyline(
        img,
        &[
            at(-0.9 * len, dy - 0.1),
            at(-1.25 * len, dy - 0.45 - wag),
            at(-1.2 * len, dy - 0.85 - wag),
        ],
        0.16 * s,
        body,
        1.0,
    );
    // body, chest deeper than the waist
    px::ink_line(img, at(-0.8 * len, dy), at(0.55 * len, dy + 0.02), 0.62 * s, body, 1.0);
    px::disc(img, at(0.5 * len, dy + 0.06), 0.38 * s, body, 1.0);
    // collar, neck and head
    let head = at(0.98 * len, dy - 0.42 + 0.3 * low + 0.2 * stretch);
    px::ink_line(img, at(0.6 * len, dy - 0.1), head, 0.36 * s, body, 1.0);
    px::line(
        img,
        at(0.7 * len, dy - 0.3),
        at(0.84 * len, dy + 0.02),
        0.13 * s,
        BRASS,
        1.0,
    );
    px::ink_disc(img, head, 0.3 * s, body, 1.0);
    let snout = (head.0 + face * 0.52 * s, head.1 + 0.1 * s);
    px::ink_line(img, head, snout, 0.24 * s, body, 1.0);
    px::disc(img, snout, 0.09 * s, bold::INK, 1.0);
    // ear, flying back
    px::ink_poly(
        img,
        &[
            (head.0 - face * 0.05 * s, head.1 - 0.26 * s),
            (
                head.0 - face * (0.5 + 0.2 * stretch) * s,
                head.1 - (0.1 - 0.25 * dmath::sin(ph).abs()) * s,
            ),
            (head.0 - face * 0.2 * s, head.1 + 0.08 * s),
        ],
        COPPER_DK,
        1.0,
    );
    px::disc(
        img,
        (head.0 + face * 0.12 * s, head.1 - 0.07 * s),
        0.06 * s,
        bold::WHITE,
        1.0,
    );
}

/// A small horn standing by itself: its round coil and its bell, which looks along `face` on the screen.
fn mini_horn(img: &mut Pic, c: P2, s: f64, face: P2, glow: f64) {
    let lit: V3 = std::array::from_fn(|i| BRASS[i] + (255.0 - BRASS[i]) * glow);
    let nrm = (-face.1, face.0);
    // the bell: a flare from the coil
    let b0 = (c.0 + face.0 * 0.5 * s, c.1 + face.1 * 0.5 * s);
    let b1 = (c.0 + face.0 * 1.55 * s, c.1 + face.1 * 1.55 * s);
    let flare = [
        (b0.0 + nrm.0 * 0.2 * s, b0.1 + nrm.1 * 0.2 * s),
        (b1.0 + nrm.0 * 0.85 * s, b1.1 + nrm.1 * 0.85 * s),
        (b1.0 - nrm.0 * 0.85 * s, b1.1 - nrm.1 * 0.85 * s),
        (b0.0 - nrm.0 * 0.2 * s, b0.1 - nrm.1 * 0.2 * s),
    ];
    px::ink_poly(img, &flare, lit, 1.0);
    px::line(img, flare[1], flare[2], 0.22 * s, COPPER, 1.0);
    // the coil
    px::ink_disc(img, c, 0.82 * s, lit, 1.0);
    px::ring(img, c, 0.56 * s, 0.12 * s, BRASS_DK, 1.0);
    px::disc(img, c, 0.3 * s, COPPER_DK, 1.0);
    px::disc(img, (c.0 - 0.3 * s, c.1 - 0.34 * s), 0.14 * s, bold::WHITE, 0.85);
    // three valves across it
    for j in -1..=1 {
        let q = (
            c.0 + nrm.0 * 0.26 * f64::from(j) * s,
            c.1 + nrm.1 * 0.26 * f64::from(j) * s,
        );
        px::disc(img, q, 0.09 * s, bold::WHITE, 0.9);
    }
}

/// A sine wave from `a` to `b` on the screen: `n` half-waves, `amp` pixels high, `lobes` true for a standing wave.
#[allow(clippy::too_many_arguments)]
fn wave_line(a: P2, b: P2, n: f64, amp: f64, ph: f64, lobes: bool) -> Vec<P2> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let m = dmath::hypot(dx, dy).max(1e-6);
    let (nx, ny) = (-dy / m, dx / m);
    (0..=48)
        .map(|i| {
            let s = f64::from(i) / 48.0;
            let env = dmath::sin(PI * s);
            let w = if lobes {
                dmath::sin(n * PI * s) * dmath::cos(ph)
            } else {
                dmath::sin(n * PI * s - ph) * env
            };
            (a.0 + dx * s + nx * amp * w, a.1 + dy * s + ny * amp * w)
        })
        .collect()
}

impl HornLook {
    /// The try-outs' marks in the floor's own light.
    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let (k, t) = (self.k, c.t.min(p.t_ko));
        let me = c.fs[k].p;
        let mut gone: Vec<i64> = Vec::new();
        let mut plant: Option<(W2, bool)> = None;
        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                "fx_puddle_gone" => gone.push(e.i(3)),
                "puddle" => {
                    let (at, r, fly) = ([e.f(6), e.f(7)], e.f(8), e.f(9));
                    if age < fly {
                        let s = age / fly;
                        let q = lerp([e.f(4), e.f(5)], at, s);
                        floor::shade(ic, c, q[0], q[1], 0.2, 0.3);
                        floor::shade(ic, c, at[0], at[1], r * 0.6, 0.18 * s);
                    }
                }
                "fx_plant" => plant = Some(([e.f(5), e.f(6)], age < e.f(7))),
                "fx_wire_warn" => {
                    if let Some((pl, false)) = plant
                        && age < e.f(3) + 0.12
                    {
                        let u = (age / e.f(3)).min(1.0);
                        floor::lane(ic, c, me, pl, 0.5, RED, 0.18 + 0.3 * u);
                    }
                }
                "wire" if age < 0.25 => {
                    let pl = [e.f(6), e.f(7)];
                    floor::lane(ic, c, me, pl, 0.6, bold::WHITE, 0.7 * (1.0 - age / 0.25));
                }
                "sec_blast" if age < 0.35 => {
                    let (wall, coord, half) = (e.i(4), e.f(5), e.f(6));
                    let ax = usize::from(wall % 2 == 0);
                    let (mut a0, mut a1) = ([0.0, 0.0], [0.0, 0.0]);
                    a0[1 - ax] = coord;
                    a1[1 - ax] = coord;
                    a0[ax] = -A;
                    a1[ax] = A;
                    floor::lane(ic, c, a0, a1, half, bold::light(BRASS), 0.9 * (1.0 - age / 0.35));
                }
                "wall" => {
                    let (axis, sign, speed) = (e.i(3) as usize, e.f(4), e.f(7));
                    let go = age - e.f(6);
                    if go > 0.0 {
                        let pos = (-A + speed * go) * sign;
                        if pos.abs() < A {
                            let (mut a0, mut a1) = ([0.0, 0.0], [0.0, 0.0]);
                            a0[axis] = pos;
                            a1[axis] = pos;
                            a0[1 - axis] = -A;
                            a1[1 - axis] = A;
                            floor::lane(ic, c, a0, a1, 0.16, bold::light(BRASS), 0.55);
                        }
                    }
                }
                "crack" if age < 0.3 => {
                    floor::ring(
                        ic,
                        c,
                        e.f(3),
                        e.f(4),
                        0.6 + 6.0 * age,
                        0.12,
                        bold::WHITE,
                        0.7 * (1.0 - age / 0.3),
                    );
                }
                "chord" if age < 0.4 => {
                    floor::disc(ic, c, e.f(3), e.f(4), 1.0, bold::light(BRASS), 0.6 * (1.0 - age / 0.4));
                }
                "tubing" if age < e.f(3) => {
                    let u = age / e.f(3);
                    floor::ring(ic, c, me[0], me[1], e.f(4) * (1.0 - 0.5 * u), 0.08, RED, 0.3 + 0.4 * u);
                }
                _ => {}
            }
        }
        // the water lies on the floor
        for e in recent(p, k, t, BACK) {
            if e.kind == "puddle" && !gone.contains(&e.i(3)) {
                let age = t - e.t - e.f(9);
                let life = e.f(10);
                if age > 0.0 && age < life {
                    let kk = (age / 0.15).min(1.0) * ((life - age) / 0.5).min(1.0);
                    let (x, z, r) = (e.f(6), e.f(7), e.f(8));
                    floor::shade(ic, c, x, z, r, 0.42 * kk);
                    floor::disc(ic, c, x, z, r * 0.9, WATER, 0.09 * kk);
                    let rip = (age * 0.9).fract();
                    floor::ring(ic, c, x, z, r * rip, 0.03, WATER, 0.16 * kk * (1.0 - rip));
                }
            }
        }
        // a shadow under every hound and under the second horn
        for (_, q, _, _) in self.hounds_at(p, t) {
            floor::shade(ic, c, q[0], q[1], 0.26, 0.34);
        }
        if let Some((pl, false)) = plant {
            floor::shade(ic, c, pl[0], pl[1], 0.3, 0.36);
        }
    }

    /// Where the hounds are now: number, place, heading, state.
    fn hounds_at(&self, p: &PictureCtx, t: f64) -> Vec<(i64, W2, f64, i64)> {
        let k = self.k;
        let mut out: Vec<(i64, W2, f64, i64, f64)> = Vec::new();
        let mut dead: Vec<i64> = Vec::new();
        for e in recent(p, k, t, 0.2) {
            match e.kind.as_str() {
                "fx_hound" => {
                    let row = (e.i(3), [e.f(4), e.f(5)], e.f(6), e.i(7), e.t);
                    match out.iter_mut().find(|h| h.0 == row.0) {
                        Some(h) => *h = row,
                        None => out.push(row),
                    }
                }
                "fx_hound_gone" => dead.push(e.i(3)),
                _ => {}
            }
        }
        out.retain(|h| !dead.contains(&h.0));
        let mut next: Vec<(i64, W2, f64)> = Vec::new();
        for e in soon(p, k, t, 0.12) {
            if e.kind == "fx_hound" && !next.iter().any(|n| n.0 == e.i(3)) {
                next.push((e.i(3), [e.f(4), e.f(5)], e.t));
            }
        }
        out.into_iter()
            .map(|h| {
                let q = match next.iter().find(|n| n.0 == h.0) {
                    Some(n) if n.2 > h.4 => lerp(h.1, n.1, ((t - h.4) / (n.2 - h.4)).clamp(0.0, 1.0)),
                    _ => h.1,
                };
                (h.0, q, h.2, h.3)
            })
            .collect()
    }

    /// The try-outs on the finished picture.
    #[allow(clippy::too_many_lines)]
    pub(super) fn lab_ink(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let cam = f.cam;
        let o = 1 - k;
        let me_w = f.fs[k].p;
        let foe_w = f.fs[o].p;
        let foe = drawn.iter().find(|d| d.k == o);
        let col = p.col[k];
        let ppu = bold::px_per_unit(cam, me_w[0], me_w[1], R);
        let live_aim = dmath::atan2(foe_w[1] - me_w[1], foe_w[0] - me_w[0]);
        let seed = |e: &Event| (e.t * 1000.0) as u64;

        // ---- what is in flight, and what has ended
        let mut ended: Vec<(i64, f64)> = Vec::new();
        let mut gone_pud: Vec<i64> = Vec::new();
        for e in recent(p, k, t, 4.0) {
            match e.kind.as_str() {
                "fx_shot_gone" => ended.push((e.i(3), e.t)),
                "fx_puddle_gone" => gone_pud.push(e.i(3)),
                _ => {}
            }
        }
        let mut shots: Vec<(i64, W2, W2, f64, i64, f64, i64)> = Vec::new();
        let mut plant: Option<(W2, W2, f64, f64)> = None;
        let mut bank_lock: Vec<(i64, W2, W2)> = Vec::new();
        let mut punch_lock: Option<(f64, f64)> = None;
        let mut lash_lock: Option<(f64, f64)> = None;
        let mut mute_lock: Option<(f64, f64)> = None;
        let mut plug_lock: Option<(f64, f64)> = None;
        let mut rip_lock: Option<(f64, W2, W2)> = None;
        let mut sec_lock: Vec<(i64, f64)> = Vec::new();
        let mut chord: (i64, f64) = (0, -9.0);
        let mut plug_on: Option<(f64, f64)> = None;
        let mut squeeze = -9.0;
        let mut valve: Vec<(i64, f64)> = Vec::new();
        let mut rip_until = -9.0;
        for e in recent(p, k, t, BACK) {
            match e.kind.as_str() {
                "shot" => shots.push((e.i(3), [e.f(4), e.f(5)], [e.f(6), e.f(7)], e.f(8), e.i(9), e.t, 0)),
                "fx_shot_bounce" => {
                    if let Some(s) = shots.iter_mut().find(|s| s.0 == e.i(3)) {
                        s.1 = [e.f(4), e.f(5)];
                        s.2 = [e.f(6), e.f(7)];
                        s.5 = e.t;
                        s.6 = e.i(8);
                    }
                }
                "fx_plant" => plant = Some(([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.t, e.f(7))),
                "fx_bank_lock" => bank_lock.push((e.i(3), [e.f(4), e.f(5)], [e.f(6), e.f(7)])),
                "fx_punch_lock" => punch_lock = Some((e.t, e.f(4))),
                "fx_lash_lock" => lash_lock = Some((e.t, e.f(3))),
                "fx_mute_lock" => mute_lock = Some((e.t, e.f(3))),
                "fx_plug_lock" => plug_lock = Some((e.t, e.f(3))),
                "fx_rip_lock" => rip_lock = Some((e.t, [e.f(4), e.f(5)], [e.f(6), e.f(7)])),
                "fx_sec_lock" => sec_lock.push((e.i(3), e.f(4))),
                "fx_chord" => chord = (e.i(3), e.t),
                "chord" => chord = (0, e.t),
                "plug_out" if e.i(5) == 1 => plug_on = Some((e.t, e.f(6))),
                "fx_plug_off" => plug_on = None,
                "fx_squeeze" => squeeze = e.t,
                "tube_in" => valve.clear(),
                "fx_valve" => valve.push((e.i(3), e.t)),
                "rip" => rip_until = e.t + e.f(3),
                _ => {}
            }
        }
        shots.retain(|s| !ended.iter().any(|g| g.0 == s.0));

        // ---- the water in the air, and its edge on the floor
        for e in recent(p, k, t, BACK) {
            if e.kind != "puddle" {
                continue;
            }
            let age = t - e.t;
            let (from, at, r, fly, life) = ([e.f(4), e.f(5)], [e.f(6), e.f(7)], e.f(8), e.f(9), e.f(10));
            if age < fly {
                let s = age / fly;
                let q = lerp(from, at, s);
                let y = 0.7 + 1.5 * 4.0 * s * (1.0 - s);
                let c = bold::at(cam, q[0], q[1], y);
                for j in 1..4 {
                    let sb = (s - 0.05 * f64::from(j)).max(0.0);
                    let qb = lerp(from, at, sb);
                    let cb = bold::at(cam, qb[0], qb[1], 0.7 + 1.5 * 4.0 * sb * (1.0 - sb));
                    px::disc(img, cb, 4.5 - f64::from(j), WATER, 0.7 - 0.15 * f64::from(j));
                }
                px::ink_disc(img, c, 6.0, WATER, 1.0);
                px::disc(img, (c.0 - 1.8, c.1 - 1.8), 1.8, bold::WHITE, 0.9);
            } else if age < fly + life && !gone_pud.contains(&e.i(3)) {
                let a2 = age - fly;
                let kk = ((life - a2) / 0.5).min(1.0);
                // a wobbling edge
                let edge: Vec<P2> = (0..=36)
                    .map(|i| {
                        let a = TAU * f64::from(i) / 36.0;
                        let rr =
                            r * (1.0 + 0.07 * dmath::sin(3.0 * a + e.t * 5.0) + 0.04 * dmath::sin(5.0 * a - t * 2.0));
                        fl(cam, [at[0] + rr * dmath::cos(a), at[1] + rr * dmath::sin(a)])
                    })
                    .collect();
                floor_line(img, drawn, &edge, 1.8, WATER_DK, 0.85 * kk, false);
                let hi = world_arc(cam, at, r * 0.62, 3.6, 4.6, 8, 0.02);
                floor_line(img, drawn, &hi, 1.6, bold::WHITE, 0.7 * kk, false);
                if a2 < 0.3 {
                    px::chips(img, fl(cam, at), a2, 0.3, 9, 26.0, seed(e), WATER);
                }
                if dist(foe_w, at) < r + 0.15
                    && let Some(d) = foe
                {
                    // the enemy wades
                    let c = (d.s.0, d.s.1 + d.rp * 0.9);
                    px::chips(img, c, (t * 3.0).fract() * 0.3, 0.3, 5, 14.0, (t * 3.0) as u64, WATER);
                }
            }
        }

        // ---- the second horn and its line of sound
        if let Some((from, to, t0, secs)) = plant {
            let s = ((t - t0) / secs.max(1e-6)).clamp(0.0, 1.0);
            let flying = s < 1.0;
            let q = lerp(from, to, s);
            let y = 0.34 + 1.3 * 4.0 * s * (1.0 - s);
            let c = bold::at(cam, q[0], q[1], y);
            let sz = 0.38 * bold::px_per_unit(cam, q[0], q[1], y);
            let face = scr_dir(cam, q, [me_w[0] - q[0], me_w[1] - q[1]], y);
            let mut glow = 0.0;
            if !flying {
                let a = bold::at(cam, me_w[0], me_w[1], R * 0.9);
                let b = bold::at(cam, q[0], q[1], 0.5);
                let mut warn: Option<f64> = None;
                let mut flash: Option<(f64, bool)> = None;
                for e in recent(p, k, t, 1.0) {
                    match e.kind.as_str() {
                        "fx_wire_warn" if t - e.t < e.f(3) + 0.02 => warn = Some(((t - e.t) / e.f(3)).min(1.0)),
                        "wire" if t - e.t < 0.3 => flash = Some((t - e.t, e.i(3) == 1)),
                        _ => {}
                    }
                }
                if let Some((age, landed)) = flash {
                    let kk = 1.0 - age / 0.3;
                    glow = kk;
                    let pts = wave_line(a, b, 5.0, 13.0 * kk + 3.0, age * 60.0, true);
                    px::ink_polyline(img, &pts, 5.0 * kk + 1.5, bold::WHITE, 1.0);
                    let pts2 = wave_line(a, b, 5.0, -(13.0 * kk + 3.0), age * 60.0, true);
                    px::polyline(img, &pts2, 2.5 * kk + 1.0, BRASS, kk);
                    if landed && let Some(d) = foe {
                        spark(img, d.s, 22.0, age, 0.26, bold::WHITE);
                        px::chips(img, d.s, age, 0.3, 9, 30.0, (t0 * 991.0) as u64, BRASS);
                    }
                } else if let Some(u) = warn {
                    glow = 0.6 * u;
                    let hot: V3 = std::array::from_fn(|i| BRASS[i] + (RED[i] - BRASS[i]) * u);
                    let pts = wave_line(a, b, 7.0, 2.5 + 7.0 * u, t * 26.0, false);
                    px::ink_polyline(img, &pts, 1.6 + 2.2 * u, hot, 1.0);
                } else {
                    let pts = wave_line(a, b, 7.0, 2.2, t * 9.0, false);
                    px::polyline(img, &pts, 1.4, bold::pale(COPPER), 0.75);
                }
            }
            mini_horn(img, c, sz, face, glow);
            if flying {
                px::speed_lines(img, c, sz, (0.0, -1.0), 10.0, 4, bold::WHITE, 0.6);
            }
        }

        for e in recent(p, k, t, BACK) {
            let age = t - e.t;
            match e.kind.as_str() {
                // ---------------------------------------------------- the hunt
                "hound" if age < 0.3 => {
                    let c = bold::at(cam, e.f(4), e.f(5), R);
                    px::ink_ring(
                        img,
                        c,
                        5.0 + 60.0 * age,
                        2.5 * (1.0 - age / 0.3) + 0.5,
                        BRASS,
                        1.0 - age / 0.3,
                    );
                    px::chips(img, c, age, 0.3, 6, 22.0, seed(e), COPPER);
                }
                "fx_hound_tell" if age < e.f(7) + 0.16 => {
                    let u = (age / e.f(7)).min(1.0);
                    lane(img, drawn, cam, [e.f(4), e.f(5)], e.f(6), 2.2, 0.32, u, t, RED);
                }
                "fx_hound_gone" if age < 0.3 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.3);
                    px::chips(img, c, age, 0.3, 8, 20.0, seed(e), bold::pale(COPPER));
                    px::ring(img, c, 4.0 + 40.0 * age, 1.5, bold::pale(COPPER), 1.0 - age / 0.3);
                }
                // ---------------------------------------------------- bell to the wall
                "fx_bank_aim" if age < e.f(4) => {
                    let u = age / e.f(4);
                    let lock = bank_lock.iter().find(|b| b.0 == e.i(3));
                    let (w, to) = match lock {
                        Some(b) => (b.1, b.2),
                        None => (bank(me_w, foe_w), foe_w),
                    };
                    // out of the back of the bell to the rope
                    let leg: Vec<P2> = (0..=10).map(|i| fl(cam, lerp(me_w, w, f64::from(i) / 10.0))).collect();
                    for (j, pair) in leg.windows(2).enumerate() {
                        if (j + (t * 12.0) as usize).is_multiple_of(2) {
                            floor_line(img, drawn, pair, 2.2, BRASS, 0.5 + 0.5 * u, true);
                        }
                    }
                    let wc = bold::at(cam, w[0], w[1], 0.5);
                    px::ink_ring(img, wc, 9.0 - 4.0 * u, 2.0, BRASS, 0.6 + 0.4 * u);
                    let aim = dmath::atan2(to[1] - w[1], to[0] - w[0]);
                    let len = dist(w, to) + 1.2;
                    if lock.is_some() {
                        lane(img, drawn, cam, w, aim, len, 0.34, u, t, RED);
                    } else {
                        let leg2: Vec<P2> = (0..=10).map(|i| fl(cam, lerp(w, to, f64::from(i) / 10.0))).collect();
                        for (j, pair) in leg2.windows(2).enumerate() {
                            if (j + (t * 12.0) as usize) % 2 == 1 {
                                floor_line(img, drawn, pair, 1.8, bold::WHITE, 0.4 + 0.4 * u, false);
                            }
                        }
                    }
                }
                "fx_shot_bounce" if age < 0.25 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.5);
                    px::ink_ring(
                        img,
                        c,
                        6.0 + 70.0 * age,
                        3.0 * (1.0 - age / 0.25) + 0.5,
                        bold::WHITE,
                        1.0 - age / 0.25,
                    );
                    px::chips(img, c, age, 0.25, 7, 24.0, seed(e), BRASS);
                }
                "fx_shot_gone" if age < 0.25 && e.i(6) >= 1 => {
                    let c = bold::at(cam, e.f(4), e.f(5), 0.5);
                    spark(img, c, 16.0, age, 0.22, bold::WHITE);
                    px::chips(img, c, age, 0.25, 8, 28.0, seed(e), COPPER);
                }
                // ---------------------------------------------------- the hand in the bell
                "fx_punch_wind" => {
                    let (hook, secs) = (e.i(3) == 1, e.f(4));
                    if age < secs {
                        let u = age / secs;
                        let aim = punch_lock.filter(|l| l.0 >= e.t).map_or(live_aim, |l| l.1);
                        if hook {
                            lane(img, drawn, cam, me_w, aim, 3.1, 0.5, u, t, RED);
                        }
                        let sc = if hook { 0.6 + 0.6 * u } else { 0.7 };
                        let g = Glove {
                            p: me_w,
                            aim,
                            d: R * 0.95 + 0.3 * sc - if hook { 0.25 * u } else { 0.12 * u },
                            scale: sc,
                            pose: 0.0,
                            wob: if hook { 0.1 * dmath::sin(t * 70.0) * u } else { 0.0 },
                            light: 1.0 + 0.3 * u,
                        };
                        HornLook::bold_glove(img, cam, &g, col);
                    }
                }
                "punch" if age < 0.32 => {
                    let (hook, aim, ext, landed) = (e.i(3) == 1, e.f(4), e.f(5), e.i(6) == 1);
                    let sc = if hook { 1.2 } else { 0.7 };
                    let full = (ext - 0.2 * sc).max(R + 0.3);
                    let d = if age < 0.04 {
                        R + (full - R) * (age / 0.04)
                    } else if age < 0.14 {
                        full
                    } else {
                        full + (R * 0.8 - full) * bold::ease_out((age - 0.14) / 0.18)
                    };
                    let g = Glove {
                        p: me_w,
                        aim,
                        d,
                        scale: sc
                            * if age > 0.14 {
                                1.0 - 0.5 * (age - 0.14) / 0.18
                            } else {
                                1.0
                            },
                        pose: 0.0,
                        wob: 0.0,
                        light: 1.0 + 0.5 * dmath::exp(-age / 0.06),
                    };
                    HornLook::bold_glove(img, cam, &g, col);
                    let tip = add(me_w, dirw(aim), full + 0.45 * sc);
                    let c = bold::at(cam, tip[0], tip[1], R);
                    if landed {
                        spark(img, c, if hook { 26.0 } else { 13.0 }, age, 0.22, bold::WHITE);
                        px::chips(
                            img,
                            c,
                            age,
                            0.3,
                            if hook { 12 } else { 6 },
                            if hook { 40.0 } else { 20.0 },
                            seed(e),
                            BRASS,
                        );
                    } else if age < 0.14 {
                        let sd = scr_dir(cam, tip, dirw(aim), R);
                        px::speed_lines(img, c, 6.0, sd, 12.0, 3, bold::WHITE, 0.7);
                    }
                }
                // ---------------------------------------------------- uncoiled
                "fx_lash_wind" => {
                    let (secs, dirn) = (e.f(3), e.f(4));
                    if age < secs {
                        let u = age / secs;
                        let aim = lash_lock.filter(|l| l.0 >= e.t).map_or(live_aim, |l| l.1);
                        let (a0, a1) = (aim - LASH_HALF, aim + LASH_HALF);
                        let alpha = 0.4 + 0.6 * u;
                        // the arc it will cross, and the tip's band in red
                        floor_line(
                            img,
                            drawn,
                            &world_arc(cam, me_w, LASH_R, a0, a1, 24, 0.02),
                            2.4,
                            RED,
                            alpha,
                            true,
                        );
                        floor_line(
                            img,
                            drawn,
                            &world_arc(cam, me_w, TIP_IN, a0, a1, 20, 0.02),
                            1.6,
                            RED,
                            alpha * 0.8,
                            false,
                        );
                        for a in [a0, a1] {
                            floor_line(
                                img,
                                drawn,
                                &[fl(cam, add(me_w, dirw(a), 0.8)), fl(cam, add(me_w, dirw(a), LASH_R))],
                                1.6,
                                bold::WHITE,
                                alpha * 0.7,
                                false,
                            );
                        }
                        for j in 0..9 {
                            let a = a0 + (a1 - a0) * (f64::from(j) + 0.5) / 9.0;
                            floor_line(
                                img,
                                drawn,
                                &[
                                    fl(cam, add(me_w, dirw(a), TIP_IN + 0.1)),
                                    fl(cam, add(me_w, dirw(a), LASH_R - 0.1)),
                                ],
                                1.4,
                                RED,
                                alpha * 0.55,
                                false,
                            );
                        }
                        // the tube rears back on the side it starts from, coiled
                        let start = aim - dirn * LASH_HALF;
                        let coil: Vec<P2> = (0..=40)
                            .map(|i| {
                                let s = f64::from(i) / 40.0;
                                let a = start - dirn * (0.5 + 2.6 * s) * (0.4 + 0.6 * u);
                                let rr = R * 0.9 + (0.25 + 0.55 * s) * (0.5 + 0.5 * u);
                                bold::at(
                                    cam,
                                    me_w[0] + rr * dmath::cos(a),
                                    me_w[1] + rr * dmath::sin(a),
                                    R + 0.5 * s,
                                )
                            })
                            .collect();
                        px::ink_polyline(img, &coil, 4.2, BRASS, 1.0);
                        if let Some(&end) = coil.last() {
                            px::ink_disc(img, end, 6.5, BRASS, 1.0);
                            px::disc(img, end, 3.4, COPPER_DK, 1.0);
                        }
                    }
                }
                "lash" if age < e.f(5) + 0.24 => {
                    let (a0, a1, dur, dirn) = (e.f(3), e.f(4), e.f(5), e.f(6));
                    let s = (age / dur).min(1.0);
                    let cur = a0 + (a1 - a0) * s;
                    let back = ((age - dur) / 0.24).clamp(0.0, 1.0);
                    let len = LASH_R * (1.0 - 0.75 * bold::ease_out(back));
                    // the swoosh it leaves
                    if s > 0.05 {
                        let fade = 1.0 - back;
                        for (rr, w, a) in [
                            (LASH_R - 0.1, 7.0, 0.55),
                            (LASH_R - 0.45, 4.0, 0.3),
                            (TIP_IN + 0.2, 2.5, 0.2),
                        ] {
                            let arc = world_arc(
                                cam,
                                me_w,
                                rr,
                                cur - dirn * 0.9 * s.min(0.6) * 2.0 * LASH_HALF,
                                cur,
                                18,
                                R,
                            );
                            px::polyline(img, &arc, w * fade, bold::pale(BRASS), a * fade);
                        }
                    }
                    // the tube: it lags behind toward the tip
                    let lag = 0.55 * (1.0 - s) * (1.0 - back);
                    let tube: Vec<P2> = (0..=22)
                        .map(|i| {
                            let q = f64::from(i) / 22.0;
                            let a = cur - dirn * lag * q * q;
                            let rr = R * 0.8 + (len - R * 0.8) * q;
                            bold::at(cam, me_w[0] + rr * dmath::cos(a), me_w[1] + rr * dmath::sin(a), R)
                        })
                        .collect();
                    px::ink_polyline(img, &tube, 5.0, BRASS, 1.0);
                    px::polyline(img, &tube, 1.4, bold::WHITE, 0.8);
                    if let Some(&end) = tube.last() {
                        px::ink_disc(img, end, 9.0, BRASS, 1.0);
                        px::disc(img, end, 5.0, COPPER_DK, 1.0);
                        px::disc(img, (end.0 - 2.5, end.1 - 2.5), 2.0, bold::WHITE, 0.9);
                    }
                }
                "fx_lash_hit" if age < 0.28 => {
                    let c = bold::at(cam, e.f(4), e.f(5), R);
                    let tip = e.i(3) == 2;
                    spark(img, c, if tip { 28.0 } else { 13.0 }, age, 0.24, bold::WHITE);
                    px::chips(
                        img,
                        c,
                        age,
                        0.28,
                        if tip { 12 } else { 6 },
                        if tip { 42.0 } else { 20.0 },
                        seed(e),
                        BRASS,
                    );
                }
                "fx_plant_land" if age < 0.3 => {
                    puff(
                        img,
                        drawn,
                        cam,
                        [e.f(3), e.f(4)],
                        0.2,
                        0.75,
                        age,
                        0.3,
                        bold::pale(COPPER),
                    );
                }
                // ---------------------------------------------------- add-ons
                "crack" if age < 0.34 => {
                    let c = bold::at(cam, e.f(3), e.f(4), R);
                    let u = age / 0.34;
                    let r = ppu * (0.7 + 1.9 * bold::ease_out(u));
                    let jag = px::star_points(c, r, r * 0.72, 11, e.t * 3.0);
                    let mut ring = jag.clone();
                    ring.push(jag[0]);
                    px::ink_polyline(img, &ring, 3.4 * (1.0 - u) + 0.8, bold::WHITE, 1.0 - u * u);
                    for j in 0..5_u64 {
                        // cracks run out from it
                        let a = TAU * (j as f64 + px::rnd(seed(e), j)) / 5.0;
                        let mut pts = vec![c];
                        for q in 1..=4 {
                            let rr = r * f64::from(q) / 4.0;
                            let off = (px::rnd(seed(e) + j, q as u64) - 0.5) * 0.5;
                            pts.push((c.0 + rr * dmath::cos(a + off), c.1 + rr * 0.6 * dmath::sin(a + off)));
                        }
                        px::polyline(img, &pts, 1.6, BRASS, 1.0 - u);
                    }
                }
                "chord" if age < 0.45 => {
                    let c = bold::at(cam, e.f(3), e.f(4), R);
                    let u = age / 0.45;
                    for j in 0..4 {
                        // four voices come down on it
                        let x = c.0 + (f64::from(j) - 1.5) * 9.0;
                        let top = c.1 - 150.0 * (1.0 - bold::ease_out((age / 0.12).min(1.0)));
                        px::line(
                            img,
                            (x, top - 120.0),
                            (x, c.1),
                            4.0 * (1.0 - u),
                            bold::light(BRASS),
                            0.85 * (1.0 - u),
                        );
                    }
                    px::ink_ring(
                        img,
                        c,
                        10.0 + 70.0 * bold::ease_out(u),
                        3.0 * (1.0 - u) + 0.6,
                        BRASS,
                        1.0 - u,
                    );
                    for j in 0..4 {
                        let a = -PI / 2.0 + (f64::from(j) - 1.5) * 0.7;
                        let q = (c.0 + 60.0 * u * dmath::cos(a), c.1 + 60.0 * u * dmath::sin(a) - 10.0);
                        px::note(img, q, bold::WHITE, 1.0 - u);
                    }
                }
                // ---------------------------------------------------- the stopped horn
                "stopped" if age < e.f(3) => {
                    let u = age / e.f(3);
                    let c = bold::at(cam, me_w[0], me_w[1], R);
                    let r = ppu * (R + 0.2 + 0.05 * dmath::sin(t * 14.0));
                    px::ink_ring(img, c, r, 2.4, COPPER, 0.9);
                    px::arc(
                        img,
                        c,
                        r + 4.0,
                        2.0,
                        -PI / 2.0,
                        -PI / 2.0 + TAU * (1.0 - u),
                        bold::WHITE,
                        0.9,
                    );
                }
                "fx_stop_end" if age < 0.3 => {
                    puff(img, drawn, cam, me_w, 0.7, 2.0, age, 0.3, bold::WHITE);
                }
                // ---------------------------------------------------- the mute
                "mute" if age < e.f(3) => {
                    let u = age / e.f(3);
                    let aim = mute_lock.filter(|l| l.0 >= e.t).map_or(live_aim, |l| l.1);
                    if mute_lock.is_some_and(|l| l.0 >= e.t) {
                        lane(img, drawn, cam, me_w, aim, 6.5, 0.45, u, t, RED);
                    } else {
                        let pts = [fl(cam, add(me_w, dirw(aim), 0.9)), fl(cam, add(me_w, dirw(aim), 6.0))];
                        floor_line(img, drawn, &pts, 1.8, bold::WHITE, 0.3 + 0.5 * u, false);
                    }
                    // the mute swells in the bell
                    let sh = 0.03 * u * dmath::sin(t * 90.0);
                    self.mute_cone(
                        img,
                        cam,
                        add(me_w, dirw(aim), R * 0.75 + sh),
                        aim,
                        0.7 + 0.5 * u,
                        1.0 + 0.5 * u,
                    );
                    let c = bold::at(cam, me_w[0], me_w[1], R);
                    for j in 0..3 {
                        let rr = ppu * (R + 0.15) + 5.0 * f64::from(j) + 6.0 * (t * 6.0).fract();
                        px::ring(img, c, rr, 1.2, bold::WHITE, 0.5 * u * (1.0 - f64::from(j) / 3.0));
                    }
                }
                // ---------------------------------------------------- the plug
                "plug" if age < e.f(3) => {
                    let u = age / e.f(3);
                    let aim = plug_lock.filter(|l| l.0 >= e.t).map_or(live_aim, |l| l.1);
                    lane(img, drawn, cam, me_w, aim, 4.8, 0.45, u, t, RED);
                    let g = Glove {
                        p: me_w,
                        aim,
                        d: R * 0.95 + 0.25 - 0.2 * u,
                        scale: 0.9,
                        pose: 1.0,
                        wob: 0.06 * dmath::sin(t * 60.0) * u,
                        light: 1.0 + 0.3 * u,
                    };
                    HornLook::bold_glove(img, cam, &g, col);
                }
                "plug_out" if age < 0.22 && e.i(5) != 1 => {
                    let d = if age < 0.05 {
                        R + (e.f(4) - R) * age / 0.05
                    } else {
                        e.f(4) * (1.0 - (age - 0.05) / 0.17) + R * 0.8
                    };
                    let g = Glove {
                        p: me_w,
                        aim: e.f(3),
                        d,
                        scale: 0.9,
                        pose: 1.0,
                        wob: 0.0,
                        light: 1.0,
                    };
                    HornLook::bold_glove(img, cam, &g, col);
                }
                "fx_plug_off" if age < 0.25 => {
                    if let Some(d) = foe {
                        px::chips(img, d.s, age, 0.25, 8, 30.0, seed(e), COPPER);
                        px::ring(img, d.s, d.rp + 40.0 * age, 2.0, COPPER, 1.0 - age / 0.25);
                    }
                }
                // ---------------------------------------------------- the rip
                "ripdash" | "fx_rip_turn" if age < e.f(3) => {
                    let u = age / e.f(3);
                    if let Some((tl, from, to)) = rip_lock
                        && tl >= e.t
                    {
                        let aim = dmath::atan2(to[1] - from[1], to[0] - from[0]);
                        lane(img, drawn, cam, me_w, aim, dist(me_w, to), 0.62, u, t, RED);
                    } else {
                        let pts = [
                            fl(cam, add(me_w, dirw(live_aim), 0.9)),
                            fl(cam, add(me_w, dirw(live_aim), 5.0)),
                        ];
                        floor_line(img, drawn, &pts, 2.0, bold::WHITE, 0.3 + 0.5 * u, false);
                    }
                    let c = bold::at(cam, me_w[0], me_w[1], R);
                    px::ring(img, c, ppu * (R + 0.5 - 0.3 * u), 2.0, bold::WHITE, 0.4 + 0.5 * u);
                }
                "rip_go" if age < e.f(8) + 0.45 => {
                    let (from, to, dur) = ([e.f(4), e.f(5)], [e.f(6), e.f(7)], e.f(8));
                    let s = (age / dur).min(1.0);
                    let after = (age - dur).max(0.0) / 0.45;
                    let up = e.i(3) == 0;
                    // eight harmonics light along the way as it passes
                    for j in 0..8 {
                        let q = (f64::from(j) + 0.5) / 8.0;
                        if q <= s {
                            let w = lerp(from, to, q);
                            let c = bold::at(cam, w[0], w[1], R);
                            let since = age - q * dur;
                            let kk = (1.0 - since / 0.5).max(0.0) * (1.0 - after);
                            let step = if up { f64::from(j) } else { 7.0 - f64::from(j) };
                            let hue: V3 = std::array::from_fn(|i| COPPER[i] + (255.0 - COPPER[i]) * step / 8.0);
                            px::ink_ring(img, c, ppu * R * (0.55 + 0.5 * since.min(0.5)), 2.6 * kk + 0.4, hue, kk);
                            px::note(img, (c.0, c.1 - ppu * 0.9 - 30.0 * since), bold::WHITE, kk);
                        }
                    }
                    if s < 1.0 {
                        let c = bold::at(cam, me_w[0], me_w[1], R);
                        let sd = scr_dir(cam, me_w, [from[0] - to[0], from[1] - to[1]], R);
                        px::speed_lines(img, c, ppu * R, sd, 46.0, 7, bold::WHITE, 0.9);
                    }
                }
                // ---------------------------------------------------- the wall of sound
                "wall" => {
                    let (axis, sign, door, secs, speed, dh) = (e.i(3) as usize, e.f(4), e.f(5), e.f(6), e.f(7), e.f(8));
                    let go = age - secs;
                    let pos = if go < 0.0 { -A * sign } else { (-A + speed * go) * sign };
                    if pos.abs() <= A + 0.05 {
                        let rise = if go < 0.0 { 0.25 + 0.75 * (age / secs) } else { 1.0 };
                        let h = 1.25 * rise;
                        let pt = |lat: f64, y: f64| {
                            let mut w = [0.0, 0.0];
                            w[axis] = pos;
                            w[1 - axis] = lat;
                            bold::at(cam, w[0], w[1], y)
                        };
                        for (lo, hi) in [(-A, door - dh), (door + dh, A)] {
                            if hi - lo < 0.15 {
                                continue;
                            }
                            // a sheet of sound: fluted, bright along its top
                            px::poly(
                                img,
                                &[pt(lo, 0.02), pt(hi, 0.02), pt(hi, h), pt(lo, h)],
                                bold::light(BRASS),
                                0.3,
                            );
                            let n = ((hi - lo) / 0.3).ceil() as i64;
                            for j in 0..=n {
                                let lat = lo + (hi - lo) * j as f64 / n as f64;
                                let wob = 0.08 * dmath::sin(t * 18.0 + j as f64 * 1.3);
                                px::line(img, pt(lat, 0.02), pt(lat, h + wob), 1.4, BRASS, 0.75);
                            }
                            px::ink_line(img, pt(lo, h), pt(hi, h), 3.0, bold::WHITE, 1.0);
                            px::line(img, pt(lo, 0.02), pt(hi, 0.02), 2.2, BRASS, 0.9);
                        }
                        // the door: two posts and the way through, in white
                        for lat in [door - dh, door + dh] {
                            px::ink_line(img, pt(lat, 0.02), pt(lat, h + 0.15), 3.4, bold::WHITE, 1.0);
                            px::ink_disc(img, pt(lat, h + 0.15), 4.0, bold::WHITE, 1.0);
                        }
                        let far = |along: f64| {
                            let mut w = [0.0, 0.0];
                            w[axis] = along;
                            w[1 - axis] = door;
                            fl(cam, w)
                        };
                        let ahead = (pos - sign * 1.2).clamp(-A, A);
                        if (t * 4.0).fract() < 0.6 || go >= 0.0 {
                            px::arrow(img, far(ahead), far(pos - sign * 0.15), 3.0, 9.0, bold::WHITE, 0.9);
                        }
                    }
                }
                "fx_wall_pass" if age < 0.3 => {
                    let c = bold::at(cam, e.f(5), e.f(6), R);
                    if e.i(3) == 1 {
                        px::ink_ring(img, c, 14.0 + 50.0 * age, 2.0, bold::WHITE, 1.0 - age / 0.3);
                        for j in 0..4_u64 {
                            let a = TAU * (j as f64 / 4.0) + 0.6;
                            px::glint(
                                img,
                                (c.0 + 26.0 * dmath::cos(a), c.1 + 26.0 * dmath::sin(a)),
                                5.0,
                                bold::WHITE,
                                1.0 - age / 0.3,
                            );
                        }
                    } else if e.i(4) == 1 {
                        spark(img, c, 30.0, age, 0.26, bold::WHITE);
                        px::chips(img, c, age, 0.3, 14, 46.0, seed(e), BRASS);
                    }
                }
                // ---------------------------------------------------- the flick done right
                "fx_flick_right" if age < e.f(3) => {
                    lane(
                        img,
                        drawn,
                        cam,
                        me_w,
                        live_aim,
                        e.f(4) + 0.9,
                        0.55,
                        age / e.f(3),
                        t,
                        RED,
                    );
                }
                "fx_pin" if age < 0.3 => {
                    let c = bold::at(cam, e.f(4), e.f(5), R);
                    spark(img, c, 24.0, age, 0.26, bold::WHITE);
                    px::ink_ring(
                        img,
                        c,
                        8.0 + 80.0 * age,
                        3.0 * (1.0 - age / 0.3) + 0.5,
                        BRASS,
                        1.0 - age / 0.3,
                    );
                    px::chips(img, c, age, 0.3, 10, 40.0, seed(e), COPPER);
                }
                // ---------------------------------------------------- the section
                "fx_sec_tell" if age < e.f(5) + 0.3 => {
                    let (i, wall, secs, half) = (e.i(3), e.i(4), e.f(5), e.f(6));
                    let ax = usize::from(wall % 2 == 0);
                    let lock = sec_lock.iter().rev().find(|l| l.0 == i).map(|l| l.1);
                    let coord = lock.unwrap_or(foe_w[1 - ax].clamp(-A + half, A - half));
                    let from_side = if wall == 0 || wall == 1 { 1.0 } else { -1.0 };
                    let both = wall >= 4;
                    let pt = |along: f64, lat: f64| {
                        let mut w = [0.0, 0.0];
                        w[ax] = along;
                        w[1 - ax] = coord + lat;
                        w
                    };
                    let u = (age / secs).min(1.0);
                    if age < secs {
                        let aim = if ax == 0 {
                            if from_side > 0.0 { PI } else { 0.0 }
                        } else {
                            -from_side * PI / 2.0
                        };
                        let hue = if lock.is_some() { RED } else { BRASS };
                        lane(img, drawn, cam, pt(from_side * A, 0.0), aim, 2.0 * A, half, u, t, hue);
                    }
                    // the players on the ropes
                    let pop =
                        bold::ease_out((age / 0.18).min(1.0)) * (1.0 - ((age - secs - 0.1) / 0.2).clamp(0.0, 1.0));
                    for side in if both { vec![1.0, -1.0] } else { vec![from_side] } {
                        let w = pt(side * (A + 0.1), 0.0);
                        let c = bold::at(cam, w[0], w[1], 0.75);
                        let sz = 0.42 * bold::px_per_unit(cam, w[0], w[1], 0.75) * pop * if both { 1.25 } else { 1.0 };
                        let mut inw = [0.0, 0.0];
                        inw[ax] = -side;
                        if sz > 1.0 {
                            mini_horn(
                                img,
                                c,
                                sz,
                                scr_dir(cam, w, inw, 0.75),
                                if age >= secs { 1.0 } else { 0.5 * u },
                            );
                        }
                    }
                }
                "sec_blast" if age < 0.3 => {
                    let (wall, coord, half) = (e.i(4), e.f(5), e.f(6));
                    let ax = usize::from(wall % 2 == 0);
                    let kk = 1.0 - age / 0.3;
                    let pt = |along: f64, lat: f64| {
                        let mut w = [0.0, 0.0];
                        w[ax] = along;
                        w[1 - ax] = coord + lat;
                        bold::at(cam, w[0], w[1], R * 0.8)
                    };
                    px::poly(
                        img,
                        &[
                            pt(-A, -half * kk),
                            pt(A, -half * kk),
                            pt(A, half * kk),
                            pt(-A, half * kk),
                        ],
                        bold::light(BRASS),
                        0.6 * kk,
                    );
                    px::ink_line(img, pt(-A, 0.0), pt(A, 0.0), 7.0 * kk + 1.0, bold::WHITE, 1.0);
                    if e.i(7) == 1
                        && let Some(d) = foe
                    {
                        spark(img, d.s, 28.0, age, 0.26, bold::WHITE);
                        px::chips(img, d.s, age, 0.3, 12, 44.0, seed(e), BRASS);
                    }
                }
                // ---------------------------------------------------- through the tubing
                "tubing" if age < e.f(3) => {
                    let u = age / e.f(3);
                    let c = bold::at(cam, me_w[0], me_w[1], R);
                    for j in 0..10_u64 {
                        // the air is pulled in
                        let a = TAU * j as f64 / 10.0 + 0.3;
                        let s = ((t * 2.6 + px::rnd(j, 3)).fract()).min(1.0);
                        let r0 = e.f(4) * (1.0 - s);
                        let r1 = (r0 - 0.4).max(R);
                        if r0 > R + 0.1 {
                            floor_line(
                                img,
                                drawn,
                                &[fl(cam, add(me_w, dirw(a), r0)), fl(cam, add(me_w, dirw(a), r1))],
                                1.8,
                                bold::WHITE,
                                0.3 + 0.6 * u,
                                false,
                            );
                        }
                    }
                    px::ring(img, c, ppu * (R + 0.25), 2.0, RED, 0.5 + 0.5 * u);
                }
                "tube_in" if age < e.f(3) + 0.2 => {
                    let (ride, th0) = (e.f(3), e.f(4));
                    let u = (age / ride).min(1.0);
                    let fade = 1.0 - ((age - ride) / 0.2).clamp(0.0, 1.0);
                    let grow = bold::ease_out((age / 0.15).min(1.0));
                    // the pipe: two rails round the Horn, two full turns, with the enemy between them
                    for (rr, w, a) in [(0.72, 3.2, 1.0), (1.3, 3.8, 1.0), (1.01, 14.0, 0.16)] {
                        let rail = world_arc(cam, me_w, rr * grow, th0, th0 + TAU, 40, R);
                        if a > 0.5 {
                            px::ink_polyline(img, &rail, w, BRASS, fade);
                        } else {
                            px::polyline(img, &rail, w, bold::light(BRASS), a * fade);
                        }
                    }
                    for n in 1..=4_i64 {
                        // four valves, each lights as it passes
                        let th = th0 + TAU * 2.0 * (n as f64 * 0.2);
                        let w = add(me_w, dirw(th), 1.42 * grow);
                        let c = bold::at(cam, w[0], w[1], R);
                        let hit = valve.iter().find(|v| v.0 == n).map(|v| t - v.1);
                        let down = hit.map_or(0.0, |h| (1.0 - h / 0.2).max(0.0));
                        px::ink_line(
                            img,
                            (c.0, c.1 - 13.0 + 6.0 * down),
                            (c.0, c.1 + 3.0),
                            6.0,
                            if hit.is_some() { bold::WHITE } else { BRASS },
                            fade,
                        );
                        px::ink_disc(img, (c.0, c.1 - 14.0 + 6.0 * down), 5.0, COPPER, fade);
                        if let Some(h) = hit
                            && h < 0.25
                        {
                            spark(img, c, 15.0, h, 0.22, bold::WHITE);
                        }
                    }
                    // which turn it is on
                    let c = bold::at(cam, me_w[0], me_w[1], R);
                    px::arc(
                        img,
                        c,
                        ppu * 1.55,
                        2.2,
                        -PI / 2.0,
                        -PI / 2.0 + TAU * u,
                        bold::WHITE,
                        0.9 * fade,
                    );
                }
                "tube_out" if age < 0.3 => {
                    let c = bold::at(cam, me_w[0], me_w[1], R);
                    let sd = scr_dir(cam, me_w, [e.f(3), e.f(4)], R);
                    px::speed_lines(
                        img,
                        (c.0 + sd.0 * ppu, c.1 + sd.1 * ppu),
                        ppu * 0.5,
                        (-sd.0, -sd.1),
                        50.0,
                        8,
                        bold::WHITE,
                        1.0 - age / 0.3,
                    );
                    px::ink_ring(
                        img,
                        c,
                        ppu * (R + 2.5 * age),
                        3.0 * (1.0 - age / 0.3) + 0.5,
                        BRASS,
                        1.0 - age / 0.3,
                    );
                }
                _ => {}
            }
        }

        // ---- everything shot
        for s in &shots {
            let age = t - s.5;
            let q = add(s.1, s.2, s.3 * age);
            if q[0].abs() > A + 0.2 || q[1].abs() > A + 0.2 {
                continue;
            }
            let c = bold::at(cam, q[0], q[1], R * 0.85);
            let sd = scr_dir(cam, q, s.2, R * 0.85);
            match s.4 {
                0 => {
                    // a banked note: a comet of brass, hotter after every rope
                    let hot = (s.6 as f64 / 3.0).min(1.0);
                    let core: V3 = std::array::from_fn(|i| BRASS[i] + ([255.0, 236.0, 150.0][i] - BRASS[i]) * hot);
                    for j in (1..7).rev() {
                        let back = add(q, s.2, -0.11 * f64::from(j));
                        if (back[0] - s.1[0]) * s.2[0] + (back[1] - s.1[1]) * s.2[1] > 0.0 {
                            let cb = bold::at(cam, back[0], back[1], R * 0.85);
                            px::disc(
                                img,
                                cb,
                                7.5 - f64::from(j),
                                if j > 3 { COPPER } else { BRASS },
                                0.8 - 0.1 * f64::from(j),
                            );
                        }
                    }
                    px::ink_disc(img, c, 8.5 + 1.5 * hot, core, 1.0);
                    px::disc(img, c, 5.0, COPPER, 0.55 * (1.0 - hot));
                    px::disc(img, (c.0 - 2.4, c.1 - 2.4), 2.6, bold::WHITE, 0.95);
                    if s.6 == 0 {
                        // not live yet: it is on its way to the rope
                        px::ring(img, c, 12.0, 1.4, bold::WHITE, 0.6);
                    }
                }
                1 => {
                    // a stopped note sent back: copper, with the stopped sign on it
                    px::line(img, (c.0 - sd.0 * 14.0, c.1 - sd.1 * 14.0), c, 3.0, COPPER, 0.7);
                    px::ink_disc(img, c, 6.5, COPPER, 1.0);
                    px::cross(img, c, 3.6, 1.6, bold::WHITE, 1.0);
                }
                _ => {
                    self.mute_cone(img, cam, q, dmath::atan2(s.2[1], s.2[0]), 1.2, 1.0);
                    px::speed_lines(img, c, 10.0, (-sd.0, -sd.1), 34.0, 6, bold::WHITE, 0.9);
                    for j in 1..5 {
                        let back = add(q, s.2, -0.22 * f64::from(j));
                        let cb = bold::at(cam, back[0], back[1], R * 0.85 + 0.05 * f64::from(j));
                        px::disc(img, cb, 4.0 + f64::from(j), bold::WHITE, 0.4 - 0.08 * f64::from(j));
                    }
                }
            }
        }

        // ---- the hounds
        for (id, q, th, state) in self.hounds_at(p, t) {
            let sd = scr_dir(cam, q, dirw(th), 0.3);
            let face = if sd.0 >= 0.0 { 1.0 } else { -1.0 };
            let y = if state == 2 { 0.5 } else { 0.34 };
            let c = bold::at(cam, q[0], q[1], y);
            let s = 0.42 * bold::px_per_unit(cam, q[0], q[1], y) * (0.66 + 0.34 * sd.0.abs());
            let ph = t * 22.0 + id as f64 * 1.7;
            let (stretch, low) = match state {
                1 => (0.0, 1.0),
                2 => (1.0, 0.0),
                3 => (0.0, 0.4),
                _ => (0.0, 0.0),
            };
            if state == 2 {
                px::speed_lines(img, c, s, (-sd.0, -sd.1), 30.0, 5, bold::WHITE, 0.9);
            }
            hound(
                img,
                c,
                s,
                face,
                if state == 1 || state == 3 { 0.0 } else { ph },
                stretch,
                low,
                if state == 1 {
                    0.5 + 0.5 * dmath::sin(t * 40.0)
                } else {
                    0.0
                },
            );
        }

        // ---- the chord: four lights over the Horn, one for every voice sounding
        if chord.0 > 0 && t - chord.1 < 2.6 {
            let c = bold::at(cam, me_w[0], me_w[1], R * 2.0 + 0.5);
            for j in 0..4 {
                let q = (
                    c.0 + (f64::from(j) - 1.5) * 13.0,
                    c.1 - 3.0 * dmath::sin(t * 6.0 + f64::from(j)),
                );
                if i64::from(j) < chord.0 {
                    px::ink_disc(img, q, 5.0, BRASS, 1.0);
                    px::disc(img, (q.0 - 1.4, q.1 - 1.4), 1.5, bold::WHITE, 0.9);
                } else {
                    px::ring(img, q, 4.5, 1.4, bold::WHITE, 0.6);
                }
            }
        }

        // ---- the plug sits on the enemy
        if let (Some((t_on, dur)), Some(d)) = (plug_on, foe)
            && t - t_on < dur
        {
            let sq = (1.0 - (t - squeeze) / 0.2).clamp(0.0, 1.0);
            let c = (d.s.0, d.s.1 - d.rp * 0.25);
            let rp = d.rp * (1.0 - 0.06 * sq);
            // the palm over the top, the fingers down its sides
            px::ink_arc(img, d.s, rp * 0.98, rp * 0.34, PI * 1.12, PI * 1.88, COPPER, 1.0);
            for j in 0..4 {
                let a = PI * (1.18 + 0.215 * f64::from(j));
                let p0 = (d.s.0 + rp * 0.95 * dmath::cos(a), d.s.1 + rp * 0.95 * dmath::sin(a));
                let p1 = (p0.0 + 0.1 * rp * dmath::cos(a), p0.1 + rp * (0.75 + 0.1 * sq));
                px::ink_line(img, p0, p1, rp * 0.2, bold::pale(COPPER), 1.0);
            }
            px::ink_line(
                img,
                (c.0 - rp * 0.95, c.1),
                (c.0 - rp * 0.7, c.1 + rp * 0.6),
                rp * 0.2,
                COPPER,
                1.0,
            );
            px::arc(
                img,
                d.s,
                rp + 6.0,
                2.0,
                -PI / 2.0,
                -PI / 2.0 + TAU * (1.0 - (t - t_on) / dur),
                bold::WHITE,
                0.9,
            );
            if sq > 0.0 {
                px::ring(img, d.s, rp + 14.0 * sq, 2.0, bold::WHITE, sq);
            }
        }

        // ---- the rip done right: it leaves itself behind
        if t < rip_until {
            let c = bold::at(cam, me_w[0], me_w[1], R);
            for j in 1..4 {
                let was = p.run.p(p.sim_i((t - 0.07 * f64::from(j)).max(0.0)), k);
                let cb = bold::at(cam, was[0], was[1], R);
                px::ring(
                    img,
                    cb,
                    ppu * R * 0.95,
                    2.0,
                    bold::pale(COPPER),
                    0.6 - 0.15 * f64::from(j),
                );
            }
            px::arc(
                img,
                c,
                ppu * (R + 0.22),
                2.2,
                -PI / 2.0,
                -PI / 2.0 + TAU * ((rip_until - t) / 2.6).min(1.0),
                bold::WHITE,
                0.9,
            );
        }
    }

    /// The mute: a cone with its cork, at `at`, pointing along `aim`.
    fn mute_cone(&self, img: &mut Pic, cam: &Cam, at: W2, aim: f64, len: f64, fat: f64) {
        let u = dirw(aim);
        let n = [-u[1], u[0]];
        let pt = |along: f64, side: f64| {
            bold::at(
                cam,
                at[0] + u[0] * along + n[0] * side,
                at[1] + u[1] * along + n[1] * side,
                R * 0.85,
            )
        };
        let (l, w) = (0.55 * len, 0.3 * fat);
        px::ink_poly(
            img,
            &[pt(-0.1, -w * 0.45), pt(l, -w), pt(l, w), pt(-0.1, w * 0.45)],
            [150.0, 44.0, 40.0],
            1.0,
        );
        px::poly(
            img,
            &[pt(0.0, -w * 0.2), pt(l, -w * 0.55), pt(l, -w * 0.2)],
            [226.0, 96.0, 80.0],
            0.9,
        );
        px::ink_line(img, pt(l, -w), pt(l, w), 3.0, BRASS, 1.0);
        px::ink_line(
            img,
            pt(-0.1, -w * 0.4),
            pt(-0.1, w * 0.4),
            2.6,
            [214.0, 180.0, 130.0],
            1.0,
        );
    }
}

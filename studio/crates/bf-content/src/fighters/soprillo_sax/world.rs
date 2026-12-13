//! SMALL WORLD drawn as the RUN RINGS live wire (QW1, Aedan's pick of the 2026-12-13 restyle): the ropes of the
//! small ring are four live wires on canary posts.
//!
//! The wires slide in from the edge of the ring with the walls, crackling hard while they move. A touch bends the
//! wire out where the enemy hit it (a push, then a spring back with a wobble), the wire flares and a white star and
//! sparks go off on top of the hit flash. Two pips on each post count the eight beats, one going dark each beat and
//! the last one blinking. The Soprillo drags a short piece of the same wire round its laps, and its clip of the
//! enemy on the way past is a small white star. When the ring opens the wires fly out and break into falling
//! pieces, the way a RUN RINGS ring breaks. Outside the small ring the picture is a little darker.
//!
//! Only the picture: the fight and its sound are the same as before (`bf_sim::brain::soprillo` keeps the walls,
//! the zaps and the laps).

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold;
use bf_picture::bold::px::{self, Surface};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Pic};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::A;

use super::attacks::{Cx, INK, P2, WHITE, recent, seed_of, walk};
use super::look::CANARY;
use super::specials::ring_rows;
use super::wire::{Rx, SPENT, bits, ink_sq, part, rx, sq, star, step_bolt};

/// The two strands' heights (ring units).
const STRANDS: [f64; 2] = [0.24, 0.5];
/// The posts' height.
const POST: f64 = 0.62;
/// How long a touch bends its wire, and how far out at most (ring units).
const BEND: f64 = 0.45;
const BEND_OUT: f64 = 0.22;
/// How long the broken wires take to fall.
const FALL: f64 = 0.45;
/// How long a piece of wire the Soprillo drags (seconds of its path).
const TRAIL: f64 = 0.26;
/// How much darker the picture is outside the small ring.
const DIM: f64 = 0.3;

/// SMALL WORLD at a moment: its event's numbers, and when the ropes break.
struct World {
    t0: f64,
    close: f64,
    hold: f64,
    small: f64,
    full: f64,
    spin: f64,
    /// When the eight beats end and the ropes break.
    t_break: f64,
}

impl World {
    /// The ropes' half-size at `t`: closing with the walls, held, then thrown back out as they break.
    fn a(&self, t: f64) -> f64 {
        let age = t - self.t0;
        if age < self.close {
            self.full + (self.small - self.full) * (age / self.close).max(0.0)
        } else if t < self.t_break {
            self.small
        } else {
            self.small + (self.full - self.small) * 0.6 * bold::ease_out(((t - self.t_break) / 0.3).min(1.0))
        }
    }

    /// Beats gone of the eight (0 to 8).
    fn gone(&self, t: f64) -> usize {
        let held = t - self.t0 - self.close;
        if t >= self.t_break {
            8
        } else if held <= 0.0 {
            0
        } else {
            ((held / (self.hold / 8.0)) as usize).min(8)
        }
    }
}

/// The fighter's SMALL WORLD at `t`, from the moment it begins until its broken wires have fallen.
fn world(p: &PictureCtx, k: usize, t: f64) -> Option<World> {
    let mut on: Option<&Event> = None;
    let mut ended = None;
    for e in recent(p, k, t, 9.0) {
        match e.kind.as_str() {
            "world" => {
                on = Some(e);
                ended = None;
            }
            "world_end" => ended = Some(e.t),
            _ => {}
        }
    }
    let e = on?;
    let (close, hold) = (e.f(3), e.f(4));
    let t_break = (e.t + close + hold).min(ended.unwrap_or(f64::INFINITY));
    (t < t_break + FALL).then(|| World {
        t0: e.t,
        close,
        hold,
        small: e.f(6),
        full: e.f(7),
        spin: e.f(8),
        t_break,
    })
}

/// A point on side `i` of the square of half-size `a` (0: x = a, 1: x = -a, 2: z = a, 3: z = -a), `s` from -1 to
/// 1 along it, pushed `out` further from the middle.
fn side(i: usize, a: f64, s: f64, out: f64) -> [f64; 2] {
    let sg = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    if i < 2 {
        [sg * (a + out), s * a]
    } else {
        [s * a, sg * (a + out)]
    }
}

/// The side a ring point is up against, and how far along it (-1 to 1).
fn side_of(q: [f64; 2], a: f64) -> (usize, f64) {
    let a = a.max(1e-6);
    if q[0].abs() >= q[1].abs() {
        (if q[0] > 0.0 { 0 } else { 1 }, (q[1] / a).clamp(-1.0, 1.0))
    } else {
        (if q[1] > 0.0 { 2 } else { 3 }, (q[0] / a).clamp(-1.0, 1.0))
    }
}

/// The ring direction out of side `i`.
fn out_of(i: usize) -> [f64; 2] {
    [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]][i]
}

/// The newest touch of the ropes (a zap, or the squeeze as they close) younger than `life`, on side `i`: its
/// event and age.
fn touch(p: &PictureCtx, k: usize, t: f64, i: usize, a: f64, life: f64) -> Option<(&Event, f64)> {
    recent(p, k, t, life)
        .filter(|e| (e.kind == "world_zap" || e.kind == "world_squeeze") && side_of([e.f(3), e.f(4)], a).0 == i)
        .last()
        .map(|e| (e, t - e.t))
}

/// Side `i`'s strand at height `y` on the screen, bent out where it was touched.
fn strand(x: &Rx, p: &PictureCtx, k: usize, i: usize, a: f64, y: f64) -> Vec<P2> {
    let n = 24;
    let bend = touch(p, k, x.t, i, a, BEND).map(|(e, age)| {
        let big = if e.kind == "world_squeeze" { 1.35 } else { 1.0 };
        let amp = BEND_OUT
            * big
            * if age < 0.05 {
                age / 0.05
            } else {
                dmath::exp(-(age - 0.05) * 8.0) * dmath::cos((age - 0.05) * 32.0)
            };
        (side_of([e.f(3), e.f(4)], a).1, amp)
    });
    (0..=n)
        .map(|j| {
            let s = -1.0 + 2.0 * f64::from(j) / f64::from(n);
            let out = bend.map_or(0.0, |(at, amp)| {
                let u = (s - at) / 2.0 / 0.14;
                amp * dmath::exp(-u * u)
            });
            let q = side(i, a, s, out);
            bold::at(x.cam, q[0], q[1], y)
        })
        .collect()
}

/// Whether side `i` is away from the camera (drawn behind the balls).
fn far(x: &Rx, i: usize, a: f64) -> bool {
    let q = side(i, a, 0.0, 0.0);
    bold::at(x.cam, q[0], q[1], 0.0).1 < bold::at(x.cam, 0.0, 0.0, 0.0).1
}

/// The corner nearest the camera.
fn near_corner(x: &Rx) -> [f64; 2] {
    let corners = [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]];
    let y = |c: &[f64; 2]| bold::at(x.cam, c[0], c[1], 0.0).1;
    corners
        .into_iter()
        .fold([1.0, 1.0], |b, c| if y(&c) > y(&b) { c } else { b })
}

fn in_quad(q: &[P2; 4], x: f64, y: f64) -> bool {
    let mut sign = 0.0;
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let cr = (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        if cr != 0.0 {
            if sign != 0.0 && cr * sign < 0.0 {
                return false;
            }
            sign = cr;
        }
    }
    true
}

// ------------------------------------------------------------------------------------------ the hooks

/// SMALL WORLD over the picture (`after_grade`, before the other moves): the dim outside, the live wires, the
/// posts and their pips, the wire the Soprillo drags, and the pieces when it opens.
pub(super) fn ink(k: usize, p: &PictureCtx, img: &mut Pic, c: &Cx, f: &FrameCtx<'_>) {
    let x = rx(k, c, f);
    let t = x.t;
    let Some(w) = world(p, k, t) else {
        return;
    };
    let a = w.a(t);
    if t < w.t_break {
        if a >= A - 1e-3 {
            return;
        }
        let amt = ((w.full - a) / (w.full - w.small).max(1e-6)).clamp(0.0, 1.0);
        dim_outside(&x, img, a, amt);
        ropes(&x, p, k, img, &w, a);
        trail(&x, p, k, img, &w);
    } else {
        broken(&x, img, &w, a, t - w.t_break);
    }
}

/// The touches' stars and sparks and the lap's clip, on top of the hit flash, the HP ring and the numbers
/// (`after_post`).
pub(super) fn post(k: usize, p: &PictureCtx, img: &mut Img<u8>, c: &Cx, f: &FrameCtx<'_>) {
    let x = rx(k, c, f);
    let t = x.t;
    if world(p, k, t).is_none() {
        return;
    }
    for e in recent(p, k, t, 0.4) {
        let age = t - e.t;
        match e.kind.as_str() {
            "world_zap" | "world_squeeze" => {
                let big = e.kind == "world_squeeze";
                // the wire is a ball's radius further out than the ball's middle
                let q = [e.f(3), e.f(4)];
                let o = out_of(side_of(q, 1.0).0);
                let at = bold::at(x.cam, q[0] + o[0] * x.foe_r, q[1] + o[1] * x.foe_r, 0.36);
                let seed = seed_of(e);
                if age < 0.1 {
                    let r = (if big { 19.0 } else { 15.0 }) * (0.8 + 0.4 * age / 0.1);
                    star(
                        img,
                        at,
                        r,
                        r * 0.42,
                        8,
                        seed as f64 * 0.7,
                        if big { CANARY } else { WHITE },
                        1.0,
                        2.0,
                    );
                }
                bits(
                    img,
                    at,
                    age,
                    0.35,
                    if big { 14 } else { 9 },
                    175.0,
                    seed,
                    &[CANARY, WHITE],
                    INK,
                    1.2,
                    300.0,
                    0.0,
                    dmath::PI * 2.0,
                );
            }
            "fx_orbit" if age < 0.1 => {
                // where the Soprillo went through the enemy
                let q = [e.f(3), e.f(4)];
                let me = p.run.p(p.sim_i(e.t), k);
                let (dx, dz) = (me[0] - q[0], me[1] - q[1]);
                let l = dmath::hypot(dx, dz).max(1e-6);
                let at = bold::at(x.cam, q[0] + dx / l * x.foe_r, q[1] + dz / l * x.foe_r, 0.45);
                let r = 10.0 * (0.8 + 0.4 * age / 0.1);
                star(img, at, r, r * 0.42, 6, seed_of(e) as f64 * 0.7, WHITE, 1.0, 2.0);
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------------------------------------ the parts

/// A little darker outside the small ring (and outside the room above it, where the balls stand).
fn dim_outside(x: &Rx, img: &mut Pic, a: f64, amt: f64) {
    if amt <= 0.0 {
        return;
    }
    let at = |q: [f64; 2]| bold::at(x.cam, q[0], q[1], 0.0);
    let quad = [at([a, a]), at([a, -a]), at([-a, -a]), at([-a, a])];
    let centre = bold::at(x.cam, 0.0, 0.0, 0.0);
    let up = {
        let hi = bold::at(x.cam, 0.0, 0.0, 1.25);
        (hi.0 - centre.0, hi.1 - centre.1)
    };
    let (y0, y1) = ring_rows(x.c, img);
    let k = 1.0 - DIM * amt;
    let w = img.size().0 as i32;
    for y in y0..=y1 {
        let cy = f64::from(y) + 0.5;
        for px_x in 0..w {
            let cx = f64::from(px_x) + 0.5;
            let lit = in_quad(&quad, cx, cy)
                || in_quad(&quad, cx - up.0 * 0.5, cy - up.1 * 0.5)
                || in_quad(&quad, cx - up.0, cy - up.1);
            if !lit {
                img.dim(px_x, y, k);
            }
        }
    }
}

/// The four live wires on their posts, the far ones behind the balls.
fn ropes(x: &Rx, p: &PictureCtx, k: usize, img: &mut Pic, w: &World, a: f64) {
    let closing = x.t - w.t0 < w.close;
    let near = near_corner(x);
    // far first, behind the balls; then the near ones over them
    for front in [false, true] {
        for i in 0..4 {
            if far(x, i, a) == front {
                continue;
            }
            let hot = if closing || touch(p, k, x.t, i, a, 0.2).is_some() {
                1.0
            } else {
                0.2
            };
            for (j, y) in STRANDS.into_iter().enumerate() {
                let line = strand(x, p, k, i, a, y);
                let seed = (i * 7 + j * 3 + 1) as u64;
                // only the top strand throws sparks
                let sparks = j == 1;
                if front {
                    rope(img, &line, hot, seed, x.f15, sparks);
                } else {
                    rope(&mut x.behind(img, None), &line, hot, seed, x.f15, sparks);
                }
            }
        }
        for c in [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]] {
            let is_near = c == near;
            if is_near != front {
                continue;
            }
            if front {
                post_at(x, img, w, a, c);
            } else {
                post_at(x, &mut x.behind(img, None), w, a, c);
            }
        }
    }
}

/// A canary post at corner `c` with its two pips: the beats count down round the posts from the one nearest the
/// camera, and the last one blinks.
fn post_at<S: Surface + ?Sized>(x: &Rx, s: &mut S, w: &World, a: f64, c: [f64; 2]) {
    let (lo, hi) = (
        bold::at(x.cam, c[0] * a, c[1] * a, 0.0),
        bold::at(x.cam, c[0] * a, c[1] * a, POST),
    );
    px::line(s, lo, hi, 7.0, INK, 1.0);
    px::line(s, lo, hi, 4.0, CANARY, 1.0);
    // the order the pips go dark: nearest post first, then round the ring
    let near = near_corner(x);
    let order = [near, [near[0], -near[1]], [-near[0], -near[1]], [-near[0], near[1]]];
    let Some(n) = order.iter().position(|o| *o == c) else {
        return;
    };
    let gone = w.gone(x.t);
    let last = gone == 7 && ((x.t * 12.0) as u64).is_multiple_of(2);
    // how long ago the newest pip went dark
    let since = x.t - w.t0 - w.close - gone as f64 * w.hold / 8.0;
    for (j, y) in [0.5, 0.3].into_iter().enumerate() {
        let i = n * 2 + j;
        let on = i >= gone && !(last && i == 7);
        let at = bold::at(x.cam, c[0] * a, c[1] * a, y);
        ink_sq(s, at, 2.8, if on { CANARY } else { SPENT }, INK, 1.0);
        if on {
            sq(s, (at.0 - 1.0, at.1 - 1.0), 1.0, WHITE, 1.0);
        } else if i + 1 == gone && since < 0.12 {
            // it goes out with a pop
            star(s, at, 9.0, 3.0, 4, 0.0, WHITE, 1.0, 2.0);
        }
    }
}

/// The piece of live wire the Soprillo drags round its laps: its last moments' path on the floor.
fn trail(x: &Rx, p: &PictureCtx, k: usize, img: &mut Pic, w: &World) {
    let t = x.t;
    if w.spin == 0.0 || t < w.t0 + 0.1 {
        return;
    }
    let from = (t - TRAIL).max(w.t0);
    let (i0, i1) = (p.sim_i(from), p.sim_i(t));
    if i1 <= i0 {
        return;
    }
    // round the middle of the ring: step its angle and radius between the recorded frames, so the arc is smooth
    let mut pts: Vec<[f64; 2]> = (i0..=i1).map(|i| p.run.p(i, k)).collect();
    pts.push(x.c.pos);
    let polar: Vec<(f64, f64)> = pts
        .iter()
        .map(|q| (dmath::hypot(q[0], q[1]), dmath::atan2(q[1], q[0])))
        .collect();
    let mut arc: Vec<[f64; 2]> = Vec::new();
    for win in polar.windows(2) {
        let (r0, a0) = win[0];
        let (r1, mut a1) = win[1];
        while a1 - a0 > dmath::PI {
            a1 -= dmath::PI * 2.0;
        }
        while a1 - a0 < -dmath::PI {
            a1 += dmath::PI * 2.0;
        }
        for s in 0..4 {
            let u = f64::from(s) / 4.0;
            let (r, ang) = (r0 + (r1 - r0) * u, a0 + (a1 - a0) * u);
            arc.push([r * dmath::cos(ang), r * dmath::sin(ang)]);
        }
    }
    arc.push(x.c.pos);
    let line: Vec<P2> = arc.iter().map(|q| bold::at(x.cam, q[0], q[1], 0.05)).collect();
    let mut s = x.behind(img, Some(x.foe_floor()));
    // live near the Soprillo, fizzling into bits of wire at its far end
    rope(&mut s, &part(&line, 0.4, 1.0), 0.7, 3, x.f15, false);
    for (u0, u1) in [(0.05, 0.12), (0.18, 0.25), (0.3, 0.36)] {
        let bit = part(&line, u0, u1);
        px::polyline(&mut s, &bit, 5.0, INK, 1.0);
        px::polyline(&mut s, &bit, 3.0, CANARY, 1.0);
    }
}

/// A live rope: a canary line with a dark edge and a thin white bolt along it, jumping harder the hotter it is
/// (0 to 1), with square sparks hopping off it if `sparks`.
fn rope<S: Surface + ?Sized>(s: &mut S, pts: &[P2], hot: f64, seed: u64, f15: u64, sparks: bool) {
    if pts.len() < 2 {
        return;
    }
    px::polyline(s, pts, 5.0, INK, 1.0);
    px::polyline(s, pts, 3.0, CANARY, 1.0);
    let b = step_bolt(pts, 1.2 + 3.0 * hot, seed + f15 * 7, 7.0);
    px::polyline(s, &b, 2.6 + hot, INK, 1.0);
    px::polyline(s, &b, 1.0 + 0.8 * hot, WHITE, 1.0);
    if !sparks {
        return;
    }
    let rate = 0.08 + 0.2 * hot;
    for (i, (q, _)) in walk(pts, 11.0).iter().enumerate() {
        let i = i as u64;
        if px::rnd(f15 * 13 + seed, i) < rate {
            let at = (
                q.0 + (px::rnd(f15, i) - 0.5) * 10.0,
                q.1 - 3.0 - px::rnd(f15, i + 3) * 6.0,
            );
            ink_sq(s, at, 1.0, if i % 2 == 1 { WHITE } else { CANARY }, INK, 1.0);
        }
    }
}

/// The ring opening: each wire snaps in three, and the pieces fly out with the walls, tumble down and blink
/// out; the posts go with a pop and a puff of sparks.
fn broken(x: &Rx, img: &mut Pic, w: &World, a: f64, age: f64) {
    if age >= FALL {
        return;
    }
    let seed = (w.t_break * 1000.0) as u64;
    let mut s = x.behind(img, None);
    for i in 0..4 {
        for (j, y) in STRANDS.into_iter().enumerate() {
            for n in 0..3usize {
                let id = (i * 6 + j * 3 + n) as u64;
                let late = 0.04 * px::rnd(seed, id);
                let fall = (age - late).max(0.0);
                if fall > 0.3 && ((fall * 24.0) as u64 + id).is_multiple_of(2) {
                    continue;
                }
                // its two ends drop at their own pace, so it tumbles
                let ends: Vec<P2> = (0..=4)
                    .map(|m| {
                        let u = f64::from(m) / 4.0;
                        let sv = -1.0 + 2.0 * (n as f64 + 0.08 + 0.84 * u) / 3.0;
                        let tilt = 1.0 + 0.8 * (px::rnd(seed, id + 40) - 0.5) * (2.0 * u - 1.0);
                        let q = side(i, a, sv, 0.0);
                        bold::at(x.cam, q[0], q[1], y - 3.6 * fall * fall * tilt)
                    })
                    .collect();
                rope(&mut s, &ends, 0.0, id, x.f15, false);
            }
        }
        // where it snapped: one small star between the two strands
        if age < 0.08 {
            for n in 1..3 {
                let q = side(i, a, -1.0 + 2.0 * f64::from(n) / 3.0, 0.0);
                let at = bold::at(x.cam, q[0], q[1], 0.37);
                star(&mut s, at, 8.0, 3.0, 4, 0.4, WHITE, 1.0, 2.0);
            }
        }
    }
    for c in [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]] {
        let top = bold::at(x.cam, c[0] * a, c[1] * a, POST);
        bits(
            &mut s,
            top,
            age,
            0.4,
            8,
            160.0,
            seed + (c[0] + 2.0 * c[1] + 3.0) as u64,
            &[WHITE, CANARY],
            INK,
            1.0,
            300.0,
            0.0,
            dmath::PI * 2.0,
        );
    }
}

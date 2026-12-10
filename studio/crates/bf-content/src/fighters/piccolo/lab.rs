//! PICCOLO's rework, round 1, in the picture: the six standard attacks of `bf_sim::brain::piccolo`, each drawn as it
//! would look in the app. Every effect comes from the piccolo itself: the thinnest, highest, brightest voice in the
//! band. Its notes are needles of white light with a lemon glow; a high note shows as tight, fast rings; its breath
//! as fine pale streams of air; its keys as silver glints.
//!
//! - PA1 the hummingbird: tight trill ripples under it as it hovers, a beak of light as it cocks, a smear of
//!   after-images and a white star where the dart lands.
//! - PA2 the bank shot: a marching dashed path off the rope to a closing target, then a needle of light that rings
//!   the rope it bounces off and bursts through the enemy.
//! - PA3 the razor note: the fan it will cut shown on the floor, then a white beam that shivers, sweeps, leaves an
//!   afterglow and sprays sparks off the ropes it touches.
//! - PA4 flutter-tongue: twelve beads of light in a stuttering stream, a flicker at its lip with each one.
//! - PA5 the gust: air drawn in from all round it, then a cone of rushing streams with a pressure front, and the
//!   enemy streaming air as it is blown into the ropes.
//! - PA6 the overtone ladder: four notes each with as many rings as its harmonic, from a fat soft orb to a needle.

#![allow(
    clippy::needless_range_loop,
    clippy::collapsible_if,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::collapsible_match
)]

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::{Event, Value};
use bf_picture::bold::floor;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;
use bf_picture::scene::{self, A, ROPE_Y};

use super::PiccoloLook;

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

#[path = "lab2.rs"]
mod lab2;

#[path = "lab2b.rs"]
mod lab2b;

use vfx::P2;

type W2 = [f64; 2];

const WHITE: V3 = [255.0, 253.0, 246.0];
const ICE: V3 = [214.0, 240.0, 255.0];
const SILVER: V3 = [210.0, 216.0, 228.0];
const AIR: V3 = [226.0, 238.0, 248.0];

// the engine's numbers (bf_sim::brain::piccolo)
const DART_REACH: f64 = 3.4;
const RAZOR_LEN: f64 = 4.2;
const GUST_LEN: f64 = 3.1;
const GUST_HALF: f64 = 0.5;
const R_BALL: f64 = 0.6;
/// Anything nearer a ball than this is under its HP ring.
const CLEAR: f64 = 0.78;

/// The events of fighter `k` from `back` seconds ago up to `t`.
fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = &Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1].iter().filter(move |e| e.who() == Some(k))
}

/// The last event of `kind` at or before `t` (within `back`).
fn last<'a>(p: &'a PictureCtx, k: usize, kind: &str, t: f64, back: f64) -> Option<&'a Event> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let im = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..im]
        .iter()
        .rev()
        .find(|e| e.kind == kind && e.who() == Some(k))
}

fn seed_of(e: &Event, n: u64) -> u64 {
    ((e.t * 1000.0).round() as u64).wrapping_mul(977).wrapping_add(n)
}

fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
}

fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn len(a: W2) -> f64 {
    dmath::hypot(a[0], a[1])
}

fn unit(a: W2) -> W2 {
    let n = len(a);
    if n < 1e-9 { [1.0, 0.0] } else { [a[0] / n, a[1] / n] }
}

fn add(a: W2, u: W2, s: f64) -> W2 {
    [a[0] + u[0] * s, a[1] + u[1] * s]
}

fn lerp(a: W2, b: W2, s: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]
}

fn perp(u: W2) -> W2 {
    [-u[1], u[0]]
}

fn dirw(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn dang(a: f64, b: f64) -> f64 {
    (b - a + PI).rem_euclid(TAU) - PI
}

fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

fn is_hit(e: &Event, what: &str) -> bool {
    e.kind == "hit" && matches!(e.fields.get(5), Some(Value::Str(s)) if s == what)
}

/// How far from `p` along `u` to the ropes.
fn to_wall(p: W2, u: W2) -> f64 {
    let mut s = f64::MAX;
    for i in 0..2 {
        if u[i].abs() > 1e-9 {
            let w = if u[i] > 0.0 { A } else { -A };
            s = s.min(((w - p[i]) / u[i]).max(0.0));
        }
    }
    s
}

/// The rope side (an index into the ring's rope sides) of a point on the ropes.
fn side_at(q: W2) -> usize {
    if q[0].abs() >= q[1].abs() {
        if q[0] > 0.0 { 1 } else { 3 }
    } else if q[1] > 0.0 {
        0
    } else {
        2
    }
}

// ------------------------------------------------------------------ drawing in light

/// Light in a soft disc, `r` pixels.
fn glow(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, r: f64, z: f64, col: V3, k: f64) {
    if !(c.0.is_finite() && c.1.is_finite()) || k <= 0.0 {
        return;
    }
    let ri = r.ceil() as i64 + 1;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            let (x, y) = ((c.0 + dx as f64).floor() + 0.5, (c.1 + dy as f64).floor() + 0.5);
            let d = dmath::hypot(x - c.0, y - c.1) / r;
            if d < 1.0 {
                vfx::dot(arr, depth, (x, y), z, col, k * (1.0 - d) * (1.0 - d));
            }
        }
    }
}

/// A line of light `w` pixels wide with a soft edge.
fn beam(arr: &mut Img<f32>, depth: &Img<f32>, a: P2, b: P2, z: f64, w: f64, col: V3, k: f64) {
    if !(a.0.is_finite() && a.1.is_finite() && b.0.is_finite() && b.1.is_finite()) || k <= 0.0 {
        return;
    }
    let n = (dmath::hypot(b.0 - a.0, b.1 - a.1)).ceil().clamp(1.0, 900.0);
    let hw = (w * 0.5).max(0.5);
    let ri = hw.ceil() as i64;
    let mut prev = (i64::MIN, i64::MIN);
    for j in 0..=(n as usize) {
        let s = j as f64 / n;
        let p = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        let q = (p.0.floor() as i64, p.1.floor() as i64);
        if q == prev {
            continue;
        }
        prev = q;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d = dmath::hypot(dx as f64, dy as f64) / (hw + 0.5);
                if d < 1.0 {
                    vfx::dot(
                        arr,
                        depth,
                        (p.0 + dx as f64, p.1 + dy as f64),
                        z,
                        col,
                        k * (1.0 - d * d) * 0.6,
                    );
                }
            }
        }
    }
}

/// A polyline of world points (with heights), as light.
fn path_light(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, pts: &[(W2, f64)], w: f64, col: V3, k: f64) {
    let ats: Vec<vfx::At> = pts.iter().map(|(q, y)| vfx::at(cam, q[0], q[1], *y)).collect();
    for j in 1..ats.len() {
        let z = ats[j - 1].z.min(ats[j].z) - 0.02;
        beam(arr, depth, ats[j - 1].s, ats[j].s, z, w, col, k);
    }
}

/// A world segment as light.
fn wline(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, a: W2, b: W2, y: f64, w: f64, col: V3, k: f64) {
    path_light(arr, depth, cam, &[(a, y), (b, y)], w, col, k);
}

/// A world point's glow, `r_units` across.
fn wglow(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, y: f64, r_units: f64, col: V3, k: f64) {
    let a = vfx::at(cam, q[0], q[1], y);
    glow(arr, depth, a.s, (r_units * a.ppu).max(2.0), a.z - 0.05, col, k);
}

/// A thin ring of light round `c`, `r` units across, in the floor's plane at height `y`.
fn wring(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, c: W2, y: f64, r: f64, w: f64, col: V3, k: f64) {
    let n = ((r * 40.0).ceil() as usize).clamp(12, 120);
    let pts: Vec<(W2, f64)> = (0..=n)
        .map(|i| (add(c, dirw(TAU * i as f64 / n as f64), r), y))
        .collect();
    path_light(arr, depth, cam, &pts, w, col, k);
}

/// A four-pointed glint at `q`: two long rays and two short, `size` units.
fn star(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, q: W2, y: f64, size: f64, rot: f64, col: V3, k: f64) {
    let a = vfx::at(cam, q[0], q[1], y);
    let l = size * a.ppu;
    for (i, m) in [1.0, 0.45, 1.0, 0.45].iter().enumerate() {
        let ang = rot + i as f64 * PI / 2.0;
        let (c, s) = (dmath::cos(ang), dmath::sin(ang));
        let tip = (a.s.0 + c * l * m, a.s.1 + s * l * m * 0.8);
        beam(arr, depth, a.s, tip, a.z - 0.06, 1.6, col, k);
    }
    glow(arr, depth, a.s, (0.35 * l).max(2.5), a.z - 0.06, WHITE, k);
}

/// A burst of sparks from `c`, `age` seconds old: each a streak flying out and slowing.
fn sparks(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    cam: &Cam,
    c: W2,
    y: f64,
    age: f64,
    life: f64,
    n: u64,
    speed: f64,
    seed: u64,
    col: V3,
    dir: Option<(f64, f64)>,
) {
    if age < 0.0 || age > life {
        return;
    }
    for i in 0..n {
        let a = match dir {
            Some((a0, spread)) => a0 + (rnd(seed, i * 5) - 0.5) * 2.0 * spread,
            None => rnd(seed, i * 5) * TAU,
        };
        let v = speed * (0.45 + 0.75 * rnd(seed, i * 5 + 1));
        let l = rnd(seed, i * 5 + 2) * 0.5 + 0.5;
        if age > life * l {
            continue;
        }
        let s = |tt: f64| v * (1.0 - dmath::exp(-3.0 * tt)) / 3.0;
        let u = dirw(a);
        let up = 0.5 * rnd(seed, i * 5 + 3);
        let d1 = s(age);
        let d0 = s((age - 0.05).max(0.0));
        let h = |d: f64| y + up * d - 1.2 * age * age;
        let p1 = vfx::at(cam, c[0] + u[0] * d1, c[1] + u[1] * d1, h(d1).max(0.02));
        let p0 = vfx::at(cam, c[0] + u[0] * d0, c[1] + u[1] * d0, h(d0).max(0.02));
        let k = 1.0 - age / (life * l);
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.05, col, 1.1 * k);
        vfx::dot(arr, depth, p1.s, p1.z - 0.05, WHITE, 0.6 * k);
    }
}

/// Floor light added at every canvas pixel where `f(pos)` is above zero.
fn floor_fn(ic: &mut [V3], c: &CanvasCtx<'_>, tint: V3, f: &dyn Fn(W2) -> f64) {
    for (j, light) in ic.iter_mut().enumerate() {
        let v = f([c.sxp[j], c.szp[j]]);
        if v > 0.004 {
            for ch in 0..3 {
                light[ch] += v * tint[ch];
            }
        }
    }
}

// ------------------------------------------------------------------ what it fired

/// One shot, pellet or note, from its events: where it flew, piece by piece.
#[derive(Clone, Debug)]
pub(super) struct Track {
    id: i64,
    kind: i64,
    h: i64,
    r: f64,
    t0: f64,
    t1: f64,
    /// `(t, p, v)` from each launch or bounce.
    legs: Vec<(f64, W2, W2)>,
    hit: Option<(f64, W2)>,
}

impl Track {
    fn at(&self, t: f64) -> W2 {
        let leg = self
            .legs
            .iter()
            .rev()
            .find(|l| l.0 <= t)
            .copied()
            .unwrap_or(self.legs[0]);
        let p = add(leg.1, leg.2, t - leg.0);
        [p[0].clamp(-A, A), p[1].clamp(-A, A)]
    }

    /// Its path back over `back` seconds, as points (the bounces folded in).
    fn trail(&self, t: f64, back: f64, n: usize) -> Vec<W2> {
        let t = t.min(self.t1);
        let a = (t - back).max(self.t0);
        (0..=n).map(|i| self.at(t - (t - a) * i as f64 / n as f64)).collect()
    }
}

/// Every track of fighter `k`.
pub(super) fn tracks(ev: &[Event], k: usize) -> Vec<Track> {
    let mut out: Vec<Track> = Vec::new();
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "pc_proj" => out.push(Track {
                id: e.i(3),
                kind: e.i(4),
                h: e.i(5),
                r: e.f(10),
                t0: e.t,
                t1: e.t + 3.0,
                legs: vec![(e.t, [e.f(6), e.f(7)], [e.f(8), e.f(9)])],
                hit: None,
            }),
            "pc_bounce" => {
                if let Some(tr) = out.iter_mut().rev().find(|tr| tr.id == e.i(3)) {
                    tr.legs.push((e.t, [e.f(4), e.f(5)], [e.f(6), e.f(7)]));
                }
            }
            "pc_hit" => {
                if let Some(tr) = out.iter_mut().rev().find(|tr| tr.id == e.i(3)) {
                    tr.hit = Some((e.t, [e.f(6), e.f(7)]));
                }
            }
            "pc_end" => {
                if let Some(tr) = out.iter_mut().rev().find(|tr| tr.id == e.i(3)) {
                    tr.t1 = e.t;
                }
            }
            _ => {}
        }
    }
    out
}

/// A note's colour by its harmonic: the lowest warm in the fighter's colour, the highest ice-white.
fn note_col(col: V3, h: i64) -> V3 {
    mix(mix(col, WHITE, 0.15), ICE, (h - 1) as f64 / 3.0)
}

impl PiccoloLook {
    /// Whether this fight's PICCOLO fights with a round-1 try-out.
    pub(super) fn lab_on(p: &PictureCtx, k: usize) -> bool {
        p.rec.events.iter().any(|e| e.kind == "pc_pose" && e.who() == Some(k))
    }

    fn ball(p: &PictureCtx, k: usize, t: f64) -> W2 {
        p.run.p(p.sim_i(t.min(p.t_ko)), k)
    }

    // ------------------------------------------------------------ over the ring, in light

    pub(super) fn lab_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.4));
        let cam = f.cam;
        let col = p.col[k];
        let me = f.fs[k].p;
        let foe = f.fs[1 - k].p;
        let depth: &Img<f32> = depth;
        // ---- what it fired
        for tr in &self.tracks {
            if t < tr.t0 || t > tr.t1 + 0.35 {
                continue;
            }
            let live = t <= tr.t1;
            match tr.kind {
                // the bank shot: a needle of white light with a long lemon tail, folded at each rope
                0 => {
                    if live {
                        let tail = tr.trail(t, 0.1, 10);
                        let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.42)).collect();
                        path_light(arr, depth, cam, &pts, 9.0, col, 0.22);
                        path_light(arr, depth, cam, &pts, 4.0, mix(col, WHITE, 0.4), 0.7);
                        let head: Vec<(W2, f64)> = pts.iter().take(4).copied().collect();
                        path_light(arr, depth, cam, &head, 2.0, WHITE, 1.4);
                        wglow(arr, depth, cam, tail[0], 0.42, 0.22, WHITE, 0.9);
                        // a shimmer round the head: the note rings as it flies
                        let ph = (t * 40.0).rem_euclid(1.0);
                        wring(
                            arr,
                            depth,
                            cam,
                            tail[0],
                            0.42,
                            0.08 + 0.12 * ph,
                            1.0,
                            ICE,
                            0.35 * (1.0 - ph),
                        );
                    }
                }
                // a flutter pellet: a bead and a short stutter of tail
                1 => {
                    if live {
                        let tail = tr.trail(t, 0.06, 5);
                        let c = if tr.id % 2 == 0 { mix(col, WHITE, 0.3) } else { ICE };
                        let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, 0.38)).collect();
                        path_light(arr, depth, cam, &pts, 4.5, c, 0.7);
                        path_light(arr, depth, cam, &pts, 1.5, WHITE, 0.9);
                        wglow(arr, depth, cam, tail[0], 0.38, 0.2, c, 0.9);
                        wglow(arr, depth, cam, tail[0], 0.38, 0.05, WHITE, 1.2);
                    }
                }
                // round 2's shots
                3..=8 => {
                    if live {
                        self.sp_track(tr, t, arr, depth, cam, col);
                    }
                }
                // a note of the ladder: an orb ringed as many times as its harmonic
                _ => {
                    let nc = note_col(col, tr.h);
                    if live {
                        let q = tr.at(t);
                        let y = 0.36 + 0.05 * tr.h as f64;
                        let back = 0.04 + 0.025 * tr.h as f64;
                        let tail = tr.trail(t, back, 8);
                        let pts: Vec<(W2, f64)> = tail.iter().map(|&q| (q, y)).collect();
                        path_light(arr, depth, cam, &pts, 2.0 + 6.0 * tr.r, nc, 0.35);
                        if tr.h == 4 {
                            path_light(arr, depth, cam, &pts, 2.0, WHITE, 1.2);
                        }
                        let vr = tr.r * 1.7;
                        wglow(arr, depth, cam, q, y, vr * 1.3, nc, 0.4);
                        wglow(arr, depth, cam, q, y, vr * 0.5, WHITE, 0.9);
                        for i in 0..tr.h {
                            let ph = (t * (3.0 + tr.h as f64) + i as f64 / tr.h as f64).rem_euclid(1.0);
                            let rr = vr * (1.1 + 0.6 * (i as f64 + ph));
                            wring(
                                arr,
                                depth,
                                cam,
                                q,
                                y,
                                rr,
                                1.8,
                                mix(nc, WHITE, 0.3),
                                0.95 * (1.0 - 0.5 * ph),
                            );
                        }
                    }
                }
            }
            // the launch: a pulse at its lip, as big as the note is low
            let age0 = t - tr.t0;
            if age0 < 0.18 {
                let q = tr.legs[0].1;
                let s = age0 / 0.18;
                let big = match tr.kind {
                    0 => 0.55,
                    1 | 5 => 0.22,
                    8 => 0.0,
                    3..=7 => 0.4,
                    _ => 0.6 - 0.1 * tr.h as f64,
                };
                let c = if tr.kind == 2 {
                    note_col(col, tr.h)
                } else {
                    mix(col, WHITE, 0.5)
                };
                wring(arr, depth, cam, q, 0.4, 0.1 + big * s, 1.4, c, 0.9 * (1.0 - s));
                wglow(arr, depth, cam, q, 0.4, 0.2 + 0.4 * big, WHITE, 0.7 * (1.0 - s));
            }
            // each bounce: a pin of light and sparks off the rope
            for (j, leg) in tr.legs.iter().enumerate().skip(1) {
                let age = t - leg.0;
                if (0.0..0.3).contains(&age) {
                    let s = (tr.id as u64) * 31 + j as u64;
                    wglow(arr, depth, cam, leg.1, 0.42, 0.3, WHITE, 1.1 * (1.0 - age / 0.3));
                    star(arr, depth, cam, leg.1, 0.42, 0.35 * (1.0 - age / 0.3), 0.4, ICE, 0.9);
                    let out = dmath::atan2(-leg.1[1], -leg.1[0]);
                    sparks(
                        arr,
                        depth,
                        cam,
                        leg.1,
                        0.42,
                        age,
                        0.3,
                        6,
                        3.5,
                        s,
                        mix(col, WHITE, 0.5),
                        Some((out, 1.2)),
                    );
                }
            }
            // the hit
            if let Some((th, q)) = tr.hit {
                let age = t - th;
                if (0.0..0.35).contains(&age) {
                    let u = unit(tr.legs.last().map_or([1.0, 0.0], |l| l.2));
                    let s = (tr.id as u64) * 13 + 7;
                    let (size, n, c) = match tr.kind {
                        0 => (if tr.h == 1 { 1.4 } else { 1.0 }, 14, WHITE),
                        1 => (0.35, 4, mix(col, WHITE, 0.4)),
                        3 | 4 | 6 => (0.7, 8, mix(col, WHITE, 0.4)),
                        5 => (0.45, 5, ICE),
                        7 => (1.2, 16, ICE),
                        8 => (0.25, 3, ICE),
                        _ => (0.9 - 0.12 * tr.h as f64, 6 + 2 * tr.h as u64, note_col(col, tr.h)),
                    };
                    let a = age / 0.35;
                    // a burst through the far side of them, out past their ring
                    let thru = add(q, u, CLEAR);
                    wglow(arr, depth, cam, thru, 0.5, 0.5 * size, WHITE, 1.2 * (1.0 - a));
                    star(
                        arr,
                        depth,
                        cam,
                        thru,
                        0.5,
                        0.9 * size * (1.0 - a),
                        dmath::atan2(u[1], u[0]),
                        c,
                        1.0,
                    );
                    wring(arr, depth, cam, q, 0.3, CLEAR + 0.9 * size * a, 1.6, c, 0.8 * (1.0 - a));
                    sparks(
                        arr,
                        depth,
                        cam,
                        thru,
                        0.5,
                        age,
                        0.35,
                        n,
                        4.0 * size + 1.0,
                        s,
                        c,
                        Some((dmath::atan2(u[1], u[0]), 0.7)),
                    );
                }
            }
        }
        // ---- the moves
        for e in recent(p, k, t, 2.2) {
            let age = t - e.t;
            match e.kind.as_str() {
                // PA1: cocked, a beak of light grows toward the enemy
                "pc_cock" => {
                    if let Some(d) = last(p, k, "pc_dart", t, 1.0).filter(|d| d.t >= e.t) {
                        let _ = d;
                        continue;
                    }
                    if age < 0.4 {
                        let u = unit(sub(foe, me));
                        let g = ss(0.0, 0.14, age);
                        let a0 = add(me, u, CLEAR - 0.05);
                        let tip = add(me, u, CLEAR + 0.55 * g);
                        wline(arr, depth, cam, a0, tip, 0.45, 5.0, col, 0.4);
                        wline(arr, depth, cam, a0, tip, 0.45, 1.6, WHITE, 1.2);
                        star(
                            arr,
                            depth,
                            cam,
                            tip,
                            0.45,
                            0.22 + 0.1 * dmath::sin(age * 60.0),
                            age * 6.0,
                            ICE,
                            0.9 * g,
                        );
                    }
                }
                "pc_dart" => {
                    let (a, b, dur) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7));
                    if age < dur + 0.3 {
                        let q = (age / dur).min(1.0);
                        let fade = 1.0 - ss(dur, dur + 0.3, age);
                        let u = unit(sub(b, a));
                        let now = lerp(a, b, q);
                        // the after-images: ghost rings of the ball along the path behind it
                        for i in 1..=5 {
                            let s = q - i as f64 * 0.14;
                            if s < 0.0 {
                                break;
                            }
                            let g = lerp(a, b, s);
                            let kk = fade * (1.0 - i as f64 / 6.0);
                            wring(
                                arr,
                                depth,
                                cam,
                                g,
                                0.35,
                                R_BALL * 0.95,
                                3.0,
                                mix(col, SILVER, 0.4),
                                0.85 * kk,
                            );
                            wglow(arr, depth, cam, g, 0.35, 0.65, col, 0.22 * kk);
                        }
                        // the streak: from where it left, out the far side of its ring
                        let tail = add(now, u, -(CLEAR + 0.1));
                        if len(sub(tail, a)) > 0.05 && q < 1.0 {
                            wline(arr, depth, cam, a, tail, 0.35, 10.0, col, 0.2 * fade);
                            wline(arr, depth, cam, a, tail, 0.35, 2.5, WHITE, 0.8 * fade);
                        }
                        // the V of air it splits, just ahead of its ring
                        if q < 1.0 {
                            let nose = add(now, u, CLEAR + 0.1);
                            for sgn in [-1.0, 1.0] {
                                let wing = add(add(nose, u, -0.55), perp(u), sgn * 0.42);
                                wline(arr, depth, cam, nose, wing, 0.35, 1.4, AIR, 0.55);
                            }
                            wglow(arr, depth, cam, nose, 0.4, 0.18, WHITE, 0.8);
                        }
                    }
                }
                "pc_jab" => {
                    if age < 0.3 {
                        let q = [e.f(3), e.f(4)];
                        let src = Self::ball(p, k, e.t);
                        let u = unit(sub(q, src));
                        let a = age / 0.3;
                        let hit = add(q, u, -0.1);
                        let front = add(src, u, CLEAR + 0.1);
                        star(
                            arr,
                            depth,
                            cam,
                            front,
                            0.5,
                            0.75 * (1.0 - a),
                            dmath::atan2(u[1], u[0]) + PI / 4.0,
                            WHITE,
                            1.2,
                        );
                        // tight, fast rings: the shrill note of the jab
                        for i in 0..3 {
                            let s = (a * 1.6 - i as f64 * 0.18).clamp(0.0, 1.0);
                            if s > 0.0 && s < 1.0 {
                                wring(arr, depth, cam, hit, 0.3, CLEAR + 0.6 * s, 1.2, ICE, 0.7 * (1.0 - s));
                            }
                        }
                        sparks(
                            arr,
                            depth,
                            cam,
                            front,
                            0.5,
                            age,
                            0.3,
                            9,
                            4.5,
                            seed_of(e, 3),
                            mix(col, WHITE, 0.5),
                            Some((dmath::atan2(u[1], u[0]), 0.9)),
                        );
                    }
                }
                "pc_dart_end" => {
                    if age < 0.25 {
                        let q = [e.f(3), e.f(4)];
                        wring(
                            arr,
                            depth,
                            cam,
                            q,
                            0.3,
                            CLEAR + 0.4 * age / 0.25,
                            1.0,
                            AIR,
                            0.45 * (1.0 - age / 0.25),
                        );
                    }
                }
                // PA2: the lock: a glint where it will leave, and a ring tightening on the target
                "pc_ready" => {
                    let (lock, fire) = (e.f(3), e.f(4));
                    if age < fire {
                        if let Some(am) = last(p, k, "pc_aim", t, 0.2) {
                            let src = [am.f(3), am.f(4)];
                            let bo = [am.f(5), am.f(6)];
                            let u = unit(sub(bo, src));
                            let lip = add(src, u, CLEAR + 0.05);
                            let locked = age >= lock;
                            let g = if locked {
                                1.0
                            } else {
                                0.4 + 0.3 * dmath::sin(age * 40.0)
                            };
                            star(
                                arr,
                                depth,
                                cam,
                                lip,
                                0.45,
                                0.25 + 0.15 * age / fire,
                                age * 3.0,
                                if locked { WHITE } else { ICE },
                                g,
                            );
                            // the line it will fly, in the air: faint while it hunts, bright once locked
                            let tgt = [am.f(7), am.f(8)];
                            let kk = if locked { 0.55 } else { 0.18 };
                            wline(arr, depth, cam, lip, bo, 0.42, 1.2, col, kk);
                            wline(arr, depth, cam, bo, tgt, 0.42, 1.2, col, kk);
                            if locked {
                                let s = ((age - lock) / (fire - lock)).clamp(0.0, 1.0);
                                wring(arr, depth, cam, tgt, 0.42, 0.9 - 0.5 * s, 1.6, WHITE, 0.6 + 0.4 * s);
                                star(arr, depth, cam, bo, 0.42, 0.3, 0.0, ICE, 0.7);
                            }
                        }
                    }
                }
                // PA3: the razor: a white beam that shivers as it sweeps, sparks where it meets a rope
                "pc_razor" => {
                    let (c, a0, a1, wind, end) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), e.f(8));
                    if age < wind {
                        // the note climbing: the beam's line drawn faint along its first edge, growing brighter
                        let g = age / wind;
                        let u = dirw(a0);
                        let reach = to_wall(c, u).min(RAZOR_LEN);
                        let a = add(c, u, CLEAR);
                        let b = add(c, u, CLEAR + (reach - CLEAR) * g);
                        wline(arr, depth, cam, a, b, 0.35, 1.0, ICE, 0.25 + 0.4 * g);
                        let lip = add(c, u, CLEAR);
                        star(
                            arr,
                            depth,
                            cam,
                            lip,
                            0.4,
                            0.2 + 0.25 * g,
                            age * 9.0,
                            WHITE,
                            0.5 + 0.6 * g,
                        );
                    } else if age < end + 0.2 {
                        let q = ((age - wind) / (end - wind)).clamp(0.0, 1.0);
                        let fade = 1.0 - ss(end, end + 0.2, age);
                        let th = a0 + dang(a0, a1) * q;
                        let u = dirw(th);
                        let reach = to_wall(c, u).min(RAZOR_LEN);
                        let a = add(c, u, CLEAR - 0.1);
                        let b = add(c, u, reach);
                        // its afterimage: the last few hundredths of the sweep as fading blades
                        for i in 1..=6 {
                            let qq = q - i as f64 * 0.035;
                            if qq < 0.0 {
                                break;
                            }
                            let ui = dirw(a0 + dang(a0, a1) * qq);
                            let bi = add(c, ui, to_wall(c, ui).min(RAZOR_LEN));
                            wline(
                                arr,
                                depth,
                                cam,
                                add(c, ui, CLEAR),
                                bi,
                                0.35,
                                3.0,
                                col,
                                0.2 * fade * (1.0 - i as f64 / 7.0),
                            );
                        }
                        if age < end {
                            wline(arr, depth, cam, a, b, 0.35, 11.0, col, 0.18);
                            wline(arr, depth, cam, a, b, 0.35, 5.0, mix(col, WHITE, 0.5), 0.8);
                            // the shiver: the note itself, a fine fast wave along the beam
                            let n = 48;
                            let pts: Vec<(W2, f64)> = (0..=n)
                                .map(|i| {
                                    let s = i as f64 / n as f64;
                                    let d = 0.035 * dmath::sin(s * 70.0 - age * 220.0) * (1.0 - s * 0.4);
                                    (add(lerp(a, b, s), perp(u), d), 0.35)
                                })
                                .collect();
                            path_light(arr, depth, cam, &pts, 1.4, WHITE, 1.3);
                            wglow(arr, depth, cam, a, 0.4, 0.35, WHITE, 0.7);
                            if reach < RAZOR_LEN - 0.01 {
                                // it cuts the rope: a hot point and a spray of sparks back into the ring
                                wglow(arr, depth, cam, b, ROPE_Y[1], 0.4, WHITE, 1.0);
                                let fr = (age * 30.0).floor() as u64;
                                let out = dmath::atan2(-u[1], -u[0]);
                                for j in 0..3u64 {
                                    let sa = age - (fr as f64 - j as f64) / 30.0;
                                    sparks(
                                        arr,
                                        depth,
                                        cam,
                                        b,
                                        ROPE_Y[1],
                                        sa.max(0.0) + j as f64 / 30.0,
                                        0.25,
                                        4,
                                        3.0,
                                        seed_of(e, fr - j.min(fr)),
                                        mix(col, WHITE, 0.6),
                                        Some((out, 0.9)),
                                    );
                                }
                            } else {
                                wglow(arr, depth, cam, b, 0.35, 0.2, ICE, 0.6);
                            }
                        }
                    }
                }
                "pc_cut" => {
                    if age < 0.35 {
                        let q = [e.f(3), e.f(4)];
                        let a = age / 0.35;
                        // the slash: a white line across them, out past their ring, and sparks along it
                        if let Some(rz) = last(p, k, "pc_razor", e.t, 1.5) {
                            let c = [rz.f(3), rz.f(4)];
                            let u = unit(sub(q, c));
                            let n = perp(u);
                            for sgn in [-1.0, 1.0] {
                                let a0 = add(q, n, sgn * CLEAR);
                                let a1 = add(q, n, sgn * (CLEAR + 0.6 * (1.0 - a)));
                                wline(arr, depth, cam, a0, a1, 0.45, 3.0, WHITE, 1.2 * (1.0 - a));
                            }
                            let far = add(q, u, CLEAR);
                            star(arr, depth, cam, far, 0.45, 0.8 * (1.0 - a), 0.3, WHITE, 1.1);
                            sparks(
                                arr,
                                depth,
                                cam,
                                far,
                                0.45,
                                age,
                                0.35,
                                12,
                                4.0,
                                seed_of(e, 5),
                                mix(col, WHITE, 0.5),
                                Some((dmath::atan2(n[1], n[0]), 1.4)),
                            );
                        }
                    }
                }
                // PA4: the lip flickers as the tongue rolls
                "pc_burst" => {
                    let (n, dt) = (e.i(3), e.f(4));
                    let dur = n as f64 * dt;
                    if age < dur + 0.1 {
                        let u = unit(sub(foe, me));
                        let lip = add(me, u, CLEAR);
                        let ph = (age / dt).rem_euclid(1.0);
                        let on = age < dur;
                        if on {
                            star(
                                arr,
                                depth,
                                cam,
                                lip,
                                0.4,
                                0.28 * (1.0 - ph),
                                (age / dt).floor() * 0.7,
                                WHITE,
                                1.0,
                            );
                            // the flutter: fine lines of air shivering out of the lip
                            for j in 0..4u64 {
                                let s = seed_of(e, (age / dt).floor() as u64 * 7 + j);
                                let a = dmath::atan2(u[1], u[0]) + (rnd(s, 1) - 0.5) * 0.9;
                                let l0 = 0.1 + 0.3 * ph;
                                let p0 = add(lip, dirw(a), l0);
                                let p1 = add(lip, dirw(a), l0 + 0.25);
                                wline(arr, depth, cam, p0, p1, 0.4, 1.0, AIR, 0.45 * (1.0 - ph));
                            }
                        }
                    }
                }
                // PA5: the breath in, then the gust
                "pc_inhale" => {
                    let (c, th, dur) = ([e.f(3), e.f(4)], e.f(5), e.f(6));
                    if age < dur {
                        let g = age / dur;
                        // air drawn in from all round: fine streams spiralling toward its lip
                        for j in 0..26u64 {
                            let s = seed_of(e, j);
                            let a = rnd(s, 1) * TAU;
                            let ph = (g * (1.4 + rnd(s, 2)) + rnd(s, 3)).rem_euclid(1.0);
                            let r0 = CLEAR + 1.6 * (1.0 - ph);
                            let r1 = (r0 - 0.35).max(CLEAR);
                            let sw = 0.5 * (1.0 - ph);
                            let p0 = add(c, dirw(a + sw), r0);
                            let p1 = add(c, dirw(a + sw + 0.15), r1);
                            wline(
                                arr,
                                depth,
                                cam,
                                p0,
                                p1,
                                0.35 + 0.2 * rnd(s, 4),
                                1.4,
                                AIR,
                                0.85 * ph * (0.3 + 0.7 * g),
                            );
                        }
                        let lip = add(c, dirw(th), CLEAR);
                        wglow(arr, depth, cam, lip, 0.4, 0.25 + 0.2 * g, AIR, 0.5 * g);
                    }
                }
                "pc_gust" => {
                    let (c, th, dur) = ([e.f(3), e.f(4)], e.f(5), e.f(6));
                    let life = dur + 0.35;
                    if age < life {
                        let fade = 1.0 - ss(dur, life, age);
                        let reach = GUST_LEN * ss(0.0, 0.3 * dur + 0.04, age).max(0.05);
                        // the rushing streams: each a streak racing out along the cone, wobbling
                        for j in 0..60u64 {
                            let s = seed_of(e, j + 100);
                            let a = th + (rnd(s, 1) - 0.5) * 2.0 * GUST_HALF * 0.95;
                            let sp = 7.0 + 5.0 * rnd(s, 2);
                            let d = ((age * sp + rnd(s, 3) * GUST_LEN) % (GUST_LEN + 0.6)).min(reach + 0.3);
                            if d < CLEAR || d > reach + 0.3 {
                                continue;
                            }
                            let wob = 0.06 * dmath::sin(age * 30.0 + j as f64);
                            let u = dirw(a + wob);
                            let p1 = add(c, u, d);
                            let p0 = add(c, u, (d - 0.3 - 0.3 * rnd(s, 4)).max(CLEAR));
                            let y = 0.2 + 0.4 * rnd(s, 5);
                            wline(arr, depth, cam, p0, p1, y, 1.0 + rnd(s, 6), AIR, 0.55 * fade);
                        }
                        // the pressure front: an arc of light riding the head of the gust
                        if age < dur {
                            let n = 24;
                            let pts: Vec<(W2, f64)> = (0..=n)
                                .map(|i| {
                                    let a = th - GUST_HALF + 2.0 * GUST_HALF * i as f64 / n as f64;
                                    (add(c, dirw(a), reach), 0.35)
                                })
                                .collect();
                            path_light(arr, depth, cam, &pts, 6.0, AIR, 0.3 * fade);
                            path_light(arr, depth, cam, &pts, 1.6, WHITE, 0.8 * fade);
                        }
                        let lip = add(c, dirw(th), CLEAR);
                        wglow(arr, depth, cam, lip, 0.4, 0.5, WHITE, 0.8 * fade);
                    }
                }
                "pc_gust_hit" => {
                    // blown: streams of air pour off the enemy as it flies
                    if age < 0.7 {
                        let fade = 1.0 - age / 0.7;
                        let now = Self::ball(p, 1 - k, e.t + age);
                        let prev = Self::ball(p, 1 - k, (e.t + age - 0.06).max(e.t));
                        let v = sub(now, prev);
                        if len(v) > 0.02 {
                            let u = unit(v);
                            for j in 0..10u64 {
                                let s = seed_of(e, j + 40);
                                let off = (rnd(s, 1) - 0.5) * 2.0 * 0.55;
                                let base = add(add(now, u, -CLEAR + 0.1 * rnd(s, 2)), perp(u), off);
                                let tail = add(base, u, -(0.4 + 0.6 * rnd(s, 3)));
                                wline(arr, depth, cam, base, tail, 0.3 + 0.3 * rnd(s, 4), 1.2, AIR, 0.6 * fade);
                            }
                        }
                        if age < 0.2 {
                            let q = [e.f(3), e.f(4)];
                            wring(
                                arr,
                                depth,
                                cam,
                                q,
                                0.3,
                                CLEAR + 0.8 * age / 0.2,
                                2.0,
                                AIR,
                                0.8 * (1.0 - age / 0.2),
                            );
                        }
                    }
                }
                "pc_rope_hit" => {
                    if age < 0.4 {
                        let q = [e.f(3), e.f(4)];
                        let a = age / 0.4;
                        let on_rope = [q[0].clamp(-A, A), q[1].clamp(-A, A)];
                        let out = dmath::atan2(-on_rope[1], -on_rope[0]);
                        wglow(arr, depth, cam, on_rope, ROPE_Y[1], 0.6, WHITE, 1.0 * (1.0 - a));
                        sparks(
                            arr,
                            depth,
                            cam,
                            on_rope,
                            ROPE_Y[1],
                            age,
                            0.4,
                            12,
                            3.5,
                            seed_of(e, 9),
                            mix(col, WHITE, 0.5),
                            Some((out, 1.3)),
                        );
                    }
                }
                _ => {}
            }
        }
        self.sp_over(p, f, arr, depth);
        self.sb_over(p, f, arr, depth);
    }

    // ------------------------------------------------------------ the floor

    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.4));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.35);
        let white = [1.6, 1.58, 1.55];
        let ice = ICE.map(|v| v / 255.0 * 1.5);
        let air = AIR.map(|v| v / 255.0 * 1.3);
        let me = c.fs[k].p;
        let foe = c.fs[1 - k].p;
        // what it fired lights the floor under it
        for tr in &self.tracks {
            if t < tr.t0 || t > tr.t1 {
                continue;
            }
            let q = tr.at(t);
            let (r, kk) = match tr.kind {
                0 => (0.35, 0.5),
                1 => (0.18, 0.3),
                _ => (0.2 + tr.r, 0.18),
            };
            floor::disc(ic, c, q[0], q[1], r, if tr.kind == 2 { tint } else { white }, kk);
            if tr.kind == 0 {
                // the needle scores a bright line across the floor behind it
                let tail = tr.trail(t, 0.12, 6);
                for w in tail.windows(2) {
                    floor::lane(ic, c, w[0], w[1], 0.1, white, 0.35);
                }
            }
        }
        // PA1: the hover: tight trill ripples spreading under it
        let pose = last(p, k, "pc_pose", t, 0.1);
        let mode = pose.map_or(-1, |e| e.i(4));
        let which = self.which;
        if which == 1 && (mode == 0 || mode == 1) {
            let ph = t * 3.0;
            floor_fn(ic, c, ice, &|q| {
                let d = len(sub(q, me));
                if !(CLEAR - 0.1..1.5).contains(&d) {
                    return 0.0;
                }
                let w = 0.5 + 0.5 * dmath::cos((d - ph) * TAU * 5.0);
                w * w * w * 0.18 * (1.0 - (d - CLEAR) / 0.8).max(0.0)
            });
        }
        for e in recent(p, k, t, 2.2) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pc_cock" => {
                    if age < 0.35 && last(p, k, "pc_dart", t, 1.0).is_none_or(|d| d.t < e.t) {
                        let u = unit(sub(foe, me));
                        let a = add(me, u, CLEAR);
                        let b = add(me, u, DART_REACH);
                        floor::dashes(ic, c, a, b, 0.14, 0.3, age * 8.0, tint, 0.45 * ss(0.0, 0.1, age));
                    }
                }
                "pc_dart" => {
                    let (a, b, dur) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7));
                    if age < dur + 0.4 {
                        let q = (age / dur).min(1.0);
                        let fade = 1.0 - ss(dur, dur + 0.4, age);
                        floor::lane(ic, c, a, lerp(a, b, q), 0.22, tint, 0.35 * fade);
                        floor::lane(ic, c, a, lerp(a, b, q), 0.07, white, 0.5 * fade);
                    }
                }
                "pc_jab" => {
                    if age < 0.35 {
                        let q = [e.f(3), e.f(4)];
                        floor::ring(
                            ic,
                            c,
                            q[0],
                            q[1],
                            CLEAR + 0.7 * age / 0.35,
                            0.1,
                            white,
                            0.6 * (1.0 - age / 0.35),
                        );
                    }
                }
                "pc_ready" => {
                    let (lock, fire) = (e.f(3), e.f(4));
                    if age < fire + 0.05 {
                        if let Some(am) = last(p, k, "pc_aim", t, 0.2) {
                            let src = [am.f(3), am.f(4)];
                            let bo = [am.f(5), am.f(6)];
                            let tgt = [am.f(7), am.f(8)];
                            let locked = age >= lock;
                            let u = unit(sub(bo, src));
                            let a = add(src, u, CLEAR);
                            if locked {
                                floor::lane(ic, c, a, bo, 0.08, white, 0.55);
                                floor::lane(ic, c, bo, tgt, 0.08, white, 0.55);
                                floor::lane(ic, c, a, bo, 0.2, tint, 0.25);
                                floor::lane(ic, c, bo, tgt, 0.2, tint, 0.25);
                            } else {
                                let ph = age * 10.0;
                                floor::dashes(ic, c, a, bo, 0.09, 0.28, ph, tint, 0.5);
                                floor::dashes(ic, c, bo, tgt, 0.09, 0.28, ph - len(sub(bo, a)) / 0.28, tint, 0.5);
                            }
                            floor::ring(ic, c, bo[0], bo[1], 0.18, 0.05, white, 0.6);
                            floor::target(ic, c, tgt[0], tgt[1], 0.45, (age / fire).min(1.0), tint);
                        }
                    }
                }
                "pc_razor" => {
                    let (cc, a0, a1, wind, end) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), e.f(8));
                    if age < end + 0.6 {
                        let span = dang(a0, a1);
                        let q = ((age - wind) / (end - wind)).clamp(0.0, 1.0);
                        let g = ss(0.0, wind, age);
                        let cut = a0 + span * q;
                        floor_fn(ic, c, tint, &|pos| {
                            let rel = sub(pos, cc);
                            let d = len(rel);
                            if !(CLEAR..RAZOR_LEN + 0.1).contains(&d) {
                                return 0.0;
                            }
                            let ang = dmath::atan2(rel[1], rel[0]);
                            let s = dang(a0, ang) / span;
                            if !(0.0..=1.0).contains(&s) {
                                return 0.0;
                            }
                            let edge = 1.0 - ss(RAZOR_LEN - 0.25, RAZOR_LEN + 0.05, d);
                            if age < wind {
                                // the fan to come: bands running out to its edge, a bright rim
                                let bands = 0.5 + 0.5 * dmath::cos((d * 3.5 - age * 9.0) * TAU / 3.5);
                                let rim = (1.0 - (d - RAZOR_LEN).abs() / 0.08).max(0.0);
                                let first = (1.0 - (s * span.abs() * d).abs() / 0.07).max(0.0);
                                (0.16 + 0.3 * bands * bands) * g * edge + 0.9 * rim * g + 1.0 * first * g
                            } else {
                                // the swept part glows and fades behind the blade; the blade's line is white-hot
                                let done = s <= q;
                                let behind = (q - s) * span.abs() * 0.55 / (end - wind) + (age - end).max(0.0);
                                let glow_ = if done {
                                    0.22 * (1.0 - behind / 0.45).max(0.0)
                                } else {
                                    0.1
                                };
                                let line = (1.0 - ((s - q) * span.abs() * d).abs() / 0.08).max(0.0)
                                    * f64::from(u8::from(age < end));
                                (glow_ + 0.7 * line) * edge
                            }
                        });
                        let _ = cut;
                    }
                }
                "pc_cut" => {
                    if age < 0.4 {
                        let q = [e.f(3), e.f(4)];
                        floor::ring(
                            ic,
                            c,
                            q[0],
                            q[1],
                            CLEAR + age * 2.0,
                            0.12,
                            white,
                            0.6 * (1.0 - age / 0.4),
                        );
                    }
                }
                "pc_burst" => {
                    let (n, dt) = (e.i(3), e.f(4));
                    let dur = n as f64 * dt;
                    if age < dur {
                        let u = unit(sub(foe, me));
                        let ph = (age / dt).rem_euclid(1.0);
                        floor::disc(
                            ic,
                            c,
                            add(me, u, CLEAR)[0],
                            add(me, u, CLEAR)[1],
                            0.3,
                            white,
                            0.4 * (1.0 - ph),
                        );
                    }
                }
                "pc_inhale" | "pc_gust" => {
                    let (cc, th, dur) = ([e.f(3), e.f(4)], e.f(5), e.f(6));
                    let gust = e.kind == "pc_gust";
                    let life = if gust { dur + 0.4 } else { dur };
                    if age < life {
                        let g = if gust {
                            1.0 - ss(dur, life, age)
                        } else {
                            ss(0.0, dur, age)
                        };
                        let reach = if gust {
                            GUST_LEN * ss(0.0, 0.3 * dur + 0.04, age).max(0.05)
                        } else {
                            GUST_LEN
                        };
                        floor_fn(ic, c, air, &|pos| {
                            let rel = sub(pos, cc);
                            let d = len(rel);
                            if !(CLEAR..GUST_LEN + 0.1).contains(&d) {
                                return 0.0;
                            }
                            let off = dang(th, dmath::atan2(rel[1], rel[0])).abs();
                            if off > GUST_HALF {
                                return 0.0;
                            }
                            let side = 1.0 - ss(GUST_HALF - 0.08, GUST_HALF, off);
                            let rim = (1.0 - (off - GUST_HALF).abs() / 0.04).max(0.0);
                            if gust {
                                if d > reach {
                                    return 0.0;
                                }
                                // streams racing out, and the front bright
                                let streams = 0.5 + 0.5 * dmath::cos((d * 2.0 - age * 22.0) * TAU / 2.0 + off * 18.0);
                                let front = (1.0 - (d - reach).abs() / 0.12).max(0.0);
                                (0.12 + 0.25 * streams * streams + 0.9 * front) * side * g
                            } else {
                                // the cone to come: bands drawn inward, a rim on its edges
                                let bands = 0.5 + 0.5 * dmath::cos((d * 3.0 + age * 10.0) * TAU / 3.0);
                                (0.06 + 0.16 * bands * bands) * side * g
                                    + 0.45 * rim * g * f64::from(u8::from(d < GUST_LEN))
                            }
                        });
                    }
                }
                "pc_rope_hit" => {
                    if age < 0.4 {
                        let q = [e.f(3), e.f(4)];
                        floor::disc(
                            ic,
                            c,
                            q[0].clamp(-A + 0.2, A - 0.2),
                            q[1].clamp(-A + 0.2, A - 0.2),
                            0.6,
                            white,
                            0.5 * (1.0 - age / 0.4),
                        );
                    }
                }
                _ => {}
            }
        }
        self.sp_canvas(p, ic, c);
        self.sb_canvas(p, ic, c);
    }

    // ------------------------------------------------------------ lights

    pub(super) fn lab_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        let k = self.k;
        let t = t.min(p.t_ko);
        let col = p.col[k].map(|v| v / 255.0);
        let lamp = |l: &mut Lights, q: W2, y: f64, s: f64, r: f64| {
            let s = 0.4 * s;
            l.point(
                scene::to_world(q[0], q[1], y),
                [col[0] * s + 0.35 * s, col[1] * s + 0.35 * s, col[2] * s + 0.45 * s],
                r * 0.8,
            );
        };
        for tr in &self.tracks {
            if t >= tr.t0 && t <= tr.t1 && !matches!(tr.kind, 1 | 5 | 8) {
                lamp(l, tr.at(t), 0.4, if tr.kind == 0 { 1.4 } else { 0.45 }, 1.0);
            }
            if let Some((th, q)) = tr.hit {
                let age = t - th;
                if (0.0..0.2).contains(&age) {
                    lamp(l, q, 0.6, 2.0 * (1.0 - age / 0.2), 1.4);
                }
            }
        }
        for e in recent(p, k, t, 2.0) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pc_jab" | "pc_cut" if age < 0.2 => lamp(l, [e.f(3), e.f(4)], 0.6, 2.2 * (1.0 - age / 0.2), 1.4),
                "pc_razor" => {
                    let (c, a0, a1, wind, end) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), e.f(8));
                    if age > wind && age < end {
                        let q = (age - wind) / (end - wind);
                        let u = dirw(a0 + dang(a0, a1) * q);
                        let reach = to_wall(c, u).min(RAZOR_LEN);
                        lamp(l, add(c, u, reach * 0.5), 0.5, 1.6, 2.0);
                        lamp(l, add(c, u, reach), 0.6, 1.2, 1.2);
                    }
                }
                "pc_gust" if age < e.f(6) => {
                    lamp(l, add([e.f(3), e.f(4)], dirw(e.f(5)), 1.4), 0.5, 1.0, 1.8);
                }
                "pc_rope_hit" if age < 0.25 => lamp(l, [e.f(3), e.f(4)], 0.8, 1.6 * (1.0 - age / 0.25), 1.3),
                _ => {}
            }
        }
        self.sp_light(p, l, t);
        self.sb_light(p, l, t);
    }

    // ------------------------------------------------------------ bloom

    pub(super) fn lab_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let col = p.col[k];
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for tr in &self.tracks {
            if t >= tr.t0 && t <= tr.t1 {
                let s = scr(tr.at(t), 0.4);
                let (r, kk) = match tr.kind {
                    0 => (16.0, 0.55),
                    1 => (7.0, 0.3),
                    _ => (10.0 + 20.0 * tr.r, 0.35),
                };
                fr.glow(s.0, s.1, r, mix(col, WHITE, 0.6), kk);
            }
            if let Some((th, q)) = tr.hit {
                let age = t - th;
                let life = if tr.kind == 1 { 0.1 } else { 0.25 };
                if (0.0..life).contains(&age) {
                    let s = scr(q, 0.6);
                    let big = if tr.kind == 1 { 14.0 } else { 34.0 };
                    fr.glow(s.0, s.1, big, mix(col, WHITE, 0.7), 0.8 * (1.0 - age / life));
                }
            }
        }
        for e in recent(p, k, t, 1.6) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pc_jab" | "pc_cut" if age < 0.25 => {
                    let s = scr([e.f(3), e.f(4)], 0.6);
                    fr.glow(s.0, s.1, 38.0, mix(col, WHITE, 0.7), 0.85 * (1.0 - age / 0.25));
                }
                "pc_razor" => {
                    let (c, a0, a1, wind, end) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), e.f(8));
                    if age > wind && age < end {
                        let q = (age - wind) / (end - wind);
                        let u = dirw(a0 + dang(a0, a1) * q);
                        let reach = to_wall(c, u).min(RAZOR_LEN);
                        for s_ in [0.3, 0.6, 0.9] {
                            let s = scr(add(c, u, reach * s_), 0.35);
                            fr.glow(s.0, s.1, 18.0, mix(col, WHITE, 0.6), 0.35);
                        }
                    }
                }
                "pc_gust_hit" | "pc_rope_hit" if age < 0.25 => {
                    let s = scr([e.f(3), e.f(4)], 0.6);
                    fr.glow(s.0, s.1, 30.0, AIR, 0.6 * (1.0 - age / 0.25));
                }
                _ => {}
            }
        }
        self.sp_glows(p, f, fr);
        self.sb_glows(p, f, fr);
    }

    // ------------------------------------------------------------ the ropes ring

    pub(super) fn lab_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        let mut out = Vec::new();
        for tr in &self.tracks {
            for leg in tr.legs.iter().skip(1) {
                let q = [leg.1[0].clamp(-A, A), leg.1[1].clamp(-A, A)];
                out.push(RopeEv {
                    t: leg.0,
                    side: side_at(q),
                    x: q[0],
                    z: q[1],
                    spd: if tr.kind == 0 { 3.2 } else { 1.8 },
                });
            }
        }
        for e in p.rec.events.iter().filter(|e| e.who() == Some(self.k)) {
            match e.kind.as_str() {
                "pc_razor" => {
                    let (c, a0, a1, wind, end) = ([e.f(3), e.f(4)], e.f(5), e.f(6), e.f(7), e.f(8));
                    let n = ((end - wind) * 30.0).ceil() as usize;
                    for i in 0..=n {
                        let q = i as f64 / n.max(1) as f64;
                        let u = dirw(a0 + dang(a0, a1) * q);
                        let reach = to_wall(c, u);
                        if reach < RAZOR_LEN {
                            let b = add(c, u, reach);
                            out.push(RopeEv {
                                t: e.t + wind + (end - wind) * q,
                                side: side_at(b),
                                x: b[0],
                                z: b[1],
                                spd: 2.4,
                            });
                        }
                    }
                }
                "pc_rope_hit" => {
                    let q = [e.f(3).clamp(-A, A), e.f(4).clamp(-A, A)];
                    out.push(RopeEv {
                        t: e.t,
                        side: side_at(q),
                        x: q[0],
                        z: q[1],
                        spd: 4.0,
                    });
                }
                _ => {}
            }
        }
        out.extend(self.sp_rope_events(p));
        out.extend(self.sb_rope_events(p));
        out
    }

    pub(super) fn lab_shake(e: &Event) -> Option<f64> {
        // PG6: each blow on the glass, and the floor shuddering harder before it goes
        match e.kind.as_str() {
            "pgf_blow" => return Some(1.4),
            "pgf_rumble" => return Some(0.25 + 0.75 * e.f(3)),
            _ => {}
        }
        for (what, s) in [
            ("jab", 0.6),
            ("shot", 1.3),
            ("razor", 1.5),
            ("gust", 0.8),
            ("rope_throw", 1.1),
            ("trill", 0.4),
            ("stitch", 0.45),
            ("pull", 1.0),
            ("loop", 0.25),
            ("lob", 1.2),
            ("daze", 0.9),
            ("split", 0.5),
            ("glass", 1.4),
            ("shard", 0.15),
            ("box", 1.7),
            ("peck", 0.3),
            ("key", 0.3),
            ("earshot", 0.5),
            ("chandelier", 1.6),
            ("echo", 0.2),
            ("statue", 0.8),
            ("statue_break", 1.5),
            ("floor", 1.5),
            ("spire", 1.1),
            ("spire_break", 0.6),
            ("crack", 0.45),
            ("shatter_floor", 2.6),
        ] {
            if is_hit(e, what) {
                return Some(s);
            }
        }
        if is_hit(e, "note") {
            // a pellet barely moves the picture; the ladder's low note shoves it
            let h = match e.fields.get(6) {
                Some(Value::Int(n)) => *n,
                _ => 0,
            };
            return Some(match h {
                0 => 0.12,
                1 => 0.9,
                4 => 0.8,
                _ => 0.45,
            });
        }
        None
    }

    /// Which idea, from the events (0: none).
    pub(super) fn lab_which(p: &PictureCtx, k: usize) -> i64 {
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "pc_cock" => return 1,
                "pc_ready" => return 2,
                "pc_razor" => return 3,
                "pc_burst" => return 4,
                "pc_inhale" => return 5,
                "pc_proj" if e.i(4) == 2 => return 6,
                _ => {}
            }
        }
        0
    }
}

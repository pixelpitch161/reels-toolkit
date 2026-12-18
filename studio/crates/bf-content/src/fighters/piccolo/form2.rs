//! The PICCOLO's second form in the picture (`bf_sim::brain::piccolo`), bold look only, drawn from its `pc_` events
//! alone (a form 1 fight has none). Every effect comes from the piccolo itself: the thinnest, highest, brightest
//! voice in the band. Its notes are needles of white light with a lemon glow; a high note shows as tight, fast rings.
//!
//! The bank shot: a marching dashed path off the rope to a closing target while it aims, a glint where it will leave
//! and a ring tightening on the target at the lock, then a needle of light that rings the rope it bounces off and
//! bursts through the enemy. The specials are in `form2_sp.rs`.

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

#[path = "form2_sp.rs"]
mod form2_sp;

use vfx::P2;

type W2 = [f64; 2];

const WHITE: V3 = [255.0, 253.0, 246.0];
const ICE: V3 = [214.0, 240.0, 255.0];
const AIR: V3 = [226.0, 238.0, 248.0];

// the engine's numbers (bf_sim::brain::piccolo)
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

fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

fn is_hit(e: &Event, what: &str) -> bool {
    e.kind == "hit" && matches!(e.fields.get(5), Some(Value::Str(s)) if s == what)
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

impl PiccoloLook {
    /// Whether this fight's PICCOLO fights in its second form.
    pub(super) fn form2_on(p: &PictureCtx, k: usize) -> bool {
        p.rec.events.iter().any(|e| e.kind == "pc_pose" && e.who() == Some(k))
    }

    // ------------------------------------------------------------ over the ring, in light

    pub(super) fn form2_over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        let (k, t) = (self.k, f.t.min(p.t_ko + 0.4));
        let cam = f.cam;
        let col = p.col[k];
        let depth: &Img<f32> = depth;
        // ---- what it fired
        for tr in &self.tracks {
            if t < tr.t0 || t > tr.t1 + 0.35 {
                continue;
            }
            let live = t <= tr.t1;
            // the bank shot: a needle of white light with a long lemon tail, folded at each rope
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
            // the launch: a pulse at its lip, as big as the note is low
            let age0 = t - tr.t0;
            if age0 < 0.18 {
                let q = tr.legs[0].1;
                let s = age0 / 0.18;
                let big = 0.55;
                let c = mix(col, WHITE, 0.5);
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
                    let (size, n, c) = (1.0, 14, WHITE);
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
                // the lock: a glint where it will leave, and a ring tightening on the target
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
    }

    // ------------------------------------------------------------ the floor

    /// The canvas albedo: GLASS SHATTER's glass floor in a venue.
    pub(super) fn form2_albedo(&self, p: &PictureCtx, alb: &mut [V3], c: &CanvasCtx<'_>) {
        self.sp_albedo(p, alb, c);
    }

    pub(super) fn form2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let (k, t) = (self.k, c.t.min(p.t_ko + 0.4));
        let col = p.col[k];
        let tint = col.map(|v| v / 255.0 * 1.3 + 0.35);
        let white = [1.6, 1.58, 1.55];
        // what it fired lights the floor under it
        for tr in &self.tracks {
            if t < tr.t0 || t > tr.t1 {
                continue;
            }
            let q = tr.at(t);
            floor::disc(ic, c, q[0], q[1], 0.35, white, 0.5);
            // the needle scores a bright line across the floor behind it
            let tail = tr.trail(t, 0.12, 6);
            for w in tail.windows(2) {
                floor::lane(ic, c, w[0], w[1], 0.1, white, 0.35);
            }
        }
        for e in recent(p, k, t, 2.2) {
            let age = t - e.t;
            match e.kind.as_str() {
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
    }

    // ------------------------------------------------------------ lights

    pub(super) fn form2_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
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
            if t >= tr.t0 && t <= tr.t1 {
                lamp(l, tr.at(t), 0.4, 1.4, 1.0);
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
                "pc_rope_hit" if age < 0.25 => lamp(l, [e.f(3), e.f(4)], 0.8, 1.6 * (1.0 - age / 0.25), 1.3),
                _ => {}
            }
        }
        self.sp_light(p, l, t);
    }

    // ------------------------------------------------------------ bloom

    pub(super) fn form2_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (k, t) = (self.k, f.t.min(p.t_ko));
        let col = p.col[k];
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for tr in &self.tracks {
            if t >= tr.t0 && t <= tr.t1 {
                let s = scr(tr.at(t), 0.4);
                fr.glow(s.0, s.1, 16.0, mix(col, WHITE, 0.6), 0.55);
            }
            if let Some((th, q)) = tr.hit {
                let age = t - th;
                let life = 0.25;
                if (0.0..life).contains(&age) {
                    let s = scr(q, 0.6);
                    let big = 34.0;
                    fr.glow(s.0, s.1, big, mix(col, WHITE, 0.7), 0.8 * (1.0 - age / life));
                }
            }
        }
        for e in recent(p, k, t, 1.6) {
            let age = t - e.t;
            match e.kind.as_str() {
                "pc_rope_hit" if age < 0.25 => {
                    let s = scr([e.f(3), e.f(4)], 0.6);
                    fr.glow(s.0, s.1, 30.0, AIR, 0.6 * (1.0 - age / 0.25));
                }
                _ => {}
            }
        }
        self.sp_glows(p, f, fr);
    }

    // ------------------------------------------------------------ the ropes ring

    pub(super) fn form2_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        let mut out = Vec::new();
        for tr in &self.tracks {
            for leg in tr.legs.iter().skip(1) {
                let q = [leg.1[0].clamp(-A, A), leg.1[1].clamp(-A, A)];
                out.push(RopeEv {
                    t: leg.0,
                    side: side_at(q),
                    x: q[0],
                    z: q[1],
                    spd: 3.2,
                });
            }
        }
        for e in p
            .rec
            .events
            .iter()
            .filter(|e| e.who() == Some(self.k) && e.kind == "pc_rope_hit")
        {
            let q = [e.f(3).clamp(-A, A), e.f(4).clamp(-A, A)];
            out.push(RopeEv {
                t: e.t,
                side: side_at(q),
                x: q[0],
                z: q[1],
                spd: 4.0,
            });
        }
        out.extend(self.sp_rope_events(p));
        out
    }

    pub(super) fn form2_shake(e: &Event) -> Option<f64> {
        // the shattered floor: each blow on the glass, and the floor shuddering harder before it goes
        match e.kind.as_str() {
            "pgf_blow" => return Some(1.4),
            "pgf_rumble" => return Some(0.25 + 0.75 * e.f(3)),
            _ => {}
        }
        for (what, s) in [
            ("shot", 1.3),
            ("rope_throw", 1.1),
            ("peck", 0.3),
            ("echo", 0.2),
            ("crack", 0.45),
            ("shatter_floor", 2.6),
        ] {
            if is_hit(e, what) {
                return Some(s);
            }
        }
        None
    }
}

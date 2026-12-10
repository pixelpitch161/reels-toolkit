//! ALTO SAX's rework try-out AL10, Afterglow (`bf_sim::brain::alto`), in the picture. A spotlight from the rafters
//! runs a lane across the ring and the floor it crossed stays hot: a stripe. Four stripes make a box round the
//! enemy, and the box seals with a flare and a wall of light rising off every side. Four themes, from `al_box`:
//!
//! - 0 lava: each stripe is a crack of molten rock, crusting and flowing, embers rising off it; the seal floods
//!   the box with magma.
//! - 1 neon tubes: each stripe is a glass tube lying on the floor, pink one way and cyan the other, that flickers
//!   on as the light passes; the seal sends square rings of neon out across the box.
//! - 2 laser grid: each stripe is a red laser at knee height between two emitters on the ropes, with a burn line on
//!   the floor under it and pulses racing along; the seal fills the box with a laser grid.
//! - 3 burnt gold: each stripe is gold leaf burned into the floor, a scorched band either side, glittering, flakes
//!   of gold lifting off; the seal floods the box with gold and glitter.

#![allow(clippy::too_many_arguments, clippy::too_many_lines, clippy::needless_range_loop)]

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::{Event, Value};
use bf_picture::bold::{floor, px};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{self, H, W};
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;
use bf_picture::scene::{self, A};

use super::{AltoSaxLook, Light, cone_points, hull_of};
use crate::fighters::shared::reeds;

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

use vfx::P2;

#[path = "lab_sp.rs"]
mod sky;

#[path = "lab_sat.rs"]
mod sat;

#[path = "lab_cols.rs"]
mod cols;

type W2 = [f64; 2];

// the engine's numbers (bf_sim::brain::alto)
const LIGHT_R: f64 = 0.7;
const STRIPE_HW: f64 = 0.22;
const WHITE: V3 = [255.0, 252.0, 244.0];

// ------------------------------------------------------------------ small maths

/// x squared.
fn sq(x: f64) -> f64 {
    x * x
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn len(a: W2) -> f64 {
    dmath::hypot(a[0], a[1])
}

fn add(a: W2, u: W2, s: f64) -> W2 {
    [a[0] + u[0] * s, a[1] + u[1] * s]
}

fn lerp(a: W2, b: W2, s: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]
}

fn dirw(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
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

/// Distance from `q` to the segment `a`..`b`, and how far along it (in units) the nearest point is.
fn to_seg(q: W2, a: W2, b: W2) -> (f64, f64) {
    let ab = sub(b, a);
    let l = len(ab).max(1e-9);
    let s = (((q[0] - a[0]) * ab[0] + (q[1] - a[1]) * ab[1]) / (l * l)).clamp(0.0, 1.0);
    (len(sub(q, lerp(a, b, s))), s * l)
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

/// A world segment as light, at height `y`.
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
    let n = ((r * 40.0).ceil() as usize).clamp(12, 140);
    let pts: Vec<(W2, f64)> = (0..=n)
        .map(|i| (add(c, dirw(TAU * i as f64 / n as f64), r), y))
        .collect();
    path_light(arr, depth, cam, &pts, w, col, k);
}

/// A square of light round `c`, half side `h`, at height `y`.
fn wsquare(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, c: W2, h: f64, y: f64, w: f64, col: V3, k: f64) {
    let q = |x: f64, z: f64| ([(c[0] + x).clamp(-A, A), (c[1] + z).clamp(-A, A)], y);
    let pts = [q(-h, -h), q(h, -h), q(h, h), q(-h, h), q(-h, -h)];
    path_light(arr, depth, cam, &pts, w, col, k);
}

/// A four-pointed glint at `q`.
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

/// A burst of sparks from `c`, `age` seconds old: each a streak flying out, slowing and falling.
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
    up: f64,
) {
    if age < 0.0 || age > life {
        return;
    }
    for i in 0..n {
        let a = rnd(seed, i * 5) * TAU;
        let v = speed * (0.45 + 0.75 * rnd(seed, i * 5 + 1));
        let l = rnd(seed, i * 5 + 2) * 0.5 + 0.5;
        if age > life * l {
            continue;
        }
        let s = |tt: f64| v * (1.0 - dmath::exp(-3.0 * tt)) / 3.0;
        let u = dirw(a);
        let rise = up * (0.4 + rnd(seed, i * 5 + 3));
        let d1 = s(age);
        let d0 = s((age - 0.05).max(0.0));
        let h = |d: f64, tt: f64| y + rise * d - 1.2 * tt * tt;
        let p1 = vfx::at(cam, c[0] + u[0] * d1, c[1] + u[1] * d1, h(d1, age).max(0.02));
        let p0 = vfx::at(
            cam,
            c[0] + u[0] * d0,
            c[1] + u[1] * d0,
            h(d0, (age - 0.05).max(0.0)).max(0.02),
        );
        let k = 1.0 - age / (life * l);
        vfx::streak(arr, depth, p0.s, p1.s, p1.z - 0.05, col, 1.1 * k);
        vfx::dot(arr, depth, p1.s, p1.z - 0.05, WHITE, 0.6 * k);
    }
}

// ------------------------------------------------------------------ what it did

#[derive(Clone, Copy, Debug)]
struct Sw {
    t0: f64,
    t1: f64,
    a: W2,
    b: W2,
    ax: i64,
    seal: f64,
    end: f64,
}

impl Sw {
    fn head(&self, t: f64) -> W2 {
        lerp(self.a, self.b, ((t - self.t0) / (self.t1 - self.t0)).clamp(0.0, 1.0))
    }
    fn length(&self) -> f64 {
        len(sub(self.b, self.a))
    }
    /// When the light passed `s` units along it.
    fn passed(&self, s: f64) -> f64 {
        self.t0 + (self.t1 - self.t0) * (s / self.length().max(1e-9))
    }
    /// How lit it is at `t` (0 to 1), its flare at the seal, and how near the seal is (0 to 1).
    fn amp(&self, t: f64) -> (f64, f64, f64) {
        let fade = if t < self.seal {
            1.0
        } else {
            1.0 - ss(self.seal, self.end, t)
        };
        let flare = if t >= self.seal {
            dmath::exp(-(t - self.seal) / 0.2)
        } else {
            0.0
        };
        let build = ss(self.seal - 0.7, self.seal, t) * if t < self.seal { 1.0 } else { 0.0 };
        (fade, flare, build)
    }
    fn live(&self, t: f64) -> bool {
        t >= self.t0 && t < self.end + 0.02
    }
    fn seed(&self) -> u64 {
        (self.t0 * 1000.0).round() as u64
    }
}

#[derive(Clone, Copy, Debug)]
struct Seal {
    t: f64,
    c: W2,
    h: f64,
    inside: bool,
    foe: W2,
}

/// What the try-out did, from its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Lab {
    pub on: bool,
    theme: i64,
    /// The Alto's own colour.
    col: V3,
    sweeps: Vec<Sw>,
    seals: Vec<Seal>,
    burns: Vec<(f64, W2)>,
    sizzles: Vec<(f64, W2)>,
    /// The first special's constellations (AN15).
    skies: Vec<sky::Sky>,
    /// The second special's flights (AU13).
    sats: Vec<sat::Sat>,
    /// The low special's dance floors (AF19).
    floors: Vec<cols::Floor>,
}

/// Reads fighter `k`'s try-out from the events.
pub(super) fn parse(ev: &[Event], k: usize, col: V3) -> Lab {
    let mut lab = Lab {
        col,
        skies: sky::parse(ev, k),
        sats: sat::parse(ev, k),
        floors: cols::parse(ev, k),
        ..Lab::default()
    };
    let mut cur = (0.0, 0.0);
    for e in ev.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "al_pose" => lab.on = true,
            "al_box" => {
                lab.theme = e.i(6);
                cur = (e.f(13), e.f(14));
            }
            "al_sweep" => lab.sweeps.push(Sw {
                t0: e.t,
                t1: e.t + e.f(11),
                a: [e.f(7), e.f(8)],
                b: [e.f(9), e.f(10)],
                ax: e.i(4),
                seal: cur.0,
                end: cur.1,
            }),
            "al_burn" => lab.burns.push((e.t, [e.f(3), e.f(4)])),
            "al_sizzle" => lab.sizzles.push((e.t, [e.f(3), e.f(4)])),
            "al_seal" => lab.seals.push(Seal {
                t: e.t,
                c: [e.f(3), e.f(4)],
                h: e.f(5),
                inside: e.i(6) == 1,
                foe: [e.f(7), e.f(8)],
            }),
            _ => {}
        }
    }
    lab
}

/// A theme's colours for a stripe along axis `ax`: its core and its glow (0 to 255). The neon tubes are all the
/// Alto's own colour (`own`).
fn cols(theme: i64, own: V3, ax: i64) -> (V3, V3) {
    let _ = ax;
    match theme {
        1 => (mix(own, WHITE, 0.62), own.map(|v| (v * 1.08).min(255.0))),
        2 => ([255.0, 110.0, 96.0], [255.0, 8.0, 8.0]),
        3 => ([255.0, 238.0, 176.0], [255.0, 168.0, 34.0]),
        _ => ([255.0, 190.0, 40.0], [255.0, 70.0, 0.0]),
    }
}

/// A colour as canvas light.
fn lt(c: V3, s: f64) -> V3 {
    c.map(|v| v / 255.0 * s)
}

/// A colour as floor light for a theme: on the violet floor any blue reads cream, so only the neon keeps it.
fn fl(theme: i64, c: V3, s: f64) -> V3 {
    let mut v = lt(c, s);
    if theme != 1 {
        v[2] = 0.0;
    }
    v
}

/// A neon tube flickers on as the light passes: 1 lit, about 0.15 out.
fn flick(sw: &Sw, along: f64, t: f64) -> f64 {
    let age = t - sw.passed(along);
    if age < 0.0 {
        return 0.0;
    }
    if age > 0.3 {
        return 1.0;
    }
    let n = (age * 30.0).floor() as u64;
    if rnd(sw.seed() + (along * 3.0).floor() as u64, n) > 0.45 {
        1.0
    } else {
        0.12
    }
}

impl AltoSaxLook {
    fn lab_live(&self, t: f64) -> impl Iterator<Item = &Sw> {
        self.lab.sweeps.iter().filter(move |s| s.live(t))
    }

    // ------------------------------------------------------------ the floor

    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if !c.in_fight {
            return;
        }
        let t = c.t.min(p.t_ko + 0.6);
        let th = self.lab.theme;
        let live: Vec<Sw> = self.lab_live(t).copied().collect();
        let seals: Vec<Seal> = self
            .lab
            .seals
            .iter()
            .filter(|s| (0.0..0.8).contains(&(t - s.t)))
            .copied()
            .collect();
        let tick = (t * 12.0).floor() as u64;
        if !live.is_empty() || !seals.is_empty() {
            for (j, light) in ic.iter_mut().enumerate() {
                let q = [c.sxp[j], c.szp[j]];
                for sw in &live {
                    let head = sw.head(t);
                    let (d, along) = to_seg(q, sw.a, head);
                    if d > 0.95 {
                        continue;
                    }
                    let (fade, flare, build) = sw.amp(t);
                    let pulse = 1.0 + 0.35 * build * (0.5 + 0.5 * dmath::sin(t * 40.0));
                    let amp = fade * pulse;
                    let (core, glow_c) = cols(th, self.lab.col, sw.ax);
                    let mut add_l = [0.0_f64; 3];
                    let mut put = |col: V3, v: f64| {
                        for ch in 0..3 {
                            add_l[ch] += col[ch] * v;
                        }
                    };
                    match th {
                        // lava: a band of dark rock, a molten crack down it, crusting and flowing, glowing round it
                        0 => {
                            let vs = (1.0 - d / 0.55).max(0.0);
                            for ch in 0..3 {
                                light[ch] *= 1.0 - 0.55 * vs * fade;
                            }
                            let vc = (1.0 - d / 0.3).max(0.0);
                            let vg = sq((1.0 - d / 0.8).max(0.0));
                            let n = vfx::fbm3(along * 2.2 - t * 0.7, d * 6.0 + 3.0, t * 0.5);
                            let crust = ss(0.46, 0.6, n);
                            let u = (d / 0.3).min(1.0);
                            let hot = if u < 0.4 {
                                mix(
                                    fl(0, [255.0, 220.0, 40.0], 1.5),
                                    fl(0, [255.0, 120.0, 0.0], 1.3),
                                    u / 0.4,
                                )
                            } else {
                                mix(
                                    fl(0, [255.0, 120.0, 0.0], 1.3),
                                    fl(0, [190.0, 24.0, 0.0], 1.0),
                                    (u - 0.4) / 0.6,
                                )
                            };
                            put(hot, vc.sqrt() * (1.0 - 0.85 * crust) * amp);
                            put(fl(0, [255.0, 60.0, 0.0], 0.7), vg * 0.3 * amp);
                            put(fl(0, [255.0, 200.0, 40.0], 1.2), vc * flare);
                        }
                        // neon: the tube's halo on the floor and its bright reflection right under it
                        1 => {
                            let vs = (1.0 - d / 0.6).max(0.0);
                            for ch in 0..3 {
                                light[ch] *= 1.0 - 0.4 * vs * fade;
                            }
                            let f = flick(sw, along, t);
                            let vh = sq((1.0 - d / 0.95).max(0.0));
                            let vr = (1.0 - d / 0.1).max(0.0);
                            put(lt(glow_c, 1.1), (vh * 0.5 + vr * 0.7) * amp * f);
                            put(lt(core, 1.0), vr * 0.4 * amp * f + vh * flare * 0.8);
                        }
                        // laser: a dark burn line under the beam, the beam's red on the floor, pulses racing along it
                        2 => {
                            let vs = (1.0 - d / 0.35).max(0.0);
                            for ch in 0..3 {
                                light[ch] *= 1.0 - 0.5 * vs * fade;
                            }
                            let vl = (1.0 - d / 0.07).max(0.0);
                            let vg = sq((1.0 - d / 0.4).max(0.0));
                            let mut vp = 0.0;
                            for i in 0..3 {
                                let pos = (t * 7.0 + i as f64 * 2.1 + sw.seed() as f64 * 0.001)
                                    .rem_euclid(sw.length().max(0.1) + 2.0)
                                    - 1.0;
                                vp += dmath::exp(-(along - pos) * (along - pos) / 0.03) * (1.0 - d / 0.16).max(0.0);
                            }
                            put([1.3, 0.0, 0.0], (vl * 1.2 + vg * 0.25 + vp * 1.2) * amp);
                            put([1.0, 0.45, 0.2], vl * 0.4 * amp + vg * flare);
                        }
                        // burnt gold: a scorched band, gold leaf down the middle that glitters, an ember edge
                        _ => {
                            let vs = (1.0 - d / 0.5).max(0.0);
                            for ch in 0..3 {
                                light[ch] *= 1.0 - 0.45 * vs * fade;
                            }
                            let vg = (1.0 - d / STRIPE_HW).max(0.0).sqrt();
                            put(fl(3, glow_c, 1.1), vg * 0.7 * amp);
                            let cell = ((q[0] / 0.05).floor() as i64 * 7919 + (q[1] / 0.05).floor() as i64) as u64;
                            let g = rnd(cell, tick);
                            if g > 0.88 && d < STRIPE_HW * 1.4 {
                                put(fl(3, [255.0, 232.0, 60.0], 1.8), (g - 0.88) * 8.0 * amp);
                            }
                            let ve = (1.0 - (d - STRIPE_HW).abs() / 0.045).max(0.0);
                            put(fl(3, [255.0, 90.0, 0.0], 1.4), ve * 0.55 * amp);
                            put(fl(3, [255.0, 214.0, 40.0], 1.2), vg * flare);
                        }
                    }
                    for ch in 0..3 {
                        light[ch] += add_l[ch];
                    }
                }
                // the seal floods the box
                for s in &seals {
                    let (dx, dz) = (q[0] - s.c[0], q[1] - s.c[1]);
                    let r = dx.abs().max(dz.abs());
                    if r > s.h {
                        continue;
                    }
                    let age = t - s.t;
                    let kk = dmath::exp(-age / 0.3);
                    let (core, glow_c) = cols(th, self.lab.col, 0);
                    let v = match th {
                        0 => (0.15 + 0.7 * ss(0.45, 0.7, vfx::fbm3(q[0] * 2.0, q[1] * 2.0, t))) * kk,
                        1 => {
                            let ring = (1.0 - (r - s.h * (age / 0.45).min(1.2)).abs() / 0.09).max(0.0);
                            let ring2 = (1.0 - (r - s.h * ((age - 0.15) / 0.45).clamp(0.0, 1.2)).abs() / 0.09).max(0.0);
                            0.12 * kk + 1.0 * (ring + ring2) * (1.0 - age / 0.8)
                        }
                        2 => {
                            let gx = (1.0 - ((q[0] / 0.3).rem_euclid(1.0) - 0.5).abs() * 2.0 / 0.12).max(0.0);
                            let gz = (1.0 - ((q[1] / 0.3).rem_euclid(1.0) - 0.5).abs() * 2.0 / 0.12).max(0.0);
                            0.1 * kk + 1.0 * gx.max(gz) * (1.0 - age / 0.8)
                        }
                        _ => {
                            let cell = ((q[0] / 0.05).floor() as i64 * 7919 + (q[1] / 0.05).floor() as i64) as u64;
                            0.2 * kk
                                + if rnd(cell, tick + 99) > 0.8 {
                                    1.4 * (1.0 - age / 0.8)
                                } else {
                                    0.0
                                }
                        }
                    };
                    let col = if th == 1 {
                        mix(lt(glow_c, 1.0), lt(cols(1, self.lab.col, 1).1, 1.0), 0.5)
                    } else {
                        fl(th, glow_c, 1.0)
                    };
                    let hot = fl(th, core, 0.6);
                    for ch in 0..3 {
                        light[ch] += col[ch] * v + hot[ch] * kk * 0.25;
                    }
                }
            }
        }
        // the running light's pool
        for sw in &live {
            if t <= sw.t1 {
                let h = sw.head(t);
                let (_, glow_c) = cols(th, self.lab.col, sw.ax);
                floor::disc(ic, c, h[0], h[1], LIGHT_R, fl(th, mix(glow_c, WHITE, 0.3), 1.0), 0.5);
                floor::disc(
                    ic,
                    c,
                    h[0],
                    h[1],
                    LIGHT_R * 0.45,
                    fl(th, [255.0, 240.0, 200.0], 1.1),
                    0.45,
                );
            }
        }
        // where the light caught them, a hot splash
        for &(tb, q) in &self.lab.burns {
            let age = t - tb;
            if (0.0..0.5).contains(&age) {
                let (_, glow_c) = cols(th, self.lab.col, 0);
                floor::disc(
                    ic,
                    c,
                    q[0],
                    q[1],
                    0.5 + age,
                    fl(th, glow_c, 1.1),
                    0.6 * (1.0 - age / 0.5),
                );
            }
        }
        self.sky_canvas(ic, c, t);
        self.sat_canvas(ic, c, t);
        self.cols_canvas(ic, c, t);
    }

    // ------------------------------------------------------------ above the floor

    /// The spotlight's cone from the rafters down to its pool.
    fn lab_cone(&self, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, q: W2, col: V3, k: f64) {
        let s = Light {
            cx: q[0],
            cz: q[1],
            r: LIGHT_R,
            kind: 0,
            t0: 0.0,
            t1: 1.0,
            hot: false,
        };
        let pts = cone_points(f.cam, &s);
        let Some(outline) = hull_of(&pts) else { return };
        let bayer = config::bayer_full();
        let mk = reeds::mask(std::slice::from_ref(&outline), &[], 1);
        let y_max = pts[1..].iter().map(|q| q.1).fold(f64::NEG_INFINITY, f64::max);
        let mut lit: Img<f64> = Img::new(W, H, 1);
        for y in 0..H {
            let fall = ((y_max - y as f64 + 60.0) / 380.0).clamp(0.3, 1.0);
            for x in 0..W {
                let m = f64::from(mk.px(x, y)[0]);
                if m > 0.0 {
                    lit.px_mut(x, y)[0] = (m * fall * 3.0 + bayer.px(x, y)[0] * 0.9).floor() / 3.0;
                }
            }
        }
        reeds::add(arr, &lit, col, 0.4 * k);
        let mut closed = outline.clone();
        closed.push(outline[0]);
        px::polyline(arr, &closed, 1.4, col, 0.6 * k);
        let g = pts[0];
        if -20.0 < g.1 && g.1 < H as f64 {
            fr.glow(g.0, g.1, 9.0, mix(col, WHITE, 0.5), 0.7 * k);
        }
    }

    pub(super) fn lab_over(
        &self,
        p: &PictureCtx,
        f: &FrameCtx<'_>,
        fr: &mut Frame,
        arr: &mut Img<f32>,
        depth: &mut Img<f32>,
    ) {
        if !f.in_fight {
            return;
        }
        let t = f.t.min(p.t_ko + 0.6);
        let cam = f.cam;
        let th = self.lab.theme;
        // the running lights' cones (before the depth-tested effects, as the bold look draws its own)
        for sw in self.lab_live(t) {
            if t <= sw.t1 {
                let (_, glow_c) = cols(th, self.lab.col, sw.ax);
                let fade = ss(sw.t0, sw.t0 + 0.08, t) * (1.0 - ss(sw.t1 - 0.06, sw.t1, t));
                self.lab_cone(f, fr, arr, sw.head(t), mix(glow_c, WHITE, 0.55), fade);
            }
        }
        let depth: &Img<f32> = depth;
        self.sky_over(f, arr, depth, t);
        self.sat_over(f, fr, arr, depth, t);
        self.cols_over(f, fr, arr, depth, t);
        for sw in self.lab_live(t) {
            let (core, glow_c) = cols(th, self.lab.col, sw.ax);
            let head = sw.head(t);
            let (fade, flare, build) = sw.amp(t);
            let pulse = 1.0 + 0.35 * build * (0.5 + 0.5 * dmath::sin(t * 40.0));
            let amp = fade * pulse;
            let l = len(sub(head, sw.a));
            let u = if sw.length() > 1e-9 {
                [(sw.b[0] - sw.a[0]) / sw.length(), (sw.b[1] - sw.a[1]) / sw.length()]
            } else {
                [1.0, 0.0]
            };
            let seed = sw.seed();
            // the running head: a white-hot point, sparks streaming off behind it
            if t <= sw.t1 {
                wglow(arr, depth, cam, head, 0.06, 0.35, mix(glow_c, WHITE, 0.6), 1.2);
                star(arr, depth, cam, head, 0.08, 0.45, t * 7.0, mix(core, WHITE, 0.5), 0.9);
                for i in 0..10_u64 {
                    let ti = ((t - sw.t0) * 30.0).floor() / 30.0 - i as f64 / 30.0;
                    if ti < 0.0 {
                        break;
                    }
                    let at = sw.head(sw.t0 + ti);
                    let col = if th == 2 { glow_c } else { mix(glow_c, core, 0.5) };
                    sparks(
                        arr,
                        depth,
                        cam,
                        at,
                        0.06,
                        t - sw.t0 - ti,
                        0.4,
                        2,
                        2.6,
                        seed + (ti * 30.0) as u64,
                        col,
                        0.8,
                    );
                }
            }
            match th {
                // lava: the crack's molten line in its own colour, embers and little bursts of spit rising off it
                0 => {
                    wline(
                        arr,
                        depth,
                        cam,
                        sw.a,
                        head,
                        0.01,
                        9.0,
                        [255.0, 80.0, 0.0],
                        0.22 * amp + 0.3 * flare,
                    );
                    wline(
                        arr,
                        depth,
                        cam,
                        sw.a,
                        head,
                        0.01,
                        3.0,
                        [255.0, 196.0, 60.0],
                        0.75 * amp + 0.5 * flare,
                    );
                    for i in 0..((l * 4.0) as u64) {
                        let s = rnd(seed, i * 3) * l;
                        let per = 0.9 + 0.8 * rnd(seed, i * 3 + 1);
                        let ph = (t / per + rnd(seed, i * 3 + 2)).rem_euclid(1.0);
                        if t - sw.passed(s) < ph * per {
                            continue;
                        }
                        let q = add(add(sw.a, u, s), [u[1], -u[0]], 0.15 * dmath::sin(ph * 6.0 + i as f64));
                        let y = 0.05 + ph * 1.3;
                        let col = mix([255.0, 230.0, 140.0], [255.0, 70.0, 10.0], ph);
                        wglow(arr, depth, cam, q, y, 0.05, col, 0.9 * (1.0 - ph) * amp);
                    }
                    for i in 0..((l * 1.2) as u64) {
                        let s = rnd(seed + 5, i) * l;
                        let per = 1.3 + rnd(seed + 6, i);
                        let age = (t + rnd(seed + 7, i) * per).rem_euclid(per);
                        if age < 0.35 && t - sw.passed(s) > 0.2 {
                            sparks(
                                arr,
                                depth,
                                cam,
                                add(sw.a, u, s),
                                0.04,
                                age,
                                0.35,
                                4,
                                1.6,
                                seed + 11 * i + (t / per) as u64,
                                [255.0, 150.0, 40.0],
                                1.6,
                            );
                        }
                    }
                }
                // neon: the glass tube on the floor, its core and halo, metal caps at the ends
                1 => {
                    let n = (l / 0.15).ceil().max(1.0) as usize;
                    for j in 0..n {
                        let s0 = l * j as f64 / n as f64;
                        let s1 = l * (j + 1) as f64 / n as f64;
                        let fl = flick(sw, (s0 + s1) * 0.5, t);
                        let (q0, q1) = (add(sw.a, u, s0), add(sw.a, u, s1));
                        wline(arr, depth, cam, q0, q1, 0.1, 10.0, glow_c, 0.32 * amp * fl);
                        wline(
                            arr,
                            depth,
                            cam,
                            q0,
                            q1,
                            0.1,
                            3.0,
                            mix(core, WHITE, 0.3),
                            1.0 * amp * fl + 0.8 * flare,
                        );
                        wline(arr, depth, cam, q0, q1, 0.14, 1.0, WHITE, 0.25 * amp * fl);
                    }
                    wglow(arr, depth, cam, sw.a, 0.1, 0.1, [200.0, 205.0, 215.0], 0.9);
                    if t >= sw.t1 {
                        wglow(arr, depth, cam, sw.b, 0.1, 0.1, [200.0, 205.0, 215.0], 0.9);
                    }
                }
                // laser: the beam at knee height between emitters on the ropes, and pulses running down it
                2 => {
                    let y = 0.35;
                    wline(arr, depth, cam, sw.a, head, y, 9.0, glow_c, 0.5 * amp + 0.6 * flare);
                    wline(arr, depth, cam, sw.a, head, y, 2.0, core, 1.3 * amp + flare);
                    for i in 0..3 {
                        let pos = (t * 7.0 + i as f64 * 2.1 + sw.seed() as f64 * 0.001)
                            .rem_euclid(sw.length().max(0.1) + 2.0)
                            - 1.0;
                        if pos > 0.0 && pos < l {
                            wglow(
                                arr,
                                depth,
                                cam,
                                add(sw.a, u, pos),
                                y,
                                0.14,
                                mix(glow_c, WHITE, 0.5),
                                1.1 * amp,
                            );
                        }
                    }
                    for (q, on) in [(sw.a, true), (sw.b, t >= sw.t1)] {
                        wglow(arr, depth, cam, q, y, 0.16, glow_c, 1.0 * amp);
                        if on {
                            star(arr, depth, cam, q, y, 0.25, 0.3, mix(glow_c, WHITE, 0.5), 0.7 * amp);
                        }
                    }
                }
                // burnt gold: the leaf's line in gold, flakes of gold lifting off and glints along it
                _ => {
                    wline(
                        arr,
                        depth,
                        cam,
                        sw.a,
                        head,
                        0.01,
                        7.0,
                        [255.0, 176.0, 20.0],
                        0.25 * amp + 0.3 * flare,
                    );
                    wline(
                        arr,
                        depth,
                        cam,
                        sw.a,
                        head,
                        0.01,
                        2.0,
                        [255.0, 236.0, 150.0],
                        0.6 * amp + 0.5 * flare,
                    );
                    for i in 0..((l * 4.0) as u64) {
                        let s = rnd(seed, i * 3) * l;
                        let per = 1.4 + 1.0 * rnd(seed, i * 3 + 1);
                        let ph = (t / per + rnd(seed, i * 3 + 2)).rem_euclid(1.0);
                        if t - sw.passed(s) < ph * per {
                            continue;
                        }
                        let q = add(add(sw.a, u, s), [u[1], -u[0]], 0.25 * dmath::sin(ph * 5.0 + i as f64));
                        let tw = 0.5 + 0.5 * dmath::sin(t * 14.0 + i as f64 * 2.3);
                        wglow(
                            arr,
                            depth,
                            cam,
                            q,
                            0.05 + ph * 1.0,
                            0.04,
                            mix(glow_c, WHITE, 0.4 * tw),
                            (0.5 + 0.6 * tw) * (1.0 - ph) * amp,
                        );
                    }
                    for i in 0..((l * 2.0) as u64) {
                        let s = rnd(seed + 3, i) * l;
                        let tw = dmath::sin(t * 6.0 + rnd(seed + 4, i) * TAU);
                        if tw > 0.85 && t - sw.passed(s) > 0.1 {
                            star(
                                arr,
                                depth,
                                cam,
                                add(sw.a, u, s),
                                0.03,
                                0.22,
                                0.4,
                                [255.0, 240.0, 190.0],
                                (tw - 0.85) * 6.0 * amp,
                            );
                        }
                    }
                }
            }
        }
        // the seal: walls of light rise off the box's sides, a ring runs out, and a burst on them if inside
        for s in &self.lab.seals {
            let age = t - s.t;
            if !(0.0..0.9).contains(&age) {
                continue;
            }
            let (core, glow_c) = cols(th, self.lab.col, 0);
            let kk = dmath::exp(-age / 0.3);
            let rise = 0.4 + 2.2 * ss(0.0, 0.35, age);
            for sw in self.lab.sweeps.iter().filter(|sw| (s.t - sw.seal).abs() < 0.1) {
                let (gc, cc) = if th == 1 {
                    (cols(th, self.lab.col, sw.ax).1, cols(th, self.lab.col, sw.ax).0)
                } else {
                    (glow_c, core)
                };
                // the side of the box this stripe makes
                let other = if sw.ax == 0 { 1 } else { 0 };
                let mut p0 = sw.a;
                let mut p1 = sw.a;
                p0[other] = (s.c[other] - s.h).clamp(-A, A);
                p1[other] = (s.c[other] + s.h).clamp(-A, A);
                for i in 0..=10 {
                    let q = lerp(p0, p1, i as f64 / 10.0);
                    path_light(arr, depth, cam, &[(q, 0.02), (q, rise)], 3.0, gc, 0.35 * kk);
                }
                wline(arr, depth, cam, p0, p1, rise, 3.0, mix(cc, WHITE, 0.4), 0.9 * kk);
                wline(arr, depth, cam, p0, p1, 0.04, 6.0, mix(cc, WHITE, 0.6), 1.2 * kk);
            }
            wsquare(
                arr,
                depth,
                cam,
                s.c,
                s.h + age * 2.5,
                0.05,
                4.0,
                mix(glow_c, WHITE, 0.3),
                0.9 * (1.0 - age / 0.9),
            );
            if s.inside {
                let seed = (s.t * 1000.0) as u64;
                star(
                    arr,
                    depth,
                    cam,
                    s.foe,
                    0.7,
                    1.1 * (1.0 - age),
                    age * 2.0,
                    mix(core, WHITE, 0.6),
                    1.4 * kk,
                );
                sparks(
                    arr,
                    depth,
                    cam,
                    s.foe,
                    0.5,
                    age,
                    0.8,
                    26,
                    5.5,
                    seed,
                    mix(glow_c, core, 0.5),
                    1.2,
                );
                wring(
                    arr,
                    depth,
                    cam,
                    s.foe,
                    0.3,
                    0.4 + age * 3.0,
                    3.0,
                    mix(glow_c, WHITE, 0.4),
                    0.9 * (1.0 - age / 0.9),
                );
            }
        }
        // the light catching them, and touches on the stripes
        for &(tb, q) in &self.lab.burns {
            let age = t - tb;
            if (0.0..0.6).contains(&age) {
                let (core, glow_c) = cols(th, self.lab.col, 0);
                sparks(
                    arr,
                    depth,
                    cam,
                    q,
                    0.5,
                    age,
                    0.6,
                    18,
                    4.5,
                    (tb * 1000.0) as u64,
                    mix(glow_c, core, 0.4),
                    1.0,
                );
                wring(
                    arr,
                    depth,
                    cam,
                    q,
                    0.2,
                    0.3 + age * 2.4,
                    2.5,
                    mix(glow_c, WHITE, 0.5),
                    0.9 * (1.0 - age / 0.6),
                );
            }
        }
        for &(tz, q) in &self.lab.sizzles {
            let age = t - tz;
            if (0.0..0.35).contains(&age) {
                let (core, glow_c) = cols(th, self.lab.col, 0);
                sparks(
                    arr,
                    depth,
                    cam,
                    q,
                    0.2,
                    age,
                    0.35,
                    6,
                    2.6,
                    (tz * 1000.0) as u64 + 7,
                    mix(glow_c, core, 0.5),
                    1.4,
                );
            }
        }
    }

    // ------------------------------------------------------------ lights and bloom

    pub(super) fn lab_light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        if !(p.show.grid.t_fight <= t && t < p.t_ko + 0.6) {
            return;
        }
        self.sky_light(l, t);
        self.sat_light(l, t);
        self.cols_light(l, t);
        let th = self.lab.theme;
        for sw in self.lab_live(t) {
            let (_, glow_c) = cols(th, self.lab.col, sw.ax);
            let (fade, flare, _) = sw.amp(t);
            let c = glow_c.map(|v| v / 255.0);
            if t <= sw.t1 {
                let h = sw.head(t);
                l.point(scene::to_world(h[0], h[1], 1.2), c.map(|v| v * 0.9 + 0.15), 2.0);
            }
            let mid = lerp(sw.a, sw.head(t), 0.5);
            l.point(
                scene::to_world(mid[0], mid[1], 0.6),
                c.map(|v| v * (0.4 * fade + 0.7 * flare)),
                2.2,
            );
        }
        for s in &self.lab.seals {
            let age = t - s.t;
            if (0.0..0.6).contains(&age) {
                let c = cols(th, self.lab.col, 0).1.map(|v| v / 255.0);
                l.point(
                    scene::to_world(s.c[0], s.c[1], 1.0),
                    c.map(|v| v * 1.1 * (1.0 - age / 0.6)),
                    2.6,
                );
            }
        }
    }

    pub(super) fn lab_glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        if !f.in_fight {
            return;
        }
        let t = f.t.min(p.t_ko + 0.6);
        self.sky_glows(f, fr, t);
        self.sat_glows(f, fr, t);
        self.cols_glows(f, fr, t);
        let th = self.lab.theme;
        let scr = |q: W2, y: f64| f.cam.wp(&[scene::to_world(q[0].clamp(-A, A), q[1].clamp(-A, A), y)])[0];
        for sw in self.lab_live(t) {
            let (core, glow_c) = cols(th, self.lab.col, sw.ax);
            let (fade, flare, build) = sw.amp(t);
            let head = sw.head(t);
            if t <= sw.t1 {
                let s = scr(head, 0.1);
                fr.glow(s.0, s.1, 26.0, mix(glow_c, WHITE, 0.4), 0.4);
            }
            let y = if th == 2 { 0.35 } else { 0.08 };
            let n = (len(sub(head, sw.a)) / 0.8).ceil() as usize;
            for i in 0..n {
                let s = scr(lerp(sw.a, head, (i as f64 + 0.5) / n as f64), y);
                fr.glow(s.0, s.1, 16.0, glow_c, (0.1 + 0.08 * build) * fade + 0.2 * flare);
            }
            let _ = core;
        }
        for s in &self.lab.seals {
            let age = t - s.t;
            if (0.0..0.6).contains(&age) {
                let (core, glow_c) = cols(th, self.lab.col, 0);
                let c = scr(s.c, 0.3);
                fr.glow(c.0, c.1, 70.0, glow_c, 0.22 * (1.0 - age / 0.6));
                if s.inside {
                    let q = scr(s.foe, 0.6);
                    fr.glow(q.0, q.1, 46.0, mix(core, WHITE, 0.5), 0.9 * (1.0 - age / 0.6));
                }
            }
        }
        for &(tb, q) in &self.lab.burns {
            let age = t - tb;
            if (0.0..0.3).contains(&age) {
                let s = scr(q, 0.6);
                fr.glow(
                    s.0,
                    s.1,
                    36.0,
                    mix(cols(th, self.lab.col, 0).1, WHITE, 0.5),
                    0.8 * (1.0 - age / 0.3),
                );
            }
        }
    }

    // ------------------------------------------------------------ the picture shakes, the ropes ring

    pub(super) fn lab_shake(e: &Event) -> Option<f64> {
        if let Some(v) = sky::shake(e) {
            return Some(v);
        }
        if let Some(v) = sat::shake(e) {
            return Some(v);
        }
        if let Some(v) = cols::shake(e) {
            return Some(v);
        }
        if e.kind == "al_seal" {
            return Some(if e.i(6) == 1 { 1.7 } else { 0.5 });
        }
        if is_hit(e, "sweep") {
            return Some(0.8);
        }
        if is_hit(e, "stripe") {
            return Some(0.12);
        }
        None
    }

    pub(super) fn lab_rope_events(&self) -> Vec<RopeEv> {
        let mut out = Vec::new();
        for sw in &self.lab.sweeps {
            let b = [sw.b[0].clamp(-A, A), sw.b[1].clamp(-A, A)];
            out.push(RopeEv {
                t: sw.t1,
                side: side_at(b),
                x: b[0],
                z: b[1],
                spd: 2.2,
            });
        }
        for s in &self.lab.seals {
            for sw in self.lab.sweeps.iter().filter(|sw| (s.t - sw.seal).abs() < 0.1) {
                for q in [sw.a, sw.b] {
                    let q = [q[0].clamp(-A, A), q[1].clamp(-A, A)];
                    out.push(RopeEv {
                        t: s.t,
                        side: side_at(q),
                        x: q[0],
                        z: q[1],
                        spd: if s.inside { 3.4 } else { 2.0 },
                    });
                }
            }
        }
        out
    }

    /// Whether one of its lights is running at `t` (its bell glows).
    pub(super) fn lab_running(&self, t: f64) -> bool {
        self.lab.sweeps.iter().any(|s| s.t0 <= t && t < s.t1)
            || self.sky_running(t)
            || self.sat_running(t)
            || self.cols_running(t)
    }
}

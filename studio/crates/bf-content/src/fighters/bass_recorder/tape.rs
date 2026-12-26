//! What the BASS RECORDER's pictures are made of: glossy brown tape. It never lies flat, it **stands on its edge** as a ribbon with a
//! cream top edge and light running along it ([`ribbon`]), so it reads on every arena's floor; it is wound into doubles
//! ([`tape_ball`], [`sepia`]), torn into curls ([`curl`]), carried on pearwood reels ([`reel`]) and its words are cream letters
//! pressed into a strip of it ([`label`]).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::px::Surface;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{BAYER, H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::ring::{self, PictureCtx};

use super::vfx::{self, P2};

/// A point of the ring's floor (ring frame).
pub type W2 = [f64; 2];

pub const FACE: V3 = [112.0, 54.0, 30.0];
pub const SHADE: V3 = [54.0, 25.0, 20.0];
pub const GLINT: V3 = [255.0, 196.0, 140.0];
pub const CREAM: V3 = [255.0, 232.0, 200.0];
pub const INK: V3 = [22.0, 12.0, 18.0];
pub const PEAR: V3 = [240.0, 188.0, 150.0];
pub const PEAR_DARK: V3 = [186.0, 120.0, 88.0];
pub const BRASS: V3 = [246.0, 200.0, 84.0];
pub const REC: V3 = [255.0, 44.0, 36.0];
pub const AQUA: V3 = [168.0, 240.0, 228.0];
pub const WHITE: V3 = [255.0, 255.0, 255.0];

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen on the floor, and toward the camera.
pub const U: W2 = [S2, -S2];
pub const D: W2 = [S2, S2];

/// How high the ribbon stands, in units, and how far its top leans out (so that it shows its face end on too).
pub const TALL: f64 = 0.52;
const LEAN: f64 = 0.15;

// ------------------------------------------------------------------ small maths

pub fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

/// A square.
pub fn sq(x: f64) -> f64 {
    x * x
}

pub fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

pub fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
}

pub fn add(a: W2, b: W2, k: f64) -> W2 {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

pub fn dist(a: W2, b: W2) -> f64 {
    dmath::hypot(b[0] - a[0], b[1] - a[1])
}

pub fn unit(a: W2) -> W2 {
    let n = dmath::hypot(a[0], a[1]);
    if n > 1e-9 { [a[0] / n, a[1] / n] } else { U }
}

/// The floor point `u` across and `d` toward the camera from the ring's middle.
pub fn floor_at(u: f64, d: f64) -> W2 {
    [U[0] * u + D[0] * d, U[1] * u + D[1] * d]
}

/// Out fast, then slow; an overshoot that settles.
pub fn back_out(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * u * u * u + 1.7 * u * u
}

pub fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
}

// ------------------------------------------------------------------ the ribbon

/// A point of a ribbon: where on the floor, how high its lower edge is, how far along the tape it is, and how tall it stands
/// (1 is [`TALL`]).
#[derive(Clone, Copy, Debug)]
pub struct Rib {
    pub p: W2,
    pub y: f64,
    pub s: f64,
    pub tall: f64,
}

/// How the light runs along a ribbon.
#[derive(Clone, Copy, Debug)]
pub struct Shine {
    /// Units a second the glints travel (along rising `s`), and the gap between two.
    pub speed: f64,
    pub gap: f64,
    /// How hard it flutters.
    pub flutter: f64,
    /// 0 to 1: how much all of it is lit.
    pub lit: f64,
}

impl Default for Shine {
    fn default() -> Shine {
        Shine {
            speed: -1.6,
            gap: 1.05,
            flutter: 1.0,
            lit: 0.0,
        }
    }
}

/// A ribbon of tape standing on its edge along `pts`: its face shaded by the way it turns, lights running along it, a cream top
/// edge and an ink line under it. `bias` brings it nearer than it is.
pub fn ribbon(arr: &mut Img<f32>, depth: &Img<f32>, cam: &Cam, pts: &[Rib], t: f64, sh: &Shine, bias: f64) {
    if pts.len() < 2 {
        return;
    }
    // each point's foot and top on the screen
    let n = pts.len();
    let mut foot: Vec<(P2, f64)> = Vec::with_capacity(n);
    let mut top: Vec<P2> = Vec::with_capacity(n);
    for i in 0..n {
        let a = pts[i.saturating_sub(1)].p;
        let b = pts[(i + 1).min(n - 1)].p;
        let way = unit([b[0] - a[0], b[1] - a[1]]);
        let side = [-way[1], way[0]];
        let q = pts[i];
        let wave = dmath::sin(q.s * 4.1 - t * 7.0) + 0.6 * dmath::sin(q.s * 9.3 + t * 11.0);
        let lean = (LEAN + 0.045 * wave * sh.flutter) * q.tall.min(1.0);
        let f = vfx::at(cam, q.p[0], q.p[1], q.y);
        let h = TALL * q.tall * (1.0 + 0.05 * wave * sh.flutter);
        let tp = add(q.p, side, lean);
        let g = vfx::at(cam, tp[0], tp[1], q.y + h);
        foot.push((f.s, f.z));
        top.push(g.s);
    }
    for i in 0..n - 1 {
        let ((f0, z0), (f1, z1)) = (foot[i], foot[i + 1]);
        let (g0, g1) = (top[i], top[i + 1]);
        let z = 0.5 * (z0 + z1) - bias;
        let d = unit([pts[i + 1].p[0] - pts[i].p[0], pts[i + 1].p[1] - pts[i].p[1]]);
        // the face is lightest where it runs across the screen
        let across = (d[0] * U[0] + d[1] * U[1]).abs();
        let s = 0.5 * (pts[i].s + pts[i + 1].s);
        // a light runs along it, slanting: the lower half has it a little later
        let glint = |lag: f64| -> f64 {
            let run = ((s - lag - sh.speed * t) / sh.gap).rem_euclid(1.0);
            let near = (run - 0.5).abs();
            if near < 0.05 {
                0.95
            } else if near < 0.10 {
                0.40
            } else {
                0.0
            }
        };
        let base = mix(SHADE, FACE, 0.35 + 0.65 * across);
        let face = mix(base, GLINT, glint(0.0).max(sh.lit));
        let low = mix(mix(SHADE, base, 0.45), GLINT, 0.75 * glint(0.09).max(sh.lit * 0.8));
        let mid0 = (lerp(f0.0, g0.0, 0.42), lerp(f0.1, g0.1, 0.42));
        let mid1 = (lerp(f1.0, g1.0, 0.42), lerp(f1.1, g1.1, 0.42));
        vfx::poly(arr, depth, &[mid0, mid1, g1, g0], z, face, 1.0);
        vfx::poly(arr, depth, &[f0, f1, mid1, mid0], z, low, 1.0);
        vfx::seg(arr, depth, f0, f1, z, 1.0, INK, 0.9);
    }
    for i in 0..n - 1 {
        let z = foot[i].1 - bias - 0.01;
        let up = |p: P2| (p.0, p.1 - 1.0);
        vfx::seg(arr, depth, up(top[i]), up(top[i + 1]), z, 1.0, INK, 0.7);
        vfx::seg(arr, depth, top[i], top[i + 1], z, 1.0, CREAM, 1.0);
    }
}

/// The shadow a ribbon throws on the floor.
pub fn ribbon_shadow(arr: &mut Img<f32>, cam: &Cam, pts: &[Rib], k: f64) {
    let polys: Vec<Vec<P2>> = pts
        .windows(2)
        .map(|w| {
            let q = |r: &Rib, u: f64| {
                let off = 0.10 + 0.55 * r.y + 0.42 * u * r.tall;
                vfx::at(
                    cam,
                    r.p[0] + off * 0.35 * D[0] + off * U[0],
                    r.p[1] + off * 0.35 * D[1] + off * U[1],
                    0.0,
                )
                .s
            };
            vec![q(&w[0], 0.0), q(&w[1], 0.0), q(&w[1], 1.0), q(&w[0], 1.0)]
        })
        .collect();
    ring::layer_blend(arr, &polys, [8.0, 4.0, 16.0], k, None);
}

/// Points along a polyline as a ribbon's, `s0` along the tape at its first.
pub fn ribs(pts: &[W2], y: f64, s0: f64, tall: f64) -> Vec<Rib> {
    let mut s = s0;
    let mut out = Vec::with_capacity(pts.len());
    for (i, &p) in pts.iter().enumerate() {
        if i > 0 {
            s += dist(pts[i - 1], p);
        }
        out.push(Rib { p, y, s, tall });
    }
    out
}

// ------------------------------------------------------------------ curls

/// A torn-off curl of tape, `r` pixels round, turned by `rot`.
pub fn curl(arr: &mut Img<f32>, depth: &Img<f32>, c: P2, z: f64, r: f64, rot: f64, squash: f64) {
    let n = 14;
    let pt = |j: usize, k: f64| {
        let u = j as f64 / f64::from(n);
        let a = rot + 4.6 * u;
        let rr = r * (1.0 - 0.32 * u) * k;
        (c.0 + rr * dmath::cos(a), c.1 + rr * dmath::sin(a) * squash)
    };
    let wide = if r > 5.0 { 3.4 } else { 2.0 };
    for j in 0..n as usize {
        vfx::seg(arr, depth, pt(j, 1.0), pt(j + 1, 1.0), z, wide + 2.0, INK, 1.0);
    }
    for j in 0..n as usize {
        let light = dmath::sin(rot + 4.6 * j as f64 / f64::from(n) + 0.9);
        let col = if light < -0.45 { GLINT } else { mix(SHADE, FACE, 1.15) };
        vfx::seg(arr, depth, pt(j, 1.0), pt(j + 1, 1.0), z, wide, col, 1.0);
    }
    // its edge, in the light
    let k = 1.0 + 0.3 * wide / r.max(1.0);
    for j in 0..n as usize {
        vfx::seg(arr, depth, pt(j, k), pt(j + 1, k), z, 1.0, CREAM, 1.0);
    }
}

// ------------------------------------------------------------------ a ball wound of tape

/// A turn about `axis` (a unit vector) by `a` radians.
pub fn turn(axis: V3, a: f64) -> [V3; 3] {
    let (s, c) = (dmath::sin(a), dmath::cos(a));
    let k = 1.0 - c;
    let [x, y, z] = axis;
    [
        [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
    ]
}

/// The windings of a ball of tape: the axis each goes round, and how wide it is.
const WINDINGS: [(V3, f64); 6] = [
    ([0.0, 1.0, 0.0], 0.40),
    ([0.577, 0.577, 0.577], 0.38),
    ([0.894, 0.0, -0.447], 0.36),
    ([-0.436, 0.218, 0.873], 0.38),
    ([0.267, -0.802, 0.535], 0.34),
    ([-0.707, -0.707, 0.0], 0.36),
];

/// A ball wound of tape.
#[derive(Clone, Copy, Debug)]
pub struct Wound {
    pub c: P2,
    pub r: f64,
    pub z: f64,
    /// Stretched across and up.
    pub sx: f64,
    pub sy: f64,
    pub turn: [V3; 3],
    /// How much is wound of it, 0 to 1.
    pub full: f64,
    /// How solid it is.
    pub a: f64,
    /// 0 to 1: lit up.
    pub lit: f64,
}

impl Wound {
    /// The pixels it may cover, and how they are lit.
    fn px(&self, shows: &dyn Fn(i64, i64) -> bool, bare: bool, put: &mut dyn FnMut(i64, i64, V3)) {
        let b = self;
        let (rx, ry) = (b.r * b.sx, b.r * b.sy);
        if !(rx > 1.0 && ry > 1.0) || !b.c.0.is_finite() || !b.c.1.is_finite() {
            return;
        }
        let strands = (b.r / 3.6).max(2.0);
        let out = (1.0 + 1.6 / b.r) * (1.0 + 1.6 / b.r);
        let rim = (1.0 - 1.4 / b.r) * (1.0 - 1.4 / b.r);
        let (xa, xb) = ((b.c.0 - rx - 3.0).floor() as i64, (b.c.0 + rx + 3.0).ceil() as i64);
        let (ya, yb) = ((b.c.1 - ry - 3.0).floor() as i64, (b.c.1 + ry + 3.0).ceil() as i64);
        for y in ya.max(0)..=yb.min(H as i64 - 1) {
            for x in xa.max(0)..=xb.min(W as i64 - 1) {
                let (dx, dy) = ((x as f64 + 0.5 - b.c.0) / rx, (y as f64 + 0.5 - b.c.1) / ry);
                let d2 = dx * dx + dy * dy;
                if d2 > out || !shows(x, y) {
                    continue;
                }
                let nz = (1.0 - d2).max(0.0).sqrt();
                let len = d2.max(1.0).sqrt();
                let n = [dx / len, dy / len, nz];
                let m: V3 = std::array::from_fn(|i| b.turn[0][i] * n[0] + b.turn[1][i] * n[1] + b.turn[2][i] * n[2]);
                // the last winding over this place
                let mut hit = None;
                for (i, (ax, wide)) in WINDINGS.iter().enumerate().rev() {
                    if (i as f64) > b.full * WINDINGS.len() as f64 {
                        continue;
                    }
                    let lat = m[0] * ax[0] + m[1] * ax[1] + m[2] * ax[2];
                    if lat.abs() < *wide {
                        hit = Some((lat, i, wide - lat.abs()));
                        break;
                    }
                }
                if bare && hit.is_none() {
                    continue;
                }
                if d2 > 1.0 {
                    put(x, y, INK);
                    continue;
                }
                let dither = BAYER[(y as usize) % 4][(x as usize) % 4];
                let lam = (-0.30 * dx - 0.55 * dy + 0.62 * nz).clamp(0.0, 1.0);
                let band = ((lam * 4.0 + 0.8 * dither).floor() / 4.0).min(1.0);
                let (lat, i, edge) = hit.unwrap_or((m[1], 0, 1.0));
                let u = (lat * strands + 0.37 * i as f64).rem_euclid(1.0);
                let tone = mix(SHADE, FACE, 0.15 + 1.0 * band);
                let c = if bare && edge < 0.05 || u < 0.20 {
                    mix(INK, SHADE, 0.45)
                } else if u < 0.45 {
                    mix(tone, GLINT, 0.18 + 0.72 * band * band)
                } else {
                    tone
                };
                let c = if d2 > rim { mix(c, CREAM, 0.72) } else { c };
                put(x, y, mix(c, CREAM, b.lit));
            }
        }
    }
}

/// Draws a ball wound of tape, and stands it in the depth buffer.
pub fn tape_ball(arr: &mut Img<f32>, depth: &mut Img<f32>, b: &Wound) {
    let mut out: Vec<(i64, i64, V3)> = Vec::new();
    b.px(
        &|x, y| vfx::shows(depth, x as usize, y as usize, b.z),
        false,
        &mut |x, y, c| out.push((x, y, c)),
    );
    for (x, y, col) in out {
        vfx::pix(arr, depth, (x as f64 + 0.5, y as f64 + 0.5), b.z, col, b.a);
        if b.a > 0.6 {
            depth.data[y as usize * W + x as usize] = b.z as f32;
        }
    }
}

/// A copy of a fighter, on the ball wound at `b`: its picture printed on cream, round it a rim in its own colour, `show` (0 to 1) how much
/// of the print has come up. `spr` is its model.
pub fn print(arr: &mut Img<f32>, depth: &Img<f32>, b: &Wound, spr: &Img<u8>, rim: V3, show: f64) {
    let (rx, ry) = (b.r * b.sx, b.r * b.sy);
    if show <= 0.02 || !(rx > 2.0 && ry > 2.0) {
        return;
    }
    let z = b.z - 0.01;
    let paper = 0.80 * back_out(show);
    let pale = mix(rim, WHITE, 0.35);
    let thick = 3.0 / b.r;
    let n = spr.w as i64;
    let solid = |x: i64, y: i64| x >= 0 && y >= 0 && x < n && y < n && spr.px(x as usize, y as usize)[3] != 0;
    // as a photograph is exposed: from its own darkest place to its own lightest
    let lum = |q: &[u8]| 0.30 * f64::from(q[0]) + 0.59 * f64::from(q[1]) + 0.11 * f64::from(q[2]);
    let (lo, hi) = (spr.data.as_chunks::<4>().0.iter().filter(|q| q[3] != 0))
        .map(|q| lum(q))
        .fold((255.0, 0.0), |(a, b): (f64, f64), l| (a.min(l), b.max(l)));
    for y in (b.c.1 - ry - 6.0) as i64..=(b.c.1 + ry + 6.0) as i64 {
        for x in (b.c.0 - rx - 6.0) as i64..=(b.c.0 + rx + 6.0) as i64 {
            let at = (x as f64 + 0.5, y as f64 + 0.5);
            let (dx, dy) = ((at.0 - b.c.0) / rx, (at.1 - b.c.1) / ry);
            let d = dmath::hypot(dx, dy);
            let col = if d <= paper {
                // the photograph: brown on cream
                let (sx, sy) = (
                    ((at.0 - b.c.0) / b.sx / back_out(show).max(0.1)).round() as i64 + n / 2,
                    ((at.1 - b.c.1) / b.sy / back_out(show).max(0.1)).round() as i64 + n / 2,
                );
                if d > paper - 1.4 / b.r {
                    INK
                } else if solid(sx, sy) {
                    let q = spr.px(sx as usize, sy as usize);
                    let l = (lum(q) - lo) / (hi - lo).max(24.0);
                    let l = ((l * 5.0).floor() / 4.0).min(1.0);
                    mix([72.0, 32.0, 22.0], [222.0, 150.0, 92.0], l)
                } else if solid(sx - 1, sy) || solid(sx + 1, sy) || solid(sx, sy - 1) || solid(sx, sy + 1) {
                    [46.0, 20.0, 16.0]
                } else if dx + 1.3 * dy < -0.62 * paper {
                    [255.0, 246.0, 226.0]
                } else if dx + 1.3 * dy > 0.80 * paper {
                    [226.0, 192.0, 150.0]
                } else {
                    [246.0, 222.0, 184.0]
                }
            } else if (1.0 - 0.5 / b.r..1.0 + thick).contains(&d) {
                if dx + dy < -0.3 { pale } else { rim }
            } else if (1.0 + thick..1.0 + thick + 1.5 / b.r).contains(&d) {
                INK
            } else {
                continue;
            };
            vfx::pix(arr, depth, at, z, mix(col, WHITE, b.lit), b.a);
        }
    }
}

/// Draws only the windings themselves, round something that shows between them.
pub fn wrapped<S: Surface + ?Sized>(s: &mut S, b: &Wound) {
    b.px(&|_, _| true, true, &mut |x, y, c| s.mix(x as i32, y as i32, c, b.a));
}

// ------------------------------------------------------------------ the enemy's instrument, in sepia

/// Sprites of the enemy's model drawn so far, by radius, yaw step and roll step.
pub type Sprites = Arc<Mutex<BTreeMap<(usize, u32, i64, i64), Arc<Img<u8>>>>>;

/// Fighter `k`'s model at `r` pixels, `yaw` and `roll` degrees, from the cache.
pub fn model(p: &PictureCtx, cache: &Sprites, k: usize, r: f64, yaw: f64, roll: f64) -> Arc<Img<u8>> {
    let r = r.round().clamp(5.0, f64::from(bf_picture::sprite::MAX_RADIUS)) as u32;
    let (ys, rs) = ((yaw / 8.0).round() as i64, (roll / 6.0).round() as i64);
    let mut map = cache.lock().unwrap_or_else(|e| e.into_inner());
    Arc::clone(map.entry((k, r, ys, rs)).or_insert_with(|| {
        Arc::new(bf_picture::sprite::render_sprite(
            &p.meshes[k],
            r,
            ys as f64 * 8.0,
            rs as f64 * 6.0,
        ))
    }))
}

/// Fighter `k`'s model for a round print: one that lies flat is turned aslant, so that it fills the print and reads.
pub fn portrait(p: &PictureCtx, cache: &Sprites, k: usize, r: f64, yaw: f64, roll: f64) -> Arc<Img<u8>> {
    let spr = model(p, cache, k, r, yaw, roll);
    let (mut x0, mut y0, mut x1, mut y1) = (spr.w, spr.h, 0, 0);
    for y in 0..spr.h {
        for x in 0..spr.w {
            if spr.px(x, y)[3] != 0 {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
    }
    if x1 < x0 || (x1 - x0) as f64 <= 1.5 * (y1 - y0 + 1) as f64 {
        return spr;
    }
    model(p, cache, k, 1.04 * r, yaw, roll + 36.0)
}

/// Draws a model's sprite as an old sepia print, cream on ink, middle at `c`.
pub fn sepia(arr: &mut Img<f32>, depth: &Img<f32>, spr: &Img<u8>, c: P2, z: f64, a: f64) {
    let n = spr.w as i64;
    let (x0, y0) = (c.0.round() as i64 - n / 2, c.1.round() as i64 - n / 2);
    let solid = |x: i64, y: i64| x >= 0 && y >= 0 && x < n && y < n && spr.px(x as usize, y as usize)[3] != 0;
    for yy in -1..=n {
        for xx in -1..=n {
            let at = ((x0 + xx) as f64 + 0.5, (y0 + yy) as f64 + 0.5);
            if solid(xx, yy) {
                let q = spr.px(xx as usize, yy as usize);
                let l = (0.30 * f64::from(q[0]) + 0.59 * f64::from(q[1]) + 0.11 * f64::from(q[2])) / 255.0;
                let l = (l * 1.5).min(1.0);
                let col = if l < 0.28 {
                    mix([92.0, 44.0, 26.0], [176.0, 104.0, 62.0], l / 0.28)
                } else {
                    mix([214.0, 150.0, 98.0], [255.0, 240.0, 214.0], (l - 0.28) / 0.72)
                };
                vfx::pix(arr, depth, at, z, col, a);
            } else if solid(xx - 1, yy) || solid(xx + 1, yy) || solid(xx, yy - 1) || solid(xx, yy + 1) {
                vfx::pix(arr, depth, at, z, INK, a);
            }
        }
    }
}

// ------------------------------------------------------------------ reels

/// A pearwood reel seen from the front or from above: middle, radii, how it is turned, how much tape is on it (0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct Reel {
    pub c: P2,
    pub rx: f64,
    pub ry: f64,
    pub rot: f64,
    pub tape: f64,
    pub a: f64,
}

/// Draws a reel where `shows` says it shows: a pearwood flange with three windows, the tape wound behind them, a brass hub.
pub fn reel<S: Surface + ?Sized>(s: &mut S, q: &Reel, shows: &dyn Fn(i64, i64) -> bool) {
    if !(q.rx > 1.0 && q.ry > 1.0) {
        return;
    }
    let big = q.rx > 16.0;
    let edge = 1.0 / q.rx;
    let (xa, xb) = ((q.c.0 - q.rx - 2.0).floor() as i64, (q.c.0 + q.rx + 2.0).ceil() as i64);
    let (ya, yb) = ((q.c.1 - q.ry - 2.0).floor() as i64, (q.c.1 + q.ry + 2.0).ceil() as i64);
    let pack = 0.34 + 0.52 * q.tape.clamp(0.0, 1.0);
    for y in ya..=yb {
        for x in xa..=xb {
            let (dx, dy) = ((x as f64 + 0.5 - q.c.0) / q.rx, (y as f64 + 0.5 - q.c.1) / q.ry);
            let r = dmath::hypot(dx, dy);
            if r > 1.0 + 1.3 * edge || !shows(x, y) {
                continue;
            }
            let a = dmath::atan2(dy, dx);
            // three thin spokes, big windows between them
            let off = ((a - q.rot) / TAU * 3.0 + 0.5).rem_euclid(1.0) - 0.5;
            let from_spoke = (off * TAU / 3.0).abs().min(1.5);
            let window = r > 0.32 && r < 0.86 && r * dmath::sin(from_spoke) > if big { 0.075 } else { 0.12 };
            let lit = (-0.5 * dx - 0.7 * dy).clamp(-1.0, 1.0);
            let hole = if big { 0.10 } else { 0.16 };
            let col = if r > 1.0 || r < hole {
                INK
            } else if r < 0.24 {
                if lit > 0.05 { mix(BRASS, WHITE, 0.35) } else { BRASS }
            } else if window {
                if r < pack {
                    // the pack of tape: fine rings, a streak of light that stays put as the reel turns
                    let ring = ((r * q.rx / 2.6).floor() as i64).rem_euclid(2) == 0;
                    let glare = dmath::cos(2.0 * (a + 0.9));
                    let c = if big && ring {
                        mix(SHADE, FACE, 0.45)
                    } else {
                        mix(SHADE, FACE, 0.85)
                    };
                    if glare > 0.86 { mix(c, GLINT, 0.65) } else { c }
                } else {
                    [40.0, 24.0, 30.0]
                }
            } else if r > 1.0 - 2.2 * edge.max(0.04) {
                if lit > 0.0 { mix(PEAR, WHITE, 0.55) } else { PEAR_DARK }
            } else {
                let grain = dmath::sin(9.0 * r + 3.0 * dmath::sin(a - q.rot)) > 0.75;
                let c = mix(PEAR, WHITE, 0.22 * lit.max(0.0));
                if big && grain {
                    mix(c, PEAR_DARK, 0.4)
                } else {
                    mix(c, PEAR_DARK, 0.5 * (-lit).max(0.0))
                }
            };
            s.mix(x as i32, y as i32, col, q.a);
        }
    }
}

/// The red lamp of a recorder, on or off.
pub fn lamp<S: Surface + ?Sized>(s: &mut S, c: P2, on: bool) {
    let (body, hot) = if on {
        (REC, [255.0, 214.0, 196.0])
    } else {
        ([112.0, 24.0, 28.0], [160.0, 70.0, 68.0])
    };
    let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
    for y in -8i32..=8 {
        for x in -8i32..=8 {
            let d = dmath::hypot(f64::from(x), f64::from(y));
            if d > 4.4 {
                if on && d < 8.0 {
                    s.add(cx + x, cy + y, REC, 0.55 * (1.0 - (d - 4.4) / 3.6));
                }
                continue;
            }
            let col = if d > 3.4 {
                INK
            } else if x < 0 && y < 0 && d < 2.4 {
                hot
            } else {
                body
            };
            s.mix(cx + x, cy + y, col, 1.0);
        }
    }
}

// ------------------------------------------------------------------ words

/// What a sign is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    /// A piece of a recorder in pearwood: its beak, its window, the word on its tube.
    Pear,
    /// The same in gold.
    Gold,
    /// A strip of white splicing tape.
    White,
}

/// A word's sign: what it says, its middle, its letters' size, how it tilts (pixels up at its right end).
#[derive(Clone, Copy, Debug)]
pub struct Sign<'a> {
    pub text: &'a str,
    pub c: P2,
    pub scale: u32,
    pub rock: f64,
    pub made: Made,
    /// The front finger holes under the word and how many of them are covered: the song's three notes as a child learns them.
    pub holes: Option<u8>,
    pub a: f64,
}

/// The letters' ink on wood.
const BURNT: V3 = [66.0, 24.0, 18.0];

/// Draws a sign: the word burnt into a piece of recorder (or written on a strip of splicing tape).
pub fn sign<S: Surface + ?Sized>(s: &mut S, q: &Sign<'_>) {
    if q.a <= 0.02 || q.text.is_empty() {
        return;
    }
    let m = font::text_mask(q.text, q.scale);
    let k = i64::from(q.scale);
    let (w, h) = (m.w as i64, m.h as i64);
    let wood = q.made != Made::White;
    // round the letters: above, below (with the finger holes), the beak with its window on the left, the ring on the right
    let up = 2 + k;
    let row = if q.holes.is_some() { 5 + k } else { 0 };
    let down = 2 + k + row;
    let (left, right) = if wood { (7 + 8 * k, 4 + 2 * k) } else { (6 + k, 6 + k) };
    let half = (w + left + right) as f64 / 2.0;
    let cx = q.c.0.clamp(half + 3.0, W as f64 - half - 3.0);
    let x0 = (cx + (left - right) as f64 / 2.0).round() as i64 - w / 2;
    let y0 = q.c.1.round() as i64 - (h + row) / 2;
    let (top, bot) = (-up, h + down - 1);
    let tall = (bot - top) as f64;
    let (lit, body, dark) = match q.made {
        Made::Pear => (mix(PEAR, WHITE, 0.55), PEAR, PEAR_DARK),
        Made::Gold => ([255.0, 246.0, 178.0], [255.0, 208.0, 70.0], [206.0, 134.0, 22.0]),
        Made::White => (WHITE, [240.0, 244.0, 252.0], [176.0, 188.0, 210.0]),
    };
    // (from the lips: the slope, the window, a ring, the word)
    let (beak, band) = (4 * k + 3, 6 * k + 6);
    for xx in -left - 1..=w + right {
        let slope = -(q.rock * (xx as f64 - w as f64 / 2.0) / (w as f64 / 2.0).max(1.0)).round() as i64;
        // how far the tube reaches up and down here
        let ring = wood
            && ((-left + band..-left + band + 1 + k).contains(&xx) || (w + right - 1 - k..w + right).contains(&xx));
        let (mut a, mut b) = (top as f64, bot as f64);
        if ring {
            a -= 1.0;
            b += 1.0;
        } else if wood && xx < -left + beak {
            // the beak: its back slopes down to the lips
            let u = ((xx + left) as f64 / beak as f64).clamp(0.0, 1.0);
            a += tall * (0.62 * sq(1.0 - u) + 0.06 * (1.0 - u));
            b -= tall * 0.16 * (1.0 - u) * (1.0 - u);
        }
        for yy in (top - 3)..=(bot + 3) {
            let y = yy as f64;
            let tooth = if wood { 0 } else { ((yy - top) / 3).rem_euclid(2) * 2 };
            let ends = xx < -left + tooth || xx >= w + right - 2 + tooth;
            let edge = if ends || y < a || y > b {
                let near = xx >= -left - 1 + tooth && xx < w + right - 1 + tooth && y >= a - 1.0 && y <= b + 1.0;
                if !near {
                    continue;
                }
                true
            } else {
                false
            };
            let on = xx >= 0 && yy >= 0 && xx < w && yy < h && m.px(xx as usize, yy as usize)[0] != 0;
            let v = (y - a) / (b - a).max(1.0);
            let hole = q.holes.and_then(|n| {
                let gap = 5 + 4 * k;
                (0..3i64).find_map(|j| {
                    let (dx, dy) = (xx - (w / 2 + (j - 1) * gap), yy - (h + 2 + k));
                    let d = dmath::hypot(dx as f64, dy as f64);
                    let r = 1.4 + 0.8 * k as f64;
                    (d <= r + 0.3).then(|| if j < i64::from(n) || d > r - 0.9 { BURNT } else { CREAM })
                })
            });
            // the window it speaks through, below the beak: its pale lip on the word's side
            let wx = xx - (-left + beak);
            let window = wood && (0..2 + 2 * k).contains(&wx) && (0.24..0.60).contains(&v);
            let col = if edge {
                INK
            } else if on {
                if q.made == Made::White {
                    [40.0, 44.0, 66.0]
                } else {
                    BURNT
                }
            } else if let Some(c) = hole {
                c
            } else if window {
                if wx > 2 * k - 1 { lit } else { INK }
            } else if ring {
                if v < 0.35 { WHITE } else { CREAM }
            } else if v < 0.14 {
                lit
            } else if v > 0.86 {
                dark
            } else {
                body
            };
            s.mix((x0 + xx) as i32, (y0 + yy + slope) as i32, col, q.a);
        }
    }
}

/// A breath out of the window, `u` 0 to 1: a white puff that splits in two on the lip, `r` pixels.
pub fn puff<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let out = 1.0 - (1.0 - u) * (1.0 - u);
    for (dx, dy, k) in [(-0.9, -1.1, 1.0), (0.95, -0.8, 0.85)] {
        let m = (c.0 + dx * r * (0.3 + 1.3 * out), c.1 + dy * r * (0.3 + 1.5 * out));
        let rr = r * k * (0.45 + 0.75 * out);
        let hole = rr * ss(0.45, 1.0, u);
        for y in (m.1 - rr - 1.0) as i32..=(m.1 + rr + 1.0) as i32 {
            for x in (m.0 - rr - 1.0) as i32..=(m.0 + rr + 1.0) as i32 {
                let (ex, ey) = (f64::from(x) + 0.5 - m.0, f64::from(y) + 0.5 - m.1);
                // lumpy
                let a = dmath::atan2(ey, ex);
                let d = dmath::hypot(ex, ey * 1.15) * (1.0 + 0.10 * dmath::cos(5.0 * a + dx));
                if d < rr && d >= hole {
                    let col = if ey > 0.35 * rr { [196.0, 212.0, 230.0] } else { WHITE };
                    s.mix(x, y, col, 0.92 * (1.0 - ss(0.6, 1.0, u)));
                }
            }
        }
    }
}

/// Letters with an ink edge and no strip.
pub fn letters<S: Surface + ?Sized>(s: &mut S, text: &str, c: P2, scale: u32, ink: V3, a: f64) {
    let m = font::text_mask(text, scale);
    let (w, h) = (m.w as i64, m.h as i64);
    let (x0, y0) = (c.0.round() as i64 - w / 2, c.1.round() as i64 - h / 2);
    let on = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h && m.px(x as usize, y as usize)[0] != 0;
    let e = i64::from(scale.div_ceil(2));
    for yy in -e..h + e {
        for xx in -e..w + e {
            let near = (-e..=e).any(|dy| (-e..=e).any(|dx| on(xx + dx, yy + dy)));
            if on(xx, yy) {
                s.mix((x0 + xx) as i32, (y0 + yy) as i32, ink, a);
            } else if near {
                s.mix((x0 + xx) as i32, (y0 + yy) as i32, INK, a);
            }
        }
    }
}

/// The PLAY sign (`n` triangles; pointing left when `back`), about `r` pixels high from its middle.
pub fn play_sign<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, n: usize, back: bool, col: V3, a: f64) {
    let step = 1.7 * r;
    for j in 0..n {
        let cx = c.0 + (j as f64 - (n as f64 - 1.0) / 2.0) * step;
        for e in [1.5, 0.0] {
            let rr = r + e;
            let ink = if e > 0.0 { INK } else { col };
            for y in (-rr.ceil() as i64)..=(rr.ceil() as i64) {
                let room = 1.55 * (rr - (y as f64).abs());
                if room < 0.0 {
                    continue;
                }
                let x_a = -0.8 * r - e;
                for x in 0..=(room.floor() as i64) {
                    let xx = x_a + x as f64;
                    let xx = if back { -xx } else { xx };
                    s.mix((cx + xx).round() as i32, (c.1.round() as i64 + y) as i32, ink, a);
                }
            }
        }
    }
}

/// How a small thing flies up and comes down again, `u` 0 to 1.
pub fn arc(u: f64) -> f64 {
    dmath::sin(PI * u.clamp(0.0, 1.0))
}

// ------------------------------------------------------------------ things drawn in their own frame

/// Calls `f(px, py, x, y)` for the pixels of a box turned by `ang` about `c`: `x` along it, `y` across.
pub fn stamp_px(c: P2, ang: f64, xs: (f64, f64), ys: (f64, f64), f: &mut dyn FnMut(i32, i32, f64, f64)) {
    let (sn, cs) = (dmath::sin(ang), dmath::cos(ang));
    let corner = [(xs.0, ys.0), (xs.1, ys.0), (xs.1, ys.1), (xs.0, ys.1)]
        .map(|(x, y)| (c.0 + x * cs - y * sn, c.1 + x * sn + y * cs));
    let lo = |g: fn(&P2) -> f64| corner.iter().map(g).fold(f64::MAX, f64::min);
    let hi = |g: fn(&P2) -> f64| corner.iter().map(g).fold(f64::MIN, f64::max);
    let (xa, xb) = (lo(|q| q.0).max(0.0) as i32, hi(|q| q.0).min(W as f64 - 1.0) as i32);
    let (ya, yb) = (lo(|q| q.1).max(0.0) as i32, hi(|q| q.1).min(H as f64 - 1.0) as i32);
    for py in ya..=yb {
        for px in xa..=xb {
            let (dx, dy) = (f64::from(px) + 0.5 - c.0, f64::from(py) + 0.5 - c.1);
            let (x, y) = (dx * cs + dy * sn, dy * cs - dx * sn);
            if x >= xs.0 && x <= xs.1 && y >= ys.0 && y <= ys.1 {
                f(px, py, x, y);
            }
        }
    }
}

/// Draws a thing given in its own frame (its colour at `x` along it and `y` across, or nothing), turned by `ang` about `c`.
pub fn stamp<S: Surface + ?Sized>(
    s: &mut S,
    c: P2,
    ang: f64,
    xs: (f64, f64),
    ys: (f64, f64),
    col: &dyn Fn(f64, f64) -> Option<V3>,
) {
    stamp_px(c, ang, xs, ys, &mut |px, py, x, y| {
        if let Some(q) = col(x, y) {
            s.mix(px, py, q, 1.0);
        }
    });
}

/// Rows of the picture round `c` pulled sideways, as a tape's picture tears when it is pulled back: `up` rows above and below, `wide`
/// pixels each way. `t` stirs it.
pub fn tear(img: &mut Img<u8>, c: P2, up: i64, wide: i64, t: f64) {
    let (ya, yb) = ((c.1 as i64 - up).max(0), (c.1 as i64 + up).min(H as i64));
    let (xa, xb) = (
        (c.0 as i64 - wide).max(0) as usize,
        (c.0 as i64 + wide).clamp(0, W as i64 - 1) as usize,
    );
    for y in ya..yb {
        let n = vfx::rnd((y / 3) as u64 + 991 * (t * 60.0) as u64, 5);
        let shift = if n > 0.55 {
            ((n - 0.55) * 16.0).round() as usize
        } else {
            0
        };
        if shift == 0 {
            continue;
        }
        let row = y as usize * img.w * img.c;
        let ch = img.c;
        for x in xa..xb.saturating_sub(shift) {
            for j in 0..3 {
                img.data[row + x * ch + j] = img.data[row + (x + shift) * ch + j];
            }
        }
    }
}

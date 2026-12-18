//! An effects kit for the rework's finished looks: fire, smoke, sparks and lightning as layered, animated pixel
//! art that sits in the scene (hidden behind what stands in front of it, lighting what is near it).
//!
//! Everything is a function of the frame's time and the fight's events, so a frame can be drawn on its own.
//!
//! - [`Field`]: heat splatted in soft blobs. [`burn`] turns it into flame: the heat is worn away by moving noise
//!   (the tongues), cut into hard colour bands from white-hot to deep red with a dithered edge, and haloed.
//! - [`smoke`]: the same field as banded, drifting smoke.
//! - [`haze`]: the air over a fire bends what is behind it.
//! - [`streak`], [`dot`]: sparks and embers, as light.
//! - [`bolt_path`], [`bolt`]: jagged lightning with a white core and a coloured glow.
//! - [`Scorch`]: what a fire leaves on the floor.

#![allow(
    clippy::needless_range_loop,
    clippy::collapsible_if,
    clippy::manual_is_multiple_of,
    clippy::too_many_arguments
)]

use bf_core::dmath::{self};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{self, H, W};
use bf_picture::img::Img;
use bf_picture::scene;

pub type P2 = (f64, f64);

/// A well-mixed number from a seed.
pub fn hash(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// The `n`th random number of a seed, from 0 up to 1.
pub fn rnd(seed: u64, n: u64) -> f64 {
    (hash(seed.wrapping_mul(0x2545_F491_4F6C_DD1D).wrapping_add(n)) >> 11) as f64 / (1u64 << 53) as f64
}

fn lat(ix: i64, iy: i64, iz: i64) -> f64 {
    let h = hash(
        (ix as u64).wrapping_mul(73_856_093)
            ^ (iy as u64).wrapping_mul(19_349_663)
            ^ (iz as u64).wrapping_mul(83_492_791),
    );
    (h >> 40) as f64 / (1u64 << 24) as f64
}

fn smooth(u: f64) -> f64 {
    u * u * (3.0 - 2.0 * u)
}

/// Smooth noise in space and time, 0 to 1.
pub fn noise3(x: f64, y: f64, z: f64) -> f64 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let (ix, iy, iz) = (fx as i64, fy as i64, fz as i64);
    let (u, v, w) = (smooth(x - fx), smooth(y - fy), smooth(z - fz));
    let mut out = 0.0;
    for (dz, wz) in [(0, 1.0 - w), (1, w)] {
        for (dy, wy) in [(0, 1.0 - v), (1, v)] {
            let a = lat(ix, iy + dy, iz + dz);
            let b = lat(ix + 1, iy + dy, iz + dz);
            out += (a + (b - a) * u) * wy * wz;
        }
    }
    out
}

/// Two layers of [`noise3`], 0 to 1.
pub fn fbm3(x: f64, y: f64, z: f64) -> f64 {
    0.64 * noise3(x, y, z) + 0.36 * noise3(x * 2.13 + 7.3, y * 2.13 + 1.7, z * 1.6 + 3.1)
}

/// A point of the ring on the screen: where, how many pixels a unit is there, and how deep it is.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub s: P2,
    pub ppu: f64,
    pub z: f64,
}

/// The ring-frame point `(x, zr)` at height `y`.
pub fn at(cam: &Cam, x: f64, zr: f64, y: f64) -> At {
    let pc = cam.to_cam(&[scene::to_world(x, zr, y)])[0];
    let s = cam.proj(&[pc])[0];
    let ppu = if pc[2] > cam.near { cam.f / pc[2] } else { 0.0 };
    At { s, ppu, z: pc[2] }
}

fn bayer(x: usize, y: usize) -> f64 {
    config::bayer_full().px(x, y)[0]
}

/// Heat on the screen, and how deep it is.
pub struct Field {
    pub heat: Vec<f32>,
    pub zs: Vec<f32>,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl Default for Field {
    fn default() -> Self {
        Field::new()
    }
}

impl Field {
    pub fn new() -> Field {
        Field {
            heat: vec![0.0; W * H],
            zs: vec![0.0; W * H],
            x0: W,
            y0: H,
            x1: 0,
            y1: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.x1 <= self.x0
    }

    /// A soft blob of `heat` at `c`, `r` pixels wide, `z` deep.
    pub fn splat(&mut self, c: P2, r: f64, heat: f64, z: f64) {
        self.oval(c, r, r, heat, z);
    }

    /// A soft blob `rx` by `ry` pixels.
    pub fn oval(&mut self, c: P2, rx: f64, ry: f64, heat: f64, z: f64) {
        if !(rx > 0.0 && ry > 0.0 && heat > 0.0) || !c.0.is_finite() || !c.1.is_finite() {
            return;
        }
        let (rx, ry) = (rx.max(1.3), ry.max(1.3));
        let xa = (c.0 - rx).floor().max(0.0) as usize;
        let ya = (c.1 - ry).floor().max(0.0) as usize;
        let xb = ((c.0 + rx).ceil() as i64).min(W as i64 - 1);
        let yb = ((c.1 + ry).ceil() as i64).min(H as i64 - 1);
        if xb < xa as i64 || yb < ya as i64 {
            return;
        }
        let (xb, yb) = (xb as usize, yb as usize);
        for y in ya..=yb {
            let dy = (y as f64 + 0.5 - c.1) / ry;
            for x in xa..=xb {
                let dx = (x as f64 + 0.5 - c.0) / rx;
                let q = 1.0 - dx * dx - dy * dy;
                if q > 0.0 {
                    let h = (q * q * heat) as f32;
                    let i = y * W + x;
                    self.heat[i] += h;
                    self.zs[i] += h * z as f32;
                }
            }
        }
        self.x0 = self.x0.min(xa);
        self.y0 = self.y0.min(ya);
        self.x1 = self.x1.max(xb + 1);
        self.y1 = self.y1.max(yb + 1);
    }
}

/// One colour band of a flame: from this heat up, this colour, this solid.
pub type Band = (f64, V3, f64);

/// Fire: white-hot, yellow, orange, red, and a smoky rim.
pub const FIRE: [Band; 7] = [
    (1.62, [255.0, 251.0, 232.0], 1.0),
    (1.14, [255.0, 234.0, 124.0], 1.0),
    (0.80, [255.0, 190.0, 46.0], 1.0),
    (0.56, [255.0, 126.0, 20.0], 1.0),
    (0.38, [228.0, 64.0, 14.0], 0.96),
    (0.26, [146.0, 28.0, 18.0], 0.82),
    (0.18, [58.0, 16.0, 14.0], 0.5),
];

/// A jet engine's fire: a blue-white core in an orange coat.
pub const JET: [Band; 7] = [
    (1.62, [250.0, 253.0, 255.0], 1.0),
    (1.14, [176.0, 226.0, 255.0], 1.0),
    (0.80, [84.0, 160.0, 255.0], 1.0),
    (0.56, [255.0, 150.0, 40.0], 1.0),
    (0.38, [232.0, 70.0, 16.0], 0.96),
    (0.26, [146.0, 28.0, 18.0], 0.82),
    (0.18, [58.0, 16.0, 14.0], 0.5),
];

/// How a field burns.
pub struct Flame<'a> {
    pub bands: &'a [Band],
    /// How fast the tongues travel, in pixels a second.
    pub flow: P2,
    /// The size of a tongue, in pixels.
    pub cell: f64,
    /// How much of the heat the noise wears away, 0 to 1.
    pub rough: f64,
    /// The light around the fire.
    pub halo: V3,
    pub halo_k: f64,
}

impl Flame<'_> {
    pub fn fire(flow: P2) -> Flame<'static> {
        Flame {
            bands: &FIRE,
            flow,
            cell: 7.0,
            rough: 0.5,
            halo: [255.0, 120.0, 36.0],
            halo_k: 0.42,
        }
    }
}

/// Whether something `z` deep shows at a pixel.
pub fn shows(depth: &Img<f32>, x: usize, y: usize, z: f64) -> bool {
    z <= f64::from(depth.data[y * W + x]) + 0.02
}

/// The field as flame.
pub fn burn(arr: &mut Img<f32>, depth: &Img<f32>, fld: &Field, t: f64, fl: &Flame<'_>) {
    if fld.is_empty() {
        return;
    }
    let low = fl.bands.last().map_or(0.2, |b| b.0);
    for y in fld.y0..fld.y1 {
        for x in fld.x0..fld.x1 {
            let i = y * W + x;
            let h = f64::from(fld.heat[i]);
            if h < 0.03 {
                continue;
            }
            let z = f64::from(fld.zs[i]) / h;
            if z > f64::from(depth.data[i]) + 0.02 {
                continue;
            }
            let n = fbm3(
                (x as f64 - fl.flow.0 * t) / fl.cell,
                (y as f64 - fl.flow.1 * t) / fl.cell,
                t * 2.6,
            );
            // the middle of a fire is steady; its edge is all tongues
            let rough = fl.rough * (1.0 - 0.55 * ((h - 0.6) / 1.4).clamp(0.0, 1.0));
            let v = h * (1.0 - rough + 2.0 * rough * n);
            let vd = v * (1.0 + 0.2 * (bayer(x, y) - 0.5));
            let px = &mut arr.data[i * 3..i * 3 + 3];
            if let Some(&(_, col, a)) = fl.bands.iter().find(|b| vd >= b.0) {
                for c in 0..3 {
                    px[c] = (f64::from(px[c]) * (1.0 - a) + col[c] * a) as f32;
                }
            } else {
                let g = (h.min(low * 1.6) / (low * 1.6)) * fl.halo_k;
                for c in 0..3 {
                    px[c] += (fl.halo[c] * g) as f32;
                }
            }
        }
    }
}

/// The field as smoke, from `dark` where it is thick to `light` at its edge.
pub fn smoke(arr: &mut Img<f32>, depth: &Img<f32>, fld: &Field, t: f64, dark: V3, light: V3, max_a: f64) {
    if fld.is_empty() {
        return;
    }
    for y in fld.y0..fld.y1 {
        for x in fld.x0..fld.x1 {
            let i = y * W + x;
            let h = f64::from(fld.heat[i]);
            if h < 0.05 {
                continue;
            }
            let z = f64::from(fld.zs[i]) / h;
            if z > f64::from(depth.data[i]) + 0.02 {
                continue;
            }
            let n = fbm3(x as f64 / 9.0, (y as f64 + 26.0 * t) / 9.0, t * 0.9);
            let v = h * (0.45 + 1.1 * n) + 0.16 * (bayer(x, y) - 0.5);
            let step = (v * 3.2).floor().clamp(0.0, 3.0);
            if step < 1.0 {
                continue;
            }
            let a = max_a * step / 3.0;
            let k = (step - 1.0) / 2.0;
            let px = &mut arr.data[i * 3..i * 3 + 3];
            for c in 0..3 {
                let col = light[c] + (dark[c] - light[c]) * k;
                px[c] = (f64::from(px[c]) * (1.0 - a) + col * a) as f32;
            }
        }
    }
}

/// Hot air: the picture under the field wavers sideways by up to `amp` pixels.
pub fn haze(arr: &mut Img<f32>, fld: &Field, t: f64, amp: f64) {
    if fld.is_empty() {
        return;
    }
    let src = arr.data.clone();
    for y in fld.y0..fld.y1 {
        for x in fld.x0..fld.x1 {
            let i = y * W + x;
            let h = f64::from(fld.heat[i]).min(1.0);
            if h < 0.08 {
                continue;
            }
            let wave =
                dmath::sin(y as f64 * 0.8 + t * 13.0) + 0.6 * dmath::sin(y as f64 * 0.37 - t * 8.0 + x as f64 * 0.11);
            let dx = (amp * h * wave * 0.7).round() as i64;
            if dx == 0 {
                continue;
            }
            let xs = (x as i64 + dx).clamp(0, W as i64 - 1) as usize;
            let j = y * W + xs;
            arr.data[i * 3..i * 3 + 3].copy_from_slice(&src[j * 3..j * 3 + 3]);
        }
    }
}

/// Light added at one pixel, if nothing stands in front of it.
pub fn dot(arr: &mut Img<f32>, depth: &Img<f32>, p: P2, z: f64, col: V3, k: f64) {
    if !(p.0 >= 0.0 && p.1 >= 0.0 && p.0 < W as f64 && p.1 < H as f64) {
        return;
    }
    let (x, y) = (p.0 as usize, p.1 as usize);
    if !shows(depth, x, y, z) {
        return;
    }
    let i = (y * W + x) * 3;
    for c in 0..3 {
        arr.data[i + c] += (col[c] * k) as f32;
    }
}

/// Pixels set to a colour (not added), if nothing stands in front.
pub fn pix(arr: &mut Img<f32>, depth: &Img<f32>, p: P2, z: f64, col: V3, a: f64) {
    if !(p.0 >= 0.0 && p.1 >= 0.0 && p.0 < W as f64 && p.1 < H as f64) {
        return;
    }
    let (x, y) = (p.0 as usize, p.1 as usize);
    if !shows(depth, x, y, z) {
        return;
    }
    let i = (y * W + x) * 3;
    for c in 0..3 {
        arr.data[i + c] = (f64::from(arr.data[i + c]) * (1.0 - a) + col[c] * a) as f32;
    }
}

/// A spark's streak from `a` (its tail, dim) to `b` (its head, bright), as light.
pub fn streak(arr: &mut Img<f32>, depth: &Img<f32>, a: P2, b: P2, z: f64, col: V3, k: f64) {
    let n = dmath::hypot(b.0 - a.0, b.1 - a.1).ceil().clamp(1.0, 40.0);
    let steps = n as usize;
    for j in 0..=steps {
        let s = j as f64 / n;
        let p = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        dot(arr, depth, p, z, col, k * (0.25 + 0.75 * s));
    }
}

/// A solid line of pixels, depth-tested.
pub fn seg(arr: &mut Img<f32>, depth: &Img<f32>, a: P2, b: P2, z: f64, w: f64, col: V3, alpha: f64) {
    let n = (dmath::hypot(b.0 - a.0, b.1 - a.1) * 1.5).ceil().clamp(1.0, 900.0);
    let steps = n as usize;
    let hw = (w - 1.0).max(0.0) / 2.0;
    let mut last = (i64::MIN, i64::MIN);
    for j in 0..=steps {
        let s = j as f64 / n;
        let p = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        let q = (p.0.floor() as i64, p.1.floor() as i64);
        if q == last {
            continue;
        }
        last = q;
        if hw < 0.5 {
            pix(arr, depth, p, z, col, alpha);
        } else {
            let r = hw.ceil() as i64;
            for dy in -r..=r {
                for dx in -r..=r {
                    if ((dx * dx + dy * dy) as f64) <= (hw + 0.35) * (hw + 0.35) {
                        pix(arr, depth, (p.0 + dx as f64, p.1 + dy as f64), z, col, alpha);
                    }
                }
            }
        }
    }
}

/// A filled polygon in solid colour, hidden behind what is in front of it.
pub fn poly(arr: &mut Img<f32>, depth: &Img<f32>, pts: &[P2], z: f64, col: V3, alpha: f64) {
    if pts.len() < 3 || pts.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
        return;
    }
    let ya = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor().max(0.0) as i64;
    let yb = (pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i64).min(H as i64 - 1);
    for y in ya..=yb {
        let yc = y as f64 + 0.5;
        let mut xs: Vec<f64> = Vec::new();
        for j in 0..pts.len() {
            let (p, q) = (pts[j], pts[(j + 1) % pts.len()]);
            if (p.1 <= yc) != (q.1 <= yc) {
                xs.push(p.0 + (q.0 - p.0) * (yc - p.1) / (q.1 - p.1));
            }
        }
        xs.sort_by(f64::total_cmp);
        for w in xs.chunks(2) {
            if w.len() == 2 {
                let xa = (w[0] - 0.5).ceil().max(0.0) as i64;
                let xb = ((w[1] - 0.5).floor() as i64).min(W as i64 - 1);
                for x in xa..=xb {
                    pix(arr, depth, (x as f64 + 0.5, yc), z, col, alpha);
                }
            }
        }
    }
}

/// A closed outline of a polygon.
pub fn outline(arr: &mut Img<f32>, depth: &Img<f32>, pts: &[P2], z: f64, w: f64, col: V3, alpha: f64) {
    for j in 0..pts.len() {
        seg(arr, depth, pts[j], pts[(j + 1) % pts.len()], z, w, col, alpha);
    }
}

/// A jagged path from `a` to `b`: each half is broken again, `depth` times.
#[allow(dead_code)]
pub fn bolt_path(a: P2, b: P2, seed: u64, rough: f64, depth: u32) -> Vec<P2> {
    let mut pts = vec![a, b];
    let mut amp = dmath::hypot(b.0 - a.0, b.1 - a.1) * rough;
    for lvl in 0..depth {
        let mut next = Vec::with_capacity(pts.len() * 2);
        for (j, w) in pts.windows(2).enumerate() {
            let (p, q) = (w[0], w[1]);
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let len = dmath::hypot(dx, dy).max(1e-6);
            let off = (rnd(seed, u64::from(lvl) * 1000 + j as u64) - 0.5) * 2.0 * amp;
            let along = (rnd(seed, u64::from(lvl) * 1000 + j as u64 + 500) - 0.5) * 0.3;
            let m = (
                p.0 + dx * (0.5 + along) - dy / len * off,
                p.1 + dy * (0.5 + along) + dx / len * off,
            );
            next.push(p);
            next.push(m);
        }
        next.push(b);
        pts = next;
        amp *= 0.52;
    }
    pts
}

/// Lightning along a path: a wide glow, a coloured body and a white core. `k` 0 to 1 is how bright.
#[allow(dead_code)]
pub fn bolt(arr: &mut Img<f32>, depth: &Img<f32>, pts: &[P2], z: f64, w: f64, col: V3, k: f64) {
    for wd in pts.windows(2) {
        let (a, b) = (wd[0], wd[1]);
        let n = (dmath::hypot(b.0 - a.0, b.1 - a.1)).ceil().clamp(1.0, 600.0);
        for j in 0..=(n as usize) {
            let s = j as f64 / n;
            let p = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
            let r = (w * 2.6).ceil() as i64;
            for dy in -r..=r {
                for dx in -r..=r {
                    let d = dmath::hypot(dx as f64, dy as f64);
                    if d <= w * 2.6 {
                        let g = 1.0 - d / (w * 2.6);
                        dot(arr, depth, (p.0 + dx as f64, p.1 + dy as f64), z, col, 0.05 * g * g * k);
                    }
                }
            }
        }
    }
    for wd in pts.windows(2) {
        seg(arr, depth, wd[0], wd[1], z, w + 1.0, col, k.min(1.0));
    }
    for wd in pts.windows(2) {
        seg(
            arr,
            depth,
            wd[0],
            wd[1],
            z,
            (w - 1.0).max(1.0),
            [255.0, 255.0, 255.0],
            k.min(1.0),
        );
    }
}

/// What burning leaves on the floor: a coarse map of the ring.
pub struct Scorch {
    g: Vec<f32>,
}

const SN: usize = 72;
const SPAN: f64 = scene::A + 0.3;

impl Default for Scorch {
    fn default() -> Self {
        Scorch::new()
    }
}

impl Scorch {
    pub fn new() -> Scorch {
        Scorch { g: vec![0.0; SN * SN] }
    }

    fn cell(v: f64) -> f64 {
        (v + SPAN) / (2.0 * SPAN) * SN as f64
    }

    /// A burn of strength `k` at the ring point, `r` units wide.
    pub fn add(&mut self, x: f64, z: f64, r: f64, k: f64) {
        let (cx, cz, cr) = (Self::cell(x), Self::cell(z), r / (2.0 * SPAN) * SN as f64);
        let xa = (cx - cr).floor().max(0.0) as usize;
        let za = (cz - cr).floor().max(0.0) as usize;
        let xb = ((cx + cr).ceil() as i64).min(SN as i64 - 1);
        let zb = ((cz + cr).ceil() as i64).min(SN as i64 - 1);
        if xb < 0 || zb < 0 {
            return;
        }
        for iz in za..=(zb as usize) {
            for ix in xa..=(xb as usize) {
                let d2 = ((ix as f64 + 0.5 - cx) * (ix as f64 + 0.5 - cx)
                    + (iz as f64 + 0.5 - cz) * (iz as f64 + 0.5 - cz))
                    / (cr * cr).max(1e-9);
                if d2 < 1.0 {
                    let q = 1.0 - d2;
                    let v = &mut self.g[iz * SN + ix];
                    *v = v.max((q * q * k) as f32);
                }
            }
        }
    }

    /// How burnt the ring point is, 0 to 1 and more.
    pub fn get(&self, x: f64, z: f64) -> f64 {
        let (cx, cz) = (Self::cell(x) - 0.5, Self::cell(z) - 0.5);
        if !(cx >= 0.0 && cz >= 0.0 && cx < (SN - 1) as f64 && cz < (SN - 1) as f64) {
            return 0.0;
        }
        let (ix, iz) = (cx as usize, cz as usize);
        let (u, v) = (cx - ix as f64, cz - iz as f64);
        let g = |a: usize, b: usize| f64::from(self.g[b * SN + a]);
        (g(ix, iz) * (1.0 - u) + g(ix + 1, iz) * u) * (1.0 - v)
            + (g(ix, iz + 1) * (1.0 - u) + g(ix + 1, iz + 1) * u) * v
    }
}

/// A unit vector at an angle.
pub fn dirw(a: f64) -> [f64; 2] {
    [dmath::cos(a), dmath::sin(a)]
}

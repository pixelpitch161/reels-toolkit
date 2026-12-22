//! Loose bits of the CIMBASSO's scenery: chips of board, tiles and glass that fly, bounce once and lie, and puffs of dust.
//! They are collected for a frame ([`Bits`]) and drawn after the balls, hidden behind what stands in front of them.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::scene::to_world;

use super::flat::{INK, P2, scale};

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
pub(super) mod vfx;

/// Gravity, in ring units a second a second.
const G: f64 = 11.0;

pub(super) fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
}

pub(super) fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(super) fn ease_out(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x)
}

pub(super) fn lerp(a: f64, b: f64, x: f64) -> f64 {
    a + (b - a) * x
}

pub(super) fn lerp2(a: P2, b: P2, x: f64) -> P2 {
    [lerp(a[0], b[0], x), lerp(a[1], b[1], x)]
}

/// Whether the plank at `a` of a board `half` wide to each side has dropped through the floor, `since` seconds after the
/// first of its `n` planks went (they go in a mixed order).
pub(super) fn plank_gone(a: f64, half: f64, n: usize, since: f64) -> bool {
    if since < 0.0 {
        return false;
    }
    let i = (((a + half) / (2.0 * half) * n as f64).max(0.0) as usize).min(n - 1);
    since >= 0.035 * ((i * 4 + 2) % n) as f64 + 0.13
}

/// Seconds until the last of `n` planks has gone.
pub(super) fn planks_last(n: usize) -> f64 {
    0.2 + 0.035 * n as f64
}

enum Bit {
    /// A piece: its corners in the world, its colour, how solid, whether it is inked.
    Chip(Vec<V3>, V3, f64, bool),
    /// A puff: where, how big, how solid.
    Puff(V3, f64, f64),
}

/// The bits of one frame.
#[derive(Default)]
pub(super) struct Bits {
    all: Vec<Bit>,
}

/// Where something thrown from height `h` at `up` is after `age`: how high, and how long it has been lying (it bounces
/// once).
fn thrown(h: f64, up: f64, age: f64) -> (f64, f64, f64) {
    let t1 = (up + (up * up + 2.0 * G * h).sqrt()) / G;
    if age < t1 {
        return ((h + up * age - 0.5 * G * age * age).max(0.0), age, 0.0);
    }
    let hit = 0.32 * (G * t1 - up);
    let t2 = 2.0 * hit / G;
    let a = age - t1;
    if a < t2 {
        ((hit * a - 0.5 * G * a * a).max(0.0), t1 + 0.6 * a, 0.0)
    } else {
        (0.0, t1 + 0.6 * t2, a - t2)
    }
}

impl Bits {
    /// A flat piece `size` big, thrown from `at` (height `h`) at `vel` over the floor and `up`; gone a while after it
    /// lies still.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn chip(&mut self, at: P2, h: f64, vel: P2, up: f64, age: f64, size: f64, col: V3, seed: u64) {
        self.piece(at, h, vel, up, age, size, col, seed, 1.0, true);
    }

    /// A shard of glass: see-through, not inked.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn shard(&mut self, at: P2, h: f64, vel: P2, up: f64, age: f64, size: f64, col: V3, seed: u64) {
        self.piece(at, h, vel, up, age, size, col, seed, 0.86, false);
    }

    #[allow(clippy::too_many_arguments)]
    fn piece(
        &mut self,
        at: P2,
        h: f64,
        vel: P2,
        up: f64,
        age: f64,
        size: f64,
        col: V3,
        seed: u64,
        a: f64,
        inked: bool,
    ) {
        let (y, along, still) = thrown(h, up, age);
        if still > 0.3 {
            return;
        }
        let a = a * (1.0 - (still / 0.3)).clamp(0.0, 1.0);
        let p = [at[0] + vel[0] * along, at[1] + vel[1] * along];
        let spin = (3.0 + 8.0 * rnd(seed, 71)) * along * if rnd(seed, 72) < 0.5 { -1.0 } else { 1.0 };
        let th = dmath::TAU * rnd(seed, 73) + spin;
        // it tumbles: its two sides turn out of the floor and back
        let lying = still > 0.0 || y <= 0.0;
        let turn = if lying { 0.0 } else { spin * 1.3 + 0.7 };
        let c = to_world(p[0], p[1], y + 0.03);
        let (s1, c1) = (dmath::sin(th), dmath::cos(th));
        let (s2, c2) = (dmath::sin(turn), dmath::cos(turn));
        let x = [c1 * size * 0.5, 0.0, s1 * size * 0.5];
        let z = [-s1 * c2 * size * 0.5, s2 * size * 0.5, c1 * c2 * size * 0.5];
        // three or four corners, no two pieces alike
        let n = 3 + (rnd(seed, 74) * 2.0) as usize;
        let pts = (0..n)
            .map(|i| {
                let a = dmath::TAU * (i as f64 + 0.5 * rnd(seed, 80 + i as u64)) / n as f64;
                let r = 0.75 + 0.5 * rnd(seed, 90 + i as u64);
                let (u, v) = (dmath::cos(a) * r, dmath::sin(a) * r);
                std::array::from_fn(|k| c[k] + x[k] * u + z[k] * v)
            })
            .collect();
        let shade = 0.78 + 0.3 * dmath::cos(turn).abs();
        self.all.push(Bit::Chip(pts, scale(col, shade), a, inked));
    }

    /// A puff of dust `r` big at `at`, `h` up, thinning as `x` goes from 0 to 1.
    pub(super) fn puff(&mut self, at: P2, h: f64, r: f64, x: f64) {
        if r > 0.02 && x < 1.0 {
            self.all.push(Bit::Puff(to_world(at[0], at[1], h), r, 0.75 * (1.0 - x)));
        }
    }

    /// Draws them.
    pub(super) fn draw(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        const DUST: V3 = [236.0, 220.0, 196.0];
        for b in &self.all {
            match b {
                Bit::Puff(w, r, a) => {
                    let c = f.cam.to_cam(&[*w, *w])[0];
                    let s = f.cam.proj(&[c, c])[0];
                    let rp = r * f.cam.f / c[2].max(1.0);
                    let pts: Vec<vfx::P2> = (0..12)
                        .map(|i| {
                            let th = dmath::TAU * f64::from(i) / 12.0;
                            (s.0 + rp * dmath::cos(th), s.1 + rp * 0.8 * dmath::sin(th))
                        })
                        .collect();
                    vfx::poly(arr, depth, &pts, c[2] - 0.2, DUST, *a);
                    let up: Vec<vfx::P2> = pts
                        .iter()
                        .map(|q| (s.0 + (q.0 - s.0) * 0.6 - rp * 0.15, s.1 + (q.1 - s.1) * 0.6 - rp * 0.2))
                        .collect();
                    vfx::poly(arr, depth, &up, c[2] - 0.2, [255.0, 248.0, 232.0], *a);
                }
                Bit::Chip(pts, col, a, inked) => {
                    let c = f.cam.to_cam(pts);
                    let s = f.cam.proj(&c);
                    let z = c.iter().map(|q| q[2]).sum::<f64>() / c.len() as f64;
                    let m = s.iter().fold((0.0, 0.0), |m, q| {
                        (m.0 + q.0 / s.len() as f64, m.1 + q.1 / s.len() as f64)
                    });
                    if *inked {
                        // its ink: the same piece a pixel bigger
                        let big: Vec<vfx::P2> = s
                            .iter()
                            .map(|q| {
                                let d = (q.0 - m.0, q.1 - m.1);
                                let l = dmath::hypot(d.0, d.1).max(0.5);
                                (q.0 + d.0 / l * 1.3, q.1 + d.1 / l * 1.3)
                            })
                            .collect();
                        vfx::poly(arr, depth, &big, z - 0.1, INK, *a);
                    }
                    vfx::poly(arr, depth, &s, z - 0.15, *col, *a);
                }
            }
        }
    }
}

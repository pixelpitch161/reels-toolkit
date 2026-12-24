//! What a blow leaves in the air and on the floor: the spiky star, scraps of crepe paper, puffs, and the dashed ways on
//! the floor. Everything has its dark line, so it is seen on a white floor as on a black one.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;

use super::can::{Can, Paper, step};
use super::kit::{P2, W2, deep, dirv, lerp, pop, ppu, px, rnd, ss};
use super::props::spike;
use super::sprites::{EDGE, ink};

/// Seconds the star of a blow is there.
pub(super) const STAR: f64 = 0.26;

/// The star where a blow lands at `c`, `r` pixels big, `age` seconds ago: white with a yellow heart, a jolt bigger in its
/// first moment, and at its end only its points.
pub(super) fn impact(on: &mut dyn Paper, c: P2, r: f64, age: f64, seed: u64) {
    if !(0.0..STAR).contains(&age) {
        return;
    }
    let u = age / STAR;
    let big = r * (1.28 - 0.28 * ss(0.0, 0.2, u) + 0.16 * ss(0.55, 1.0, u));
    let th = -80.0 / 180.0 * PI + 0.5 * rnd(seed, 1) + 0.14 * (age * 30.0).floor();
    let mut s = Can::round(c, big + 3.0, big + 3.0);
    spike(&mut s, c, big, b'W', 8, 0.62, th);
    let heart = 0.76 * big * (1.0 - ss(0.5, 0.75, u));
    spike(&mut s, c, heart, b'y', 8, 0.62, th);
    if u > 0.5 {
        // it opens from its middle, until only its points are left
        let hole = big * 0.92 * ss(0.45, 1.0, u);
        s.fill(&s.ell(c, hole, hole), b'.');
    }
    s.outline();
    s.lay(on);
}

/// Wedges that fly out of `c`, from `r0` to `r1` pixels, `u` of their time (0 to 1).
pub(super) fn rays(on: &mut dyn Paper, c: P2, r0: f64, r1: f64, n: usize, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let mut s = Can::round(c, r1 * 1.3 + 3.0, r1 * 1.3 + 3.0);
    let go = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
    for i in 0..n {
        let sd = seed + 5 * i as u64;
        let a = (i as f64 + 0.7 * rnd(sd, 1)) / n as f64 * TAU;
        let far = lerp(r0, r1, go) * (0.8 + 0.45 * rnd(sd, 2));
        let near = lerp(r0 * 0.75, r1, go * go);
        if far < near + 3.0 {
            continue;
        }
        let w = 0.075 * (1.0 - 0.8 * u);
        let m = s.poly(&[step(c, a - w, near), step(c, a, far), step(c, a + w, near)]);
        s.fill(&m, if i % 3 == 0 { b'l' } else { b'c' });
    }
    s.outline();
    s.lay(on);
}

/// One dot of an oval with a dark line round it and a light side.
pub(super) fn blob(on: &mut dyn Paper, c: P2, rx: f64, ry: f64, col: u8, light: u8) {
    if rx < 0.7 || ry < 0.5 || !(c.0.is_finite() && c.1.is_finite()) {
        return;
    }
    let c = (c.0.floor() + 0.5, c.1.floor() + 0.5);
    let hits = |x: i64, y: i64, g: f64, dx: f64, dy: f64| {
        let (u, v) = (
            (x as f64 + 0.5 - c.0 - dx) / (rx + g),
            (y as f64 + 0.5 - c.1 - dy) / (ry + g),
        );
        u * u + v * v <= 1.0
    };
    for y in (c.1 - ry - 2.0) as i64..=(c.1 + ry + 2.0) as i64 {
        for x in (c.0 - rx - 2.0) as i64..=(c.0 + rx + 2.0) as i64 {
            if hits(x, y, 0.0, 0.0, 0.0) {
                let lit = hits(x, y, -0.32 * rx, -0.28 * rx, -0.3 * ry);
                on.put(x, y, ink(if lit { light } else { col }), 1.0);
            } else if hits(x, y, 1.1, 0.0, 0.0) {
                on.put(x, y, ink(b'K'), 1.0);
            }
        }
    }
}

/// Dust thrown out over the floor from `at`, `age` seconds ago: `n` puffs, `reach` units far, gone after `life`.
#[allow(clippy::too_many_arguments)]
pub(super) fn dust(on: &mut dyn Paper, cam: &Cam, at: W2, age: f64, life: f64, n: usize, reach: f64, seed: u64) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let u = age / life;
    let go = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
    let mut all: Vec<(P2, f64)> = (0..n)
        .map(|i| {
            let sd = seed + 7 * i as u64;
            let d = dirv((i as f64 + 0.7 * rnd(sd, 1)) / n as f64 * TAU);
            let far = (0.3 + 0.7 * go) * reach * (0.75 + 0.45 * rnd(sd, 2));
            let h = 0.1 + 0.35 * go * rnd(sd, 3);
            let c = px(cam, [at[0] + d[0] * far, at[1] + d[1] * far], h);
            (c, (3.4 + 3.4 * rnd(sd, 4)) * (1.0 - u * u) * pop((u / 0.14).min(1.0)))
        })
        .collect();
    all.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
    for (c, r) in all {
        blob(on, c, r * 1.15, r * 0.85, b'C', b'c');
    }
}

/// Where a scrap of paper is and how it lies: its place on the picture, how deep, which way up it is.
struct Scrap {
    c: P2,
    z: f64,
    flip: f64,
    /// How much of it is left.
    k: f64,
    col: u8,
}

/// A burst of paper: from `at` (ring frame, height), `n` scraps, as fast as `fast` makes them, most of them along `way`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paperburst {
    pub(super) t: f64,
    pub(super) at: W2,
    pub(super) h: f64,
    pub(super) way: W2,
    pub(super) n: usize,
    pub(super) fast: f64,
    pub(super) seed: u64,
}

/// Seconds a scrap lies on the floor before it is gone.
const LIES: f64 = 1.3;

impl Paperburst {
    /// Whether any of it is still to be seen.
    pub(super) fn on(&self, t: f64) -> bool {
        t >= self.t && t < self.t + 3.4
    }

    fn scraps(&self, cam: &Cam, t: f64) -> Vec<Scrap> {
        const G: f64 = 7.5;
        let age = t - self.t;
        let mut all = Vec::with_capacity(self.n);
        for i in 0..self.n {
            let sd = self.seed.wrapping_add(17 * i as u64);
            let a = rnd(sd, 1) * TAU;
            let v = self.fast * (0.35 + 0.95 * rnd(sd, 2));
            let up = 1.6 + 2.6 * rnd(sd, 3) * self.fast.sqrt();
            // paper: the air stops it, then it sails down
            let drag = 1.9 + rnd(sd, 4);
            let go = (1.0 - dmath::exp(-drag * age)) / drag;
            let d = dirv(a);
            let sink = 0.62 + 0.3 * rnd(sd, 5);
            let z = (self.h + up * go - 0.5 * G * (age * age / (1.0 + 2.2 * age)) * sink).max(0.0);
            let on_floor = z <= 0.0;
            // (how long it has lain there: the same fall, asked again)
            let lies = if on_floor {
                let mut lo = 0.0;
                let mut hi = age;
                for _ in 0..12 {
                    let m = 0.5 * (lo + hi);
                    let g = (1.0 - dmath::exp(-drag * m)) / drag;
                    if self.h + up * g - 0.5 * G * (m * m / (1.0 + 2.2 * m)) * sink > 0.0 {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                age - hi
            } else {
                0.0
            };
            let go = if on_floor {
                (1.0 - dmath::exp(-drag * (age - lies))) / drag
            } else {
                go
            };
            let sway = if on_floor {
                0.0
            } else {
                0.12 * dmath::sin(8.0 * age + 6.0 * rnd(sd, 6)) * age.min(1.0)
            };
            let q = [
                self.at[0] + (d[0] * v + 1.4 * self.way[0]) * go + sway,
                self.at[1] + (d[1] * v + 1.4 * self.way[1]) * go - sway,
            ];
            let k = 1.0 - ss(LIES * (0.4 + 0.6 * rnd(sd, 7)), LIES * (0.55 + 0.6 * rnd(sd, 7)), lies);
            if k <= 0.02 {
                continue;
            }
            all.push(Scrap {
                c: px(cam, q, z),
                z: deep(cam, q, z),
                flip: if on_floor {
                    1.0
                } else {
                    dmath::cos(13.0 * age + 6.0 * rnd(sd, 8))
                },
                k,
                col: b"pybog"[(i + sd as usize) % 5],
            });
        }
        all.sort_by(|a, b| b.z.total_cmp(&a.z));
        all
    }

    pub(super) fn draw(&self, on: &mut dyn Paper, cam: &Cam, t: f64) {
        if !self.on(t) {
            return;
        }
        for q in self.scraps(cam, t) {
            // a little Z of paper, three pixels wide, that shows its edge when it turns over
            let (x, y) = (q.c.0.floor() as i64, q.c.1.floor() as i64);
            let shape: &[(i64, i64)] = if q.k < 0.5 {
                &[(0, 0), (1, 0)]
            } else if q.flip.abs() < 0.35 {
                &[(0, 0), (1, 0), (2, 1)]
            } else if q.flip > 0.0 {
                &[(0, 0), (1, 0), (2, 0), (1, 1), (2, 1), (3, 1)]
            } else {
                &[(3, 0), (2, 0), (1, 0), (2, 1), (1, 1), (0, 1)]
            };
            for &(i, j) in shape {
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if !shape.contains(&(i + a, j + b)) {
                        on.put(x + i + a, y + j + b, ink(b'K'), 1.0);
                    }
                }
            }
            for &(i, j) in shape {
                on.put(x + i, y + j, ink(q.col), 1.0);
            }
        }
    }
}

/// A dark patch on the floor, `r` units big, `k` dark (0 to 1).
pub(super) fn shade(on: &mut dyn Paper, cam: &Cam, at: W2, r: f64, k: f64) {
    if r < 0.05 {
        return;
    }
    let (c, one) = (px(cam, at, 0.0), ppu(cam, at, 0.0));
    let (rx, ry) = (r * one, r * one * SQUINT);
    for y in (c.1 - ry) as i64..=(c.1 + ry) as i64 {
        for x in (c.0 - rx) as i64..=(c.0 + rx) as i64 {
            let (u, v) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            let d = u * u + v * v;
            if d <= 1.0 {
                on.put(x, y, ink(b'K'), k * if d < 0.6 { 1.0 } else { 0.72 });
            }
        }
    }
}

/// How high a circle on the floor is on the picture, against its width.
pub(super) const SQUINT: f64 = 0.8;

/// A dashed ring on the floor round `at`, `r` units big, turned by `th`: `n` dashes, each `k` of its share long, `w` pixels
/// wide. `k` 1 is a whole ring.
#[allow(clippy::too_many_arguments)]
pub(super) fn dashes(on: &mut dyn Paper, cam: &Cam, at: W2, r: f64, n: usize, k: f64, w: f64, th: f64, col: u8) {
    if r < 0.08 || w < 0.4 {
        return;
    }
    let mut pts: Vec<(i64, i64)> = Vec::new();
    let steps = ((r * 40.0 * TAU) as usize).clamp(24, 700);
    for i in 0..steps {
        let u = i as f64 / steps as f64;
        if (u * n as f64).fract() > k {
            continue;
        }
        let d = dirv(th + u * TAU);
        let c = px(cam, [at[0] + d[0] * r, at[1] + d[1] * r], 0.0);
        let h = w / 2.0;
        for y in (c.1 - h).round() as i64..(c.1 + h).round().max((c.1 - h).round() + 1.0) as i64 {
            for x in (c.0 - h).round() as i64..(c.0 + h).round().max((c.0 - h).round() + 1.0) as i64 {
                pts.push((x, y));
            }
        }
    }
    trace(on, &mut pts, col);
}

/// These pixels in one colour, with a dark line round them all.
pub(super) fn trace(on: &mut dyn Paper, pts: &mut Vec<(i64, i64)>, col: u8) {
    pts.sort_unstable();
    pts.dedup();
    let mut rim: Vec<(i64, i64)> = pts
        .iter()
        .flat_map(|&(x, y)| [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)])
        .collect();
    rim.sort_unstable();
    rim.dedup();
    for (x, y) in rim {
        if pts.binary_search(&(x, y)).is_err() {
            on.put(x, y, ink(b'K'), 1.0);
        }
    }
    let c = if col == b'W' { EDGE } else { ink(col) };
    for &(x, y) in pts.iter() {
        on.put(x, y, c, 1.0);
    }
}

/// Short lines behind something that flies along (`dx`, `dy`) on the picture (its way in the last moment): `n` of them,
/// from the rim of a ball of `r` pixels at `c`.
pub(super) fn streaks(on: &mut dyn Paper, c: P2, r: f64, v: P2, n: usize, seed: u64) {
    let l = dmath::hypot(v.0, v.1);
    if l < 60.0 {
        return;
    }
    let (ux, uy) = (v.0 / l, v.1 / l);
    let long = (l / 11.0).clamp(8.0, 34.0);
    let mut pts = Vec::new();
    for i in 0..n {
        let side = (i as f64 + 0.5) / n as f64 * 2.0 - 1.0;
        let from = r * (1.0 - side * side * 0.75).sqrt() + 9.0 + 5.0 * rnd(seed + i as u64, 1);
        let far = long * (0.5 + 0.7 * rnd(seed + i as u64, 2));
        for j in 0..far as i64 {
            let d = from + j as f64;
            let p = (c.0 - ux * d - uy * side * r, c.1 - uy * d + ux * side * r);
            pts.push((p.0.round() as i64, p.1.round() as i64));
        }
    }
    trace(on, &mut pts, b'c');
}

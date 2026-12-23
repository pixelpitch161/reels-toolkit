//! What burns and smokes on the birthday cake, in flat colours with hard edges: a candle's flame ([`Flame`]), the one
//! fire all of them become ([`Blaze`]), sparks, and smoke as a [`Veil`] of threads and puffs.
//!
//! Everything here is in the picture's own pixels and a function of the time.

use std::ops::RangeInclusive;

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::config::{BAYER, H, W};
use bf_picture::raster::Frame;

use super::beard::table;
use super::cel::{set, under};
use super::kit::{P2, mix};
use super::vfx::{fbm3, noise3, rnd};

/// Heat and its colour, hottest first.
const BANDS: [(f64, V3); 6] = [
    (0.86, [255.0, 253.0, 236.0]),
    (0.66, [255.0, 238.0, 146.0]),
    (0.45, [255.0, 198.0, 62.0]),
    (0.25, [252.0, 134.0, 28.0]),
    (0.07, [212.0, 60.0, 22.0]),
    (-0.08, [120.0, 24.0, 30.0]),
];
/// The blue at a flame's root, and a lick that has torn off it, young and old.
const ROOT: V3 = [74.0, 104.0, 236.0];
const LICK: [V3; 2] = [[255.0, 150.0, 40.0], [208.0, 60.0, 22.0]];
/// A candle's flame is this high and its half width this, in pixels.
const TALL: f64 = 17.0;
const WIDE: f64 = 4.3;
/// Points along a flame's spine.
const SPINE: usize = 15;
/// The fire is this wide on each side (pixels) along its way: 0 at the cake's middle, 1 at the ropes.
const BODY: [[f64; 2]; 8] = [
    [-0.38, 0.1],
    [-0.33, 7.0],
    [-0.24, 20.0],
    [-0.12, 23.0],
    [0.0, 16.0],
    [0.12, 15.0],
    [0.45, 20.0],
    [1.05, 31.0],
];
/// A spark as it cools.
const SPARK: [V3; 4] = [
    [255.0, 244.0, 190.0],
    [255.0, 170.0, 60.0],
    [226.0, 80.0, 26.0],
    [110.0, 30.0, 24.0],
];

/// The dither of a pixel, -.5 to .5.
pub(super) fn bayer(x: i64, y: i64) -> f64 {
    BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] - 0.5
}

/// Heat's colour; none where nothing burns.
fn burning(heat: f64) -> Option<V3> {
    BANDS.iter().find(|b| heat > b.0).map(|b| b.1)
}

/// Sets a pixel to the colour of its heat.
pub(super) fn burn(fr: &mut Frame, x: i64, y: i64, heat: f64, z: f64) {
    if let Some(c) = burning(heat + 0.05 * bayer(x, y)) {
        set(fr, x, y, c, z);
    }
}

/// Columns and rows of the pixels within `far` of the box round `pts`.
fn room(pts: &[P2], far: P2) -> [RangeInclusive<i64>; 2] {
    let b = pts.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| {
        [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
    });
    let (x0, x1) = (
        (b[0] - far.0).max(0.0) as i64,
        (b[2] + far.0).min(W as f64 - 1.0) as i64,
    );
    let (y0, y1) = (
        (b[1] - far.1).max(0.0) as i64,
        (b[3] + far.1).min(H as f64 - 1.0) as i64,
    );
    [x0..=x1, y0..=y1]
}

/// Every pixel within `far` of the box round `pts`.
fn cells(pts: &[P2], far: P2) -> impl Iterator<Item = (i64, i64)> + use<> {
    let [xs, ys] = room(pts, far);
    ys.flat_map(move |y| xs.clone().map(move |x| (x, y)))
}

/// A flame's spine, how wide it is there on each side, and how hot.
type Line<'a> = (&'a [P2; SPINE], &'a [f64; SPINE], &'a [f64; SPINE]);

/// The flame of a candle.
#[derive(Clone, Copy, Debug)]
pub(super) struct Flame {
    /// Its wick.
    pub at: P2,
    /// 1 is a quiet candle's; how many pixels its tip leans over.
    pub size: f64,
    pub lean: P2,
    /// Which one it is: no two flicker alike.
    pub seed: f64,
}

impl Flame {
    /// Its spine: it leaves the wick upward and only then goes over with the wind.
    fn spine(&self, t: f64) -> [P2; SPINE] {
        let (h, (lx, ly)) = (TALL * self.size, self.lean);
        let up = (h * h - lx * lx - ly * ly).max(0.09 * h * h).sqrt();
        let (x, y) = self.at;
        let (mid, tip) = ((x + 0.12 * lx, y - 0.62 * up - 2.0), (x + lx, y - up + ly));
        std::array::from_fn(|i| {
            let u = i as f64 / (SPINE - 1) as f64;
            let sway = 1.7 * self.size * dmath::sin(9.0 * t + 2.1 * self.seed - 3.2 * u) * u;
            let [a, b, c] = [(1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u), u * u];
            (a * x + b * mid.0 + c * tip.0 + sway, a * y + b * mid.1 + c * tip.1)
        })
    }

    pub fn draw(&self, t: f64, fr: &mut Frame, z: f64) {
        if self.size <= 0.06 {
            return;
        }
        let s = self.spine(t);
        let h = TALL * self.size;
        let wide = WIDE * dmath::pow(self.size, 0.7);
        // a big one narrows at its wick
        let neck = if self.size < 1.6 { [0.50, 0.88] } else { [0.26, 0.62] };
        let shape = [
            [0.0, neck[0]],
            [0.12, neck[1]],
            [0.30, 1.0],
            [0.55, 0.72],
            [0.8, 0.34],
            [1.0, 0.05],
        ];
        let half: [f64; SPINE] = std::array::from_fn(|i| wide * table(&shape, i as f64 / (SPINE - 1) as f64) + 0.75);
        let falls: [f64; SPINE] = std::array::from_fn(|i| 1.0 - 0.34 * dmath::pow(i as f64 / (SPINE - 1) as f64, 1.2));
        let [xs, ys] = room(&s, (wide + 3.0, 4.0));
        for y in ys {
            self.row(t, y, xs.clone(), (&s, &half, &falls), fr, z);
        }
        // three times a second a lick tears off it and rises
        let u = (3.1 * t + 0.37 * self.seed).rem_euclid(1.0);
        if self.size > 0.7 && u < 0.45 {
            let tip = s[SPINE - 1];
            let c = (tip.0 + 2.0 * dmath::sin(self.seed + 7.0 * t), tip.1 - 2.0 - 13.0 * u);
            let r = (1.9 * (1.0 - u), 2.9 * (1.0 - u));
            for (x, y) in cells(&[c], (4.0, 4.0)) {
                let d = ((x as f64 + 0.5 - c.0) / r.0, (y as f64 + 0.5 - c.1) / r.1);
                if d.0 * d.0 + d.1 * d.1 < 1.0 {
                    set(fr, x, y, LICK[usize::from(u >= 0.25)], z);
                }
            }
        }
    }

    /// One row of it: `line` is its spine, its half width there, and how hot it is there.
    fn row(&self, t: f64, y: i64, xs: RangeInclusive<i64>, line: Line<'_>, fr: &mut Frame, z: f64) {
        // (the coldest that noise can still make burn)
        const COOL: f64 = -0.28;
        let (s, half, falls) = line;
        let (py, h) = (y as f64 + 0.5, TALL * self.size);
        // the points of the spine that reach this row, and what they reach of it
        let (mut near, mut n) = ([(0.0, 0.0, 0.0, 0.0); SPINE], 0);
        let (mut from, mut to) = (f64::MAX, f64::MIN);
        for i in 0..SPINE {
            let (reach, dy) = ((falls[i] - COOL) * half[i], py - s[i].1);
            if dy.abs() < reach {
                let dx = (reach * reach - dy * dy).sqrt();
                (from, to) = (from.min(s[i].0 - dx), to.max(s[i].0 + dx));
                near[n] = (s[i].0, dy * dy, half[i], falls[i]);
                n += 1;
            }
        }
        if n == 0 {
            return;
        }
        for x in (*xs.start()).max(from as i64 - 1)..=(*xs.end()).min(to as i64 + 1) {
            let px = x as f64 + 0.5;
            let heat = near[..n].iter().fold(f64::MIN, |heat, &(sx, dy2, half, falls)| {
                heat.max(falls - ((px - sx) * (px - sx) + dy2).sqrt() / half)
            });
            if heat < COOL {
                continue;
            }
            let n = noise3(px * 0.30 + 5.0 * self.seed, py * 0.30 + 11.0 * t, 3.0 * t + self.seed) - 0.5;
            let heat = 1.32 * (heat + 0.42 * n * ((self.at.1 - py) / h).clamp(0.1, 1.0));
            let root = ((px - self.at.0) / 2.6, (py - self.at.1 + 0.5) / 1.7);
            if root.0 * root.0 + root.1 * root.1 < 1.0 && (-0.07..0.62).contains(&heat) {
                set(fr, x, y, ROOT, z);
            } else if let Some(c) = burning(heat) {
                set(fr, x, y, c, z);
            }
        }
    }
}

/// The one fire: a body over the cake, a neck at the cake's middle and a torrent to the ropes, one field of heat.
#[derive(Clone, Debug)]
pub(super) struct Blaze {
    /// Over the cake's middle, and where it meets the ropes.
    from: P2,
    to: P2,
    /// How far its front is, 0 to 1, and how far it is torn apart.
    front: f64,
    dead: f64,
    t: f64,
    /// Along it, from [`BACK`] on in [`ALONG`] steps to the unit: how far it is bent aside, and its half width.
    line: Vec<[f64; 2]>,
}

/// Where it begins and ends along its way.
const BACK: f64 = -0.38;
const AHEAD: f64 = 1.35;
const ALONG: f64 = 120.0;

impl Blaze {
    /// The fire at time `t`, from over the cake's middle to the ropes. Its body fills as `grow` goes from 0 to .45, its
    /// front runs to the ropes until 1.45; as `dead` goes from 0 to 1 it is torn apart, from the cake on.
    pub fn new(from: P2, to: P2, [grow, dead]: [f64; 2], t: f64) -> Blaze {
        let body = (grow / 0.45).clamp(0.0, 1.0);
        let line = (0..((AHEAD - BACK) * ALONG) as usize + 2).map(|i| {
            let al = BACK + i as f64 / ALONG;
            let bent = (fbm3(al * 4.0 - 9.0 * t, 0.5, 3.0 * t) - 0.5) * 26.0 * al.clamp(0.0, 1.2);
            let swell = if al < 0.0 {
                body
            } else {
                1.0 + 0.10 * dmath::sin(26.0 * al - 60.0 * t)
            };
            [
                bent + 1.2 * al * dmath::sin(23.0 * t),
                (table(&BODY, al) * swell).max(0.1),
            ]
        });
        Blaze {
            from,
            to,
            front: (grow - 0.40).clamp(0.0, 1.0),
            dead,
            t,
            line: line.collect(),
        }
    }

    /// Whether it has left the cake.
    pub fn runs(&self) -> bool {
        self.front > 0.05
    }

    /// Where it is a share `u` of its way to the ropes.
    fn at(&self, u: f64) -> P2 {
        let along = |a: f64, b: f64| a + (b - a) * u;
        (along(self.from.0, self.to.0), along(self.from.1, self.to.1))
    }

    /// The pixels it may be on.
    pub fn cells(&self) -> impl Iterator<Item = (i64, i64)> + use<> {
        cells(&[self.at(-0.36), self.at(self.front)], (34.0, 62.0))
    }

    /// How hot the pixel at `x`, `y` is.
    pub fn heat(&self, x: f64, y: f64) -> f64 {
        const COLD: f64 = -1.0;
        let t = self.t;
        let way = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let long = (way.0 * way.0 + way.1 * way.1).sqrt().max(1.0);
        let e = (way.0 / long, way.1 / long);
        let d = (x - self.from.0, y - self.from.1);
        let al = (d.0 * e.0 + d.1 * e.1) / long;
        // across it, down the screen on both sides of the ring
        let across = (d.1 * e.0 - d.0 * e.1) * if e.0 < 0.0 { -1.0 } else { 1.0 };
        let edge = if self.front > 0.0 { 1.08 * self.front } else { -0.02 };
        if !(BACK..AHEAD).contains(&al) || across.abs() > 66.0 || al > edge + 0.45 {
            return COLD;
        }
        let [bent, wide] = self.line[((al - BACK) * ALONG) as usize];
        let v = across + bent;
        let on = al.clamp(0.0, 1.2);
        // (what the noise cannot make burn is not looked at closer)
        let mut heat = 1.10
            - dmath::pow((v / wide).abs(), 1.55)
            - 0.22 * al.clamp(0.0, 1.0)
            - ((al - edge + 0.10) * 6.0).clamp(0.0, 9.0);
        let core = (-al / 0.12).clamp(0.0, 1.0);
        if heat + 0.5 * (0.75 + 0.75 * on) + 0.15 + 0.65 * core > -0.11 {
            let n1 = fbm3(al * 5.5 - 17.0 * t, v * 0.16, 5.0 * t) - 0.5;
            let n2 = noise3(al * 13.0 - 34.0 * t, v * 0.33 + 40.0, 7.0 * t) - 0.5;
            heat += n1 * (0.75 + 0.75 * on) + 0.30 * n2;
            if core > 0.0 {
                heat += core * (1.5 * fbm3(al * 9.0 - 12.0 * t, v * 0.09 + 2.0 * t, 4.0 * t + 11.0) - 0.85);
            }
            if self.dead > 0.0 && heat > -0.1 {
                let torn = fbm3(al * 6.0 - 6.0 * t, v * 0.12, 3.0 * t + 9.0) - 0.3;
                heat -= self.dead * (1.1 + 1.5 * torn + 1.6 * (0.6 - al).clamp(0.0, 1.1));
            }
        }
        // heat rises: ragged tongues stand up off its upper edge
        let up = -v / wide;
        let h = 0.62
            - 0.62 * (up - 0.55)
            - 0.25 * (al - 0.55).abs()
            - ((al - edge + 0.14) * 7.0).clamp(0.0, 9.0)
            - 1.6 * self.dead;
        if up > 0.4 && al > -0.30 && heat < 0.50 && h + 1.25 > heat.max(-0.105) {
            let n = fbm3(al * 7.5 - 11.0 * t, y * 0.05 + 5.5 * t, 3.0 * t + 20.0) - 0.5;
            heat = heat.max((h + 2.5 * n).min(0.50));
        }
        // where it meets the ropes it rolls back over itself
        if self.front > 0.86 {
            let q = ((al - 1.0) * long, across + 3.0);
            let r = dmath::hypot(0.9 * q.0, q.1);
            let wave = 30.0 * ((self.front - 0.86) / 0.14).clamp(0.01, 1.0);
            let h = 0.95 - dmath::pow(r / wave, 1.7) - 1.7 * self.dead;
            if heat < 0.80 && h + 0.95 > heat.max(-0.105) {
                let c = (q.0 / r.max(0.1), q.1 / r.max(0.1));
                let n = fbm3(2.4 * c.0 + 5.0, 2.4 * c.1 + 5.0, 7.0 * t - 0.05 * r);
                heat = heat.max((h + 1.9 * (n - 0.5)).min(0.80));
            }
        }
        heat
    }
}

/// A burst of sparks `tau` seconds after it began: `n` of them, each living about `life` seconds, falling at `fall`
/// pixels a second a second. `start` says where each begins and how fast it goes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sparks {
    pub seed: u64,
    pub n: u64,
    pub life: f64,
    pub fall: f64,
}

impl Sparks {
    pub fn draw(&self, tau: f64, start: impl Fn([f64; 3]) -> (P2, P2), fr: &mut Frame, z: f64) {
        for i in 0..self.n {
            let g = |j: u64| rnd(self.seed, i * 8 + j);
            let (s, life) = (tau - 0.25 * g(0), self.life * (0.5 + 0.8 * g(1)));
            let u = s / life;
            if !(0.0..1.0).contains(&u) || s <= 0.0 {
                continue;
            }
            let (o, v) = start([g(2), g(3), g(4)]);
            let went = (1.0 - dmath::exp(-2.2 * s)) / 2.2;
            let x = o.0 + v.0 * went + 1.2 * dmath::sin(20.0 * s + i as f64);
            let y = o.1 + v.1 * went + 0.5 * self.fall * s * s;
            let c = SPARK[[0.25, 0.6, 0.82].iter().filter(|&&b| u >= b).count()];
            let (x, y) = (x.floor() as i64, y.floor() as i64);
            if u < 0.5 {
                // its trail
                let back = (x as f64 - 0.03 * v.0, y as f64 - 0.03 * (v.1 + self.fall * s));
                set(fr, back.0 as i64, back.1 as i64, SPARK[2], z);
            }
            set(fr, x, y, c, z);
            if u < 0.4 && i % 3 == 0 {
                for d in [(1, 0), (0, 1), (1, 1)] {
                    set(fr, x + d.0, y + d.1, c, z);
                }
            }
        }
    }
}

/// Smoke: how thick it is on every pixel, in one colour.
pub(super) struct Veil {
    thick: Vec<f32>,
    rows: [usize; 2],
}

impl Veil {
    pub fn new() -> Veil {
        Veil {
            thick: vec![0.0; W * H],
            rows: [H, 0],
        }
    }

    fn thicken(&mut self, x: i64, y: i64, k: f64) {
        let y = y as usize;
        self.rows = [self.rows[0].min(y), self.rows[1].max(y + 1)];
        let v = &mut self.thick[y * W + x as usize];
        *v = v.max(k as f32);
    }

    /// A thread through `pts`, each point with its width and how thick the smoke is there.
    pub fn thread(&mut self, pts: &[(P2, f64, f64)]) {
        for q in pts.windows(2) {
            let ((a, wa, ka), (b, wb, kb)) = (q[0], q[1]);
            let (d, r) = ((b.0 - a.0, b.1 - a.1), 0.5 * wa.max(wb));
            let l2 = (d.0 * d.0 + d.1 * d.1).max(1e-6);
            for (x, y) in cells(&[a, b], (r + 1.0, r + 1.0)) {
                let e = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
                let u = ((e.0 * d.0 + e.1 * d.1) / l2).clamp(0.0, 1.0);
                let o = (e.0 - u * d.0, e.1 - u * d.1);
                if o.0 * o.0 + o.1 * o.1 < 0.25 * (wa + (wb - wa) * u) * (wa + (wb - wa) * u) + 0.2 {
                    self.thicken(x, y, ka + (kb - ka) * u);
                }
            }
        }
    }

    /// Lays it over the picture in `col`, in four steps of thickness.
    pub fn lay(&self, col: V3, fr: &mut Frame, z: f64) {
        for y in self.rows[0]..self.rows[1] {
            for x in 0..W {
                let k = f64::from(self.thick[y * W + x]);
                if k <= 0.0 {
                    continue;
                }
                let (x, y) = (x as i64, y as i64);
                let k = ((4.0 * k + 0.5 + 0.9 * bayer(x, y)).floor() / 4.0).min(1.0);
                if k > 0.0 {
                    let c = mix(under(fr, x, y), col, k);
                    set(fr, x, y, c, z);
                }
            }
        }
    }
}

/// Lumps of smoke `(middle, radius)` as one mass in three tones, dark to light, lit from the upper left; `glow` warms
/// it from below.
pub(super) fn puffs(lumps: &[(P2, f64)], tones: [V3; 3], glow: f64, fr: &mut Frame, z: f64) {
    let Some(big) = lumps.iter().map(|l| l.1).reduce(f64::max) else {
        return;
    };
    let mids: Vec<P2> = lumps.iter().map(|l| l.0).collect();
    for (x, y) in cells(&mids, (big, big)) {
        let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
        let mut best = (f64::MIN, 0.0);
        for &(c, r) in lumps {
            let d = (px - c.0, py - c.1);
            let v = 1.0 - (d.0 * d.0 + d.1 * d.1).sqrt() / r;
            if v > best.0 {
                best = (v, -(0.45 * d.0 + 0.8 * d.1));
            }
        }
        if best.0 < -0.2 {
            continue;
        }
        let h = best.0 + 0.35 * (noise3(px * 0.22, py * 0.22, 3.0) - 0.5);
        // its edge is thin
        if h < 0.0 || (h < 0.12 && bayer(x, y) < 0.0) {
            continue;
        }
        let lit = best.1 / 9.0 + 0.25;
        let tone = tones[usize::from(lit > -0.1) + usize::from(lit > 0.45)];
        let warm = (-lit).clamp(0.0, 1.0) * glow;
        set(fr, x, y, mix(tone, [226.0, 110.0, 40.0], 0.6 * warm), z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many pixels of a fire burn to the left and right of `x`.
    fn sides(b: &Blaze, x: f64) -> [usize; 2] {
        let hot: Vec<bool> = b
            .cells()
            .filter(|&(x, y)| burning(b.heat(x as f64, y as f64)).is_some())
            .map(|p| p.0 as f64 > x)
            .collect();
        let right = hot.iter().filter(|&&r| r).count();
        [hot.len() - right, right]
    }

    #[test]
    fn the_fire_runs_its_own_way_and_dies() {
        for w in [1.0, -1.0] {
            let blaze = |grow, dead, t| {
                let to = (180.0 + 100.0 * w, 284.0);
                sides(&Blaze::new((180.0, 280.0), to, [grow, dead], t), 180.0 + 20.0 * w)
            };
            let ahead = usize::from(w > 0.0);
            for t in [10.0, 10.3, 11.7] {
                // first it is only over the cake
                let s = blaze(0.40, 0.0, t);
                assert!(s[1 - ahead] > 300 && s[ahead] < 60, "{s:?}");
                let s = blaze(1.45, 0.0, t);
                assert!(s[ahead] > 2500, "{s:?}");
                assert!(blaze(1.45, 1.0, t).iter().sum::<usize>() < 400);
            }
        }
    }

    #[test]
    fn a_flame_stands_on_its_wick() {
        let f = Flame {
            at: (100.0, 200.0),
            size: 1.0,
            lean: (0.0, 0.0),
            seed: 1.0,
        };
        let s = f.spine(3.0);
        assert!((s[0].0 - 100.0).abs() < 1e-9 && (s[SPINE - 1].1 - 183.0).abs() < 1e-9);
    }
}

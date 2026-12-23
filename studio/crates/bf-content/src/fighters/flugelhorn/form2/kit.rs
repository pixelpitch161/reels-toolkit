//! The moth's drawing kit: its colours, smooth outlines, and a sheet ([`Sheet`]) on which one thing is drawn from flat shapes
//! with a hard light edge at the top left and a hard dark one at the bottom right, and which is then laid on the picture with one
//! skin of ink round all of it (and a pale line round that on a black floor).
//!
//! The plain shapes come from the Vibraphone's kit (`vibraphone/draw.rs`).

use bf_core::dmath::{self, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;

pub(super) use super::draw::{
    P2, W2, along, deep, dist, edge, fill, lerp, lerp_p, line, mix, ppu, put, px, rnd, round, ss,
};

pub(super) type Pix = Img<f32>;

pub(super) const INK: V3 = [22.0, 16.0, 34.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 255.0];
/// The pale line round everything on a black floor.
pub(super) const PALE: V3 = [104.0, 98.0, 140.0];

/// Body, light, dark of what things are made of.
pub(super) type Tone = [V3; 3];
/// The moth: its wings, their wine-red edge, its fur, its feelers, its eyespots.
pub(super) const SAGE: Tone = [[168.0, 200.0, 146.0], [212.0, 236.0, 180.0], [112.0, 144.0, 104.0]];
pub(super) const WINE: V3 = [132.0, 40.0, 80.0];
pub(super) const FUR: Tone = [[250.0, 242.0, 214.0], [255.0, 255.0, 255.0], [214.0, 192.0, 150.0]];
pub(super) const COMB: [V3; 2] = [[150.0, 96.0, 60.0], [196.0, 140.0, 84.0]];
pub(super) const SPOT: V3 = [252.0, 206.0, 84.0];
/// The lampshade, off and on, and its fringe.
pub(super) const SHADE: Tone = [[168.0, 44.0, 84.0], [226.0, 96.0, 120.0], [104.0, 24.0, 60.0]];
pub(super) const SHADE_LIT: Tone = [[240.0, 104.0, 84.0], [255.0, 206.0, 130.0], [196.0, 52.0, 76.0]];
pub(super) const GOLD: [V3; 2] = [[196.0, 140.0, 40.0], [252.0, 206.0, 84.0]];
/// The glass of a lamp: off, amber, yellow, white, burst.
pub(super) const GLOW: [V3; 5] = [
    [232.0, 230.0, 242.0],
    [255.0, 186.0, 92.0],
    [255.0, 224.0, 84.0],
    [255.0, 252.0, 226.0],
    [56.0, 50.0, 66.0],
];
/// The Christmas jumper, and its white wool.
pub(super) const WOOL: Tone = [[226.0, 48.0, 60.0], [255.0, 120.0, 110.0], [150.0, 20.0, 44.0]];
pub(super) const CREAM: V3 = [250.0, 246.0, 240.0];
/// Silk; the zapper's violet light and its cage.
pub(super) const SILK: Tone = [[236.0, 232.0, 214.0], [255.0, 255.0, 250.0], [176.0, 168.0, 160.0]];
pub(super) const ZAP: [V3; 2] = [[150.0, 104.0, 255.0], [228.0, 210.0, 255.0]];
pub(super) const CAGE: Tone = [[66.0, 62.0, 86.0], [120.0, 116.0, 150.0], [40.0, 36.0, 58.0]];
/// Night, and what the moon is made of.
pub(super) const NIGHT: V3 = [34.0, 22.0, 58.0];
pub(super) const MOON: Tone = [[255.0, 238.0, 176.0], [255.0, 252.0, 226.0], [232.0, 196.0, 110.0]];
/// Dust from a wing.
pub(super) const DUST: V3 = [214.0, 226.0, 170.0];

/// A smooth line through `pts` (closed: and back to the first), `n` points a stretch.
pub(super) fn spline(pts: &[P2], closed: bool, n: usize) -> Vec<P2> {
    let m = pts.len() as i64;
    let at = |i: i64| {
        if closed {
            pts[i.rem_euclid(m) as usize]
        } else {
            pts[i.clamp(0, m - 1) as usize]
        }
    };
    let mut out = Vec::new();
    for i in 0..if closed { m } else { m - 1 } {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for j in 0..n {
            let u = j as f64 / n as f64;
            let f = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (c - a) * u
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u
                    + (3.0 * b - a - 3.0 * c + d) * u * u * u)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    if !closed {
        out.push(pts[pts.len() - 1]);
    }
    out
}

/// `p` turned by `th` round the origin.
pub(super) fn turned(p: P2, th: f64) -> P2 {
    let (c, s) = (dmath::cos(th), dmath::sin(th));
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

/// The points of an oval, turned by `th`.
pub(super) fn ring(c: P2, rx: f64, ry: f64, th: f64) -> Vec<P2> {
    (0..20)
        .map(|i| {
            let a = TAU * f64::from(i) / 20.0;
            let q = turned((rx * dmath::cos(a), ry * dmath::sin(a)), th);
            (c.0 + q.0, c.1 + q.1)
        })
        .collect()
}

/// A sheet to draw one thing on: the pixels of the picture round it, empty at first.
pub(super) struct Sheet {
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    px: Vec<Option<V3>>,
}

impl Sheet {
    /// A sheet round `c`, `r` pixels to every side.
    pub(super) fn new(c: P2, r: f64) -> Sheet {
        let c = if c.0.is_finite() && c.1.is_finite() {
            c
        } else {
            (-999.0, -999.0)
        };
        let n = (2.0 * r).ceil() as i64;
        Sheet {
            x0: (c.0 - r).floor() as i64,
            y0: (c.1 - r).floor() as i64,
            w: n,
            h: n,
            px: vec![None; (n * n) as usize],
        }
    }

    fn i(&self, x: i64, y: i64) -> Option<usize> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    pub(super) fn put(&mut self, x: i64, y: i64, col: V3) {
        if let Some(i) = self.i(x, y) {
            self.px[i] = Some(col);
        }
    }

    pub(super) fn get(&self, x: i64, y: i64) -> Option<V3> {
        self.i(x, y).and_then(|i| self.px[i])
    }

    /// Every pixel inside a polygon, on the sheet.
    fn inside(&self, pts: &[P2], mut each: impl FnMut(i64, i64)) {
        if pts.len() < 3 || pts.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
            return;
        }
        let ya = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor() as i64;
        let yb = pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i64;
        let mut xs: Vec<f64> = Vec::new();
        for y in ya.max(self.y0)..=yb.min(self.y0 + self.h - 1) {
            let yc = y as f64 + 0.5;
            xs.clear();
            for j in 0..pts.len() {
                let (p, q) = (pts[j], pts[(j + 1) % pts.len()]);
                if (p.1 <= yc) != (q.1 <= yc) {
                    xs.push(p.0 + (q.0 - p.0) * (yc - p.1) / (q.1 - p.1));
                }
            }
            xs.sort_by(f64::total_cmp);
            for w in xs.as_chunks::<2>().0 {
                let xa = ((w[0] - 0.5).ceil() as i64).max(self.x0);
                let xb = ((w[1] - 0.5).floor() as i64).min(self.x0 + self.w - 1);
                for x in xa..=xb {
                    each(x, y);
                }
            }
        }
    }

    pub(super) fn poly(&mut self, pts: &[P2], col: V3) {
        let mut all = Vec::new();
        self.inside(pts, |x, y| all.push((x, y)));
        for (x, y) in all {
            self.put(x, y, col);
        }
    }

    /// A polygon with its light and its dark edge, `k` pixels wide.
    pub(super) fn solid(&mut self, pts: &[P2], tone: Tone, k: i64) {
        let n = (self.w * self.h) as usize;
        let mut mask = vec![false; n];
        let mut all = Vec::new();
        self.inside(pts, |x, y| all.push((x, y)));
        for &(x, y) in &all {
            if let Some(i) = self.i(x, y) {
                mask[i] = true;
            }
        }
        let on = |x: i64, y: i64| self.i(x, y).is_some_and(|i| mask[i]);
        let cols: Vec<V3> = all
            .iter()
            .map(|&(x, y)| {
                if !on(x - k, y - k) {
                    tone[1]
                } else if !on(x + k, y + k) {
                    tone[2]
                } else {
                    tone[0]
                }
            })
            .collect();
        for (&(x, y), c) in all.iter().zip(cols) {
            self.put(x, y, c);
        }
    }

    /// An oval with its light and its dark edge.
    pub(super) fn ball(&mut self, c: P2, rx: f64, ry: f64, tone: Tone, k: i64) {
        self.solid(&ring(c, rx, ry, 0.0), tone, k);
    }

    pub(super) fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        self.poly(&ring(c, rx, ry, 0.0), col);
    }

    pub(super) fn line(&mut self, p: P2, q: P2, w: f64, col: V3) {
        let mut all = Vec::new();
        along(p, q, w, |x, y, _, _| all.push((x, y)));
        for (x, y) in all {
            self.put(x, y, col);
        }
    }

    pub(super) fn path(&mut self, pts: &[P2], w: f64, col: V3) {
        for s in pts.windows(2) {
            self.line(s[0], s[1], w, col);
        }
    }

    pub(super) fn rect(&mut self, x: f64, y: f64, w: i64, h: i64, col: V3) {
        let (x, y) = (x.round() as i64, y.round() as i64);
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, col);
            }
        }
    }

    /// Cuts a hole.
    pub(super) fn cut(&mut self, c: P2, rx: f64, ry: f64) {
        let mut all = Vec::new();
        self.inside(&ring(c, rx, ry, 0.0), |x, y| all.push((x, y)));
        for (x, y) in all {
            if let Some(i) = self.i(x, y) {
                self.px[i] = None;
            }
        }
    }

    /// Lays it on the picture: ink round it, and on a black floor (`pale`) a pale line round that.
    pub(super) fn stamp(&self, arr: &mut Pix, pale: bool) {
        let on = |x: i64, y: i64| self.get(x, y).is_some();
        for y in self.y0 - 2..self.y0 + self.h + 2 {
            for x in self.x0 - 2..self.x0 + self.w + 2 {
                if let Some(c) = self.get(x, y) {
                    put(arr, x, y, c, 1.0);
                } else if on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1) {
                    put(arr, x, y, INK, 1.0);
                } else if pale
                    && [(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, -1), (-1, 1), (1, 1)]
                        .iter()
                        .any(|&(dx, dy)| on(x + dx, y + dy))
                {
                    put(arr, x, y, PALE, 1.0);
                }
            }
        }
    }

    /// It as a picture of its own with its ink, `half` pixels to every side of the middle `c` it was made round (for the VS card).
    pub(super) fn picture(&self, c: P2, half: usize) -> Img<u8> {
        let n = 2 * half + 1;
        let mut img = Img::<u8>::new(n, n, 4);
        let on = |x: i64, y: i64| self.get(x, y).is_some();
        let (x0, y0) = (c.0.round() as i64 - half as i64, c.1.round() as i64 - half as i64);
        for v in 0..n {
            for u in 0..n {
                let (x, y) = (x0 + u as i64, y0 + v as i64);
                let col = self.get(x, y).or_else(|| {
                    let near = (-1..=1).any(|dx| (-1..=1).any(|dy| on(x + dx, y + dy)))
                        || on(x - 2, y)
                        || on(x + 2, y)
                        || on(x, y - 2)
                        || on(x, y + 2);
                    near.then_some(INK)
                });
                if let Some(c) = col {
                    img.px_mut(u, v)
                        .copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, 255]);
                }
            }
        }
        img
    }

    /// Lays it on the picture without its ink, `a` strong.
    pub(super) fn lay(&self, arr: &mut Pix, a: f64) {
        for y in self.y0..self.y0 + self.h {
            for x in self.x0..self.x0 + self.w {
                if let Some(c) = self.get(x, y) {
                    put(arr, x, y, c, a);
                }
            }
        }
    }

    /// Lays it on the picture in the picture's own colours: only its lights and darks are its own ([`SAGE`]'s body changes
    /// nothing). What is not of the wing's colours (an eyespot, an eye) is drawn as it is.
    pub(super) fn hide(&self, arr: &mut Pix, a: f64) {
        for y in self.y0 - 1..self.y0 + self.h + 1 {
            for x in self.x0 - 1..self.x0 + self.w + 1 {
                if x < 0 || y < 0 || x >= arr.w as i64 || y >= arr.h as i64 {
                    continue;
                }
                let i = (y as usize * arr.w + x as usize) * 3;
                let was: V3 = std::array::from_fn(|c| f64::from(arr.data[i + c]));
                let Some(c) = self.get(x, y) else {
                    let near = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                        .iter()
                        .any(|&(dx, dy)| self.get(x + dx, y + dy).is_some());
                    if near {
                        put(arr, x, y, mix(was, INK, 0.45), a);
                    }
                    continue;
                };
                let own = c == SPOT || c == INK || c == WHITE || c == WINE;
                let col = if own && c != WINE {
                    c
                } else {
                    let k = (c[0] + c[1] + c[2]) / (SAGE[0][0] + SAGE[0][1] + SAGE[0][2]);
                    std::array::from_fn(|ch| (was[ch] * k.clamp(0.72, 1.16) + 3.0).min(255.0))
                };
                put(arr, x, y, col, a);
            }
        }
    }
}

/// A burst: a star of `n` points in ink, white and `col`, `r` pixels.
pub(super) fn burst(arr: &mut Pix, c: P2, r: f64, n: usize, th: f64, col: V3) {
    let shape = |k: f64| -> Vec<P2> {
        (0..2 * n)
            .map(|i| {
                let a = th + TAU * i as f64 / (2 * n) as f64;
                let q = if i % 2 == 0 { r * k } else { 0.45 * r * k };
                (c.0 + q * dmath::cos(a), c.1 + q * dmath::sin(a))
            })
            .collect()
    };
    let out = shape(1.0);
    edge(arr, &out, 3.0, INK, 1.0);
    fill(arr, &out, WHITE, 1.0);
    fill(arr, &shape(0.62), col, 1.0);
}

/// Dust shaken off a wing: `n` square specks thrown out from `c`, `age` of `life` seconds old, `reach` pixels far.
#[allow(clippy::too_many_arguments)]
pub(super) fn specks(arr: &mut Pix, c: P2, age: f64, life: f64, n: usize, reach: f64, seed: u64, cols: &[V3]) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let u = age / life;
    let go = 1.0 - (1.0 - u) * (1.0 - u);
    for i in 0..n {
        let s = seed.wrapping_mul(131).wrapping_add(i as u64 * 17);
        let a = TAU * (i as f64 + rnd(s, 1)) / n as f64;
        let far = reach * (0.35 + 0.65 * rnd(s, 2)) * go;
        // it hangs in the air, and sinks
        let p = (
            c.0 + far * dmath::cos(a),
            c.1 + 0.8 * far * dmath::sin(a) + 14.0 * u * u,
        );
        let k = 1 + (3.0 * rnd(s, 3) * (1.0 - 0.6 * u)) as i64;
        let (x, y) = (p.0.round() as i64, p.1.round() as i64);
        for yy in y - 1..=y + k {
            for xx in x - 1..=x + k {
                put(arr, xx, yy, INK, 1.0);
            }
        }
        for yy in y..y + k {
            for xx in x..x + k {
                put(arr, xx, yy, cols[i % cols.len()], 1.0);
            }
        }
    }
}

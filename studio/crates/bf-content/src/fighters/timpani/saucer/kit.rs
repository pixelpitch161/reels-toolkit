//! What the saucer's drawing is made of: a [`Sheet`] of whole pixels on which shapes join, get one ink outline and are
//! laid on the picture in one go (hard edges and flat steps, nothing soft but the light, which lets the floor through),
//! and a [`Pen`] that draws shapes turned, mirrored and at any size.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};

/// A point on the picture, in pixels.
pub(super) type P2 = (f64, f64);
/// A point or a way on the floor, in the ring's frame.
pub(super) type W2 = [f64; 2];

/// The outline of everything it owns.
pub(super) const INK: V3 = [20.0, 16.0, 32.0];
/// Hammered copper, the silver hoop, the calf skin, felt, wood: dark to light.
pub(super) const COPPER: [V3; 5] = [
    [74.0, 34.0, 28.0],
    [124.0, 58.0, 34.0],
    [184.0, 100.0, 46.0],
    [226.0, 146.0, 80.0],
    [255.0, 212.0, 154.0],
];
pub(super) const SILVER: [V3; 5] = [
    [52.0, 56.0, 72.0],
    [92.0, 98.0, 112.0],
    [136.0, 144.0, 160.0],
    [178.0, 184.0, 196.0],
    [236.0, 241.0, 248.0],
];
pub(super) const SKIN: [V3; 4] = [
    [150.0, 134.0, 116.0],
    [200.0, 186.0, 158.0],
    [234.0, 226.0, 202.0],
    [250.0, 246.0, 234.0],
];
pub(super) const FELT: [V3; 4] = [
    [150.0, 132.0, 116.0],
    [206.0, 192.0, 170.0],
    [240.0, 234.0, 218.0],
    [255.0, 255.0, 250.0],
];
pub(super) const WOOD: [V3; 3] = [[116.0, 74.0, 38.0], [176.0, 124.0, 70.0], [224.0, 182.0, 122.0]];
/// A lamp that burns, and one that has blown.
pub(super) const LAMP: [V3; 4] = [
    [168.0, 84.0, 16.0],
    [255.0, 184.0, 48.0],
    [255.0, 230.0, 120.0],
    [255.0, 255.0, 232.0],
];
pub(super) const BLOWN: [V3; 3] = [[34.0, 32.0, 44.0], [58.0, 58.0, 72.0], [84.0, 86.0, 102.0]];
/// The light: the cone, its edge, and the dark line outside that.
pub(super) const MINT: V3 = [150.0, 255.0, 208.0];
pub(super) const EDGE: V3 = [246.0, 255.0, 236.0];
pub(super) const DEEP: V3 = [14.0, 52.0, 54.0];
/// Its marks on the floor before the light.
pub(super) const CREAM: V3 = [255.0, 250.0, 205.0];

pub(super) fn mix(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub(super) fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
}

pub(super) fn between(a: P2, b: P2, u: f64) -> P2 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
}

/// How far `x` is from `a` to `b`, 0 to 1.
pub(super) fn part(x: f64, a: f64, b: f64) -> f64 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Slow at both ends, 0 to 1.
pub(super) fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Fast, then slower and slower, 0 to 1.
pub(super) fn ease_out(u: f64) -> f64 {
    let u = 1.0 - u.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// 0 to 1 and back while `x` goes from 0 to 1, 0 outside.
pub(super) fn arch(x: f64) -> f64 {
    if (0.0..1.0).contains(&x) {
        dmath::sin(PI * x)
    } else {
        0.0
    }
}

/// A place on the floor `x` to the right of the middle and `y` nearer to the camera, as the screen shows it.
pub(super) fn at(x: f64, y: f64) -> W2 {
    const S: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [S * (x + y), S * (y - x)]
}

/// How far a place (or a way) on the floor is to the right, and how far toward the camera.
pub(super) fn across(p: W2) -> P2 {
    const S: f64 = std::f64::consts::FRAC_1_SQRT_2;
    (S * (p[0] - p[1]), S * (p[0] + p[1]))
}

/// A number from 0 up to 1 for a thing's number and a salt: the same in every frame.
pub(super) fn rnd(i: usize, salt: u64) -> f64 {
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xD1B5_4A32_D192_ED03);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// A world point on the picture: where, how many pixels a unit is there, how deep it is.
pub(super) fn see(cam: &Cam, w: V3) -> (P2, f64, f64) {
    let pc = cam.to_cam(&[w])[0];
    let s = cam.proj(&[pc])[0];
    let ppu = if pc[2] > cam.near { cam.f / pc[2] } else { 0.0 };
    (s, ppu, pc[2])
}

/// A place on the floor (or `h` above it) on the picture.
pub(super) fn spot(cam: &Cam, p: W2, h: f64) -> (P2, f64, f64) {
    see(cam, to_world(p[0], p[1], h))
}

/// A circle on the floor, on the picture.
pub(super) fn circle(cam: &Cam, p: W2, r: f64, n: usize) -> Vec<P2> {
    (0..n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            spot(cam, [p[0] + r * dmath::cos(a), p[1] + r * dmath::sin(a)], 0.0).0
        })
        .collect()
}

/// Where a ball is on the picture, its radius there, and how deep it lies.
pub(super) fn ball_at(cam: &Cam, st: &BallState) -> (P2, f64, f64) {
    let (s, ppu, z) = spot(cam, st.p, R + st.lift);
    let rp = R * ppu * st.scale;
    ((s.0, s.1 + rp * (1.0 - st.sy.unwrap_or(1.0))), rp, z)
}

/// Whether a pixel of something `solid` (0 to 1) is still there: things go in a checkered dither, never softly.
pub(super) fn dither(x: i64, y: i64, solid: f64) -> bool {
    const B: [[f64; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0],
        [12.0, 4.0, 14.0, 6.0],
        [3.0, 11.0, 1.0, 9.0],
        [15.0, 7.0, 13.0, 5.0],
    ];
    solid >= 1.0 || (B[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] + 0.5) / 16.0 < solid
}

// ------------------------------------------------------------------ the sheet

/// A sheet of whole pixels the size of the picture: what is put on it later covers what was there.
#[derive(Clone)]
pub(super) struct Sheet {
    px: Vec<[f32; 3]>,
    /// How much of the picture under it a pixel hides, 0 to 1.
    a: Vec<f32>,
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
}

impl Sheet {
    pub(super) fn new() -> Sheet {
        Sheet {
            px: vec![[0.0; 3]; W * H],
            a: vec![0.0; W * H],
            x0: W as i64,
            y0: H as i64,
            x1: 0,
            y1: 0,
        }
    }

    pub(super) fn empty(&self) -> bool {
        self.x1 <= self.x0
    }

    fn grow(&mut self, x: i64, y: i64) {
        self.x0 = self.x0.min(x);
        self.y0 = self.y0.min(y);
        self.x1 = self.x1.max(x + 1);
        self.y1 = self.y1.max(y + 1);
    }

    pub(super) fn set(&mut self, x: i64, y: i64, col: V3) {
        if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
            return;
        }
        let i = y as usize * W + x as usize;
        self.px[i] = col.map(|v| v as f32);
        self.a[i] = 1.0;
        self.grow(x, y);
    }

    /// A pixel that lets what is under it through: it hides `a` of it.
    pub(super) fn tint(&mut self, x: i64, y: i64, col: V3, a: f64) {
        if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
            return;
        }
        let i = y as usize * W + x as usize;
        let (a, was) = (a as f32, self.a[i]);
        let both = a + was * (1.0 - a);
        if both <= 0.0 {
            return;
        }
        for (q, new) in self.px[i].iter_mut().zip(col) {
            *q = (new as f32 * a + *q * was * (1.0 - a)) / both;
        }
        self.a[i] = both;
        self.grow(x, y);
    }

    pub(super) fn has(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < W as i64 && y < H as i64 && self.a[y as usize * W + x as usize] > 0.0
    }

    /// Every place that is set, with its colour, from the top left.
    pub(super) fn set_ones(&self, mut f: impl FnMut(i64, i64, V3)) {
        for y in self.y0.max(0)..self.y1 {
            for x in self.x0.max(0)..self.x1 {
                if self.has(x, y) {
                    f(x, y, self.px[y as usize * W + x as usize].map(f64::from));
                }
            }
        }
    }

    /// Every pixel between `a` and `b` that lies inside the polygon.
    pub(super) fn inside(pts: &[P2], mut f: impl FnMut(i64, i64)) {
        if pts.len() < 3 || pts.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
            return;
        }
        let ya = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor().max(0.0) as i64;
        let yb = (pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i64).min(H as i64 - 1);
        let mut xs: Vec<f64> = Vec::with_capacity(8);
        for y in ya..=yb {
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
                let xa = (w[0] - 0.5).ceil().max(0.0) as i64;
                let xb = ((w[1] - 0.5).floor() as i64).min(W as i64 - 1);
                for x in xa..=xb {
                    f(x, y);
                }
            }
        }
    }

    /// A filled polygon.
    pub(super) fn poly(&mut self, pts: &[P2], col: V3) {
        Sheet::inside(pts, |x, y| self.set(x, y, col));
    }

    /// A filled polygon that hides `a` of what is under it.
    pub(super) fn veil(&mut self, pts: &[P2], col: V3, a: f64) {
        Sheet::inside(pts, |x, y| self.tint(x, y, col, a));
    }

    /// A line `w` pixels wide, square-ended.
    pub(super) fn seg(&mut self, a: P2, b: P2, w: f64, col: V3) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).ceil().clamp(1.0, 2000.0);
        let hw = (w.round() as i64).max(1);
        let lo = -(hw - 1) / 2;
        for j in 0..=n as i64 {
            let u = j as f64 / n;
            let (x, y) = ((a.0 + dx * u).floor() as i64, (a.1 + dy * u).floor() as i64);
            for oy in lo..lo + hw {
                for ox in lo..lo + hw {
                    self.set(x + ox, y + oy, col);
                }
            }
        }
    }

    /// A line through points, closed or not.
    pub(super) fn path(&mut self, pts: &[P2], closed: bool, w: f64, col: V3) {
        for i in 0..pts.len() {
            if i + 1 < pts.len() || closed {
                self.seg(pts[i], pts[(i + 1) % pts.len()], w, col);
            }
        }
    }

    /// A filled upright oval.
    pub(super) fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        self.each_oval(c, rx, ry, |s, x, y| s.set(x, y, col));
    }

    /// A filled upright oval that hides `a` of what is under it.
    pub(super) fn oval_veil(&mut self, c: P2, rx: f64, ry: f64, col: V3, a: f64) {
        self.each_oval(c, rx, ry, |s, x, y| s.tint(x, y, col, a));
    }

    fn each_oval(&mut self, c: P2, rx: f64, ry: f64, f: impl Fn(&mut Sheet, i64, i64)) {
        if !(rx > 0.0 && ry > 0.0) || !c.0.is_finite() || !c.1.is_finite() {
            return;
        }
        let ya = ((c.1 - ry).floor() as i64).max(0);
        let yb = ((c.1 + ry).ceil() as i64).min(H as i64 - 1);
        let xa = ((c.0 - rx).floor() as i64).max(0);
        let xb = ((c.0 + rx).ceil() as i64).min(W as i64 - 1);
        for y in ya..=yb {
            for x in xa..=xb {
                let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    f(self, x, y);
                }
            }
        }
    }

    /// Part of an upright oval's line, from angle `a` to `b` (0 right, a quarter turn down), `w` pixels wide.
    pub(super) fn bow(&mut self, c: P2, r: P2, a: f64, b: f64, w: f64, col: V3) {
        let n = ((b - a).abs() * r.0.max(r.1) / 3.0).ceil().clamp(2.0, 200.0) as usize;
        let pts: Vec<P2> = (0..=n)
            .map(|i| {
                let q = a + (b - a) * i as f64 / n as f64;
                (c.0 + r.0 * dmath::cos(q), c.1 + r.1 * dmath::sin(q))
            })
            .collect();
        self.path(&pts, false, w, col);
    }

    /// An outline `n` pixels thick round everything on it.
    pub(super) fn outline(&mut self, n: usize, col: V3) {
        for _ in 0..n {
            let (xa, ya, xb, yb) = (self.x0 - 1, self.y0 - 1, self.x1, self.y1);
            let mut edge = Vec::new();
            for y in ya..=yb {
                for x in xa..=xb {
                    if !self.has(x, y)
                        && (self.has(x - 1, y) || self.has(x + 1, y) || self.has(x, y - 1) || self.has(x, y + 1))
                    {
                        edge.push((x, y));
                    }
                }
            }
            for (x, y) in edge {
                self.set(x, y, col);
            }
        }
    }

    /// Words in the kit's letters, `sc` pixels to a letter's pixel, their middle at `c`, in `ink`.
    pub(super) fn words(&mut self, words: &str, c: P2, sc: i64, ink: V3) {
        let n = words.chars().count() as i64;
        let (w, h) = (6 * sc * n - sc, 7 * sc);
        let (x0, y0) = (
            (c.0 - w as f64 / 2.0).round() as i64,
            (c.1 - h as f64 / 2.0).round() as i64,
        );
        for (i, ch) in words.chars().enumerate() {
            let Some(g) = font::glyph(ch) else { continue };
            for (gy, row) in g.iter().enumerate() {
                for (gx, _) in row.iter().enumerate().filter(|(_, on)| **on) {
                    let (x, y) = (x0 + (i as i64 * 6 + gx as i64) * sc, y0 + gy as i64 * sc);
                    for oy in 0..sc {
                        for ox in 0..sc {
                            self.set(x + ox, y + oy, ink);
                        }
                    }
                }
            }
        }
    }

    /// Another sheet on top of this one.
    pub(super) fn put(&mut self, top: &Sheet) {
        for y in top.y0.max(0)..top.y1 {
            for x in top.x0.max(0)..top.x1 {
                let i = y as usize * W + x as usize;
                if top.a[i] > 0.0 {
                    self.tint(x, y, top.px[i].map(f64::from), f64::from(top.a[i]));
                }
            }
        }
    }

    /// Lays it on the finished picture where `keep` says so.
    pub(super) fn lay_bytes(&self, img: &mut Img<u8>, keep: impl Fn(i64, i64) -> bool) {
        for y in self.y0.max(0)..self.y1.min(H as i64) {
            for x in self.x0.max(0)..self.x1.min(W as i64) {
                let i = y as usize * W + x as usize;
                let a = self.a[i];
                if a > 0.0 && keep(x, y) {
                    let q = &mut img.px_mut(x as usize, y as usize)[..3];
                    for (v, new) in q.iter_mut().zip(self.px[i]) {
                        *v = (new * a + f32::from(*v) * (1.0 - a)).clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }

    /// Lays it on the picture where `keep` says so.
    pub(super) fn lay(&self, arr: &mut Img<f32>, keep: impl Fn(i64, i64) -> bool) {
        for y in self.y0.max(0)..self.y1.min(H as i64) {
            for x in self.x0.max(0)..self.x1.min(W as i64) {
                let i = y as usize * W + x as usize;
                let a = self.a[i];
                if a > 0.0 && keep(x, y) {
                    let q = arr.px_mut(x as usize, y as usize);
                    for (v, new) in q.iter_mut().zip(self.px[i]) {
                        *v = new * a + *v * (1.0 - a);
                    }
                }
            }
        }
    }
}

/// A sheet for the painter: how deep it lies, and how solid it is.
pub(super) struct Layer {
    pub(super) z: f64,
    pub(super) sheet: Sheet,
    pub(super) solid: f64,
}

impl Layer {
    pub(super) fn new(z: f64, sheet: Sheet) -> Layer {
        Layer { z, sheet, solid: 1.0 }
    }
}

// ------------------------------------------------------------------ the pen

/// Draws shapes on a sheet round a point: turned, mirrored, at any size.
pub(super) struct Pen<'a> {
    pub(super) sh: &'a mut Sheet,
    o: P2,
    c: f64,
    s: f64,
    /// Sizes across and up.
    kx: f64,
    ky: f64,
}

impl Pen<'_> {
    pub(super) fn new(sh: &mut Sheet, o: P2, turn: f64, size: P2) -> Pen<'_> {
        Pen {
            sh,
            o,
            c: dmath::cos(turn),
            s: dmath::sin(turn),
            kx: size.0,
            ky: size.1,
        }
    }

    pub(super) fn p(&self, x: f64, y: f64) -> P2 {
        let (x, y) = (x * self.kx, y * self.ky);
        (self.o.0 + x * self.c - y * self.s, self.o.1 + x * self.s + y * self.c)
    }

    pub(super) fn poly(&mut self, pts: &[P2], col: V3) {
        let q: Vec<P2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.sh.poly(&q, col);
    }

    /// An oval in the box from `(x0, y0)` to `(x1, y1)`.
    pub(super) fn oval(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, col: V3) {
        self.slice(x0, y0, x1, y1, 0.0, TAU, col);
    }

    /// The part of an oval from angle `a` to `b`, cut straight.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn slice(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, a: f64, b: f64, col: V3) {
        let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
        let pts: Vec<P2> = (0..=28)
            .map(|i| {
                let q = a + (b - a) * f64::from(i) / 28.0;
                (cx + rx * dmath::cos(q), cy + ry * dmath::sin(q))
            })
            .collect();
        self.poly(&pts, col);
    }

    pub(super) fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, col: V3) {
        self.poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col);
    }

    /// A box with round corners.
    pub(super) fn round(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, r: f64, col: V3) {
        let mut pts = Vec::with_capacity(28);
        for (cx, cy, a) in [
            (x1 - r, y0 + r, -PI / 2.0),
            (x1 - r, y1 - r, 0.0),
            (x0 + r, y1 - r, PI / 2.0),
            (x0 + r, y0 + r, PI),
        ] {
            for i in 0..=6 {
                let q = a + PI / 2.0 * f64::from(i) / 6.0;
                pts.push((cx + r * dmath::cos(q), cy + r * dmath::sin(q)));
            }
        }
        self.poly(&pts, col);
    }

    /// A line through points, `w` wide, its joints round.
    pub(super) fn line(&mut self, pts: &[P2], w: f64, col: V3) {
        for q in pts.windows(2) {
            let ((ax, ay), (bx, by)) = (q[0], q[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let n = dmath::hypot(dx, dy).max(1e-6);
            let (nx, ny) = (-dy / n * w / 2.0, dx / n * w / 2.0);
            self.poly(
                &[
                    (ax + nx, ay + ny),
                    (bx + nx, by + ny),
                    (bx - nx, by - ny),
                    (ax - nx, ay - ny),
                ],
                col,
            );
        }
        if w > 2.5 {
            for &(x, y) in pts {
                self.oval(x - w / 2.0, y - w / 2.0, x + w / 2.0, y + w / 2.0, col);
            }
        }
    }
}

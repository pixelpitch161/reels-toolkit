//! The ring's own canvas as a thing: a sheet of cloth that can be pulled off, thrown, spun up and dropped ([`Sheet`]), and as a
//! floor with something under it ([`Relief`]). The arena's own floor is on its top; its underside is wine with a gold border, and
//! that is the side that lies up once it has been thrown.
//!
//! Worked out in the ring's world (`x` right, `y` up, `z` toward the camera), units; what is on the cloth has the ring frame's
//! coordinates of where it lay at first.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene;

use super::body::F3;
use super::draw::{FLOOR, GOLD, INK, P2, W2, WINE, WINE_EDGE, lerp, put, rnd, ss};

/// Half of its side: the part of the floor that lies inside the ropes.
pub(super) const HALF: f64 = 3.06;
/// How wide its border is.
const HEM: f64 = 0.17;
/// Where the light comes from (world): the top left, and a little from the front, as in all the pictures of this fighter.
const LIGHT: F3 = [-0.4505, 0.8209, 0.3504];

/// The tones a slope has: from its brightness (the light on a flat floor is 0.82).
fn tone(lam: f32) -> usize {
    ((lam - 0.30) / 0.14).clamp(0.0, 4.0) as usize
}

/// What colour the cloth has at `m`: on its wine side.
fn wine(m: W2, t: usize) -> V3 {
    let edge = HALF - m[0].abs().max(m[1].abs());
    if edge < HEM {
        GOLD[t]
    } else if edge < HEM + 0.045 {
        WINE[0]
    } else {
        WINE[t]
    }
}

// ------------------------------------------------------------------ the light

/// How bright the ring's lights make its floor, without anybody's shadow: what is painted on it by hand gets the same.
pub(super) struct Glow {
    spot: V3,
    axis: V3,
    amb: V3,
    points: Vec<(V3, V3, f64)>,
}

/// A colour of the kit in the light `ic`: as it is where the ring is fully lit.
pub(super) fn lit(c: V3, ic: V3) -> V3 {
    std::array::from_fn(|i| (c[i] * (0.20 + 0.60 * ic[i])).min(255.0))
}

/// A floor's colour, in the floor's own steps.
pub(super) fn step(c: V3, x: i64, y: i64) -> V3 {
    // (Bayer's 4 x 4, as the ring's canvas is dithered)
    const B: [f64; 16] = [
        0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
    ];
    let b = (B[((y & 3) * 4 + (x & 3)) as usize] + 0.5) / 16.0;
    c.map(|v| (v / 5.0 + b).floor() * 5.0)
}

impl Glow {
    pub(super) fn new(p: &PictureCtx, l: &bf_picture::lighting::Lights, spot: V3, t: f64) -> Glow {
        let aim = p.spot_aim(t);
        let d: V3 = std::array::from_fn(|i| aim[i] - spot[i]);
        let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
        Glow {
            spot,
            axis: d.map(|v| v / n),
            amb: l.amb,
            points: l.points.clone(),
        }
    }

    /// The light at `x`, `z` on the floor.
    pub(super) fn at(&self, x: f64, z: f64) -> V3 {
        let (c0, c1) = scene::spot_cos();
        let v = [x - self.spot[0], -self.spot[1], z - self.spot[2]];
        let far = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let cos = (v[0] * self.axis[0] + v[1] * self.axis[1] + v[2] * self.axis[2]) / far;
        let k = ((cos - c0) / (c1 - c0)).clamp(0.0, 1.0) * self.spot[1] / far * 0.86;
        let mut ic = [
            self.amb[0] * 0.75 + k,
            self.amb[1] * 0.75 + k * 0.98,
            self.amb[2] * 0.75 + k * 0.95,
        ];
        for (lp, lc, r) in &self.points {
            let d = [lp[0] - x, lp[1], lp[2] - z];
            let dl = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
            let q = dl / r;
            let w = lp[1] / dl / (1.0 + q * q);
            for c in 0..3 {
                ic[c] += w * lc[c] * 0.8;
            }
        }
        ic
    }
}

// ------------------------------------------------------------------ the arena's own floor, on the canvas's top

/// The arena's floor as a small picture of its own, taken once.
#[derive(Default)]
pub(super) struct Top {
    px: Vec<V3>,
}

impl Top {
    const N: usize = 192;

    pub(super) fn of(p: &PictureCtx) -> Top {
        let at = |i: usize| ((i as f64 + 0.5) / Self::N as f64 * 2.0 - 1.0) * HALF;
        let px = (0..Self::N * Self::N)
            .map(|i| {
                let (a, b) = (at(i % Self::N), at(i / Self::N));
                match &p.venue {
                    Some(v) => v.canvas(a, b, p.show.grid.t_fight),
                    None => scene::canvas_albedo(a.clamp(-2.99, 2.99), b.clamp(-2.99, 2.99)),
                }
            })
            .collect();
        Top { px }
    }

    fn at(&self, m: W2) -> V3 {
        let i = |v: f64| (((v / HALF + 1.0) * 0.5 * Self::N as f64) as usize).min(Self::N - 1);
        self.px.get(i(m[1]) * Self::N + i(m[0])).copied().unwrap_or(WINE[3])
    }
}

/// How light the boards are against what [`boards`] says: in an arena whose own floor is as brown as they are (the Jazz
/// Club, the barn, the concert hall) they are old dark wood, or nobody would see that the floor is gone.
pub(super) fn bare(p: &PictureCtx, t: f64) -> f64 {
    let brown = p.venue_floor(0.0, 0.0, 1.0, t).is_some_and(|c| {
        let off: f64 = c.iter().zip(FLOOR[0]).map(|(a, b)| (a - b) * (a - b)).sum();
        off < 38.0 * 38.0
    });
    if brown { 0.56 } else { 1.0 }
}

/// The boards under the canvas at `q` (ring frame).
pub(super) fn boards(q: W2) -> V3 {
    let v = q[0] / 0.46 + 50.0;
    let (k, u) = (v.floor(), v - v.floor());
    let row = k as u64;
    // each board ends somewhere, with two nails on each side of the joint
    let w = q[1] / 2.3 + 20.0 + 0.61 * (k % 2.0) + 0.23 * (k % 3.0);
    let (n, along) = (w.floor(), (w - w.floor()) * 2.3);
    if u < 0.075 || along < 0.035 {
        return FLOOR[3];
    }
    if (along - 0.13).abs() < 0.028 && ((u - 0.28).abs() < 0.05 || (u - 0.78).abs() < 0.05) {
        return FLOOR[3];
    }
    let c = FLOOR[(rnd(7, row * 31 + n as u64) * 2.999) as usize];
    // the grain: a few darker strokes
    let grain = (u * 9.0).floor();
    let g = rnd(
        13,
        row * 977 + grain as u64 * 13 + ((q[1] * 1.7 + rnd(5, row + grain as u64) * 3.0).floor() + 40.0) as u64,
    );
    if g > 0.88 { c.map(|v| v * 0.90) } else { c }
}

// ------------------------------------------------------------------ a sheet

/// A sheet of cloth: `n` points each way.
pub(super) struct Sheet {
    n: usize,
    /// The place on the cloth of its first point, and how far apart they are.
    lo: W2,
    step: f64,
    /// Where each point is, and where on the cloth.
    p: Vec<V3>,
    /// Whether the wine side is the one that is up as it lay.
    wine_up: bool,
}

/// What of it there is at a pixel.
#[derive(Clone, Copy)]
struct Cell {
    z: f32,
    lam: f32,
    m: [f32; 2],
    /// Its top side as it lay, or the other one.
    top: bool,
}

/// A sheet as the camera sees it.
pub(super) struct Seen {
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    px: Vec<Option<Cell>>,
    wine_up: bool,
}

impl Sheet {
    /// `f` says where the point of the cloth at `m` (ring frame, as it lay) is now.
    pub(super) fn new(n: usize, wine_up: bool, f: impl Fn(W2) -> V3) -> Sheet {
        Sheet::piece([0.0; 2], HALF, n, wine_up, f)
    }

    /// Only the piece of it `half` to each side of `c`.
    pub(super) fn piece(c: W2, half: f64, n: usize, wine_up: bool, f: impl Fn(W2) -> V3) -> Sheet {
        let step = 2.0 * half / (n - 1) as f64;
        let lo = [c[0] - half, c[1] - half];
        let p = (0..n * n)
            .map(|i| f([lo[0] + (i % n) as f64 * step, lo[1] + (i / n) as f64 * step]))
            .collect();
        Sheet {
            n,
            lo,
            step,
            p,
            wine_up,
        }
    }

    /// Where on it point `i` is.
    fn m(&self, i: usize) -> [f32; 2] {
        [
            (self.lo[0] + (i % self.n) as f64 * self.step) as f32,
            (self.lo[1] + (i / self.n) as f64 * self.step) as f32,
        ]
    }

    /// Which way its top looks at each point.
    fn normals(&self) -> Vec<F3> {
        let n = self.n;
        (0..n * n)
            .map(|k| {
                let (i, j) = (k % n, k / n);
                let d = |a: usize, b: usize| -> F3 {
                    let (p, q) = (self.p[a], self.p[b]);
                    std::array::from_fn(|c| (q[c] - p[c]) as f32)
                };
                let da = d(j * n + i.saturating_sub(1), j * n + (i + 1).min(n - 1));
                let db = d(j.saturating_sub(1) * n + i, (j + 1).min(n - 1) * n + i);
                let c = [
                    db[1] * da[2] - db[2] * da[1],
                    db[2] * da[0] - db[0] * da[2],
                    db[0] * da[1] - db[1] * da[0],
                ];
                let l = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt().max(1e-9);
                c.map(|v| v / l)
            })
            .collect()
    }

    /// As `cam` sees it.
    pub(super) fn seen(&self, cam: &Cam) -> Seen {
        let c = cam.to_cam(&self.p);
        let s = cam.proj(&c);
        let norm = self.normals();
        let (mut x0, mut y0, mut x1, mut y1) = (W as f64, H as f64, 0.0f64, 0.0f64);
        for q in s.iter().filter(|q| q.0.is_finite() && q.1.is_finite()) {
            (x0, y0) = (x0.min(q.0), y0.min(q.1));
            (x1, y1) = (x1.max(q.0), y1.max(q.1));
        }
        let (x0, y0) = (x0.max(0.0).floor() as i64 - 1, y0.max(0.0).floor() as i64 - 1);
        let (x1, y1) = (
            x1.min(W as f64 - 1.0).ceil() as i64 + 1,
            y1.min(H as f64 - 1.0).ceil() as i64 + 1,
        );
        let mut out = Seen {
            x0,
            y0,
            w: (x1 - x0 + 1).max(1),
            h: (y1 - y0 + 1).max(1),
            px: Vec::new(),
            wine_up: self.wine_up,
        };
        out.px = vec![None; (out.w * out.h) as usize];
        let n = self.n;
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let k = j * n + i;
                // (the diagonal turns about, so that a fold has no grain)
                let four = [k, k + 1, k + n + 1, k + n];
                let tri = if (i + j) % 2 == 0 {
                    [[0, 1, 2], [0, 2, 3]]
                } else {
                    [[0, 1, 3], [1, 2, 3]]
                };
                for t in tri {
                    let t = t.map(|a| four[a]);
                    if t.iter().any(|&a| c[a][2] < cam.near) {
                        continue;
                    }
                    out.corner(t.map(|a| s[a]), t.map(|a| (c[a][2] as f32, norm[a], self.m(a))));
                }
            }
        }
        out
    }

    /// What throws its shadow: some quarter of a hundred flat pieces, in the ring's world.
    pub(super) fn casts(&self) -> Vec<[V3; 4]> {
        const N: usize = 7;
        let at = |i: usize, j: usize| self.p[(j * (self.n - 1) / N) * self.n + i * (self.n - 1) / N];
        (0..N * N)
            .map(|k| {
                let (i, j) = (k % N, k / N);
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
            })
            .collect()
    }
}

impl Seen {
    fn i(&self, x: i64, y: i64) -> Option<usize> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// One three-cornered piece: where its corners are, how deep, which way they look, where on the cloth.
    fn corner(&mut self, s: [P2; 3], v: [(f32, F3, [f32; 2]); 3]) {
        let area = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (s[1].1 - s[0].1);
        if !area.is_finite() || area.abs() < 1e-6 {
            return;
        }
        // (as it lay its corners go round one way; seen from below they go the other)
        let top = area > 0.0;
        let lo = |a: f64, b: f64, c: f64| a.min(b).min(c);
        let hi = |a: f64, b: f64, c: f64| a.max(b).max(c);
        let ya = (lo(s[0].1, s[1].1, s[2].1) - 0.5).ceil().max(self.y0 as f64) as i64;
        let yb = (hi(s[0].1, s[1].1, s[2].1) - 0.5)
            .floor()
            .min((self.y0 + self.h - 1) as f64) as i64;
        let xa = (lo(s[0].0, s[1].0, s[2].0) - 0.5).ceil().max(self.x0 as f64) as i64;
        let xb = (hi(s[0].0, s[1].0, s[2].0) - 0.5)
            .floor()
            .min((self.x0 + self.w - 1) as f64) as i64;
        let inv = 1.0 / area;
        for y in ya..=yb {
            for x in xa..=xb {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let b1 = ((px - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (py - s[0].1)) * inv;
                let b2 = ((s[1].0 - s[0].0) * (py - s[0].1) - (px - s[0].0) * (s[1].1 - s[0].1)) * inv;
                let b0 = 1.0 - b1 - b2;
                if b0 < -1e-9 || b1 < -1e-9 || b2 < -1e-9 {
                    continue;
                }
                let b = [b0 as f32, b1 as f32, b2 as f32];
                let z = b[0] * v[0].0 + b[1] * v[1].0 + b[2] * v[2].0;
                let i = ((y - self.y0) * self.w + x - self.x0) as usize;
                if self.px[i].is_some_and(|c| c.z <= z) {
                    continue;
                }
                let n: F3 = std::array::from_fn(|c| b[0] * v[0].1[c] + b[1] * v[1].1[c] + b[2] * v[2].1[c]);
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
                let mut lam = (n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]) / l;
                if !top {
                    lam = -lam;
                }
                self.px[i] = Some(Cell {
                    z,
                    lam,
                    m: std::array::from_fn(|c| b[0] * v[0].2[c] + b[1] * v[1].2[c] + b[2] * v[2].2[c]),
                    top,
                });
            }
        }
    }

    pub(super) fn has(&self, which: impl Fn(f32) -> bool) -> bool {
        self.px.iter().flatten().any(|c| which(c.z))
    }

    /// Draws those pixels that are as deep as `which` says. `own` is what tone a place on the cloth has if not that of its
    /// slope; what gives `None` there is left out.
    pub(super) fn draw(
        &self,
        arr: &mut Img<f32>,
        top: &Top,
        glow: &Glow,
        dark: f64,
        own: Option<&dyn Fn(W2) -> Option<usize>>,
        which: impl Fn(f32) -> bool,
    ) {
        const NEXT: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        // (the light changes slowly: taken every 8 pixels)
        const EACH: i64 = 8;
        let (gw, gh) = (self.w / EACH + 2, self.h / EACH + 2);
        let mut light: Vec<Option<V3>> = vec![None; (gw * gh) as usize];
        let mut rim: Vec<(i64, i64)> = Vec::new();
        for y in 0..self.h {
            for x in 0..self.w {
                let Some(c) = self.px[(y * self.w + x) as usize] else {
                    continue;
                };
                if !which(c.z) {
                    continue;
                }
                let m = c.m.map(f64::from);
                let tone = match own {
                    Some(f) => match f(m) {
                        Some(t) => t,
                        None => continue,
                    },
                    None => tone(c.lam),
                };
                let near = |d: (i64, i64)| self.i(self.x0 + x + d.0, self.y0 + y + d.1).and_then(|i| self.px[i]);
                // ink where it ends, where it turns over, and where one fold lies before another
                let ink = own.is_none()
                    && NEXT.iter().any(|&d| match near(d) {
                        None => true,
                        Some(o) => o.z - c.z > 0.30 || (o.top != c.top && c.top),
                    });
                let (px, py) = (self.x0 + x, self.y0 + y);
                let col = if ink {
                    INK
                } else {
                    let g = (y / EACH * gw + x / EACH) as usize;
                    let ic = *light[g].get_or_insert_with(|| {
                        let w = scene::to_world(m[0], m[1], 0.0);
                        glow.at(w[0], w[2])
                    });
                    let col = if c.top == self.wine_up {
                        lit(wine(m, tone), ic)
                    } else {
                        // the floor as it was, and lighter and darker folds in it
                        const K: [f64; 5] = [0.46, 0.62, 0.80, 1.0, 1.16];
                        let a = top.at(m);
                        std::array::from_fn(|i| (a[i] * ic[i] * K[tone]).min(255.0))
                    };
                    let c = step(col, px, py);
                    // (never quite the floor's own colour: the painter must know that something of ours is here)
                    if own.is_some() {
                        c.map(|v| (v + 1.0).min(255.0))
                    } else {
                        c
                    }
                };
                put(arr, px, py, col, 1.0);
                if dark > 0.0 && own.is_none() {
                    rim.extend(
                        NEXT.iter()
                            .filter(|&&d| near(d).is_none())
                            .map(|d| (px + d.0, py + d.1)),
                    );
                }
            }
        }
        for (x, y) in rim {
            put(arr, x, y, WINE_EDGE, 0.8 * dark);
        }
    }
}

// ------------------------------------------------------------------ the floor it makes when it lies

/// What is under the cloth: a ball that runs.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lump {
    /// Where (world `x`, and away from the camera).
    pub(super) c: P2,
    /// Which way it goes, and how fast (0 to 1).
    pub(super) way: P2,
    pub(super) run: f64,
    /// How high it is (1: a ball), and how large.
    pub(super) tall: f64,
    pub(super) r: f64,
}

/// The lying cloth of one moment: how high it is and which tone it has, on a net of points over the floor.
pub(super) struct Relief {
    h: Vec<f32>,
    tone: Vec<u8>,
}

/// Points each way, and how far apart.
const NR: usize = 206;
const CELL: f64 = 2.0 * HALF / (NR - 1) as f64;

/// Where the point `i` of the net is (world `x`, away).
fn spot(i: usize) -> P2 {
    let (a, b) = ((i % NR) as f64 * CELL - HALF, (i / NR) as f64 * CELL - HALF);
    let w = scene::to_world(a, b, 0.0);
    (w[0], -w[2])
}

/// The creases that stay in it: long hard folds, and what the spinning left round `heart` (0 to 1 `spun`).
pub(super) fn creases(heart: W2, spun: f64) -> Vec<f32> {
    let hw = scene::to_world(heart[0], heart[1], 0.0);
    let hw = (hw[0], -hw[2]);
    // each fold: which way it runs, how far out, how high, how long
    let folds: Vec<(P2, f64, f64, f64)> = (0..9u64)
        .map(|i| {
            let th = TAU * rnd(301, i);
            (
                (dmath::cos(th), dmath::sin(th)),
                3.2 * (rnd(302, i) - 0.5) * 2.0,
                0.05 + 0.06 * rnd(303, i),
                1.0 + 1.6 * rnd(304, i),
            )
        })
        .collect();
    (0..NR * NR)
        .map(|k| {
            let p = spot(k);
            let mut h: f64 = 0.0;
            for (i, &((nx, ny), off, tall, long)) in folds.iter().enumerate() {
                let along = -ny * p.0 + nx * p.1;
                let d = nx * p.0 + ny * p.1 - off - 0.22 * dmath::sin(along * 0.9 + i as f64);
                if d.abs() > 0.7 {
                    continue;
                }
                let u = (along - 1.6 * (rnd(305, i as u64) - 0.5)) / long;
                h += tall * dmath::exp(-d.abs() / 0.16 - u * u);
            }
            if spun > 0.0 {
                let (x, y) = (p.0 - hw.0, p.1 - hw.1);
                let r = dmath::hypot(x, y).max(0.02);
                if r < 3.4 {
                    let a = dmath::atan2(y, x) + 0.9 * dmath::ln(r + 0.3);
                    let c = dmath::cos(3.5 * a).abs();
                    let c2 = c * c;
                    h += spun * 0.20 * c2 * c2 * c2 * dmath::exp(-r / 1.5) * ss(0.0, 0.3, r);
                }
            }
            h as f32
        })
        .collect()
}

impl Lump {
    /// How high the cloth lies over it at `p`: a dome, a skirt round it, folds that run out from it like a star, the wake it
    /// leaves.
    pub(super) fn over(&self, p: P2) -> f64 {
        let (x, y) = (p.0 - self.c.0, p.1 - self.c.1);
        let r2 = x * x + y * y;
        if r2 > 12.0 || self.tall <= 0.0 {
            return 0.0;
        }
        let r = r2.sqrt();
        let big = self.r;
        let u = x * self.way.0 + y * self.way.1;
        let v = -x * self.way.1 + y * self.way.0;
        let dome = if r < big {
            let q = 1.0 - dmath::exp(2.6 * dmath::ln((r / big).max(1e-6)));
            1.12 * dmath::exp(0.55 * dmath::ln(q.max(1e-9)))
        } else {
            0.0
        };
        let skirt = 0.42 * dmath::exp(-(r - big * 0.85).max(0.0) / 0.30);
        let ridge = if r > big * 0.6 {
            let a = dmath::atan2(v, u);
            let c = dmath::cos(a * 3.5 + 0.25);
            let c2 = c * c;
            c2 * c2 * c2 * 0.36 * dmath::exp(-(r - big).max(0.0) / 1.05)
        } else {
            0.0
        };
        let wake = if u < -0.3 && self.run > 0.0 {
            let d = v.abs() - (0.30 - 0.16 * u);
            self.run * 0.30 * dmath::exp(-d * d / 0.020 + u * 0.42)
        } else {
            0.0
        };
        self.tall * (dome.max(skirt).max(ridge) + wake)
    }
}

impl Relief {
    /// `base`: its creases, `much` of them; the waves of its landing at `wave` (where, how old in seconds).
    pub(super) fn new(base: &[f32], much: f64, lump: Option<Lump>, wave: Option<(P2, f64)>) -> Relief {
        let mut h: Vec<f32> = base.iter().map(|v| v * much as f32).collect();
        if lump.is_some() || wave.is_some() {
            for (k, v) in h.iter_mut().enumerate() {
                let p = spot(k);
                if let Some(l) = lump {
                    *v = v.max(l.over(p) as f32) + 0.3 * *v;
                }
                if let Some((c, age)) = wave {
                    let r = dmath::hypot(p.0 - c.0, p.1 - c.1);
                    let d = r - 6.5 * age - 0.4;
                    *v += (0.30 * dmath::exp(-d * d / 0.10 - 5.0 * age)) as f32;
                }
                // (it is flat at its border)
                let (a, b) = ((k % NR) as f64 * CELL - HALF, (k / NR) as f64 * CELL - HALF);
                *v *= ((HALF - a.abs().max(b.abs())) / 0.25).clamp(0.0, 1.0) as f32;
            }
        }
        let mut tones = vec![3u8; NR * NR];
        // the thrown shadow: a walk toward the light
        let ring = |x: f64, y: f64| {
            // (picture frame to the net's: right and away to the ring's own)
            let r = std::f64::consts::FRAC_1_SQRT_2 / CELL;
            (((x - y) * r).round() as i64, ((-x - y) * r).round() as i64)
        };
        let walk: Vec<(i64, i64, f32)> = (1..24)
            .map(|k| {
                let d = 0.05 * f64::from(k);
                let (i, j) = ring(-0.45 * d, -0.35 * d);
                (i, j, (0.62 * d) as f32)
            })
            .collect();
        let s = std::f32::consts::FRAC_1_SQRT_2 / (2.0 * CELL as f32);
        for j in 1..NR - 1 {
            for i in 1..NR - 1 {
                let k = j * NR + i;
                let (da, db) = ((h[k + 1] - h[k - 1]) * s, (h[k + NR] - h[k - NR]) * s);
                // the slope to the right and toward the camera
                let (gx, gz) = (da - db, da + db);
                let l = (gx * gx + gz * gz + 1.0).sqrt();
                let lam = (-gx * LIGHT[0] + LIGHT[1] - gz * LIGHT[2]) / l;
                let mut t = tone(lam) as u8;
                if let Some(q) = lump {
                    let p = spot(k);
                    let (x, y) = (p.0 - q.c.0, p.1 - q.c.1);
                    if x * x + y * y < 6.0
                        && walk.iter().any(|&(di, dj, up)| {
                            let (a, b) = (i as i64 + di, j as i64 + dj);
                            (0..NR as i64).contains(&a)
                                && (0..NR as i64).contains(&b)
                                && h[b as usize * NR + a as usize] > h[k] + up
                        })
                    {
                        t = t.saturating_sub(2);
                    }
                }
                tones[k] = t;
            }
        }
        Relief { h, tone: tones }
    }

    fn i(m: W2) -> Option<usize> {
        let f = |v: f64| ((v + HALF) / CELL + 0.5).floor();
        let (a, b) = (f(m[0]), f(m[1]));
        (a >= 0.0 && b >= 0.0 && a < NR as f64 && b < NR as f64).then(|| b as usize * NR + a as usize)
    }

    /// How high it is at `m` (ring frame).
    pub(super) fn high(&self, m: W2) -> f64 {
        Self::i(m).map_or(0.0, |i| f64::from(self.h[i]))
    }

    pub(super) fn tone(&self, m: W2) -> usize {
        Self::i(m).map_or(3, |i| usize::from(self.tone[i]))
    }

    /// Its colour there, before the light.
    pub(super) fn wine(&self, m: W2) -> V3 {
        wine(m, self.tone(m))
    }
}

// ------------------------------------------------------------------ its ways through the air

/// Something that eases from 0 to 1.
pub(super) fn out(u: f64) -> f64 {
    let u = 1.0 - u.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// The way to a corner `k` of the ring from the far one: a place on the cloth by how far it is from the corner, and how far to the
/// side.
#[derive(Clone, Copy, Debug)]
pub(super) struct Way {
    k: W2,
    d: W2,
    pub(super) far: f64,
}

impl Way {
    pub(super) fn new(corner: W2) -> Way {
        // (whoever stands at a corner has the nearest corner of the cloth, whoever stands at a side the middle of it)
        let m = corner[0].abs().max(corner[1].abs()).max(1e-6);
        let k = [corner[0] / m * HALF, corner[1] / m * HALF];
        let l = dmath::hypot(k[0], k[1]);
        Way {
            k,
            d: [-k[0] / l, -k[1] / l],
            far: 2.0 * l,
        }
    }

    /// (how far, how far aside)
    fn of(&self, m: W2) -> P2 {
        let v = [m[0] - self.k[0], m[1] - self.k[1]];
        (
            v[0] * self.d[0] + v[1] * self.d[1],
            -v[0] * self.d[1] + v[1] * self.d[0],
        )
    }

    fn at(&self, s: f64, v: f64, y: f64) -> V3 {
        scene::to_world(
            self.k[0] + s * self.d[0] - v * self.d[1],
            self.k[1] + s * self.d[1] + v * self.d[0],
            y,
        )
    }

    /// The canvas is pulled away to the corner, `u` of the way (0 to 1): a wave runs through it, and it comes along behind it.
    pub(super) fn pulled(&self, m: W2, u: f64) -> V3 {
        let (s, v) = self.of(m);
        // (the wave runs in circles round his hand)
        let q = (dmath::hypot(s, 0.75 * v) / self.far).clamp(0.0, 1.0);
        // what is near his hand starts first
        let go = ss(-0.12, 1.0, (u * 1.45 - 0.45 * q).clamp(-0.12, 1.0));
        let to = 0.30 + 0.85 * q;
        let up = go * (1.0 - go);
        // the folds run together in his hand
        let star = dmath::sin(dmath::atan2(v, s + 0.6) * 11.0);
        let y = 5.2 * up * (0.60 + 0.40 * dmath::sin(q * 7.0 - u * 9.0) + 0.16 * star)
            + 0.9 * go * (0.35 + 0.65 * dmath::sin(q * 15.0 + 1.0).abs())
            + 0.5 * ss(0.0, 0.12, u) * dmath::exp(-s / 0.5);
        self.at(lerp(s, to, go), v * lerp(1.0, 0.20, go), y.max(0.012))
    }

    /// He throws it over the ring, `u` of the way (0 to 1): it opens as it flies, and comes down on `down`.
    pub(super) fn thrown(&self, m: W2, u: f64, down: impl Fn(W2) -> f64) -> V3 {
        let (s, v) = self.of(m);
        let q = (s / self.far).clamp(0.0, 1.0);
        let open = out(u * 1.25);
        let wide = lerp(0.16, 1.0, out(u * 1.45 - 0.05));
        let rise = dmath::sin((u.clamp(0.0, 1.0) * 0.86 + 0.10) * dmath::PI);
        let (a, b) = (2.0 * q - 1.0, v / (0.5 * self.far));
        // a great belly of air under it; its rim comes down first
        let belly = 1.0 - 0.50 * a * a - 0.42 * b * b;
        let flap =
            0.24 * dmath::sin(q * 11.0 - u * 13.0 + b * 2.0) * (0.3 + 0.7 * q) + 0.10 * dmath::sin(b * 13.0 + q * 3.0);
        let land = 1.0 - ss(0.62, 1.0, u + 0.18 * (1.0 - belly));
        let y = (2.75 * rise * belly.max(0.0) + flap * (0.4 + rise)) * land;
        let p = self.at(s * lerp(0.10, 1.0, open), v * wide, 0.0);
        let r = scene::to_ring(p[0], p[2]);
        [p[0], y.max(0.0) + down([r.0, r.1]) * ss(0.35, 0.9, u) + 0.012, p[2]]
    }
}

/// The canvas, spun up round `heart`: `u` of the way from lying (0) to a bud (1), turned by `turn` radians, its folds `deep`,
/// its middle `pinch` high.
pub(super) fn spun(m: W2, heart: W2, u: f64, turn: f64, deep: f64, pinch: f64) -> V3 {
    let (a, b) = (m[0] - heart[0], m[1] - heart[1]);
    let r = dmath::hypot(a, b);
    let h = scene::to_world(heart[0], heart[1], 0.0);
    if r < 1e-6 {
        return [h[0], pinch, h[2]];
    }
    // how far its border is that way
    let side = |v: f64, c: f64| {
        if v.abs() < 1e-9 {
            1e9
        } else {
            (HALF * v.signum() - c) / v
        }
    };
    let edge = side(a / r, heart[0]).min(side(b / r, heart[1])).max(0.2);
    let q = (r / edge).clamp(0.0, 1.0);
    let th = dmath::atan2(a + b, a - b);
    // the corners come in first
    let to = lerp(edge, 1.62 + 0.10 * dmath::sin(3.0 * th + turn), out(u));
    let far = to * dmath::exp(lerp(1.0, 0.86, u) * dmath::ln(q.max(1e-6)));
    let twist = 3.4 * u * (1.0 - q);
    let ph = th + turn + twist;
    let fold = dmath::sin(4.0 * th + 0.6 * dmath::sin(3.0 * th)).abs();
    let y = deep * (0.25 + 0.75 * fold) * ss(0.0, 0.35, q) * (1.0 - 0.25 * q)
        + pinch * dmath::exp(-(far / 0.55) * (far / 0.55))
        + 0.55 * u * (1.0 - u) * 4.0 * q * q * (0.6 + 0.4 * dmath::sin(2.0 * th));
    [h[0] + far * dmath::cos(ph), y.max(0.012), h[2] + far * dmath::sin(ph)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_starts_where_it_lay_and_lands_where_it_belongs() {
        for corner in [[-2.3, 2.3], [2.3, -2.3], [1.0, 2.9], [0.1, -0.2]] {
            let w = Way::new(corner);
            for m in [[0.0, 0.0], [HALF, HALF], [-HALF, 1.0], [2.0, -HALF]] {
                let lay = scene::to_world(m[0], m[1], 0.0);
                let last = w.thrown(m, 1.0, |_| 0.0);
                for i in [0, 2] {
                    assert!((last[i] - lay[i]).abs() < 0.02, "{corner:?} {m:?}: {last:?} {lay:?}");
                }
                assert!(last[1] < 0.02);
                let first = w.pulled(m, 0.0);
                assert!((first[0] - lay[0]).abs() < 0.02 && (first[2] - lay[2]).abs() < 0.02);
            }
        }
    }

    #[test]
    fn it_can_be_spun_from_anywhere() {
        for heart in [[0.0, 0.0], [1.4, -0.8], [-2.0, 2.0]] {
            for m in [heart, [HALF, HALF], [-HALF, HALF], [0.3, 0.1]] {
                let p = spun(m, heart, 0.0, 0.0, 0.0, 0.0);
                let lay = scene::to_world(m[0], m[1], 0.0);
                assert!(
                    (p[0] - lay[0]).abs() < 1e-6 && (p[2] - lay[2]).abs() < 1e-6,
                    "{p:?} {lay:?}"
                );
                let p = spun(m, heart, 1.0, 9.0, 0.3, 1.0);
                let h = scene::to_world(heart[0], heart[1], 0.0);
                assert!(dmath::hypot(p[0] - h[0], p[2] - h[2]) < 1.8);
            }
        }
    }

    #[test]
    fn a_lump_is_as_high_as_a_ball_and_throws_a_shadow() {
        let base = vec![0.0; NR * NR];
        let l = Lump {
            c: (0.0, 0.0),
            way: (1.0, 0.0),
            run: 1.0,
            tall: 1.0,
            r: 0.72,
        };
        let r = Relief::new(&base, 1.0, Some(l), None);
        assert!(r.high([0.0, 0.0]) > 1.0);
        assert!(r.high([HALF, 0.0]).abs() < 1e-6);
        // left of it is lit, right of it is dark
        let at = |x: f64| scene::to_ring(x, 0.0);
        assert!(r.tone([at(-0.6).0, at(-0.6).1]) > r.tone([at(1.0).0, at(1.0).1]));
    }
}

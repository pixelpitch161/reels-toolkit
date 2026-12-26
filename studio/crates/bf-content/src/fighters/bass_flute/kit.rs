//! The umbrella, drawn. Its canopy is a real cone in the ring's space (eight ribs, the cloth hung between them, three
//! flat tones a panel, ink seams), folding shut, open, or blown inside out; its shaft is the fighter's own model, the
//! bass flute, drawn bigger than its ball at any angle. Everything is put on a [`Sheet`] first, a sheet of whole
//! pixels, so that shapes join and get one ink outline, and laid on the picture in one go: crisp pixel art, nothing
//! soft.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::sprite::{MAX_RADIUS, Mesh, render_sprite};

/// A point on the picture, in pixels.
pub(super) type P2 = (f64, f64);
/// A point or a way on the floor, in the ring's frame.
pub(super) type W2 = [f64; 2];

/// The outline of everything it owns.
pub(super) const INK: V3 = [16.0, 16.0, 28.0];
/// Its light: edges on dark floors, rain, the lane.
pub(super) const LIGHT: V3 = [190.0, 226.0, 255.0];
/// Its dark: skids, puddles.
pub(super) const DEEP: V3 = [0.0, 34.0, 104.0];
/// The middle of a rib's end.
const TIP: V3 = [255.0, 255.0, 255.0];
/// The shaft's silver: lit, middle, dark.
pub(super) const SILVER: [V3; 3] = [[238.0, 244.0, 252.0], [176.0, 188.0, 212.0], [104.0, 114.0, 144.0]];

/// A cloth's three tones, light to dark.
type Tones = [V3; 3];
const BLUE: Tones = [[56.0, 136.0, 255.0], [0.0, 88.0, 232.0], [0.0, 56.0, 160.0]];
const WHITE: Tones = [[255.0, 255.0, 255.0], [232.0, 240.0, 255.0], [172.0, 192.0, 230.0]];
const RED: Tones = [[255.0, 84.0, 104.0], [216.0, 24.0, 56.0], [146.0, 8.0, 38.0]];
/// The lining, panel by panel in turn.
const LINING: [Tones; 2] = [
    [[232.0, 40.0, 70.0], [216.0, 24.0, 56.0], [170.0, 14.0, 46.0]],
    [[176.0, 18.0, 48.0], [152.0, 10.0, 40.0], [112.0, 6.0, 30.0]],
];

/// Panels in the canopy.
pub(super) const PANELS: usize = 8;

pub(super) fn mix(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub(super) fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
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

pub(super) fn add(a: V3, b: V3) -> V3 {
    std::array::from_fn(|c| a[c] + b[c])
}

pub(super) fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|c| a[c] - b[c])
}

pub(super) fn mul(a: V3, k: f64) -> V3 {
    a.map(|v| v * k)
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn unit(a: V3) -> V3 {
    let n = dot(a, a).sqrt();
    if n > 1e-12 { mul(a, 1.0 / n) } else { [0.0, 1.0, 0.0] }
}

/// A way on the floor (ring frame) as a way in the world.
pub(super) fn way3(d: W2) -> V3 {
    unit(sub(to_world(d[0], d[1], 0.0), to_world(0.0, 0.0, 0.0)))
}

/// A world point on the picture: where, how many pixels a unit is there, how deep it is.
pub(super) fn see(cam: &Cam, w: V3) -> (P2, f64, f64) {
    let pc = cam.to_cam(&[w])[0];
    let s = cam.proj(&[pc])[0];
    let ppu = if pc[2] > cam.near { cam.f / pc[2] } else { 0.0 };
    (s, ppu, pc[2])
}

// ------------------------------------------------------------------ the sheet

/// A sheet of whole pixels the size of the picture: what is put on it later covers what was there.
#[derive(Clone)]
pub(super) struct Sheet {
    px: Vec<[f32; 3]>,
    on: Vec<bool>,
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
}

impl Sheet {
    pub(super) fn new() -> Sheet {
        Sheet {
            px: vec![[0.0; 3]; W * H],
            on: vec![false; W * H],
            x0: W as i64,
            y0: H as i64,
            x1: 0,
            y1: 0,
        }
    }

    pub(super) fn set(&mut self, x: i64, y: i64, col: V3) {
        if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
            return;
        }
        let i = y as usize * W + x as usize;
        self.px[i] = col.map(|v| v as f32);
        self.on[i] = true;
        self.x0 = self.x0.min(x);
        self.y0 = self.y0.min(y);
        self.x1 = self.x1.max(x + 1);
        self.y1 = self.y1.max(y + 1);
    }

    fn has(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < W as i64 && y < H as i64 && self.on[y as usize * W + x as usize]
    }

    /// The pixel at `x`, `y`, if something is there.
    pub(super) fn get(&self, x: i64, y: i64) -> Option<[f32; 3]> {
        self.has(x, y).then(|| self.px[y as usize * W + x as usize])
    }

    /// A filled polygon.
    pub(super) fn poly(&mut self, pts: &[P2], col: V3) {
        self.fill(pts, |_, _| Some(col));
    }

    /// A filled polygon, each pixel's colour (or none) from `f`.
    pub(super) fn fill(&mut self, pts: &[P2], f: impl Fn(f64, f64) -> Option<V3>) {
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
                    if let Some(c) = f(x as f64 + 0.5, yc) {
                        self.set(x, y, c);
                    }
                }
            }
        }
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

    /// A square dot, `n` pixels a side.
    pub(super) fn dot(&mut self, p: P2, n: i64, col: V3) {
        let (x, y) = (p.0.round() as i64 - n / 2, p.1.round() as i64 - n / 2);
        for oy in 0..n {
            for ox in 0..n {
                self.set(x + ox, y + oy, col);
            }
        }
    }

    /// A filled disc.
    pub(super) fn disc(&mut self, c: P2, r: f64, col: V3) {
        self.oval(c, r, r, col);
    }

    /// A filled upright oval.
    pub(super) fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        if !(rx > 0.0 && ry > 0.0) {
            return;
        }
        for y in (c.1 - ry).floor() as i64..=(c.1 + ry).ceil() as i64 {
            for x in (c.0 - rx).floor() as i64..=(c.0 + rx).ceil() as i64 {
                let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, col);
                }
            }
        }
    }

    /// Pixels of a sprite centred on `c`, `gain` times as bright.
    fn stamp(&mut self, spr: &Img<u8>, c: P2, gain: f64) {
        let n = spr.w as i64;
        let (x0, y0) = (c.0.round() as i64 - n / 2, c.1.round() as i64 - n / 2);
        for y in 0..n {
            for x in 0..n {
                let p = spr.px(x as usize, y as usize);
                if p[3] != 0 {
                    let col = std::array::from_fn(|ch| (f64::from(p[ch]) * gain).min(255.0));
                    self.set(x0 + x, y0 + y, col);
                }
            }
        }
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

    /// Words in the kit's letters, `sc` pixels to a letter's pixel, their middle at `c` (moved to stay on the
    /// picture), with their ink.
    pub(super) fn say(&mut self, words: &str, c: P2, sc: i64, col: V3) {
        let n = words.chars().count() as i64;
        let (w, h) = (6 * sc * n - sc, 7 * sc);
        let x0 = ((c.0 - w as f64 / 2.0).round() as i64).clamp(3, (W as i64 - 3 - w).max(3));
        let y0 = ((c.1 - h as f64 / 2.0).round() as i64).clamp(3, H as i64 - 3 - h);
        for (ink, col) in [(true, INK), (false, col)] {
            for (i, ch) in words.chars().enumerate() {
                let Some(g) = font::glyph(ch) else { continue };
                for (gy, row) in g.iter().enumerate() {
                    for (gx, &on) in row.iter().enumerate() {
                        if !on {
                            continue;
                        }
                        let (x, y) = (x0 + (i as i64 * 6 + gx as i64) * sc, y0 + gy as i64 * sc);
                        let edge = if ink { sc.min(2) } else { 0 };
                        for oy in -edge..sc + edge {
                            for ox in -edge..sc + edge {
                                self.set(x + ox, y + oy, col);
                            }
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
                if let Some(c) = top.get(x, y) {
                    self.set(x, y, c.map(f64::from));
                }
            }
        }
    }

    /// A star of four points, `r` pixels to a point.
    pub(super) fn star(&mut self, c: P2, r: f64, turn: f64, col: V3) {
        let pts: Vec<P2> = (0..8)
            .map(|i| {
                let a = turn + TAU * f64::from(i) / 8.0;
                let q = if i % 2 == 0 { r } else { r * 0.3 };
                (c.0 + q * dmath::cos(a), c.1 + q * dmath::sin(a))
            })
            .collect();
        self.poly(&pts, col);
    }

    /// A small drop of water, its point up, `n` pixels wide (3 at the most), a light in the bigger ones.
    pub(super) fn tear(&mut self, p: P2, n: i64, col: V3) {
        if n < 3 {
            self.dot(p, n, col);
            return;
        }
        self.dot((p.0, p.1 + 1.0), 3, col);
        let (x, y) = (p.0.round() as i64, p.1.round() as i64);
        for oy in 1..=n - 2 {
            self.set(x, y - oy, col);
        }
        self.set(x - 1, y + 1, mix(col, [255.0; 3], 0.7));
    }

    /// The end of a rib: a cross of three pixels, white in the middle.
    fn plus(&mut self, p: P2) {
        let (x, y) = (p.0.round() as i64, p.1.round() as i64);
        for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            self.set(x + ox, y + oy, SILVER[1]);
        }
        self.set(x, y, TIP);
    }

    /// Lays it on the finished picture where `keep` says so.
    pub(super) fn lay_bytes(&self, img: &mut Img<u8>, keep: impl Fn(i64, i64) -> bool) {
        for y in self.y0.max(0)..self.y1.min(H as i64) {
            for x in self.x0.max(0)..self.x1.min(W as i64) {
                let i = y as usize * W + x as usize;
                if self.on[i] && keep(x, y) {
                    let c = self.px[i].map(|v| v.clamp(0.0, 255.0) as u8);
                    img.px_mut(x as usize, y as usize)[..3].copy_from_slice(&c);
                }
            }
        }
    }

    /// Lays it on the picture where `keep` says so.
    pub(super) fn lay(&self, arr: &mut Img<f32>, keep: impl Fn(i64, i64) -> bool) {
        for y in self.y0.max(0)..self.y1.min(H as i64) {
            for x in self.x0.max(0)..self.x1.min(W as i64) {
                let i = y as usize * W + x as usize;
                if self.on[i] && keep(x, y) {
                    arr.px_mut(x as usize, y as usize).copy_from_slice(&self.px[i]);
                }
            }
        }
    }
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

/// A sheet for the painter: how deep it lies, a round hole in it (a ball it must not cover), how solid it is.
pub(super) struct Layer {
    pub(super) z: f64,
    pub(super) sheet: Sheet,
    pub(super) hole: Option<(P2, f64)>,
    pub(super) solid: f64,
}

impl Layer {
    pub(super) fn new(z: f64, sheet: Sheet) -> Layer {
        Layer {
            z,
            sheet,
            hole: None,
            solid: 1.0,
        }
    }

    /// Whether this pixel of it is drawn.
    pub(super) fn keeps(&self, x: i64, y: i64) -> bool {
        outside(self.hole, x, y) && dither(x, y, self.solid)
    }
}

/// Whether a pixel is outside a round hole.
pub(super) fn outside(hole: Option<(P2, f64)>, x: i64, y: i64) -> bool {
    hole.is_none_or(|(c, r)| {
        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
        dx * dx + dy * dy > r * r
    })
}

/// A number from 0 up to 1 for a thing's number and a salt: the same in every frame.
pub(super) fn rnd(i: usize, salt: u64) -> f64 {
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xD1B5_4A32_D192_ED03);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

// ------------------------------------------------------------------ the canopy

/// Steps along a rib.
const STEPS: usize = 5;
/// How far the rim is drawn in between two rib tips.
const SCALLOP: f64 = 0.17;
/// Where the light comes from: up, from the left, towards us.
const SUN: V3 = [-0.52, 0.72, 0.46];

/// An umbrella's canopy in the world.
#[derive(Clone, Debug)]
pub(super) struct Canopy {
    /// Its top, and the way it points (from the handle out).
    pub(super) apex: V3,
    pub(super) axis: V3,
    /// Its radius when open.
    pub(super) r: f64,
    /// 0 furled, 1 open, 2 blown inside out.
    pub(super) open: f64,
    /// How far it is turned round its shaft.
    pub(super) spin: f64,
    /// Its loaded panels.
    pub(super) red: i64,
    /// A dented panel (the way of the blow from the middle, round the shaft) and how deep.
    pub(super) dent: Option<(f64, f64)>,
    /// Its shaft's other end, for one that is not the fighter's own.
    pub(super) shaft: Option<V3>,
    /// Its cloth is crimson but for its rim (a petal of ONE DROP's flower).
    pub(super) heart_red: bool,
    /// How many of its panels are gone, their ribs bare.
    pub(super) torn: usize,
}

impl Canopy {
    pub(super) fn new(apex: V3, axis: V3, r: f64) -> Canopy {
        Canopy {
            apex,
            axis: unit(axis),
            r,
            open: 1.0,
            spin: 0.0,
            red: 0,
            dent: None,
            shaft: None,
            heart_red: false,
            torn: 0,
        }
    }

    /// A rib's shape: at each step how far out from the shaft and how far back from the top, in radii.
    fn rib(&self) -> [(f64, f64); STEPS + 1] {
        // a rib's length for a radius of 1
        const LONG: f64 = 1.1;
        let mut out = [(0.0, 0.0); STEPS + 1];
        for i in 0..STEPS {
            let u = (i as f64 + 0.5) / STEPS as f64;
            let (shut, open, blown) = (5.0, 90.0 - 44.0 * u, 88.0 + 52.0 * u);
            let a = if self.open <= 1.0 {
                lerp(shut, open, self.open.max(0.0))
            } else {
                lerp(open, blown, (self.open - 1.0).min(1.0))
            } * PI
                / 180.0;
            let d = LONG / STEPS as f64;
            out[i + 1] = (out[i].0 + d * dmath::sin(a), out[i].1 + d * dmath::cos(a));
        }
        out
    }

    /// Its rim's middle in the world.
    pub(super) fn heart(&self) -> V3 {
        sub(self.apex, mul(self.axis, self.rib()[STEPS].1 * self.r))
    }

    /// Two ways square to the shaft.
    fn square(&self) -> (V3, V3) {
        let up = if self.axis[1].abs() < 0.95 {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, 0.0, -1.0]
        };
        let a = unit(cross(up, self.axis));
        (a, cross(self.axis, a))
    }

    /// Draws it.
    pub(super) fn draw(&self, sh: &mut Sheet, cam: &Cam) {
        let rib = self.rib();
        let (ea, eb) = self.square();
        let place = |a: f64, q: (f64, f64)| -> V3 {
            let out = add(mul(ea, dmath::cos(a)), mul(eb, dmath::sin(a)));
            add(self.apex, add(mul(out, q.0 * self.r), mul(self.axis, -q.1 * self.r)))
        };
        let step = TAU / PANELS as f64;
        let ribs: Vec<Vec<V3>> = (0..=PANELS)
            .map(|i| {
                let a = self.spin + step * i as f64;
                rib.iter().map(|&q| place(a, q)).collect()
            })
            .collect();
        let (mid, ppu, _) = see(cam, self.apex);
        if ppu <= 0.0 {
            return;
        }
        // each panel in strips from the top to the rim, the far ones first
        struct Strip {
            z: f64,
            pts: Vec<P2>,
            col: V3,
            seams: [(P2, P2); 2],
            rim: Vec<P2>,
            tips: [P2; 2],
        }
        let mut strips = Vec::with_capacity(PANELS * STEPS);
        let sun = unit(SUN);
        let view = cam.pos;
        for i in 0..PANELS - self.torn {
            let mid_a = self.spin + step * (i as f64 + 0.5);
            let dent = self.dent.map_or(0.0, |(a, d)| {
                let off = (dmath::cos(mid_a - a) - 0.55).max(0.0) / 0.45;
                d * off
            });
            for j in 0..STEPS {
                let (a, b) = (&ribs[i], &ribs[i + 1]);
                let give = |w: V3, u: f64| sub(w, mul(self.axis, dent * self.r * dmath::sin(PI * u * 0.8)));
                let (u0, u1) = (j as f64 / STEPS as f64, (j as f64 + 1.0) / STEPS as f64);
                let (p00, p10) = (give(a[j], u0), give(b[j], u0));
                let (p01, p11) = (give(a[j + 1], u1), give(b[j + 1], u1));
                // the way the cloth faces: out of the umbrella
                let nn = cross(sub(p11, p00), sub(p10, p01));
                let nn = unit(
                    if dot(nn, self.axis) + 0.35 * dot(nn, sub(place(mid_a, rib[STEPS]), self.apex)) < 0.0 {
                        mul(nn, -1.0)
                    } else {
                        nn
                    },
                );
                let nn = if self.open > 1.35 && dot(nn, self.axis) < 0.0 {
                    mul(nn, -1.0)
                } else {
                    nn
                };
                let centre = mul(add(add(p00, p01), add(p10, p11)), 0.25);
                let outside = dot(nn, sub(view, centre)) > 0.0;
                let k = dot(if outside { nn } else { mul(nn, -1.0) }, sun);
                let tone = if k > 0.66 {
                    0
                } else if k > 0.22 {
                    1
                } else {
                    2
                };
                // blown inside out it is its lining that we see
                // a petal: ring by ring, darkest in the heart
                let petal = (self.heart_red && outside && j < STEPS - 1).then(|| [RED[2], RED[1], RED[0], RED[0]][j]);
                let cloth = if !outside || self.open > 1.3 {
                    LINING[i % 2]
                } else if (i as i64) < self.red {
                    RED
                } else if i % 2 == 0 {
                    BLUE
                } else {
                    WHITE
                };
                let s = |w: V3| see(cam, w).0;
                // the last strip ends in the scalloped rim
                let rim: Vec<P2> = if j == STEPS - 1 {
                    (0..=4)
                        .map(|q| {
                            let u = f64::from(q) / 4.0;
                            let w = add(mul(p01, 1.0 - u), mul(p11, u));
                            let pull = SCALLOP * 4.0 * u * (1.0 - u);
                            s(add(mul(w, 1.0 - pull), mul(self.apex, pull)))
                        })
                        .collect()
                } else {
                    vec![s(p01), s(p11)]
                };
                let mut pts = vec![s(p10), s(p00)];
                pts.extend(&rim);
                strips.push(Strip {
                    z: see(cam, centre).2,
                    pts,
                    col: petal.unwrap_or(cloth[tone]),
                    seams: [(s(p00), s(p01)), (s(p10), s(p11))],
                    rim: if j == STEPS - 1 { rim } else { Vec::new() },
                    tips: [s(p01), s(p11)],
                });
            }
        }
        // shut: the cloth is a roll round the shaft
        if self.open < 0.22 {
            if let Some(end) = self.shaft {
                self.stem(sh, cam, end);
            }
            let tip = see(cam, add(self.apex, mul(self.axis, 0.2 * self.r))).0;
            let hem = see(cam, sub(self.apex, mul(self.axis, 1.0 * self.r))).0;
            roll(
                sh,
                tip,
                hem,
                (0.17 + 0.5 * self.open) * self.r * ppu,
                self.red,
                self.spin,
            );
            return;
        }
        strips.sort_by(|a, b| b.z.total_cmp(&a.z));
        // seams a pixel wide on a small umbrella, two on a big one
        let big = self.r * ppu;
        let seam = if big > 52.0 { 2.0 } else { 1.0 };
        let toward = dot(self.axis, sub(view, self.apex)) > 0.0;
        let spike = add(self.apex, mul(self.axis, 0.2 * self.r));
        let ferrule = |sh: &mut Sheet| {
            let q = see(cam, spike).0;
            let w = if big > 40.0 { 3.0 } else { 2.0 };
            sh.seg(mid, q, w + 2.0, INK);
            sh.seg(mid, q, w, SILVER[1]);
            sh.dot(q, w as i64, SILVER[0]);
        };
        if let Some(end) = self.shaft
            && toward
        {
            self.stem(sh, cam, end);
        }
        if !toward {
            ferrule(sh);
        }
        // the ribs that have no cloth left: a little bent, each in its ink
        for (i, r) in ribs.iter().enumerate().take(PANELS).skip(PANELS - self.torn + 1) {
            let bend = |j: usize, w: V3| {
                let k = 0.07 * (i % 3) as f64 * (j * j) as f64 / (STEPS * STEPS) as f64;
                see(cam, sub(w, mul(self.axis, (k - 0.05) * self.r))).0
            };
            for (wide, col) in [(3.0, INK), (1.0, SILVER[0])] {
                for j in 0..STEPS {
                    sh.seg(bend(j, r[j]), bend(j + 1, r[j + 1]), wide, col);
                }
            }
            sh.plus(bend(STEPS, r[STEPS]));
        }
        for s in &strips {
            sh.poly(&s.pts, s.col);
            // a panel seen almost from the side is all seam otherwise
            let wide = dmath::hypot(s.tips[1].0 - s.tips[0].0, s.tips[1].1 - s.tips[0].1);
            for &(a, b) in s.seams.iter().take(if wide < 3.0 { 1 } else { 2 }) {
                sh.seg(a, b, seam, INK);
            }
            for w in s.rim.windows(2) {
                sh.seg(w[0], w[1], seam, INK);
            }
            if !s.rim.is_empty() && self.open > 0.35 {
                for &q in &s.tips {
                    sh.plus(q);
                }
            }
        }
        // from inside you see the ribs and the shaft
        if !toward {
            for r in ribs.iter().take(PANELS) {
                for w in r.windows(2) {
                    sh.seg(see(cam, w[0]).0, see(cam, w[1]).0, 1.0, SILVER[1]);
                }
            }
        }
        if let Some(end) = self.shaft
            && !toward
        {
            self.stem(sh, cam, end);
        }
        if toward {
            ferrule(sh);
            sh.dot(mid, if big > 40.0 { 5 } else { 3 }, INK);
            sh.dot(mid, if big > 40.0 { 3 } else { 1 }, SILVER[0]);
        }
    }
}

/// A rolled-up cloth from its `tip` to its `hem`, `half` pixels to a side there: striped slantwise, with its ink.
fn roll(sh: &mut Sheet, tip: P2, hem: P2, half: f64, red: i64, spin: f64) {
    let (dx, dy) = (hem.0 - tip.0, hem.1 - tip.1);
    let n = dmath::hypot(dx, dy).max(1.0);
    let (ux, uy) = (dx / n, dy / n);
    // the side the light falls on: up
    let (nx, ny) = if ux >= 0.0 { (uy, -ux) } else { (-uy, ux) };
    let half = half.max(2.5);
    let at = |u: f64, v: f64| (tip.0 + dx * u + nx * half * v, tip.1 + dy * u + ny * half * v);
    let shape = |g: f64| {
        let w = 1.0 + g / half;
        vec![
            at(-g / n, 0.16 * w),
            at(1.0, w),
            at(1.0 + 0.09, 0.5 * w),
            at(1.0, 0.1),
            at(1.0 + 0.09, -0.5 * w),
            at(1.0, -w),
            at(-g / n, -0.16 * w),
        ]
    };
    sh.poly(&shape(1.4), INK);
    let turn = (spin / (TAU / PANELS as f64)).round();
    sh.fill(&shape(0.0), |x, y| {
        let (px, py) = (x - tip.0, y - tip.1);
        let u = (px * ux + py * uy) / n;
        let v = (px * nx + py * ny) / half;
        let i = ((u * n / 5.5 + v * 0.8 + 8.0 + turn).floor() as i64).rem_euclid(PANELS as i64);
        let cloth = if i < red {
            RED
        } else if i % 2 == 0 {
            BLUE
        } else {
            WHITE
        };
        Some(
            cloth[if v > 0.25 {
                0
            } else if v > -0.4 {
                1
            } else {
                2
            }],
        )
    });
    sh.dot(tip, 3, SILVER[0]);
}

impl Canopy {
    /// Its shaft down to the crook at `end`.
    fn stem(&self, sh: &mut Sheet, cam: &Cam, end: V3) {
        let ((a, ppu, _), (b, ..)) = (see(cam, self.apex), see(cam, end));
        let w = (0.1 * ppu).round().max(3.0);
        // the crook: half a ring at the end, turned to the light
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dmath::hypot(dx, dy).max(1.0);
        let (ux, uy) = (dx / n, dy / n);
        let r = 0.17 * ppu;
        let side = if ux >= 0.0 { (uy, -ux) } else { (-uy, ux) };
        let o = (b.0 + side.0 * r, b.1 + side.1 * r);
        let at = |a: f64| {
            let (s, c) = (dmath::sin(a), dmath::cos(a));
            (o.0 - side.0 * r * c + ux * r * s, o.1 - side.1 * r * c + uy * r * s)
        };
        for (wide, col) in [(w + 2.0, INK), (w, SILVER[1]), ((w - 2.0).max(1.0), SILVER[0])] {
            for i in 0..8 {
                sh.seg(at(PI * f64::from(i) / 8.0), at(PI * f64::from(i + 1) / 8.0), wide, col);
            }
        }
        pole(sh, a, b, w);
    }
}

/// A silver tube from `a` to `b`, `w` pixels wide with its ink: lit along one side, dark along the other, ringed.
pub(super) fn pole(sh: &mut Sheet, a: P2, b: P2, w: f64) {
    let d = (b.0 - a.0, b.1 - a.1);
    let n = dmath::hypot(d.0, d.1);
    if n < 1.0 {
        return;
    }
    let (ux, uy) = (d.0 / n, d.1 / n);
    // the side the light falls on: up
    let (nx, ny) = if ux >= 0.0 { (uy, -ux) } else { (-uy, ux) };
    let side = |q: P2, k: f64| (q.0 + nx * k, q.1 + ny * k);
    let h = w / 2.0;
    sh.poly(
        &[side(a, h + 1.0), side(b, h + 1.0), side(b, -h - 1.0), side(a, -h - 1.0)],
        INK,
    );
    sh.poly(&[side(a, h), side(b, h), side(b, -h), side(a, -h)], SILVER[1]);
    sh.poly(&[side(a, h), side(b, h), side(b, h * 0.2), side(a, h * 0.2)], SILVER[0]);
    sh.poly(
        &[side(a, -h * 0.5), side(b, -h * 0.5), side(b, -h), side(a, -h)],
        SILVER[2],
    );
    // the joints of a tube that slides out of itself
    let mut at = 14.0;
    while at < n - 6.0 {
        let q = (a.0 + ux * at, a.1 + uy * at);
        let q2 = (q.0 + ux * 2.0, q.1 + uy * 2.0);
        sh.poly(
            &[
                side(q, h + 1.0),
                side(q2, h + 1.0),
                side(q2, -h - 1.0),
                side(q, -h - 1.0),
            ],
            SILVER[0],
        );
        at += 17.0;
    }
}

// ------------------------------------------------------------------ the flute

/// The model's own measurements (`scripts/models/bass_flute_model.py` prints them): its half length, the tube's
/// distance from its middle (the short leg is on the other side).
pub(super) const HALF: f64 = 0.978;
const TUBE_Y: f64 = 0.118;
/// How big it is out of its ball: its model's radius in units.
pub(super) const LONG: f64 = 1.16;
/// The degrees between two of its sprites.
const TURN: f64 = 3.0;

/// A sprite's radius in pixels, its turn and whether it is mirrored.
type Which = (u32, i64, bool);

/// The flute's sprites drawn so far, and the mirrored model.
#[derive(Default)]
pub(super) struct Sprites {
    made: Mutex<BTreeMap<Which, Arc<Img<u8>>>>,
    mirrored: Option<Mesh>,
}

impl std::fmt::Debug for Sprites {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Sprites({})", self.mirrored.is_some())
    }
}

impl Sprites {
    /// The sprites of the model `m`.
    pub(super) fn of(m: &Mesh) -> Sprites {
        let mut flip = m.clone();
        for f in &mut flip.faces {
            for p in &mut f.p {
                p[1] = -p[1];
            }
            f.p.reverse();
            f.n[1] = -f.n[1];
        }
        Sprites {
            made: Mutex::default(),
            mirrored: Some(flip),
        }
    }

    fn get(&self, m: &Mesh, r: u32, deg: f64, mirror: bool) -> Arc<Img<u8>> {
        let step = (deg / TURN).round() as i64;
        let step = step.rem_euclid((360.0 / TURN) as i64);
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        Arc::clone(made.entry((r, step, mirror)).or_insert_with(|| {
            let m = if mirror { self.mirrored.as_ref().unwrap_or(m) } else { m };
            Arc::new(render_sprite(m, r, 0.0, step as f64 * TURN))
        }))
    }
}

/// The flute as it is held: a silver shaft with a J, bigger than the ball.
#[derive(Clone, Copy, Debug)]
pub(super) struct Flute {
    /// The middle of the model on the picture, and its radius in pixels.
    pub(super) c: P2,
    pub(super) r: f64,
    /// The way its foot points on the picture: an angle, up the picture for a quarter turn.
    pub(super) foot: f64,
    /// Whether the short leg is on the other side.
    pub(super) mirror: bool,
    /// How much of the furled cloth is round it: 0 none.
    pub(super) cloth: f64,
    pub(super) red: i64,
    /// Where a shaft slid out of itself comes from, behind its foot.
    pub(super) pole: Option<P2>,
}

impl Flute {
    /// A place on it: `u` along it (its foot at +[`HALF`], the J at -[`HALF`]), `v` across it (the tube's side is
    /// positive), in the model's radii.
    pub(super) fn at(&self, u: f64, v: f64) -> P2 {
        let v = if self.mirror { -v } else { v };
        let (s, c) = (dmath::sin(self.foot), dmath::cos(self.foot));
        // the picture's y runs down
        (self.c.0 + self.r * (u * c - v * s), self.c.1 - self.r * (u * s + v * c))
    }

    /// Its foot's end.
    pub(super) fn foot_end(&self) -> P2 {
        self.at(HALF, TUBE_Y)
    }

    /// The same flute moved so that its tube's line passes through `q` at `u` along it.
    pub(super) fn through(mut self, q: P2, u: f64) -> Flute {
        let p = self.at(u, TUBE_Y);
        self.c = (self.c.0 + q.0 - p.0, self.c.1 + q.1 - p.1);
        self
    }

    /// Draws it with the model `m`.
    pub(super) fn draw(&self, sh: &mut Sheet, sprites: &Sprites, m: &Mesh) {
        if let Some(from) = self.pole {
            pole(sh, from, self.foot_end(), (0.16 * self.r).round().max(4.0));
        }
        let r = self.r.round().clamp(8.0, f64::from(MAX_RADIUS)) as u32;
        let spr = sprites.get(m, r, self.foot * 180.0 / PI, self.mirror);
        sh.stamp(&spr, self.c, 1.14);
        if self.cloth > 0.02 {
            self.furled(sh);
        }
    }

    /// The cloth rolled round the shaft: a long striped cone, narrow at the tip, its hem hanging loose.
    fn furled(&self, sh: &mut Sheet) {
        let k = self.cloth.min(1.0);
        let (tip, hem) = (HALF + 0.04, lerp(HALF, 0.02, k));
        let wide = |u: f64| lerp(0.05, 0.155, (tip - u) / (tip - hem).max(1e-6));
        let edge = |v: f64| -> Vec<P2> {
            (0..=6)
                .map(|i| {
                    let u = lerp(tip, hem, f64::from(i) / 6.0);
                    self.at(u, TUBE_Y + v * wide(u))
                })
                .collect()
        };
        let mut pts = edge(1.0);
        // the hem's points
        for (i, v) in [0.66, 0.33, 0.0, -0.33, -0.66].iter().enumerate() {
            let u = if i % 2 == 0 { hem - 0.07 } else { hem + 0.02 };
            pts.push(self.at(u, TUBE_Y + v * wide(hem)));
        }
        let mut back = edge(-1.0);
        back.reverse();
        pts.extend(back);
        let (s, c) = (dmath::sin(self.foot), dmath::cos(self.foot));
        let red = self.red;
        let lit = if self.mirror { -1.0 } else { 1.0 };
        let me = *self;
        sh.fill(&pts, |x, y| {
            // back to the model's own place: which stripe of the roll this is
            let (dx, dy) = ((x - me.c.0) / me.r, -(y - me.c.1) / me.r);
            let u = dx * c + dy * s;
            let v = (-dx * s + dy * c) * lit - TUBE_Y;
            let q = v / wide(u).max(1e-6);
            let i = ((tip - u) * 6.6 + q * 0.62 + 8.0).floor() as i64;
            let cloth = if (i.rem_euclid(8)) < red {
                RED
            } else if i % 2 == 0 {
                BLUE
            } else {
                WHITE
            };
            // rounded: light above, dark below, whichever way it is turned
            let up = q * lit * c + if c.abs() < 0.3 { -q * lit * s } else { 0.0 };
            Some(
                cloth[if up > 0.3 {
                    0
                } else if up > -0.45 {
                    1
                } else {
                    2
                }],
            )
        });
        sh.seg(self.at(tip, TUBE_Y), self.at(tip + 0.1, TUBE_Y), 2.0, SILVER[0]);
    }
}

/// How far a point `d` along the floor way `dir` from the world point `w` is from it on the picture.
pub(super) fn ahead(cam: &Cam, w: V3, dir: V3, d: f64) -> P2 {
    see(cam, add(w, mul(dir, d))).0
}

// ------------------------------------------------------------------ the hat

/// The bowler hat, seen from a little above: ink, its lit side, the felt, the cobalt band.
const HAT: [&str; 13] = [
    "........########........",
    "......##aaaaabbb##......",
    ".....#aaabbbbbbbbb#.....",
    ".....#aabbbbbbbbbb#.....",
    "....#aabbbbbbbbbbbb#....",
    "....#abbbbbbbbbbbbb#....",
    "....#accccccccccccd#....",
    "....#cccccccccccccd#....",
    ".##.#cccccccccccccd#.##.",
    "#aa##bbbbbbbbbbbbbb##bb#",
    "#aaabbbbbbbbbbbbbbbbbbb#",
    ".##bbbbbbbbbbbbbbbbbb##.",
    "...##################...",
];

/// The hat's colours by letter.
fn felt(letter: u8, edge: V3) -> Option<V3> {
    Some(match letter {
        b'#' => edge,
        b'a' => [104.0, 116.0, 170.0],
        b'b' => [48.0, 54.0, 96.0],
        b'c' => [0.0, 96.0, 240.0],
        b'd' => [0.0, 60.0, 170.0],
        _ => return None,
    })
}

/// The hat adrift in the air, twice its size, its brim's middle at `at`: level, or down to the left (`tilt` -1) or to
/// the right (1), as a leaf goes, its pixels square all the while.
fn adrift(sh: &mut Sheet, at: P2, tilt: i64, edge: V3) {
    let (x0, y0) = (at.0.round() as i64 - 24, at.1.round() as i64 - 21);
    for (v, row) in HAT.iter().enumerate() {
        for (u, &letter) in row.as_bytes().iter().enumerate() {
            let Some(col) = felt(letter, edge) else { continue };
            let sink = tilt * (u as i64 - 12).div_euclid(3);
            // the crown leans with the brim
            let lean = tilt * (9 - v as i64).div_euclid(4);
            let (x, y) = (x0 + 2 * (u as i64 + lean), y0 + 2 * v as i64 + 2 * sink);
            for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                sh.set(x + ox, y + oy, col);
            }
        }
    }
}

/// Draws the hat, its brim's middle at `at`, turned by `turn`, `k` times its size (twice its size: [`adrift`]).
pub(super) fn hat(sh: &mut Sheet, at: P2, turn: f64, k: f64, edge: V3) {
    if k > 1.5 {
        adrift(
            sh,
            at,
            if turn > 0.17 {
                1
            } else if turn < -0.17 {
                -1
            } else {
                0
            },
            edge,
        );
        return;
    }
    let (w, h) = (24.0, 13.0);
    let (s, c) = (dmath::sin(turn), dmath::cos(turn));
    let reach = (17.0 * k).ceil() as i64;
    // the middle of the hat, about which it turns
    let mid = (at.0 + 5.0 * k * s, at.1 - 5.0 * k * c);
    for oy in -reach..=reach {
        for ox in -reach..=reach {
            let (x, y) = (mid.0.round() + ox as f64, mid.1.round() + oy as f64);
            let (dx, dy) = ((x - mid.0.round()) / k, (y - mid.1.round()) / k);
            let (u, v) = (dx * c + dy * s + w / 2.0, -dx * s + dy * c + h / 2.0);
            if u < 0.0 || v < 0.0 || u >= w || v >= h {
                continue;
            }
            if let Some(col) = felt(HAT[v as usize].as_bytes()[u as usize], edge) {
                sh.set(x as i64, y as i64, col);
            }
        }
    }
}

/// The ball's middle on the picture and its radius in pixels, as the ring draws it (`PictureCtx::draw_ball`).
pub(super) fn ball_at(cam: &Cam, st: &bf_picture::ring::state::BallState) -> (P2, f64, f64) {
    let h = R + st.lift;
    let (s, ppu, z) = see(cam, to_world(st.p[0], st.p[1], h));
    let rp = R * ppu * st.scale;
    let sy = st.sy.unwrap_or(1.0);
    ((s.0, s.1 + rp * (1.0 - sy)), rp, z)
}

//! A small low-poly solid drawn into a box of hard pixels: triangles with a depth, one flat tone a face, a dark line where one
//! part ends before another and an ink line round the whole. It has its own straight projection (no perspective) with the fight
//! camera's slope: a thing as small as a boat looks the same through both, and it never swims while it turns.
//!
//! Its axes: `[right, toward us, up]` in ring units, from the point of the floor it stands on.

use bf_core::dmath as dm;

use super::INK;
use super::canvas::{Canvas, P2, Rgb, mix};

/// A point of a solid: right on the picture, toward us, up.
pub(super) type V3 = [f64; 3];

/// Pixels of one ring unit to the right, toward us and up, at scale 1 (the fight camera looks down at 58 degrees; a ball of
/// 0.6 units is 21.6 pixels).
pub(super) const KX: f64 = 36.0;
pub(super) const KY: f64 = 30.5;
pub(super) const KZ: f64 = 19.1;
/// How near a point is to the camera, by its place toward us and its height.
const NEAR_Y: f64 = 0.530;
const NEAR_Z: f64 = 0.848;
/// Where the light comes from: the left, a little behind, mostly above.
const LIGHT: V3 = [-0.449, -0.249, 0.858];

/// How near to the camera a point is (units along the line of sight).
pub(super) fn nearness(p: V3) -> f64 {
    p[1] * NEAR_Y + p[2] * NEAR_Z
}

#[derive(Clone, Copy)]
struct Dot {
    col: Rgb,
    near: f64,
    /// Which part it belongs to.
    part: u8,
}

/// The solid while it is built.
pub(super) struct Solid {
    /// The floor point it stands on, and its scale.
    at: P2,
    s: f64,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    px: Vec<Option<Dot>>,
}

impl Solid {
    /// An empty one on the floor point `at`, scale `s`, in a box of half-width `rx`, `up` pixels above it and `down` below.
    pub fn new(at: P2, s: f64, rx: i32, up: i32, down: i32) -> Solid {
        let (w, h) = (2 * rx + 1, up + down + 1);
        Solid {
            at,
            s,
            x0: at.0.round() as i32 - rx,
            y0: at.1.round() as i32 - up,
            w,
            h,
            px: vec![None; (w * h) as usize],
        }
    }

    /// Where a point is on the picture.
    pub fn place(&self, p: V3) -> P2 {
        (
            self.at.0 + self.s * KX * p[0],
            self.at.1 + self.s * (KY * p[1] - KZ * p[2]),
        )
    }

    /// One pixel, if nothing nearer is there.
    fn dot(&mut self, x: i32, y: i32, d: Dot) {
        let (i, j) = (x - self.x0, y - self.y0);
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return;
        }
        let was = &mut self.px[(j * self.w + i) as usize];
        if was.is_none_or(|w| d.near > w.near) {
            *was = Some(d);
        }
    }

    /// A triangle in one colour, part `part`; `ahead` moves it that much nearer.
    fn tri(&mut self, p: [V3; 3], col: Rgb, part: u8, ahead: f64) {
        let q = p.map(|v| self.place(v));
        let n = p.map(|v| nearness(v) + ahead);
        let area = (q[1].1 - q[2].1) * (q[0].0 - q[2].0) + (q[2].0 - q[1].0) * (q[0].1 - q[2].1);
        if area.abs() < 1e-6 {
            return;
        }
        let of = |f: fn(f64, f64) -> f64, g: fn(&P2) -> f64| q.iter().map(g).fold(g(&q[0]), f);
        let (xa, xb) = (
            of(f64::min, |v| v.0).floor() as i32,
            of(f64::max, |v| v.0).ceil() as i32,
        );
        let (ya, yb) = (
            of(f64::min, |v| v.1).floor() as i32,
            of(f64::max, |v| v.1).ceil() as i32,
        );
        for y in ya.max(self.y0)..=yb.min(self.y0 + self.h - 1) {
            for x in xa.max(self.x0)..=xb.min(self.x0 + self.w - 1) {
                let (fx, fy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
                let u = ((q[1].1 - q[2].1) * (fx - q[2].0) + (q[2].0 - q[1].0) * (fy - q[2].1)) / area;
                let v = ((q[2].1 - q[0].1) * (fx - q[2].0) + (q[0].0 - q[2].0) * (fy - q[2].1)) / area;
                let w = 1.0 - u - v;
                if u >= -1e-3 && v >= -1e-3 && w >= -1e-3 {
                    let near = u * n[0] + v * n[1] + w * n[2];
                    self.dot(x, y, Dot { col, near, part });
                }
            }
        }
    }

    /// A flat face in one colour.
    pub fn face(&mut self, p: &[V3], col: Rgb, part: u8) {
        self.face_ahead(p, col, part, 0.0);
    }

    /// A flat face, `ahead` units nearer than it is (what lies on another face).
    pub fn face_ahead(&mut self, p: &[V3], col: Rgb, part: u8, ahead: f64) {
        for i in 1..p.len().saturating_sub(1) {
            self.tri([p[0], p[i], p[i + 1]], col, part, ahead);
        }
    }

    /// A flat face lit by its slope: `ramp` from dark to light.
    pub fn lit(&mut self, p: &[V3], ramp: &[Rgb], part: u8) {
        self.face(p, tone(p, ramp), part);
    }

    /// A tube round the line from `a` to `b` with the radii `ra` and `rb` across it (round for the eye: its cross-section is
    /// taken in the picture's right and the direction square to both). `cap` closes its end at `b`.
    pub fn tube(&mut self, a: V3, b: V3, [ra, rb]: [f64; 2], ramp: &[Rgb], cap: Option<Rgb>, part: u8) {
        const N: usize = 12;
        let ring = |c: V3, r: f64| -> [V3; N] {
            let (u, v) = across(a, b);
            std::array::from_fn(|i| {
                let t = dm::TAU * i as f64 / N as f64;
                let (x, y) = (r * dm::cos(t), r * dm::sin(t));
                std::array::from_fn(|k| c[k] + u[k] * x + v[k] * y)
            })
        };
        let (p, q) = (ring(a, ra), ring(b, rb));
        for i in 0..N {
            let j = (i + 1) % N;
            self.lit(&[p[i], p[j], q[j], q[i]], ramp, part);
        }
        if let Some(c) = cap {
            self.face(&q, c, part);
        }
    }

    /// A small round spot of `r` pixels at `p`, `ahead` nearer than the point (a stud, a lamp).
    pub fn spot(&mut self, p: V3, r: f64, col: Rgb, part: u8, ahead: f64) {
        let c = self.place(p);
        let near = nearness(p) + ahead;
        for y in (c.1 - r).floor() as i32..=(c.1 + r).ceil() as i32 {
            for x in (c.0 - r).floor() as i32..=(c.0 + r).ceil() as i32 {
                let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
                if dx * dx + dy * dy <= r * r {
                    self.dot(x, y, Dot { col, near, part });
                }
            }
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<Dot> {
        let (i, j) = (x - self.x0, y - self.y0);
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return None;
        }
        self.px[(j * self.w + i) as usize]
    }

    /// The finished picture in two layers: what `before` says no to (by nearness and part), and what it says yes to. Every
    /// outline pixel goes with the pixel it runs round.
    pub fn finish(&self, before: impl Fn(f64, u8) -> bool) -> (Canvas, Canvas) {
        let new = || Canvas::new(self.x0, self.y0, self.w, self.h);
        let (mut back, mut front) = (new(), new());
        for y in self.y0..self.y0 + self.h {
            for x in self.x0..self.x0 + self.w {
                let round = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(i, j)| self.at(x + i, y + j));
                let (col, d) = if let Some(d) = self.at(x, y) {
                    // a line on the farther of two parts
                    let edge = round.iter().flatten().any(|n| n.part != d.part && n.near > d.near);
                    (if edge { mix(d.col, INK, 0.62) } else { d.col }, d)
                } else if let Some(d) = round.iter().flatten().max_by(|a, b| a.near.total_cmp(&b.near)) {
                    (INK, *d)
                } else {
                    continue;
                };
                if before(d.near, d.part) {
                    front.put(x, y, col);
                } else {
                    back.put(x, y, col);
                }
            }
        }
        (back, front)
    }
}

/// Two directions square to the line from `a` to `b` and to each other.
fn across(a: V3, b: V3) -> (V3, V3) {
    let d = unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let help = if d[0].abs() < 0.8 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(d, help));
    (u, cross(d, u))
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: V3) -> V3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-9);
    a.map(|v| v / l)
}

/// The tone of a flat face from `ramp` (dark to light), by how it lies to the light.
pub(super) fn tone(p: &[V3], ramp: &[Rgb]) -> Rgb {
    let d = |i: usize| [p[i][0] - p[0][0], p[i][1] - p[0][1], p[i][2] - p[0][2]];
    let mut n = unit(cross(d(1), d(2)));
    if nearness(n) < 0.0 {
        n = n.map(|v| -v);
    }
    let lit = n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2];
    let top = ramp.len() as f64 - 1.0;
    ramp[((lit + 0.35) / 1.35 * top).round().clamp(0.0, top) as usize]
}

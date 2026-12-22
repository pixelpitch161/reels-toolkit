//! The small painter that draws ALTO CLARINET's seats: low-poly models in the game's camera, each side one flat colour,
//! with hard-banded chrome, a depth buffer of their own and a dark ink line round every seat and where one part of it
//! stands in front of another. The ring's own sprites only turn about two axes and fit in a ball; a chair has to swing,
//! tumble, fold and open at any size, in front of and behind the balls.
//!
//! A frame's seats are drawn once into a [`Sheet`] ([`Sheet::draw`]) and then laid on the picture ([`Sheet::lay`]) pixel by
//! pixel against its depth, so a ball sits in a chair and a leg passes in front of it.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::raster::Frame;

/// The outline's ink.
pub const INK: V3 = [14.0, 8.0, 24.0];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` made one long (`a` itself when it has no length).
pub fn unit(a: V3) -> V3 {
    let n = len(a);
    if n > 1e-12 { mul(a, 1.0 / n) } else { a }
}

pub fn lerp(a: V3, b: V3, u: f64) -> V3 {
    add(a, mul(sub(b, a), u))
}

/// A turn (a unit quaternion: w, x, y, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn([f64; 4]);

impl Turn {
    /// `deg` degrees about `axis`.
    pub fn about(axis: V3, deg: f64) -> Turn {
        let h = deg * dmath::PI / 360.0;
        let (a, s) = (unit(axis), dmath::sin(h));
        Turn([dmath::cos(h), a[0] * s, a[1] * s, a[2] * s])
    }

    /// About the upright, so that the model's front (+z) faces the world's `way` (its height left out).
    pub fn facing(way: V3) -> Turn {
        Turn::about([0.0, 1.0, 0.0], dmath::atan2(way[0], way[2]) * 180.0 / dmath::PI)
    }

    /// The turn that takes the model's three axes to `x`, `y`, `z` (at right angles, one long, right-handed).
    pub fn axes(x: V3, y: V3, z: V3) -> Turn {
        let t = x[0] + y[1] + z[2];
        let q = if t > 0.0 {
            let s = (t + 1.0).sqrt() * 2.0;
            [0.25 * s, (y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s]
        } else if x[0] > y[1] && x[0] > z[2] {
            let s = (1.0 + x[0] - y[1] - z[2]).sqrt() * 2.0;
            [(y[2] - z[1]) / s, 0.25 * s, (y[0] + x[1]) / s, (z[0] + x[2]) / s]
        } else if y[1] > z[2] {
            let s = (1.0 + y[1] - x[0] - z[2]).sqrt() * 2.0;
            [(z[0] - x[2]) / s, (y[0] + x[1]) / s, 0.25 * s, (z[1] + y[2]) / s]
        } else {
            let s = (1.0 + z[2] - x[0] - y[1]).sqrt() * 2.0;
            [(x[1] - y[0]) / s, (z[0] + x[2]) / s, (z[1] + y[2]) / s, 0.25 * s]
        };
        Turn(q)
    }

    /// `self` after `first`.
    pub fn after(self, first: Turn) -> Turn {
        let ([a, b, c, d], [e, f, g, h]) = (self.0, first.0);
        Turn([
            a * e - b * f - c * g - d * h,
            a * f + b * e + c * h - d * g,
            a * g - b * h + c * e + d * f,
            a * h + b * g - c * f + d * e,
        ])
    }

    /// From `self` (`u` 0) to `to` (`u` 1), the short way.
    pub fn toward(self, to: Turn, u: f64) -> Turn {
        let (a, mut b) = (self.0, to.0);
        let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
        if d < 0.0 {
            b = b.map(|x| -x);
            d = -d;
        }
        let (ka, kb) = if d > 0.9995 {
            (1.0 - u, u)
        } else {
            let th = dmath::acos(d.min(1.0));
            let s = dmath::sin(th);
            (dmath::sin((1.0 - u) * th) / s, dmath::sin(u * th) / s)
        };
        let q: [f64; 4] = std::array::from_fn(|i| a[i] * ka + b[i] * kb);
        let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
        Turn(q.map(|x| x / n))
    }

    /// Where it takes `p`.
    pub fn of(self, p: V3) -> V3 {
        let [w, x, y, z] = self.0;
        let q = [x, y, z];
        let t = mul(cross(q, p), 2.0);
        add(add(p, mul(t, w)), cross(q, t))
    }
}

/// Where a model stands: its own point `about` goes to `at` in the world, turned and scaled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub at: V3,
    pub about: V3,
    pub turn: Turn,
    pub scale: f64,
}

impl Pose {
    pub fn new(at: V3, turn: Turn, scale: f64) -> Pose {
        Pose {
            at,
            about: [0.0; 3],
            turn,
            scale,
        }
    }

    /// The same, turning about the model's own point `about`, which stands at `at`.
    pub fn pivot(self, about: V3) -> Pose {
        Pose { about, ..self }
    }

    /// Where the model's point `p` is in the world.
    pub fn of(&self, p: V3) -> V3 {
        add(self.at, mul(self.turn.of(sub(p, self.about)), self.scale))
    }

    /// From `self` (`u` 0) to `to` (`u` 1): the model's middle `mid` goes in a straight line while it turns.
    pub fn toward(&self, to: &Pose, u: f64, mid: V3) -> Pose {
        Pose {
            at: lerp(self.of(mid), to.of(mid), u),
            about: mid,
            turn: self.turn.toward(to.turn, u),
            scale: self.scale + (to.scale - self.scale) * u,
        }
    }
}

/// What a side is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Leather, lacquer: lit in six steps, with a hard shine.
    Gloss,
    /// Cloth, wood, rubber: lit in six steps.
    Matte,
    /// Chrome: hard bands of what it mirrors.
    Chrome,
    /// Its own colour whatever the light.
    Flat,
}

/// One flat side: up to [`Face::MAX`] corners.
#[derive(Clone, Debug)]
struct Face {
    p: Vec<V3>,
    col: V3,
    kind: Kind,
    /// Seen from behind too.
    two: bool,
}

/// A model: its sides.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    faces: Vec<Face>,
}

impl Mesh {
    pub fn new() -> Mesh {
        Mesh::default()
    }

    /// A flat side; seen from behind too when `two`.
    pub fn face(&mut self, p: &[V3], col: V3, kind: Kind, two: bool) {
        self.faces.push(Face {
            p: p.to_vec(),
            col,
            kind,
            two,
        });
    }

    /// A box: its middle, and half its three edges.
    pub fn block(&mut self, c: V3, ax: V3, ay: V3, az: V3, col: V3, kind: Kind) {
        // the edges' own handedness, so that every side faces out whichever way they were given
        let right = dot(cross(ax, ay), az) >= 0.0;
        for (a, b, d) in [(ax, ay, az), (ay, az, ax), (az, ax, ay)] {
            for s in [1.0, -1.0] {
                let q = add(c, mul(d, s));
                let mut p = [
                    add(add(q, a), b),
                    add(sub(q, a), b),
                    sub(sub(q, a), b),
                    sub(add(q, a), b),
                ];
                if (s < 0.0) == right {
                    p.reverse();
                }
                self.face(&p, col, kind, false);
            }
        }
    }

    /// A box along the axes: its middle and its size.
    pub fn brick(&mut self, c: V3, size: V3, col: V3, kind: Kind) {
        let h = mul(size, 0.5);
        self.block(c, [h[0], 0.0, 0.0], [0.0, h[1], 0.0], [0.0, 0.0, h[2]], col, kind);
    }

    /// A cushion: a box with its long edges cut.
    pub fn cushion(&mut self, c: V3, ax: V3, ay: V3, az: V3, cut: f64, col: V3) {
        let shorter = |a: V3| {
            let n = len(a);
            mul(a, ((n - cut) / n).max(0.05))
        };
        self.block(c, ax, shorter(ay), az, col, Kind::Gloss);
        self.block(c, shorter(ax), ay, shorter(az), col, Kind::Gloss);
    }

    /// A tube of radius `r` through `pts`, `n`-sided.
    pub fn tube(&mut self, pts: &[V3], r: f64, col: V3, kind: Kind, n: usize) {
        let mut rings: Vec<Vec<V3>> = Vec::with_capacity(pts.len());
        let mut side: Option<V3> = None;
        for i in 0..pts.len() {
            let d = unit(sub(pts[(i + 1).min(pts.len() - 1)], pts[i.saturating_sub(1)]));
            let s = match side {
                None => {
                    let a = if d[1].abs() < 0.9 {
                        [0.0, 1.0, 0.0]
                    } else {
                        [1.0, 0.0, 0.0]
                    };
                    unit(cross(d, a))
                }
                Some(s) => unit(sub(s, mul(d, dot(s, d)))),
            };
            side = Some(s);
            let b = cross(d, s);
            rings.push(
                (0..n)
                    .map(|k| {
                        let a = dmath::TAU * (k as f64 + 0.5) / n as f64;
                        add(pts[i], add(mul(s, r * dmath::cos(a)), mul(b, r * dmath::sin(a))))
                    })
                    .collect(),
            );
        }
        for w in rings.windows(2) {
            for k in 0..n {
                let j = (k + 1) % n;
                self.face(&[w[0][k], w[0][j], w[1][j], w[1][k]], col, kind, true);
            }
        }
        for ring in [rings.first(), rings.last()].into_iter().flatten() {
            self.face(ring, col, kind, true);
        }
    }

    /// Half a ball of radius `r` standing out of `c` toward `up`, flattened to `tall` of its height, in `n` flat facets a
    /// ring: a bulge (or, seen from the other side, a dent).
    #[allow(clippy::too_many_arguments)]
    pub fn dome(&mut self, c: V3, up: V3, r: f64, tall: f64, col: V3, kind: Kind, n: usize) {
        let up = unit(up);
        let a = if up[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let s = unit(cross(up, a));
        let b = cross(up, s);
        let ring = |th: f64| -> Vec<V3> {
            let (rr, h) = (r * dmath::cos(th), r * tall * dmath::sin(th));
            (0..n)
                .map(|k| {
                    let q = dmath::TAU * k as f64 / n as f64;
                    add(
                        add(c, mul(up, h)),
                        add(mul(s, rr * dmath::cos(q)), mul(b, rr * dmath::sin(q))),
                    )
                })
                .collect()
        };
        let rows = [ring(0.0), ring(0.55), ring(1.05)];
        for w in rows.windows(2) {
            for k in 0..n {
                let j = (k + 1) % n;
                self.face(&[w[0][k], w[0][j], w[1][j], w[1][k]], col, kind, true);
            }
        }
        self.face(&rows[2], col, kind, true);
    }

    /// Everything of `other`, too.
    pub fn join(&mut self, other: Mesh) {
        self.faces.extend(other.faces);
    }

    /// It turned about its origin.
    pub fn turned(self, t: Turn) -> Mesh {
        self.turned_about(t, [0.0; 3])
    }

    /// It turned about its own point `c`.
    pub fn turned_about(mut self, t: Turn, c: V3) -> Mesh {
        for p in self.faces.iter_mut().flat_map(|f| f.p.iter_mut()) {
            *p = add(c, t.of(sub(*p, c)));
        }
        self
    }

    /// It moved by `d`.
    pub fn moved(mut self, d: V3) -> Mesh {
        for p in self.faces.iter_mut().flat_map(|f| f.p.iter_mut()) {
            *p = add(*p, d);
        }
        self
    }

    /// Every corner of it.
    pub fn corners(&self) -> impl Iterator<Item = V3> + '_ {
        self.faces.iter().flat_map(|f| f.p.iter().copied())
    }

    /// Whether it stands (as `pose` puts it) in the way of somebody who looks from `eye` along `way`.
    pub fn blocks(&self, pose: &Pose, eye: V3, way: V3) -> bool {
        self.faces.iter().any(|f| {
            let a = pose.of(f.p[0]);
            (1..f.p.len() - 1).any(|j| {
                let (u, v) = (sub(pose.of(f.p[j]), a), sub(pose.of(f.p[j + 1]), a));
                let q = cross(way, v);
                let det = dot(u, q);
                if det.abs() < 1e-9 {
                    return false;
                }
                let s = sub(eye, a);
                let (x, r) = (dot(s, q) / det, cross(s, u));
                let y = dot(way, r) / det;
                x >= 0.0 && y >= 0.0 && x + y <= 1.0 && dot(v, r) / det > 0.0
            })
        })
    }

    /// How many sides it has.
    #[cfg(test)]
    pub fn sides(&self) -> usize {
        self.faces.len()
    }
}

/// Where the light on the seats comes from.
const LIGHT: V3 = [-0.293_081, 0.837_374, 0.460_556];
/// What chrome mirrors: the lamps, the sky, the crowd's dark, the floor.
const LAMP: V3 = [250.0, 253.0, 255.0];
const SKY: V3 = [176.0, 206.0, 222.0];
const DARK: V3 = [34.0, 40.0, 54.0];
const LOW: V3 = [96.0, 122.0, 146.0];

/// The colour of a flat side with the normal `n`, seen from `view`.
fn shade(n: V3, view: V3, col: V3, kind: Kind) -> V3 {
    match kind {
        Kind::Flat => col,
        Kind::Chrome => {
            let r = sub(mul(n, 2.0 * dot(n, view)), view);
            let lit = dot(r, unit([-0.25, 1.0, 0.35]));
            let c = if lit > 0.93 {
                LAMP
            } else if r[1] > 0.55 {
                mul(SKY, 1.05)
            } else if r[1] > 0.12 {
                mul(LAMP, 0.96)
            } else if r[1] > -0.15 {
                DARK
            } else {
                LOW
            };
            // (a tinted chrome: brass)
            [c[0] * col[0] / 255.0, c[1] * col[1] / 255.0, c[2] * col[2] / 255.0]
        }
        Kind::Gloss | Kind::Matte => {
            let i = 0.40 + 0.62 * dot(n, LIGHT).max(0.0);
            let i = (i * 6.0).floor() / 6.0 + 0.06;
            let mut c = mul(col, i);
            if kind == Kind::Gloss {
                let h = unit(add(LIGHT, view));
                let shine = dmath::pow(dot(n, h).max(0.0), 30.0);
                if shine > 0.35 {
                    let k = if shine > 0.7 { 62.0 } else { 30.0 };
                    c = add(c, [k, k, k]);
                }
            }
            c.map(|v| v.clamp(0.0, 255.0))
        }
    }
}

/// Cuts off what of a face is under the floor.
fn above(w: &mut Vec<V3>) {
    let all = std::mem::take(w);
    for (i, &a) in all.iter().enumerate() {
        let b = all[(i + 1) % all.len()];
        if a[1] >= 0.0 {
            w.push(a);
        }
        if (a[1] >= 0.0) != (b[1] >= 0.0) {
            w.push(lerp(a, b, a[1] / (a[1] - b[1])));
        }
    }
}

/// The seats of one frame, painted: a colour and a depth for every pixel one of them covers.
pub struct Sheet {
    col: Vec<[u8; 3]>,
    /// One over the depth (0: nothing here).
    inv: Vec<f32>,
    /// Which seat (0: none).
    id: Vec<u8>,
    /// How wide each seat's outline is.
    line: Vec<u8>,
    /// What is painted: columns and rows, the last ones left out.
    x: (usize, usize),
    y: (usize, usize),
}

impl Default for Sheet {
    fn default() -> Sheet {
        Sheet::new()
    }
}

impl Sheet {
    pub fn new() -> Sheet {
        Sheet {
            col: Vec::new(),
            inv: Vec::new(),
            id: Vec::new(),
            line: vec![0],
            x: (W, 0),
            y: (H, 0),
        }
    }

    /// Paints `m` where `pose` puts it, its outline `line` pixels wide, its colours mixed with `tint` (a colour and how
    /// much of it).
    pub fn draw(&mut self, cam: &Cam, m: &Mesh, pose: &Pose, line: u8, tint: Option<(V3, f64)>) {
        if self.id.is_empty() {
            self.col = vec![[0; 3]; W * H];
            self.inv = vec![0.0; W * H];
            self.id = vec![0; W * H];
        }
        if self.line.len() > 250 || pose.scale < 0.02 {
            return;
        }
        let me = self.line.len() as u8;
        self.line.push(line);
        let mut s: Vec<(f64, f64, f64)> = Vec::with_capacity(16);
        let mut w: Vec<V3> = Vec::with_capacity(16);
        for f in &m.faces {
            w.clear();
            w.extend(f.p.iter().map(|&p| pose.of(p)));
            if w.len() < 3 {
                continue;
            }
            let n = cross(sub(w[1], w[0]), sub(w[2], w[0]));
            let size = len(n);
            if size < 1e-10 {
                continue;
            }
            // nothing of it is seen under the floor
            if w.iter().any(|p| p[1] < 0.0) {
                above(&mut w);
                if w.len() < 3 {
                    continue;
                }
            }
            let mut n = mul(n, 1.0 / size);
            let mid = mul(w.iter().fold([0.0; 3], |a, &p| add(a, p)), 1.0 / w.len() as f64);
            let view = unit(sub(cam.pos, mid));
            if dot(n, view) <= 0.0 {
                if !f.two {
                    continue;
                }
                n = mul(n, -1.0);
            }
            let mut c = shade(n, view, f.col, f.kind);
            if let Some((t, k)) = tint {
                c = lerp(c, t, k);
            }
            s.clear();
            let mut behind = false;
            for &p in &w {
                let d = sub(p, cam.pos);
                let q = [dot(d, cam.m[0]), dot(d, cam.m[1]), dot(d, cam.m[2])];
                if q[2] < cam.near.max(0.5) {
                    behind = true;
                    break;
                }
                s.push((cam.cx + cam.f * q[0] / q[2], cam.cy - cam.f * q[1] / q[2], 1.0 / q[2]));
            }
            if behind {
                continue;
            }
            let c = c.map(|v| v.clamp(0.0, 255.0) as u8);
            for j in 1..s.len() - 1 {
                self.tri(s[0], s[j], s[j + 1], c, me);
            }
        }
    }

    /// One triangle.
    fn tri(&mut self, a: (f64, f64, f64), b: (f64, f64, f64), c: (f64, f64, f64), col: [u8; 3], me: u8) {
        let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if area.abs() < 1e-9 {
            return;
        }
        let lo = |v: f64, m: usize| v.floor().clamp(0.0, m as f64) as usize;
        let (x0, x1) = (lo(a.0.min(b.0).min(c.0), W), lo(a.0.max(b.0).max(c.0) + 1.0, W));
        let (y0, y1) = (lo(a.1.min(b.1).min(c.1), H), lo(a.1.max(b.1).max(c.1) + 1.0, H));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        self.x = (self.x.0.min(x0), self.x.1.max(x1));
        self.y = (self.y.0.min(y0), self.y.1.max(y1));
        let k = 1.0 / area;
        // each corner's weight and one over the depth are linear on the screen
        let (dx0, dx1) = (-(c.1 - b.1) * k, -(a.1 - c.1) * k);
        for y in y0..y1 {
            let py = y as f64 + 0.5;
            let px = x0 as f64 + 0.5;
            let mut w0 = ((c.0 - b.0) * (py - b.1) - (c.1 - b.1) * (px - b.0)) * k;
            let mut w1 = ((a.0 - c.0) * (py - c.1) - (a.1 - c.1) * (px - c.0)) * k;
            let row = y * W;
            for x in x0..x1 {
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-6 && w1 >= -1e-6 && w2 >= -1e-6 {
                    let z = (w0 * a.2 + w1 * b.2 + w2 * c.2) as f32;
                    let i = row + x;
                    if z > self.inv[i] {
                        self.inv[i] = z;
                        self.col[i] = col;
                        self.id[i] = me;
                    }
                }
                w0 += dx0;
                w1 += dx1;
            }
        }
    }

    /// Lays the seats on the picture, hidden behind whatever its depth says stands in front of them.
    pub fn lay(&self, fr: &mut Frame) {
        if self.x.0 >= self.x.1 || self.y.0 >= self.y.1 {
            return;
        }
        let (x0, x1) = (self.x.0.saturating_sub(2), (self.x.1 + 2).min(W));
        let (y0, y1) = (self.y.0.saturating_sub(2), (self.y.1 + 2).min(H));
        const NEXT: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        const FAR: [(i64, i64); 8] = [(2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (1, -1), (-1, 1), (-1, -1)];
        let near = |x: usize, y: usize, d: (i64, i64)| -> Option<usize> {
            let (u, v) = (x as i64 + d.0, y as i64 + d.1);
            (u >= 0 && v >= 0 && u < W as i64 && v < H as i64).then(|| v as usize * W + u as usize)
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * W + x;
                let mut out: Option<([u8; 3], f32)> = None;
                if self.id[i] != 0 {
                    let z = self.inv[i];
                    // an inner line where something of a seat stands in front of something further back
                    let ink = NEXT.iter().filter_map(|&d| near(x, y, d)).any(|j| {
                        self.id[j] != 0 && self.inv[j] < z * if self.id[j] == self.id[i] { 0.985 } else { 0.997 }
                    });
                    let c = if ink {
                        std::array::from_fn(|n| (f64::from(self.col[i][n]) * 0.3 + INK[n] * 0.7) as u8)
                    } else {
                        self.col[i]
                    };
                    out = Some((c, z));
                } else {
                    // the outline: the nearest seat that reaches here
                    let mut best = 0.0f32;
                    for (set, wide) in [(&NEXT[..], 1u8), (&FAR[..], 2u8)] {
                        for &d in set {
                            if let Some(j) = near(x, y, d)
                                && self.id[j] != 0
                                && self.line[self.id[j] as usize] >= wide
                            {
                                best = best.max(self.inv[j]);
                            }
                        }
                    }
                    if best > 0.0 {
                        out = Some((INK.map(|v| v as u8), best));
                    }
                }
                let Some((c, inv)) = out else { continue };
                let z = 1.0 / inv;
                if z <= fr.dep.data[i] + 0.02 {
                    fr.pil.data[i * 3..i * 3 + 3].copy_from_slice(&c);
                    fr.dep.data[i] = z;
                }
            }
        }
    }

    /// Whether nothing was painted.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.x.0 >= self.x.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: V3, b: V3) -> bool {
        len(sub(a, b)) < 1e-9
    }

    #[test]
    fn a_face_is_cut_off_at_the_floor() {
        let mut w = vec![[0.0, -1.0, 0.0], [2.0, -1.0, 0.0], [2.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        above(&mut w);
        assert_eq!(w.len(), 4);
        assert!(w.iter().all(|p| p[1] >= 0.0), "{w:?}");
        assert!(w.iter().filter(|p| p[1] == 0.0).count() == 2);
        let mut gone = vec![[0.0, -1.0, 0.0], [2.0, -1.0, 0.0], [2.0, -0.5, 0.0]];
        above(&mut gone);
        assert!(gone.is_empty());
    }

    #[test]
    fn a_turn_takes_the_axes_where_it_says() {
        let q = Turn::about([0.0, 1.0, 0.0], 90.0);
        assert!(near(q.of([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]));
        assert!(near(
            Turn::facing([1.0, 0.0, 1.0]).of([0.0, 0.0, 2.0]),
            mul(unit([1.0, 0.0, 1.0]), 2.0)
        ));
        for (a, d) in [
            ([1.0, 2.0, -1.0], 40.0),
            ([0.0, 1.0, 0.2], 170.0),
            ([-3.0, 0.1, 0.4], 200.0),
        ] {
            let t = Turn::about(a, d);
            let (x, y, z) = (t.of([1.0, 0.0, 0.0]), t.of([0.0, 1.0, 0.0]), t.of([0.0, 0.0, 1.0]));
            let back = Turn::axes(x, y, z);
            for p in [[0.3, -1.0, 2.0], [1.0, 1.0, 1.0]] {
                assert!(near(t.of(p), back.of(p)), "{a:?} {d}");
                assert!(near(t.of(p), Turn::about([0.0, 1.0, 0.0], 0.0).toward(t, 1.0).of(p)));
            }
        }
        let both = Turn::about([1.0, 0.0, 0.0], 30.0).after(Turn::about([0.0, 1.0, 0.0], 50.0));
        let p = [0.2, 0.7, -1.1];
        let one = Turn::about([1.0, 0.0, 0.0], 30.0).of(Turn::about([0.0, 1.0, 0.0], 50.0).of(p));
        assert!(near(both.of(p), one));
    }

    #[test]
    fn a_box_faces_out_whichever_way_its_edges_are_given() {
        for s in [1.0, -1.0] {
            let mut m = Mesh::new();
            let c = [1.0, 2.0, 3.0];
            m.block(
                c,
                [0.5, 0.0, 0.0],
                [0.0, 0.4 * s, 0.0],
                [0.0, 0.0, 0.3],
                [1.0; 3],
                Kind::Flat,
            );
            assert_eq!(m.sides(), 6);
            for f in &m.faces {
                let n = cross(sub(f.p[1], f.p[0]), sub(f.p[2], f.p[0]));
                assert!(dot(n, sub(f.p[0], c)) > 0.0);
            }
        }
    }

    #[test]
    fn a_block_is_painted_with_its_outline_and_hides_behind_what_is_nearer() {
        let cam = Cam::new([0.0; 3], 10.0, 0.0, 30.0, 40.0, None, 0.0, 0.1);
        let mut m = Mesh::new();
        m.brick([0.0; 3], [1.0; 3], [200.0, 100.0, 50.0], Kind::Matte);
        let mut s = Sheet::new();
        assert!(s.is_empty());
        s.draw(
            &cam,
            &m,
            &Pose::new([0.0; 3], Turn::about([0.0, 1.0, 0.0], 0.0), 1.0),
            2,
            None,
        );
        assert!(!s.is_empty());
        let mut fr = Frame::new([0.0, 0.0, 255.0]);
        s.lay(&mut fr);
        let mid = (H / 2 * W + W / 2) * 3;
        assert!(fr.pil.data[mid] > fr.pil.data[mid + 2]);
        let ink = fr.pil.data.chunks(3).filter(|c| *c == [14, 8, 24]).count();
        assert!(ink > 100, "{ink}");
        // nearer things stay
        let mut fr = Frame::new([0.0, 0.0, 255.0]);
        fr.dep.data.fill(5.0);
        s.lay(&mut fr);
        assert!(fr.pil.data.chunks(3).all(|c| c == [0, 0, 255]));
    }
}

//! Things and animals cut like crystals, as they are in the Boxing ring: flat faces in the tones of one stuff, lit from the
//! upper left, and one dark line round every part. (The Sousaphone's drill is made of them, and the Harp's seal, its pup and
//! its orca.)

use crate::fighters::prelude::*;

/// How far a page that faces the camera goes over the floor and up for one step up on it.
const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The dark line.
const LINE: V3 = [24.0, 18.0, 36.0];

/// Light, middle and dark of one stuff.
#[derive(Clone, Copy, Debug)]
pub struct Stone(pub V3, pub V3, pub V3);

impl Stone {
    /// The same colour whichever way it looks.
    pub const fn plain(col: V3) -> Stone {
        Stone(col, col, col)
    }

    /// `k` of the way to another one.
    pub fn to(self, o: Stone, k: f64) -> Stone {
        Stone(mix(self.0, o.0, k), mix(self.1, o.1, k), mix(self.2, o.2, k))
    }

    /// The tone of a face whose outer side looks the way `n`: the light comes from the upper left.
    fn lit(self, n: P3) -> V3 {
        let k = (-0.52 * n.0 + 0.34 * n.1 + 0.78 * n.2) * 0.62 + 0.42;
        if k < 0.5 {
            mix(self.2, self.1, (2.0 * k).clamp(0.0, 1.0))
        } else {
            mix(self.1, self.0, (2.0 * k - 1.0).clamp(0.0, 1.0))
        }
    }
}

fn cross(a: P3, b: P3) -> P3 {
    (a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}

fn dot(a: P3, b: P3) -> f64 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

fn times(a: P3, k: f64) -> P3 {
    (a.0 * k, a.1 * k, a.2 * k)
}

fn one(a: P3) -> P3 {
    times(a, 1.0 / dot(a, a).sqrt().max(1e-9))
}

/// Where a part is in the world, and which ways it looks: its points are `(ahead, right, up)`.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    at: P3,
    a: P3,
    r: P3,
    u: P3,
}

impl Pose {
    /// At `at`, looking `way` over the floor.
    pub fn new(at: P3, way: f64, size: f64) -> Pose {
        let (c, s) = (size * dmath::cos(way), size * dmath::sin(way));
        Pose {
            at,
            a: (c, s, 0.0),
            r: (-s, c, 0.0),
            u: (0.0, 0.0, size),
        }
    }

    /// At `at`, looking the way `dir` in the world, `by` turned about that.
    pub fn axis(at: P3, dir: P3, by: f64, size: f64) -> Pose {
        let a = one(dir);
        let side = if a.2.abs() > 0.9 {
            (1.0, 0.0, 0.0)
        } else {
            (0.0, 0.0, 1.0)
        };
        let r = one(cross(side, a));
        let pose = Pose {
            at,
            a: times(a, size),
            r: times(r, size),
            u: times(cross(a, r), size),
        };
        pose.rolled(by)
    }

    fn mixed(p: P3, q: P3, a: f64) -> (P3, P3) {
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        let f = |x: P3, y: P3, j: f64, k: f64| moved(times(x, j), times(y, k));
        (f(p, q, c, s), f(p, q, -s, c))
    }

    /// Turned to its right.
    pub fn turned(self, by: f64) -> Pose {
        let (a, r) = Pose::mixed(self.a, self.r, by);
        Pose { a, r, ..self }
    }

    /// Its nose lifted.
    pub fn nosed(self, by: f64) -> Pose {
        let (a, u) = Pose::mixed(self.a, self.u, by);
        Pose { a, u, ..self }
    }

    /// Rolled over to its right.
    pub fn rolled(self, by: f64) -> Pose {
        let (u, r) = Pose::mixed(self.u, self.r, by);
        Pose { r, u, ..self }
    }

    /// Pressed flat to `k` of its height, and wider for it.
    pub fn pressed(self, k: f64) -> Pose {
        let wide = 1.0 + 0.4 * (1.0 - k);
        Pose {
            a: times(self.a, wide),
            r: times(self.r, wide),
            u: times(self.u, k),
            ..self
        }
    }

    /// `k` of its size.
    pub fn sized(self, k: f64) -> Pose {
        Pose {
            a: times(self.a, k),
            r: times(self.r, k),
            u: times(self.u, k),
            ..self
        }
    }

    /// Tipped back in the world, so that the viewer, who looks down on the stage, sees more of its side or its face.
    pub fn shown(self, by: f64) -> Pose {
        let (c, s) = (dmath::cos(by), dmath::sin(by));
        let f = |v: P3| (v.0, v.1 * c - v.2 * s, v.2 * c + v.1 * s);
        Pose {
            a: f(self.a),
            r: f(self.r),
            u: f(self.u),
            ..self
        }
    }

    /// The same way at `at`.
    pub fn placed(self, at: P3) -> Pose {
        Pose { at, ..self }
    }

    /// `h` higher.
    pub fn raised(self, h: f64) -> Pose {
        self.placed(moved(self.at, (0.0, 0.0, h)))
    }

    /// Counted from its own point `p` from now on.
    pub fn from(self, p: P3) -> Pose {
        Pose { at: self.at(p), ..self }
    }

    /// Its own point `p` in the world.
    pub fn at(&self, p: P3) -> P3 {
        moved(self.at, self.way(p))
    }

    /// Its own way `p` in the world.
    pub fn way(&self, p: P3) -> P3 {
        moved(moved(times(self.a, p.0), times(self.r, p.1)), times(self.u, p.2))
    }

    /// How big it is.
    fn size(&self) -> f64 {
        dot(self.a, self.a).sqrt()
    }
}

enum Bit {
    Face(Vec<P3>, V3),
    Dot(P3, f64, V3),
    Rod(Vec<P3>, f64, f64, V3),
}

/// A part: its faces have one dark line round them all, and hide what is farther away.
struct Part {
    near: f64,
    line: f64,
    faces: Vec<Bit>,
    marks: Vec<Bit>,
}

/// A thing put together of parts.
pub struct Cut {
    parts: Vec<Part>,
}

/// How near to the camera a point is.
fn near(p: P3) -> f64 {
    H * (p.1 + p.2)
}

/// Which way the face with these corners looks: from there they go round with the clock.
fn normal(pts: &[P3]) -> P3 {
    let mut n = (0.0, 0.0, 0.0);
    for i in 0..pts.len() {
        n = moved(n, cross(pts[i], pts[(i + 1) % pts.len()]));
    }
    one(n)
}

impl Cut {
    /// Nothing yet.
    pub fn new() -> Cut {
        Cut { parts: Vec::new() }
    }

    /// What follows is one more part, with a dark line `line` wide.
    pub fn part(&mut self, line: f64) -> &mut Cut {
        self.parts.push(Part {
            near: 0.0,
            line,
            faces: Vec::new(),
            marks: Vec::new(),
        });
        self
    }

    /// The part lies `by` nearer to the viewer than it would, if it hides the wrong thing.
    pub fn nearer(&mut self, by: f64) -> &mut Cut {
        if let Some(p) = self.parts.last_mut() {
            p.near += by;
        }
        self
    }

    fn push(&mut self, pts: Vec<P3>, stone: Stone, both: bool) {
        let n = normal(&pts);
        let seen = H * (n.1 + n.2);
        if seen > 1e-3 {
            self.add(Bit::Face(pts, stone.lit(n)));
        } else if both && seen < -1e-3 {
            self.add(Bit::Face(pts, stone.lit(times(n, -1.0))));
        }
    }

    fn add(&mut self, bit: Bit) {
        if let Some(p) = self.parts.last_mut() {
            p.faces.push(bit);
        }
    }

    /// A face with these corners, seen from its outer side: from there they go round with the clock.
    pub fn face(&mut self, pose: &Pose, pts: &[P3], stone: Stone) -> &mut Cut {
        self.push(pts.iter().map(|&p| pose.at(p)).collect(), stone, false);
        self
    }

    /// The same, seen from both sides: a fin, a page.
    pub fn sheet(&mut self, pose: &Pose, pts: &[P3], stone: Stone) -> &mut Cut {
        self.push(pts.iter().map(|&p| pose.at(p)).collect(), stone, true);
        self
    }

    /// A body through these rings, each a middle, half its width and half its height, with `n` sides: `stone(i, up, side)` is
    /// what it is made of between ring `i` and the next, `up` from -1 (its belly) to 1 (its back), `side` from -1 to 1 (its
    /// right).
    pub fn loft(
        &mut self,
        pose: &Pose,
        rings: &[(P3, f64, f64)],
        n: usize,
        stone: impl Fn(usize, f64, f64) -> Stone,
    ) -> &mut Cut {
        let last = rings.len() - 1;
        let round: Vec<Vec<P3>> = (0..=last)
            .map(|i| {
                let (m, w, h) = rings[i];
                let (p, q) = (rings[i.saturating_sub(1)].0, rings[(i + 1).min(last)].0);
                let t = one((q.0 - p.0, q.1 - p.1, q.2 - p.2));
                let side = one(moved((0.0, 1.0, 0.0), times(t, -t.1)));
                // (its up is across the way it goes)
                let back = one(moved((0.0, 0.0, 1.0), moved(times(t, -t.2), times(side, -side.2))));
                let back = if t.2.abs() > 0.97 {
                    (-t.2.signum(), 0.0, 0.0)
                } else {
                    back
                };
                (0..n)
                    .map(|j| {
                        let a = (j as f64 + 0.5) * dmath::TAU / n as f64;
                        let v = moved(times(side, w * dmath::cos(a)), times(back, h * dmath::sin(a)));
                        pose.at(moved(m, v))
                    })
                    .collect()
            })
            .collect();
        for i in 0..last {
            for j in 0..n {
                let k = (j + 1) % n;
                let a = (j as f64 + 1.0) * dmath::TAU / n as f64;
                let pts = vec![round[i][j], round[i][k], round[i + 1][k], round[i + 1][j]];
                self.push(pts, stone(i, dmath::sin(a), dmath::cos(a)), false);
            }
        }
        let (a, z) = (round[0].clone(), round[last].clone());
        if rings[0].1 > 0.5 {
            self.push(a.into_iter().rev().collect(), stone(0, 0.0, 0.0), false);
        }
        if rings[last].1 > 0.5 {
            self.push(z, stone(last - 1, 0.0, 0.0), false);
        }
        self
    }

    fn mark(&mut self, bit: Bit) -> &mut Cut {
        if let Some(p) = self.parts.last_mut() {
            p.marks.push(bit);
        }
        self
    }

    /// Whether something at its own point that looks the way `n` is seen.
    pub fn seen(pose: &Pose, n: P3) -> bool {
        let n = one(pose.way(n));
        H * (n.1 + n.2) > 0.1
    }

    /// A round dot on the part, if its side `n` is seen.
    pub fn dot(&mut self, pose: &Pose, p: P3, n: P3, r: f64, col: V3) -> &mut Cut {
        if Cut::seen(pose, n) {
            self.mark(Bit::Dot(pose.at(p), r * pose.size(), col));
        }
        self
    }

    /// A line on the part, or before it, from `r0` to `r1` thick.
    pub fn rod(&mut self, pose: &Pose, pts: &[P3], r0: f64, r1: f64, col: V3) -> &mut Cut {
        let k = pose.size();
        let pts = pts.iter().map(|&p| pose.at(p)).collect();
        self.mark(Bit::Rod(pts, r0 * k, r1 * k, col))
    }

    /// A patch painted on the part, if its side is seen.
    pub fn patch(&mut self, pose: &Pose, pts: &[P3], col: V3) -> &mut Cut {
        let pts: Vec<P3> = pts.iter().map(|&p| pose.at(p)).collect();
        let n = normal(&pts);
        if H * (n.1 + n.2) > 0.04 {
            self.mark(Bit::Face(pts, col));
        }
        self
    }

    /// Draws it, sorted among the balls at `at`. What of it lies lower than `floor` is under the boards.
    pub fn draw(&mut self, fx: &mut Fx, at: P3, floor: Option<f64>) {
        let page = |p: P3| (p.0 - at.0, H * ((p.2 - at.2) - (p.1 - at.1)));
        let above = |pts: &[P3]| match floor {
            Some(h) => clipped(pts, h),
            None => pts.to_vec(),
        };
        for p in &mut self.parts {
            let all = p.faces.iter().filter_map(|b| match b {
                Bit::Face(pts, _) => Some(middle(pts)),
                _ => None,
            });
            let (sum, n) = all.fold((0.0, 0.0), |(s, n), m| (s + near(m), n + 1.0));
            p.near += sum / f64::max(n, 1.0);
            p.faces.sort_by(|a, b| depth(a).total_cmp(&depth(b)));
        }
        self.parts.sort_by(|a, b| a.near.total_cmp(&b.near));
        let mut t = Tool::new(Place::facing(at, 0.0));
        let mut any = false;
        for part in &self.parts {
            let faces: Vec<(Vec<P3>, V3)> = (part.faces.iter())
                .filter_map(|b| match b {
                    Bit::Face(pts, col) => Some((above(pts), *col)),
                    _ => None,
                })
                .filter(|(pts, _)| pts.len() > 2)
                .collect();
            // (a line of no width is none: a rod would still be a pixel thick)
            if part.line > 0.0 {
                for (p, q) in rim(&faces) {
                    t.rod(page(p), page(q), part.line, LINE).flat();
                }
            }
            for (pts, col) in &faces {
                let pts: Vec<(f64, f64)> = pts.iter().map(|&p| page(p)).collect();
                t.slab(&pts, *col).flat();
                any = true;
            }
            for bit in &part.marks {
                match bit {
                    Bit::Face(pts, col) => {
                        let pts = above(pts);
                        if pts.len() > 2 {
                            let pts: Vec<(f64, f64)> = pts.iter().map(|&p| page(p)).collect();
                            t.slab(&pts, *col).flat();
                        }
                    }
                    Bit::Dot(p, r, col) if floor.is_none_or(|h| p.2 >= h) => {
                        t.dot(page(*p), *r, *col).flat();
                    }
                    Bit::Rod(pts, r0, r1, col) if floor.is_none_or(|h| pts.iter().all(|p| p.2 >= h)) => {
                        let pts: Vec<(f64, f64)> = pts.iter().map(|&p| page(p)).collect();
                        t.taper(&pts, *r0, *r1, *col).flat();
                    }
                    _ => {}
                }
            }
        }
        if any {
            fx.tool(t);
        }
    }
}

fn middle(pts: &[P3]) -> P3 {
    let sum = pts.iter().fold((0.0, 0.0, 0.0), |s, &p| moved(s, p));
    times(sum, 1.0 / pts.len().max(1) as f64)
}

fn depth(bit: &Bit) -> f64 {
    match bit {
        Bit::Face(pts, _) | Bit::Rod(pts, ..) => near(middle(pts)),
        Bit::Dot(p, ..) => near(*p),
    }
}

/// What of a face is higher than `h`.
fn clipped(pts: &[P3], h: f64) -> Vec<P3> {
    let mut out = Vec::with_capacity(pts.len() + 1);
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        if p.2 >= h {
            out.push(p);
        }
        if (p.2 >= h) != (q.2 >= h) {
            out.push(between(p, q, (h - p.2) / (q.2 - p.2)));
        }
    }
    out
}

/// The sides that only one of the faces has: the line round all of them.
fn rim(faces: &[(Vec<P3>, V3)]) -> Vec<(P3, P3)> {
    let key = |p: P3| {
        (
            (p.0 * 20.0).round() as i64,
            (p.1 * 20.0).round() as i64,
            (p.2 * 20.0).round() as i64,
        )
    };
    let mut sides: Vec<((i64, i64, i64), (i64, i64, i64), P3, P3)> = Vec::new();
    let mut lone: Vec<bool> = Vec::new();
    for (pts, _) in faces {
        for i in 0..pts.len() {
            let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
            let (a, b) = (key(p), key(q));
            if a == b {
                continue;
            }
            match sides.iter().position(|s| s.0 == b && s.1 == a || s.0 == a && s.1 == b) {
                Some(i) => lone[i] = false,
                None => {
                    sides.push((a, b, p, q));
                    lone.push(true);
                }
            }
        }
    }
    let both = sides.into_iter().zip(lone);
    both.filter(|(_, l)| *l).map(|(s, _)| (s.2, s.3)).collect()
}

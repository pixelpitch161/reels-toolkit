//! What the office is built of, and the Alto Clarinet's furniture: blocks and rods, seen rightly from every side.

use crate::fighters::prelude::*;

/// Something built of blocks and rods, seen rightly from whichever side it shows. Its points are `(x, y, h)`: how far ahead, how
/// far to its right hand and how high; one that looks to the right (`way` 0) has x to the right and y toward the viewer. What
/// lies nearer hides what is behind it.
pub struct Built {
    at: P3,
    way: f64,
    size: P3,
    /// Tipped forward by this angle about this point of its side view (ahead, high).
    tip: (f64, (f64, f64)),
    bits: Vec<(f64, Bit)>,
}

/// A part of it, in the world.
enum Bit {
    Side(Vec<P3>, V3),
    Rod(Vec<P3>, f64, f64, V3, bool),
}

impl Built {
    /// Nothing yet, standing at `at` and looking `way`.
    pub fn new(at: P3, way: f64, size: f64) -> Built {
        Built {
            at,
            way,
            size: (size, size, size),
            tip: (0.0, (0.0, 0.0)),
            bits: Vec::new(),
        }
    }

    /// Pressed: so much of its length, its width and its height.
    pub fn pressed(mut self, k: P3) -> Built {
        self.size = (self.size.0 * k.0, self.size.1 * k.1, self.size.2 * k.2);
        self
    }

    /// Tipped forward by `a` (backward: less than 0) about point `about` of its side view (ahead, high).
    pub fn tipped(mut self, a: f64, about: (f64, f64)) -> Built {
        self.tip = (a, about);
        self
    }

    /// Where its point `p` is in the world.
    pub fn spot(&self, p: P3) -> P3 {
        let (a, (px, ph)) = self.tip;
        let (c, z) = (dmath::cos(a), dmath::sin(a));
        let (x, h) = (p.0 - px, p.2 - ph);
        let (x, h) = (px + x * c + h * z, ph + h * c - x * z);
        let (x, y, h) = (self.size.0 * x, self.size.1 * p.1, self.size.2 * h);
        let (c, z) = (dmath::cos(self.way), dmath::sin(self.way));
        (self.at.0 + x * c - y * z, self.at.1 + x * z + y * c, self.at.2 + h)
    }

    /// One flat side with these corners in the world, whose outside is away from `mid`.
    fn side(&mut self, pts: Vec<P3>, mid: P3, col: V3, by: f64) {
        let less = |p: P3, q: P3| (p.0 - q.0, p.1 - q.1, p.2 - q.2);
        let (u, v) = (less(pts[1], pts[0]), less(pts[pts.len() - 1], pts[0]));
        let n = (u.1 * v.2 - u.2 * v.1, u.2 * v.0 - u.0 * v.2, u.0 * v.1 - u.1 * v.0);
        let l = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt();
        if l < 1e-6 {
            return;
        }
        let out = less(pts[0], mid);
        let turned = if n.0 * out.0 + n.1 * out.1 + n.2 * out.2 < 0.0 {
            -1.0
        } else {
            1.0
        };
        let n = (turned * n.0 / l, turned * n.1 / l, turned * n.2 / l);
        // (the camera looks down at 45 degrees from the front)
        if n.1 + n.2 < 0.02 {
            return;
        }
        let light = (0.42 - 0.35 * n.0 + 0.42 * n.1 + 0.76 * n.2).clamp(0.2, 1.25);
        let lit = if light > 0.9 {
            mix(col, WHITE, 0.9 * (light - 0.9))
        } else {
            col.map(|v| v * lerp(0.55, 1.0, light / 0.9))
        };
        let near = pts.iter().map(|p| p.1 + p.2).sum::<f64>() / pts.len() as f64;
        self.bits.push((near + by, Bit::Side(pts, lit)));
    }

    /// A block between two of its corners. `by`: so much nearer to the viewer than it would be, if it hides the wrong thing.
    pub fn block_by(&mut self, a: P3, z: P3, col: V3, by: f64) -> &mut Built {
        let c = |i: usize| {
            let of = |k: usize, a: f64, z: f64| if i >> k & 1 == 0 { a } else { z };
            self.spot((of(0, a.0, z.0), of(1, a.1, z.1), of(2, a.2, z.2)))
        };
        let c: Vec<P3> = (0..8).map(c).collect();
        let mid = self.spot((0.5 * (a.0 + z.0), 0.5 * (a.1 + z.1), 0.5 * (a.2 + z.2)));
        for side in [
            [0, 1, 3, 2],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ] {
            self.side(side.iter().map(|&i| c[i]).collect(), mid, col, by);
        }
        self
    }

    /// A block between two of its corners.
    pub fn block(&mut self, a: P3, z: P3, col: V3) -> &mut Built {
        self.block_by(a, z, col, 0.0)
    }

    /// Its side view `line` (points ahead and high, going round to the left) made solid from `y0` to `y1` to its right.
    pub fn slab(&mut self, line: &[(f64, f64)], (y0, y1): (f64, f64), col: V3, by: f64) -> &mut Built {
        let n = line.len();
        let mid = 0.5 * (y0 + y1);
        for (y, _) in [(y0, 0), (y1, 1)] {
            let pts: Vec<P3> = line.iter().map(|&(x, h)| self.spot((x, y, h))).collect();
            // (three corners that are not in a line say which way it looks)
            let inside = self.spot((line[0].0, mid, line[0].1));
            self.flat_side(pts, inside, col, by);
        }
        for i in 0..n {
            let (p, q) = (line[i], line[(i + 1) % n]);
            let (dx, dh) = (q.0 - p.0, q.1 - p.1);
            let inside = self.spot((0.5 * (p.0 + q.0) - 0.1 * dh, mid, 0.5 * (p.1 + q.1) + 0.1 * dx));
            let pts = vec![
                self.spot((p.0, y0, p.1)),
                self.spot((q.0, y0, q.1)),
                self.spot((q.0, y1, q.1)),
                self.spot((p.0, y1, p.1)),
            ];
            self.side(pts, inside, col, by);
        }
        self
    }

    /// The same as [`Built::side`] for a line that may have corners that go in: it looks along its right hand.
    fn flat_side(&mut self, pts: Vec<P3>, inside: P3, col: V3, by: f64) {
        let less = |p: P3, q: P3| (p.0 - q.0, p.1 - q.1, p.2 - q.2);
        let out = less(pts[0], inside);
        let l = (out.0 * out.0 + out.1 * out.1 + out.2 * out.2).sqrt().max(1e-6);
        let n = (out.0 / l, out.1 / l, out.2 / l);
        if n.1 + n.2 < 0.02 {
            return;
        }
        let light = (0.42 - 0.35 * n.0 + 0.42 * n.1 + 0.76 * n.2).clamp(0.2, 1.25);
        let col = col.map(|v| v * lerp(0.55, 1.0, (light / 0.9).min(1.0)));
        let near = pts.iter().map(|p| p.1 + p.2).sum::<f64>() / pts.len() as f64;
        self.bits.push((near + by, Bit::Side(pts, col)));
    }

    /// A round rod through these points, `r0` thick at the first and `r1` at the last.
    pub fn rod(&mut self, pts: &[P3], r0: f64, r1: f64, col: V3) -> &mut Built {
        self.rod_by(pts, (r0, r1), col, false, 0.0)
    }

    /// The same: polished (`metal`), and `by` nearer than it would be.
    pub fn rod_by(&mut self, pts: &[P3], (r0, r1): (f64, f64), col: V3, metal: bool, by: f64) -> &mut Built {
        let pts: Vec<P3> = pts.iter().map(|&p| self.spot(p)).collect();
        let near = pts.iter().map(|p| p.1 + p.2).sum::<f64>() / pts.len() as f64;
        self.bits.push((near + by, Bit::Rod(pts, r0, r1, col, metal)));
        self
    }

    /// A ball.
    pub fn ball(&mut self, p: P3, r: f64, col: V3) -> &mut Built {
        self.rod(&[p, p], r, r, col)
    }

    /// Draws it, sorted among the balls at `sorted` (none: where it stands).
    pub fn draw(mut self, fx: &mut Fx, sorted: Option<P3>) {
        if self.size.0.min(self.size.1).min(self.size.2) < 0.03 {
            return;
        }
        const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
        let at = sorted.unwrap_or(self.at);
        let page = |p: &P3| (p.0 - at.0, H * ((p.2 - at.2) - (p.1 - at.1)));
        self.bits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let k = (self.size.0 * self.size.1 * self.size.2).cbrt();
        let mut t = Tool::new(Place::facing(at, 0.0));
        for (_, bit) in &self.bits {
            match bit {
                Bit::Side(pts, col) => {
                    t.side(pts, *col);
                }
                Bit::Rod(pts, r0, r1, col, metal) => {
                    let pts: Vec<(f64, f64)> = pts.iter().map(page).collect();
                    let (a, z) = (pts[0], pts[pts.len() - 1]);
                    if pts.len() == 2 && dist(a, z) < 0.5 {
                        t.dot(a, k * r0.max(*r1), *col);
                    } else {
                        t.taper(&pts, k * r0, k * r1, *col);
                    }
                    if *metal {
                        t.metal();
                    }
                }
            }
        }
        fx.tool(t);
    }
}

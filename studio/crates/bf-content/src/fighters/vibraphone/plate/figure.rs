//! What the sand draws on the plate: its three figures, the scribble it falls into when the bow slips, and how the plate
//! moves between their lines.
//!
//! [`Figure::off`] is the engine's own (`bf-sim`: `brain/vibraphone/plate.rs`), and must stay in step with it: the sand lies
//! where the engine says that nothing moves.

use std::sync::OnceLock;

use bf_core::dmath::{self, TAU};

use super::super::draw::{W2, rnd};

/// A ball whose middle is this near a line stands on it (`bf-sim`: `SAFE`).
pub(super) const SAFE: f64 = 0.35;
/// Half the plate's side: it lies just inside the ropes, a tenth short of the posts.
pub(super) const SIDE: f64 = 3.24 - 0.1;

/// The figures (`bf-sim`: `Figure`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Figure {
    Target,
    Ring,
    Cross,
    /// The bow has slipped: what the sand does then (one for every stroke). Nothing on it is safe or not.
    Scribble(u8),
}

/// The three strokes' figures.
pub(super) const FIGURES: [Figure; 3] = [Figure::Target, Figure::Ring, Figure::Cross];

impl Figure {
    /// How far `p` is from its nearest line; below 0 where the plate swings down while it swings up elsewhere.
    fn signed(self, p: W2) -> f64 {
        let (x, y) = (p[0].abs(), p[1].abs());
        let r = dmath::hypot(p[0], p[1]);
        match self {
            Figure::Target => {
                let post = dmath::hypot(3.0 - x, 3.0 - y);
                let (ring, arcs, square) = (r - 1.03, post - 1.03, (x + y - 3.0) / 1.414);
                let off = ring.abs().min(arcs.abs()).min(square.abs());
                if (ring > 0.0) ^ (arcs > 0.0) ^ (square > 0.0) {
                    off
                } else {
                    -off
                }
            }
            Figure::Ring => {
                let a = dmath::atan2(p[1], p[0]);
                r - (2.43 + 0.115 * dmath::cos(4.0 * a))
            }
            Figure::Cross => {
                let off = x.min(y);
                if (p[0] > 0.0) ^ (p[1] > 0.0) { off } else { -off }
            }
            Figure::Scribble(n) => scribble(n)
                .windows(2)
                .map(|w| to_line(p, w[0], w[1]))
                .fold(f64::MAX, f64::min),
        }
    }

    /// Half the width of its sand lines: the fewer they are, the more sand lies on each.
    pub(super) fn half(self) -> f64 {
        match self {
            Figure::Target => 0.1,
            Figure::Ring => 0.12,
            Figure::Cross => 0.145,
            Figure::Scribble(_) => 0.085,
        }
    }

    fn slot(self) -> usize {
        match self {
            Figure::Target => 0,
            Figure::Ring => 1,
            Figure::Cross => 2,
            Figure::Scribble(n) => 3 + usize::from(n.min(2)),
        }
    }

    /// It, worked out once for the whole plate.
    pub(super) fn map(self) -> &'static Map {
        static MAPS: [OnceLock<Map>; 6] = [const { OnceLock::new() }; 6];
        MAPS[self.slot()].get_or_init(|| Map::new(self))
    }
}

/// How far `p` is from the line between `a` and `b`.
fn to_line(p: W2, a: W2, b: W2) -> f64 {
    let (d, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let u = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
    dmath::hypot(q[0] - d[0] * u, q[1] - d[1] * u)
}

/// The scribble's one long line: loops that lose their way, and corners.
fn scribble(n: u8) -> Vec<W2> {
    let s = 9100 + 37 * u64::from(n);
    let (fa, fb) = (rnd(s, 1) * TAU, rnd(s, 2) * TAU);
    (0..=96u32)
        .map(|i| {
            let a = TAU * f64::from(i) / 96.0;
            let jag = |k: u64| 0.34 * (rnd(s + u64::from(i % 96), k) - 0.5);
            [
                1.75 * dmath::cos(3.0 * a + fa) + 0.85 * dmath::cos(7.0 * a + fb) + jag(3),
                1.75 * dmath::sin(2.0 * a + fb) + 0.85 * dmath::sin(5.0 * a + fa) + jag(4),
            ]
        })
        .collect()
}

/// A figure on a grid over the plate, read between its points.
pub(super) struct Map {
    off: Vec<f32>,
}

const N: usize = 226;
const REACH: f64 = 3.4;
const CELL: f64 = 2.0 * REACH / (N - 1) as f64;

impl Map {
    fn new(f: Figure) -> Map {
        let at = |i: usize| -REACH + CELL * i as f64;
        Map {
            off: (0..N * N).map(|i| f.signed([at(i % N), at(i / N)]) as f32).collect(),
        }
    }

    /// [`Figure::signed`] at `(x, z)`.
    pub(super) fn off(&self, x: f64, z: f64) -> f64 {
        let u = ((x + REACH) / CELL).clamp(0.0, (N - 1) as f64 - 1e-6);
        let v = ((z + REACH) / CELL).clamp(0.0, (N - 1) as f64 - 1e-6);
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u - i as f64, v - j as f64);
        let g = |i: usize, j: usize| f64::from(self.off[j * N + i]);
        let top = g(i, j) + (g(i + 1, j) - g(i, j)) * a;
        let low = g(i, j + 1) + (g(i + 1, j + 1) - g(i, j + 1)) * a;
        top + (low - top) * b
    }

    /// How far the plate swings there, from -1 to 1 and at its free corners a little more: nothing on the lines.
    pub(super) fn swing(off: f64) -> f64 {
        let u = ((off.abs() - 0.16) / 0.62).clamp(0.0, 1.0);
        let k = u * u * (3.0 - 2.0 * u) + 0.28 * (off.abs() - 0.8).max(0.0);
        if off < 0.0 { -k } else { k }
    }
}

/// Places all along a figure's lines, on the plate.
pub(super) fn along(f: Figure) -> Vec<W2> {
    const STEP: f64 = 0.03;
    let mut out: Vec<W2> = Vec::new();
    let mut walk = |a: W2, b: W2| {
        let n = (dmath::hypot(b[0] - a[0], b[1] - a[1]) / STEP).ceil().max(1.0) as usize;
        for i in 0..n {
            let u = i as f64 / n as f64;
            out.push([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]);
        }
    };
    let turn = |c: W2, r: &dyn Fn(f64) -> f64| -> Vec<W2> {
        (0..=180)
            .map(|i| {
                let a = TAU * f64::from(i) / 180.0;
                [c[0] + r(a) * dmath::cos(a), c[1] + r(a) * dmath::sin(a)]
            })
            .collect()
    };
    match f {
        Figure::Target => {
            for c in [[0.0, 0.0], [3.0, 3.0], [3.0, -3.0], [-3.0, 3.0], [-3.0, -3.0]] {
                for w in turn(c, &|_| 1.03).windows(2) {
                    walk(w[0], w[1]);
                }
            }
            let c = [[3.0, 0.0], [0.0, 3.0], [-3.0, 0.0], [0.0, -3.0]];
            for i in 0..4 {
                walk(c[i], c[(i + 1) % 4]);
            }
        }
        Figure::Ring => {
            for w in turn([0.0, 0.0], &|a| 2.43 + 0.115 * dmath::cos(4.0 * a)).windows(2) {
                walk(w[0], w[1]);
            }
        }
        Figure::Cross => {
            walk([-3.0, 0.0], [3.0, 0.0]);
            walk([0.0, -3.0], [0.0, 3.0]);
        }
        Figure::Scribble(n) => {
            for w in scribble(n).windows(2) {
                walk(w[0], w[1]);
            }
        }
    }
    let lim = SIDE - 0.1;
    out.retain(|p| p[0].abs() < lim && p[1].abs() < lim);
    out
}

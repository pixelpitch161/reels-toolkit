//! Its steel: the drill, a cone in steps that wind round it, on a flange with black and yellow stripes; and the thread of a
//! screw. Both are seen from the side, whichever way they point.

use crate::fighters::prelude::*;

/// Steel from its bright edge to its shade, and the dark between two steps.
pub const STEEL: [V3; 4] = [
    [238.0, 244.0, 255.0],
    [178.0, 189.0, 218.0],
    [128.0, 140.0, 178.0],
    [82.0, 90.0, 128.0],
];
pub const DEEP: V3 = [34.0, 34.0, 58.0];
/// Its tones from its light side over its shine to its shade.
const ROUND: [V3; 4] = [STEEL[2], STEEL[0], STEEL[1], STEEL[3]];
/// Where one of them ends and the next begins, across it.
const TONES: [f64; 5] = [1.0, 0.62, 0.26, -0.28, -1.0];
const YELLOW: V3 = [255.0, 204.0, 40.0];
const SHADY: V3 = [196.0, 128.0, 22.0];
const BLACK: V3 = [44.0, 38.0, 58.0];

/// How long the drill is at size 1, from its flange on, and how thick there.
pub const LONG: f64 = 128.0;
const THICK: f64 = 36.0;

/// A page along a thing of steel: from its root to its tip is to the right.
struct Side {
    t: Tool,
    place: Place,
    /// How far along the thing the page's middle is.
    mid: f64,
    size: f64,
    /// Which side of it is in the light (1 up the page, -1 down it), and how far its round edges bulge toward its tip.
    lit: f64,
    bulge: f64,
    floor: Option<f64>,
}

impl Side {
    /// `mid` along it is what it is sorted by among the balls.
    fn new(at: P3, dir: P3, mid: f64, size: f64, floor: Option<f64>) -> Side {
        let place = Place::axis(at, dir);
        let place = place.moved(place.point((mid * size, 0.0)));
        // the light comes from the upper left, and one looks down on it: the near side of whatever is round is lower
        let lit = -0.52 * place.y.0 + 0.34 * place.y.1 + 0.78 * place.y.2;
        let down = dir.1 - dir.2;
        Side {
            t: Tool::new(place),
            place,
            mid,
            size,
            lit: if lit < 0.0 { -1.0 } else { 1.0 },
            bulge: 0.34 * down.clamp(-1.0, 1.0),
            floor,
        }
    }

    /// A flat piece with these corners, `(along, across)`. What of it is under the floor isn't seen.
    fn piece(&mut self, pts: &[(f64, f64)], col: V3, plain: bool) {
        let to = |p: &(f64, f64)| (self.size * (p.0 - self.mid), self.size * p.1);
        let mut pts: Vec<(f64, f64)> = pts.iter().map(to).collect();
        if let Some(low) = self.floor {
            let over = |p: (f64, f64)| self.place.point(p).2 - low;
            let mut kept = Vec::new();
            for (i, &p) in pts.iter().enumerate() {
                let q = pts[(i + 1) % pts.len()];
                let (a, b) = (over(p), over(q));
                if a >= 0.0 {
                    kept.push(p);
                }
                if (a >= 0.0) != (b >= 0.0) {
                    kept.push(along(p, q, a / (a - b)));
                }
            }
            pts = kept;
        }
        if pts.len() > 2 {
            self.t.slab(&pts, col);
            if !plain {
                self.t.flat();
            }
        }
    }

    /// The point `v` (-1 to 1) of the way across, on the round edge that is `x.0` along it on one side and `x.1` on the other,
    /// and `r.0` and `r.1` out there.
    fn edge(&self, x: (f64, f64), r: (f64, f64), v: f64) -> (f64, f64) {
        let u = 0.5 * (v + 1.0);
        let r = lerp(r.0, r.1, u);
        (lerp(x.0, x.1, u) + self.bulge * r * (1.0 - v * v), v * r)
    }

    /// What is between two such edges, light on one side and dark on the other.
    fn step(&mut self, a: [(f64, f64); 2], z: [(f64, f64); 2], cols: [V3; 4]) {
        for (i, col) in cols.into_iter().enumerate() {
            let (v0, v1) = (self.lit * TONES[i], self.lit * TONES[i + 1]);
            let m = 0.5 * (v0 + v1);
            let pts = [
                self.edge(a[0], a[1], v0),
                self.edge(a[0], a[1], m),
                self.edge(a[0], a[1], v1),
                self.edge(z[0], z[1], v1),
                self.edge(z[0], z[1], m),
                self.edge(z[0], z[1], v0),
            ];
            self.piece(&pts, col, false);
        }
    }

    /// Steps that wind round it from `from` to `long`, `every` so far; `thick` is how far out they are so far along it, and
    /// `waist` how much of that is left at the end of a step. They run toward its root as it turns by `spin`.
    fn thread(&mut self, (from, long): (f64, f64), every: f64, thick: impl Fn(f64) -> f64, waist: f64, spin: f64) {
        // what lies between the steps, and its shadow on the boards
        let n = 8;
        let line = |side: f64| {
            (0..=n)
                .map(move |i| lerp(from, long, f64::from(i) / f64::from(n)))
                .map(|x| (x, side * 0.9 * thick(x)))
                .collect::<Vec<_>>()
        };
        let whole: Vec<_> = line(1.0).into_iter().chain(line(-1.0).into_iter().rev()).collect();
        self.piece(&whole, DEEP, true);
        let run = (spin / dmath::TAU).rem_euclid(1.0);
        let last = ((long - from) / every).ceil() as i32 + 1;
        for i in -1..=last {
            let x = |u: f64| (from + every * (f64::from(i) - run + u)).clamp(from, long);
            // (its far side is half a turn on; the dark is left before the next step)
            let (a, z) = ((x(0.0), x(0.5)), (x(0.78), x(1.28)));
            if z.1 - a.0 < 0.5 {
                continue;
            }
            let far = |x: (f64, f64), k: f64| (k * thick(x.0), k * thick(x.1));
            self.step([a, far(a, 1.0)], [z, far(z, waist)], ROUND);
        }
    }

    fn draw(self, fx: &mut Fx) {
        fx.tool(self.t);
    }
}

/// Draws the drill with the middle of its flange at `at`, pointing the way `dir`, turned by `spin`, `size` big. What of it is
/// lower than `floor` isn't seen.
pub fn drill(fx: &mut Fx, at: P3, dir: P3, spin: f64, size: f64, floor: Option<f64>) {
    if size < 0.06 {
        return;
    }
    let mut d = Side::new(at, dir, 0.4 * LONG, size, floor);
    d.thread(
        (4.0, LONG),
        25.0,
        |x| THICK * (1.0 - 0.72 * x / LONG - 0.28 * (x / LONG) * (x / LONG)),
        0.66,
        spin,
    );
    // black and yellow stripes that run round it
    let ring = |x: f64, r: f64| [(x, x), (r, r)];
    d.step(ring(-20.0, 33.0), ring(-5.0, 33.0), [YELLOW, YELLOW, YELLOW, SHADY]);
    let run = (spin / dmath::TAU).rem_euclid(1.0) / 3.0;
    for i in 0..4 {
        // (round it: slow at its edges and fast in the middle)
        let across = |k: f64| -dmath::cos(dmath::PI * ((f64::from(i) - 1.0) / 3.0 + run + k).clamp(0.0, 1.0));
        let (v0, v1) = (across(0.0), across(0.17));
        if v1 - v0 > 0.03 {
            let (w0, w1) = (across(0.08), across(0.25));
            let e = |x: f64, v: f64| d.edge((x, x), (33.0, 33.0), v);
            let pts = [e(-20.0, v0), e(-20.0, v1), e(-5.0, w1), e(-5.0, w0)];
            d.piece(&pts, BLACK, false);
        }
    }
    d.step(ring(-5.0, 41.0), ring(5.0, 41.0), ROUND);
    d.draw(fx);
}

/// The thread of a screw, `long` from its head at `at` to its tip, pointing down, turned by `spin`.
pub fn screw(fx: &mut Fx, at: P3, long: f64, spin: f64, floor: Option<f64>) {
    if long < 8.0 {
        return;
    }
    let mut d = Side::new(at, (0.0, 0.0, -1.0), 0.0, 1.0, floor);
    d.thread((0.0, long), 15.0, |x| 23.0 * ((long - x) / 26.0).min(1.0), 0.60, spin);
    d.draw(fx);
}

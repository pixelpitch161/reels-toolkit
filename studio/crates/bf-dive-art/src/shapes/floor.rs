//! Pieces of the stage's own floor that come loose ([`Plate`]), the holes they leave ([`Hole`], [`rift`]), and what
//! goes with both for whoever stands there ([`Plate::rides`], [`falls`], [`hangs`], [`climbs`]).
//!
//! A plate is cut out of the boards where it lies: the same planks, the same light and dark squares, the stripes and
//! the light along the stage's edge. It is built new for every frame and then moved: every way of moving it is done
//! on top of the ones before.

use bf_core::dmath;
use bf_picture::bold::px::rnd;
use bf_picture::boxlook::Solid;
use bf_picture::camera::V3;
use bf_picture::dive::air::P3;
use bf_picture::dive::cue::Sq;
use bf_picture::dive::fx::{Fx, MID, ei, eo, lerp, polar, seg, up};
use bf_picture::dive::geo::Geo;
use bf_picture::dive::moves::{Body, Scene};
use bf_picture::dive::pen::mix;

/// A point of the floor.
type P2 = (f64, f64);

/// The boards, their seams, the stripes along the edges and the bridges' steel, as the stage has them (the stripes
/// and the steel so that they look the same after [`GAIN`]).
const BOARD: V3 = [72.0, 66.0, 108.0];
const SEAM: V3 = [30.0, 25.0, 42.0];
const AMBER: V3 = [168.0, 92.0, 30.0];
const GRAPHITE: V3 = [32.0, 28.0, 38.0];
const STEEL: V3 = [88.0, 83.0, 112.0];
/// The light along the stage's edge.
const CYAN: V3 = [58.0, 232.0, 216.0];
/// How deep one board is, and how wide the light and the stripes along an edge are.
const PLANK: f64 = 25.0;
const RIM: f64 = 5.0;
const EDGE: f64 = 14.0;
/// The cut through the floor from its top down: how far each layer goes (a part of the whole), and its colour.
const LAYERS: [(f64, V3); 4] = [
    (0.26, [186.0, 164.0, 196.0]),
    (0.36, [40.0, 32.0, 52.0]),
    (0.78, [112.0, 86.0, 122.0]),
    (1.0, [60.0, 58.0, 84.0]),
];
/// How thick the floor is.
pub const THICK: f64 = 24.0;
/// How wide the dark outline round a plate is.
const INKED: f64 = 2.8;
/// The boards take the show's light better than a block does: a plate's colours are this much brighter.
const GAIN: V3 = [1.22, 1.32, 1.18];
/// A plate in its place lies this much over the boards, so a hole drawn under it is shut by it.
const OVER: f64 = 2.4;
/// What crumbles off the floor: the colour for [`Fx::chips`].
pub const CRUMB: V3 = [132.0, 116.0, 156.0];

/// What of the polygon `pts` lies inside the `window`, which has no corners that point inward.
fn clip(pts: &[P2], window: &[P2]) -> Vec<P2> {
    let turns = area(window).signum();
    let mut out = pts.to_vec();
    for (a, b) in sides(window) {
        if out.is_empty() {
            break;
        }
        let inside = |p: P2| turns * ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0));
        let had = std::mem::take(&mut out);
        for (p, q) in sides(&had) {
            let (u, v) = (inside(p), inside(q));
            if u >= 0.0 {
                out.push(p);
            }
            if (u >= 0.0) != (v >= 0.0) {
                let k = u / (u - v);
                out.push((lerp(p.0, q.0, k), lerp(p.1, q.1, k)));
            }
        }
    }
    if out.len() < 3 || area(&out).abs() < 0.5 {
        out.clear();
    }
    out
}

/// What of the line from `p` to `q` lies inside the `window`.
fn clip_line(p: P2, q: P2, window: &[P2]) -> Option<(P2, P2)> {
    let turns = area(window).signum();
    let (mut from, mut to) = (0.0f64, 1.0f64);
    for (a, b) in sides(window) {
        let inside = |p: P2| turns * ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0));
        let (u, v) = (inside(p), inside(q));
        if u < 0.0 && v < 0.0 {
            return None;
        }
        if u < 0.0 {
            from = from.max(u / (u - v));
        } else if v < 0.0 {
            to = to.min(u / (u - v));
        }
    }
    let at = |k: f64| (lerp(p.0, q.0, k), lerp(p.1, q.1, k));
    (to - from > 1e-3).then(|| (at(from), at(to)))
}

/// Twice the area of a polygon, below 0 when it turns the other way round.
fn area(pts: &[P2]) -> f64 {
    sides(pts).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum()
}

fn sides(pts: &[P2]) -> impl Iterator<Item = (P2, P2)> + '_ {
    pts.iter().copied().zip(pts.iter().copied().cycle().skip(1))
}

/// The corners of a rectangle.
fn rect(x: f64, y: f64, w: f64, h: f64) -> [P2; 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// The corners of a round one, `r` in radius.
fn disc(at: P2, r: f64) -> Vec<P2> {
    (0..28)
        .map(|i| polar(at, f64::from(i) * dmath::TAU / 28.0, r))
        .collect()
}

/// Where the points of a thing are after it has been turned, sized and moved.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    /// Where one unit along x, y and up goes, and where the floor's corner is.
    x: P3,
    y: P3,
    h: P3,
    o: P3,
}

impl Pose {
    const STILL: Pose = Pose {
        x: (1.0, 0.0, 0.0),
        y: (0.0, 1.0, 0.0),
        h: (0.0, 0.0, 1.0),
        o: (0.0, 0.0, 0.0),
    };

    fn way(&self, d: P3) -> P3 {
        let of = |a: f64, b: f64, c: f64| a * d.0 + b * d.1 + c * d.2;
        (
            of(self.x.0, self.y.0, self.h.0),
            of(self.x.1, self.y.1, self.h.1),
            of(self.x.2, self.y.2, self.h.2),
        )
    }

    fn at(&self, p: P3) -> P3 {
        let w = self.way(p);
        (w.0 + self.o.0, w.1 + self.o.1, w.2 + self.o.2)
    }

    /// This one, and then `f` done to every point: `f` keeps straight lines straight.
    fn then(&self, f: impl Fn(P3) -> P3) -> Pose {
        let zero = f((0.0, 0.0, 0.0));
        let way = |d: P3| {
            let p = f(d);
            (p.0 - zero.0, p.1 - zero.1, p.2 - zero.2)
        };
        Pose {
            x: way(self.x),
            y: way(self.y),
            h: way(self.h),
            o: f(self.o),
        }
    }
}

/// `p` turned by `a` round the line through `c` along `k`, which is one unit long.
fn round(p: P3, c: P3, k: P3, a: f64) -> P3 {
    let (co, si) = (dmath::cos(a), dmath::sin(a));
    let v = (p.0 - c.0, p.1 - c.1, p.2 - c.2);
    let x = (k.1 * v.2 - k.2 * v.1, k.2 * v.0 - k.0 * v.2, k.0 * v.1 - k.1 * v.0);
    let d = (k.0 * v.0 + k.1 * v.1 + k.2 * v.2) * (1.0 - co);
    (
        c.0 + v.0 * co + x.0 * si + k.0 * d,
        c.1 + v.1 * co + x.1 * si + k.1 * d,
        c.2 + v.2 * co + x.2 * si + k.2 * d,
    )
}

/// A piece of the stage's floor that has come loose: see the module.
///
/// ```ignore
/// let mut lid = Plate::of(s, &[q]).up(70.0 * k).tipped(0.0, 0.2 * wave(b));
/// Hole::of(s, &[q]).draw(fx);
/// lid.ring(s, foe);
/// lid.draw(fx);
/// // and in `body`, for who == foe: the same plate, and
/// lid.rides(s, foe, s.at(q))
/// ```
#[derive(Clone, Debug)]
pub struct Plate {
    /// What is seen on its top: the corners of each piece, how high it lies over the boards, its colour and its own
    /// light.
    top: Vec<(Vec<P2>, f64, V3, V3)>,
    /// Its whole shape in pieces, and the pieces of its outline.
    shape: Vec<Vec<P2>>,
    rim: Vec<(P2, P2)>,
    /// How thick it is, and what its sides and its underside are painted with.
    thick: f64,
    side: Option<V3>,
    under: Option<V3>,
    /// Lit windows in its sides: their colour, and a seed for which of them are lit.
    windows: Option<(V3, u64)>,
    pose: Pose,
    /// Whether it lies where it was cut.
    lies: bool,
    /// The stage's left and right edge and how deep it is.
    stage: P3,
}

/// The stage's left and right edge and how deep it is.
fn stage(s: &Scene) -> P3 {
    (s.geo.x0, s.geo.x1(), s.geo.depth())
}

/// `col` as the boards show it, `gain` more in the sides' lamps.
fn lit(col: V3, gain: f64) -> V3 {
    std::array::from_fn(|c| col[c] * GAIN[c] * gain)
}

/// How much brighter level boards are at `p` for the sides' lamps that glint on them: near both ends, a little to the
/// front. (In steps, so that there are few colours.)
fn glint((x0, x1, deep): P3, p: P3) -> f64 {
    let side = (2.0 * (p.0 - x0) / (x1 - x0) - 1.0).abs();
    let far = (p.1 / deep - 0.55) / 0.3;
    let k = seg(side, 0.45, 0.8) * dmath::exp(-far * far);
    let back = 1.0 - seg(p.1 / deep, 0.0, 0.5);
    1.0 + 0.3 * (4.0 * k).round() / 4.0 - 0.16 * (4.0 * back).round() / 4.0
}

impl Plate {
    /// These squares of the stage as one stiff plate. (A gap among them is left out.)
    pub fn of(s: &Scene, squares: &[Sq]) -> Plate {
        let mut plate = Plate {
            top: Vec::new(),
            shape: Vec::new(),
            rim: Vec::new(),
            thick: THICK,
            side: None,
            under: None,
            windows: None,
            pose: Pose::STILL,
            lies: true,
            stage: stage(s),
        };
        let geo = s.geo;
        let its = |c: i32, r: i32| geo.on(c, r) && squares.iter().any(|q| (i32::from(q.c), i32::from(q.r)) == (c, r));
        let fine = squares.len() <= 12;
        for (i, q) in squares.iter().enumerate() {
            let (c, r) = (i32::from(q.c), i32::from(q.r));
            if !geo.on(c, r) || squares[..i].contains(q) {
                continue;
            }
            let (x, y, ..) = geo.sq_rect(f64::from(c), f64::from(r), 0.0);
            let whole = rect(x, y, Geo::SQ, Geo::SQ);
            plate.shape.push(whole.to_vec());
            for (n, (a, b)) in sides(&whole).enumerate() {
                let (dc, dr) = [(0, -1), (1, 0), (0, 1), (-1, 0)][n];
                if !its(c + dc, r + dr) {
                    plate.rim.push((a, b));
                }
            }
            plate.boards(geo, (c, r), (x, y), fine);
        }
        plate
    }

    /// All of the stage inside the polygon `corners`, which has none that points inward: half of the stage, a corner
    /// of a square, a strip of it.
    pub fn cut(s: &Scene, corners: &[P2]) -> Plate {
        let all: Vec<Sq> = (s.geo.squares())
            .filter(|&(c, r)| {
                let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
                !clip(&rect(x, y, w, h), corners).is_empty()
            })
            .map(|(c, r)| Sq::new(c as i8, r as i8))
            .collect();
        Plate::of(s, &all).only(corners)
    }

    /// The round piece of the floor `r` in radius round `at`.
    pub fn round(s: &Scene, at: P2, r: f64) -> Plate {
        Plate::cut(s, &disc(at, r))
    }

    /// One block of these cells `(column, row)`, counted from the floor point `corner`, each `side` big, its corners
    /// cut a little.
    pub(super) fn blocks(s: &Scene, cells: &[(i32, i32)], corner: P2, side: f64, col: V3) -> Plate {
        let mut plate = Plate::of(s, &[]);
        let is = |c: i32, r: i32| cells.contains(&(c, r));
        for &(c, r) in cells {
            let (x, y) = (corner.0 + side * f64::from(c), corner.1 + side * f64::from(r));
            let quad = rect(x, y, side, side);
            let free = [!is(c, r - 1), !is(c + 1, r), !is(c, r + 1), !is(c - 1, r)];
            // each corner lies between the side before it and the one after it
            let mut pts: Vec<(P2, bool)> = Vec::new();
            for (i, &p) in quad.iter().enumerate() {
                let (before, after) = (free[(i + 3) % 4], free[i]);
                if before && after {
                    let (a, z) = (quad[(i + 3) % 4], quad[(i + 1) % 4]);
                    let cut = |q: P2| (lerp(p.0, q.0, 0.3), lerp(p.1, q.1, 0.3));
                    pts.push((cut(a), true));
                    pts.push((cut(z), after));
                } else {
                    pts.push((p, after));
                }
            }
            for i in 0..pts.len() {
                if pts[i].1 {
                    plate.rim.push((pts[i].0, pts[(i + 1) % pts.len()].0));
                }
            }
            let pts: Vec<P2> = pts.into_iter().map(|p| p.0).collect();
            plate.top.push((pts.clone(), 0.0, col, col.map(|v| 0.22 * v)));
            plate.shape.push(pts);
        }
        plate
    }

    /// Whether there is nothing of it.
    pub fn is_empty(&self) -> bool {
        self.shape.is_empty()
    }

    /// How far to the front it reaches where it was cut, and how thick it is.
    pub(super) fn front(&self) -> f64 {
        self.shape
            .iter()
            .flatten()
            .map(|p| p.1)
            .fold(f64::NEG_INFINITY, f64::max)
    }

    pub(super) fn depth(&self) -> f64 {
        self.thick
    }

    /// What of it lies inside the polygon `corners` (floor points where it was cut).
    pub fn only(mut self, corners: &[P2]) -> Plate {
        for piece in &mut self.top {
            piece.0 = clip(&piece.0, corners);
        }
        self.top.retain(|p| !p.0.is_empty());
        let mut rim: Vec<(P2, P2)> = self.rim.iter().filter_map(|l| clip_line(l.0, l.1, corners)).collect();
        let turns = area(corners) > 0.0;
        for (a, b) in sides(corners) {
            let (a, b) = if turns { (a, b) } else { (b, a) };
            rim.extend(self.shape.iter().filter_map(|q| clip_line(a, b, q)));
        }
        self.rim = rim;
        self.shape = self
            .shape
            .iter()
            .map(|q| clip(q, corners))
            .filter(|q| !q.is_empty())
            .collect();
        self
    }

    /// The boards of square `(c, r)`, whose corner is at `(x, y)`.
    fn boards(&mut self, geo: &Geo, (c, r): (i32, i32), (x, y): P2, fine: bool) {
        const SQ: f64 = Geo::SQ;
        let mut lay = |pts: Vec<P2>, h: f64, col: V3, light: V3| self.top.push((pts, h, col, light));
        let none = [0.0; 3];
        if geo.is_bridge(c, r) {
            let dark = |k: f64| mix(STEEL, none, k);
            lay(rect(x, y, SQ, SQ).to_vec(), 0.0, dark(0.52), none);
            for i in 0..10 {
                lay(
                    rect(x + 10.0 * f64::from(i) + 2.0, y, 6.0, SQ).to_vec(),
                    0.3,
                    dark(0.12),
                    none,
                );
            }
            for i in 0..4 {
                lay(
                    rect(x, y + 25.0 * f64::from(i) + 10.0, SQ, 5.0).to_vec(),
                    0.5,
                    STEEL,
                    none,
                );
            }
        } else {
            lay(rect(x, y, SQ, SQ).to_vec(), 0.0, SEAM, none);
            // the same planks with the same tones as in the floor
            let plank = |i: u64| {
                let shift = 170.0 * rnd(7, i);
                let tone = move |at: f64| 0.94 + 0.12 * rnd(i * 31 + 5, ((at + shift) / 230.0).floor() as u64);
                let joint = ((x + shift) / 230.0).floor() * 230.0 + 230.0 - shift;
                (tone, joint)
            };
            let first = (y / PLANK).round() as u64;
            let mean = (first..first + 4)
                .map(|i| {
                    let (tone, joint) = plank(i);
                    let u = ((joint - x) / SQ).clamp(0.0, 1.0);
                    u * tone(x) + (1.0 - u) * tone(x + SQ - 0.1)
                })
                .sum::<f64>()
                / 4.0;
            let edge = !(geo.on(c - 1, r) && geo.on(c + 1, r) && geo.on(c, r + 1));
            let warm = if edge { [1.09, 0.99, 0.90] } else { [1.0; 3] };
            let lighter = if ((x + y) / SQ).round() as i64 % 2 == 0 {
                1.06
            } else {
                0.94
            };
            for i in 0..4u64 {
                let (tone, joint) = plank(first + i);
                let (y0, y1) = (y + PLANK * i as f64, y + PLANK * (i + 1) as f64);
                let (y0, y1) = (if i == 0 { y0 + 1.5 } else { y0 }, if i == 3 { y1 - 1.5 } else { y1 });
                let (left, right) = (x + 1.5, x + SQ - 1.5);
                let cut = joint.clamp(left, right);
                for (a, b) in [(left, cut), (cut, right)] {
                    if b - a < 1.0 {
                        continue;
                    }
                    let k = tone((a + b) / 2.0) / mean * lighter;
                    let col: V3 = std::array::from_fn(|j| BOARD[j] * k * warm[j]);
                    lay(rect(a, y0, b - a, y1 - y0).to_vec(), 0.2, col, none);
                    if fine && i > 0 {
                        lay(rect(a, y0, b - a, 3.4).to_vec(), 0.4, mix(col, SEAM, 0.3), none);
                    }
                    if fine && a == cut && cut > left {
                        lay(rect(a, y0, 2.6, y1 - y0).to_vec(), 0.45, mix(col, SEAM, 0.4), none);
                    }
                }
            }
        }
        // the light and the stripes along the stage's edge
        for (dc, dr) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
            if geo.on(c + dc, r + dr) || r + dr < 0 {
                continue;
            }
            // `u` along the edge, `v` in from it
            let at = |u: f64, v: f64| match (dc, dr) {
                (-1, _) => (x + v, y + u),
                (1, _) => (x + SQ - v, y + u),
                (_, 1) => (x + u, y + SQ - v),
                _ => (x + u, y + v),
            };
            let band = |a: f64, b: f64, v0: f64, v1: f64, lean: f64| {
                vec![at(a, v0), at(b, v0), at(b + lean, v1), at(a + lean, v1)]
            };
            if !geo.is_bridge(c, r) {
                lay(band(0.0, SQ, RIM, EDGE, 0.0), 0.5, GRAPHITE, none);
                for i in 0..5 {
                    let a = 20.0 * f64::from(i);
                    // (they all lean the same way on the stage)
                    let (a, lean) = if (dc, dr) == (1, 0) || (dc, dr) == (0, 1) {
                        (a + 9.0, -9.0)
                    } else {
                        (a, 9.0)
                    };
                    lay(band(a, a + 9.0, RIM, EDGE, lean), 0.7, AMBER, none);
                }
            }
            lay(
                band(0.0, SQ, 0.0, RIM, 0.0),
                0.8,
                [20.0, 30.0, 34.0],
                CYAN.map(|v| 0.8 * v),
            );
        }
    }

    // ---- what it is like

    /// How thick it is: [`THICK`] by itself; about 8 for cloth, 200 for a tower.
    pub fn thick(mut self, thick: f64) -> Plate {
        self.thick = thick;
        self
    }

    /// Its sides in one colour instead of the cut through the boards.
    pub fn sides(mut self, col: V3) -> Plate {
        self.side = Some(col);
        self
    }

    /// Its underside in one colour: a page, an envelope, a carpet.
    pub fn lined(mut self, col: V3) -> Plate {
        self.under = Some(col);
        self
    }

    /// Rows of windows in its sides, most of them lit in `col`: with `.thick(h).sides(blue)` a tower.
    pub fn windows(mut self, col: V3, seed: u64) -> Plate {
        self.windows = Some((col, seed));
        self
    }

    /// The polygon `pts` (floor points where it was cut) painted on its top in `col`, with `light` of its own.
    pub fn paint(mut self, pts: &[P2], col: V3, light: V3) -> Plate {
        let h = 1.4 + 0.02 * self.top.len() as f64;
        self.top.push((pts.to_vec(), h.min(6.0), col, light));
        self
    }

    /// Its top painted `k` (0 to 1) of the way to `col`: the planks stay to be seen.
    pub fn painted(mut self, col: V3, k: f64) -> Plate {
        let bright = |c: V3| (c[0] + c[1] + c[2]).max(1.0);
        for (_, _, c, _) in &mut self.top {
            let tone = (bright(*c) / bright(BOARD)).min(1.3);
            *c = mix(*c, col.map(|v| v * tone), k);
        }
        self
    }

    /// Its top lit up in `col`, `k` strong (0 to 1), as a square of light is.
    pub fn glowing(mut self, col: V3, k: f64) -> Plate {
        let bright = |c: V3| (c[0] + c[1] + c[2]).max(1.0);
        for (_, _, c, light) in &mut self.top {
            let tone = (bright(*c) / bright(BOARD)).min(1.2);
            *light = std::array::from_fn(|j| light[j].max(0.0) + col[j] * 0.72 * k * tone);
            *c = c.map(|v| v * (1.0 - 0.5 * k));
        }
        self
    }

    /// The ring of fighter `who`, who stood at floor point `at` when it was cut, on its top. (The frame's own ring
    /// stays on the floor below: [`Plate::rides`] puts it out.)
    pub fn ring(mut self, s: &Scene, who: usize, at: P2) -> Plate {
        const N: u32 = 20;
        let (col, r) = (s.ring(who), Geo::BALL_R);
        self.top.push((disc(at, 1.02 * r), 1.0, [34.0, 28.0, 50.0], [0.0; 3]));
        for i in 0..N {
            let a = |k: u32| f64::from(k) * dmath::TAU / f64::from(N);
            let quad = vec![
                polar(at, a(i), r),
                polar(at, a(i + 1), r),
                polar(at, a(i + 1), 1.19 * r),
                polar(at, a(i), 1.19 * r),
            ];
            self.top.push((quad, 1.2, col.map(|v| 0.4 * v), col.map(|v| 0.72 * v)));
        }
        self
    }

    // ---- how it moves

    /// The middle of the floor it was cut from.
    pub fn mid(&self) -> P2 {
        let all = || self.shape.iter().flatten();
        let fold = |of: fn(&P2) -> f64| {
            let (a, b) = all()
                .map(of)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |s, v| (s.0.min(v), s.1.max(v)));
            0.5 * (a + b)
        };
        if self.shape.is_empty() {
            return (0.0, 0.0);
        }
        (fold(|p| p.0), fold(|p| p.1))
    }

    /// Where the point `p` of it is now: a floor point where it was cut, and a height over its boards.
    pub fn at(&self, p: P3) -> P3 {
        self.pose.at(p)
    }

    fn done(mut self, f: impl Fn(P3) -> P3) -> Plate {
        self.pose = self.pose.then(f);
        self.lies = false;
        self
    }

    /// Moved by `by`.
    pub fn moved(self, by: P3) -> Plate {
        self.done(|p| (p.0 + by.0, p.1 + by.1, p.2 + by.2))
    }

    /// Lifted by `h`.
    pub fn up(self, h: f64) -> Plate {
        self.moved((0.0, 0.0, h))
    }

    /// Moved until its middle is at `to`: a floor point and the height of its boards there.
    pub fn to(self, to: P3) -> Plate {
        let m = self.mid();
        let now = self.at((m.0, m.1, 0.0));
        self.moved((to.0 - now.0, to.1 - now.1, to.2 - now.2))
    }

    /// Turned about the upright through its middle, clockwise as one looks down on it.
    pub fn turned(self, by: f64) -> Plate {
        let m = self.mid();
        let c = self.at((m.0, m.1, 0.0));
        self.turned_round((c.0, c.1), by)
    }

    /// Turned about the upright at floor point `at`.
    pub fn turned_round(self, at: P2, by: f64) -> Plate {
        self.done(|p| round(p, up(at, 0.0), (0.0, 0.0, 1.0), by))
    }

    /// Tipped about its middle: the end that lies toward `way` (an angle over the floor) goes up, by `by`.
    pub fn tipped(self, way: f64, by: f64) -> Plate {
        let m = self.mid();
        let c = self.at((m.0, m.1, 0.0));
        self.hinged(c, way, by)
    }

    /// Turned up like a lid or a page round the line that runs through `at` across the `way`: what lies on that side
    /// of it goes up by `by` (half a turn: it lies upside down on the other side).
    pub fn hinged(self, at: P3, way: f64, by: f64) -> Plate {
        let axis = (dmath::sin(way), -dmath::cos(way), 0.0);
        self.done(|p| round(p, at, axis, by))
    }

    /// `k` of its size, about its middle.
    pub fn sized(self, k: f64) -> Plate {
        let m = self.mid();
        let c = self.at((m.0, m.1, 0.0));
        self.done(|p| (lerp(c.0, p.0, k), lerp(c.1, p.1, k), lerp(c.2, p.2, k)))
    }

    // ---- who stands on it

    /// What it does to the ball of fighter `who`, who stood at floor point `on` when it was cut: it is glued to it,
    /// rides along and tips and turns with it. For [`Art::body`](bf_picture::dive::moves::Art), whatever the rules do
    /// to that one at the same time. (Upright all the way: `Body { roll: 0.0, ..plate.rides(…) }`.)
    pub fn rides(&self, s: &Scene, who: usize, on: P2) -> Body {
        if self.lies {
            return Body::SAME;
        }
        let (now, was) = (self.at((on.0, on.1, MID)), s.mid(who));
        let (u, x) = (self.pose.way((0.0, 0.0, 1.0)), self.pose.way((1.0, 0.0, 0.0)));
        let long = (u.0 * u.0 + u.1 * u.1 + u.2 * u.2).sqrt().max(1e-6);
        // (how it leans on the screen: up there is up and to the back)
        let roll = dmath::atan2(u.0, (u.2 - u.1) * std::f64::consts::FRAC_1_SQRT_2);
        let turn = if u.2 > 0.3 * long { dmath::atan2(x.1, x.0) } else { 0.0 };
        Body {
            // (a ball is sized about its foot)
            by: (now.0 - was.0, now.1 - was.1, now.2 - was.2 + MID * (1.0 - long)),
            roll: roll.to_degrees(),
            turn: turn.to_degrees(),
            scale: long,
            ring: 0.0,
            ..Body::SAME
        }
    }

    // ---- and how it is drawn

    /// Draws it, with its shadow.
    pub fn draw(&self, fx: &mut Fx) {
        let mut paint = Paint::default();
        let pose = &self.pose;
        let n = pose.way((0.0, 0.0, 1.0));
        let (over, under) = ([n.0, n.1, n.2], [-n.0, -n.1, -n.2]);
        let at = |p: P2, h: f64| {
            let q = pose.at((p.0, p.1, h));
            up((q.0, q.1), q.2 + OVER)
        };
        let lay = |pts: &[P2], h: f64| -> Vec<P3> { pts.iter().map(|&p| at(p, h)).collect() };
        let level = n.2 > 0.96;
        for (pts, h, col, light) in &self.top {
            let pts = lay(pts, *h);
            let gain = if level { glint(self.stage, pts[0]) } else { 1.0 };
            paint.face(lit(*col, gain), *light, pts, over);
        }
        for (a, b) in &self.rim {
            let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-9);
            let t = ((b.0 - a.0) / l, (b.1 - a.1) / l);
            // (it runs round the plate with the plate on its right)
            let out = (t.1, -t.0);
            let w = pose.way((out.0, out.1, 0.0));
            let way = [w.0, w.1, w.2];
            let quad = |a: P2, b: P2, h0: f64, h1: f64| vec![at(a, h0), at(b, h0), at(b, h1), at(a, h1)];
            let mut from = 0.0;
            match self.side {
                Some(col) => paint.face(col, [0.0; 3], quad(*a, *b, 0.0, -self.thick), way),
                None => {
                    for (to, col) in LAYERS {
                        paint.face(col, [0.0; 3], quad(*a, *b, -from * self.thick, -to * self.thick), way);
                        from = to;
                    }
                }
            }
            if let Some((col, seed)) = self.windows {
                let (many, floors) = ((l / 32.0).round().max(1.0), ((self.thick - 10.0) / 34.0).floor());
                let one = l / many;
                for i in 0..(many * floors.max(0.0)) as u64 {
                    let (c, r) = ((i % many as u64) as f64, (i / many as u64) as f64);
                    let p = |u: f64| (a.0 + t.0 * u + 0.8 * out.0, a.1 + t.1 * u + 0.8 * out.1);
                    let (u, h) = ((c + 0.24) * one, -14.0 - 34.0 * r);
                    let lit = rnd(seed + (a.0 + 7.0 * a.1) as u64, i) < 0.72;
                    let light = if lit { col.map(|v| 0.9 * v) } else { [14.0, 18.0, 44.0] };
                    paint.face([0.0; 3], light, quad(p(u), p(u + 0.52 * one), h, h - 18.0), way);
                }
            }
            if self.lies {
                continue;
            }
            // the dark outline: what shows of a slightly bigger one behind it
            let e = INKED;
            let far = |p: P2, k: f64| (p.0 + e * (out.0 + k * t.0), p.1 + e * (out.1 + k * t.1));
            let (fa, fb) = (far(*a, -1.0), far(*b, 1.0));
            let back = way.map(|v| -v);
            paint.ink(quad(fa, fb, e, -self.thick - e), back);
            let strip = |h: f64| vec![at(*a, h), at(*b, h), at(fb, h), at(fa, h)];
            paint.ink(strip(e), under);
            paint.ink(strip(-self.thick - e), over);
        }
        for piece in self.shape.iter().filter(|_| !self.lies) {
            if let Some(col) = self.under {
                paint.face(col, [0.0; 3], lay(piece, -self.thick), under);
                continue;
            }
            // from below: dark ply between steel joists
            paint.face([58.0, 48.0, 78.0], [0.0; 3], lay(piece, -self.thick), under);
            let (x, y) = piece
                .iter()
                .fold((f64::INFINITY, f64::INFINITY), |s, p| (s.0.min(p.0), s.1.min(p.1)));
            let corner = (
                (x / Geo::SQ + 0.01).floor() * Geo::SQ,
                (y / Geo::SQ + 0.01).floor() * Geo::SQ,
            );
            for (r, col) in [
                ((0.0, 0.0, 100.0, 9.0), [120.0, 122.0, 156.0]),
                ((0.0, 91.0, 100.0, 9.0), [120.0, 122.0, 156.0]),
                ((26.0, 9.0, 9.0, 82.0), [92.0, 88.0, 122.0]),
                ((66.0, 9.0, 9.0, 82.0), [92.0, 88.0, 122.0]),
            ] {
                let joist = clip(&rect(corner.0 + r.0, corner.1 + r.1, r.2, r.3), piece);
                if !joist.is_empty() {
                    paint.face(col, [0.0; 3], lay(&joist, -self.thick - 0.6), under);
                }
            }
        }
        for block in paint.solids {
            fx.block(block);
        }
        if !self.lies {
            let faces: Vec<_> = self
                .shape
                .iter()
                .map(|piece| (lay(piece, -1.0), [0.0, 0.0, -1.0]))
                .collect();
            let high = faces.iter().flat_map(|f| &f.0).map(|p| p.2).fold(0.0, f64::max);
            fx.block(Solid {
                faces,
                albedo: [0.0; 3],
                emit: [0.0; 3],
                rimk: 0.0,
                shadow: true,
                soft: 3.0 + 0.12 * high,
            });
        }
    }
}

// ---- the floor bends

/// A round lump in the floor at `at`, `r` in radius and `high`: something is under the boards. (Whoever stands there
/// needs `Body::up(high)`.) With `at` moving on it runs along under them.
pub fn lump(fx: &mut Fx, s: &Scene, at: P2, r: f64, high: f64) {
    if high <= 0.5 || r < 5.0 {
        return;
    }
    let near: Vec<Sq> = (s.geo.squares())
        .map(|(c, r)| Sq::new(c as i8, r as i8))
        .filter(|&q| {
            let m = s.at(q);
            (m.0 - at.0).abs() < r + 50.0 && (m.1 - at.1).abs() < r + 50.0
        })
        .collect();
    let rise = |p: P2| {
        let u = dmath::hypot(p.0 - at.0, p.1 - at.1) / r;
        if u >= 1.0 {
            0.0
        } else {
            high * (0.5 + 0.5 * dmath::cos(dmath::PI * u))
        }
    };
    let mut paint = Paint::default();
    const N: i32 = 7;
    let (step, round) = (r / f64::from(N), disc(at, r));
    for (pts, h, col, light) in Plate::of(s, &near).top {
        let to = |of: fn(&P2) -> f64, k: f64| pts.iter().map(of).fold(k, if k > 0.0 { f64::min } else { f64::max });
        let (x0, x1) = (to(|p| p.0, f64::INFINITY), to(|p| p.0, f64::NEG_INFINITY));
        let (y0, y1) = (to(|p| p.1, f64::INFINITY), to(|p| p.1, f64::NEG_INFINITY));
        for i in -N..N {
            let (xa, xb) = (at.0 + step * f64::from(i), at.0 + step * f64::from(i + 1));
            if xb <= x0 || xa >= x1 {
                continue;
            }
            for j in -N..N {
                let (ya, yb) = (at.1 + step * f64::from(j), at.1 + step * f64::from(j + 1));
                let m = ((xa + xb) / 2.0, (ya + yb) / 2.0);
                if yb <= y0 || ya >= y1 || dmath::hypot(m.0 - at.0, m.1 - at.1) > r + 0.7 * step {
                    continue;
                }
                let tile = clip(&clip(&rect(xa, ya, step, step), &pts), &round);
                if tile.is_empty() {
                    continue;
                }
                // how steep it is there: light from the back left, dark to the front right
                let slope = (
                    (rise((xb, m.1)) - rise((xa, m.1))) / step,
                    (rise((m.0, yb)) - rise((m.0, ya))) / step,
                );
                let l = (slope.0 * slope.0 + slope.1 * slope.1 + 1.0).sqrt();
                let shade = (0.35 * slope.0 + 0.55 * slope.1) / l;
                let tone = 1.08 + (7.0 * shade).round() / 7.0;
                let lay: Vec<P3> = tile.iter().map(|&p| up(p, OVER + h + rise(p))).collect();
                let gain = glint(stage(s), up(at, 0.0)) * tone.max(0.3);
                paint.face(lit(col, gain), light, lay, [0.0, 0.0, 1.0]);
            }
        }
    }
    // (nothing black shines through between the pieces)
    for i in -N..N {
        for j in -N..N {
            let (x, y) = (at.0 + step * f64::from(i) - 0.3, at.1 + step * f64::from(j) - 0.3);
            let tile = clip(&rect(x, y, step + 0.6, step + 0.6), &disc(at, r - 1.0));
            if !tile.is_empty() {
                let lay = tile.iter().map(|&p| up(p, OVER - 2.6 + rise(p))).collect();
                paint.face(lit(BOARD, 0.6), [0.0; 3], lay, [0.0, 0.0, 1.0]);
            }
        }
    }
    // (a dark foot, so that it stands out from the boards)
    let foot = disc(at, r + 3.0);
    paint.ink(foot.iter().map(|&p| up(p, 1.2)).collect(), [0.0, 0.0, 1.0]);
    for block in paint.solids {
        fx.block(block);
    }
}

/// The floor round square `q` bent up like a funnel, two rings deep, `k` of the way (0 flat, 1 steep): the squares
/// with their plates, `inner` and `outer` the colours they glow in. Whoever stands on one of them rides on it.
pub fn funnel(s: &Scene, q: Sq, k: f64, inner: V3, outer: V3) -> Vec<(Sq, Plate)> {
    let on = s.at(q);
    (s.geo.squares())
        .map(|(c, r)| Sq::new(c as i8, r as i8))
        .filter_map(|sq| {
            let ring = (sq.c - q.c).abs().max((sq.r - q.r).abs());
            if !(1..=2).contains(&ring) {
                return None;
            }
            let (m, far) = (s.at(sq), f64::from(ring - 1));
            let way = dmath::atan2(m.1 - on.1, m.0 - on.0);
            let col = if ring == 1 { inner } else { outer };
            let plate = Plate::of(s, &[sq])
                .painted(col, 0.6 * k)
                .glowing(col, 0.25 * k)
                .tipped(way, 0.42 * k)
                .up((18.0 + 42.0 * far) * k);
            Some((sq, plate))
        })
        .collect()
}

// ---- pieces that hang together

/// `squares` cut across into `parts` links that hang together like a chain, along the `way` (an angle over the floor)
/// from floor point `from`, `long` in all; link `i` is tilted up by `tilt(i)`. A row in pleats: `tilt` by turns `a`
/// and `-a`. A corner that curls up: `tilt` growing from link to link. Whoever stood on it rides on the link it stood
/// on; and what comes after the row goes to `chain.last()…at(…)`, the end of the last link.
pub fn chain(
    s: &Scene,
    squares: &[Sq],
    from: P2,
    way: f64,
    long: f64,
    parts: usize,
    tilt: impl Fn(usize) -> f64,
) -> Vec<Plate> {
    let whole = Plate::of(s, squares);
    let l = long / parts.max(1) as f64;
    let (d, n) = ((dmath::cos(way), dmath::sin(way)), (-dmath::sin(way), dmath::cos(way)));
    const WIDE: f64 = 2000.0;
    let mut now = up(from, 0.0);
    (0..parts)
        .map(|i| {
            let p = polar(from, way, l * i as f64);
            let q = polar(p, way, l);
            let side = |p: P2, w: f64| (p.0 + n.0 * w, p.1 + n.1 * w);
            let a = tilt(i);
            let link = whole
                .clone()
                .only(&[side(p, -WIDE), side(q, -WIDE), side(q, WIDE), side(p, WIDE)])
                .hinged(up(p, 0.0), way, a)
                .moved((now.0 - p.0, now.1 - p.1, now.2));
            let (co, si) = (dmath::cos(a), dmath::sin(a));
            now = (now.0 + d.0 * l * co, now.1 + d.1 * l * co, now.2 + l * si);
            link
        })
        .collect()
}

// ---- what lies under the floor

/// Where the camera is while it shows the whole stage. (In a move it may be a little nearer.)
fn eye(s: &Scene) -> P3 {
    let (x, y, z) = s.geo.whole();
    let far = 1925.0 / z * std::f64::consts::FRAC_1_SQRT_2;
    (x, y + far, 17.5 + far)
}

/// The point of the floor through which the camera sees `p`, which lies under it.
fn seen(eye: P3, p: P3) -> P2 {
    let t = -p.2 / (eye.2 - p.2);
    (lerp(p.0, eye.0, t), lerp(p.1, eye.1, t))
}

impl Plate {
    /// It has sunk `d` straight down into the hole it was cut from: what the camera sees of it down there. Draw its
    /// [`Hole`] with `deep(d)` before it. (It stays level: don't move it after that.)
    pub fn sunk(mut self, s: &Scene, d: f64) -> Plate {
        if d <= 0.0 {
            return self;
        }
        let eye = eye(s);
        let dark = 1.0 / (1.0 + d / 170.0);
        let mut top = Vec::new();
        for (pts, h, col, light) in &self.top {
            let there: Vec<P2> = pts.iter().map(|&p| seen(eye, up(p, -d))).collect();
            for hole in &self.shape {
                let pts = clip(&there, hole);
                if !pts.is_empty() {
                    top.push((pts, 2.0 + h, col.map(|v| v * dark), light.map(|v| v * dark)));
                }
            }
        }
        self.top = top;
        self.rim.clear();
        self.shape.clear();
        self
    }
}

/// An open hole in the floor: black, with the cut through the boards on its far side and a lit rim. Any set of
/// squares is one hole, without lines between them. It lies over whatever is painted on the boards, rings too.
///
/// ```ignore
/// Hole::of(s, &t.sq).open(eo(seg(b, -2.0, -1.6))).draw(fx);
/// ```
#[derive(Clone, Debug)]
pub struct Hole {
    shape: Vec<Vec<P2>>,
    rim: Vec<(P2, P2)>,
    eye: P3,
    deep: f64,
    edge: V3,
    glow: V3,
    torn: f64,
    /// Its rim is this much of its width: thin while it opens.
    full: f64,
}

impl Hole {
    fn new(s: &Scene, plate: Plate) -> Hole {
        Hole {
            shape: plate.shape,
            rim: plate.rim,
            eye: eye(s),
            deep: 46.0,
            edge: [176.0, 158.0, 196.0],
            glow: [0.0; 3],
            torn: 0.0,
            full: 1.0,
        }
    }

    /// These squares.
    pub fn of(s: &Scene, squares: &[Sq]) -> Hole {
        Hole::new(s, Plate::of(s, squares))
    }

    /// A round one, `r` in radius round `at`.
    pub fn round(s: &Scene, at: P2, r: f64) -> Hole {
        Hole::new(s, Plate::round(s, at, r.max(1.0)))
    }

    /// What was under this plate where it was cut.
    pub fn under(s: &Scene, plate: &Plate) -> Hole {
        Hole::new(s, plate.clone())
    }

    /// Open `k` of the way (0 shut, 1 open), from its middle.
    pub fn open(mut self, k: f64) -> Hole {
        let all = || self.shape.iter().flatten();
        let fold = |of: fn(&P2) -> f64| {
            let (a, b) = all()
                .map(of)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |s, v| (s.0.min(v), s.1.max(v)));
            0.5 * (a + b)
        };
        let (mid, k) = ((fold(|p| p.0), fold(|p| p.1)), k.clamp(0.0, 1.0));
        let to = |p: P2| (lerp(mid.0, p.0, k), lerp(mid.1, p.1, k));
        self.shape = if k < 0.01 {
            Vec::new()
        } else {
            self.shape.iter().map(|q| q.iter().map(|&p| to(p)).collect()).collect()
        };
        self.rim = self.rim.iter().map(|&(a, b)| (to(a), to(b))).collect();
        self.full = (2.5 * k).min(1.0);
        self
    }

    /// How far down its far wall is seen before it is black.
    pub fn deep(mut self, d: f64) -> Hole {
        self.deep = d;
        self
    }

    /// The colour of its lit rim.
    pub fn rim(mut self, col: V3) -> Hole {
        self.edge = col;
        self
    }

    /// Something burns, shines or lies deep down in it: its light on the walls, `k` strong.
    pub fn glowing(mut self, col: V3, k: f64) -> Hole {
        self.glow = col.map(|v| v * k);
        self
    }

    /// Its edge broken out, `k` (0 to 1) ragged, not cut.
    pub fn torn(mut self, k: f64) -> Hole {
        self.torn = k;
        self
    }

    /// Draws it: before what falls into it or comes out.
    pub fn draw(&self, fx: &mut Fx) {
        if self.shape.is_empty() {
            return;
        }
        let mut paint = Paint::default();
        const N: [f64; 3] = [0.0, 0.0, 1.0];
        let flat = |pts: &[P2], h: f64| -> Vec<P3> { pts.iter().map(|&p| up(p, h)).collect() };
        let black = [5.0, 3.0, 10.0];
        for q in &self.shape {
            paint.face(
                [0.0; 3],
                std::array::from_fn(|c| black[c] + 0.55 * self.glow[c]),
                flat(q, 0.6),
                N,
            );
        }
        // the walls: what the camera sees of them through the hole
        let lit = self.glow.iter().sum::<f64>() > 1.0;
        let mut layers: Vec<(f64, f64, V3, V3)> = Vec::new();
        let mut from = 0.0;
        for (to, col) in LAYERS {
            layers.push((from * THICK, to * THICK, col.map(|v| 1.25 * v), [0.0; 3]));
            from = to;
        }
        let below = (self.deep - THICK).max(0.0);
        for i in 0..4 {
            let (a, b) = (f64::from(i) / 4.0, f64::from(i + 1) / 4.0);
            let col = mix([46.0, 40.0, 66.0], black, a);
            let light = if lit {
                self.glow.map(|v| v * lerp(0.1, 0.5, a))
            } else {
                [0.0; 3]
            };
            layers.push((THICK + a * below, THICK + b * below, col, light));
        }
        for (a, b) in &self.rim {
            for &(d0, d1, col, light) in &layers {
                let d1 = d1.min(self.deep);
                if d1 <= d0 {
                    continue;
                }
                let at = |p: P2, d: f64| seen(self.eye, up(p, -d));
                let quad = [at(*a, d0), at(*b, d0), at(*b, d1), at(*a, d1)];
                for q in &self.shape {
                    let pts = clip(&quad, q);
                    if !pts.is_empty() {
                        paint.face(col, light, flat(&pts, 0.9), N);
                    }
                }
            }
        }
        // the rim, and what has broken out of it
        for (i, (a, b)) in self.rim.iter().enumerate() {
            let l = dmath::hypot(b.0 - a.0, b.1 - a.1);
            if l < 0.5 {
                continue;
            }
            let t = ((b.0 - a.0) / l, (b.1 - a.1) / l);
            let out = |p: P2, d: f64| (p.0 + t.1 * d, p.1 - t.0 * d);
            let own = self.edge.map(|v| 0.55 * v);
            let w = 3.6 * self.full;
            if self.torn <= 0.0 {
                paint.face(own, own, flat(&[*a, *b, out(*b, w), out(*a, w)], 1.5), N);
                continue;
            }
            let parts = (l / 16.0).ceil().max(1.0) as u64;
            let bite = |k: u64| {
                if k == 0 || k == parts {
                    1.0
                } else {
                    self.full * self.torn * 13.0 * rnd(77 + i as u64, k)
                }
            };
            for k in 0..parts {
                let at = |k: u64| {
                    (
                        lerp(a.0, b.0, k as f64 / parts as f64),
                        lerp(a.1, b.1, k as f64 / parts as f64),
                    )
                };
                let (p, q) = (at(k), at(k + 1));
                let (pp, qq) = (out(p, bite(k)), out(q, bite(k + 1)));
                paint.face([0.0; 3], black, flat(&[p, q, qq, pp], 0.6), N);
                paint.face(own, own, flat(&[pp, qq, out(qq, w), out(pp, w)], 1.5), N);
            }
        }
        for block in paint.solids {
            fx.block(block);
        }
    }
}

/// A crack in the floor from `p` to `q` that has run `run` (0 to 1) of its way and gapes `wide` in its middle: at 6
/// to 10 a crack, at 90 a river as wide as a row. What lies in it: `glow` (black: nothing).
pub fn rift(fx: &mut Fx, s: &Scene, (p, q): (P2, P2), run: f64, wide: f64, glow: V3, seed: u64) {
    let long = dmath::hypot(q.0 - p.0, q.1 - p.1);
    if run <= 0.0 || long < 1.0 {
        return;
    }
    let (d, n) = (
        ((q.0 - p.0) / long, (q.1 - p.1) / long),
        ((p.1 - q.1) / long, (q.0 - p.0) / long),
    );
    let parts = (long / 22.0).ceil() as u64;
    let eye = eye(s);
    // how far the edge on one side is off the line, `i` parts along
    let off = |i: u64, side: f64| {
        let u = i as f64 / parts as f64;
        let near = if run >= 1.0 {
            1.0
        } else {
            ((run - u) * long / 60.0).clamp(0.0, 1.0)
        };
        let jag = (rnd(seed + if side > 0.0 { 9 } else { 4 }, i) - 0.5) * 13.0 * (wide / 12.0).min(1.0);
        let bend = (rnd(seed + 31, i) - 0.5) * 16.0 * (1.0 - (wide / 80.0).min(0.7));
        near * (side * wide / 2.0 + jag * 0.5) + bend
    };
    let at = |i: u64, side: f64| {
        let u = long * (i as f64 / parts as f64).min(run);
        let v = off(i, side);
        (p.0 + d.0 * u + n.0 * v, p.1 + d.1 * u + n.1 * v)
    };
    let mut paint = Paint::default();
    const N: [f64; 3] = [0.0, 0.0, 1.0];
    let flat = |pts: &[P2], h: f64| -> Vec<P3> { pts.iter().map(|&p| up(p, h)).collect() };
    let last = ((parts as f64 * run).ceil() as u64).min(parts);
    for i in 0..last {
        let (a, b, c, e) = (at(i, -1.0), at(i + 1, -1.0), at(i + 1, 1.0), at(i, 1.0));
        let light = std::array::from_fn(|k| [5.0, 3.0, 10.0][k] + glow[k]);
        paint.face([0.0; 3], light, flat(&[a, b, c, e], 0.6), N);
        for (side, (a, b)) in [(-1.0, (a, b)), (1.0, (e, c))] {
            // the wall that looks at the camera, and a lit rim on both
            let quad = [a, b, c, e];
            let mut from = 0.0;
            for (to, col) in LAYERS {
                let low = |p: P2, d: f64| seen(eye, up(p, -d * THICK));
                let pts = clip(&[low(a, from), low(b, from), low(b, to), low(a, to)], &quad);
                if !pts.is_empty() {
                    paint.face(col.map(|v| 1.25 * v), [0.0; 3], flat(&pts, 0.9), N);
                }
                from = to;
            }
            let w = 3.4 * (wide / 14.0).min(1.0) * side;
            let own = [104.0, 94.0, 122.0];
            let over = |p: P2| (p.0 + n.0 * w, p.1 + n.1 * w);
            paint.face(own, own, flat(&[a, b, over(b), over(a)], 1.5), N);
        }
    }
    for block in paint.solids {
        fx.block(block);
    }
}

/// The outline of a set of squares that hang together, as one closed line from its back left corner on, clockwise as
/// one sees it: for [`trace`], and for whatever runs round it ([`along_path`](bf_picture::dive::fx::along_path)).
pub fn outline(s: &Scene, squares: &[Sq]) -> Vec<P2> {
    let mut rim = Plate::of(s, squares).rim;
    if rim.is_empty() {
        return Vec::new();
    }
    let mut pts = vec![rim[0].0];
    let mut end = rim.remove(0).1;
    let near = |a: P2, b: P2| (a.0 - b.0).abs() + (a.1 - b.1).abs() < 0.5;
    while let Some(i) = rim.iter().position(|l| near(l.0, end)) {
        pts.push(end);
        end = rim.remove(i).1;
    }
    pts.push(end);
    pts
}

/// The line `pts` drawn on the floor up to `u` (0 to 1) of its way, `w` wide, glowing in `col`; `dash` long pieces
/// with gaps between them (0: whole).
pub fn trace(fx: &mut Fx, pts: &[P2], u: f64, w: f64, col: V3, dash: f64) {
    if u <= 0.0 {
        return;
    }
    let total: f64 = pts
        .windows(2)
        .map(|l| dmath::hypot(l[1].0 - l[0].0, l[1].1 - l[0].1))
        .sum();
    let mut left = total * u.min(1.0);
    let mut paint = Paint::default();
    for l in pts.windows(2) {
        let long = dmath::hypot(l[1].0 - l[0].0, l[1].1 - l[0].1);
        if left <= 0.0 || long < 0.5 {
            break;
        }
        let (d, end) = (((l[1].0 - l[0].0) / long, (l[1].1 - l[0].1) / long), left.min(long));
        let step = if dash > 0.0 { 1.7 * dash } else { long };
        let mut from = 0.0;
        while from < end {
            let to = if dash > 0.0 { (from + dash).min(end) } else { end };
            for (wide, h, a, light) in [
                (w + 5.0, 1.8, [0.0; 3], [14.0, 9.0, 24.0]),
                (w, 2.4, col.map(|v| 0.3 * v), col.map(|v| 0.85 * v)),
            ] {
                let e = (wide - w) / 2.0;
                let at = |u: f64, v: f64| up((l[0].0 + d.0 * u - d.1 * v, l[0].1 + d.1 * u + d.0 * v), h);
                let (a0, a1, v) = (from - e, to + e, wide / 2.0);
                paint.face(
                    a,
                    light,
                    vec![at(a0, -v), at(a1, -v), at(a1, v), at(a0, v)],
                    [0.0, 0.0, 1.0],
                );
            }
            from += step;
        }
        left -= long;
    }
    for block in paint.solids {
        fx.block(block);
    }
}

// ---- whoever falls in

/// The body of somebody who is seen in the hole in its own square, `at` from where its middle is seen as it stands
/// (over the floor: to the front is down the screen), `scale` big. (It is kept as low as it can be without the floor
/// cutting it, so its shadow stays in the hole.)
fn within(at: P2, scale: f64) -> Body {
    let low = 0.75 * MID * scale + 3.0;
    Body {
        // (a ball is sized about its foot)
        by: (at.0, at.1 + low - MID, low - MID * scale),
        scale,
        ring: 0.0,
        ..Body::SAME
    }
}

/// Somebody falls into the hole it stands over, as `u` goes from 0 to 1: it hangs there for a moment, drops, smaller
/// and darker, and is gone.
pub fn falls(u: f64) -> Body {
    if u <= 0.0 {
        return Body::SAME;
    }
    if u >= 1.0 {
        return Body::HIDDEN;
    }
    let k = u * u;
    let dark = 1.0 - 0.85 * k;
    Body {
        roll: 150.0 * k,
        tint: [dark, dark, (dark + 0.1).min(1.0)],
        ..within((0.0, 48.0 * eo(1.3 * u)), 1.0 - 0.86 * k)
    }
}

/// Somebody hangs in the hole in its own square, under its far edge, and swings with the beats `b`; `k` of the way
/// down there (0: it stands over the hole).
pub fn hangs(b: f64, k: f64) -> Body {
    if k <= 0.0 {
        return Body::SAME;
    }
    let swing = dmath::sin(dmath::PI * b) * k;
    Body {
        roll: 13.0 * swing,
        ..within((5.0 * swing, 32.0 * k), 1.0 - 0.1 * k)
    }
}

/// Somebody climbs out of the hole in its own square as `u` goes from 0 to 1: it is small and dark deep down, comes
/// up in three heaves, and hops onto the edge of its square.
pub fn climbs(u: f64) -> Body {
    if u >= 1.0 {
        return Body::SAME;
    }
    if u <= 0.0 {
        return Body::HIDDEN;
    }
    let heave = 3.0 * seg(u, 0.0, 0.8);
    let high = (heave.floor() + eo(heave - heave.floor())) / 3.0;
    let (dark, out) = (0.35 + 0.65 * high, seg(u, 0.8, 1.0));
    let down = Body {
        roll: 14.0 * dmath::sin(dmath::PI * heave),
        tint: [dark; 3],
        ..within((0.0, lerp(46.0, 32.0, high)), lerp(0.4, 0.92, high))
    };
    let hop = Body::up(34.0 * dmath::sin(dmath::PI * out));
    Body {
        ring: ei(out),
        ..down.part(1.0 - out).and(hop)
    }
}

/// The body of somebody who has sunk `d` straight down, standing on a plate that has [`Plate::sunk`] so far or on
/// nothing. The floor before it has to hide its foot: draw its [`lip`] too. (To be screwed or sucked into the floor,
/// cut by the boards all round, is just `Body::up(-d)`.)
pub fn sinks(s: &Scene, who: usize, d: f64) -> Body {
    if d <= 0.0 {
        return Body::SAME;
    }
    let (eye, (x, y, h)) = (eye(s), s.mid(who));
    let deep = h - d;
    let t = ((0.75 * MID + 3.0 - deep) / (eye.2 - deep)).max(0.0);
    Body {
        by: (t * (eye.0 - x), t * (eye.1 - y), t * (eye.2 - deep) - d + MID * t),
        scale: 1.0 - t,
        ring: 0.0,
        ..Body::SAME
    }
}

/// The floor before the hole in `squares`, which hides the feet of those who have sunk `d` into it ([`sinks`]). Not
/// where somebody stands there.
pub fn lip(fx: &mut Fx, s: &Scene, squares: &[Sq], d: f64) {
    let eye = eye(s);
    // how much of them it has to hide, and how near to the camera their glass comes there
    let v = (0.707 * (d - Geo::SQ / 2.0 - MID)).clamp(-MID, 0.7 * MID);
    let high = 0.707 * (1.06 * MID + v + (MID * MID - v * v).sqrt()) + 6.0;
    if d < 24.0 {
        return;
    }
    let front: Vec<Sq> = (squares.iter().map(|q| Sq::new(q.c, q.r + 1)))
        .filter(|q| !squares.contains(q) && s.geo.on(q.c.into(), q.r.into()))
        .filter(|&q| {
            let sunk = |f: usize| s.ball(f).is_none_or(|b| b.0.2 < 0.95 * b.1);
            s.nearest(s.at(q), 0.7 * Geo::SQ, sunk).is_none()
        })
        .collect();
    let t = high / eye.2;
    let to = |p: P3| (lerp(p.0, eye.0, t), lerp(p.1, eye.1, t), lerp(p.2, eye.2, t));
    let mut paint = Paint::default();
    for (pts, h, col, light) in Plate::of(s, &front).top {
        let pts: Vec<P3> = pts.iter().map(|&p| to(up(p, h))).collect();
        let gain = glint(stage(s), pts[0]);
        paint.face(lit(col, gain), light, pts, [0.0, 0.0, 1.0]);
    }
    for block in paint.solids {
        fx.block(block);
    }
}

/// Faces by their colours: a [`Solid`] for each.
#[derive(Default)]
struct Paint {
    solids: Vec<Solid>,
}

impl Paint {
    fn face(&mut self, col: V3, light: V3, pts: Vec<P3>, n: [f64; 3]) {
        if let Some(s) = self.solids.iter_mut().find(|s| s.albedo == col && s.emit == light) {
            s.faces.push((pts, n));
            return;
        }
        self.solids.push(Solid {
            faces: vec![(pts, n)],
            albedo: col,
            emit: light,
            rimk: 0.0,
            shadow: false,
            soft: 0.0,
        });
    }

    fn ink(&mut self, pts: Vec<P3>, n: [f64; 3]) {
        self.face([0.0; 3], [16.0, 11.0, 26.0], pts, n);
    }
}

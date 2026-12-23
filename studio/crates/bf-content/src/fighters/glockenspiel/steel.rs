//! What all of GLOCKENSPIEL's moves are drawn with: its colours, small maths, a pen for the painter's pass, the
//! blue and white striped pole (its mallet's stick, the jousting lances, the tower's climbing pole) and the steel bar.
//!
//! A bar ([`Plate`]) is a real plate: it lies on a dark felt rail, tips up on two steel pins, takes the arena's light on
//! its face and a little of the floor's colour at its near edge, and casts a shadow. Struck, it bends as a real bar does
//! ([`bow`]): the middle goes one way, the two ends the other, and the two pins stand where nothing moves, 22.4 percent of
//! its length from each end.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene;

/// A point or a way on the ring's floor (ring frame x, z), and a point on the screen.
pub(super) type W2 = [f64; 2];
pub(super) type P2 = (f64, f64);

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame).
pub(super) const U: W2 = [S2, -S2];
/// Toward the camera, on the floor.
pub(super) const D: W2 = [S2, S2];

// ------------------------------------------------------------------ the colours

pub(super) const INK: V3 = [22.0, 14.0, 30.0];
pub(super) const WHITE: V3 = [255.0, 253.0, 248.0];
/// Its aim dots and the light in its marks.
pub(super) const CREAM: V3 = [252.0, 244.0, 220.0];
/// The fighter's own blue, a deep one for the painted edges that keep its light readable on ice, and a light one.
pub(super) const BLUE: V3 = [0.0, 160.0, 200.0];
pub(super) const DEEP_BLUE: V3 = [0.0, 78.0, 124.0];
pub(super) const SKY: V3 = [150.0, 228.0, 250.0];
/// The stick's two stripes.
pub(super) const STRIPE_BLUE: V3 = [0.0, 120.0, 190.0];
pub(super) const STRIPE_WHITE: V3 = [246.0, 248.0, 252.0];
/// Its bells, buckles, lance tips and rooster.
pub(super) const BRASS: V3 = [224.0, 176.0, 72.0];
pub(super) const BRASS_LIGHT: V3 = [255.0, 246.0, 200.0];
pub(super) const BRASS_DARK: V3 = [138.0, 92.0, 34.0];

/// A bar's face, the shaded part of it, and its thin front side: at rest, ringing, dead, and in the moment it is struck.
pub(super) const STEEL: [V3; 3] = [[176.0, 194.0, 216.0], [108.0, 126.0, 160.0], [66.0, 78.0, 108.0]];
pub(super) const RINGING: [V3; 3] = [[128.0, 214.0, 242.0], [56.0, 164.0, 212.0], [10.0, 96.0, 146.0]];
pub(super) const DEAD: [V3; 3] = [[118.0, 128.0, 148.0], [82.0, 92.0, 114.0], [48.0, 54.0, 74.0]];
pub(super) const STRUCK: [V3; 3] = [[246.0, 252.0, 255.0], [196.0, 236.0, 250.0], [90.0, 170.0, 206.0]];
/// The rail under it: dark blue felt on wood, and the lit edge that shows it on a black floor.
const FELT: V3 = [30.0, 38.0, 74.0];
const FELT_EDGE: V3 = [84.0, 108.0, 160.0];
/// The light in its slot as it comes up or goes down.
const SLOT_LIGHT: V3 = [44.0, 176.0, 226.0];
/// The pins it tips up on.
pub(super) const PIN: V3 = [150.0, 160.0, 178.0];

// ------------------------------------------------------------------ small maths

pub(super) fn mix(a: V3, b: V3, s: f64) -> V3 {
    let s = s.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

pub(super) fn scale(a: V3, s: f64) -> V3 {
    a.map(|c| (c * s).clamp(0.0, 255.0))
}

/// A smooth step from 0 at `a` to 1 at `b`.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A straight step from 0 at `a` to 1 at `b`.
pub(super) fn ramp(a: f64, b: f64, x: f64) -> f64 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// From 0 to 1 and a little past it on the way (`over`: how far, about 0.15).
pub(super) fn spring(u: f64, over: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    let v = 1.0 - u;
    1.0 - v * v * v + over * 4.0 * u * u * v * 1.7
}

pub(super) fn rnd(seed: u64, n: u64) -> f64 {
    bf_picture::bold::px::rnd(seed, n)
}

pub(super) fn add(a: W2, b: W2) -> W2 {
    [a[0] + b[0], a[1] + b[1]]
}

pub(super) fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn mul(a: W2, s: f64) -> W2 {
    [a[0] * s, a[1] * s]
}

pub(super) fn dot(a: W2, b: W2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn norm(a: W2) -> f64 {
    dmath::hypot(a[0], a[1])
}

/// `a` at length 1 (toward the camera when it has no length).
pub(super) fn unit(a: W2) -> W2 {
    let n = norm(a);
    if n > 1e-9 { mul(a, 1.0 / n) } else { D }
}

pub(super) fn lerp(a: W2, b: W2, u: f64) -> W2 {
    add(a, mul(sub(b, a), u))
}

/// `a` a quarter turn round.
pub(super) fn perp(a: W2) -> W2 {
    [-a[1], a[0]]
}

/// The point `u` across the screen and `d` toward the camera.
pub(super) fn ud(u: f64, d: f64) -> W2 {
    add(mul(U, u), mul(D, d))
}

/// A floor point or way as (across the screen, toward the camera).
pub(super) fn to_ud(p: W2) -> W2 {
    [dot(p, U), dot(p, D)]
}

/// The world point over the floor point `q`, `y` high.
pub(super) fn world(q: W2, y: f64) -> V3 {
    scene::to_world(q[0], q[1], y)
}

/// Where that is on the screen.
pub(super) fn on_screen(cam: &Cam, q: W2, y: f64) -> P2 {
    cam.proj(&cam.to_cam(&[world(q, y)]))[0]
}

/// The shadow the spot at `spot` throws of points in the air, on the canvas (world x, z).
pub(super) fn cast(pts: &[V3], spot: V3) -> Vec<(f64, f64)> {
    pts.iter()
        .map(|p| {
            let k = spot[1] / (spot[1] - p[1]).max(0.5);
            (spot[0] + (p[0] - spot[0]) * k, spot[2] + (p[2] - spot[2]) * k)
        })
        .collect()
}

/// The colour of the floor at `q`, whatever the arena.
pub(super) fn floor_colour(p: &PictureCtx, q: W2, t: f64) -> V3 {
    p.venue_floor(q[0], q[1], 0.25, t).unwrap_or(scene::CANVAS)
}

/// How the arena lights something with the outward way `nrm` at `at`: a gentle factor for each channel, near 1.
pub(super) fn lit(p: &PictureCtx, f: &FrameCtx<'_>, nrm: V3, at: V3) -> V3 {
    let c = p.shade(f.l, &[nrm], &[at], &[[160.0, 160.0, 160.0]], None, 0.0, 0.0, 2.0)[0];
    c.map(|v| (0.42 + 0.58 * v / 210.0).clamp(0.6, 1.06))
}

pub(super) fn times(a: V3, k: V3) -> V3 {
    std::array::from_fn(|i| (a[i] * k[i]).clamp(0.0, 255.0))
}

// ------------------------------------------------------------------ the pen

/// Draws hard-edged shapes given in screen pixels into the painter's frame, each at a depth, so that what is drawn over
/// the ring later goes behind them.
pub(super) struct Pen<'a> {
    pub fr: &'a mut Frame,
    /// Only inside this shape, when it is set.
    pub clip: Option<Vec<P2>>,
    /// The depth of what is drawn.
    pub z: f64,
}

/// Whether the point is inside the polygon (even-odd).
pub(super) fn inside(pts: &[P2], x: f64, y: f64) -> bool {
    let mut odd = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (pi, pj) = (pts[i], pts[j]);
        if (pi.1 > y) != (pj.1 > y) && x < (pj.0 - pi.0) * (y - pi.1) / (pj.1 - pi.1) + pi.0 {
            odd = !odd;
        }
        j = i;
    }
    odd
}

impl Pen<'_> {
    /// One pixel.
    pub fn dot(&mut self, x: i64, y: i64, col: V3, a: f64) {
        let (w, h) = (self.fr.pil.w as i64, self.fr.pil.h as i64);
        if x < 0 || y < 0 || x >= w || y >= h || a <= 0.0 {
            return;
        }
        if let Some(c) = &self.clip
            && !inside(c, x as f64 + 0.5, y as f64 + 0.5)
        {
            return;
        }
        let px = self.fr.pil.px_mut(x as usize, y as usize);
        for c in 0..3 {
            px[c] = (f64::from(px[c]) * (1.0 - a) + col[c] * a).clamp(0.0, 255.0) as u8;
        }
        if a >= 0.5 {
            self.fr.dep.px_mut(x as usize, y as usize)[0] = self.z as f32;
        }
    }

    /// Calls `paint` for every pixel in a box, with its middle.
    fn each(&mut self, lo: P2, hi: P2, mut paint: impl FnMut(f64, f64) -> Option<(V3, f64)>) {
        if !(lo.0.is_finite() && lo.1.is_finite() && hi.0.is_finite() && hi.1.is_finite()) {
            return;
        }
        let (w, h) = (self.fr.pil.w as i64, self.fr.pil.h as i64);
        let (xa, ya) = ((lo.0.floor() as i64).max(0), (lo.1.floor() as i64).max(0));
        let (xb, yb) = ((hi.0.ceil() as i64).min(w - 1), (hi.1.ceil() as i64).min(h - 1));
        for y in ya..=yb {
            for x in xa..=xb {
                if let Some((col, a)) = paint(x as f64 + 0.5, y as f64 + 0.5) {
                    self.dot(x, y, col, a);
                }
            }
        }
    }

    /// A filled shape.
    pub fn poly(&mut self, pts: &[P2], col: V3, a: f64) {
        self.poly_by(pts, |_, _| (col, a));
    }

    /// A filled shape, each pixel's colour its own.
    pub fn poly_by(&mut self, pts: &[P2], paint: impl Fn(f64, f64) -> (V3, f64)) {
        if pts.len() < 3 {
            return;
        }
        let (lo, hi) = bounds(pts);
        self.each(lo, hi, |x, y| inside(pts, x, y).then(|| paint(x, y)));
    }

    /// A line `w` wide with round ends.
    pub fn line(&mut self, a: P2, b: P2, w: f64, col: V3, al: f64) {
        let r = (w / 2.0).max(0.55);
        let (lo, hi) = bounds(&[a, b]);
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (vx * vx + vy * vy).max(1e-9);
        self.each((lo.0 - r, lo.1 - r), (hi.0 + r, hi.1 + r), |x, y| {
            let u = (((x - a.0) * vx + (y - a.1) * vy) / len2).clamp(0.0, 1.0);
            let (dx, dy) = (x - a.0 - u * vx, y - a.1 - u * vy);
            (dx * dx + dy * dy <= r * r).then_some((col, al))
        });
    }

    /// The lines through `pts` in order; back to the first when `closed`.
    pub fn path(&mut self, pts: &[P2], closed: bool, w: f64, col: V3, al: f64) {
        for q in pts.windows(2) {
            self.line(q[0], q[1], w, col, al);
        }
        if closed && pts.len() > 2 {
            self.line(pts[pts.len() - 1], pts[0], w, col, al);
        }
    }

    /// A filled oval.
    pub fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3, al: f64) {
        self.each((c.0 - rx, c.1 - ry), (c.0 + rx, c.1 + ry), |x, y| {
            let (dx, dy) = ((x - c.0) / rx, (y - c.1) / ry);
            (dx * dx + dy * dy <= 1.0).then_some((col, al))
        });
    }

    /// A shape with a dark edge a pixel wide round it.
    pub fn inked(&mut self, pts: &[P2], col: V3) {
        self.path(pts, true, 3.0, INK, 1.0);
        self.poly(pts, col, 1.0);
    }

    /// A striped pole along `pts` (screen points), `w0` wide at its start and `w1` at its end, with a dark edge: stripes
    /// of `cols` every `band` pixels wound round it, `phase` (in stripes) round. Lit from above like a round stick.
    #[allow(clippy::too_many_arguments)]
    pub fn pole(&mut self, pts: &[P2], w0: f64, w1: f64, band: f64, phase: f64, cols: [V3; 2]) {
        self.pole_by(pts, w0, w1, true, |s, n, _| {
            // wound round the stick: the stripes lean as they cross it
            let v = (s / (2.0 * band) + 0.22 * n - phase).rem_euclid(1.0);
            if v < 0.5 { cols[0] } else { cols[1] }
        });
    }

    /// A round pole along `pts` with a dark edge (when `ink`); `paint(s, n, of)` is its colour `s` pixels along it (of `of`)
    /// and `n` across it (-1 on the side to the left of its way, 1 on the right). Lit from above.
    pub fn pole_by(&mut self, pts: &[P2], w0: f64, w1: f64, ink: bool, paint: impl Fn(f64, f64, f64) -> V3) {
        if pts.len() < 2 {
            return;
        }
        let mut at = vec![0.0];
        for q in pts.windows(2) {
            at.push(at[at.len() - 1] + dmath::hypot(q[1].0 - q[0].0, q[1].1 - q[0].1));
        }
        let of = at[at.len() - 1].max(1e-6);
        let (lo, hi) = bounds(pts);
        let r = w0.max(w1) / 2.0 + 1.6;
        self.each((lo.0 - r, lo.1 - r), (hi.0 + r, hi.1 + r), |x, y| {
            let mut best = (f64::INFINITY, 0.0, 0.0, 0.0);
            let mut on = 0;
            for (i, q) in pts.windows(2).enumerate() {
                let (vx, vy) = (q[1].0 - q[0].0, q[1].1 - q[0].1);
                let len2 = (vx * vx + vy * vy).max(1e-9);
                let u = (((x - q[0].0) * vx + (y - q[0].1) * vy) / len2).clamp(0.0, 1.0);
                let (dx, dy) = (x - q[0].0 - u * vx, y - q[0].1 - u * vy);
                let d = dmath::hypot(dx, dy);
                if d < best.0 {
                    let side = if vx * dy - vy * dx >= 0.0 { 1.0 } else { -1.0 };
                    best = (d, at[i] + u * (at[i + 1] - at[i]), side, dy);
                    on = i;
                }
            }
            let (d, s, side, dy) = best;
            let half = (w0 + (w1 - w0) * s / of) / 2.0;
            // cut square at both ends
            let (a, b) = (pts[0], pts[pts.len() - 1]);
            let (a1, b1) = (pts[1], pts[pts.len() - 2]);
            let past = |p: P2, q: P2| {
                let n = dmath::hypot(q.0 - p.0, q.1 - p.1).max(1e-9);
                -((x - p.0) * (q.0 - p.0) + (y - p.1) * (q.1 - p.1)) / n
            };
            // (only its own end pieces: a pole that is bent over reaches past its ends' cuts)
            let first = if on == 0 { past(a, a1) } else { f64::NEG_INFINITY };
            let last = if on + 2 == pts.len() {
                past(b, b1)
            } else {
                f64::NEG_INFINITY
            };
            let out = first.max(last);
            let e = (d - half).max(out);
            if e > if ink { 1.3 } else { 0.0 } {
                return None;
            }
            if e > 0.0 {
                return Some((INK, 1.0));
            }
            let up = dy / half.max(0.5);
            let k = if up < -0.35 {
                1.0
            } else if up < 0.4 {
                0.9
            } else {
                0.66
            };
            let mut c = scale(paint(s, side * d / half.max(0.5), of), k);
            if up < -0.35 {
                c = mix(c, WHITE, 0.3);
            }
            Some((c, 1.0))
        });
    }
}

/// The box round some points.
pub(super) fn bounds(pts: &[P2]) -> (P2, P2) {
    pts.iter().fold(
        ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY)),
        |(lo, hi), p| ((lo.0.min(p.0), lo.1.min(p.1)), (hi.0.max(p.0), hi.1.max(p.1))),
    )
}

/// An oval on any picture.
pub(super) fn oval<S: bf_picture::bold::px::Surface + ?Sized>(s: &mut S, c: P2, rx: f64, ry: f64, col: V3, a: f64) {
    if !(c.0.is_finite() && c.1.is_finite()) || rx <= 0.0 || ry <= 0.0 {
        return;
    }
    for y in (c.1 - ry).floor() as i32..=(c.1 + ry).ceil() as i32 {
        for x in (c.0 - rx).floor() as i32..=(c.0 + rx).ceil() as i32 {
            let (dx, dy) = ((f64::from(x) + 0.5 - c.0) / rx, (f64::from(y) + 0.5 - c.1) / ry);
            if dx * dx + dy * dy <= 1.0 {
                s.mix(x, y, col, a);
            }
        }
    }
}

// ------------------------------------------------------------------ the bar

/// How a bar struck in its middle bends, `r` from 0 in the middle to 1 at an end: -0.61 in the middle (pushed away), 1 at the
/// ends (whipped back), and 0 at the pins.
pub(super) fn bow(r: f64) -> f64 {
    -0.61 + 1.61 * dmath::pow(r.clamp(0.0, 1.0), 1.64)
}

/// Where the pins stand (as `r` of [`bow`]).
pub(super) const NODE: f64 = 0.552;
/// A bar's thickness, in ring units.
pub(super) const THICK: f64 = 0.13;

/// A steel bar at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plate {
    /// Its middle on the floor when it lies flat, and the way from the ball into it (its far edge lifts).
    pub mid: W2,
    pub m: W2,
    pub len: f64,
    pub deep: f64,
    /// How far it is tipped up, in radians, and how high it is over the floor (a hop).
    pub tip: f64,
    pub y: f64,
    /// How far its ends stand toward the ball, in ring units ([`bow`]).
    pub bend: f64,
    /// 0 to 1: how much it rings (cyan), how dead it is (grey), how much it is being struck (white).
    pub ring: f64,
    pub dead: f64,
    pub flash: f64,
    /// Where a light runs along it, 0 at its left end to 1 at its right.
    pub glint: Option<f64>,
    /// How much of the mallet's mark it carries.
    pub dent: f64,
    /// 1: it is out of the floor; 0: it is down in its slot, and the slot is shut to a line of light, and gone.
    pub up: f64,
}

impl Plate {
    /// A bar at rest, flat.
    pub fn new(mid: W2, m: W2, len: f64) -> Plate {
        Plate {
            mid,
            m,
            len,
            deep: 0.7,
            tip: 0.0,
            y: 0.0,
            bend: 0.0,
            ring: 0.0,
            dead: 0.0,
            flash: 0.0,
            glint: None,
            dent: 0.0,
            up: 1.0,
        }
    }

    /// The way along it, to the right on the screen.
    pub fn along(&self) -> W2 {
        let a = perp(self.m);
        if dot(a, U) >= 0.0 { a } else { mul(a, -1.0) }
    }

    /// The point `s` along it (-1 to 1), `v` across it (0 the near edge, 1 the far one), on its face or (`under`) below it.
    pub fn at(&self, s: f64, v: f64, under: bool) -> V3 {
        let (c, n) = (dmath::cos(self.tip), dmath::sin(self.tip));
        let near = -self.deep / 2.0 + v * self.deep * c;
        let q = add(
            add(self.mid, mul(self.along(), s * self.len / 2.0)),
            mul(self.m, near - self.bend * bow(s.abs())),
        );
        let y = self.y + v * self.deep * n + if under { 0.01 } else { THICK };
        world(q, y)
    }

    /// The outward way of its face, in the world.
    pub fn normal(&self) -> V3 {
        let (c, n) = (dmath::cos(self.tip), dmath::sin(self.tip));
        let w = scene::to_world(-self.m[0] * n, -self.m[1] * n, c);
        let o = scene::to_world(0.0, 0.0, 0.0);
        [w[0] - o[0], w[1] - o[1], w[2] - o[2]]
    }

    /// The depth it is sorted at: against the balls by where its middle is when it stands up, under everything when it lies.
    pub fn depth(&self, cam: &Cam) -> f64 {
        let z = cam.depth(&[world(self.mid, scene::R_BALL)])[0];
        // lying flat (or as good as) the balls roll over it
        z + 2.6 * (1.0 - ramp(0.05, 0.14, self.tip))
    }

    /// Its shadow on the canvas.
    pub fn shadow(&self, spot: V3) -> Vec<(f64, f64)> {
        let pts: Vec<V3> = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(s, v)| self.at(s, v, false))
            .collect();
        cast(&pts, spot)
    }

    /// Draws it.
    pub fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        const N: usize = 12;
        let cam = f.cam;
        if self.up <= 0.02 {
            return;
        }
        let z = cam.depth(&[world(self.mid, 0.1)])[0];
        let mut pen = Pen { fr, clip: None, z };
        let scr = |w: V3| -> P2 { cam.wp(&[w])[0] };
        // its place in the floor: a slot of light that opens from a line, with the bar in it; once the bar is out, its felt rail
        let lit_slot = 1.0 - ss(0.75, 1.0, self.up);
        let (open, long) = (ss(0.12, 0.6, self.up), ss(0.0, 0.2, self.up));
        let rail = |grow: f64| -> Vec<P2> {
            let (l, d) = ((self.len / 2.0 + grow + 0.03) * long, (self.deep / 2.0 + grow) * open);
            let a = self.along();
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .iter()
                .map(|&(s, v)| scr(world(add(self.mid, add(mul(a, s * l), mul(self.m, v * d))), 0.0)))
                .collect()
        };
        let slot = rail(0.07);
        pen.path(&slot, true, 3.0, mix(INK, DEEP_BLUE, lit_slot), 1.0);
        pen.poly(&slot, mix(FELT, SLOT_LIGHT, lit_slot), 1.0);
        if lit_slot > 0.0 {
            // (its rim: a line of light even when it is all but shut)
            pen.path(&slot, true, 1.0, mix(FELT_EDGE, WHITE, lit_slot), 1.0);
        }
        // its lower edge catches the light, so the rail shows on a black floor
        let low = (0..4).max_by(|&i, &j| {
            let mid = |i: usize| slot[i].1 + slot[(i + 1) % 4].1;
            mid(i).total_cmp(&mid(j))
        });
        if let Some(i) = low {
            pen.line(slot[i], slot[(i + 1) % 4], 1.0, mix(FELT_EDGE, WHITE, lit_slot), 1.0);
        }
        let risen = ss(0.35, 1.0, self.up);
        if risen <= 0.02 {
            return;
        }
        let me = Plate {
            y: self.y - 0.5 * (1.0 - risen),
            ..*self
        };
        if risen < 0.98 {
            // still in its slot: only what is inside the opening shows, paler the deeper it is in the light
            pen.clip = Some(slot.clone());
        }
        let edge = |v: f64, under: bool| -> Vec<P2> {
            (0..=N)
                .map(|i| scr(me.at(2.0 * i as f64 / N as f64 - 1.0, v, under)))
                .collect()
        };
        // the pins it stands on
        if self.tip > 0.1 {
            for s in [-NODE, NODE] {
                let foot = scr(world(
                    add(
                        add(self.mid, mul(self.along(), s * self.len / 2.0)),
                        mul(self.m, 0.3 * self.deep),
                    ),
                    0.0,
                ));
                let head = scr(me.at(s, 0.8, true));
                pen.line(foot, head, 4.0, INK, 1.0);
                pen.line(foot, head, 2.0, PIN, 1.0);
            }
        }
        // its body: the face's outline carried down by its thickness
        let state = |i: usize| -> V3 {
            let c = mix(STEEL[i], RINGING[i], self.ring);
            let c = mix(c, DEAD[i], self.dead);
            mix(mix(c, STRUCK[i], self.flash), SKY, 0.35 * lit_slot)
        };
        let nrm = me.normal();
        let at = me.at(0.0, 0.5, false);
        let light = lit(p, f, nrm, at).map(|v| v.max(0.9 * self.flash));
        let (face, shade, side) = (state(0), state(1), state(2));
        let (near, far) = (edge(0.0, false), edge(1.0, false));
        let (near_u, far_u) = (edge(0.0, true), edge(1.0, true));
        let ring_of = |a: &[P2], b: &[P2]| -> Vec<P2> { a.iter().copied().chain(b.iter().rev().copied()).collect() };
        let top = ring_of(&near, &far);
        let bottom = ring_of(&near_u, &far_u);
        pen.path(&bottom, true, 3.0, INK, 1.0);
        pen.path(&top, true, 3.0, INK, 1.0);
        let body = times(side, light);
        pen.poly(&bottom, body, 1.0);
        for i in 0..top.len() {
            let j = (i + 1) % top.len();
            pen.poly(&[top[i], top[j], bottom[j], bottom[i]], body, 1.0);
        }
        // the face, near edge to far: a bright line of light lies across it and slides up as it tips
        let floor = floor_colour(p, self.mid, f.t);
        // (what lies dead has lost its shine, not its steel)
        let shine = mix(WHITE, face, 0.4 * self.dead * (1.0 - self.flash));
        let streak = 0.3 + 0.35 * ramp(0.0, 0.8, self.tip);
        let bands: [(f64, f64, V3); 7] = [
            (0.0, 0.16, mix(shade, floor, 0.3 * (1.0 - self.flash))),
            (0.16, streak, face),
            (streak, streak + 0.07, mix(face, shine, 0.5)),
            (streak + 0.07, streak + 0.19, shine),
            (streak + 0.19, 0.8, face),
            (0.8, 0.93, mix(face, shade, 0.7)),
            (0.93, 1.0, mix(face, shine, 0.55)),
        ];
        for (a, b, col) in bands {
            pen.poly(&ring_of(&edge(a, false), &edge(b, false)), times(col, light), 1.0);
        }
        // a light runs along it, leaning as light on steel does
        if let Some(g) = self.glint {
            for (w, k) in [(0.16, 0.45), (0.07, 0.95)] {
                let c = -1.3 + 2.6 * g;
                let q: Vec<P2> = [(c - w, 0.0), (c + w, 0.0), (c + w + 0.12, 1.0), (c - w + 0.12, 1.0)]
                    .iter()
                    .map(|&(s, v)| scr(me.at(s.clamp(-1.0, 1.0), v, false)))
                    .collect();
                pen.poly(&q, WHITE, k);
            }
        }
        // the mallet's mark
        if self.dent > 0.0 {
            let c = scr(me.at(0.0, 0.3, false));
            pen.oval(c, 3.6, 2.4, scale(times(shade, light), 0.8), self.dent);
            pen.oval((c.0, c.1 + 0.9), 2.4, 1.2, mix(face, WHITE, 0.5), 0.7 * self.dent);
        }
        // the two holes over the pins
        for s in [-NODE, NODE] {
            let c = scr(me.at(s, 0.5, false));
            pen.oval(c, 3.1, 2.5, INK, 1.0);
            pen.oval((c.0 + 0.3, c.1 + 0.9), 1.5, 0.9, PIN, 1.0);
        }
    }

    /// How far the floor point `q` is outside its outline (negative inside), measured as its outline grows.
    pub fn outside(&self, q: W2) -> f64 {
        let r = sub(q, self.mid);
        let a = dot(r, perp(self.m)).abs() - self.len / 2.0;
        let b = dot(r, self.m).abs() - self.deep / 2.0;
        // cut corners, as the outline of a struck plate runs out
        let (x, y) = (a.max(0.0), b.max(0.0));
        if a > 0.0 && b > 0.0 { (x + y) * 0.76 } else { a.max(b) }
    }
}

// ------------------------------------------------------------------ on the floor

/// The dither of the canvas's light.
pub(super) fn bayer(c: &CanvasCtx<'_>, j: usize) -> f64 {
    bf_picture::config::BAYER[c.ys[j] % 4][c.xs[j] % 4]
}

/// `v` cut into three dithered steps.
pub(super) fn steps(c: &CanvasCtx<'_>, j: usize, v: f64) -> f64 {
    ((v.clamp(0.0, 1.0) * 3.0 + bayer(c, j) * 0.9).floor() / 3.0).min(1.0)
}

/// A line of light `r` outside a bar's outline, `half_w` to either side: its sound running out over the floor in its own
/// shape.
#[allow(clippy::too_many_arguments)]
pub(super) fn echo(ic: &mut [V3], c: &CanvasCtx<'_>, bar: &Plate, r: f64, half_w: f64, tint: V3, k: f64) {
    if k <= 0.01 {
        return;
    }
    let reach = bar.len / 2.0 + r * 1.5 + 1.0;
    for (j, light) in ic.iter_mut().enumerate() {
        let q = [c.sxp[j], c.szp[j]];
        if (q[0] - bar.mid[0]).abs() > reach || (q[1] - bar.mid[1]).abs() > reach {
            continue;
        }
        let v = 1.0 - (bar.outside(q) - r).abs() / half_w;
        if v > 0.0 {
            let v = steps(c, j, v) * k;
            for ch in 0..3 {
                light[ch] += v * tint[ch];
            }
        }
    }
}

/// The same line painted, a little outside the light: what keeps it readable on a white floor.
#[allow(clippy::too_many_arguments)]
pub(super) fn echo_paint(col: &mut [V3], c: &CanvasCtx<'_>, bar: &Plate, r: f64, half_w: f64, paint: V3, k: f64) {
    if k <= 0.01 {
        return;
    }
    let reach = bar.len / 2.0 + r * 1.5 + 1.0;
    for (j, px) in col.iter_mut().enumerate() {
        let q = [c.sxp[j], c.szp[j]];
        if (q[0] - bar.mid[0]).abs() > reach || (q[1] - bar.mid[1]).abs() > reach {
            continue;
        }
        if (bar.outside(q) - r).abs() < half_w {
            *px = mix(*px, paint, k);
        }
    }
}

/// How bright a floor is, 0 black to 1 white: a painted dark line is worth drawing from about a half.
pub(super) fn brightness(c: V3) -> f64 {
    (0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]) / 255.0
}

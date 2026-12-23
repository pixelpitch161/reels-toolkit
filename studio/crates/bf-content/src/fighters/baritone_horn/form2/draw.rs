//! The drawing kit of the Baritone Horn's second form, shared by its four moves: places on the picture, small sums, pixels.
//! Everything here draws straight over the picture: what lies in front of what is the painter's order ([`super`]).
//!
//! The light comes from the top left. Outlines are ink, one pixel; what must be seen on a dark floor too gets a light line
//! round that.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;

#[path = "../../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;
pub(super) use vfx::rnd;

/// A place on the picture, in pixels; one in the ring frame.
pub(super) type P2 = (f64, f64);
pub(super) type W2 = [f64; 2];

pub(super) const INK: V3 = [18.0, 10.0, 20.0];
pub(super) const WHITE: V3 = [250.0, 250.0, 250.0];
/// The cape's wine, dark to light; its gold hem and lining, dark to light.
pub(super) const WINE: [V3; 5] = [
    [44.0, 4.0, 30.0],
    [76.0, 6.0, 46.0],
    [112.0, 10.0, 62.0],
    [160.0, 20.0, 76.0],
    [214.0, 48.0, 96.0],
];
pub(super) const GOLD: [V3; 5] = [
    [120.0, 66.0, 24.0],
    [176.0, 108.0, 34.0],
    [226.0, 164.0, 52.0],
    [250.0, 206.0, 96.0],
    [255.0, 236.0, 170.0],
];
/// The light line round something dark on a dark floor: round wine, round the bull's black.
pub(super) const WINE_EDGE: V3 = [206.0, 58.0, 122.0];
pub(super) const BLACK_EDGE: V3 = [150.0, 140.0, 190.0];
/// Horn, dark to light, and its tip.
pub(super) const HORN: [V3; 4] = [
    [150.0, 130.0, 104.0],
    [206.0, 188.0, 150.0],
    [240.0, 228.0, 200.0],
    [255.0, 250.0, 232.0],
];
pub(super) const TIP: V3 = [70.0, 50.0, 44.0];
/// An ear, outside and in; the headband; pink, dark to light.
pub(super) const EAR: [V3; 2] = [[40.0, 32.0, 46.0], [226.0, 140.0, 156.0]];
pub(super) const BAND: V3 = [190.0, 40.0, 50.0];
pub(super) const PINK: [V3; 3] = [[150.0, 60.0, 80.0], [214.0, 110.0, 128.0], [240.0, 150.0, 160.0]];
/// The boards of the fence, dark to light, and those under the canvas with their seam.
pub(super) const BOARD: [V3; 4] = [
    [70.0, 10.0, 24.0],
    [120.0, 18.0, 34.0],
    [176.0, 36.0, 44.0],
    [214.0, 64.0, 60.0],
];
pub(super) const FLOOR: [V3; 4] = [
    [120.0, 82.0, 54.0],
    [108.0, 72.0, 48.0],
    [132.0, 92.0, 60.0],
    [60.0, 38.0, 30.0],
];

/// A health ring's width round a ball.
pub(super) const RING: f64 = 7.0;

/// Across the picture, left to right, on the floor (ring frame), and toward the camera.
pub(super) const RIGHT: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
pub(super) const NEAR: W2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];

pub(super) fn mix(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub(super) fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
}

pub(super) fn lerp_p(a: P2, b: P2, u: f64) -> P2 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
}

/// Smoothly from 0 at `a` to 1 at `b`.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// From 0 to 1 and a little over, then back to 1: how a thing pops up.
pub(super) fn pop(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    let w = u - 1.0;
    1.0 + 2.7 * w * w * w + 1.7 * w * w
}

pub(super) fn dirv(a: f64) -> W2 {
    [dmath::cos(a), dmath::sin(a)]
}

pub(super) fn dist(a: P2, b: P2) -> f64 {
    dmath::hypot(b.0 - a.0, b.1 - a.1)
}

/// `p` and a step of `r` pixels along `th` (radians on the picture, 0 to the right, down is plus).
pub(super) fn polar(p: P2, th: f64, r: f64) -> P2 {
    (p.0 + r * dmath::cos(th), p.1 + r * dmath::sin(th))
}

/// The ring-frame point `q` at height `h` on the picture.
pub(super) fn px(cam: &Cam, q: W2, h: f64) -> P2 {
    vfx::at(cam, q[0], q[1], h).s
}

/// Pixels a unit there.
pub(super) fn ppu(cam: &Cam, q: W2, h: f64) -> f64 {
    vfx::at(cam, q[0], q[1], h).ppu
}

/// How deep the ring-frame point `q` at height `h` lies, as the painter sorts.
pub(super) fn deep(cam: &Cam, q: W2, h: f64) -> f64 {
    vfx::at(cam, q[0], q[1], h).z
}

/// A throw from `a` to `b`, `lift` pixels over the straight way at its middle.
pub(super) fn arc(a: P2, b: P2, lift: f64, u: f64) -> P2 {
    let p = lerp_p(a, b, u);
    (p.0, p.1 - 4.0 * lift * u * (1.0 - u))
}

/// A spring let go at 0: 1 and swinging to nothing, `hz` times a second.
pub(super) fn spring(age: f64, hz: f64, damp: f64) -> f64 {
    if age < 0.0 {
        return 0.0;
    }
    dmath::exp(-damp * age) * dmath::cos(TAU * hz * age)
}

// ------------------------------------------------------------------ pixels

/// One pixel towards `col`.
pub(super) fn put(arr: &mut Img<f32>, x: i64, y: i64, col: V3, a: f64) {
    if a <= 0.0 || x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
        return;
    }
    let i = (y as usize * W + x as usize) * 3;
    for (d, &c) in arr.data[i..i + 3].iter_mut().zip(&col) {
        *d = (f64::from(*d) * (1.0 - a) + c * a) as f32;
    }
}

/// One pixel darker or lighter, to `k` of what it is.
pub(super) fn dim(arr: &mut Img<f32>, x: i64, y: i64, k: f64) {
    if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
        return;
    }
    let i = (y as usize * W + x as usize) * 3;
    for d in &mut arr.data[i..i + 3] {
        *d = (f64::from(*d) * k) as f32;
    }
}

/// Every pixel of an oval, with how far from its middle it is (0 to 1, squared).
pub(super) fn round(c: P2, rx: f64, ry: f64, mut each: impl FnMut(i64, i64, f64)) {
    if rx <= 0.0 || ry <= 0.0 || !(c.0.is_finite() && c.1.is_finite()) {
        return;
    }
    let (y0, y1) = ((c.1 - ry).floor().max(0.0), (c.1 + ry).ceil().min(H as f64));
    let (x0, x1) = ((c.0 - rx).floor().max(0.0), (c.0 + rx).ceil().min(W as f64));
    for y in y0 as i64..=y1 as i64 {
        for x in x0 as i64..=x1 as i64 {
            let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            let d = dx * dx + dy * dy;
            if d <= 1.0 {
                each(x, y, d);
            }
        }
    }
}

/// A filled oval.
pub(super) fn oval(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, col: V3, a: f64) {
    round(c, rx, ry, |x, y, _| put(arr, x, y, col, a));
}

/// A soft dark oval: a shadow, `k` dark at its middle.
pub(super) fn shadow(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, k: f64) {
    // two steps, like the ring's own shadows
    round(c, rx, ry, |x, y, d| {
        dim(arr, x, y, 1.0 - if d < 0.55 { k } else { 0.6 * k })
    });
}

/// A line `w` pixels thick.
pub(super) fn line(arr: &mut Img<f32>, p: P2, q: P2, w: f64, col: V3, a: f64) {
    along(p, q, w, |x, y, _, _| put(arr, x, y, col, a));
}

/// Every pixel of a line `w` pixels thick: how far along it lies (0 to 1), and how far to its left (-1 to 1).
pub(super) fn along(p: P2, q: P2, w: f64, mut each: impl FnMut(i64, i64, f64, f64)) {
    let hw = w / 2.0;
    let (x0, x1) = (p.0.min(q.0) - hw - 1.0, p.0.max(q.0) + hw + 1.0);
    let (y0, y1) = (p.1.min(q.1) - hw - 1.0, p.1.max(q.1) + hw + 1.0);
    if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
        return;
    }
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let l2 = (dx * dx + dy * dy).max(1e-9);
    let l = l2.sqrt();
    for y in y0.max(0.0) as i64..=(y1.min(H as f64) as i64) {
        for x in x0.max(0.0) as i64..=(x1.min(W as f64) as i64) {
            let (cx, cy) = (x as f64 + 0.5 - p.0, y as f64 + 0.5 - p.1);
            let u = ((cx * dx + cy * dy) / l2).clamp(0.0, 1.0);
            let (ex, ey) = (cx - dx * u, cy - dy * u);
            if ex * ex + ey * ey <= hw * hw {
                each(x, y, u, (cx * dy - cy * dx) / l / hw.max(1e-9));
            }
        }
    }
}

/// A filled polygon.
pub(super) fn fill(arr: &mut Img<f32>, pts: &[P2], col: V3, a: f64) {
    spans(pts, |x, y| put(arr, x, y, col, a));
}

/// Every pixel inside a polygon.
pub(super) fn spans(pts: &[P2], mut each: impl FnMut(i64, i64)) {
    if pts.len() < 3 || pts.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
        return;
    }
    let ya = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min).floor().max(0.0) as i64;
    let yb = (pts.iter().map(|p| p.1).fold(f64::MIN, f64::max).ceil() as i64).min(H as i64 - 1);
    for y in ya..=yb {
        let yc = y as f64 + 0.5;
        let mut xs: Vec<f64> = Vec::new();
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
                each(x, y);
            }
        }
    }
}

/// A closed line round a polygon.
pub(super) fn edge(arr: &mut Img<f32>, pts: &[P2], w: f64, col: V3, a: f64) {
    for j in 0..pts.len() {
        line(arr, pts[j], pts[(j + 1) % pts.len()], w, col, a);
    }
}

// ------------------------------------------------------------------ a small picture of its own

/// A small picture of its own: a thing is put together on it out of flat shapes and then laid on the big one with one pixel of ink
/// round all of it ([`Patch::inked`]), however its shapes overlap.
pub(super) struct Patch {
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    px: Vec<Option<V3>>,
}

impl Patch {
    /// Empty, `hw` pixels to each side of `c` and `hh` up and down.
    pub(super) fn new(c: P2, hw: f64, hh: f64) -> Patch {
        let ok = c.0.is_finite() && c.1.is_finite();
        let (hw, hh) = if ok {
            (hw.clamp(1.0, 400.0), hh.clamp(1.0, 400.0))
        } else {
            (1.0, 1.0)
        };
        let c = if ok { c } else { (-9.0, -9.0) };
        let (x0, y0) = ((c.0 - hw).floor() as i64 - 2, (c.1 - hh).floor() as i64 - 2);
        let (w, h) = ((2.0 * hw).ceil() as i64 + 5, (2.0 * hh).ceil() as i64 + 5);
        Patch {
            x0,
            y0,
            w,
            h,
            px: vec![None; (w * h) as usize],
        }
    }

    fn i(&self, x: i64, y: i64) -> Option<usize> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// What is at a pixel of the big picture.
    pub(super) fn get(&self, x: i64, y: i64) -> Option<V3> {
        self.i(x, y).and_then(|i| self.px[i])
    }

    pub(super) fn set(&mut self, x: i64, y: i64, col: V3) {
        if let Some(i) = self.i(x, y) {
            self.px[i] = Some(col);
        }
    }

    /// Only where something is already: a shade, a light, a pattern.
    pub(super) fn on(&mut self, x: i64, y: i64, col: V3) {
        if let Some(i) = self.i(x, y).filter(|&i| self.px[i].is_some()) {
            self.px[i] = Some(col);
        }
    }

    pub(super) fn fill(&mut self, pts: &[P2], col: V3) {
        spans(pts, |x, y| self.set(x, y, col));
    }

    pub(super) fn fill_on(&mut self, pts: &[P2], col: V3) {
        spans(pts, |x, y| self.on(x, y, col));
    }

    pub(super) fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        round(c, rx, ry, |x, y, _| self.set(x, y, col));
    }

    pub(super) fn oval_on(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        round(c, rx, ry, |x, y, _| self.on(x, y, col));
    }

    pub(super) fn line(&mut self, p: P2, q: P2, w: f64, col: V3) {
        along(p, q, w, |x, y, _, _| self.set(x, y, col));
    }

    pub(super) fn line_on(&mut self, p: P2, q: P2, w: f64, col: V3) {
        along(p, q, w, |x, y, _, _| self.on(x, y, col));
    }

    /// Every pixel of it that is something.
    pub(super) fn each(&self, mut each: impl FnMut(i64, i64, V3)) {
        for (i, c) in self.px.iter().enumerate() {
            if let Some(c) = c {
                each(self.x0 + i as i64 % self.w, self.y0 + i as i64 / self.w, *c);
            }
        }
    }

    /// Lays it on the picture as it is.
    pub(super) fn lay(&self, arr: &mut Img<f32>, a: f64) {
        self.each(|x, y, c| put(arr, x, y, c, a));
    }

    /// Lays it on the picture with a line of ink round it, and a light line round that when `edge` says so (a dark thing on a dark
    /// floor).
    pub(super) fn inked(&self, arr: &mut Img<f32>, edge: Option<V3>, a: f64) {
        const NEXT: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let mut ink: Vec<(i64, i64)> = Vec::new();
        for y in self.y0 - 1..=self.y0 + self.h {
            for x in self.x0 - 1..=self.x0 + self.w {
                if self.get(x, y).is_none() && NEXT.iter().any(|d| self.get(x + d.0, y + d.1).is_some()) {
                    ink.push((x, y));
                }
            }
        }
        if let Some(col) = edge {
            for &(x, y) in &ink {
                for d in NEXT {
                    put(arr, x + d.0, y + d.1, col, a);
                }
            }
        }
        for &(x, y) in &ink {
            put(arr, x, y, INK, a);
        }
        self.lay(arr, a);
    }
}

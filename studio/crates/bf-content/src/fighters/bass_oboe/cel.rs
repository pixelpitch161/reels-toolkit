//! Drawing tools of the enemy's age and of the birthday cake: a window of the picture drawn by itself, inked round its
//! edge and laid on the frame ([`Cel`]); triangles that carry numbers across them ([`tri`]); what each pixel sees at a
//! height ([`Rays`]); words; the light at a place.
//!
//! Points on the canvas are `[x, z, y]`: across the screen, down it toward the camera, and up.

use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::lighting;
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::scene::to_world;

use super::kit::{P2, ring};

/// The line round everything of the age and the cake.
pub(super) const INK: V3 = [24.0, 18.0, 34.0];

/// A window of the picture with pixels of its own.
pub(super) struct Cel {
    pub x0: i64,
    pub y0: i64,
    pub w: i64,
    pub h: i64,
    px: Vec<Option<V3>>,
}

impl Cel {
    /// The window round `pts` and `pad` pixels more on every side, cut at the frame's edge.
    pub fn round(pts: impl IntoIterator<Item = P2>, pad: f64) -> Cel {
        let far = f64::INFINITY;
        let b = pts.into_iter().fold([far, far, -far, -far], |b, p| {
            [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
        });
        let x0 = ((b[0] - pad).floor().max(0.0) as i64).min(W as i64);
        let y0 = ((b[1] - pad).floor().max(0.0) as i64).min(H as i64);
        let w = ((b[2] + pad).ceil().max(0.0) as i64).min(W as i64) - x0;
        let h = ((b[3] + pad).ceil().max(0.0) as i64).min(H as i64) - y0;
        let (w, h) = (w.max(0), h.max(0));
        Cel {
            x0,
            y0,
            w,
            h,
            px: vec![None; (w * h) as usize],
        }
    }

    /// Where the frame's pixel is in the window.
    fn i(&self, x: i64, y: i64) -> Option<usize> {
        let (a, b) = (x - self.x0, y - self.y0);
        (a >= 0 && b >= 0 && a < self.w && b < self.h).then(|| (b * self.w + a) as usize)
    }

    pub fn get(&self, x: i64, y: i64) -> Option<V3> {
        self.i(x, y).and_then(|i| self.px[i])
    }

    pub fn put(&mut self, x: i64, y: i64, c: V3) {
        if let Some(i) = self.i(x, y) {
            self.px[i] = Some(c);
        }
    }

    /// Every pixel of the window, `(x, y)` on the frame.
    pub fn cells(&self) -> impl Iterator<Item = (i64, i64)> + use<> {
        let (x0, y0, w, h) = (self.x0, self.y0, self.w, self.h);
        (0..h).flat_map(move |y| (0..w).map(move |x| (x0 + x, y0 + y)))
    }

    /// A one-pixel line of `col` round everything drawn so far.
    pub fn ink(&mut self, col: V3) {
        let edge: Vec<(i64, i64)> = self
            .cells()
            .filter(|&(x, y)| {
                self.get(x, y).is_none()
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|d| self.get(x + d.0, y + d.1).is_some())
            })
            .collect();
        for (x, y) in edge {
            self.put(x, y, col);
        }
    }

    /// Lays it on the frame, `z` deep, over everything.
    pub fn lay(&self, fr: &mut Frame, z: f64) {
        for (x, y) in self.cells() {
            if let Some(c) = self.get(x, y) {
                set(fr, x, y, c, z);
            }
        }
    }
}

/// Sets a pixel of the frame, `z` deep.
pub(super) fn set(fr: &mut Frame, x: i64, y: i64, c: V3, z: f64) {
    if (0..W as i64).contains(&x) && (0..H as i64).contains(&y) {
        let (x, y) = (x as usize, y as usize);
        for (v, c) in fr.pil.px_mut(x, y).iter_mut().zip(c) {
            *v = c.clamp(0.0, 255.0).round() as u8;
        }
        fr.dep.px_mut(x, y)[0] = z as f32;
    }
}

/// Sets a pixel of a picture that is not on the frame yet.
pub(super) fn paint(arr: &mut Img<f32>, x: i64, y: i64, c: V3) {
    if (0..arr.w as i64).contains(&x) && (0..arr.h as i64).contains(&y) {
        for (v, c) in arr.px_mut(x as usize, y as usize).iter_mut().zip(c) {
            *v = c as f32;
        }
    }
}

/// The frame's own colour at a pixel.
pub(super) fn under(fr: &Frame, x: i64, y: i64) -> V3 {
    let x = x.clamp(0, W as i64 - 1) as usize;
    let y = y.clamp(0, H as i64 - 1) as usize;
    let c = fr.pil.px(x, y);
    [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]
}

/// Fills the triangle `p`: `put` gets each pixel whose middle it covers and the numbers `a` there, weighed between its
/// corners.
pub(super) fn tri<const N: usize>(p: [P2; 3], a: [[f64; N]; 3], put: &mut impl FnMut(i64, i64, [f64; N])) {
    let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
    if area.abs() < 1e-9 || !area.is_finite() {
        return;
    }
    let lo = |f: fn(&P2) -> f64| p.iter().map(f).fold(f64::INFINITY, f64::min);
    let hi = |f: fn(&P2) -> f64| p.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    let (xa, xb) = (
        (lo(|q| q.0) - 0.5).ceil().max(0.0),
        (hi(|q| q.0) - 0.5).floor().min(W as f64 - 1.0),
    );
    let (ya, yb) = (
        (lo(|q| q.1) - 0.5).ceil().max(0.0),
        (hi(|q| q.1) - 0.5).floor().min(H as f64 - 1.0),
    );
    for y in ya as i64..=yb as i64 {
        for x in xa as i64..=xb as i64 {
            let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
            let part = |b: P2, c: P2| ((b.0 - cx) * (c.1 - cy) - (c.0 - cx) * (b.1 - cy)) / area;
            let w = [part(p[1], p[2]), part(p[2], p[0]), part(p[0], p[1])];
            if w.iter().all(|&w| w >= -1e-9) {
                put(x, y, std::array::from_fn(|i| (0..3).map(|j| w[j] * a[j][i]).sum()));
            }
        }
    }
}

/// Fills the four-cornered `p` (its corners in order round it) as [`tri`] does.
pub(super) fn quad<const N: usize>(p: [P2; 4], a: [[f64; N]; 4], put: &mut impl FnMut(i64, i64, [f64; N])) {
    tri([p[0], p[1], p[2]], [a[0], a[1], a[2]], put);
    tri([p[0], p[2], p[3]], [a[0], a[2], a[3]], put);
}

/// Where the pixels of a window look: the point of the canvas under each, and how far that moves for each unit up.
pub(super) struct Rays {
    x0: i64,
    y0: i64,
    w: i64,
    at: Vec<[f64; 4]>,
}

impl Rays {
    pub fn new(cam: &Cam, win: &Cel) -> Rays {
        let xs: Vec<f64> = (0..win.w).map(|x| (win.x0 + x) as f64).collect();
        let mut at = Vec::with_capacity((win.w * win.h) as usize);
        for y in 0..win.h {
            let ys = vec![(win.y0 + y) as f64; xs.len()];
            let (ax, az, _) = cam.ground_hit(&xs, &ys, 0.0);
            let (bx, bz, _) = cam.ground_hit(&xs, &ys, 1.0);
            at.extend((0..xs.len()).map(|i| [ax[i], az[i], bx[i] - ax[i], bz[i] - az[i]]));
        }
        Rays {
            x0: win.x0,
            y0: win.y0,
            w: win.w,
            at,
        }
    }

    /// The point `[x, z]` at height `h` that the pixel sees.
    pub fn hit(&self, x: i64, y: i64, h: f64) -> [f64; 2] {
        let q = self.at[((y - self.y0) * self.w + x - self.x0) as usize];
        [q[0] + q[2] * h, q[1] + q[3] * h]
    }
}

/// The plane so far over the canvas as the pixels see it: for one height only, and much cheaper than [`Rays`].
pub(super) struct Plane {
    from: V3,
    high: f64,
    /// The way through the frame's first pixel, and what a pixel across and one down add to it.
    way: [V3; 3],
}

impl Plane {
    pub fn new(cam: &Cam, high: f64) -> Plane {
        let q = cam.pixel_rays(&[0.0, 1.0, 0.0], &[0.0, 0.0, 1.0]);
        let less = |a: V3, b: V3| std::array::from_fn(|i| a[i] - b[i]);
        Plane {
            from: cam.pos,
            high,
            way: [q[0], less(q[1], q[0]), less(q[2], q[0])],
        }
    }

    /// The point `[x, z]` of it that the pixel sees.
    pub fn hit(&self, x: i64, y: i64) -> [f64; 2] {
        let (x, y) = (x as f64, y as f64);
        let d = |i: usize| self.way[0][i] + x * self.way[1][i] + y * self.way[2][i];
        let t = (self.high - self.from[1]) / d(1).min(-1e-6);
        [self.from[0] + t * d(0), self.from[2] + t * d(2)]
    }
}

/// The light on something that looks up and at the camera at `at`: 1 leaves its colours as they are.
pub(super) fn lamp(f: &FrameCtx<'_>, at: V3) -> V3 {
    let r = ring(at[0], at[1]);
    let c = lighting::shade(
        f.l,
        &[[0.0, 0.8, 0.6]],
        &[to_world(r[0], r[1], at[2])],
        &[[200.0; 3]],
        None,
        0.0,
        0.0,
        1.0,
    )[0];
    c.map(|v| (0.30 + 0.60 * v / 200.0).min(0.94))
}

pub(super) fn times(a: V3, b: V3) -> V3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}

/// Writes `s` round `c`, a dot of its letters `sc` pixels, from colour `ink[0]` at the top to `ink[1]` at the foot, in
/// a dark border; all of it inside the frame.
pub(super) fn word(put: &mut impl FnMut(i64, i64, V3), s: &str, c: P2, sc: i64, ink: [V3; 2]) {
    let n = s.chars().count() as i64;
    let (w, h) = ((6 * n - 1) * sc, 7 * sc);
    let (hw, hh) = (w as f64 / 2.0 + 2.0, h as f64 / 2.0 + 2.0);
    let x0 = (c.0.clamp(hw, W as f64 - hw) - w as f64 / 2.0).round() as i64;
    let y0 = (c.1.clamp(hh, H as f64 - hh) - h as f64 / 2.0).round() as i64;
    let mut dots = Vec::new();
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = font::glyph(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for gx in (0..5).filter(|&gx| row[gx]) {
                dots.push((x0 + (i as i64 * 6 + gx as i64) * sc, y0 + gy as i64 * sc, gy));
            }
        }
    }
    for &(x, y, _) in &dots {
        for dy in -1..=sc + 1 {
            for dx in -1..=sc {
                put(x + dx, y + dy, INK);
            }
        }
    }
    for &(x, y, gy) in &dots {
        for dy in 0..sc {
            for dx in 0..sc {
                put(x + dx, y + dy, super::kit::mix(ink[0], ink[1], gy as f64 / 6.0));
            }
        }
    }
}

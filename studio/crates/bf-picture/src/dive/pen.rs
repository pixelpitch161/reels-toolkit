//! The drawing toolkit of the stage scene: a [`View`] lays the world on a picture (the frame through the camera, or a
//! static layer at twice the size), and a [`Pen`] draws world shapes through it with the hard edges of
//! [`crate::bold::px`], mixing colour or adding light, on the frame or on an RGBA layer ([`Rgba`]).

use std::f64::consts::FRAC_1_SQRT_2;

use bf_core::dmath;

use crate::bold::px::{self, Surface};
use crate::camera::V3;
use crate::config::{H, W, lerp};
use crate::img::Img;

/// How the world is laid on a picture: the world point `(cx, cy)` at the picture's middle, `z` picture pixels to a
/// world pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The world point at the middle.
    pub cx: f64,
    /// The world point at the middle.
    pub cy: f64,
    /// The zoom.
    pub z: f64,
    /// The picture's width.
    pub w: f64,
    /// The picture's height.
    pub h: f64,
}

impl View {
    /// The 360 x 640 frame through the camera at `(cx, cy, z)`.
    pub fn frame(cx: f64, cy: f64, z: f64) -> View {
        View {
            cx,
            cy,
            z,
            w: W as f64,
            h: H as f64,
        }
    }

    /// The whole world at `scale` times the size, for the static layers.
    pub fn layer(scale: f64) -> View {
        View {
            cx: W as f64 / 2.0,
            cy: H as f64 / 2.0,
            z: scale,
            w: W as f64 * scale,
            h: H as f64 * scale,
        }
    }

    /// The picture point of world point `p`.
    pub fn at(&self, p: (f64, f64)) -> (f64, f64) {
        (
            (p.0 - self.cx) * self.z + self.w / 2.0,
            (p.1 - self.cy) * self.z + self.h / 2.0,
        )
    }
}

/// Draws world shapes on a picture through a view, with the hard edges of [`crate::bold::px`].
pub struct Pen<'a> {
    s: &'a mut dyn Surface,
    v: View,
    add: bool,
}

/// A surface that adds light where its shapes would mix colour.
struct Adding<'a>(&'a mut dyn Surface);

impl Surface for Adding<'_> {
    fn size(&self) -> (usize, usize) {
        self.0.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.0.add(x, y, col, a);
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.0.add(x, y, col, a);
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        self.0.dim(x, y, k);
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        self.0.grey(x, y, k);
    }
}

impl<'a> Pen<'a> {
    /// A pen that mixes colour onto `s` through `v`.
    pub fn new(s: &'a mut dyn Surface, v: View) -> Pen<'a> {
        Pen { s, v, add: false }
    }

    /// A pen that adds light onto `s` through `v` (the kit's `lighter`).
    pub fn light(s: &'a mut dyn Surface, v: View) -> Pen<'a> {
        Pen { s, v, add: true }
    }

    /// The view it draws through.
    pub fn view(&self) -> View {
        self.v
    }

    fn surface(&mut self) -> Box<dyn Surface + '_> {
        if self.add {
            Box::new(Adding(&mut *self.s))
        } else {
            Box::new(Mixing(&mut *self.s))
        }
    }

    /// Draws straight on the picture (in picture pixels, not the world's) with the pen's way of mixing.
    pub fn raw(&mut self, f: impl FnOnce(&mut dyn Surface)) {
        f(&mut *self.surface());
    }

    /// A filled rectangle.
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, col: V3, a: f64) {
        self.poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], col, a);
    }

    /// A filled rectangle with corners rounded to radius `r`.
    #[allow(clippy::too_many_arguments)]
    pub fn rrect(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, col: V3, a: f64) {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        if r <= 0.0 {
            self.rect(x, y, w, h, col, a);
            return;
        }
        // each corner a quarter circle in four steps
        const QUARTER: [(f64, f64); 5] = [
            (1.0, 0.0),
            (0.923_879_532_511_286_7, 0.382_683_432_365_089_8),
            (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
            (0.382_683_432_365_089_8, 0.923_879_532_511_286_7),
            (0.0, 1.0),
        ];
        let mut pts = Vec::with_capacity(20);
        let corners = [
            (x + w - r, y + h - r, 1.0, 1.0),
            (x + r, y + h - r, -1.0, 1.0),
            (x + r, y + r, -1.0, -1.0),
            (x + w - r, y + r, 1.0, -1.0),
        ];
        for (i, &(cx, cy, sx, sy)) in corners.iter().enumerate() {
            for j in 0..5 {
                // walk each corner the same way round the outline
                let (u, v) = if i % 2 == 0 { QUARTER[j] } else { QUARTER[4 - j] };
                pts.push((cx + sx * u * r, cy + sy * v * r));
            }
        }
        self.poly(&pts, col, a);
    }

    /// A rounded rectangle filled with `fill` and edged `sw` wide in `edge`, the edge on the outline's line.
    #[allow(clippy::too_many_arguments)]
    pub fn rrect_edged(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, fill: V3, edge: V3, sw: f64) {
        let e = sw / 2.0;
        self.rrect(x - e, y - e, w + sw, h + sw, r + e, edge, 1.0);
        self.rrect(x + e, y + e, w - sw, h - sw, (r - e).max(0.0), fill, 1.0);
    }

    /// A filled polygon.
    pub fn poly(&mut self, pts: &[(f64, f64)], col: V3, a: f64) {
        let v = self.v;
        let pts: Vec<(f64, f64)> = pts.iter().map(|&p| v.at(p)).collect();
        px::poly(&mut *self.surface(), &pts, col, a);
    }

    /// A filled disc.
    pub fn disc(&mut self, c: (f64, f64), r: f64, col: V3, a: f64) {
        let (c, r) = (self.v.at(c), r * self.v.z);
        px::disc(&mut *self.surface(), c, r, col, a);
    }

    /// A ring of radius `r`, `w` wide.
    pub fn ring(&mut self, c: (f64, f64), r: f64, w: f64, col: V3, a: f64) {
        let (c, r, w) = (self.v.at(c), r * self.v.z, w * self.v.z);
        px::ring(&mut *self.surface(), c, r, w, col, a);
    }

    /// A line `w` wide with round ends.
    pub fn line(&mut self, p: (f64, f64), q: (f64, f64), w: f64, col: V3, a: f64) {
        let (p, q, w) = (self.v.at(p), self.v.at(q), w * self.v.z);
        px::line(&mut *self.surface(), p, q, w, col, a);
    }

    /// A filled ellipse of radii `rx` and `ry` round `c`.
    pub fn ellipse(&mut self, c: (f64, f64), rx: f64, ry: f64, col: V3, a: f64) {
        let (c, rx, ry) = (self.v.at(c), rx * self.v.z, ry * self.v.z);
        if !(rx > 0.0 && ry > 0.0) || a <= 0.0 {
            return;
        }
        let mut s = self.surface();
        let (w, h) = s.size();
        let ya = (c.1 - ry).floor().max(0.0) as i32;
        let yb = (c.1 + ry).ceil().min(h as f64 - 1.0) as i32;
        let xa = (c.0 - rx).floor().max(0.0) as i32;
        let xb = (c.0 + rx).ceil().min(w as f64 - 1.0) as i32;
        for y in ya..=yb {
            let dy = (f64::from(y) + 0.5 - c.1) / ry;
            for x in xa..=xb {
                let dx = (f64::from(x) + 0.5 - c.0) / rx;
                if dx * dx + dy * dy <= 1.0 {
                    s.mix(x, y, col, a);
                }
            }
        }
    }

    /// The part of a ring of radius `r`, `w` wide, from angle `a0` to `a1` (radians, 0 to the right, growing
    /// clockwise on the screen).
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&mut self, c: (f64, f64), r: f64, w: f64, a0: f64, a1: f64, col: V3, a: f64) {
        let (c, r, w) = (self.v.at(c), r * self.v.z, w * self.v.z);
        px::arc(&mut *self.surface(), c, r, w, a0, a1, col, a);
    }

    /// A one-channel mask (a [`crate::font::text_mask`]) with its top left at `at`, each of its pixels a square
    /// `cell` world pixels wide.
    pub fn mask(&mut self, m: &Img<u8>, at: (f64, f64), cell: f64, col: V3, a: f64) {
        for y in 0..m.h {
            for (x, &v) in m.row(y).iter().enumerate() {
                if v != 0 {
                    let (px, py) = (at.0 + x as f64 * cell, at.1 + y as f64 * cell);
                    self.rect(px, py, cell, cell, col, a);
                }
            }
        }
    }

    /// `text` in the pixel font, its top left at `at`, each font pixel `cell` world pixels wide, in `col` over a
    /// one-pixel `ink` outline.
    pub fn words(&mut self, text: &str, at: (f64, f64), cell: f64, col: V3, ink: V3, a: f64) {
        let m = crate::font::text_mask(text, 1);
        self.mask(&crate::font::dilate(&m, 1), (at.0 - cell, at.1 - cell), cell, ink, a);
        self.mask(&m, at, cell, col, a);
    }

    /// A ball picture (RGBA, the ball centred and filling it) drawn round `c` at radius `r`, turned by `angle`
    /// (radians, clockwise) and stretched `sx` across and `sy` down before it is turned, its cover times `a`.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(&mut self, c: (f64, f64), r: f64, img: &Img<u8>, angle: f64, sx: f64, sy: f64, a: f64) {
        if img.c != 4 || img.w == 0 || img.h == 0 || r.is_nan() || r <= 0.0 || a <= 0.0 {
            return;
        }
        let (c, rp) = (self.v.at(c), r * self.v.z);
        // picture pixels to sprite pixels
        let k = (img.w as f64 / 2.0) / rp;
        let (cos, sin) = (dmath::cos(angle), dmath::sin(angle));
        let reach = rp * sx.max(sy) * 1.5 + 1.0;
        let mut s = self.surface();
        let (w, h) = s.size();
        let ya = (c.1 - reach).floor().max(0.0) as i32;
        let yb = (c.1 + reach).ceil().min(h as f64 - 1.0) as i32;
        let xa = (c.0 - reach).floor().max(0.0) as i32;
        let xb = (c.0 + reach).ceil().min(w as f64 - 1.0) as i32;
        for y in ya..=yb {
            for x in xa..=xb {
                let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
                // turn back, then unstretch
                let (u, v) = ((dx * cos + dy * sin) / sx, (-dx * sin + dy * cos) / sy);
                let (ix, iy) = (u * k + img.w as f64 / 2.0, v * k + img.h as f64 / 2.0);
                if ix < 0.0 || iy < 0.0 || ix >= img.w as f64 || iy >= img.h as f64 {
                    continue;
                }
                let p = img.px(ix as usize, iy as usize);
                let cover = f64::from(p[3]) / 255.0 * a;
                if cover > 0.0 {
                    s.mix(x, y, [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])], cover);
                }
            }
        }
    }

    /// A beam of light: the trapezoid from `top` to `bottom` (each `(x, y, half width)`), its light `a0` at the top
    /// fading to `a1` at the bottom, added.
    pub fn beam(&mut self, top: (f64, f64, f64), bottom: (f64, f64, f64), col: V3, a0: f64, a1: f64) {
        let v = self.v;
        let (t, b) = (v.at((top.0, top.1)), v.at((bottom.0, bottom.1)));
        let (ht, hb) = (top.2 * v.z, bottom.2 * v.z);
        if b.1 <= t.1 {
            return;
        }
        let s = &mut *self.s;
        let (w, h) = s.size();
        let ya = t.1.floor().max(0.0) as i32;
        let yb = b.1.ceil().min(h as f64 - 1.0) as i32;
        for y in ya..=yb {
            let u = (f64::from(y) + 0.5 - t.1) / (b.1 - t.1);
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let (x, half, a) = (lerp(t.0, b.0, u), lerp(ht, hb, u), lerp(a0, a1, u));
            let xa = (x - half).floor().max(0.0) as i32;
            let xb = (x + half).ceil().min(w as f64 - 1.0) as i32;
            for xi in xa..=xb {
                let cx = f64::from(xi) + 0.5;
                if (cx - x).abs() <= half {
                    s.add(xi, y, col, a);
                }
            }
        }
    }
}

/// A surface used as it is.
struct Mixing<'a>(&'a mut dyn Surface);

impl Surface for Mixing<'_> {
    fn size(&self) -> (usize, usize) {
        self.0.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.0.mix(x, y, col, a);
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.0.add(x, y, col, a);
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        self.0.dim(x, y, k);
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        self.0.grey(x, y, k);
    }
}

/// An RGBA layer the shapes paint over: colour and cover together, so it can be laid over the frame later.
pub(super) struct Rgba<'a>(pub(super) &'a mut Img<u8>);

impl Surface for Rgba<'_> {
    fn size(&self) -> (usize, usize) {
        (self.0.w, self.0.h)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if x < 0 || y < 0 || x as usize >= self.0.w || y as usize >= self.0.h {
            return;
        }
        let px = self.0.px_mut(x as usize, y as usize);
        let below = f64::from(px[3]) / 255.0;
        let cover = a + below * (1.0 - a);
        if cover <= 0.0 {
            return;
        }
        for c in 0..3 {
            let v = (col[c] * a + f64::from(px[c]) * below * (1.0 - a)) / cover;
            px[c] = v.round().clamp(0.0, 255.0) as u8;
        }
        px[3] = (cover * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.mix(x, y, col, a);
    }
    fn dim(&mut self, _x: i32, _y: i32, _k: f64) {}
    fn grey(&mut self, _x: i32, _y: i32, _k: f64) {}
}

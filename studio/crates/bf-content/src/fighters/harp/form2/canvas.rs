//! The pixel canvas the harp seal and its things are drawn on: hard pixels, no blending. A thing is drawn here first, in the
//! picture's own pixels, and then laid on the frame in one go, so it can get its outline, be cut off or shine as a whole.

use bf_picture::config::{H, W};
use bf_picture::img::Img;

/// A colour, 0 to 255; a point on the picture.
pub(super) type Rgb = [u8; 3];
pub(super) type P2 = (f64, f64);

/// A window of pixels, each empty or a colour; `x0`, `y0` is the picture's pixel of its top left one.
#[derive(Clone, Debug)]
pub(super) struct Canvas {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    px: Vec<Option<Rgb>>,
}

impl Canvas {
    /// An empty one from picture pixel (`x0`, `y0`), `w` wide and `h` high.
    pub fn new(x0: i32, y0: i32, w: i32, h: i32) -> Canvas {
        Canvas {
            x0,
            y0,
            w,
            h,
            px: vec![None; (w.max(0) * h.max(0)) as usize],
        }
    }

    /// An empty one of half-width `rx` and half-height `ry` round `c`.
    pub fn round(c: P2, rx: i32, ry: i32) -> Canvas {
        Canvas::new(c.0.round() as i32 - rx, c.1.round() as i32 - ry, 2 * rx + 1, 2 * ry + 1)
    }

    /// An empty one as big as the picture.
    pub fn screen() -> Canvas {
        Canvas::new(0, 0, W as i32, H as i32)
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let (i, j) = (x - self.x0, y - self.y0);
        (i >= 0 && j >= 0 && i < self.w && j < self.h).then(|| (j * self.w + i) as usize)
    }

    /// Sets a pixel.
    pub fn put(&mut self, x: i32, y: i32, col: Rgb) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = Some(col);
        }
    }

    /// A pixel, if something is on it.
    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        self.at(x, y).and_then(|i| self.px[i])
    }

    /// The pixels (inclusive: x from, to, y from, to) of the box round the points `p`, grown by `m`, inside the canvas.
    pub fn span(&self, p: &[P2], m: f64) -> (i32, i32, i32, i32) {
        let (mut a, mut b) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
        for q in p {
            a = (a.0.min(q.0), a.1.min(q.1));
            b = (b.0.max(q.0), b.1.max(q.1));
        }
        let lo = |v: f64, least: i32| (v - m).floor().clamp(f64::from(least), 1e6) as i32;
        let hi = |v: f64, most: i32| (v + m).ceil().clamp(-1e6, f64::from(most)) as i32;
        (
            lo(a.0, self.x0),
            hi(b.0, self.x0 + self.w - 1),
            lo(a.1, self.y0),
            hi(b.1, self.y0 + self.h - 1),
        )
    }

    /// Fills every pixel of the box round `p` (grown by `m`) whose middle `hue` gives a colour for.
    pub fn fill(&mut self, p: &[P2], m: f64, hue: impl Fn(f64, f64) -> Option<Rgb>) {
        let (xa, xb, ya, yb) = self.span(p, m);
        for y in ya..=yb {
            for x in xa..=xb {
                if let Some(c) = hue(f64::from(x) + 0.5, f64::from(y) + 0.5) {
                    self.put(x, y, c);
                }
            }
        }
    }

    /// Fills the polygon `p` (every pixel whose middle is in it or within 0.35 px of its edge).
    pub fn poly(&mut self, p: &[P2], col: Rgb) {
        if p.len() >= 3 {
            self.fill(p, 1.0, |x, y| near(p, x, y, 0.35).then_some(col));
        }
    }

    /// An ellipse round `c`.
    pub fn ellipse(&mut self, c: P2, rx: f64, ry: f64, col: Rgb) {
        self.fill(&[(c.0 - rx, c.1 - ry), (c.0 + rx, c.1 + ry)], 1.0, |x, y| {
            let (u, v) = ((x - c.0) / rx.max(0.1), (y - c.1) / ry.max(0.1));
            (u * u + v * v <= 1.0).then_some(col)
        });
    }

    /// A disc of radius `r` round `c`.
    pub fn disc(&mut self, c: P2, r: f64, col: Rgb) {
        self.ellipse(c, r, r, col);
    }

    /// A line `w` pixels thick, with round ends.
    pub fn line(&mut self, a: P2, b: P2, w: f64, col: Rgb) {
        self.rod(a, b, 0.5 * w, 0.5 * w, col);
    }

    /// A rod with round ends of radius `ra` at `a` and `rb` at `b`.
    pub fn rod(&mut self, a: P2, b: P2, ra: f64, rb: f64, col: Rgb) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy + 1e-9;
        self.fill(&[a, b], ra.max(rb) + 1.0, |x, y| {
            let t = (((x - a.0) * dx + (y - a.1) * dy) / l2).clamp(0.0, 1.0);
            let (ex, ey) = (x - a.0 - t * dx, y - a.1 - t * dy);
            let r = (ra + (rb - ra) * t).max(0.5);
            (ex * ex + ey * ey <= r * r).then_some(col)
        });
    }

    /// Puts a one-pixel outline round everything drawn so far.
    pub fn outline(&mut self, col: Rgb) {
        let was = self.clone();
        for y in self.y0..self.y0 + self.h {
            for x in self.x0..self.x0 + self.w {
                if was.get(x, y).is_none()
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(i, j)| was.get(x + i, y + j).is_some())
                {
                    self.put(x, y, col);
                }
            }
        }
    }

    /// Every drawn pixel's colour, changed by `g` (its place and its colour).
    pub fn recolour(&mut self, g: impl Fn(i32, i32, Rgb) -> Rgb) {
        for j in 0..self.h {
            for i in 0..self.w {
                if let Some(c) = &mut self.px[(j * self.w + i) as usize] {
                    *c = g(self.x0 + i, self.y0 + j, *c);
                }
            }
        }
    }

    /// Lays another canvas over this one.
    pub fn stamp(&mut self, o: &Canvas) {
        o.each(|x, y, c| self.put(x, y, c));
    }

    /// Each drawn pixel.
    pub fn each(&self, mut g: impl FnMut(i32, i32, Rgb)) {
        for j in 0..self.h {
            for i in 0..self.w {
                if let Some(c) = self.px[(j * self.w + i) as usize] {
                    g(self.x0 + i, self.y0 + j, c);
                }
            }
        }
    }

    /// Lays it on the picture, `a` of it (1 all; less: what is behind shows through the rest).
    pub fn lay(&self, arr: &mut Img<f32>, a: f64) {
        self.each(|x, y, c| {
            if x >= 0 && y >= 0 && (x as usize) < arr.w && (y as usize) < arr.h {
                let d = arr.px_mut(x as usize, y as usize);
                for (v, s) in d.iter_mut().zip(c) {
                    *v = (f64::from(*v) * (1.0 - a) + f64::from(s) * a) as f32;
                }
            }
        });
    }
}

/// Whether (`x`, `y`) is in the polygon `p`, or within `m` of its edge.
pub(super) fn near(p: &[P2], x: f64, y: f64, m: f64) -> bool {
    let (mut inside, mut d2) = (false, f64::INFINITY);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy + 1e-9)).clamp(0.0, 1.0);
        let (ex, ey) = (x - a.0 - t * dx, y - a.1 - t * dy);
        d2 = d2.min(ex * ex + ey * ey);
    }
    inside || d2 <= m * m
}

/// `a` turned toward `b` by `u` (0 to 1).
pub(super) fn mix(a: Rgb, b: Rgb, u: f64) -> Rgb {
    let u = u.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * u).round() as u8)
}

//! The little pixel canvas SARRUSOPHONE's bones, eggs, amber and rocks are drawn on: hard pixels, no blending. A part
//! is drawn here first and then laid on the frame in one go, so the whole of it can flash, shake or be cut off.

use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::raster::Frame;

/// A colour, 0 to 255.
pub(crate) type Rgb = [u8; 3];

/// A window of pixels, each empty or a colour; `x0`, `y0` is the frame pixel of its top left one.
#[derive(Clone, Debug)]
pub(crate) struct Canvas {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    px: Vec<Option<Rgb>>,
}

impl Canvas {
    /// An empty canvas of half-width `rx` and half-height `ry` round frame point `c`.
    pub fn round(c: (f64, f64), rx: i32, ry: i32) -> Canvas {
        let (x0, y0) = (c.0.round() as i32 - rx, c.1.round() as i32 - ry);
        let (w, h) = (2 * rx + 1, 2 * ry + 1);
        Canvas {
            x0,
            y0,
            w,
            h,
            px: vec![None; (w * h) as usize],
        }
    }

    /// Sets frame pixel (`x`, `y`).
    pub fn put(&mut self, x: i32, y: i32, col: Rgb) {
        let (i, j) = (x - self.x0, y - self.y0);
        if i >= 0 && j >= 0 && i < self.w && j < self.h {
            self.px[(j * self.w + i) as usize] = Some(col);
        }
    }

    /// Frame pixel (`x`, `y`), if something is on it.
    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        let (i, j) = (x - self.x0, y - self.y0);
        if i >= 0 && j >= 0 && i < self.w && j < self.h {
            self.px[(j * self.w + i) as usize]
        } else {
            None
        }
    }

    /// The box of frame pixels (inclusive) round the points `p`, grown by `m`, inside the canvas.
    fn span(&self, p: &[(f64, f64)], m: f64) -> (i32, i32, i32, i32) {
        let f = |g: fn(f64, f64) -> f64, i: f64, y: bool| p.iter().map(|q| if y { q.1 } else { q.0 }).fold(i, g);
        let lo = |v: f64, a: i32| ((v - m).floor().max(f64::from(a)).min(1e6)) as i32;
        let hi = |v: f64, b: i32| ((v + m).ceil().min(f64::from(b)).max(-1e6)) as i32;
        (
            lo(f(f64::min, f64::INFINITY, false), self.x0),
            hi(f(f64::max, f64::NEG_INFINITY, false), self.x0 + self.w - 1),
            lo(f(f64::min, f64::INFINITY, true), self.y0),
            hi(f(f64::max, f64::NEG_INFINITY, true), self.y0 + self.h - 1),
        )
    }

    /// A rod from `a` to `b`, `ra` and `rb` thick at its ends (radii), in three flat tones `[lit, mid, shade]` with a
    /// one-pixel outline; `knob` pixels at both ends stand 0.9 px proud (a bone's ends).
    #[allow(clippy::too_many_arguments)]
    pub fn rod(&mut self, a: (f64, f64), b: (f64, f64), ra: f64, rb: f64, knob: f64, tone: [Rgb; 3], out: Rgb) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy + 1e-6;
        let l = l2.sqrt();
        let (xa, xb, ya, yb) = self.span(&[a, b], ra.max(rb) + 2.0);
        for y in ya..=yb {
            for x in xa..=xb {
                let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
                let t = (((px - a.0) * dx + (py - a.1) * dy) / l2).clamp(0.0, 1.0);
                let (cx, cy) = (a.0 + t * dx, a.1 + t * dy);
                let d = ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt();
                let mut r = ra + (rb - ra) * t;
                if knob > 0.0 && (t * l < knob || (1.0 - t) * l < knob) {
                    r += 0.9;
                }
                if d > r + 1.0 {
                    continue;
                }
                let v = (py - cy) / r.max(1.0);
                self.put(
                    x,
                    y,
                    if d > r {
                        out
                    } else if v < -0.35 {
                        tone[0]
                    } else if v > 0.4 {
                        tone[2]
                    } else {
                        tone[1]
                    },
                );
            }
        }
    }

    /// Fills the polygon `p` (every pixel whose middle is in it or within 0.35 px of its edge); with `out`, first
    /// a one-pixel outline of that colour round it.
    pub fn poly(&mut self, p: &[(f64, f64)], col: Rgb, out: Option<Rgb>) {
        if p.len() < 3 {
            return;
        }
        let (xa, xb, ya, yb) = self.span(p, 1.5);
        let grow = 0.35;
        let far = out.map_or(grow, |_| 1.35);
        let mut fill: Vec<(i32, i32)> = Vec::new();
        for y in ya..=yb {
            for x in xa..=xb {
                let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
                let mut inside = false;
                let mut d2 = f64::INFINITY;
                for i in 0..p.len() {
                    let (a, b) = (p[i], p[(i + 1) % p.len()]);
                    if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0 {
                        inside = !inside;
                    }
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let t = (((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy + 1e-9)).clamp(0.0, 1.0);
                    let (ex, ey) = (px - a.0 - t * dx, py - a.1 - t * dy);
                    d2 = d2.min(ex * ex + ey * ey);
                }
                if inside || d2 <= grow * grow {
                    fill.push((x, y));
                } else if let Some(o) = out
                    && d2 <= far * far
                {
                    self.put(x, y, o);
                }
            }
        }
        for (x, y) in fill {
            self.put(x, y, col);
        }
    }

    /// A disc of radius `r` round `c`.
    pub fn disc(&mut self, c: (f64, f64), r: f64, col: Rgb) {
        let (xa, xb, ya, yb) = self.span(&[c], r + 1.0);
        for y in ya..=yb {
            for x in xa..=xb {
                let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
                if dx * dx + dy * dy <= r * r {
                    self.put(x, y, col);
                }
            }
        }
    }

    /// Turns everything drawn `q` quarter turns round frame point `c`.
    pub fn turn(&mut self, q: i32, c: (f64, f64)) {
        let old = self.clone();
        self.px.fill(None);
        let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
        for y in old.y0..old.y0 + old.h {
            for x in old.x0..old.x0 + old.w {
                if let Some(col) = old.get(x, y) {
                    let (dx, dy) = (x - cx, y - cy);
                    let (dx, dy) = match q.rem_euclid(4) {
                        1 => (-dy, dx),
                        2 => (-dx, -dy),
                        3 => (dy, -dx),
                        _ => (dx, dy),
                    };
                    self.put(cx + dx, cy + dy, col);
                }
            }
        }
    }

    /// Every drawn pixel's colour, changed by `g`.
    pub fn recolour(&mut self, g: impl Fn(i32, i32, Rgb) -> Rgb) {
        for j in 0..self.h {
            for i in 0..self.w {
                if let Some(c) = &mut self.px[(j * self.w + i) as usize] {
                    *c = g(self.x0 + i, self.y0 + j, *c);
                }
            }
        }
    }

    /// Each drawn pixel that is on the frame.
    fn each(&self, mut g: impl FnMut(usize, usize, Rgb)) {
        for j in 0..self.h {
            for i in 0..self.w {
                if let Some(c) = self.px[(j * self.w + i) as usize] {
                    let (x, y) = (self.x0 + i, self.y0 + j);
                    if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
                        g(x as usize, y as usize, c);
                    }
                }
            }
        }
    }

    /// Lays it on the frame at camera depth `z`.
    pub fn lay(&self, fr: &mut Frame, z: f64) {
        self.each(|x, y, c| {
            fr.pil.px_mut(x, y)[..3].copy_from_slice(&c);
            fr.dep.px_mut(x, y)[0] = z as f32;
        });
    }

    /// Lays it on the frame at camera depth `z`, `a` of it (1 all): what is behind shows through the rest.
    pub fn lay_glass(&self, fr: &mut Frame, z: f64, a: f64) {
        self.each(|x, y, c| {
            let d = fr.pil.px_mut(x, y);
            for (v, s) in d.iter_mut().zip(c) {
                *v = (f64::from(*v) * (1.0 - a) + f64::from(s) * a).round() as u8;
            }
            fr.dep.px_mut(x, y)[0] = z as f32;
        });
    }

    /// The frame's pixels (`y * W + x`) it covers.
    pub fn covers(&self) -> Vec<usize> {
        let mut out = Vec::new();
        self.each(|x, y, _| out.push(y * W + x));
        out
    }

    /// Lays it on a float picture, `a` of it (1 all).
    pub fn lay_over(&self, arr: &mut Img<f32>, a: f64) {
        self.each(|x, y, c| {
            let d = arr.px_mut(x, y);
            for (v, s) in d.iter_mut().zip(c) {
                *v = (f64::from(*v) * (1.0 - a) + f64::from(s) * a) as f32;
            }
        });
    }
}

/// `a` turned toward `b` by `u` (0 to 1).
pub(crate) fn mix(a: Rgb, b: Rgb, u: f64) -> Rgb {
    let u = u.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * u).round() as u8)
}

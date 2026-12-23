//! A pen on the page ([`Pen`]) and the sheet it draws on ([`Layer`]).

use bf_core::dmath::{TAU, cos, sin};

use super::air::Eye;
use super::geom::P;
use super::plot::{self, Canvas, S};
use crate::camera::V3;
use crate::img::Img;

/// A clear sheet over the frame that shapes are painted on: each pixel's colour as much as it is covered, and how much
/// it is covered (0 to 1).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layer {
    px: Img<f32>,
}

impl Layer {
    pub(crate) fn new(w: usize, h: usize) -> Layer {
        Layer { px: Img::new(w, h, 4) }
    }

    /// How much of the pixel (`x`, `y`) is covered, 0 to 1.
    pub(crate) fn cover(&self, x: usize, y: usize) -> f64 {
        f64::from(self.px.px(x, y)[3])
    }

    /// The colour `under` with `k` of what is painted at the pixel (`x`, `y`) over it.
    pub(crate) fn over(&self, x: usize, y: usize, under: V3, k: f64) -> V3 {
        let p = self.px.px(x, y);
        let keep = 1.0 - f64::from(p[3]) * k;
        std::array::from_fn(|c| under[c] * keep + f64::from(p[c]) * k)
    }
}

impl Canvas for Layer {
    fn size(&self) -> (usize, usize) {
        (self.px.w, self.px.h)
    }
    fn mix(&mut self, x: usize, y: usize, col: V3, a: f64) {
        let (keep, a) = ((1.0 - a) as f32, a as f32);
        let p = self.px.px_mut(x, y);
        for (v, c) in p.iter_mut().zip([col[0], col[1], col[2], 1.0]) {
            *v = *v * keep + c as f32 * a;
        }
    }
    fn run(&mut self, y: usize, from: usize, past: usize, col: V3, a: f64) {
        let keep = (1.0 - a) as f32;
        let add = [col[0], col[1], col[2], 1.0].map(|c| (c * a) as f32);
        for p in self.px.row_mut(y)[4 * from..4 * past].chunks_exact_mut(4) {
            for (v, c) in p.iter_mut().zip(add) {
                *v = *v * keep + c;
            }
        }
    }
}

/// Draws hard-edged shapes on the page, in balls: on its paper, under the lamp's light and every shadow
/// ([`Fx::paper`](super::Fx::paper)), or in light that shines by itself ([`Fx::light`](super::Fx::light)). `a` is how much
/// a shape covers, 0 to 1.
pub struct Pen<'a> {
    pub(super) on: &'a mut Layer,
    pub(super) eye: Eye,
}

impl Pen<'_> {
    fn at(&self, p: P) -> S {
        self.eye.at(p)
    }

    /// A filled polygon.
    pub fn poly(&mut self, pts: &[P], col: V3, a: f64) -> &mut Self {
        let pts: Vec<S> = pts.iter().map(|&p| self.at(p)).collect();
        plot::poly(self.on, &pts, col, a);
        self
    }

    /// A filled disc.
    pub fn disc(&mut self, c: P, r: f64, col: V3, a: f64) -> &mut Self {
        plot::disc(self.on, self.eye.at(c), r * self.eye.rp, col, a);
        self
    }

    /// A ring, its middle line `r` out and `w` wide.
    pub fn ring(&mut self, c: P, r: f64, w: f64, col: V3, a: f64) -> &mut Self {
        plot::ring(self.on, self.eye.at(c), r * self.eye.rp, w * self.eye.rp, col, a);
        self
    }

    /// A line `w` wide with round ends.
    pub fn line(&mut self, p: P, q: P, w: f64, col: V3, a: f64) -> &mut Self {
        plot::line(self.on, self.eye.at(p), self.eye.at(q), w * self.eye.rp, col, a);
        self
    }

    /// A line through `pts`, `w0` wide at the first and `w1` at the last.
    pub fn stroke(&mut self, pts: &[P], w0: f64, w1: f64, col: V3, a: f64) -> &mut Self {
        let n = (pts.len().max(2) - 1) as f64;
        let half = |i: usize| 0.5 * self.eye.rp * (w0 + (w1 - w0) * i as f64 / n);
        for (i, q) in pts.windows(2).enumerate() {
            let (p, q) = (self.eye.at(q[0]), self.eye.at(q[1]));
            plot::taper(self.on, (p, half(i)), (q, half(i + 1)), col, a);
        }
        self
    }

    /// The part of a ring from the angle `a0` to `a1`.
    #[allow(clippy::too_many_arguments)] // an arc's own numbers
    pub fn arc(&mut self, c: P, r: f64, w: f64, a0: f64, a1: f64, col: V3, a: f64) -> &mut Self {
        let n = ((a1 - a0).abs() / TAU * 48.0).ceil().clamp(2.0, 96.0) as usize;
        let pts: Vec<P> = (0..=n)
            .map(|i| {
                let an = a0 + (a1 - a0) * i as f64 / n as f64;
                (c.0 + r * cos(an), c.1 + r * sin(an))
            })
            .collect();
        self.stroke(&pts, w, w, col, a)
    }

    /// A filled ellipse, `rx` along the angle `turn` and `ry` across it.
    pub fn oval(&mut self, c: P, rx: f64, ry: f64, turn: f64, col: V3, a: f64) -> &mut Self {
        let (ct, st) = (cos(turn), sin(turn));
        let pts: Vec<P> = (0..32)
            .map(|i| {
                let an = f64::from(i) * TAU / 32.0;
                let (x, y) = (rx * cos(an), ry * sin(an));
                (c.0 + x * ct - y * st, c.1 + x * st + y * ct)
            })
            .collect();
        self.poly(&pts, col, a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layer painted twice over is what two coats of paint on the page are.
    #[test]
    fn a_layer_is_the_paint_laid_over_what_it_covers() {
        let mut layer = Layer::new(4, 4);
        let (red, blue, under) = ([200.0, 20.0, 10.0], [10.0, 30.0, 220.0], [240.0, 230.0, 200.0]);
        layer.mix(1, 1, red, 0.5);
        layer.run(1, 0, 3, blue, 0.25);
        let twice = |c: usize| (under[c] * 0.5 + red[c] * 0.5) * 0.75 + blue[c] * 0.25;
        let got = layer.over(1, 1, under, 1.0);
        assert!((0..3).all(|c| (got[c] - twice(c)).abs() < 1e-3), "{got:?}");
        assert_eq!(layer.over(3, 3, under, 1.0), under);
        assert!((layer.cover(0, 1) - 0.25).abs() < 1e-6);
    }
}

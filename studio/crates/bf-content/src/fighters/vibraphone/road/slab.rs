//! A bar of the road: a slab of aluminium anywhere in the ring, lying, standing on its edge or tumbling. Cool steel, never
//! the dream's rose, and no tubes: that keeps the road apart from SWEET DREAMS.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;

use super::super::draw::{INK, LIT, P2, STEEL, W2, WHITE, dim, edge, fill, lerp_p, line, mix, oval, px, spans};

/// How thick a bar is.
pub(super) const THICK: f64 = 0.14;
/// Where the cords go through, from the road's middle.
pub(super) const CORD: f64 = 0.74;

/// One bar as it lies or flies.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slab {
    /// Its middle on the floor, how high its underside is, and the road's way (across the bar).
    pub(super) c: W2,
    pub(super) h: f64,
    pub(super) u: W2,
    pub(super) len: f64,
    pub(super) wide: f64,
    /// Turned over its long side, and one end up (radians).
    pub(super) pitch: f64,
    pub(super) tilt: f64,
    /// Lit (0 to 1), and its size.
    pub(super) lit: f64,
    pub(super) k: f64,
}

impl Slab {
    /// The point `l` along its length, `w` across it and `n` through it (each -1 to 1).
    pub(super) fn at(&self, cam: &Cam, l: f64, w: f64, n: f64) -> P2 {
        let side = [-self.u[1], self.u[0]];
        let (sp, cp) = (dmath::sin(self.pitch), dmath::cos(self.pitch));
        let (st, ct) = (dmath::sin(self.tilt), dmath::cos(self.tilt));
        let (l, w, n) = (
            0.5 * self.k * self.len * l,
            0.5 * self.k * self.wide * w,
            0.5 * self.k * THICK * n,
        );
        let across = w * cp + n * sp;
        let up = -w * sp + n * cp;
        px(
            cam,
            [
                self.c[0] + self.u[0] * across + side[0] * l * ct,
                self.c[1] + self.u[1] * across + side[1] * l * ct,
            ],
            (self.h + 0.5 * THICK + up + l * st).max(0.0),
        )
    }

    /// Its shadow on the floor, smaller and further off the higher it is.
    pub(super) fn shadow(&self, arr: &mut Img<f32>, cam: &Cam) {
        let mut flat = *self;
        flat.h = 0.0;
        flat.tilt = 0.0;
        flat.pitch = 0.0;
        flat.wide *= dmath::cos(self.pitch).abs().max(0.3);
        let off = (1.0 + 5.0 * self.h, 2.0 + 3.0 * self.h);
        let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(l, w)| {
            let p = flat.at(cam, l, w, -1.0);
            (p.0 + off.0, p.1 + off.1)
        });
        let k = 1.0 - 0.45 / (1.0 + 0.9 * self.h);
        spans(&q, |x, y| dim(arr, x, y, k));
    }

    /// The bar.
    pub(super) fn draw(&self, arr: &mut Img<f32>, cam: &Cam) {
        if self.k < 0.06 {
            return;
        }
        // its six sides, each round the same way seen from outside; the ones that look at the camera show
        let v = |l: f64, w: f64, n: f64| self.at(cam, l, w, n);
        let area = |q: &[P2; 4]| -> f64 {
            (0..4)
                .map(|i| q[i].0 * q[(i + 1) % 4].1 - q[(i + 1) % 4].0 * q[i].1)
                .sum()
        };
        let flat = Slab {
            pitch: 0.0,
            tilt: 0.0,
            ..*self
        };
        let up = {
            let f = |l: f64, w: f64| flat.at(cam, l, w, 1.0);
            area(&[f(-1.0, -1.0), f(1.0, -1.0), f(1.0, 1.0), f(-1.0, 1.0)]).signum()
        };
        let hue = |c: V3, lit: V3| mix(c, lit, self.lit);
        let front = hue(STEEL[2], LIT[1]);
        let top = [
            v(-1.0, -1.0, 1.0),
            v(1.0, -1.0, 1.0),
            v(1.0, 1.0, 1.0),
            v(-1.0, 1.0, 1.0),
        ];
        let sides = [
            // underneath
            (
                [
                    v(-1.0, 1.0, -1.0),
                    v(1.0, 1.0, -1.0),
                    v(1.0, -1.0, -1.0),
                    v(-1.0, -1.0, -1.0),
                ],
                hue(mix(STEEL[2], STEEL[0], 0.62), LIT[0]),
            ),
            // the two ends
            (
                [
                    v(1.0, -1.0, -1.0),
                    v(1.0, 1.0, -1.0),
                    v(1.0, 1.0, 1.0),
                    v(1.0, -1.0, 1.0),
                ],
                front,
            ),
            (
                [
                    v(-1.0, 1.0, -1.0),
                    v(-1.0, -1.0, -1.0),
                    v(-1.0, -1.0, 1.0),
                    v(-1.0, 1.0, 1.0),
                ],
                front,
            ),
            // the two long sides
            (
                [
                    v(-1.0, -1.0, -1.0),
                    v(1.0, -1.0, -1.0),
                    v(1.0, -1.0, 1.0),
                    v(-1.0, -1.0, 1.0),
                ],
                front,
            ),
            (
                [
                    v(1.0, 1.0, -1.0),
                    v(-1.0, 1.0, -1.0),
                    v(-1.0, 1.0, 1.0),
                    v(1.0, 1.0, 1.0),
                ],
                front,
            ),
        ];
        let shows = |q: &[P2; 4]| area(q) * up > 0.0;
        for q in sides.iter().map(|s| &s.0).chain([&top]).filter(|q| shows(q)) {
            edge(arr, q, 2.4, INK, 1.0);
        }
        for (q, col) in sides.iter().filter(|s| shows(&s.0)) {
            fill(arr, q, *col, 1.0);
        }
        if !shows(&top) {
            return;
        }
        fill(arr, &top, hue(STEEL[0], LIT[0]), 1.0);
        // the arch cut out of its middle shows as a darker belly; a sheen runs across it
        let band = |arr: &mut Img<f32>, a: f64, b: f64, lean: f64, col: V3| {
            fill(
                arr,
                &[
                    v(a, -1.0, 1.0),
                    v(b, -1.0, 1.0),
                    v(b + lean, 1.0, 1.0),
                    v(a + lean, 1.0, 1.0),
                ],
                col,
                1.0,
            );
        };
        band(arr, -0.36, -0.16, 0.08, hue(mix(STEEL[0], STEEL[1], 0.6), WHITE));
        band(arr, -0.1, -0.04, 0.08, hue(mix(STEEL[0], STEEL[1], 0.6), WHITE));
        // the long edge at the side of the light is bright, the other one dark
        let mid = |w: f64| v(0.0, w, 1.0);
        let (a, b) = (mid(-1.0), mid(1.0));
        let lit = if a.0 + a.1 < b.0 + b.1 { -1.0 } else { 1.0 };
        let inset = |l: f64, w: f64, d: f64| {
            let (p, q) = (v(l, w, 1.0), v(l, -w, 1.0));
            let len = dmath::hypot(q.0 - p.0, q.1 - p.1).max(1.0);
            lerp_p(p, q, (d / len).min(0.5))
        };
        line(
            arr,
            inset(-0.98, -lit, 1.4),
            inset(0.98, -lit, 1.4),
            1.6,
            hue(mix(STEEL[0], STEEL[2], 0.5), LIT[1]),
            1.0,
        );
        line(
            arr,
            inset(-0.98, lit, 1.2),
            inset(0.98, lit, 1.2),
            2.0,
            hue(STEEL[1], WHITE),
            1.0,
        );
    }

    /// The holes the cords go through, `aside` the road's own middle from the bar's.
    pub(super) fn holes(&self, arr: &mut Img<f32>, cam: &Cam, aside: f64) {
        for s in [-CORD, CORD] {
            let l = (s - aside) / (0.5 * self.len);
            if l.abs() < 0.93 {
                let p = self.at(cam, l, 0.0, 1.0);
                oval(arr, (p.0, p.1 + 0.8), 2.8, 2.0, mix(STEEL[1], WHITE, self.lit), 1.0);
                oval(arr, p, 2.4, 1.8, INK, 1.0);
            }
        }
    }
}

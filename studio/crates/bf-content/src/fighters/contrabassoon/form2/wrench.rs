//! The pipe wrench: held flat at the height of the balls' middles, so that the camera sees its open mouth from every side.
//! Its head goes round the enemy: the heel jaw this side, the hook jaw behind it, and the shank past it on the side that is
//! further up the picture. The hook really slides: its rattling open is the threat.

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::scene::R_BALL as R;

use super::kit::{INK, P2, Pix, RED, STEEL, W2, deep, dirv, dist, edge, fill, lerp, line, px, slab, ss, step_from};

/// How long its handle is, from its butt to the heel jaw; how thick; how thick the jaws are (units).
const HANDLE: f64 = 1.3;
const THICK: f64 = 0.27;
const HEEL: f64 = 0.3;
const HOOK: f64 = 0.34;
/// How far the jaws reach to either side of the middle line.
const WIDE: f64 = 0.52;
/// The side face (pixels).
const SIDE: f64 = 4.0;

/// How it is held.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wrench {
    /// Its owner's middle on the floor, and how high the wrench is over it.
    pub(super) at: W2,
    pub(super) h: f64,
    /// Which way it points (ring frame), how far out the middle of its jaws is, how far they are open.
    pub(super) th: f64,
    pub(super) out: f64,
    pub(super) jaw: f64,
}

/// The parts of it that have their own place in the picture's depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// The shank with the hook, and the heel with the handle.
    Hook,
    Shank,
    Handle,
}

impl Wrench {
    /// +1 or -1: the side its shank is on, the one further up the picture.
    fn side(&self) -> f64 {
        let d = dirv(self.th);
        // to its left as seen from above: (-d1, d0); down the picture is (1, 1)
        if -d[1] + d[0] > 0.02 { -1.0 } else { 1.0 }
    }

    /// Held close, it is beside the ball, not through it: how far to the side of the middle line.
    fn aside(&self) -> f64 {
        let u = ss(2.0, 1.45, self.out);
        -self.side() * 0.52 * u
    }

    fn p(&self, cam: &Cam, x: f64, y: f64) -> P2 {
        px(cam, step_from(self.at, self.th, x, y + self.aside()), self.h)
    }

    /// Where its jaws' middle is on the floor.
    pub(super) fn mouth(&self) -> W2 {
        step_from(self.at, self.th, self.out, self.aside())
    }

    /// How deep a part lies, as the painter sorts.
    pub(super) fn depth(&self, cam: &Cam, part: Part) -> f64 {
        let s = self.side();
        let q = match part {
            Part::Hook => step_from(self.at, self.th, self.out + self.jaw / 2.0 + HOOK / 2.0, self.aside()),
            Part::Shank => step_from(
                self.at,
                self.th,
                self.out,
                self.aside() + s * (self.jaw / 2.0 + 0.2).max(0.5),
            ),
            Part::Handle => {
                let x = self.out - self.jaw / 2.0 - HEEL / 2.0;
                step_from(self.at, self.th, x, self.aside())
            }
        };
        deep(cam, q, R)
    }

    /// A box of it: from `x0` to `x1` along and `y0` to `y1` across.
    fn block(&self, cam: &Cam, x: [f64; 2], y: [f64; 2]) -> Vec<P2> {
        [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])]
            .iter()
            .map(|&(a, b)| self.p(cam, a, b))
            .collect()
    }

    pub(super) fn draw(&self, cam: &Cam, arr: &mut Pix, part: Part) {
        let s = self.side();
        let (near, far) = (self.out - self.jaw / 2.0, self.out + self.jaw / 2.0);
        // the shank passes the ball in its mouth
        let shank = [(self.jaw / 2.0 + 0.04).max(0.3), (self.jaw / 2.0 + 0.3).max(0.56)];
        match part {
            Part::Hook => {
                let y = [-s * WIDE, s * shank[1]];
                slab(arr, &self.block(cam, [far, far + HOOK], y), SIDE, STEEL);
                self.teeth(cam, arr, far, -1.0);
            }
            Part::Shank => {
                let y = [s * shank[0], s * shank[1]];
                slab(arr, &self.block(cam, [near - 0.62, far + 0.1], y), SIDE, STEEL);
                // its rack
                let n = ((far - near + 0.62) / 0.13) as i64;
                for i in 1..n {
                    let x = near - 0.62 + 0.13 * i as f64;
                    let (p, q) = (self.p(cam, x, s * shank[0]), self.p(cam, x, s * (shank[0] + 0.1)));
                    line(arr, p, q, 1.2, STEEL[0], 1.0);
                }
            }
            Part::Handle => {
                let butt = near - HEEL - HANDLE;
                let bar = [
                    self.p(cam, near - HEEL, THICK / 2.0),
                    self.p(cam, near - HEEL, -THICK / 2.0),
                    self.p(cam, butt + 0.3, -THICK / 2.0),
                    self.p(cam, butt, -THICK * 0.72),
                    self.p(cam, butt, THICK * 0.72),
                    self.p(cam, butt + 0.3, THICK / 2.0),
                ];
                slab(arr, &bar, SIDE, RED);
                // the hole in its end
                let c = self.p(cam, butt + 0.14, 0.0);
                super::kit::oval(arr, c, 2.4, 2.0, INK, 1.0);
                // the heel jaw reaches over to the shank, with the nut on it
                let y = [-s * WIDE, s * shank[1]];
                slab(arr, &self.block(cam, [near - HEEL, near], y), SIDE, STEEL);
                self.teeth(cam, arr, near, 1.0);
                let nut = self.block(
                    cam,
                    [near - HEEL - 0.27, near - HEEL + 0.02],
                    [s * (shank[0] - 0.1), s * (shank[1] + 0.1)],
                );
                slab(arr, &nut, SIDE, STEEL);
                for i in 1..4 {
                    let y = lerp(shank[0] - 0.1, shank[1] + 0.1, f64::from(i) / 4.0);
                    let (p, q) = (self.p(cam, near - HEEL - 0.25, s * y), self.p(cam, near - HEEL, s * y));
                    line(arr, p, q, 1.2, INK, 1.0);
                }
            }
        }
    }

    /// The teeth of a jaw whose face is at `x` and looks along `way`.
    fn teeth(&self, cam: &Cam, arr: &mut Pix, x: f64, way: f64) {
        let n = 5;
        for i in 0..n {
            let (a, b) = (
                -WIDE + 0.04 + (2.0 * WIDE - 0.08) * f64::from(i) / f64::from(n),
                -WIDE + 0.04 + (2.0 * WIDE - 0.08) * f64::from(i + 1) / f64::from(n),
            );
            let tri = [
                self.p(cam, x - 0.02 * way, a),
                self.p(cam, x + 0.09 * way, (a + b) / 2.0),
                self.p(cam, x - 0.02 * way, b),
            ];
            edge(arr, &tri, 2.2, INK, 1.0);
            fill(arr, &tri, STEEL[2], 1.0);
        }
    }

    /// The arc its head has just come round: a crescent of steel behind it, from `th0` to where it points now, `a` strong.
    pub(super) fn sweep(&self, cam: &Cam, arr: &mut Pix, th0: f64, a: f64) {
        let mut d = (self.th - th0).rem_euclid(2.0 * PI);
        if d > PI {
            d -= 2.0 * PI;
        }
        if d.abs() < 0.12 || a <= 0.02 {
            return;
        }
        let n = 10;
        let mut pts: Vec<P2> = Vec::new();
        for i in 0..=n {
            let u = f64::from(i) / f64::from(n);
            pts.push(px(cam, step_from(self.at, th0 + d * u, self.out + 0.45, 0.0), self.h));
        }
        for i in (0..=n).rev() {
            let u = f64::from(i) / f64::from(n);
            pts.push(px(
                cam,
                step_from(self.at, th0 + d * u, self.out + 0.45 - 0.42 * u, 0.0),
                self.h,
            ));
        }
        edge(arr, &pts, 2.0, INK, 0.7 * a);
        fill(arr, &pts, STEEL[2], a);
    }

    /// How long it looks on the picture, for whoever must keep clear of it.
    #[allow(dead_code)]
    pub(super) fn length(&self, cam: &Cam) -> f64 {
        dist(self.p(cam, 0.75, 0.0), self.p(cam, self.out + 0.6, 0.0))
    }
}

/// The wrench on its own, seen flat as a picture: turned by `th`, `k` pixels a unit, its middle at `c` (the finale, the bill,
/// its splinters).
pub(super) fn flat(arr: &mut Pix, c: P2, th: f64, k: f64, cols: [[V3; 3]; 2]) {
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let q = |x: f64, y: f64| (c.0 + k * (x * co - y * si), c.1 + k * (x * si + y * co));
    let quad = |x: [f64; 2], y: [f64; 2]| vec![q(x[0], y[0]), q(x[1], y[0]), q(x[1], y[1]), q(x[0], y[1])];
    slab(arr, &quad([-1.3, 0.1], [-0.14, 0.14]), 0.0, cols[0]);
    slab(arr, &quad([0.05, 0.35], [-0.45, 0.5]), 0.0, cols[1]);
    slab(arr, &quad([-0.3, 1.05], [-0.72, -0.45]), 0.0, cols[1]);
    slab(arr, &quad([0.85, 1.2], [-0.72, 0.5]), 0.0, cols[1]);
}

//! The goal on one of the two far ropes: white posts, a net over a filled dark inside. The dark is what makes a white goal stand on white ice, hides
//! the ropes behind it and shows whether anybody is in it. It drops in from above (CLANG), bulges where the ball hits it, and can have a hole.

use bf_core::dmath;
use bf_picture::camera::Cam;
use bf_picture::scene::{A, to_world};

use super::lay::{Lay, P2, Rgb, WHITE, star};
use super::show::{ALONG, OUT, W2};

/// How high and deep it is.
pub(super) const HIGH: f64 = 2.8;
const DEEP: f64 = 0.85;
/// How high up its back the roof ends, and how deep that is.
const ROOF: f64 = 0.45;

const INSIDE: Rgb = [26, 28, 42];
const NET: Rgb = [206, 210, 226];
const SIDE_NET: Rgb = [138, 142, 166];
const POST: Rgb = [250, 250, 252];
const POST_SHADE: Rgb = [164, 168, 194];

/// A goal as one frame draws it.
#[derive(Clone, Copy, Debug)]
pub(super) struct GoalNow {
    pub end: usize,
    pub half: f64,
    /// How far above the floor it hangs still, and how far it is squeezed by landing.
    pub up: f64,
    pub squash: f64,
    /// Where the ball pulls the net: along the rope, how high, how far out.
    pub bulge: Option<(f64, f64, f64)>,
    /// The hole in it: along the rope, how high, how big (pixels).
    pub hole: Option<(f64, f64, f64)>,
    /// How it shakes, in pixels.
    pub shake: f64,
}

impl GoalNow {
    /// The point `u` along the rope from the goal's middle, `h` high, `o` behind the goal line, on the screen.
    fn at(&self, cam: &Cam, u: f64, h: f64, o: f64) -> P2 {
        let q = floor(self.end, u, o);
        let h = self.up + h * (1.0 - self.squash);
        let p = cam.wp(&[to_world(q[0], q[1], h)])[0];
        (p.0 + self.shake, p.1)
    }

    /// The net: `v` 0 is the bar, then the roof, then down the back to the floor at 1.
    fn net(&self, cam: &Cam, u: f64, v: f64) -> P2 {
        const EDGE: f64 = 0.25;
        let (mut o, h) = if v < EDGE {
            (DEEP * ROOF * v / EDGE, HIGH)
        } else {
            let s = (v - EDGE) / (1.0 - EDGE);
            (DEEP * (ROOF + (1.0 - ROOF) * s), HIGH * (1.0 - s))
        };
        if let Some((bu, bh, bo)) = self.bulge {
            let (x, y) = ((u - bu) / 0.62, (h - bh) / 0.75);
            o += bo * dmath::exp(-(x * x) - y * y);
        }
        self.at(cam, u, h, o)
    }

    /// The camera depth of its goal line, and of its back.
    pub fn depth(&self, cam: &Cam, o: f64) -> f64 {
        let q = floor(self.end, 0.0, o);
        cam.depth(&[to_world(q[0], q[1], 0.5)])[0]
    }

    fn layer(&self, cam: &Cam) -> Lay {
        let c = self.at(cam, 0.0, 0.5 * HIGH, 0.3);
        Lay::round(c, 60.0 + 36.0 * self.half, 100.0)
    }

    /// Everything behind the ball: the dark inside and the net.
    pub fn back(&self, cam: &Cam) -> Lay {
        let (a, b) = (-self.half, self.half);
        let mut l = self.layer(cam);
        let q = |u: f64, h: f64, o: f64| self.at(cam, u, h, o);
        let nu = (2.0 * self.half / 0.32).round() as usize;
        let u_at = |i: usize| a + (b - a) * i as f64 / nu as f64;
        const NV: usize = 9;
        // the inside: every patch of the net, the sides, the floor
        for i in 0..nu {
            for j in 0..2 * NV {
                let (v0, v1) = (j as f64 / (2 * NV) as f64, (j + 1) as f64 / (2 * NV) as f64);
                l.poly(
                    &[
                        self.net(cam, u_at(i), v0),
                        self.net(cam, u_at(i + 1), v0),
                        self.net(cam, u_at(i + 1), v1),
                        self.net(cam, u_at(i), v1),
                    ],
                    INSIDE,
                );
            }
        }
        for u in [a, b] {
            l.poly(
                &[
                    q(u, 0.0, 0.0),
                    q(u, HIGH, 0.0),
                    q(u, HIGH, DEEP * ROOF),
                    q(u, 0.0, DEEP),
                ],
                INSIDE,
            );
        }
        l.poly(
            &[q(a, 0.0, 0.0), q(b, 0.0, 0.0), q(b, 0.0, DEEP), q(a, 0.0, DEEP)],
            INSIDE,
        );
        l.poly(
            &[q(a, 0.0, 0.0), q(a, HIGH, 0.0), q(b, HIGH, 0.0), q(b, 0.0, 0.0)],
            INSIDE,
        );
        let mut l = l.ink(2);
        for i in 0..=nu {
            let p: Vec<P2> = (0..=18).map(|j| self.net(cam, u_at(i), f64::from(j) / 18.0)).collect();
            l.line(&p, 1.0, NET);
        }
        for j in 0..=NV {
            let p: Vec<P2> = (0..=nu).map(|i| self.net(cam, u_at(i), j as f64 / NV as f64)).collect();
            l.line(&p, 1.0, NET);
        }
        for u in [a, b] {
            for j in 1..6 {
                let s = f64::from(j) / 6.0;
                l.line(
                    &[q(u, HIGH * s, 0.0), q(u, HIGH * s, DEEP * (1.0 - (1.0 - ROOF) * s))],
                    1.0,
                    SIDE_NET,
                );
            }
        }
        if let Some((u, h, r)) = self.hole {
            // torn: the night and the stands behind it show, and the torn ends stand out
            let c = q(u, h, DEEP * (1.0 - (1.0 - ROOF) * h / HIGH));
            l.poly(&star(c, r + 4.0, 0.72 * r + 3.0, 9, 0.3), WHITE);
            l.hole(&star(c, r, 0.68 * r, 9, 0.3));
        }
        l
    }

    /// The posts and the bar, before the ball.
    pub fn front(&self, cam: &Cam) -> Lay {
        let (a, b) = (-self.half, self.half);
        let q = |u: f64, h: f64| self.at(cam, u, h, 0.0);
        let p = [q(a, 0.0), q(a, HIGH), q(b, HIGH), q(b, 0.0)];
        let mut l = self.layer(cam);
        l.line(&p, 4.4, POST);
        let mut l = l.ink(2);
        l.line(&[(p[0].0 + 1.4, p[0].1), (p[1].0 + 1.4, p[1].1 + 1.4)], 1.4, POST_SHADE);
        l.line(
            &[(p[1].0 + 1.4, p[1].1 + 1.4), (p[2].0 - 1.0, p[2].1 + 1.4)],
            1.4,
            POST_SHADE,
        );
        l.line(&[(p[2].0 + 1.4, p[2].1 + 1.0), (p[3].0 + 1.4, p[3].1)], 1.4, POST_SHADE);
        l
    }

    /// The foot of its posts on the floor (for dust), and its shadow's corners.
    pub fn feet(&self) -> [W2; 2] {
        [floor(self.end, -self.half, 0.0), floor(self.end, self.half, 0.0)]
    }
}

/// The floor point `u` along far rope `end` from its middle, `o` outside it.
pub(super) fn floor(end: usize, u: f64, o: f64) -> W2 {
    let (n, w) = (OUT[end], ALONG[end]);
    [n[0] * (A + o) + w[0] * u, n[1] * (A + o) + w[1] * u]
}

/// How far floor point `q` is along rope `end`.
pub(super) fn along(end: usize, q: W2) -> f64 {
    q[0] * ALONG[end][0] + q[1] * ALONG[end][1]
}

/// How far outside the line of rope `end` the floor point `q` is.
pub(super) fn beyond(end: usize, q: W2) -> f64 {
    q[0] * OUT[end][0] + q[1] * OUT[end][1] - A
}

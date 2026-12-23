//! What everybody wears. The enemy: a pair of party horns on a red band, ears, a cowbell, later a daisy and what a tongue leaves
//! ([`Costume`]). The Baritone: gold epaulettes and a rose in its bell ([`Dress`]).
//!
//! A ball has no face: the horns, the ears and the bell are the enemy's, so whatever it feels is said with them.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;

use super::draw::{BAND, EAR, GOLD, HORN, INK, P2, TIP, WHITE, WINE, edge, fill, line, oval};

/// What the enemy wears, and what it does with it. Angles in radians, lengths in pixels at the camera's usual distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Costume {
    /// How long its horns are (18 to 32; 0: none).
    pub(super) horns: f64,
    /// How far both horns have slid round the rim (plus: to the right of the picture), and how far they dip in front of the glass
    /// (0 up, 1 levelled at whoever looks).
    pub(super) slide: f64,
    pub(super) dip: f64,
    /// How bent they are (0 straight).
    pub(super) bent: f64,
    /// Its ears: 0 flat back, 0.5 at rest, 1 bolt upright; and how far each flaps.
    pub(super) ears: f64,
    pub(super) flap: f64,
    pub(super) bell: bool,
    /// How far its bell swings to the right (pixels).
    pub(super) swing: f64,
    pub(super) daisy: bool,
    /// The wet stripe of the bull's tongue across it.
    pub(super) lick: bool,
    /// How far the whole costume has turned round the ball (upside down at PI).
    pub(super) slip: f64,
    /// How see-through (1: not).
    pub(super) a: f64,
}

impl Default for Costume {
    fn default() -> Self {
        Costume {
            horns: 18.0,
            slide: 0.0,
            dip: 0.0,
            bent: 0.0,
            ears: 0.5,
            flap: 0.0,
            bell: false,
            swing: 0.0,
            daisy: false,
            lick: false,
            slip: 0.0,
            a: 1.0,
        }
    }
}

impl Costume {
    /// Draws it on a ball whose middle is at `c` and whose glass and ring are `r` pixels, squashed by `k` across and down.
    /// `front`: what goes over the ball, else what goes behind it.
    pub(super) fn draw(&self, arr: &mut Img<f32>, c: P2, r: f64, k: P2, front: bool) {
        if !front {
            return;
        }
        let up = -PI / 2.0 + self.slip;
        for s in [-1.0, 1.0] {
            let at = up + s * 0.95 + self.slide;
            ear(arr, on(c, r * 0.96, k, at), s, self.ears, self.a);
        }
        if self.horns > 0.0 {
            band(arr, c, r, k, up + self.slide * 0.5, self.a);
            for s in [-1.0, 1.0] {
                horn(arr, on(c, r * 0.95, k, up + s * 0.58 + self.slide), s, self.horns, self.a);
            }
        }
        if self.daisy {
            daisy(arr, on(c, r * 1.05, k, up + 0.55), 8.0, self.a);
        }
        if self.bell {
            bell(arr, on(c, r + 11.0, k, up + PI), self.swing, self.a);
        }
    }
}

/// How the Baritone is dressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dress {
    pub(super) epaulettes: bool,
    pub(super) rose: bool,
}

impl Default for Dress {
    fn default() -> Self {
        Dress {
            epaulettes: true,
            rose: true,
        }
    }
}

impl Dress {
    pub(super) fn draw(&self, arr: &mut Img<f32>, c: P2, r: f64, k: P2, front: bool) {
        if !front {
            return;
        }
        if self.epaulettes {
            for s in [-1.0, 1.0] {
                epaulette(arr, (c.0 + s * r * 0.86 * k.0, c.1 - r * 0.54 * k.1), s);
            }
        }
        if self.rose {
            small_rose(arr, (c.0 + r * 0.42, c.1 - r * 1.1 * k.1), 1.0, true);
        }
    }
}

/// The place on the rim of a squashed ball at the angle `a`.
fn on(c: P2, r: f64, k: P2, a: f64) -> P2 {
    (c.0 + r * k.0 * dmath::cos(a), c.1 + r * k.1 * dmath::sin(a))
}

/// A horn `l` pixels long from its root at `p`, curving out to the side `s` and up.
pub(super) fn horn(arr: &mut Img<f32>, p: P2, s: f64, l: f64, a: f64) {
    const N: usize = 12;
    let thick = (l * 0.24).max(4.0);
    let mid: Vec<P2> = (0..N)
        .map(|i| {
            let t = i as f64 / (N - 1) as f64;
            (
                p.0 + s * l * 0.62 * dmath::sin(t * 1.9),
                p.1 - l * 0.80 * dmath::exp(1.6 * dmath::ln(t.max(1e-9))),
            )
        })
        .collect();
    let side = |i: usize, w: f64| -> P2 {
        let (a, b) = (mid[i.saturating_sub(1)], mid[(i + 1).min(N - 1)]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dmath::hypot(dx, dy).max(1e-9);
        (mid[i].0 - dy / n * w, mid[i].1 + dx / n * w)
    };
    let w = |i: usize| thick * (1.0 - 0.85 * i as f64 / (N - 1) as f64);
    let rim: Vec<P2> = (0..N)
        .map(|i| side(i, w(i)))
        .chain((0..N).rev().map(|i| side(i, -w(i))))
        .collect();
    fill(arr, &rim, HORN[2], a);
    for i in 1..8 {
        line(arr, side(i, w(i) * 0.4 * s), side(i + 1, w(i + 1) * 0.4 * s), 1.4, HORN[3], a);
        line(arr, side(i, -w(i) * 0.6 * s), side(i + 1, -w(i + 1) * 0.6 * s), 1.2, HORN[1], a);
    }
    for i in 9..N - 1 {
        line(arr, mid[i], mid[i + 1], 2.4, TIP, a);
    }
    edge(arr, &rim, 1.2, INK, a);
}

/// An ear on the side `s`, `up` from flat back (0) to bolt upright (1).
pub(super) fn ear(arr: &mut Img<f32>, p: P2, s: f64, up: f64, a: f64) {
    let th = (0.5 - up) * 1.3;
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let at = |x: f64, y: f64| (p.0 + s * (x * co - y * si), p.1 + x * si + y * co);
    let out = [at(0.0, -3.0), at(8.0, -7.0), at(15.0, -3.0), at(13.0, 4.0), at(5.0, 6.0), at(0.0, 4.0)];
    fill(arr, &out, EAR[0], a);
    fill(arr, &[at(4.0, -1.0), at(10.0, -3.0), at(11.0, 1.0), at(5.0, 3.0)], EAR[1], a);
    edge(arr, &out, 1.2, INK, a);
}

/// The red band the horns sit on, over the ball's top.
fn band(arr: &mut Img<f32>, c: P2, r: f64, k: P2, up: f64, a: f64) {
    const N: usize = 16;
    let p = |i: usize| on(c, r * 0.97, k, up + (i as f64 / N as f64 - 0.5) * 1.9);
    for (w, col) in [(6.0, INK), (3.6, BAND)] {
        for i in 0..N {
            line(arr, p(i), p(i + 1), w, col, a);
        }
    }
}

/// A cowbell hanging at `p` from its strap, `swing` pixels to the right.
pub(super) fn bell(arr: &mut Img<f32>, p: P2, swing: f64, a: f64) {
    line(arr, (p.0 - 11.0, p.1 - 8.0), (p.0 + 11.0, p.1 - 8.0), 6.0, INK, a);
    line(arr, (p.0 - 11.0, p.1 - 8.0), (p.0 + 11.0, p.1 - 8.0), 4.0, BAND, a);
    let at = |x: f64, y: f64| (p.0 + swing * (y + 8.0) / 15.0 + x, p.1 + y);
    let out = [at(-5.0, -6.0), at(5.0, -6.0), at(9.0, 7.0), at(-9.0, 7.0)];
    fill(arr, &out, GOLD[2], a);
    line(arr, at(-4.0, -4.0), at(-6.0, 4.0), 2.0, GOLD[4], a);
    edge(arr, &out, 1.2, INK, a);
    oval(arr, at(0.0, 9.0), 3.2, 3.2, INK, a);
    oval(arr, at(0.0, 8.6), 2.0, 2.0, GOLD[0], a);
}

/// A daisy of `r` pixels.
pub(super) fn daisy(arr: &mut Img<f32>, p: P2, r: f64, a: f64) {
    for (w, d, col) in [(6.0, 0.0, INK), (3.4, 1.0, WHITE)] {
        for k in 0..7 {
            let th = f64::from(k) * TAU / 7.0 - 0.3;
            let (co, si) = (dmath::cos(th), dmath::sin(th));
            line(
                arr,
                (p.0 + 2.0 * co, p.1 + 2.0 * si),
                (p.0 + (r - d) * co, p.1 + (r - d) * si),
                w,
                col,
                a,
            );
        }
    }
    oval(arr, p, 3.6, 3.6, [150.0, 90.0, 20.0], a);
    oval(arr, p, 2.8, 2.8, [250.0, 190.0, 40.0], a);
}

/// A gold epaulette on the shoulder on the side `s`, its fringe hanging.
fn epaulette(arr: &mut Img<f32>, p: P2, s: f64) {
    for q in -3..=3 {
        let x = f64::from(q) * 2.0;
        let col = if q % 2 == 0 { GOLD[3] } else { GOLD[0] };
        line(arr, (p.0 + x, p.1 + 3.0), (p.0 + x + s, p.1 + 9.0), 1.4, col, 1.0);
    }
    oval(arr, p, 9.0, 6.0, INK, 1.0);
    oval(arr, p, 8.0, 5.0, GOLD[2], 1.0);
    line(arr, (p.0 - 5.0, p.1 - 2.0), (p.0 + 3.0, p.1 - 2.0), 2.0, GOLD[4], 1.0);
}

/// A small rose, `k` times its size, with its stem when it stands in something.
pub(super) fn small_rose(arr: &mut Img<f32>, p: P2, k: f64, stem: bool) {
    let leaf: V3 = [50.0, 130.0, 60.0];
    if stem {
        line(arr, p, (p.0 + 2.0 * k, p.1 + 10.0 * k), 3.6, INK, 1.0);
        line(arr, p, (p.0 + 2.0 * k, p.1 + 10.0 * k), 2.0, leaf, 1.0);
    }
    oval(arr, p, 7.0 * k, 6.6 * k, INK, 1.0);
    oval(arr, p, 6.0 * k, 5.6 * k, WINE[2], 1.0);
    for (r, w, from) in [(4.0, 1.8, 2.6), (2.0, 1.4, 5.4)] {
        for i in 0..8 {
            let at = |i: i32| {
                let th = from + f64::from(i) * 0.5;
                (p.0 + r * k * dmath::cos(th), p.1 + r * k * dmath::sin(th))
            };
            line(arr, at(i), at(i + 1), w, WINE[4], 1.0);
        }
    }
    oval(arr, (p.0, p.1 - 1.0), 1.0, 1.0, [255.0, 180.0, 200.0], 1.0);
}

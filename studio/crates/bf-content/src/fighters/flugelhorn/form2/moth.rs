//! The moth itself: four sage wings behind its ball, its collar, head and feelers before it, and the hug, for which the wings
//! come round to the front. Drawn at a ball of 22 pixels and scaled from there.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;

use super::kit::{
    COMB, FUR, INK, P2, Pix, SAGE, SPOT, Sheet, Tone, WHITE, WINE, WOOL, lerp, mix, ring, spline, turned,
};

/// The outlines of the fore wing and of the hind wing with its tail, from the middle of the ball outward.
const FORE: [P2; 10] = [
    (8.0, -14.0),
    (26.0, -32.0),
    (48.0, -46.0),
    (70.0, -48.0),
    (72.0, -40.0),
    (62.0, -24.0),
    (56.0, -8.0),
    (44.0, 2.0),
    (24.0, 4.0),
    (10.0, 2.0),
];
const HIND: [P2; 14] = [
    (10.0, -4.0),
    (34.0, -2.0),
    (48.0, 6.0),
    (47.0, 20.0),
    (38.0, 30.0),
    (35.0, 42.0),
    (40.0, 56.0),
    (50.0, 66.0),
    (47.0, 71.0),
    (36.0, 66.0),
    (26.0, 52.0),
    (22.0, 36.0),
    (14.0, 24.0),
    (6.0, 8.0),
];
/// The eyespots: on the fore wing and on the hind wing, and how big.
const SPOTS: [(P2, f64); 2] = [((44.0, -27.0), 7.0), ((35.0, 12.0), 5.0)];
/// How big all of it is beside the ball.
const SIZE: f64 = 0.84;
/// How far out its collar sits (just outside the ball's health ring), and the middle of its head (pixels, at a ball of 22).
const COLLAR: f64 = 31.5;
const HEAD: f64 = 41.0;

/// What a wing is painted with: the wing, its front edge and spots' rims, the spots.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paint {
    pub(super) wing: Tone,
    pub(super) edge: V3,
    pub(super) spot: V3,
    pub(super) pupil: V3,
}

pub(super) const LUNA: Paint = Paint {
    wing: SAGE,
    edge: WINE,
    spot: SPOT,
    pupil: INK,
};

/// How a pair of wings is held.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wings {
    /// Where they are fixed, how big (1: beside a ball of 22 pixels), how far the whole moth leans (radians, clockwise).
    pub(super) c: P2,
    pub(super) k: f64,
    pub(super) rot: f64,
    /// How far open the left and the right one are (1 flat, 0 edge on).
    pub(super) open: [f64; 2],
    /// How far they are swung forward, past the head (radians).
    pub(super) fwd: f64,
    /// Which way the tails stream, in pixels.
    pub(super) lag: P2,
}

impl Wings {
    /// A point of the wing on the side `side` (-1 left, 1 right) on the picture.
    fn at(&self, p: P2, side: usize) -> P2 {
        let (s, f) = if side == 0 {
            (-1.0, self.open[0])
        } else {
            (1.0, self.open[1])
        };
        let f = f.clamp(0.06, 1.15);
        // it shuts upward: the further out, the higher
        let q = (p.0 * f, p.1 - (1.0 - f) * p.0 * 0.55);
        // (forward: round its root)
        let q = if self.fwd == 0.0 {
            q
        } else {
            let g = turned((q.0 - 10.0, q.1 + 4.0), -self.fwd);
            (g.0 + 10.0, g.1 - 4.0)
        };
        let q = turned((s * q.0, q.1), self.rot);
        let tail = ((p.1 - 26.0) / 45.0).clamp(0.0, 1.0);
        (
            self.c.0 + self.k * q.0 + tail * self.lag.0,
            self.c.1 + self.k * q.1 + tail * self.lag.1,
        )
    }

    /// The outlines of the hind and the fore wing on the side `side`, on the picture.
    pub(super) fn outlines(&self, side: usize) -> [Vec<P2>; 2] {
        let to = |pts: &[P2]| -> Vec<P2> { spline(pts, true, 4).iter().map(|&p| self.at(p, side)).collect() };
        [to(&HIND), to(&FORE)]
    }

    /// One wing on a sheet. `torn`: how many bites are out of its edge.
    pub(super) fn draw(&self, sh: &mut Sheet, side: usize, paint: &Paint, torn: usize) {
        let to = |pts: &[P2]| -> Vec<P2> { pts.iter().map(|&p| self.at(p, side)).collect() };
        let [b, l, d] = paint.wing;
        let f = self.open[side].clamp(0.06, 1.15);
        let edge = if self.k > 0.7 { 2 } else { 1 };
        sh.solid(&to(&spline(&HIND, true, 4)), [mix(b, d, 0.35), b, d], edge);
        if self.k > 0.5 {
            sh.path(
                &to(&spline(
                    &[(20.0, 8.0), (32.0, 24.0), (31.0, 42.0), (38.0, 58.0)],
                    false,
                    4,
                )),
                1.0,
                l,
            );
        }
        sh.solid(&to(&spline(&FORE, true, 4)), paint.wing, edge);
        if self.k > 0.5 {
            for q in [(54.0, -20.0), (46.0, -8.0), (30.0, -2.0)] {
                let v = to(&[(14.0, -10.0), q]);
                sh.line(v[0], v[1], 1.0, mix(b, d, 0.45));
            }
        }
        sh.path(&to(&spline(&FORE[..4], false, 4)), (2.2 * self.k).max(1.4), paint.edge);
        sh.path(
            &to(&spline(
                &[(68.0, -38.0), (59.0, -22.0), (53.0, -8.0), (42.0, -1.0)],
                false,
                4,
            )),
            1.2,
            paint.edge,
        );
        for (at, r) in SPOTS {
            let q = self.at(at, side);
            let (rx, ry) = ((r * self.k * f.max(0.35)).max(1.6), (r * self.k).max(1.6));
            let th = self.rot;
            sh.poly(&ring(q, rx + 1.2, ry + 1.2, th), paint.edge);
            sh.poly(&ring(q, rx, ry, th), paint.spot);
            if r * self.k > 2.6 {
                sh.poly(&ring((q.0 + 0.6, q.1 + 0.6), 0.55 * rx, 0.55 * ry, th), paint.pupil);
                sh.rect(q.0 - 0.4 * rx, q.1 - 0.4 * ry, 1, 1, WHITE);
            }
        }
        // the fight takes bites out of it
        for (j, at) in [(60.0, -20.0), (44.0, 28.0), (71.0, -44.0), (47.0, 9.0)]
            .into_iter()
            .enumerate()
        {
            if j % 2 == side && j / 2 < torn {
                let q = self.at(at, side);
                sh.cut(q, 5.0 * self.k * f.max(0.4), 5.0 * self.k);
            }
        }
    }
}

/// How it feels: what its feelers and its eyes do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mood {
    /// Its feelers: 1 up and quivering, 0 as usual, -1 flat back, -2 drooping.
    pub(super) feel: f64,
    /// Where it looks (pixels), and what shines in its eyes.
    pub(super) look: P2,
    pub(super) shine: Option<V3>,
    /// Its eyes are pressed shut (0..1); crossed.
    pub(super) shut: f64,
    pub(super) daze: bool,
    /// Its fur stands on end (0..1).
    pub(super) frizz: f64,
}

impl Default for Mood {
    fn default() -> Mood {
        Mood {
            feel: 0.0,
            look: (0.0, 0.0),
            shine: None,
            shut: 0.0,
            daze: false,
            frizz: 0.0,
        }
    }
}

/// Its collar, head and feelers on a sheet: `c` the ball's middle, `k` the scale, `head` how far round the ball its head has
/// gone (0 on top; radians, clockwise), `press` how flat it is pressed against something, `t` the clock.
pub(super) fn head(sh: &mut Sheet, c: P2, k: f64, head: f64, press: f64, m: &Mood, t: f64) {
    let at = |p: P2| {
        let q = turned(p, head);
        (c.0 + k * q.0, c.1 + k * q.1)
    };
    // the collar: a row of tufts
    for (dy, r, col) in [(1.0, 5.2, FUR[2]), (0.0, 4.2, FUR[0])] {
        for i in 0..13 {
            let a = (-156.0 + 11.0 * f64::from(i)).to_radians();
            let out = COLLAR + m.frizz * (2.0 + 3.0 * f64::from(i % 2));
            let q = at((out * dmath::cos(a), out * dmath::sin(a) - 1.0));
            sh.oval((q.0, q.1 + dy), (r - 0.8 * m.frizz) * k, r * k, col);
        }
    }
    if m.frizz > 0.0 {
        for i in 0..14 {
            let a = (-161.0 + 11.0 * f64::from(i)).to_radians();
            let (r0, r1) = (COLLAR + 2.0, COLLAR + 3.0 + 8.0 * m.frizz);
            let (p, q) = (
                at((r0 * dmath::cos(a), r0 * dmath::sin(a))),
                at((r1 * dmath::cos(a + 0.1), r1 * dmath::sin(a + 0.1))),
            );
            sh.line(p, q, 1.6, FUR[i as usize % 2]);
        }
    }
    let hy = -HEAD + 6.0 * press;
    let hc = at((0.0, hy));
    // (its face stays nearly upright)
    let tilt = (0.42 * head).clamp(-0.75, 0.75);
    let on = |p: P2| {
        let q = turned(p, tilt);
        (hc.0 + k * q.0, hc.1 + k * q.1)
    };
    let lean = |p: P2| {
        let q = turned(p, lerp(tilt, head, 0.6));
        (hc.0 + k * q.0, hc.1 + k * q.1)
    };
    // the feelers: two combs
    let quiver = if m.feel > 0.5 {
        1.2 * dmath::sin(TAU * 7.0 * t)
    } else {
        0.0
    };
    let (bx, by, tx, ty) = if m.feel >= 0.0 {
        let u = m.feel.min(1.0);
        (13.0, -15.0 - 3.0 * u, lerp(25.0, 20.0, u), lerp(-17.0, -27.0, u))
    } else if m.feel >= -1.0 {
        let u = -m.feel;
        (
            lerp(13.0, 14.0, u),
            lerp(-15.0, -7.0, u),
            lerp(25.0, 27.0, u),
            lerp(-17.0, 3.0, u),
        )
    } else {
        let u = (-m.feel - 1.0).min(1.0);
        (14.0, lerp(-7.0, -13.0, u), lerp(27.0, 23.0, u), lerp(3.0, 8.0, u))
    };
    for s in [-1.0, 1.0] {
        let pts = spline(&[(s * 5.0, -6.0), (s * bx, by), (s * tx + quiver, ty)], false, 5);
        for (i, &(a, b)) in pts.iter().enumerate().skip(2) {
            let l = 6.0 - 0.35 * i as f64;
            sh.line(lean((a, b)), lean((a + s * 1.5, b + l)), 1.0, COMB[1]);
            sh.line(lean((a, b)), lean((a - s * 2.0, b - l + 1.0)), 1.0, COMB[1]);
        }
        let p: Vec<P2> = pts.iter().map(|&q| lean(q)).collect();
        sh.path(&p, 1.8, COMB[0]);
    }
    sh.solid(
        &ring(
            hc,
            12.0 * k * (1.0 + 0.22 * press),
            9.0 * k * (1.0 - 0.28 * press),
            tilt + if press > 0.1 { head - tilt } else { 0.0 },
        ),
        FUR,
        2,
    );
    if m.frizz > 0.3 {
        for i in 0..5 {
            let x = -8.0 + 4.0 * f64::from(i);
            sh.line(on((x, -8.0)), on((1.25 * x, -14.0)), 1.6, FUR[0]);
        }
    }
    // two big black eyes
    for s in [-1.0, 1.0] {
        let e = on((s * 6.0 + m.look.0, 1.0 + m.look.1));
        if m.shut > 0.5 {
            // pressed shut: ^ ^
            sh.line((e.0 - 3.5 * k, e.1 + 1.0), (e.0, e.1 - 2.0 * k), 1.8, INK);
            sh.line((e.0, e.1 - 2.0 * k), (e.0 + 3.5 * k, e.1 + 1.0), 1.8, INK);
            continue;
        }
        sh.oval(e, 4.2 * k, 5.2 * k, INK);
        if m.daze {
            // stars going round
            let a = TAU * 1.6 * t + if s > 0.0 { PI } else { 0.0 };
            sh.rect(
                e.0 + 1.8 * dmath::cos(a) - 0.5,
                e.1 + 2.2 * dmath::sin(a) - 0.5,
                2,
                2,
                WHITE,
            );
            continue;
        }
        sh.rect(e.0 - 2.5 * k, e.1 - 3.2 * k, 2, 2, WHITE);
        if let Some(c) = m.shine {
            // a little lamp in each eye: a shade, and its light under it
            sh.rect(e.0 - 0.5, e.1 - 0.6, 2, 1, mix(c, WHITE, 0.3));
            sh.rect(e.0 - 1.5, e.1 + 0.5, 4, 2, c);
        }
    }
}

/// How it wears its scarf after `n` LOOSE THREADs: red wool round its neck, the end flying.
pub(super) fn scarf(sh: &mut Sheet, c: P2, k: f64, head: f64, n: usize, lag: P2, t: f64) {
    if n == 0 {
        return;
    }
    let at = |p: P2| {
        let q = turned(p, head);
        (c.0 + k * q.0, c.1 + k * q.1)
    };
    let band: Vec<P2> = (0..9)
        .map(|i| {
            let a = (-150.0 + 15.0 * f64::from(i)).to_radians();
            at((33.0 * dmath::cos(a), 33.0 * dmath::sin(a) + 1.0))
        })
        .collect();
    sh.path(&band, 6.0 * k, WOOL[2]);
    let up: Vec<P2> = band.iter().map(|q| (q.0, q.1 - 1.0)).collect();
    sh.path(&up, 4.0 * k, WOOL[0]);
    // the end: longer each time
    let from = at((-28.0, -17.0));
    let m = 4 + 3 * n.min(4);
    let mut p = from;
    let mut end = vec![p];
    for i in 0..m {
        let u = f64::from(i as i32) / m as f64;
        let w = 2.6 * dmath::sin(TAU * (1.1 * t - 0.9 * u));
        p = (p.0 - 2.6 * k + 0.12 * lag.0, p.1 + 2.4 * k + 0.12 * lag.1 + w * u);
        end.push(p);
    }
    sh.path(&end, 6.0 * k, WOOL[2]);
    let up: Vec<P2> = end.iter().map(|q| (q.0, q.1 - 1.0)).collect();
    sh.path(&up, 4.0 * k, WOOL[0]);
    for (i, q) in end.iter().enumerate().skip(1).step_by(3) {
        if i + 1 < end.len() {
            sh.rect(q.0 - 1.0, q.1 - 1.0, 2, 3, super::kit::CREAM);
        }
    }
    for d in [-2.0, 0.0, 2.0] {
        sh.line(p, (p.0 - 3.0 * k, p.1 + 3.0 * k + d), 1.0, WOOL[1]);
    }
}

/// The hug: two wings shut round the lamp at `c` from both sides, the moth at the angle `from` seen from it (radians on the
/// picture); `u` how far shut, `glow` the light that comes out through the eyespots.
#[allow(clippy::too_many_arguments)]
pub(super) fn hug(arr: &mut Pix, c: P2, r: f64, from: f64, u: f64, glow: V3, squeeze: f64, pale: bool) {
    let k = r / 22.0;
    let mut sh = Sheet::new(c, 3.4 * r);
    let gap = 26.0 * (1.0 - u);
    for s in [-1.0, 1.0] {
        // a wing seen from its back: a leaf from the moth's side over the front of the lamp
        let pts: Vec<P2> = [
            (-30.0, 6.0),
            (-22.0, 24.0),
            (-2.0, 31.0),
            (20.0, 29.0),
            (35.0, 19.0),
            (38.0, 8.0),
            (30.0, -1.5),
            (8.0, -2.5),
            (-14.0, -2.0),
        ]
        .iter()
        .map(|&(x, y)| {
            let q = (x * (1.0 + 0.05 * squeeze), s * ((y + gap) * (1.0 - 0.07 * squeeze)));
            let q = turned(q, from + PI);
            (c.0 + k * q.0, c.1 + k * q.1)
        })
        .collect();
        sh.solid(&spline(&pts, true, 4), SAGE, 2);
        let on = |x: f64, y: f64| {
            let q = turned((x, s * ((y + gap) * (1.0 - 0.07 * squeeze))), from + PI);
            (c.0 + k * q.0, c.1 + k * q.1)
        };
        // its wine-red edge, on the seam
        let seam: Vec<P2> = [(-26.0, 1.0), (-6.0, 0.0), (14.0, 0.0), (32.0, 3.0)]
            .iter()
            .map(|q| on(q.0, q.1))
            .collect();
        sh.path(&spline(&seam, false, 4), 2.2 * k, WINE);
        for q in [(4.0, 26.0), (20.0, 24.0), (30.0, 14.0)] {
            sh.line(on(-24.0, 8.0), on(q.0, q.1), 1.0, SAGE[2]);
        }
        let e = on(9.0, 14.0);
        sh.oval(e, 8.5 * k, 8.5 * k, WINE);
        sh.oval(e, 7.0 * k, 7.0 * k, glow);
        sh.oval(e, 4.0 * k, 4.0 * k, mix(glow, WHITE, 0.75));
    }
    sh.stamp(arr, pale);
}

/// How big the moth is drawn beside a ball of `r` pixels.
pub(super) fn scale(r: f64) -> f64 {
    SIZE * r / 22.0
}

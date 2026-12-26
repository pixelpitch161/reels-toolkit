//! The fat ghost of REST IN PEACE: how it floats in half asleep, how it lies there in its nightcap under a quilt full of
//! stars, and how it sits up with its pillow.

use super::super::prelude::*;
use super::pipes::NIGHT;

type P2 = (f64, f64);

pub const PALE: V3 = [168.0, 232.0, 184.0];
pub const PALE_LIT: V3 = [218.0, 253.0, 222.0];
pub const PALE_DARK: V3 = [106.0, 186.0, 142.0];
const CAP: V3 = [222.0, 54.0, 62.0];
pub const LINEN: V3 = [250.0, 246.0, 250.0];
const LINEN_DARK: V3 = [188.0, 190.0, 222.0];
const QUILT: V3 = [56.0, 92.0, 206.0];
const QUILT_LIT: V3 = [92.0, 138.0, 246.0];
const QUILT_DARK: V3 = [36.0, 56.0, 150.0];
const DEEP: V3 = [38.0, 104.0, 82.0];
const SKY: V3 = [198.0, 234.0, 255.0];
const ANGRY: V3 = [255.0, 66.0, 48.0];

/// Its striped nightcap: `w` is half the width of its brim, whose middle is at `a`; it bends over `b` to its tip at `c`.
fn cap(tool: &mut Tool, a: P2, b: P2, c: P2, w: f64) {
    const N: u32 = 6;
    let at = |u: f64| {
        let (p, q) = (along(a, b, u), along(b, c, u));
        along(p, q, u)
    };
    let edge = |u: f64, k: f64| {
        let (p, q) = (at((u - 0.02).max(0.0)), at((u + 0.02).min(1.0)));
        let l = dist(p, q).max(1e-6);
        let k = k * w * dmath::pow(1.0 - u, 0.75) / l;
        let m = at(u);
        (m.0 - k * (q.1 - p.1), m.1 + k * (q.0 - p.0))
    };
    for i in 0..N {
        let (u, v) = (f64::from(i) / f64::from(N), f64::from(i + 1) / f64::from(N));
        let col = if i % 2 == 0 { CAP } else { LINEN };
        tool.slab(&[edge(u, 1.0), edge(v, 1.0), edge(v, -1.0), edge(u, -1.0)], col);
    }
    tool.rod(edge(0.0, 1.1), edge(0.0, -1.1), 0.27 * w, LINEN)
        .dot(c, 0.42 * w, LINEN);
}

/// A pillow `k` big with its middle at `at`, turned by `a`.
fn pillow(tool: &mut Tool, at: P2, k: f64, a: f64) {
    let (co, si) = (dmath::cos(a), dmath::sin(a));
    let p = |x: f64, y: f64| (at.0 + k * (co * x - si * y), at.1 + k * (si * x + co * y));
    tool.slab(
        &[
            p(-54.0, -30.0),
            p(0.0, -24.0),
            p(54.0, -30.0),
            p(47.0, 0.0),
            p(54.0, 30.0),
            p(0.0, 25.0),
            p(-54.0, 30.0),
            p(-47.0, 0.0),
        ],
        LINEN,
    )
    .flat()
    .slab(
        &[
            p(-54.0, -30.0),
            p(0.0, -24.0),
            p(54.0, -30.0),
            p(48.0, -5.0),
            p(0.0, -12.0),
            p(-46.0, -14.0),
        ],
        LINEN_DARK,
    )
    .flat();
}

/// How it looks out of its eyes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eyes {
    /// So far open that it nods off, 0 (shut) to 1.
    Sleepy(f64),
    /// Red.
    Angry,
}

/// Its two eyes, `wide` apart from the middle at `at`, `r` big.
fn eyes(tool: &mut Tool, at: P2, wide: f64, r: f64, eyes: Eyes) {
    for side in [-1.0, 1.0] {
        let (x, y) = (at.0 + side * wide, at.1);
        match eyes {
            Eyes::Sleepy(open) if open > 0.12 => {
                tool.oval((x, y), 0.86 * r, 1.2 * r * open, NIGHT).flat();
            }
            Eyes::Sleepy(_) => {
                let lid = [(-1.1, 0.3), (-0.6, -0.25), (0.0, -0.42), (0.6, -0.25), (1.1, 0.3)];
                let lid = lid.map(|q| (x + q.0 * r, y + q.1 * r));
                tool.taper(&lid, 0.26 * r, 0.26 * r, NIGHT).flat();
            }
            Eyes::Angry => {
                tool.oval((x, y), r, 1.15 * r, ANGRY)
                    .flat()
                    .dot((x, y), 0.36 * r, NIGHT)
                    .flat()
                    .rod(
                        (x - side * 1.1 * r, y + 0.75 * r),
                        (x + side * 1.1 * r, y + 1.75 * r),
                        0.42 * r,
                        DEEP,
                    )
                    .flat();
            }
        }
    }
}

/// Upright, floating or sitting: its skirt at the page's `(0, 0)`, `wide` and `high` against its usual 170 by 165.
pub struct Upright {
    pub wide: f64,
    pub high: f64,
    pub eyes: Eyes,
    /// How far its mouth is open, 0 to 1.
    pub yawns: f64,
    /// Whether it hugs its pillow.
    pub hugs: bool,
    /// Whether it sits up in bed, its quilt over its lap.
    pub sits: bool,
}

impl Upright {
    pub fn draw(&self, tool: &mut Tool, b: f64) {
        let p = |x: f64, y: f64| (self.wide * x, self.high * y);
        let side = [
            (-78.0, 4.0),
            (-86.0, 50.0),
            (-77.0, 104.0),
            (-49.0, 146.0),
            (0.0, 164.0),
        ];
        let mut out: Vec<P2> = side.iter().map(|q| p(q.0, q.1)).collect();
        out.extend(side.iter().rev().skip(1).map(|q| p(-q.0, q.1)));
        // its skirt flutters (under the quilt it lies still)
        for i in 0..7_u32 {
            let x = 78.0 - 26.0 * f64::from(i) + 13.0;
            let y = if i % 2 == 0 { -10.0 } else { 9.0 };
            let y = if self.sits {
                6.0
            } else {
                y + 4.0 * wave(0.7 * b + 0.2 * f64::from(i))
            };
            out.push(p((x - 13.0).clamp(-78.0, 78.0), y));
        }
        let (lit, dark) = (
            [
                (-80.0, 40.0),
                (-73.0, 102.0),
                (-47.0, 140.0),
                (-10.0, 159.0),
                (-40.0, 118.0),
                (-58.0, 60.0),
            ],
            [
                (85.0, 50.0),
                (77.0, 104.0),
                (49.0, 146.0),
                (0.0, 164.0),
                (44.0, 122.0),
                (58.0, 70.0),
                (50.0, 14.0),
                (78.0, 8.0),
            ],
        );
        tool.slab(&out, PALE).flat();
        tool.slab(&dark.map(|q| p(q.0, q.1)), PALE_DARK).flat();
        tool.slab(&lit.map(|q| p(q.0, q.1)), PALE_LIT).flat();
        let k = self.wide.min(self.high);
        eyes(tool, p(-6.0, 106.0), 27.0 * k, 12.5 * k, self.eyes);
        let mouth = 6.0 + 17.0 * self.yawns;
        if self.eyes == Eyes::Angry {
            tool.slab(
                &[
                    p(-32.0, 66.0),
                    p(-6.0, 82.0),
                    p(20.0, 66.0),
                    p(12.0, 60.0),
                    p(-24.0, 60.0),
                ],
                NIGHT,
            )
            .flat();
        } else {
            tool.oval(p(-6.0, 76.0), k * (0.7 * mouth + 4.0), k * mouth, NIGHT)
                .flat();
        }
        cap(
            tool,
            p(4.0, 151.0),
            p(52.0, 226.0),
            p(98.0 + 5.0 * wave(0.4 * b), 132.0),
            43.0 * k,
        );
        if self.sits {
            quilt(tool, 6.0, 116.0, 56.0, false);
        }
        if self.hugs {
            pillow(tool, p(4.0, 34.0), 0.92 * k, 0.12);
            for side in [-1.0, 1.0] {
                tool.rod(p(74.0 * side, 58.0), p(30.0 * side + 4.0, 32.0), 11.0 * k, PALE);
            }
        }
    }
}

/// Its quilt full of stars over what lies under it: the middle of its lower edge at the page's `(x, 0)`, half of it `r` wide,
/// `h` high; with the hem at its left end, or without. (Below 0 `r` is the same from right to left.)
fn quilt(tool: &mut Tool, x: f64, r: f64, h: f64, hem: bool) {
    let at = |k: f64, a: f64| (x + r * k * dmath::cos(a * dmath::PI), h * k * dmath::sin(a * dmath::PI));
    let arc = |k: f64, from: f64, to: f64| (0..=12).map(move |i| at(k, lerp(from, to, f64::from(i) / 12.0)));
    let band = |k0: f64, k1: f64, from: f64, to: f64| -> Vec<P2> {
        let mut pts: Vec<P2> = arc(k1, from, to).collect();
        pts.reverse();
        arc(k0, from, to).chain(pts).collect()
    };
    // (the light comes from the left)
    let (dark, lit) = if r > 0.0 {
        ((0.0, 0.34), (0.44, 0.72))
    } else {
        ((0.66, 1.0), (0.28, 0.56))
    };
    tool.slab(&arc(1.0, 0.0, 1.0).collect::<Vec<_>>(), QUILT)
        .flat()
        .slab(&band(1.0, 0.72, dark.0, dark.1), QUILT_DARK)
        .flat()
        .slab(&band(1.0, 0.84, lit.0, lit.1), QUILT_LIT)
        .flat();
    let small = (h / 74.0).min(1.0);
    for (k, a, r) in [(0.66, 0.58, 10.0), (0.4, 0.24, 9.0), (0.8, 0.3, 8.0), (0.26, 0.72, 8.0)] {
        star(tool, at(k, a), r * small, GOLD);
    }
    if hem {
        // its hem, and the two hands that hold it
        let hem = [at(1.03, 0.7), at(0.93, 0.84), at(0.98, 1.0)];
        tool.rod(hem[0], hem[1], 9.0, SKY).flat();
        tool.rod(hem[1], hem[2], 9.0, SKY).flat();
        for a in [0.76, 0.93] {
            tool.dot(at(0.94, a), 11.0, PALE);
        }
    }
}

/// How far to the side its face is while it sleeps, and how high.
pub const FACE: P2 = (84.0, 47.0);

/// Asleep on its pillow, its foot line at the page's `(0, 0)` and its head to the left (`side` -1) or to the right (1):
/// `flat` (0 to 1) of it still squashed from its fall, its eyes as they are just now. Its belly goes with the beat `b`.
pub fn asleep(tool: &mut Tool, side: f64, flat: f64, look: Eyes, b: f64) {
    let breath = wave(0.5 * b);
    let (wide, high) = (1.0 + 0.24 * flat, 1.0 - 0.5 * flat);
    let p = |x: f64, y: f64| (-side * wide * x, high * y);
    // the tip of its tail peeps out at the other end
    tool.taper(&[p(104.0, 9.0), p(122.0, 8.0), p(138.0, 24.0)], 11.0, 4.0, PALE);
    pillow(tool, p(-90.0, 15.0), 0.86, -0.05 * side);
    let head = p(-80.0, 44.0);
    tool.oval(head, 47.0 * wide, 39.0 * high, PALE_DARK)
        .flat()
        .oval((head.0 - 4.0, head.1 + 4.0 * high), 43.0 * wide, 34.0 * high, PALE)
        .flat();
    cap(
        tool,
        p(-91.0, 83.0),
        p(-116.0, 124.0),
        p(-154.0, 60.0 + 3.0 * breath),
        30.0,
    );
    quilt(
        tool,
        -36.0 * side * wide,
        -92.0 * side * wide,
        (74.0 + 10.0 * breath) * high,
        true,
    );
    let face = (head.0 - 4.0, head.1 + 3.0 * high);
    eyes(tool, face, 17.0, 9.0, look);
    tool.oval((face.0, face.1 - 19.0 * high), 8.0, (5.0 + 3.0 * breath) * high, NIGHT)
        .flat();
    if matches!(look, Eyes::Sleepy(_)) && flat < 0.2 {
        // the bubble at its nose
        let r = 5.5 + 8.5 * (0.5 - 0.5 * breath);
        let at = (face.0 - side * (12.0 + 0.9 * r), face.1 - 12.0 - 0.3 * r);
        tool.dot(at, r, SKY)
            .dot((at.0 - 0.3 * r, at.1 + 0.3 * r), 0.3 * r, WHITE)
            .flat();
    }
}

/// A star of four points on `tool`'s page.
fn star(tool: &mut Tool, at: P2, r: f64, col: V3) {
    let pts: Vec<P2> = (0..8)
        .map(|i| {
            polar(
                at,
                f64::from(i) * dmath::PI / 4.0,
                if i % 2 == 0 { 1.25 * r } else { 0.5 * r },
            )
        })
        .collect();
    tool.slab(&pts, col).flat();
}

/// The pillow in its long arm: from the shoulder at `from` to the pillow at `to`, which is turned by `a`.
pub fn swings(fx: &mut Fx, from: P3, to: P3, a: f64) {
    let page = Place::facing(moved(to, (0.0, 16.0, 16.0)), 0.0);
    let on = |p: P3| {
        let y = (p.2 - page.at.2 - p.1 + page.at.1) * std::f64::consts::FRAC_1_SQRT_2;
        (p.0 - page.at.0, y)
    };
    let (p, q) = (on(from), on(to));
    let m = along(p, q, 0.5);
    let bend = (m.0, m.1 + 0.18 * dist(p, q));
    let mut tool = Tool::new(page);
    tool.taper(&[p, along(p, bend, 0.6), along(bend, q, 0.4), q], 15.0, 11.0, PALE);
    pillow(&mut tool, q, 1.16, a);
    tool.dot(along(q, p, 0.12), 13.0, PALE);
    fx.tool(tool);
}

/// `n` feathers in `col` out of what bursts at `at`, `u` (0 to 1) of the way down.
pub fn feathers(fx: &mut Fx, at: P3, u: f64, seed: u32, n: u32, col: V3) {
    let mut tool = Tool::new(Place::facing(moved(at, (0.0, 30.0, 30.0)), 0.0));
    for i in 0..n {
        let d = |n: u32| dice(seed, u64::from(8 * i + n));
        let a = (f64::from(i) + d(0)) * dmath::TAU / f64::from(n);
        let out = eo((2.2 * u).min(1.0)) * (54.0 + 70.0 * d(1));
        let sways = 15.0 * wave(1.4 * u + d(2)) * seg(u, 0.2, 0.5);
        let (x, y) = (
            out * dmath::cos(a) + sways,
            0.8 * out * dmath::sin(a) + 34.0 * eo(u) - 118.0 * u * u,
        );
        let (turn, k) = (0.8 * wave(1.4 * u + d(2) + 0.25) + 3.0 * d(3), 1.0 - seg(u, 0.75, 1.0));
        let r = (10.0 + 5.0 * d(4)) * k;
        if r < 2.0 {
            continue;
        }
        let (c, s) = (dmath::cos(turn), dmath::sin(turn));
        let p = |px: f64, py: f64| (x + c * px - s * py, y + s * px + c * py);
        tool.slab(
            &[p(-r, 0.0), p(-0.2 * r, 0.42 * r), p(r, 0.1 * r), p(-0.1 * r, -0.36 * r)],
            col,
        );
    }
    fx.tool(tool);
}

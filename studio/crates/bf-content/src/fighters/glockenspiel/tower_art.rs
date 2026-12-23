//! What RING THE BELL is built of ([`super::tower`] moves it): a steel bar that may stand, hang or tumble ([`Slab`]), the
//! gold bell with a light sliding over it and the cracks that become its broken pieces ([`Bell`]), the wave of its shape that
//! rolls over the floor when it rings ([`Wave`]), and the hole it knocks into the canvas ([`Crater`]).
//!
//! Places are the world's: across the screen, up, toward the camera.

use std::array::from_fn;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;

use super::steel::{
    BRASS, BRASS_DARK, BRASS_LIGHT, DEAD, INK, NODE, P2, PIN, Pen, RINGING, STEEL, STRUCK, THICK, WHITE, bounds, bow,
    inside, lit, mix, ramp, rnd, scale, times,
};

/// `a`, and `s` times `way` on from it.
pub(super) fn go(a: V3, way: V3, s: f64) -> V3 {
    from_fn(|i| a[i] + way[i] * s)
}

/// From `a` to `b`, not held to what lies between them.
pub(super) fn between(a: V3, b: V3, u: f64) -> V3 {
    from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot3(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn size(a: V3) -> f64 {
    dot3(a, a).sqrt()
}

/// `v` turned round `axis` (1 long) by `a` radians.
pub(super) fn turned(v: V3, axis: V3, a: f64) -> V3 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    let x = cross(axis, v);
    let k = dot3(axis, v) * (1.0 - c);
    from_fn(|i| v[i] * c + x[i] * s + axis[i] * k)
}

// ------------------------------------------------------------------ a bar that may stand, hang or tumble

/// A steel bar anywhere in the air, the same steel as [`super::steel::Plate`].
#[derive(Clone, Copy, Debug)]
pub(super) struct Slab {
    /// The middle of its face.
    pub mid: V3,
    /// Half of it along, half of it across (toward its lit edge), and the way its face looks (1 long).
    pub along: V3,
    pub across: V3,
    pub face: V3,
    /// How far it is bent across ([`bow`]).
    pub bend: f64,
    /// 0 to 1: how much it rings, how dead it is, how much it is being struck.
    pub ring: f64,
    pub dead: f64,
    pub flash: f64,
    /// Where a light runs along it, 0 to 1.
    pub glint: Option<f64>,
    /// How much of the light reaches it.
    pub light: f64,
}

impl Slab {
    /// A bar at rest.
    pub fn new(mid: V3, along: V3, across: V3, face: V3) -> Slab {
        Slab {
            mid,
            along,
            across,
            face,
            bend: 0.0,
            ring: 0.0,
            dead: 0.0,
            flash: 0.0,
            glint: None,
            light: 1.0,
        }
    }

    /// The point `s` along it and `v` across it (-1 to 1 both), on its face or (`under`) on its back.
    fn at(&self, s: f64, v: f64, under: bool) -> V3 {
        let v = v + self.bend * bow(s.abs()) / size(self.across).max(1e-6);
        let q = go(go(self.mid, self.along, s), self.across, v);
        if under { go(q, self.face, -THICK) } else { q }
    }

    /// Its corners, for a shadow.
    pub fn corners(&self) -> [V3; 4] {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, v)| self.at(s, v, false))
    }

    /// On the way from `a` to `b` (0 to 1), turning over `spins` more times than it has to, on a throw `high` over the
    /// straight way.
    pub fn tumbling(a: &Slab, b: &Slab, u: f64, spins: f64, high: f64) -> Slab {
        // the one turn that takes the way it ends to the way it began
        let (ax, bx) = (scale_to(a.along, 1.0), scale_to(b.along, 1.0));
        let (ay, by) = (scale_to(a.across, 1.0), scale_to(b.across, 1.0));
        let (an, bn) = (a.face, b.face);
        let trace = dot3(ax, bx) + dot3(ay, by) + dot3(an, bn);
        let twist: V3 = from_fn(|i| 0.5 * (cross(bx, ax)[i] + cross(by, ay)[i] + cross(bn, an)[i]));
        let (sin, cos) = (size(twist), (trace - 1.0) / 2.0);
        let axis = if sin > 1e-3 { scale_to(twist, 1.0) } else { bx };
        let angle = (dmath::atan2(sin, cos) + TAU * spins) * (1.0 - u);
        let mut mid = between(a.mid, b.mid, u);
        mid[1] += 4.0 * high * u * (1.0 - u);
        let len = size(a.along) + (size(b.along) - size(a.along)) * u;
        let deep = size(a.across) + (size(b.across) - size(a.across)) * u;
        Slab {
            mid,
            along: scale_to(turned(bx, axis, angle), len),
            across: scale_to(turned(by, axis, angle), deep),
            face: turned(bn, axis, angle),
            ..*a
        }
    }

    /// Draws it.
    pub fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, pen: &mut Pen<'_>) {
        const N: usize = 10;
        let scr = |w: V3| -> P2 { f.cam.wp(&[w])[0] };
        // the side of it that looks at the camera
        let deep = f.cam.depth(&[self.mid, go(self.mid, self.face, -THICK)]);
        let front = deep[0] <= deep[1];
        let row = |v: f64, under: bool| -> Vec<P2> {
            (0..=N)
                .map(|i| scr(self.at(2.0 * i as f64 / N as f64 - 1.0, v, under)))
                .collect()
        };
        let ring_of = |a: &[P2], b: &[P2]| -> Vec<P2> { a.iter().copied().chain(b.iter().rev().copied()).collect() };
        let near = ring_of(&row(-1.0, !front), &row(1.0, !front));
        let far = ring_of(&row(-1.0, front), &row(1.0, front));
        let tone = |i: usize| -> V3 {
            let c = mix(STEEL[i], RINGING[i], self.ring);
            mix(mix(c, DEAD[i], self.dead), STRUCK[i], self.flash)
        };
        let nrm = if front { self.face } else { self.face.map(|c| -c) };
        let light = lit(p, f, nrm, self.mid).map(|v| v.max(0.96) * self.light);
        let (face, shade, side) = (times(tone(0), light), times(tone(1), light), times(tone(2), light));
        let white = times(WHITE, light);
        pen.path(&far, true, 3.0, INK, 1.0);
        pen.path(&near, true, 3.0, INK, 1.0);
        pen.poly(&far, side, 1.0);
        for i in 0..near.len() {
            let j = (i + 1) % near.len();
            // the edges that look up catch the light
            let up = (i < N) == (self.across[1] < 0.0);
            let col = if up && i != N && i != 2 * N + 1 {
                mix(shade, white, 0.35)
            } else {
                side
            };
            pen.poly(&[near[i], near[j], far[j], far[i]], col, 1.0);
        }
        // its face, one edge to the other: the bright line lies higher the more it leans back
        let streak = 0.34 + 0.3 * nrm[1].abs();
        let bands: [(f64, f64, V3); 7] = [
            (0.0, 0.16, shade),
            (0.16, streak, face),
            (streak, streak + 0.07, mix(face, white, 0.5)),
            (streak + 0.07, streak + 0.2, white),
            (streak + 0.2, 0.84, face),
            (0.84, 0.93, mix(face, shade, 0.7)),
            (0.93, 1.0, mix(face, white, 0.55)),
        ];
        let back: [(f64, f64, V3); 7] = [(0.0, 1.0, shade); 7];
        for (a, b, col) in if front { bands } else { back } {
            pen.poly(
                &ring_of(&row(2.0 * a - 1.0, !front), &row(2.0 * b - 1.0, !front)),
                col,
                1.0,
            );
        }
        if let Some(g) = self.glint {
            for (w, k) in [(0.16, 0.45), (0.07, 0.95)] {
                let c = -1.3 + 2.6 * g;
                let q = [(c - w, -1.0), (c + w, -1.0), (c + w + 0.12, 1.0), (c - w + 0.12, 1.0)]
                    .map(|(s, v): (f64, f64)| scr(self.at(s.clamp(-1.0, 1.0), v, !front)));
                pen.poly(&q, white, k);
            }
        }
        // the two holes over the pins
        for s in [-NODE, NODE] {
            let c = scr(self.at(s, 0.0, !front));
            pen.oval(c, 2.6, 2.2, INK, 1.0);
            pen.oval((c.0 + 0.3, c.1 + 0.7), 1.3, 0.8, times(PIN, light), 1.0);
        }
    }
}

/// `a` made `len` long.
fn scale_to(a: V3, len: f64) -> V3 {
    let n = size(a).max(1e-9);
    a.map(|c| c * len / n)
}

// ------------------------------------------------------------------ the bell

/// Its height without the loop, and half its width at the lip, in ring units.
pub(super) const HIGH: f64 = 1.3;
const HALF: f64 = 0.9;
/// The middle of its loop over its lip.
pub(super) const LOOP: f64 = HIGH + 0.16;
/// How far its round front hangs down below its sides, as a part of the width.
const BELLY: f64 = 0.17;
/// The bronze between its tones, and its inside.
const BRONZE: V3 = [184.0, 132.0, 50.0];
const INSIDE: V3 = [116.0, 74.0, 40.0];
const INSIDE_LIGHT: V3 = [172.0, 118.0, 54.0];
/// Its side line: how far down from the crown, how wide (1 at the lip).
const PROFILE: [(f64, f64); 11] = [
    (0.0, 0.34),
    (0.04, 0.47),
    (0.12, 0.56),
    (0.25, 0.61),
    (0.45, 0.65),
    (0.62, 0.7),
    (0.74, 0.76),
    (0.84, 0.85),
    (0.92, 0.96),
    (0.95, 1.0),
    (1.0, 1.0),
];
/// Its cracks cut it into so many rows and columns of pieces.
const ROWS: usize = 3;
const COLS: usize = 3;
/// How many pieces it breaks into.
pub(super) const PIECES: usize = ROWS * COLS;

/// How wide it is `v` down from its crown.
fn wide(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    let i = PROFILE
        .windows(2)
        .position(|q| v <= q[1].0)
        .unwrap_or(PROFILE.len() - 2);
    let (a, b) = (PROFILE[i], PROFILE[i + 1]);
    a.1 + (b.1 - a.1) * (v - a.0) / (b.0 - a.0)
}

/// A point on its front, `n` across it (-1 to 1) and `v` down, as ring units right of and over the middle of its lip.
fn skin(n: f64, v: f64) -> P2 {
    let w = wide(v) * HALF;
    let round = (1.0 - n * n).max(0.0).sqrt();
    // the crown is a dome, the rest hangs round
    let hang = BELLY * (1.0 - 1.5 * (1.0 - v / 0.12).max(0.0));
    (n * w, HIGH * (1.0 - v) - hang * w * round)
}

/// What `n` and `v` the point `q` of its front has.
fn skin_at(q: P2) -> P2 {
    let (mut n, mut v) = (0.0, 1.0 - q.1 / HIGH);
    for _ in 0..3 {
        let w = wide(v) * HALF;
        n = (q.0 / w).clamp(-1.0, 1.0);
        v = (1.0 - (q.1 + BELLY * w * (1.0_f64 - n * n).max(0.0).sqrt()) / HIGH).clamp(0.0, 1.0);
    }
    (n, v)
}

/// The colour of its front there; `slide` moves the light across it.
fn brass(n: f64, v: f64, slide: f64) -> V3 {
    let m = n + slide;
    let c = if m < -0.86 {
        BRASS_DARK
    } else if m < -0.62 {
        BRONZE
    } else if m < -0.48 {
        BRASS
    } else if m < -0.24 {
        BRASS_LIGHT
    } else if m < -0.15 {
        WHITE
    } else if m < 0.0 {
        mix(BRASS, BRASS_LIGHT, 0.45)
    } else if m < 0.36 {
        BRASS
    } else if m < 0.64 {
        BRONZE
    } else if m < 0.88 {
        BRASS_DARK
    } else {
        BRONZE
    };
    // two rings turned into it, and its thick lip
    if (0.2..0.235).contains(&v) || (0.735..0.775).contains(&v) {
        mix(c, scale(BRASS_DARK, 0.62), 0.75)
    } else if (0.235..0.27).contains(&v) || (0.775..0.81).contains(&v) {
        mix(c, BRASS_LIGHT, 0.5)
    } else if v > 0.965 {
        mix(c, BRASS_DARK, 0.6)
    } else {
        c
    }
}

/// A corner of its pieces: `r` rows down, `c` columns across, as `n` and `v`.
fn knot(r: usize, c: usize) -> P2 {
    let at = (r * (COLS + 1) + c) as u64;
    let n = [-1.0, -0.36, 0.3, 1.0][c.min(COLS)];
    let v = [0.0, 0.36, 0.7, 1.0][r.min(ROWS)];
    let free = |k: usize, of: usize| if k == 0 || k == of { 0.0 } else { 1.0 };
    (
        n + 0.3 * free(c, COLS) * (rnd(71, at) - 0.5),
        v + 0.2 * free(r, ROWS) * (rnd(73, at) - 0.5),
    )
}

/// The jagged line between two corners next to each other, with both ends.
fn seam(a: (usize, usize), b: (usize, usize)) -> Vec<P2> {
    const N: usize = 3;
    let (p, q) = (knot(a.0, a.1), knot(b.0, b.1));
    let edge = (a.0 == b.0 && (a.0 == 0 || a.0 == ROWS)) || (a.1 == b.1 && (a.1 == 0 || a.1 == COLS));
    let seed = (a.0 * 37 + a.1 * 11 + b.0 * 5 + b.1) as u64;
    (0..=N)
        .map(|i| {
            let u = i as f64 / N as f64;
            let zig = if edge || i == 0 || i == N {
                0.0
            } else {
                (if i % 2 == 0 { 1.0 } else { -1.0 }) * (0.5 + 0.5 * rnd(seed, i as u64))
            };
            // across the line, in both directions about as far on the bell
            let (dn, dv) = if a.0 == b.0 { (0.0, 0.055) } else { (0.11, 0.0) };
            (p.0 + (q.0 - p.0) * u + dn * zig, p.1 + (q.1 - p.1) * u + dv * zig)
        })
        .collect()
}

/// The outline of piece `i`, as `n` and `v`.
fn outline_of(i: usize) -> Vec<P2> {
    let (r, c) = (i / COLS, i % COLS);
    let mut out = seam((r, c), (r, c + 1));
    out.extend(seam((r, c + 1), (r + 1, c + 1)));
    out.extend(seam((r + 1, c), (r + 1, c + 1)).into_iter().rev());
    out.extend(seam((r, c), (r + 1, c)).into_iter().rev());
    out
}

/// The middle of piece `i` over the lip's.
pub(super) fn piece_mid(i: usize) -> P2 {
    let q: Vec<P2> = outline_of(i).iter().map(|q| skin(q.0, q.1)).collect();
    let (lo, hi) = bounds(&q);
    ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0)
}

/// The bell on the screen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bell {
    /// The middle of its lip, how many pixels a ring unit is there, and how far it is turned.
    pub lip: P2,
    pub px: f64,
    pub turn: f64,
    /// Its squash, about its lip.
    pub sx: f64,
    pub sy: f64,
    /// Where the light lies on it (0: as at rest), and a bright line that runs over it, 0 to 1.
    pub slide: f64,
    pub glint: Option<f64>,
    /// How much of the light reaches it.
    pub light: f64,
    /// How far it has cracked, 0 to 1, and how bright it is inside.
    pub crack: f64,
    pub hot: f64,
}

impl Bell {
    /// Where the point `q` (ring units right of and over its lip) is on the screen.
    pub fn at(&self, q: P2) -> P2 {
        let (x, y) = (q.0 * self.px * self.sx, -q.1 * self.px * self.sy);
        let (c, s) = (dmath::cos(self.turn), dmath::sin(self.turn));
        (self.lip.0 + c * x - s * y, self.lip.1 + s * x + c * y)
    }

    fn back(&self, x: f64, y: f64) -> P2 {
        let (dx, dy) = (x - self.lip.0, y - self.lip.1);
        let (c, s) = (dmath::cos(self.turn), dmath::sin(self.turn));
        (
            (c * dx + s * dy) / (self.px * self.sx),
            -(-s * dx + c * dy) / (self.px * self.sy),
        )
    }

    /// Its side line from one end of its lip over the crown to the other, `out` times its size about its middle.
    pub fn arch(&self, out: f64) -> Vec<P2> {
        let mut q: Vec<P2> = PROFILE.iter().map(|s| skin(-1.0, s.0)).rev().collect();
        q.extend((1..8).map(|i| skin(-1.0 + f64::from(i) / 4.0, 0.0)));
        q.extend(PROFILE.iter().map(|s| skin(1.0, s.0)));
        let m = 0.45 * HIGH;
        q.iter().map(|q| self.at((q.0 * out, m + (q.1 - m) * out))).collect()
    }

    /// Its whole outline.
    fn outline(&self) -> Vec<P2> {
        let mut q = self.arch(1.0);
        q.extend((1..12).map(|i| self.at(skin(1.0 - f64::from(i) / 6.0, 1.0))));
        q
    }

    /// Draws it with its loop.
    pub fn draw(&self, pen: &mut Pen<'_>) {
        let light = [self.light; 3];
        self.draw_loop(pen);
        let out = self.outline();
        pen.path(&out, true, 3.0, INK, 1.0);
        pen.poly_by(&out, |x, y| {
            let (n, v) = skin_at(self.back(x, y));
            let mut c = brass(n, v, self.slide);
            if let Some(g) = self.glint {
                let d = (n + 0.35 * v - (-1.4 + 3.2 * g)).abs();
                if d < 0.1 {
                    c = WHITE;
                } else if d < 0.2 {
                    c = mix(c, BRASS_LIGHT, 0.7);
                }
            }
            (times(c, light), 1.0)
        });
        self.draw_cracks(pen);
    }

    /// Its clapper, which shows under the lip: swung by `a`, and `up` inside it (0 to 1). It comes before the bell.
    pub fn draw_clapper(&self, pen: &mut Pen<'_>, a: f64, up: f64) {
        // how high it hangs, how long it is, how thick its ball is
        const FROM: f64 = 0.75;
        const LONG: f64 = 1.02;
        const BALL: f64 = 0.125;
        let long = LONG - 0.5 * up;
        let top = self.at((0.0, FROM));
        let end = self.at((long * dmath::sin(a), FROM - long * dmath::cos(a)));
        let r = BALL * self.px;
        pen.line(top, end, 5.0, INK, 1.0);
        pen.line(top, end, 2.4, scale(BRONZE, 0.8), 1.0);
        for (k, off, col) in [(1.42, 0.0, INK), (1.0, 0.0, BRONZE), (0.55, -0.25, BRASS_LIGHT)] {
            pen.oval((end.0 + off * r, end.1 + off * r), k * r, k * r, col, 1.0);
        }
    }

    fn draw_loop(&self, pen: &mut Pen<'_>) {
        let ring: Vec<P2> = (0..12)
            .map(|i| {
                let a = TAU * f64::from(i) / 12.0;
                self.at((0.14 * dmath::cos(a), LOOP + 0.14 * dmath::sin(a)))
            })
            .collect();
        pen.path(&ring, true, 5.4, INK, 1.0);
        pen.path(&ring, true, 3.0, scale(BRASS, self.light), 1.0);
        pen.path(&ring[4..7], false, 1.6, scale(BRASS_LIGHT, self.light), 1.0);
    }

    /// Its cracks, one after the other, and the light behind them.
    fn draw_cracks(&self, pen: &mut Pen<'_>) {
        for (i, q) in self.crack_lines().iter().enumerate() {
            let u = ramp(0.0, 1.0, self.crack * (CRACKS as f64 + 1.0) - i as f64);
            let n = (u * (q.len() - 1) as f64).ceil() as usize;
            if n == 0 {
                continue;
            }
            let part = &q[..=n];
            pen.path(part, false, 3.4 + 1.4 * self.hot, scale(BRASS_DARK, 0.45), 1.0);
            pen.path(
                part,
                false,
                1.2 + 2.0 * self.hot,
                mix(BRASS_LIGHT, WHITE, self.hot),
                1.0,
            );
        }
    }

    /// Where its cracks run on the screen, in the order they open.
    fn crack_lines(&self) -> Vec<Vec<P2>> {
        // from the middle outward
        const ORDER: [((usize, usize), (usize, usize)); CRACKS] = [
            ((1, 1), (2, 1)),
            ((2, 1), (2, 2)),
            ((1, 1), (1, 2)),
            ((2, 1), (3, 1)),
            ((1, 0), (1, 1)),
            ((1, 2), (2, 2)),
            ((2, 2), (2, 3)),
            ((0, 1), (1, 1)),
            ((2, 2), (3, 2)),
            ((2, 0), (2, 1)),
            ((0, 2), (1, 2)),
            ((1, 2), (1, 3)),
        ];
        ORDER
            .iter()
            .map(|&(a, b)| seam(a, b).iter().map(|q| self.at(skin(q.0, q.1))).collect())
            .collect()
    }

    /// Hard beams of light that come out behind it where it has cracked, `long` times its size, as they stand at step `n`.
    pub fn draw_beams(&self, pen: &mut Pen<'_>, long: f64, n: u64) {
        const BEAMS: u64 = 9;
        let mid = (0.0, 0.42 * HIGH);
        for i in 0..BEAMS {
            let r = |j: u64| rnd(91 + i, 10 * n + j);
            // round the upper side, from one shoulder to the other
            let a = PI * (-0.12 + 1.24 * (i as f64 + 0.2 + 0.6 * rnd(93, i)) / BEAMS as f64);
            let far = long * (0.75 + 0.5 * r(1));
            let on = |a: f64, k: f64| self.at((mid.0 + k * dmath::cos(a), mid.1 + k * dmath::sin(a)));
            for (w, k, col) in [(0.095, 1.0, BRASS), (0.07, 0.95, BRASS_LIGHT), (0.034, 0.86, WHITE)] {
                pen.poly(&[on(a, 0.2), on(a - w, far * k), on(a + w, far * k)], col, 1.0);
            }
        }
    }
}

/// How many ways out from its middle the outline of a [`Wave`] is known in.
const WAYS: usize = 72;

/// The bell's own shape laid on the floor, its crown away from the camera: the front of the gold wave it sends out.
pub(super) struct Wave {
    mid: P2,
    /// How many times the bell's size it is.
    pub far: f64,
    /// How far its outline is from its middle each way round, at the bell's own size.
    edge: [f64; WAYS],
}

impl Wave {
    pub fn new(mid: P2, far: f64) -> Wave {
        const MIDDLE: f64 = 0.42 * HIGH;
        // (a little taller than the bell, as the camera sees the floor from the side)
        let side = |s: f64| PROFILE.map(|q| (s * q.1 * HALF, 1.2 * (HIGH * (1.0 - q.0) - MIDDLE)));
        let mut line: Vec<P2> = side(-1.0).into_iter().rev().chain(side(1.0)).collect();
        line.push(line[0]);
        let edge = from_fn(|i| {
            let a = TAU * i as f64 / WAYS as f64;
            let (x, y) = (dmath::cos(a), dmath::sin(a));
            let hit = line.windows(2).filter_map(|q| {
                let (p, d) = (q[0], (q[1].0 - q[0].0, q[1].1 - q[0].1));
                let det = d.0 * y - d.1 * x;
                let (r, u) = ((d.0 * p.1 - d.1 * p.0) / det, (x * p.1 - y * p.0) / det);
                (det.abs() > 1e-9 && r > 0.0 && (-1e-9..=1.0 + 1e-9).contains(&u)).then_some(r)
            });
            hit.fold(0.0, f64::max)
        });
        Wave { mid, far, edge }
    }

    /// How far behind its front the floor's point `q` (across, toward the camera) lies; less than 0 before it gets there.
    pub fn behind(&self, q: P2) -> f64 {
        let (x, y) = (q.0 - self.mid.0, self.mid.1 - q.1);
        let a = (dmath::atan2(y, x) / TAU).rem_euclid(1.0) * WAYS as f64;
        let (i, u) = (a as usize % WAYS, a.fract());
        let r = self.edge[i] + (self.edge[(i + 1) % WAYS] - self.edge[i]) * u;
        self.far * r - dmath::hypot(x, y)
    }
}

/// How many cracks there are between its pieces.
const CRACKS: usize = 12;

/// A broken piece of the bell.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shard {
    /// Which one.
    pub i: usize,
    /// Its middle on the screen, how many pixels a ring unit is there, how far it is turned.
    pub at: P2,
    pub px: f64,
    pub turn: f64,
    /// How it shows itself: 1 its front, 0 on edge, -1 its dark inside; and how flat it lies (1: it faces the camera).
    pub flip: f64,
    pub flat: f64,
    pub light: f64,
    /// How far it has sunk into the canvas, 0 to 1.
    pub sunk: f64,
}

impl Shard {
    /// Draws it.
    pub fn draw(&self, pen: &mut Pen<'_>) {
        let mid = piece_mid(self.i);
        let flip = if self.flip.abs() < 0.14 {
            0.14_f64.copysign(self.flip)
        } else {
            self.flip
        };
        let (c, s) = (dmath::cos(self.turn), dmath::sin(self.turn));
        let to = |q: P2| -> P2 {
            let (x, y) = ((q.0 - mid.0) * flip, -(q.1 - mid.1));
            (
                self.at.0 + self.px * (c * x - s * y),
                self.at.1 + self.px * self.flat * (s * x + c * y),
            )
        };
        let mut edge: Vec<P2> = outline_of(self.i).iter().map(|q| to(skin(q.0, q.1))).collect();
        let light = [self.light; 3];
        // only what is still over the canvas shows as it sinks
        let (lo, hi) = bounds(&edge);
        let (low_line, down) = (hi.1 + 3.4, self.sunk * (hi.1 - lo.1 + 8.0));
        if self.sunk > 0.0 {
            edge.iter_mut().for_each(|q| q.1 += down);
            let (a, b) = (lo.0 - 9.0, hi.0 + 9.0);
            pen.clip = Some(vec![(a, low_line), (b, low_line), (b, lo.1 - 9.0), (a, lo.1 - 9.0)]);
        }
        // the thick broken bronze under it
        let low: Vec<P2> = edge.iter().map(|q| (q.0, q.1 + 2.4)).collect();
        pen.path(&low, true, 3.0, INK, 1.0);
        pen.path(&edge, true, 3.0, INK, 1.0);
        let (thick, rim) = if self.flip > 0.0 {
            (scale(BRASS_DARK, 0.62), BRASS_LIGHT)
        } else {
            (BRONZE, BRASS_LIGHT)
        };
        pen.poly(&low, times(thick, light), 1.0);
        for i in 0..edge.len() {
            let j = (i + 1) % edge.len();
            pen.poly(&[edge[i], edge[j], low[j], low[i]], times(thick, light), 1.0);
        }
        pen.poly_by(&edge, |x, y| {
            let (dx, dy) = (
                (x - self.at.0) / self.px,
                (y - down - self.at.1) / (self.px * self.flat),
            );
            let q = ((c * dx + s * dy) / flip + mid.0, -(-s * dx + c * dy) + mid.1);
            let (n, v) = skin_at(q);
            let col = if self.flip > 0.0 {
                brass(n, v, 0.25 * (1.0 - self.flip))
            } else if (0.1..0.45).contains(&(n + 0.3 * v - 0.2 * self.i as f64 % 0.6)) {
                INSIDE_LIGHT
            } else {
                INSIDE
            };
            (times(col, light), 1.0)
        });
        // light on its broken upper edges
        for i in 0..edge.len() {
            let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
            if !inside(&edge, (a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 - 1.0) {
                pen.line(a, b, 1.0, times(rim, light), 1.0);
            }
        }
    }
}

// ------------------------------------------------------------------ the hole in the canvas

/// How many slabs of canvas stand round it, and how many cracks run out of it.
const SLABS: usize = 13;
const SPLITS: usize = 10;

/// The hole in the canvas, with broken slabs tipped up round it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Crater {
    /// Its middle, across and toward the camera.
    pub at: P2,
    /// How far its slabs stand up, and how wide open it is, 0 to 1.
    pub up: f64,
    pub open: f64,
    /// How far its cracks reach, 0 to 1.
    pub split: f64,
    /// How long ago that was: at 1 its slabs are as dull as old dust.
    pub cold: f64,
    /// The canvas's colour round it, as it is lit.
    pub canvas: V3,
}

impl Crater {
    /// The floor's point `r` from its middle at the angle `a`, `y` high.
    fn round(&self, r: f64, a: f64, y: f64) -> V3 {
        [self.at.0 + r * dmath::cos(a), y, self.at.1 + r * dmath::sin(a)]
    }

    /// Its cracks and its hole, and the slabs on the far side.
    pub fn draw_back(&self, cam: &Cam, pen: &mut Pen<'_>) {
        let scr = |w: V3| -> P2 { cam.wp(&[w])[0] };
        let pale = mix(self.canvas, WHITE, 0.4);
        for i in 0..SPLITS {
            let r = |n: u64| rnd(131 + i as u64, n);
            let a = TAU * (i as f64 + 0.7 * r(0)) / SPLITS as f64;
            let long = (0.55 + 0.95 * r(1)) * self.split;
            if long < 0.05 {
                continue;
            }
            let q: Vec<P2> = (0..5)
                .map(|j| {
                    let u = f64::from(j) / 4.0;
                    let zig = if j == 0 {
                        0.0
                    } else {
                        0.16 * (r(2 + j as u64) - 0.5) * 2.0
                    };
                    scr(self.round(0.95 + long * u, a + zig, 0.0))
                })
                .collect();
            for (j, s) in q.windows(2).enumerate() {
                let w = 3.0 - 0.6 * j as f64;
                pen.line((s[0].0, s[0].1 + 1.3), (s[1].0, s[1].1 + 1.3), w - 1.0, pale, 0.8);
                pen.line(s[0], s[1], w, INK, 1.0);
            }
        }
        if self.open < 0.03 {
            return;
        }
        let hole: Vec<P2> = (0..26)
            .map(|i| {
                let r = (0.86 + 0.1 * rnd(151, (i % SLABS) as u64)) * self.open;
                scr(self.round(r, TAU * i as f64 / 26.0, 0.0))
            })
            .collect();
        pen.path(&hole, true, 3.0, INK, 1.0);
        pen.poly(&hole, scale(self.canvas, 0.16), 1.0);
        self.draw_slabs(&scr, pen, false);
    }

    /// Its slabs on the far side, or (`near`) on the near side.
    pub fn draw_slabs(&self, scr: &impl Fn(V3) -> P2, pen: &mut Pen<'_>, near: bool) {
        let mut on: Vec<(f64, usize)> = (0..SLABS)
            .map(|i| (dmath::sin(TAU * (i as f64 + 0.5) / SLABS as f64), i))
            .filter(|s| (s.0 > 0.12) == near)
            .collect();
        on.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (toward, i) in on {
            let r = |n: u64| rnd(171 + i as u64, n);
            let (a0, a1) = (i as f64 + 0.12 * r(0), i as f64 + 0.9 + 0.1 * r(1));
            let (a0, a1) = (TAU * a0 / SLABS as f64, TAU * a1 / SLABS as f64);
            let inner = (0.6 + 0.16 * r(2)) * (0.25 + 0.75 * self.open);
            let outer = inner + (0.42 + 0.26 * r(3)) * (0.3 + 0.7 * self.open);
            let high = self.up * (0.22 + 0.2 * r(4));
            let (y0, y1) = (-0.1 * self.up, high);
            let q = [
                self.round(inner, a0 + 0.04, y0),
                self.round(inner + 0.07 * (r(5) - 0.5), a1 - 0.04, y0),
                self.round(outer + 0.12 * (r(6) - 0.5), a1, y1 * (0.8 + 0.4 * r(7))),
                self.round(outer, a0, y1),
            ]
            .map(scr);
            let feet = [self.round(outer - 0.06, a1, 0.0), self.round(outer - 0.06, a0, 0.0)].map(scr);
            // a slab that leans to the camera is lighter, one that leans away darker
            let k = 1.02 - 0.17 * toward + 0.14 * (r(8) - 0.5);
            let top = scale(
                mix(self.canvas, WHITE, 0.1 - 0.06 * toward),
                k * (1.0 - 0.24 * self.cold),
            );
            let under = scale(self.canvas, 0.36);
            let back = [q[3], q[2], feet[0], feet[1]];
            if self.up > 0.05 {
                pen.path(&back, true, 3.0, INK, 1.0);
            }
            pen.path(&q, true, 2.6, INK, 1.0);
            if self.up > 0.05 {
                pen.poly(&back, under, 1.0);
            }
            pen.poly(&q, top, 1.0);
            // its raised edge catches the light
            pen.line(q[3], q[2], 1.2, mix(top, WHITE, 0.55), self.up.min(1.0));
        }
    }
}

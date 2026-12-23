//! What everybody wears. The enemy: a pair of party horns on a red band, ears, a cowbell, later a daisy and what a tongue leaves
//! ([`Costume`]). The Baritone: gold epaulettes and a rose in its bell ([`Dress`]).
//!
//! A ball has no face: the horns, the ears and the bell are the enemy's, so whatever it feels is said with them. The horns and the
//! ears sit on the ball like a hat that turns: up when it strolls, towards the cape when it stares, and all the way round to where
//! it runs when it charges.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;

use super::draw::{BAND, EAR, GOLD, HORN, P2, Patch, TIP, WHITE, WINE, dim, lerp, put, round};

/// A ball's radius on the picture at the camera's usual distance, with half its health ring: every length here is told for it.
const USUAL: f64 = 27.5;

/// What the enemy wears, and what it does with it. Angles in radians, lengths in pixels at the camera's usual distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Costume {
    /// How long its horns are (18 to 32; 0: none).
    pub(super) horns: f64,
    /// How far horns and ears have turned round the rim (plus: to the right of the picture; at half PI they point right).
    pub(super) slide: f64,
    /// How far they dip in front of the glass (0 up, 1 levelled at whoever looks).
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
    /// A wreath of flowers on the horns.
    pub(super) wreath: bool,
    /// How far the horns' tips are bent aside, both to the right (radians): a ruler on the edge of a table.
    pub(super) twang: f64,
    /// Only the horns show (the rest is under a cloth).
    pub(super) under: bool,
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
            wreath: false,
            twang: 0.0,
            under: false,
        }
    }
}

/// Where a thing on a ball is on the picture: the ball, and how what it wears is turned.
#[derive(Clone, Copy)]
struct Head {
    c: P2,
    k: P2,
    /// Cosine and sine of its turn, and of how far it dips; its radius.
    turn: P2,
    dip: P2,
    r: f64,
}

impl Head {
    fn new(c: P2, r: f64, k: P2, turn: f64, dip: f64) -> Head {
        let dip = dip.clamp(0.0, 1.0) * 1.1;
        Head {
            c,
            k,
            turn: (dmath::cos(turn), dmath::sin(turn)),
            dip: (dmath::cos(dip), dmath::sin(dip)),
            r: r.max(1.0),
        }
    }

    /// The point `x` to the right and `u` up from the middle of the ball, as the wearer has them.
    fn at(&self, x: f64, u: f64) -> P2 {
        // (what comes at whoever looks gets bigger)
        let near = 1.0 + 0.2 * self.dip.1 * (u / self.r).max(0.0);
        let (x, u) = (x * near, u * self.dip.0 * near);
        let (co, si) = self.turn;
        (
            self.c.0 + (x * co + u * si) * self.k.0,
            self.c.1 + (x * si - u * co) * self.k.1,
        )
    }

    /// The point on a circle of `r` round it, `a` to the right of its top.
    fn rim(&self, r: f64, a: f64) -> P2 {
        self.at(r * dmath::sin(a), r * dmath::cos(a))
    }
}

impl Costume {
    /// Draws it on a ball whose middle is at `c` and whose glass and half its ring are `r` pixels, squashed by `k` across and down.
    /// `front`: what goes over the ball, else what goes behind it.
    pub(super) fn draw(&self, arr: &mut Img<f32>, c: P2, r: f64, k: P2, front: bool) {
        let q = r / USUAL;
        let head = Head::new(c, r, k, self.slide + self.slip, self.dip);
        if self.under {
            if front && self.horns > 0.0 {
                for s in [-1.0, 1.0] {
                    horn_on(arr, &head, r, s, self.horns * q, (self.bent, self.twang), self.a);
                }
            }
            return;
        }
        if !front {
            for s in [-1.0, 1.0] {
                ear_on(arr, &head, r, s, (self.ears, self.flap), q, self.a);
            }
            return;
        }
        if self.lick {
            lick(arr, c, r - 6.0 * q, k, self.a);
        }
        if self.horns > 0.0 {
            band(arr, &head, r, q, self.a);
            if self.lick {
                curl(arr, head.rim(r + 2.0 * q, -0.08), q, self.a);
            }
            for s in [-1.0, 1.0] {
                horn_on(arr, &head, r, s, self.horns * q, (self.bent, self.twang), self.a);
            }
        }
        if self.wreath {
            let up = self.slide + self.slip - PI / 2.0;
            let (rx, ry) = ((r + 1.0) * k.0, (r + 1.0) * k.1);
            wreath(arr, c, (rx, ry), (up - 1.2, up + 1.2), self.a);
        }
        if self.daisy {
            daisy(arr, head.rim(r + 3.0 * q, 0.36), 8.0 * q, self.a);
        }
        if self.bell {
            collar(arr, &Head::new(c, r, k, self.slip, 0.0), r, self.swing * q, q, self.a);
        }
    }
}

/// How the Baritone is dressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dress {
    pub(super) epaulettes: bool,
    pub(super) rose: bool,
    /// How far the fringes hang to the right (pixels).
    pub(super) sway: f64,
}

impl Default for Dress {
    fn default() -> Self {
        Dress {
            epaulettes: true,
            rose: true,
            sway: 0.0,
        }
    }
}

impl Dress {
    /// On a ball at `c` with radius `r`, squashed `k`, that has turned over by `turn`.
    pub(super) fn draw(&self, arr: &mut Img<f32>, c: P2, r: f64, k: P2, turn: f64, front: bool) {
        let q = r / USUAL;
        if !front {
            return;
        }
        let (co, si) = (dmath::cos(turn), dmath::sin(turn));
        let at = |x: f64, y: f64| (c.0 + r * (x * co - y * si) * k.0, c.1 + r * (x * si + y * co) * k.1);
        if self.epaulettes {
            for s in [-1.0, 1.0] {
                epaulette(arr, at(s * 0.90, -0.56), s, self.sway, q);
            }
        }
        if self.rose {
            small_rose(arr, at(0.36, -1.16), q, true);
        }
    }
}

// ------------------------------------------------------------------ horns, ears, band

const N: usize = 14;

/// The middle line of a horn `l` long, from its root: how far out and how far up at each step; `bent` folds it.
fn curve(l: f64, s: f64, bent: f64) -> [P2; N] {
    let mut out = [(0.0, 0.0); N];
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f64 / (N - 1) as f64;
        *o = (
            l * 0.62 * dmath::sin(t * 1.9),
            l * 0.80 * t * t.sqrt() * (0.9 + 0.1 * t),
        );
    }
    if bent > 0.0 {
        // two folds: the left one hangs, the right one points away
        let (at, by) = if s < 0.0 { (5, -2.3 * bent) } else { (6, 1.25 * bent) };
        let (co, si) = (dmath::cos(by), dmath::sin(by));
        let knee = out[at];
        for o in out.iter_mut().skip(at) {
            let (x, y) = (o.0 - knee.0, o.1 - knee.1);
            *o = (knee.0 + x * co - y * si, knee.1 + x * si + y * co);
        }
    }
    out
}

/// A horn whose middle line is `mid` on the picture, `thick` pixels to each side at its root.
fn horn_shape(arr: &mut Img<f32>, mid: &[P2; N], thick: f64, a: f64) {
    let (mut lo, mut hi) = (mid[0], mid[0]);
    for p in mid {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    }
    let c = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
    let mut p = Patch::new(c, (hi.0 - lo.0) / 2.0 + thick + 1.0, (hi.1 - lo.1) / 2.0 + thick + 1.0);
    let norm = |i: usize| -> P2 {
        let (a, b) = (mid[i.saturating_sub(1)], mid[(i + 1).min(N - 1)]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dmath::hypot(dx, dy).max(1e-9);
        (-dy / n, dx / n)
    };
    let w = |i: usize| (thick * (1.0 - 0.86 * i as f64 / (N - 1) as f64)).max(0.75);
    let side = |i: usize, u: f64| -> P2 {
        let n = norm(i);
        (mid[i].0 + n.0 * w(i) * u, mid[i].1 + n.1 * w(i) * u)
    };
    for i in 0..N - 1 {
        p.fill(
            &[side(i, 1.0), side(i + 1, 1.0), side(i + 1, -1.0), side(i, -1.0)],
            HORN[2],
        );
        // (a fold leaves no gap)
        p.oval(mid[i], w(i) * 0.96, w(i) * 0.96, HORN[2]);
    }
    p.line(mid[N - 2], mid[N - 1], 1.5, HORN[2]);
    // the side the light comes from, and the other one
    for i in 0..N - 1 {
        let n = norm(i);
        let lit = if -n.0 * 0.6 - n.1 * 0.8 >= 0.0 { 1.0 } else { -1.0 };
        let q = |u0: f64, u1: f64| {
            [
                side(i, u0 * lit),
                side(i + 1, u0 * lit),
                side(i + 1, u1 * lit),
                side(i, u1 * lit),
            ]
        };
        p.fill_on(&q(-0.42, -1.4), HORN[1]);
        if i < 9 {
            p.fill_on(&q(0.30, 0.78), HORN[3]);
        }
    }
    // rings at the root of a big one, and the dark tip
    if thick > 5.5 {
        for i in [1, 3] {
            p.line_on(side(i, 0.9), side(i, -0.9), 1.0, HORN[1]);
        }
    }
    for i in N - 4..N - 1 {
        p.line_on(mid[i], mid[i + 1], 2.0 * w(i) + 2.0, TIP);
    }
    p.inked(arr, None, a);
}

/// A horn on a head.
fn horn_on(arr: &mut Img<f32>, head: &Head, r: f64, s: f64, l: f64, (bent, twang): P2, a: f64) {
    let root = (s * r * dmath::sin(0.60), r * dmath::cos(0.60) * 0.97);
    let mid = curve(l, s, bent).map(|(x, u)| {
        let far = dmath::hypot(x, u) / l.max(1.0);
        let aside = twang * far * far * l;
        head.at(root.0 + s * x + aside, root.1 + u)
    });
    horn_shape(arr, &mid, (l * 0.22).max(3.6), a);
}

/// A horn `l` pixels long from its root at `p`, curving out to the side `s` and up.
pub(super) fn horn(arr: &mut Img<f32>, p: P2, s: f64, l: f64, a: f64) {
    let mid = curve(l, s, 0.0).map(|(x, u)| (p.0 + s * x, p.1 - u));
    horn_shape(arr, &mid, (l * 0.22).max(3.6), a);
}

/// An ear from its root at `p`: `out` points along it (a unit vector on the picture), `q` its size.
fn ear_shape(arr: &mut Img<f32>, p: P2, out: P2, thin: f64, q: f64, a: f64) {
    let up = (out.1, -out.0);
    let at = |x: f64, y: f64| {
        let y = y * thin;
        (p.0 + (out.0 * x + up.0 * y) * q, p.1 + (out.1 * x + up.1 * y) * q)
    };
    let mut e = Patch::new(p, 20.0 * q, 20.0 * q);
    e.fill(
        &[
            at(-3.0, -3.0),
            at(4.0, -5.4),
            at(10.0, -5.8),
            at(15.0, -3.0),
            at(17.0, 0.8),
            at(12.0, 4.6),
            at(5.0, 5.0),
            at(-3.0, 3.0),
        ],
        EAR[0],
    );
    e.fill_on(
        &[
            at(3.0, -2.2),
            at(9.0, -3.2),
            at(13.4, -0.8),
            at(10.0, 2.2),
            at(4.0, 2.4),
        ],
        EAR[1],
    );
    e.line_on(at(2.0, -0.2), at(9.0, -0.4), 1.2, [176.0, 92.0, 112.0]);
    e.inked(arr, None, a);
}

/// How an ear stands: the way it points, away from a head whose top is up, on its side `s`; and how thin it is.
fn ear_way(up: f64, flap: f64) -> (P2, f64) {
    // flat back it lies along the ball, at rest it sticks out, up it stands beside the horn
    let u = up.clamp(0.0, 1.2);
    let th = if u < 0.5 {
        lerp(-0.72, 0.12, u * 2.0)
    } else {
        lerp(0.12, 1.12, (u - 0.5) * 2.0)
    } + flap;
    (
        (dmath::cos(th), dmath::sin(th)),
        if u < 0.5 { lerp(0.62, 1.0, u * 2.0) } else { 1.0 },
    )
}

fn ear_on(arr: &mut Img<f32>, head: &Head, r: f64, s: f64, (up, flap): P2, q: f64, a: f64) {
    let ((x, y), thin) = ear_way(up, flap);
    let ang = 1.02;
    let root = (s * r * dmath::sin(ang), r * dmath::cos(ang));
    let p = head.at(root.0, root.1);
    let o = head.at(root.0 + s * x, root.1 + y);
    let d = (o.0 - p.0, o.1 - p.1);
    let n = dmath::hypot(d.0, d.1).max(1e-6);
    let long = if up > 0.5 { 1.0 + 0.24 * (up - 0.5) } else { 1.0 };
    ear_shape(arr, p, (d.0 / n * long, d.1 / n * long), thin, q, a);
}

/// An ear on the side `s`, `up` from flat back (0) to bolt upright (1).
pub(super) fn ear(arr: &mut Img<f32>, p: P2, s: f64, up: f64, a: f64) {
    let ((x, y), thin) = ear_way(up, 0.0);
    ear_shape(arr, p, (s * x, -y), thin, 1.0, a);
}

/// The red band the horns sit on, over the ball's top.
fn band(arr: &mut Img<f32>, head: &Head, r: f64, q: f64, a: f64) {
    const M: usize = 10;
    let at = |i: usize, r: f64| head.rim(r, (i as f64 / M as f64 - 0.5) * 1.25);
    let mut p = Patch::new(head.c, r * 1.3 + 6.0, r * 1.3 + 6.0);
    for i in 0..M {
        p.line(at(i, r * 0.99), at(i + 1, r * 0.99), 4.4 * q, BAND);
    }
    for i in 0..M {
        p.line_on(
            at(i, r * 0.99 + 1.6 * q),
            at(i + 1, r * 0.99 + 1.6 * q),
            1.3,
            [232.0, 84.0, 84.0],
        );
        p.line_on(
            at(i, r * 0.99 - 1.8 * q),
            at(i + 1, r * 0.99 - 1.8 * q),
            1.2,
            [138.0, 22.0, 40.0],
        );
    }
    p.inked(arr, None, a);
}

// ------------------------------------------------------------------ the bell

/// The strap round the ball's lower rim with the bell on it.
fn collar(arr: &mut Img<f32>, head: &Head, r: f64, swing: f64, q: f64, a: f64) {
    const M: usize = 8;
    let at = |i: usize| head.rim(r, PI + (i as f64 / M as f64 - 0.5) * 1.1);
    let mut p = Patch::new(head.c, r * 1.2 + 6.0, r * 1.2 + 6.0);
    for i in 0..M {
        p.line(at(i), at(i + 1), 3.8 * q, BAND);
    }
    for i in 0..M / 2 {
        p.line_on(at(M / 2 + i), at(M / 2 + i + 1), 1.2, [232.0, 84.0, 84.0]);
    }
    p.inked(arr, None, a);
    let top = head.rim(r + 1.0 * q, PI);
    let down = head.rim(r + 2.0 * q, PI);
    let (dx, dy) = (down.0 - top.0, down.1 - top.1);
    let n = dmath::hypot(dx, dy).max(1e-6);
    bell_shape(arr, top, (dx / n, dy / n), swing, q, a);
}

/// A cowbell from its ring at `p`: `down` is where it hangs to.
fn bell_shape(arr: &mut Img<f32>, p: P2, down: P2, swing: f64, q: f64, a: f64) {
    // (a swing is told at the bell's mouth, some 16 pixels under its ring)
    let lean = (swing / (16.0 * q)).clamp(-1.35, 1.35);
    let (co, si) = (dmath::cos(lean), dmath::sin(lean));
    let d = (down.0 * co + down.1 * si, down.1 * co - down.0 * si);
    let x_ = (d.1, -d.0);
    let at = |x: f64, y: f64| (p.0 + (x_.0 * x + d.0 * y) * q, p.1 + (x_.1 * x + d.1 * y) * q);
    let mut b = Patch::new(p, 24.0 * q, 24.0 * q);
    // the clapper hangs behind: it swings a little less
    let tongue = at(-1.6 * lean, 17.4);
    b.oval(tongue, 2.4 * q, 2.4 * q, GOLD[0]);
    b.inked(arr, None, a);
    let mut b = Patch::new(p, 24.0 * q, 24.0 * q);
    b.line(at(0.0, 0.0), at(0.0, 3.0), 2.6 * q, GOLD[1]);
    b.fill(
        &[
            at(-4.4, 2.4),
            at(4.4, 2.4),
            at(5.6, 5.0),
            at(8.4, 15.6),
            at(-8.4, 15.6),
            at(-5.6, 5.0),
        ],
        GOLD[2],
    );
    b.fill_on(&[at(2.4, 2.0), at(5.0, 2.0), at(9.2, 16.0), at(4.8, 16.0)], GOLD[1]);
    b.fill_on(&[at(-3.6, 3.8), at(-1.8, 3.8), at(-3.4, 12.6), at(-6.0, 12.6)], GOLD[4]);
    b.line_on(at(-9.0, 14.4), at(9.0, 14.4), 1.9 * q, GOLD[3]);
    b.inked(arr, None, a);
}

/// A cowbell hanging at `p` from its strap, `swing` pixels to the right.
pub(super) fn bell(arr: &mut Img<f32>, p: P2, swing: f64, a: f64) {
    let mut b = Patch::new((p.0, p.1 - 8.0), 13.0, 4.0);
    b.line((p.0 - 10.0, p.1 - 8.0), (p.0 + 10.0, p.1 - 8.0), 3.6, BAND);
    b.inked(arr, None, a);
    bell_shape(arr, (p.0, p.1 - 8.0), (0.0, 1.0), swing, 1.0, a);
}

// ------------------------------------------------------------------ flowers, and what a tongue leaves

/// A daisy of `r` pixels.
pub(super) fn daisy(arr: &mut Img<f32>, p: P2, r: f64, a: f64) {
    let mut d = Patch::new(p, r + 3.0, r + 3.0);
    for k in 0..7 {
        let th = f64::from(k) * TAU / 7.0 - 0.3;
        let (co, si) = (dmath::cos(th), dmath::sin(th));
        let (from, to) = (
            (p.0 + 0.2 * r * co, p.1 + 0.2 * r * si),
            (p.0 + 0.78 * r * co, p.1 + 0.78 * r * si),
        );
        d.line(from, to, r * 0.46, WHITE);
        // the petals in the shade
        if co + si > 0.5 {
            d.line_on(
                (p.0 + 0.6 * r * co, p.1 + 0.6 * r * si),
                to,
                r * 0.3,
                [206.0, 208.0, 228.0],
            );
        }
    }
    d.oval(p, 0.36 * r, 0.36 * r, [246.0, 186.0, 40.0]);
    d.oval_on((p.0 + 0.12 * r, p.1 + 0.14 * r), 0.2 * r, 0.2 * r, [198.0, 124.0, 26.0]);
    d.inked(arr, None, a);
}

/// Flowers side by side on an arc round `c` (`r` across and down) from the angle `span.0` to `span.1` (radians on the picture, 0 to
/// the right, down is plus); TAU of it is a whole wreath.
pub(super) fn wreath(arr: &mut Img<f32>, c: P2, r: P2, span: P2, a: f64) {
    const COL: [[V3; 3]; 3] = [
        [WINE[4], [250.0, 206.0, 96.0], WINE[2]],
        [[250.0, 250.0, 250.0], [250.0, 190.0, 40.0], [206.0, 208.0, 228.0]],
        [[250.0, 206.0, 96.0], [150.0, 70.0, 40.0], [214.0, 150.0, 40.0]],
    ];
    let (from, to) = span;
    let len = (to - from).abs() * (r.0 + r.1) / 2.0;
    let n = ((len / 8.4).round() as i64).clamp(1, 60);
    let whole = (to - from).abs() > TAU - 0.01;
    let at = |i: f64| {
        let th = lerp(from, to, if whole { i / n as f64 } else { (i + 0.5) / n as f64 });
        (c.0 + r.0 * dmath::cos(th), c.1 + r.1 * dmath::sin(th))
    };
    // the leaves first, between the flowers
    let mut p = Patch::new(c, r.0 + 12.0, r.1 + 12.0);
    for i in 0..n {
        let g = at(i as f64 + 0.5);
        let o = dmath::hypot(g.0 - c.0, g.1 - c.1).max(1e-6);
        let d = ((g.0 - c.0) / o, (g.1 - c.1) / o);
        for (s, col) in [(1.0, [64.0, 150.0, 70.0]), (-1.0, [40.0, 108.0, 56.0])] {
            p.line(g, (g.0 + d.0 * 5.0 * s, g.1 + d.1 * 5.0 * s), 3.0, col);
        }
    }
    p.inked(arr, None, a);
    for i in 0..n {
        let g = at(i as f64);
        let [col, heart, shade] = COL[(i % 3) as usize];
        let mut f = Patch::new(g, 8.0, 8.0);
        for j in 0..5 {
            let th = f64::from(j) * TAU / 5.0 + i as f64;
            let (co, si) = (dmath::cos(th), dmath::sin(th));
            let dark = co * 0.6 + si * 0.8 > 0.4;
            f.oval(
                (g.0 + 2.7 * co, g.1 + 2.7 * si),
                2.3,
                2.3,
                if dark { shade } else { col },
            );
        }
        f.oval(g, 1.6, 1.6, heart);
        f.inked(arr, None, a);
    }
}

/// The wet stripe across a glass of `r` pixels.
fn lick(arr: &mut Img<f32>, c: P2, r: f64, k: P2, a: f64) {
    round(c, r * k.0, r * k.1, |x, y, d| {
        let (u, v) = ((x as f64 + 0.5 - c.0) / r, (y as f64 + 0.5 - c.1) / r);
        // from the lower left to the upper right, a little bowed
        let across = (u + v) * 0.7 + 0.18 * (u - v) * (u - v) - 0.2;
        let wide = 0.30;
        if across.abs() > wide || d > 0.98 {
            return;
        }
        let edge = across.abs() > wide - 0.07;
        // the rough of the tongue: a few lines along it
        let line = ((across + wide) / (2.0 * wide) * 4.0).floor();
        let glint = across < -0.12 && across > -0.2 && (u - v).abs() < 0.7;
        if glint {
            put(arr, x, y, WHITE, 0.9 * a);
        } else if edge {
            put(arr, x, y, [250.0, 214.0, 224.0], 0.75 * a);
        } else {
            put(
                arr,
                x,
                y,
                [236.0, 190.0, 206.0],
                if line % 2.0 == 0.0 { 0.42 } else { 0.30 } * a,
            );
        }
    });
}

/// The curl a tongue leaves standing on the band.
fn curl(arr: &mut Img<f32>, p: P2, q: f64, a: f64) {
    let mut c = Patch::new((p.0, p.1 - 8.0 * q), 18.0 * q, 14.0 * q);
    for (dx, l, t) in [(-2.5, 12.0, -0.65), (1.5, 17.0, -0.1)] {
        let mut from = (p.0 + dx * q, p.1);
        let mut th: f64 = -PI / 2.0 + t;
        for i in 0..6 {
            let to = (
                from.0 + l / 6.0 * q * dmath::cos(th),
                from.1 + l / 6.0 * q * dmath::sin(th),
            );
            c.line(from, to, (2.6 - 0.25 * f64::from(i)) * q, EAR[0]);
            c.line_on((from.0 - 0.6, from.1), (to.0 - 0.6, to.1), 0.9, [124.0, 110.0, 140.0]);
            from = to;
            th += 0.42;
        }
    }
    c.inked(arr, None, a);
}

// ------------------------------------------------------------------ the Baritone's

/// A gold epaulette on the shoulder on the side `s`, its fringe hanging, `sway` pixels to the right.
fn epaulette(arr: &mut Img<f32>, p: P2, s: f64, sway: f64, q: f64) {
    let mut e = Patch::new((p.0, p.1 + 3.0 * q), 17.0 * q, 13.0 * q);
    for i in -4..=4 {
        let x = f64::from(i) * 2.0 * q;
        let col = if i % 2 == 0 { GOLD[3] } else { GOLD[1] };
        let foot = (p.0 + x * 1.12 + s * q + sway, p.1 + (9.0 - 0.10 * f64::from(i * i)) * q);
        e.line((p.0 + x, p.1 + 2.0 * q), foot, 1.9 * q, col);
    }
    e.oval(p, 8.4 * q, 4.6 * q, GOLD[2]);
    e.oval_on((p.0 + 1.0, p.1 + 1.8 * q), 7.4 * q, 2.6 * q, GOLD[1]);
    e.oval_on((p.0 - 0.6, p.1 - 0.4 * q), 6.6 * q, 3.0 * q, GOLD[2]);
    e.line_on(
        (p.0 - 5.0 * q, p.1 - 2.0 * q),
        (p.0 + 2.6 * q, p.1 - 2.4 * q),
        1.8 * q,
        GOLD[4],
    );
    e.oval_on((p.0 + s * 1.5 * q, p.1 + 0.6 * q), 1.5 * q, 1.5 * q, WINE[3]);
    e.inked(arr, None, 1.0);
}

/// A small rose, `k` times its size, with its stem when it stands in something.
pub(super) fn small_rose(arr: &mut Img<f32>, p: P2, k: f64, stem: bool) {
    let (leaf, dark): (V3, V3) = ([64.0, 150.0, 70.0], [36.0, 96.0, 54.0]);
    let mut b = Patch::new(p, 15.0 * k, 15.0 * k);
    if stem {
        b.line(p, (p.0 - 2.4 * k, p.1 + 11.0 * k), 2.0 * k, dark);
        b.fill(
            &[
                (p.0 - 1.4 * k, p.1 + 8.0 * k),
                (p.0 + 3.0 * k, p.1 + 4.6 * k),
                (p.0 + 8.4 * k, p.1 + 6.4 * k),
                (p.0 + 4.4 * k, p.1 + 9.4 * k),
            ],
            leaf,
        );
    }
    b.oval(p, 6.4 * k, 6.0 * k, WINE[3]);
    // three petals round a bud
    b.oval_on((p.0 + 2.0 * k, p.1 + 2.4 * k), 5.6 * k, 4.4 * k, WINE[2]);
    b.oval_on((p.0 - 1.6 * k, p.1 + 0.6 * k), 4.0 * k, 3.8 * k, WINE[3]);
    b.oval_on((p.0 - 0.6 * k, p.1 - 0.8 * k), 3.4 * k, 3.0 * k, WINE[4]);
    b.oval_on((p.0 + 0.2 * k, p.1 - 0.2 * k), 2.1 * k, 1.8 * k, WINE[2]);
    b.oval_on((p.0 - 0.2 * k, p.1 - 0.8 * k), 1.1 * k, 1.0 * k, [255.0, 150.0, 176.0]);
    b.inked(arr, None, 1.0);
}

/// A small rose lying on the floor at `p`, `k` times its size, its stem to the side `s`, with its shadow.
pub(super) fn lying_rose(arr: &mut Img<f32>, p: P2, k: f64, s: f64) {
    round((p.0 + 2.0, p.1 + 4.0 * k), 11.0 * k, 3.4 * k, |x, y, _| {
        dim(arr, x, y, 0.62)
    });
    let (leaf, dark): (V3, V3) = ([64.0, 150.0, 70.0], [36.0, 96.0, 54.0]);
    let mut b = Patch::new(p, 20.0 * k, 10.0 * k);
    b.line(
        (p.0 + s * 3.0 * k, p.1 + k),
        (p.0 + s * 15.0 * k, p.1 + 3.4 * k),
        1.9 * k,
        dark,
    );
    b.fill(
        &[
            (p.0 + s * 8.0 * k, p.1 + 2.4 * k),
            (p.0 + s * 10.0 * k, p.1 - 2.6 * k),
            (p.0 + s * 14.0 * k, p.1 - 1.8 * k),
            (p.0 + s * 12.0 * k, p.1 + 2.0 * k),
        ],
        leaf,
    );
    b.oval((p.0 - s * k, p.1), 5.4 * k, 4.8 * k, WINE[3]);
    b.oval_on((p.0 + 1.4 * k, p.1 + 2.2 * k), 4.6 * k, 3.4 * k, WINE[2]);
    b.oval_on((p.0 - s * 2.6 * k, p.1 - 0.8 * k), 2.8 * k, 3.0 * k, WINE[4]);
    b.oval_on((p.0 - s * 2.4 * k, p.1 - 0.2 * k), 1.4 * k, 1.5 * k, WINE[1]);
    b.inked(arr, None, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_picture::config::{H, W};

    #[test]
    #[ignore]
    fn sheet() {
        let mut arr = Img::<f32>::filled(W, H, &[124.0, 116.0, 184.0]);
        let b = Costume::default();
        let all = [
            b,
            Costume { ears: 1.0, ..b },
            Costume {
                ears: 0.0,
                slide: 1.57,
                ..b
            },
            Costume {
                bell: true,
                swing: 8.0,
                slide: 0.6,
                ..b
            },
            Costume {
                bell: true,
                horns: 26.0,
                ..b
            },
            Costume {
                bell: true,
                horns: 26.0,
                bent: 1.0,
                swing: -14.0,
                ..b
            },
            Costume {
                bell: true,
                horns: 26.0,
                slip: PI,
                ..b
            },
            Costume {
                bell: true,
                horns: 32.0,
                daisy: true,
                lick: true,
                ..b
            },
            Costume {
                bell: true,
                horns: 32.0,
                dip: 0.6,
                ears: 0.1,
                ..b
            },
            Costume {
                bell: true,
                horns: 26.0,
                dip: 1.0,
                ears: 0.0,
                ..b
            },
            Costume {
                bell: true,
                horns: 32.0,
                slide: -1.9,
                ears: 0.0,
                swing: 20.0,
                ..b
            },
            Costume {
                bell: true,
                horns: 26.0,
                wreath: true,
                ..b
            },
        ];
        for (i, k) in all.iter().enumerate() {
            let c = (60.0 + 90.0 * (i % 4) as f64 - 15.0, 70.0 + 110.0 * (i / 4) as f64);
            k.draw(&mut arr, c, 27.5, (1.0, 1.0), false);
            super::super::draw::oval(&mut arr, c, 31.0, 31.0, INK, 1.0);
            super::super::draw::oval(&mut arr, c, 30.0, 30.0, [250.0, 210.0, 60.0], 1.0);
            super::super::draw::oval(&mut arr, c, 24.0, 24.0, [180.0, 200.0, 190.0], 1.0);
            k.draw(&mut arr, c, 27.5, (1.0, 1.0), true);
        }
        for i in 0..2 {
            let c = (60.0 + 90.0 * i as f64 - 15.0, 70.0 + 330.0);
            super::super::draw::oval(&mut arr, c, 31.0, 31.0, INK, 1.0);
            super::super::draw::oval(&mut arr, c, 30.0, 30.0, WINE[2], 1.0);
            super::super::draw::oval(&mut arr, c, 24.0, 24.0, [180.0, 200.0, 190.0], 1.0);
            Dress {
                sway: i as f64 * 4.0,
                ..Dress::default()
            }
            .draw(&mut arr, c, 27.5, (1.0, 1.0), true);
        }
        lying_rose(&mut arr, (230.0, 400.0), 1.0, 1.0);
        lying_rose(&mut arr, (270.0, 400.0), 0.8, -1.0);
        small_rose(&mut arr, (310.0, 400.0), 1.0, true);
        horn(&mut arr, (240.0, 460.0), -1.0, 26.0, 1.0);
        ear(&mut arr, (290.0, 450.0), 1.0, 0.5, 1.0);
        bell(&mut arr, (330.0, 440.0), 0.0, 1.0);
        wreath(&mut arr, (70.0, 490.0), (26.0, 12.0), (0.0, TAU), 1.0);
        let mut out = format!("P6\n{W} {H}\n255\n").into_bytes();
        out.extend(arr.data.iter().map(|v| *v as u8));
        std::fs::write("/home/claude/bh/ole_lab/out/wear.ppm", out).expect("written");
    }
}

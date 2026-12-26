//! The flat things of the Royal Treatment: the herald's feather and its white gloves, what the enemy is honoured with, and the
//! little king. Each is a [`Stamp`]: a few strokes with ink round them. The light comes from the top left.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;

use super::kit::{P2, lerp, lerp_p, polar, ss};
use super::stamp::Stamp;
use super::tints::*;

fn turned(c: P2, th: f64) -> impl Fn(f64, f64) -> P2 {
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    move |x, y| (c.0 + x * co - y * si, c.1 + x * si + y * co)
}

// ------------------------------------------------------------------ the feather

/// An ostrich feather.
#[derive(Clone, Copy, Debug)]
pub(super) struct Feather {
    /// Where its clasp is; its size (1: the herald's).
    pub(super) at: P2,
    pub(super) k: f64,
    /// To which side it falls (-1 left, 1 right), how far it is turned as a whole (radians), how much further its tip has been
    /// blown.
    pub(super) side: f64,
    pub(super) th: f64,
    pub(super) blown: f64,
    /// Whether it has its clasp.
    pub(super) clasp: bool,
}

/// How many pieces the feather's quill has.
const PIECES: usize = 24;

impl Feather {
    fn quill(&self) -> Vec<P2> {
        // it is taller while it swings over to its other side
        let rise = 20.0 + 9.0 * (1.0 - self.side.abs());
        (0..=PIECES)
            .map(|i| {
                let t = i as f64 / PIECES as f64;
                let x = self.side * self.k * (30.0 * t + 3.0 * dmath::sin(3.1 * t));
                let y = -self.k * (rise * dmath::sin(2.55 * t) - 2.0 * t) + 7.0 * self.k * (t - 0.72).max(0.0);
                turned(self.at, self.th + self.blown * t * t)(x, y)
            })
            .collect()
    }

    pub(super) fn draw(&self, s: &mut Stamp) {
        let q = self.quill();
        let n = q.len();
        let flip = if self.side < 0.0 { -1.0 } else { 1.0 };
        let (mut up, mut down) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for i in 0..n {
            let t = i as f64 / PIECES as f64;
            let (a, b) = (q[i.saturating_sub(1)], q[(i + 1).min(n - 1)]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dmath::hypot(dx, dy).max(1e-6);
            let (nx, ny) = (-dy / l * flip, dx / l * flip);
            let bulge = dmath::sin(PI * (0.93 * t + 0.03).min(1.0)).max(0.0);
            let w = self.k * (1.6 + 7.4 * dmath::pow(bulge, 0.8));
            let ragged = if i % 4 == 0 { 1.0 } else { 0.76 };
            up.push((q[i].0 - nx * w, q[i].1 - ny * w));
            down.push((q[i].0 + nx * w * ragged, q[i].1 + ny * w * ragged));
        }
        let whole: Vec<P2> = up.iter().copied().chain(down.iter().rev().copied()).collect();
        s.fill(&whole, WHITE);
        let shade: Vec<P2> = q[3..].iter().copied().chain(down[3..].iter().rev().copied()).collect();
        s.tint(&shade, LILAC);
        for i in (4..PIECES).step_by(4) {
            s.line(q[i], up[i + 1], 1.0, [224.0, 216.0, 236.0]);
        }
        for w in q.windows(2) {
            s.line(w[0], w[1], 1.2, [170.0, 152.0, 196.0]);
        }
        s.ink();
        if self.clasp {
            let k = self.k.max(0.7);
            s.oval(self.at, 5.2 * k, 4.4 * k, RED);
            s.ink();
            s.oval(self.at, 2.4 * k, 2.2 * k, GOLD);
            s.bare();
        }
    }
}

// ------------------------------------------------------------------ the gloves

/// A white glove closed to a fist, its middle at `c`, `r` pixels, its knuckles toward `th` (radians on the picture).
pub(super) fn fist(s: &mut Stamp, c: P2, r: f64, th: f64) {
    if r < 2.0 {
        return;
    }
    // its thumb is always on the upper side
    let up = if dmath::cos(th) >= 0.0 { 1.0 } else { -1.0 };
    let q = turned(c, th);
    let at = |x: f64, y: f64| q(x * r, y * r * up);
    let hand: Vec<P2> = [
        (-0.95, -0.72),
        (-0.6, -0.95),
        (0.55, -0.95),
        (0.92, -0.72),
        (1.02, -0.2),
        (1.02, 0.35),
        (0.9, 0.75),
        (0.55, 0.95),
        (-0.6, 0.95),
        (-0.95, 0.72),
    ]
    .iter()
    .map(|&(x, y)| at(x, y))
    .collect();
    s.fill(&hand, WHITE);
    // the shade is under it, whichever way it points
    let low: Vec<P2> = [(-1.3, 0.42), (1.3, 0.42), (1.3, 1.3), (-1.3, 1.3)]
        .iter()
        .map(|&(x, y)| (c.0 + x * r, c.1 + y * r))
        .collect();
    s.tint(&low, LILAC);
    for y in [-0.45, 0.0, 0.45] {
        s.line(at(0.28, y), at(1.0, y), 1.2, SEAM);
    }
    s.ink();
    // the thumb over the fingers
    let thumb: Vec<P2> = (0..14)
        .map(|i| {
            let a = TAU * f64::from(i) / 14.0;
            at(-0.12 + 0.56 * dmath::cos(a), -0.72 + 0.36 * dmath::sin(a))
        })
        .collect();
    s.fill(&thumb, WHITE);
    s.ink();
}

/// A crimson cuff at the wrist, from `a` to `b`, `w` pixels wide.
pub(super) fn cuff(s: &mut Stamp, a: P2, b: P2, w: f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dmath::hypot(dx, dy).max(1e-6);
    let (nx, ny) = (-dy / l * w / 2.0, dx / l * w / 2.0);
    let box_ = [
        (a.0 + nx, a.1 + ny),
        (b.0 + nx, b.1 + ny),
        (b.0 - nx, b.1 - ny),
        (a.0 - nx, a.1 - ny),
    ];
    s.fill(&box_, RED);
    let edge = [lerp_p(a, b, 0.0), lerp_p(a, b, 0.34)];
    s.line(
        (edge[0].0 + 0.2 * nx, edge[0].1 + 0.2 * ny),
        (edge[0].0 - nx, edge[0].1 - ny),
        1.4,
        DRED,
    );
    s.ink();
}

/// A glove round something that goes along `th` (radians on the picture): the back of the hand with four fingers.
pub(super) fn grip(s: &mut Stamp, c: P2, r: f64, th: f64) {
    if r < 2.0 {
        return;
    }
    let q = turned(c, th);
    let at = |x: f64, y: f64| q(x * r, y * r);
    let hand: Vec<P2> = [
        (-1.0, -0.6),
        (-0.7, -0.95),
        (0.7, -0.95),
        (1.0, -0.6),
        (1.0, 0.6),
        (0.7, 0.95),
        (-0.7, 0.95),
        (-1.0, 0.6),
    ]
    .iter()
    .map(|&(x, y)| at(x, y))
    .collect();
    s.fill(&hand, WHITE);
    let low: Vec<P2> = [(-1.3, 0.45), (1.3, 0.45), (1.3, 1.3), (-1.3, 1.3)]
        .iter()
        .map(|&(x, y)| (c.0 + x * r, c.1 + y * r))
        .collect();
    s.tint(&low, LILAC);
    for x in [-0.45, 0.02, 0.48] {
        s.line(at(x, -0.8), at(x, 0.25), 1.2, SEAM);
    }
    s.ink();
}

// ------------------------------------------------------------------ the honours

/// A ball on the picture that is honoured: its middle, its radius across and down, how far its head leans (radians).
#[derive(Clone, Copy, Debug)]
pub(super) struct Head {
    pub(super) c: P2,
    pub(super) rx: f64,
    pub(super) ry: f64,
    pub(super) th: f64,
}

impl Head {
    /// The place `x` radii to the right and `y` radii down from its middle.
    fn at(&self, x: f64, y: f64) -> P2 {
        turned(self.c, self.th)(x * self.rx, y * self.ry)
    }
}

/// The crimson and gold sash over its shoulder.
pub(super) fn sash(s: &mut Stamp, h: &Head) {
    let at = |u: f64| {
        let x = lerp(-0.72, 0.62, u);
        let y = lerp(-0.52, 0.74, u) + 0.2 * dmath::sin(PI * u);
        h.at(x, y)
    };
    for (w, col) in [(9.0, GOLD), (5.0, RED)] {
        for i in 0..10 {
            s.line(at(f64::from(i) / 10.0), at(f64::from(i + 1) / 10.0), w, col);
        }
    }
    s.ink();
}

/// Medal `i` of the row, new for `age` seconds.
pub(super) fn medal(s: &mut Stamp, h: &Head, i: usize, age: f64, swing: f64) {
    // the first where a sash would end, the next ones along the rim to the left
    const PLACES: [(f64, f64); 5] = [(0.62, 0.62), (0.2, 0.86), (-0.24, 0.86), (-0.64, 0.6), (0.88, 0.22)];
    let (x, y) = PLACES[i % PLACES.len()];
    let p = h.at(x, y);
    let k = 1.0 + 0.7 * (1.0 - ss(0.0, 0.18, age));
    let th = swing + 0.5 * dmath::exp(-3.0 * age) * dmath::sin(16.0 * age);
    let q = turned(p, th);
    let at = |x: f64, y: f64| q(x * k, y * k);
    s.fill(&[at(-5.0, -4.0), at(5.0, -4.0), at(2.4, 6.0), at(-2.4, 6.0)], RED);
    s.tint(&[at(-1.2, -4.0), at(1.2, -4.0), at(1.2, 6.0), at(-1.2, 6.0)], WHITE);
    s.ink();
    let c = at(0.0, 9.6);
    s.oval(c, 5.6 * k, 5.6 * k, GOLD);
    s.ink();
    s.oval((c.0 + 0.4, c.1 + 0.4), 3.4 * k, 3.4 * k, BRASS);
    s.oval((c.0 - 0.3, c.1 - 0.3), 2.7 * k, 2.7 * k, GLINT);
    s.bare();
}

/// A knight's helmet on its head, its visor `open` (0: shut).
pub(super) fn helmet(s: &mut Stamp, h: &Head, open: f64) {
    let at = |x: f64, y: f64| h.at(x, y);
    // the crest
    let crest: Vec<P2> = [
        (-0.05, -1.12),
        (-0.2, -1.52),
        (0.02, -1.42),
        (0.16, -1.62),
        (0.14, -1.36),
        (0.34, -1.44),
        (0.2, -1.1),
    ]
    .iter()
    .map(|&(x, y)| at(x, y))
    .collect();
    s.fill(&crest, RUBY);
    s.ink();
    let dome = |a: f64, b: f64, r: f64| -> Vec<P2> {
        (0..=16)
            .map(|i| {
                let q = lerp(a, b, f64::from(i) / 16.0);
                at(r * dmath::cos(q), 0.02 + 1.2 * r / 1.05 * dmath::sin(q))
            })
            .collect()
    };
    let mut bowl = dome(PI, TAU, 1.05);
    bowl.extend([at(1.05, 0.12), at(-1.05, 0.12)]);
    s.fill(&bowl, STEEL);
    let mut dark = dome(1.62 * PI, TAU, 1.08);
    dark.extend([at(1.08, 0.2), at(0.42, 0.2)]);
    s.tint(&dark, DSTEEL);
    s.line(at(-0.62, -0.78), at(-0.8, -0.42), 2.2, [255.0; 3]);
    s.line(at(0.0, -1.14), at(0.0, -0.3), 1.2, [120.0, 130.0, 166.0]);
    s.ink();
    // the visor, a band with slits that swings up
    let y = lerp(-0.36, -0.98, open);
    let tall = lerp(0.5, 0.3, open);
    let visor: Vec<P2> = [
        (-1.1, y),
        (1.1, y),
        (1.12, y + tall),
        (0.0, y + tall + 0.1),
        (-1.12, y + tall),
    ]
    .iter()
    .map(|&(x, y)| at(x, y))
    .collect();
    s.fill(&visor, [178.0, 192.0, 218.0]);
    for i in -3..=3 {
        let x = 0.26 * f64::from(i);
        s.line(at(x, y + 0.14), at(x, y + tall - 0.1), 2.6, INK);
    }
    s.ink();
    for x in [-1.06, 1.06] {
        s.oval(at(x, -0.1), 2.6, 2.6, GOLD);
    }
    s.ink();
}

/// The crown as somebody wears it: the middle of its foot at `c`, half its width `w`, its height `h` (pixels), turned by `th`.
pub(super) fn crown(s: &mut Stamp, c: P2, w: f64, h: f64, th: f64) {
    if w < 2.0 {
        return;
    }
    let q = turned(c, th);
    let at = |x: f64, y: f64| q(x * w, y * h);
    // the far side and the velvet in it
    for x in [-0.52, 0.52] {
        s.fill(
            &[at(x - 0.28, -0.5), at(x, -1.0), at(x + 0.28, -0.5)],
            [196.0, 112.0, 20.0],
        );
    }
    s.ink();
    let velvet = |cx: f64, cy: f64, rx: f64, ry: f64| -> Vec<P2> {
        (0..20)
            .map(|i| {
                let a = TAU * f64::from(i) / 20.0;
                at(cx + rx * dmath::cos(a), cy + ry * dmath::sin(a))
            })
            .collect()
    };
    s.fill(&velvet(0.0, -0.5, 0.86, 0.42), [156.0, 14.0, 40.0]);
    s.tint(&velvet(-0.25, -0.7, 0.32, 0.16), [200.0, 34.0, 62.0]);
    s.ink();
    const FRONT: [P2; 11] = [
        (-1.0, 0.0),
        (-1.16, -0.86),
        (-0.62, -0.44),
        (-0.56, -0.80),
        (-0.28, -0.38),
        (0.0, -1.0),
        (0.28, -0.38),
        (0.56, -0.80),
        (0.62, -0.44),
        (1.16, -0.86),
        (1.0, 0.0),
    ];
    let mut front: Vec<P2> = FRONT.iter().map(|&(x, y)| at(x, y)).collect();
    front.extend([at(0.5, 0.12), at(0.0, 0.16), at(-0.5, 0.12)]);
    s.fill(&front, GOLD);
    s.tint(
        &[
            at(0.45, 0.1),
            at(0.52, -0.5),
            at(0.62, -0.44),
            at(1.16, -0.86),
            at(1.0, 0.0),
        ],
        BRASS,
    );
    s.tint(
        &[at(-0.86, 0.0), at(-0.98, -0.62), at(-0.72, -0.4), at(-0.66, 0.02)],
        GLINT,
    );
    s.ink();
    // the fur
    let row: Vec<P2> = (0..=10)
        .map(|i| {
            let x = f64::from(i) / 5.0 - 1.0;
            at(x, 0.15 * (1.0 - x * x))
        })
        .collect();
    let wide = (0.19 * h).clamp(2.4, 8.0);
    for r in row.windows(2) {
        s.line(r[0], r[1], wide, WHITE);
    }
    s.ink();
    for i in [1, 3, 5, 7, 9] {
        let p = row[i];
        s.line(
            (p.0, p.1 - 0.18 * wide),
            (p.0, p.1 + 0.18 * wide),
            (0.3 * wide).max(1.2),
            [50.0, 36.0, 60.0],
        );
    }
    s.bare();
    let r = (0.14 * w).clamp(1.6, 5.5);
    for (x, y) in [
        (-1.16, -0.92),
        (-0.56, -0.88),
        (0.0, -1.08),
        (0.56, -0.88),
        (1.16, -0.92),
    ] {
        let p = at(x, y);
        s.oval(p, r, r, PEARL);
        s.ink();
        s.oval((p.0 - 0.3 * r, p.1 - 0.3 * r), 0.4 * r, 0.4 * r, [255.0; 3]);
        s.bare();
    }
    for (x, col) in [(-0.5, RUBY), (0.0, SAPPHIRE), (0.5, RUBY)] {
        let (u, v) = (0.14, 0.15);
        let y = -0.18;
        s.fill(&[at(x - u, y), at(x, y - v), at(x + u, y), at(x, y + v)], col);
        if w > 16.0 {
            s.ink();
        } else {
            s.bare();
        }
    }
}

// ------------------------------------------------------------------ the king

/// The little king on his way: his feet on the floor at `c`, `k` times his size, `step` how far his step is (radians), whether
/// he has his crown on; whether his arms are up.
pub(super) fn king(s: &mut Stamp, c: P2, k: f64, step: f64, crowned: bool, reaches: f64) {
    let hop = 1.6 * dmath::sin(step).abs();
    let sway = 0.09 * dmath::cos(step);
    let q = turned((c.0, c.1 - hop * k), sway);
    let at = |x: f64, y: f64| q(x * k, y * k);
    let skin = [244.0, 196.0, 158.0];
    for (i, x) in [-3.6, 3.6].into_iter().enumerate() {
        let up = 1.8 * dmath::sin(step + PI * i as f64).max(0.0);
        s.oval(at(x, 0.6 - up), 3.0 * k, 1.9 * k, [104.0, 58.0, 44.0]);
    }
    s.ink();
    // his arms, his robe
    for x in [-1.0, 1.0] {
        let hand = at(x * lerp(9.4, 6.4, reaches), lerp(-7.0, -24.0, reaches));
        s.line(at(x * 5.0, -11.0), hand, 3.6 * k, ROBE);
        s.ink();
        s.oval(hand, 2.0 * k, 2.0 * k, skin);
        s.ink();
    }
    s.fill(&[at(-4.6, -14.0), at(4.6, -14.0), at(8.6, -1.0), at(-8.6, -1.0)], ROBE);
    s.tint(
        &[at(1.5, -14.0), at(5.0, -14.0), at(9.0, -1.0), at(4.5, -1.0)],
        [88.0, 48.0, 150.0],
    );
    s.tint(&[at(-8.8, -3.2), at(8.8, -3.2), at(8.8, -0.6), at(-8.8, -0.6)], WHITE);
    s.tint(&[at(-1.3, -14.0), at(1.3, -14.0), at(1.3, -1.0), at(-1.3, -1.0)], WHITE);
    s.ink();
    s.fill(
        &[at(-6.0, -15.4), at(6.0, -15.4), at(5.4, -11.6), at(-5.4, -11.6)],
        WHITE,
    );
    s.ink();
    // his head, bald, with a white beard
    s.oval(at(0.0, -18.0), 5.6 * k, 5.4 * k, skin);
    s.ink();
    s.oval(at(0.0, -14.8), 4.0 * k, 2.6 * k, [255.0; 3]);
    s.bare();
    for x in [-2.0, 2.0] {
        let p = at(x, -18.6);
        s.oval(p, (0.8 * k).max(0.8), (1.0 * k).max(0.9), INK);
    }
    s.oval(at(0.0, -16.9), 1.3 * k, 1.0 * k, [230.0, 150.0, 130.0]);
    s.bare();
    if crowned {
        crown(s, at(0.0, -21.0), 6.2 * k, 8.4 * k, sway);
    } else {
        // the light on his bald head
        s.oval(at(-1.8, -21.2), 1.5 * k, 1.0 * k, [255.0; 3]);
        s.bare();
    }
}

/// Two little feet under a crown that is far too big, and the crown: its foot's middle over the floor at `c`; `w` half its width;
/// `step` as the king's; `out` how far the feet have come out (0 to 1).
pub(super) fn walks(s: &mut Stamp, c: P2, w: f64, h: f64, step: f64, out: f64) {
    let k = w / 27.0;
    let long = 9.0 * k * out;
    let sway = 0.1 * dmath::cos(step);
    let hop = 2.2 * k * dmath::sin(step).abs();
    if out > 0.02 {
        for (i, x) in [-8.0, 8.0].into_iter().enumerate() {
            let up = 4.0 * k * dmath::sin(step + PI * i as f64).max(0.0) * out;
            let foot = (c.0 + x * k, c.1 - up);
            s.line(
                (foot.0, c.1 - long - 5.0 * k),
                (foot.0, foot.1 - 2.0 * k),
                5.0 * k,
                WHITE,
            );
            s.ink();
            s.oval((foot.0 - 0.6 * k, foot.1), 5.6 * k, 3.4 * k, [110.0, 60.0, 44.0]);
            s.ink();
        }
    }
    let foot = polar((c.0, c.1 - long - 0.12 * h - hop), 0.0, 0.0);
    crown(s, foot, w, h, sway);
}

/// A music note, `k` times its size, its head at `c`.
pub(super) fn note(s: &mut Stamp, c: P2, k: f64, lean: f64, col: V3) {
    let q = turned(c, lean);
    let at = |x: f64, y: f64| q(x * k, y * k);
    s.oval(c, 3.6 * k, 2.8 * k, col);
    s.line(at(3.0, -0.6), at(3.0, -11.0), (1.7 * k).max(1.2), col);
    s.fill(
        &[
            at(2.4, -11.6),
            at(7.6, -8.0),
            at(7.8, -4.6),
            at(5.6, -7.0),
            at(2.6, -7.6),
        ],
        col,
    );
    s.ink();
}

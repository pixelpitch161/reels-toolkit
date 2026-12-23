//! What the second ELECTRIC draws again and again: lightning as a folded plank, the black crack that threatens with it, scorch
//! marks, planks, the torn burst of a thunder and the fuse.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;

use super::ink::{DARK, Dice, INK, Mask, NEON, P2, PALE, Pen, WARM, WHITE, polar};

/// How flat a circle on the floor looks.
pub(super) const FLAT: f64 = 0.86;

/// The two edges of a band of the widths `w` along the points, its bends mitred.
fn ribbon(pts: &[P2], w: &[f64]) -> (Vec<P2>, Vec<P2>) {
    let unit = |a: P2, b: P2| {
        let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-9);
        ((b.0 - a.0) / l, (b.1 - a.1) / l)
    };
    let n = pts.len();
    let (mut left, mut right) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        let before = (i > 0).then(|| unit(pts[i - 1], pts[i]));
        let after = (i + 1 < n).then(|| unit(pts[i], pts[i + 1]));
        let (d, k) = match (before, after) {
            (Some(a), Some(b)) => {
                let s = (a.0 + b.0, a.1 + b.1);
                let q = dmath::hypot(s.0, s.1);
                if q < 1e-3 {
                    (a, 1.0)
                } else {
                    let m = (s.0 / q, s.1 / q);
                    (m, (1.0 / (m.0 * a.0 + m.1 * a.1).max(0.2)).min(1.9))
                }
            }
            (Some(d), None) | (None, Some(d)) => (d, 1.0),
            (None, None) => ((0.0, 1.0), 1.0),
        };
        let r = 0.5 * w[i.min(w.len() - 1)] * k;
        left.push((pts[i].0 - d.1 * r, pts[i].1 + d.0 * r));
        right.push((pts[i].0 + d.1 * r, pts[i].1 - d.0 * r));
    }
    (left, right)
}

/// One limb of a bolt: its points, its widths.
pub(super) type Limb = (Vec<P2>, Vec<f64>);

/// Lightning: a plank folded at every bend. The faces alternate, one lit (pale with a neon strip), one in the shade (neon with
/// a dark strip), and the strip lies on the lower right. `start` 1 begins with the shaded face.
pub(super) fn bolt(pen: &mut Pen<'_>, pts: &[P2], w: &[f64], branches: &[Limb], start: usize) {
    bolt_ink(pen, pts, w, branches, start, 2);
}

/// And with ink `ink` pixels wide.
pub(super) fn bolt_ink(pen: &mut Pen<'_>, pts: &[P2], w: &[f64], branches: &[Limb], start: usize, ink: i64) {
    if pts.len() < 2 {
        return;
    }
    const STRIP: f64 = 0.34;
    let mut all: Vec<Vec<P2>> = Vec::new();
    let mut faces: Vec<(Vec<P2>, bool)> = Vec::new();
    let main = (pts.to_vec(), w.to_vec());
    for (p, w) in branches.iter().chain(std::iter::once(&main)) {
        let (l, r) = ribbon(p, w);
        for i in 0..p.len() - 1 {
            all.push(vec![l[i], r[i], r[i + 1], l[i + 1]]);
            // the strip is on the side that looks to the lower right
            let side = (l[i].0 - r[i].0) * 0.8 + (l[i].1 - r[i].1) * 0.6 > 0.0;
            let (a, b) = if side { (&l, &r) } else { (&r, &l) };
            let to = |j: usize| {
                (
                    a[j].0 + (b[j].0 - a[j].0) * STRIP,
                    a[j].1 + (b[j].1 - a[j].1) * STRIP,
                )
            };
            faces.push((vec![a[i], a[i + 1], to(i + 1), to(i)], (i + start) % 2 == 0));
        }
    }
    let m = Mask::polys(&all, 0.42);
    pen.ink(&m, ink);
    pen.put(&m, NEON);
    for (q, (strip, lit)) in all.iter().zip(&faces) {
        let face = Mask::polys(std::slice::from_ref(q), 0.42);
        let strip = Mask::poly(strip).and(&face);
        pen.put(&face, if *lit { PALE } else { NEON });
        pen.put(&strip, if *lit { NEON } else { DARK });
    }
}

/// The bends of a bolt from `a` to `b`: long strokes forward, short cuts back, `n` folds, `amp` pixels to each side.
pub(super) fn zig(a: P2, b: P2, n: usize, amp: f64, seed: u64, first: f64) -> Vec<P2> {
    let mut dice = Dice::new(seed);
    let l = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1e-9);
    let (u, v) = (((b.0 - a.0) / l, (b.1 - a.1) / l), (-(b.1 - a.1) / l, (b.0 - a.0) / l));
    let mut out = vec![a];
    let mut side = first;
    for i in 1..n {
        let t = (i as f64 + if i % 2 == 1 { 0.32 } else { -0.18 }) / n as f64;
        let s = amp * side * dice.from(0.75, 1.25);
        out.push((a.0 + u.0 * l * t + v.0 * s, a.1 + u.1 * l * t + v.1 * s));
        side = -side;
    }
    out.push(b);
    out
}

/// `n` widths from `a` to `b`.
pub(super) fn taper(n: usize, a: f64, b: f64) -> Vec<f64> {
    (0..n).map(|i| a + (b - a) * i as f64 / (n.max(2) - 1) as f64).collect()
}

/// The first `u` (0 to 1) of a bent line's length, and its widths.
pub(super) fn part(pts: &[P2], w: &[f64], u: f64) -> Limb {
    let len: Vec<f64> = pts
        .windows(2)
        .map(|p| dmath::hypot(p[1].0 - p[0].0, p[1].1 - p[0].1))
        .collect();
    let mut left = len.iter().sum::<f64>() * u.clamp(0.0, 1.0);
    let mut out = (vec![pts[0]], vec![w[0]]);
    for (i, &l) in len.iter().enumerate() {
        let k = (left / l.max(1e-9)).min(1.0);
        if k <= 0.0 {
            break;
        }
        out.0.push((
            pts[i].0 + (pts[i + 1].0 - pts[i].0) * k,
            pts[i].1 + (pts[i + 1].1 - pts[i].1) * k,
        ));
        out.1.push(w[i] + (w[i + 1] - w[i]) * k);
        left -= l;
    }
    out
}

/// The threat: a black crack with a neon hairline each side.
pub(super) fn crack(pen: &mut Pen<'_>, pts: &[P2], w: &[f64]) {
    if pts.len() < 2 {
        return;
    }
    let (l, r) = ribbon(pts, w);
    let q: Vec<Vec<P2>> = (0..pts.len() - 1).map(|i| vec![l[i], r[i], r[i + 1], l[i + 1]]).collect();
    let m = Mask::polys(&q, 0.4);
    // (in the dark, where the pen has a brighter rim, two pixels of it)
    pen.put(&m.grow(if pen.rim.is_some() { 2 } else { 1 }), NEON);
    pen.put(&m, INK);
}

// ------------------------------------------------------------------ on the floor

/// One blade of a scorch mark: from the middle outward with one kink, its three widths, and whose child it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Blade {
    p: [P2; 3],
    w: [f64; 3],
    order: usize,
}

/// What lightning burns into a floor: `n` branching blades up to `r` pixels long, `w` wide at the root.
pub(super) fn fern(seed: u64, r: f64, n: usize, w: f64) -> Vec<Blade> {
    fn blade(dice: &mut Dice, out: &mut Vec<Blade>, at: P2, a: f64, l: f64, w: f64, order: usize) {
        let bent = a + dice.side() * dice.from(0.25, 0.5);
        const M: f64 = 0.55;
        let mid = polar(at, l * M, a, 1.0);
        let end = polar(mid, l * (1.0 - M), bent, 1.0);
        out.push(Blade {
            p: [at, mid, end],
            w: [w, w * 0.62, 0.9],
            order,
        });
        if order >= 2 || l <= 14.0 {
            return;
        }
        let mut side = dice.side();
        for &t in if order == 0 { &[0.3, 0.55, 0.8][..] } else { &[0.45][..] } {
            let (q, dir) = if t < M {
                (polar(at, l * t, a, 1.0), a)
            } else {
                let k = (t - M) / (1.0 - M);
                ((mid.0 + (end.0 - mid.0) * k, mid.1 + (end.1 - mid.1) * k), bent)
            };
            let l = l * dice.from(0.34, 0.5) * (1.15 - 0.5 * t);
            let turned = dir + side * dice.from(0.6, 0.9);
            blade(dice, out, q, turned, l, w * (1.0 - t) * 0.8 + 1.0, order + 1);
            side = -side;
        }
    }
    let mut dice = Dice::new(seed);
    let mut out = Vec::new();
    let a0 = dice.from(0.0, TAU);
    for i in 0..n {
        let a = a0 + i as f64 * TAU / n as f64 + dice.from(-0.2, 0.2);
        let l = r * dice.from(0.66, 1.0);
        blade(&mut dice, &mut out, (0.0, 0.0), a, l, w, 0);
    }
    out
}

fn blades(c: P2, f: &[Blade], grown: f64, thick: f64, only: impl Fn(&Blade) -> bool) -> Vec<Vec<P2>> {
    let mut out = Vec::new();
    for b in f.iter().filter(|b| only(b)) {
        let p = b.p.map(|q| (c.0 + q.0 * grown, c.1 + q.1 * grown * FLAT));
        let (l, r) = ribbon(&p, &b.w.map(|w| (w * thick).max(0.9)));
        for i in 0..2 {
            out.push(vec![l[i], r[i], r[i + 1], l[i + 1]]);
        }
    }
    out
}

/// How hot a scorch mark still is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Heat {
    White,
    Green,
    Dull,
    Cold,
}

impl Heat {
    /// `b` beats after the strike.
    pub(super) fn after(b: f64) -> Heat {
        match b {
            b if b < 0.35 => Heat::White,
            b if b < 1.2 => Heat::Green,
            b if b < 3.0 => Heat::Dull,
            _ => Heat::Cold,
        }
    }
}

/// A scorch mark, `grown` 0 to 1 of its size.
pub(super) fn scorch(pen: &mut Pen<'_>, c: P2, f: &[Blade], heat: Heat, grown: f64) {
    let m = Mask::polys(&blades(c, f, grown, 1.0, |_| true), 0.3);
    let core = Mask::polys(&blades(c, f, grown, 0.42, |b| b.order <= 1), 0.42).and(&m);
    let burnt = m.grow(if heat == Heat::White { 2 } else { 1 });
    if pen.edge {
        pen.put(&burnt, [6.0, 26.0, 30.0]);
    } else {
        pen.mul(&burnt, [0.34, 0.28, 0.40]);
    }
    let (out, inner): (Option<V3>, Option<V3>) = match heat {
        Heat::White => (Some(NEON), Some(PALE)),
        Heat::Green => (Some(DARK), Some(NEON)),
        Heat::Dull => (pen.edge.then_some([14.0, 84.0, 62.0]), Some(DARK)),
        Heat::Cold => (None, pen.edge.then_some([20.0, 104.0, 76.0])),
    };
    if let Some(col) = out {
        pen.put(&m, col);
    }
    if let Some(col) = inner {
        pen.put(&core, col);
    }
}

/// The black cracks on the floor that say how far a blast will reach (`r` pixels).
pub(super) fn floor_cracks(pen: &mut Pen<'_>, c: P2, r: f64, seed: u64) {
    if r < 4.0 {
        return;
    }
    let f = fern(seed, r, 7, (0.13 * r).max(4.0));
    let m = Mask::polys(&blades(c, &f, 1.0, 1.0, |b| b.order <= 1), 0.35);
    if pen.edge {
        pen.put(&m.grow(1), [20.0, 104.0, 76.0]);
        pen.put(&m, [4.0, 4.0, 12.0]);
    } else {
        pen.mul(&m, [0.30, 0.26, 0.40]);
    }
}

/// A piece of a bolt that has done its work, `l` pixels long, `w` wide.
pub(super) fn plank(pen: &mut Pen<'_>, c: P2, th: f64, l: f64, w: f64, face: usize) {
    if l < 2.0 {
        return;
    }
    let (dx, dy) = (0.5 * l * dmath::cos(th), 0.5 * l * dmath::sin(th));
    bolt(pen, &[(c.0 - dx, c.1 - dy), (c.0 + dx, c.1 + dy)], &[w, w], &[], face);
}

// ------------------------------------------------------------------ the thunder

/// The corners of a torn burst: a few big shards, long and short, wide and narrow, never evenly spaced (even teeth look like a
/// flower).
fn torn(c: P2, r: f64, n: usize, seed: u64) -> Vec<P2> {
    let mut dice = Dice::new(seed);
    let a0 = dice.one();
    let wide: Vec<f64> = (0..n).map(|_| dice.from(0.55, 1.6)).collect();
    let k = TAU / wide.iter().sum::<f64>();
    let mut a = a0;
    let mut out = Vec::with_capacity(2 * n);
    for w in wide {
        let far = r * [0.80, 0.92, 1.0, 1.18, 1.34][(dice.one() * 4.999) as usize];
        out.push(polar(c, far, a, FLAT));
        a += w * k / 2.0;
        let near = r * (1.0 - 0.36 * dice.from(0.75, 1.1));
        out.push(polar(c, near, a + dice.from(-0.06, 0.06), FLAT));
        a += w * k / 2.0;
    }
    out
}

/// The burst: two hard steps and ink, neon outside, pale inside, a dark side only on the lower right.
pub(super) fn blast(pen: &mut Pen<'_>, c: P2, r: f64, seed: u64) {
    if r < 3.0 {
        return;
    }
    let p = torn(c, r, 11, seed);
    let m = Mask::poly(&p);
    pen.ink(&m, 3);
    pen.put(&m, NEON);
    pen.put(&m.rim(-4, -4), DARK);
    let inner: Vec<P2> = p
        .iter()
        .map(|q| (c.0 + (q.0 - c.0) * 0.8, c.1 + (q.1 - c.1) * 0.8))
        .collect();
    pen.put(&Mask::poly(&inner), PALE);
}

/// A small spitting star, long and short teeth: ink, `col`, `heart`.
#[allow(clippy::too_many_arguments)]
pub(super) fn star(pen: &mut Pen<'_>, c: P2, r: f64, n: usize, seed: u64, inner: f64, col: V3, heart: V3) {
    if r < 1.5 {
        return;
    }
    let mut dice = Dice::new(seed);
    let turn = dice.from(0.0, 0.5);
    let p: Vec<P2> = (0..2 * n)
        .map(|i| {
            let a = turn + i as f64 * PI / n as f64 + dice.from(-0.14, 0.14);
            polar(c, r * if i % 2 == 0 { dice.from(0.72, 1.15) } else { inner }, a, 1.0)
        })
        .collect();
    let m = Mask::poly(&p);
    pen.ink(&m, if r > 7.0 { 2 } else { 1 });
    pen.put(&m, col);
    let k: Vec<P2> = p
        .iter()
        .map(|q| (c.0 + (q.0 - c.0) * 0.55, c.1 + (q.1 - c.1) * 0.55))
        .collect();
    pen.put(&Mask::poly(&k), heart);
}

/// The spark that burns a fuse down, `r` pixels, with its crumbs; it spits another way every `seed`.
pub(super) fn spark(pen: &mut Pen<'_>, c: P2, r: f64, seed: u64) {
    let mut dice = Dice::new(seed.wrapping_add(7));
    for i in 0..7 {
        let a = dice.from(-2.9, -0.2);
        let q = polar(c, r * dice.from(1.2, 2.1), a, 1.0);
        let m = Mask::ell(q, [1.3, 1.8, 2.3][i % 3], [1.3, 1.8, 2.3][i % 3]);
        pen.ink(&m, 1);
        pen.put(&m, if i % 2 == 1 { WARM } else { PALE });
    }
    star(pen, c, r, 6, seed, 0.45, WARM, WHITE);
}

/// The bends of an upright bolt with its point at `foot`, from its top down: `folds` of them (the last one may be a part of
/// one), each `high` pixels, leaning by `lean` pixels a fold.
pub(super) fn fuse_line(foot: P2, folds: f64, high: f64, amp: f64, lean: f64) -> Vec<P2> {
    let mut up = vec![foot];
    let n = folds.ceil().max(0.0) as usize;
    let at = |i: usize| -> P2 {
        // (the foot is a point; every fold keeps its own bend while those above it burn away)
        let i_ = i as f64;
        let side = if i % 2 == 1 { 1.0 } else { -1.0 };
        let dy = if i == 0 {
            0.0
        } else if i % 2 == 0 {
            0.28 * high
        } else {
            -0.1 * high
        };
        (
            foot.0 + if i == 0 { 0.0 } else { side * amp } + lean * i_,
            foot.1 - high * i_ + dy,
        )
    };
    for i in 1..=n {
        let u = (folds - (i - 1) as f64).clamp(0.0, 1.0);
        let (a, b) = (at(i - 1), at(i));
        up.push((a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u));
    }
    up.reverse();
    up
}

/// The bolt standing on its point as a fuse; its burning end.
pub(super) fn fuse(pen: &mut Pen<'_>, foot: P2, folds: f64, wide: f64, lean: f64) -> P2 {
    if folds < 0.06 {
        return foot;
    }
    let high = 1.32 * wide;
    let p = fuse_line(foot, folds, high, 0.62 * wide, lean);
    let mut w = vec![wide; p.len()];
    if let Some(l) = w.last_mut() {
        *l = 0.35 * wide;
    }
    // (the lowest fold keeps its colour)
    let start = (p.len() - 1) % 2;
    bolt(pen, &p, &w, &[], start);
    p[0]
}

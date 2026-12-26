//! The crisp marks of MAGIC BELLS ([`super::bells`]): what a stamp strikes off the floor, the enemy's sweat, and everything the
//! kick leaves for the eye: the swing of the shoe, the star, the strokes along its way, the streaks and the scuffed canvas.

use bf_core::dmath;
use bf_picture::camera::V3;

use super::steel::{CREAM, INK, P2, Pen, WHITE, mix, ramp, rnd};

const GOLD: V3 = [255.0, 214.0, 92.0];
/// The light of the hot soles ([`super::bells`]), and hotter.
pub(super) const HOT: V3 = [255.0, 118.0, 26.0];
const HOTTER: V3 = [255.0, 226.0, 128.0];
/// The shoes' leather.
const CRIMSON: V3 = [206.0, 40.0, 56.0];

/// A point `r` from `c` along the way `w`, and `s` to its side.
fn off(c: P2, w: P2, r: f64, s: f64) -> P2 {
    (c.0 + w.0 * r - w.1 * s, c.1 + w.1 * r + w.0 * s)
}

/// A stroke that begins at `a`, `fat` wide, and runs out to nothing at `b`, with a dark edge.
fn wedge(pen: &mut Pen<'_>, a: P2, b: P2, fat: f64, col: V3) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = (dx * dx + dy * dy).sqrt();
    if n < 1.0 {
        return;
    }
    let w = (dx / n, dy / n);
    let h = fat / 2.0;
    let shape = [
        off(a, w, 0.0, -0.6 * h),
        off(a, w, 0.2 * n, -h),
        b,
        off(a, w, 0.2 * n, h),
        off(a, w, 0.0, 0.6 * h),
    ];
    pen.inked(&shape, col);
}

// ------------------------------------------------------------------ the stamps

/// Short strokes off the sole, and sparks off the heel, of a stamp `age` seconds old at `c`; its toe points to `side`. The hotter
/// (`hot`, 0 to 1), the more sparks, and the further they fly.
pub(super) fn stamp(pen: &mut Pen<'_>, c: P2, side: f64, age: f64, hot: f64, seed: u64) {
    if age < 0.13 {
        let u = age / 0.13;
        for (j, (dx, dy)) in [(-10.0, 5.0), (3.0, 9.0), (19.0, 10.0), (35.0, 9.0), (50.0, 4.0)]
            .into_iter()
            .enumerate()
        {
            let (x, y) = (dx - 20.0, dy);
            let n = dmath::hypot(x, 2.0 * y).max(1.0);
            let way = (x / n, 2.0 * y / n);
            let at = |r: f64| (c.0 + side * (dx + way.0 * r), c.1 + dy + way.1 * r - 3.0);
            let (r0, r1) = (1.0 + 6.0 * u, 5.0 + 6.0 * u + if j % 2 == 0 { 2.0 } else { 0.0 });
            pen.line(at(r0), at(r1), 3.0, INK, 1.0);
            pen.line(at(r0), at(r1), 1.4, CREAM, 1.0);
        }
    }
    // the sparks go backward off the heel, a few off the toe
    let wild = ramp(0.45, 0.9, hot);
    for j in 0..8 + (14.0 * wild) as u64 {
        let life = 0.17 + (0.17 + 0.14 * wild) * rnd(seed, j);
        if age >= life {
            continue;
        }
        let (from, way) = if j % 4 < 3 { (-2.0, -1.0) } else { (42.0, 0.8) };
        let vx = side * way * (70.0 + (120.0 + 70.0 * wild) * rnd(seed + 1, j));
        let vy = -(35.0 + (120.0 + 60.0 * wild) * rnd(seed + 2, j));
        let at = |x: f64| -> P2 { (c.0 + side * from + vx * x, c.1 - 3.0 + vy * x + 420.0 * x * x) };
        let (a, b) = (at((age - 0.04).max(0.0)), at(age));
        let hue = mix(CREAM, HOT, hot * age / life);
        pen.line(a, b, 3.0, INK, 1.0);
        pen.line(a, b, 1.6, hue, 1.0);
        pen.dot(b.0 as i64, b.1 as i64, WHITE, 1.0);
    }
}

/// Drops of sweat that fly off the rim (`r` from its middle `c`) of a ball `age` seconds after it was shaken: `n` of them.
pub(super) fn sweat(pen: &mut Pen<'_>, c: P2, r: f64, age: f64, n: u64, seed: u64) {
    const WATER: V3 = [142.0, 214.0, 255.0];
    for j in 0..n {
        let life = 0.26 + 0.12 * rnd(seed, j);
        if !(0.0..life).contains(&age) {
            continue;
        }
        // to both sides, off its upper half
        let up = 0.25 + 0.8 * rnd(seed + 1, j);
        let way = (if j % 2 == 0 { 1.0 } else { -1.0 } * dmath::cos(up), -dmath::sin(up));
        let v = 90.0 + 70.0 * rnd(seed + 2, j);
        let at = |x: f64| -> P2 { (c.0 + way.0 * (r + v * x), c.1 + way.1 * (r + v * x) + 300.0 * x * x) };
        let (q, tail) = (at(age), at((age - 0.045).max(-0.02)));
        pen.line(q, tail, 3.2, INK, 1.0);
        pen.oval(q, 2.9, 2.9, INK, 1.0);
        pen.line(q, tail, 1.3, WATER, 1.0);
        pen.oval(q, 1.8, 1.8, WATER, 1.0);
        pen.dot(q.0 as i64, q.1 as i64 - 1, WHITE, 1.0);
    }
}

/// Strokes that fly out over the floor from under a ball of radius `r` that has come down hard, `u` of their life old.
pub(super) fn burst(pen: &mut Pen<'_>, c: P2, r: f64, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let out = 1.0 - (1.0 - u) * (1.0 - u);
    for j in 0..12 {
        let a = dmath::TAU * (f64::from(j) + 0.5) / 12.0;
        let (x, y) = (dmath::cos(a), 0.6 * dmath::sin(a));
        let long = if j % 2 == 0 { 11.0 } else { 6.0 } * (1.0 - 0.7 * u);
        let near = r * 0.95 + 16.0 * out;
        let at = |q: f64| (c.0 + x * q, c.1 + y * q);
        pen.line(at(near), at(near + long), 3.4, INK, 1.0);
        pen.line(at(near), at(near + long), 1.6, CREAM, 1.0);
    }
}

// ------------------------------------------------------------------ the kick

/// The star where the toe meets the enemy, its spikes longest across the way `w` of the kick, `r` to the longest; `turn` tilts it.
pub(super) fn star(pen: &mut Pen<'_>, c: P2, w: P2, r: f64, turn: f64) {
    const SPIKES: usize = 9;
    const LONG: [f64; SPIKES] = [0.8, 1.0, 0.72, 0.95, 0.66, 0.9, 0.7, 1.0, 0.78];
    let shape = |r: f64, fat: f64| -> Vec<P2> {
        (0..2 * SPIKES)
            .map(|i| {
                let a = turn + dmath::PI * i as f64 / SPIKES as f64;
                let far = if i % 2 == 0 { r * LONG[i / 2] } else { r * fat };
                off(c, w, 0.78 * far * dmath::cos(a), far * dmath::sin(a))
            })
            .collect()
    };
    pen.path(&shape(r, 0.42), true, 4.0, INK, 1.0);
    pen.poly(&shape(r, 0.42), HOT, 1.0);
    pen.poly(&shape(0.84 * r, 0.4), GOLD, 1.0);
    pen.poly(&shape(0.62 * r, 0.42), WHITE, 1.0);
}

/// Thick short strokes past the far side of a ball of radius `r` round `c`, along the way `w` it is struck; `u` of their life old.
pub(super) fn strokes(pen: &mut Pen<'_>, c: P2, w: P2, r: f64, u: f64) {
    /// How far from the way each points, how long and how thick it is.
    const FAN: [(f64, f64, f64); 5] = [
        (-0.72, 13.0, 5.0),
        (-0.36, 20.0, 6.5),
        (0.0, 26.0, 7.5),
        (0.36, 20.0, 6.5),
        (0.72, 13.0, 5.0),
    ];
    for (a, long, fat) in FAN {
        let (cs, sn) = (dmath::cos(a), dmath::sin(a));
        let way = (w.0 * cs - w.1 * sn, w.1 * cs + w.0 * sn);
        let near = r + 5.0 + 9.0 * u;
        let long = long * (1.0 - 0.5 * u);
        wedge(
            pen,
            off(c, way, near, 0.0),
            off(c, way, near + long, 0.0),
            fat * (1.0 - 0.3 * u),
            CREAM,
        );
    }
}

/// What the eye sees of a shoe that is quicker than it: from its back, along `edge` (its sole and its cuff at each moment, the
/// latest first), to nothing. Its hot sole is the bright side of it.
pub(super) fn sweep(pen: &mut Pen<'_>, edge: &[(P2, P2)]) {
    let n = edge.len();
    if n < 3 {
        return;
    }
    let blade = |from: f64, to: f64| -> Vec<P2> {
        let at = |i: usize, g: f64| {
            let thin = 1.0 - i as f64 / (n - 1) as f64;
            let ((a, b), m) = (edge[i], 0.4 + (g - 0.4) * thin);
            (a.0 + (b.0 - a.0) * m, a.1 + (b.1 - a.1) * m)
        };
        (0..n)
            .map(|i| at(i, from))
            .chain((0..n).rev().map(|i| at(i, to)))
            .collect()
    };
    let whole = blade(0.0, 1.0);
    pen.path(&whole, true, 3.0, INK, 1.0);
    pen.poly(&whole, CRIMSON, 1.0);
    pen.poly(&blade(0.0, 0.5), HOT, 1.0);
    pen.poly(&blade(0.0, 0.26), HOTTER, 1.0);
}

/// Streaks behind a ball of radius `r` at `c` that has come from `from`.
pub(super) fn streaks(pen: &mut Pen<'_>, c: P2, from: P2, r: f64) {
    /// How far to the side each is, and how long, against the way it has come.
    const EACH: [(f64, f64, f64); 5] = [
        (-0.86, 0.7, 3.4),
        (-0.46, 1.1, 5.0),
        (0.02, 0.85, 4.2),
        (0.5, 1.15, 5.0),
        (0.88, 0.65, 3.4),
    ];
    let (dx, dy) = (from.0 - c.0, from.1 - c.1);
    let far = (dx * dx + dy * dy).sqrt();
    if far < 5.0 {
        return;
    }
    let w = (dx / far, dy / far);
    for (s, long, fat) in EACH {
        let near = r * (1.0 - s * s).max(0.0).sqrt() + 2.0;
        wedge(
            pen,
            off(c, w, near, s * r),
            off(c, w, near + long * far, s * r),
            fat,
            CREAM,
        );
    }
}

/// A scuff in the canvas along the floor points `way`, the first `so_far` pieces of it: three rough lines `k` big, dark, but pale
/// on a dark floor (`dark`, 0 to 1); `worn` (0 to 1) of it has gone again, grain by grain.
pub(super) fn scuff(pen: &mut Pen<'_>, way: &[P2], so_far: usize, k: f64, (dark, worn): (f64, f64), seed: u64) {
    const DARK: V3 = [44.0, 26.0, 36.0];
    const PALE: V3 = [226.0, 214.0, 220.0];
    let n = way.len();
    if n < 2 || worn >= 1.0 {
        return;
    }
    let there = |x: f64, y: f64| {
        let b = bf_picture::config::BAYER[(y as usize / 2) % 4][(x as usize / 2) % 4];
        if b < worn { 0.0 } else { 1.0 }
    };
    let (body, edge) = (mix(DARK, PALE, dark), mix(PALE, DARK, dark));
    for (j, (side, fat)) in [(-6.0, 2.0), (0.5, 3.2), (6.5, 2.3)].into_iter().enumerate() {
        for i in 0..so_far.min(n - 1) {
            let (a, b) = (way[i], way[i + 1]);
            // torn: some of it is missing, more toward its ends
            let mid = (i as f64 + 0.5) / (n - 1) as f64;
            if rnd(seed + j as u64, i as u64) > 0.62 + 1.4 * mid * (1.0 - mid) {
                continue;
            }
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let m = (dx * dx + dy * dy).sqrt().max(1e-6);
            let w = (dx / m, dy / m);
            let h = fat * k * (0.35 + 2.6 * mid * (1.0 - mid)) / 2.0;
            let strip = |h: f64, low: f64| {
                [
                    off(a, w, -0.5, side * k - h),
                    off(b, w, 0.5, side * k - h),
                    off(b, w, 0.5, side * k + h),
                    off(a, w, -0.5, side * k + h),
                ]
                .map(|q| (q.0, q.1 + low))
            };
            pen.poly_by(&strip(h, 1.0), |x, y| (edge, 0.55 * there(x, y)));
            pen.poly_by(&strip(h, 0.0), |x, y| (body, 0.9 * there(x, y)));
        }
    }
}

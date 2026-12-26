//! The small sums a show is written with: easings, points and angles on the page.
//!
//! Every length is in **balls**: 1 is the radius a ball is drawn with in this frame, whatever the camera's zoom. A point
//! ([`P`]) is a page point in the same unit, x to the right and y down, so an angle grows clockwise on the screen: 0
//! points right, a quarter turn (`PI / 2`) points down.

use bf_core::dmath;

pub use bf_core::dmath::{PI, TAU, cos, sin};

/// A point of the page (or a step over it), in balls: x to the right, y down.
pub type P = (f64, f64);

/// How far `t` is from `a` to `b`, held to 0 to 1.
pub fn seg(t: f64, a: f64, b: f64) -> f64 {
    if b <= a {
        return if t < a { 0.0 } else { 1.0 };
    }
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// `u` (0 to 1) eased out: fast at first, then settling.
pub fn eo(u: f64) -> f64 {
    let v = 1.0 - u.clamp(0.0, 1.0);
    1.0 - v * v * v
}

/// `u` (0 to 1) eased in: slow at first, then rushing.
pub fn ei(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * u
}

/// `u` (0 to 1) eased at both ends.
pub fn eio(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `u` (0 to 1) eased out past its end and back: a thing that pops into place.
pub fn pop(u: f64) -> f64 {
    const S: f64 = 1.9;
    let v = u.clamp(0.0, 1.0) - 1.0;
    1.0 + v * v * ((S + 1.0) * v + S)
}

/// Up and down again as `u` goes from 0 to 1.
pub fn bump(u: f64) -> f64 {
    sin(PI * u.clamp(0.0, 1.0))
}

/// 1 at `age` 0 and gone after `life`, falling fast at first; 0 before it.
pub fn fade(age: f64, life: f64) -> f64 {
    if age < 0.0 || life <= 0.0 {
        return 0.0;
    }
    let v = 1.0 - (age / life).clamp(0.0, 1.0);
    v * v
}

/// A struck spring's swing `age` seconds after the blow, `turns` a second, dying over `life`: 0 at the blow, then to one
/// side and the other within -1 to 1.
pub fn ring(age: f64, turns: f64, life: f64) -> f64 {
    if age < 0.0 {
        return 0.0;
    }
    sin(TAU * turns * age) * fade(age, life)
}

/// `a` to `b` by `u`.
pub fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// The point `u` of the way from `p` to `q`.
pub fn along(p: P, q: P, u: f64) -> P {
    (lerp(p.0, q.0, u), lerp(p.1, q.1, u))
}

/// The point `d` from `p` at the angle `ang`.
pub fn polar(p: P, ang: f64, d: f64) -> P {
    (p.0 + cos(ang) * d, p.1 + sin(ang) * d)
}

/// The point `on` ahead of `p` at the angle `ang` and `across` to the right of that way.
pub fn off(p: P, ang: f64, on: f64, across: f64) -> P {
    let (c, s) = (cos(ang), sin(ang));
    (p.0 + c * on - s * across, p.1 + s * on + c * across)
}

/// The angle from `p` to `q`.
pub fn angle(p: P, q: P) -> f64 {
    dmath::atan2(q.1 - p.1, q.0 - p.0)
}

/// How far it is from `p` to `q`.
pub fn dist(p: P, q: P) -> f64 {
    dmath::hypot(q.0 - p.0, q.1 - p.1)
}

/// How long a step of `x` across and `y` down is: [`dist`] for what is worked out a pixel at a time, a plain root.
pub(crate) fn len(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// The angle `a` turned the short way toward `b` by `u`.
pub fn turn(a: f64, b: f64, u: f64) -> f64 {
    a + ((b - a + PI).rem_euclid(TAU) - PI) * u
}

/// The point `u` (0 to 1) of the way along the line through `pts`, and the line's angle there.
pub fn along_path(pts: &[P], u: f64) -> (P, f64) {
    let total: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let mut left = total * u.clamp(0.0, 1.0);
    for w in pts.windows(2) {
        let l = dist(w[0], w[1]);
        if left <= l && l > 0.0 {
            return (along(w[0], w[1], left / l), angle(w[0], w[1]));
        }
        left -= l;
    }
    match pts {
        [.., a, b] => (*b, angle(*a, *b)),
        [a] => (*a, 0.0),
        [] => ((0.0, 0.0), 0.0),
    }
}

/// A steady number from 0 to 1 for the thing `n` of `seed`: what chance decides in a show, the same in every frame.
pub fn rnd(seed: u64, n: u64) -> f64 {
    crate::bold::px::rnd(seed, n)
}

/// As [`rnd`], from -1 to 1.
pub fn rnd2(seed: u64, n: u64) -> f64 {
    2.0 * rnd(seed, n) - 1.0
}

/// A quadratic curve's points from `a` by way of `b` to `c`, `n` stretches.
pub fn curve(a: P, b: P, c: P, n: u32) -> Vec<P> {
    (0..=n.max(1))
        .map(|i| {
            let u = f64::from(i) / f64::from(n.max(1));
            along(along(a, b, u), along(b, c, u), u)
        })
        .collect()
}

/// A smooth line through all of `pts`, `n` stretches between each two: for what is bent by hand, a rope or a pretzel.
pub fn smooth(pts: &[P], n: u32) -> Vec<P> {
    let at = |i: i32| pts[i.clamp(0, pts.len() as i32 - 1) as usize];
    let n = n.max(1);
    let mut out = Vec::with_capacity(pts.len() * n as usize);
    for i in 0..(pts.len() as i32 - 1) {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let mid = |a: f64, b: f64, c: f64, d: f64, u: f64| {
            0.5 * (2.0 * b + u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a))))
        };
        out.extend((0..n).map(|j| {
            let u = f64::from(j) / f64::from(n);
            (mid(a.0, b.0, c.0, d.0, u), mid(a.1, b.1, c.1, d.1, u))
        }));
    }
    out.extend(pts.last());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smooth_line_goes_through_its_points() {
        let pts = [(0.0, 0.0), (1.0, 2.0), (3.0, 1.0)];
        let line = smooth(&pts, 4);
        assert_eq!(line.len(), 9);
        assert!([0, 4, 8].into_iter().zip(pts).all(|(i, p)| dist(line[i], p) < 1e-9));
        assert!(smooth(&[], 4).is_empty());
    }

    #[test]
    fn the_easings_run_from_0_to_1() {
        for f in [eo, ei, eio, pop] {
            assert!(f(0.0).abs() < 1e-9 && (f(1.0) - 1.0).abs() < 1e-9);
            assert!((f(2.0) - 1.0).abs() < 1e-9 && f(-1.0).abs() < 1e-9);
        }
        assert!(bump(0.5) > 0.99 && bump(0.0).abs() < 1e-12);
        assert_eq!((fade(-0.1, 1.0), fade(0.0, 1.0), fade(1.0, 1.0)), (0.0, 1.0, 0.0));
        assert_eq!((seg(1.0, 1.0, 1.0), seg(0.9, 1.0, 1.0)), (1.0, 0.0));
    }

    #[test]
    fn a_turn_goes_the_short_way() {
        assert!((turn(0.1, TAU - 0.1, 1.0) + 0.1).abs() < 1e-9);
        assert!((turn(3.0, -3.0, 0.5) - PI).abs() < 1e-9);
    }

    #[test]
    fn the_right_of_a_way_is_clockwise_of_it() {
        // going right, its right hand is down the screen
        let p = off((1.0, 1.0), 0.0, 2.0, 3.0);
        assert!((p.0 - 3.0).abs() < 1e-9 && (p.1 - 4.0).abs() < 1e-9);
    }

    #[test]
    fn a_path_is_walked_end_to_end() {
        let pts = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0)];
        assert_eq!(along_path(&pts, 0.25), ((1.0, 0.0), 0.0));
        let ((x, y), a) = along_path(&pts, 0.75);
        assert!((x - 2.0).abs() < 1e-9 && (y - 1.0).abs() < 1e-9 && (a - PI / 2.0).abs() < 1e-9);
        assert_eq!(along_path(&[], 0.5).0, (0.0, 0.0));
    }
}

//! The page's 2D helpers, one place for the flights, the shots and the specials: points and directions are
//! `[f64; 2]`, across and down the page (y grows down, so "to the left" of a way going right is up).

use crate::page::{PAGE_H, PAGE_W};

/// How far apart a way's points are, along it: a path's and a split's piece's.
pub(crate) const SPACING: f64 = 2.0;

pub(crate) fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

pub(crate) fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

pub(crate) fn scale(a: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] * k, a[1] * k]
}

pub(crate) fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// The length of `a`.
pub(crate) fn length(a: [f64; 2]) -> f64 {
    dot(a, a).sqrt()
}

/// The square of the distance between two points.
pub(crate) fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = sub(b, a);
    dot(d, d)
}

/// The distance between two points.
pub(crate) fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    dist2(a, b).sqrt()
}

/// `a` cut to length 1, or `None` where it has no length.
pub(crate) fn unit(a: [f64; 2]) -> Option<[f64; 2]> {
    let l = length(a);
    (l > 0.0 && l.is_finite()).then(|| [a[0] / l, a[1] / l])
}

/// The direction square to the unit vector `u`, to its left as the page is seen (y grows down): up, for a way going
/// right. Every bend, swing and turn to the left where positive is to this side.
pub(crate) fn left_of(u: [f64; 2]) -> [f64; 2] {
    [u[1], -u[0]]
}

/// How far the way from `at` on the page in the direction `way` can run and stay on it, in lengths of `way`: to the
/// first edge it reaches, and without end for a way that goes nowhere.
pub(crate) fn room(at: [f64; 2], way: [f64; 2]) -> f64 {
    // how far the way can run at a rate `h` along an axis from `at` and stay within 0 to `end`
    let axis = |at: f64, h: f64, end: f64| {
        if h > 0.0 {
            (end - at) / h
        } else if h < 0.0 {
            -at / h
        } else {
            f64::INFINITY
        }
    };
    axis(at[0], way[0], PAGE_W).min(axis(at[1], way[1], PAGE_H)).max(0.0)
}

//! Plane geometry as `fight.py` does it: the helpers above `class Ball` (`_wrap`, `_swept`, `_seg_pt`, `_seg_seg`,
//! lines 167 to 213) and the numpy operations on 2-vectors the engine uses, each with numpy's order of operations.
//!
//! A position or a velocity is a [`V2`], Python's `np.array([x, y])`. numpy arithmetic on such an array is element by
//! element, so `v / n * s` is `[(v[0] / n) * s, (v[1] / n) * s]`; the functions here spell that out once.

use bf_core::{dmath, py};

/// A 2-vector: `np.array([x, y])`.
pub type V2 = [f64; 2];

/// `a + b`.
pub fn add(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}

/// `a - b`.
pub fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}

/// `a * s` (also `s * a`).
pub fn scale(a: V2, s: f64) -> V2 {
    [a[0] * s, a[1] * s]
}

/// `a / s`.
pub fn div(a: V2, s: f64) -> V2 {
    [a[0] / s, a[1] / s]
}

/// `float(a @ b)` and `np.dot(a, b)` for two 2-vectors, as numpy 2.5.3 computes them on the reference PC: its
/// BLAS adds the second product to the first in one fused step, `fma(a[1], b[1], a[0] * b[0])` (200,000 of 200,000
/// pairs; the plain `a[0] * b[0] + a[1] * b[1]` is numpy's on only 74 %). Ruling M3-R39. This is for the kit's `@`
/// and `np.dot` on whole vectors, rows and columns alike; a line the kit writes out with scalars
/// (`a[0] * b[0] + a[1] * b[1]`), `(a * b).sum()`, `np.einsum` and a vector seen backwards (`a[::-1] @ b`) are the
/// plain sum, and a matrix times a vector is [`dot_mv`].
pub fn dot(a: V2, b: V2) -> f64 {
    dmath::fma(a[1], b[1], a[0] * b[0])
}

/// One row of `M @ b` for an array `M` of `rows` 2-vectors (the keys, the balls) and a 2-vector `b`, as numpy
/// computes it on the reference PC: with two rows or more its BLAS fuses the other way round,
/// `fma(m[0], b[0], m[1] * b[1])`; a single row is the plain [`dot`]. (`b @ M` for a `(2, n)` array mixes both
/// orders along its length past two columns: no fight line does that, and a port that meets one measures it first.)
pub fn dot_mv(m: V2, b: V2, rows: usize) -> f64 {
    if rows >= 2 {
        dmath::fma(m[0], b[0], m[1] * b[1])
    } else {
        dot(m, b)
    }
}

/// `np.linalg.norm(a)` for a 2-vector: the root of numpy's own dot product, `sqrt(fma(a[1], a[1], a[0] * a[0]))`
/// on the reference PC (ruling M3-R39). It is not a `hypot` (see [`hypot`]), and `np.linalg.norm(M, axis=1)` is
/// not this either: along an axis numpy takes the plain `sqrt(x * x + y * y)`.
pub fn norm(a: V2) -> f64 {
    dot(a, a).sqrt()
}

/// `float(np.hypot(*a))`, and one element of `np.hypot(*arr.T)`: numpy's `hypot` (`dmath::np_hypot`), which for
/// every distance of a fight is the plain `sqrt(a[0] * a[0] + a[1] * a[1])`. It is not `math.hypot` (CPython's own,
/// `dmath::py_hypot`), which `fight.py` never calls, and not `np.linalg.norm` ([`norm`]): the three differ in the
/// last bit, and the kit's line decides which one a port takes (ruling M3-R35).
pub fn hypot(a: V2) -> f64 {
    dmath::np_hypot(a[0], a[1])
}

/// `math.radians(deg)`: `deg * (pi / 180.0)`, the constant formed first, as CPython does.
pub fn radians(deg: f64) -> f64 {
    deg * (dmath::PI / 180.0)
}

/// Python's `max(a, b)` and `min(a, b)` on floats (one home: `bf_core::py`).
pub use bf_core::py::{py_max, py_min};

/// `np.clip(x, lo, hi)` on a float with plain numbers as bounds: numpy's loop is `if x < lo: x = lo`, then
/// `if x > hi: x = hi`, so `hi` wins when the bounds cross and NaN stays NaN.
pub fn np_clip(x: f64, lo: f64, hi: f64) -> f64 {
    let x = if x < lo { lo } else { x };
    if x > hi { hi } else { x }
}

/// `np.sign(x)`: -1.0, 0.0 or 1.0, and NaN for NaN.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else if x == 0.0 {
        0.0
    } else {
        f64::NAN
    }
}

/// `_wrap(a)`: `(a + math.pi) % (2 * math.pi) - math.pi`, an angle brought into [-pi, pi).
pub fn wrap(a: f64) -> f64 {
    py::wrap_pi(a)
}

/// `_swept(th0, dth, phi, half)`: does a blade sweeping from `th0` by `dth` (signed) cross the angular interval
/// `phi +- half`?
pub fn swept(th0: f64, dth: f64, phi: f64, half: f64) -> bool {
    let (th0, dth) = if dth < 0.0 { (th0 + dth, -dth) } else { (th0, dth) };
    let d = py::fmod_py(phi - half - th0, 2.0 * dmath::PI);
    d <= dth || d >= 2.0 * dmath::PI - 2.0 * half
}

/// `_seg_pt(p, a, b)`: the closest point to `p` on the segment `a`-`b`.
pub fn seg_pt(p: V2, a: V2, b: V2) -> V2 {
    let ab = sub(b, a);
    let n = dot(ab, ab);
    let s = if n < 1e-12 {
        0.0
    } else {
        py_min(1.0, py_max(0.0, dot(sub(p, a), ab) / n))
    };
    add(a, scale(ab, s))
}

/// `_seg_seg(p0, p1, q0, q1)`: (distance, point on `p0`-`p1` nearest `q0`-`q1`) between two segments: 0 where they
/// cross, else the closest of the four endpoint-to-segment distances (the first of equals, in Python's order).
pub fn seg_seg(p0: V2, p1: V2, q0: V2, q1: V2) -> (f64, V2) {
    let (r, s) = (sub(p1, p0), sub(q1, q0));
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() > 1e-12 {
        let qp = sub(q0, p0);
        let u = (qp[0] * s[1] - qp[1] * s[0]) / den;
        let v = (qp[0] * r[1] - qp[1] * r[0]) / den;
        if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
            return (0.0, add(p0, scale(r, u)));
        }
    }
    let mut best: Option<(f64, V2)> = None;
    for (p, on_p) in [(p0, true), (p1, true), (q0, false), (q1, false)] {
        let (dd, cp) = if on_p {
            let c = seg_pt(p, q0, q1);
            (hypot(sub(p, c)), p)
        } else {
            let c = seg_pt(p, p0, p1);
            (hypot(sub(p, c)), c)
        };
        if best.is_none_or(|(d, _)| dd < d) {
            best = Some((dd, cp));
        }
    }
    best.expect("four candidates were tried")
}

//! The big hard-edged shapes of [`crate::bold::px`] drawn a run of pixels at a time: the same pixels, a fraction of the
//! time. A stage's top is painted with hundreds of them a frame, most over tens of thousands of texels.

use bf_core::dmath;

use crate::bold::px::{self, Surface};
use crate::camera::V3;

/// The pixels a shape inside `(x0, y0)..(x1, y1)` can touch on `s` (first and last column, first and last row), as
/// `px`'s shapes find them.
fn span<S: Surface + ?Sized>(s: &S, x0: f64, y0: f64, x1: f64, y1: f64) -> Option<(i32, i32, i32, i32)> {
    if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return None;
    }
    let (w, h) = s.size();
    let (xa, ya) = (x0.floor().max(0.0) as i32, y0.floor().max(0.0) as i32);
    let xb = x1.ceil().min(w as f64 - 1.0) as i32;
    let yb = y1.ceil().min(h as f64 - 1.0) as i32;
    (xb >= xa && yb >= ya).then_some((xa, ya, xb, yb))
}

/// The first column from `xa` on whose middle lies at `x` or past it (at most `past`).
fn column(x: f64, xa: i32, past: i32) -> i32 {
    let mut c = (x - 0.5).ceil().clamp(f64::from(xa), f64::from(past)) as i32;
    while c > xa && f64::from(c - 1) + 0.5 >= x {
        c -= 1;
    }
    while c < past && f64::from(c) + 0.5 < x {
        c += 1;
    }
    c
}

/// [`px::poly`], by runs: a filled polygon (a point is inside by the even-odd rule).
pub(super) fn poly<S: Surface + ?Sized>(s: &mut S, pts: &[(f64, f64)], col: V3, a: f64) {
    if pts.len() < 3 || a <= 0.0 {
        return;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in pts {
        (x0, y0) = (x0.min(p.0), y0.min(p.1));
        (x1, y1) = (x1.max(p.0), y1.max(p.1));
    }
    let Some((xa, ya, xb, yb)) = span(s, x0, y0, x1, y1) else {
        return;
    };
    let mut cuts: Vec<f64> = Vec::with_capacity(8);
    for y in ya..=yb {
        let cy = f64::from(y) + 0.5;
        // where the outline crosses the row: a pixel is inside when an odd number of crossings lie right of its middle
        cuts.clear();
        let mut pj = pts[pts.len() - 1];
        for &pi in pts {
            if (pi.1 > cy) != (pj.1 > cy) {
                cuts.push((pj.0 - pi.0) * (cy - pi.1) / (pj.1 - pi.1) + pi.0);
            }
            pj = pi;
        }
        cuts.sort_by(f64::total_cmp);
        for pair in cuts.as_chunks::<2>().0 {
            let (from, to) = (column(pair[0], xa, xb + 1), column(pair[1], xa, xb + 1));
            if from < to {
                s.mix_run(y, from, to, col, a);
            }
        }
    }
}

/// [`px::line`], by runs: a round-ended stroke `w` wide.
pub(super) fn line<S: Surface + ?Sized>(s: &mut S, p: (f64, f64), q: (f64, f64), w: f64, col: V3, a: f64) {
    if w.is_nan() || w <= 0.0 || a <= 0.0 {
        return;
    }
    let h = w / 2.0;
    let Some((xa, ya, xb, yb)) = span(
        s,
        p.0.min(q.0) - h,
        p.1.min(q.1) - h,
        p.0.max(q.0) + h,
        p.1.max(q.1) + h,
    ) else {
        return;
    };
    let (vx, vy) = (q.0 - p.0, q.1 - p.1);
    let len2 = vx * vx + vy * vy;
    // the long sides: from each end's middle, half the width across
    let long = len2.sqrt();
    let across = if long > 0.0 {
        (-vy / long * h, vx / long * h)
    } else {
        (0.0, h)
    };
    let corners = [
        (p.0 + across.0, p.1 + across.1),
        (q.0 + across.0, q.1 + across.1),
        (q.0 - across.0, q.1 - across.1),
        (p.0 - across.0, p.1 - across.1),
    ];
    for y in ya..=yb {
        let cy = f64::from(y) + 0.5;
        // where the row crosses its two round ends and the sides of the oblong between them: it is all one run
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for c in [p, q] {
            let dy = cy - c.1;
            let half = (h * h - dy * dy).max(0.0).sqrt();
            if dy.abs() <= h {
                (lo, hi) = (lo.min(c.0 - half), hi.max(c.0 + half));
            }
        }
        let mut pj = corners[3];
        for pi in corners {
            if (pi.1 > cy) != (pj.1 > cy) {
                let x = (pj.0 - pi.0) * (cy - pi.1) / (pj.1 - pi.1) + pi.0;
                (lo, hi) = (lo.min(x), hi.max(x));
            }
            pj = pi;
        }
        if lo > hi {
            continue;
        }
        // (a little wide of that, then in to the first that `px` takes)
        let to = |v: f64| v.clamp(f64::from(xa), f64::from(xb) + 1.0) as i32;
        let (mut from, mut past) = (to(lo.floor() - 1.0), to(hi.ceil() + 1.0));
        let inside = |x: i32| {
            let (px, py) = (f64::from(x) + 0.5 - p.0, cy - p.1);
            let u = if len2 > 0.0 {
                ((px * vx + py * vy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (dx, dy) = (px - u * vx, py - u * vy);
            dx * dx + dy * dy <= h * h
        };
        while from < past && !inside(from) {
            from += 1;
        }
        while past > from && !inside(past - 1) {
            past -= 1;
        }
        if from < past {
            s.mix_run(y, from, past, col, a);
        }
    }
}

/// The columns from `xa` to `xb` round `mid` that `inside` takes, first and past the last: they lie side by side, about
/// `half` to each side.
fn about(mid: f64, half: f64, (xa, xb): (i32, i32), inside: impl Fn(i32) -> bool) -> (i32, i32) {
    let to = |v: f64| v.clamp(f64::from(xa), f64::from(xb) + 1.0) as i32;
    let (mut from, mut past) = (to((mid - half - 0.5).ceil()), to((mid + half - 0.5).floor() + 1.0));
    while from > xa && inside(from - 1) {
        from -= 1;
    }
    while from < past && !inside(from) {
        from += 1;
    }
    while past <= xb && inside(past) {
        past += 1;
    }
    while past > from && !inside(past - 1) {
        past -= 1;
    }
    (from, past)
}

/// [`px::disc`], by runs.
pub(super) fn disc<S: Surface + ?Sized>(s: &mut S, c: (f64, f64), r: f64, col: V3, a: f64) {
    if r.is_nan() || r <= 0.0 || a <= 0.0 {
        return;
    }
    let Some((xa, ya, xb, yb)) = span(s, c.0 - r, c.1 - r, c.0 + r, c.1 + r) else {
        return;
    };
    for y in ya..=yb {
        let dy = f64::from(y) + 0.5 - c.1;
        let half = (r * r - dy * dy).max(0.0).sqrt();
        let (from, past) = about(c.0, half, (xa, xb), |x| {
            let dx = f64::from(x) + 0.5 - c.0;
            dx * dx + dy * dy <= r * r
        });
        if from < past {
            s.mix_run(y, from, past, col, a);
        }
    }
}

/// [`px::arc`], a whole ring by runs.
#[allow(clippy::too_many_arguments)]
pub(super) fn arc<S: Surface + ?Sized>(s: &mut S, c: (f64, f64), r: f64, w: f64, a0: f64, a1: f64, col: V3, a: f64) {
    let bad = |v: f64| v.is_nan() || v <= 0.0;
    if bad(r) || bad(w) || a <= 0.0 || bad(a1 - a0) || a1 - a0 < dmath::TAU - 1e-9 {
        px::arc(s, c, r, w, a0, a1, col, a);
        return;
    }
    let (ro, ri) = (r + w / 2.0, (r - w / 2.0).max(0.0));
    let Some((xa, ya, xb, yb)) = span(s, c.0 - ro, c.1 - ro, c.0 + ro, c.1 + ro) else {
        return;
    };
    for y in ya..=yb {
        let dy = f64::from(y) + 0.5 - c.1;
        let d2 = |x: i32| {
            let dx = f64::from(x) + 0.5 - c.0;
            dx * dx + dy * dy
        };
        let half = |r: f64| (r * r - dy * dy).max(0.0).sqrt();
        let (from, past) = about(c.0, half(ro), (xa, xb), |x| d2(x) <= ro * ro);
        // the hole in its middle
        let (h0, h1) = match from < past {
            true => about(c.0, half(ri), (from, past - 1), |x| d2(x) < ri * ri),
            false => continue,
        };
        if h0 >= h1 {
            s.mix_run(y, from, past, col, a);
            continue;
        }
        for (from, past) in [(from, h0), (h1, past)] {
            if from < past {
                s.mix_run(y, from, past, col, a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bold::px::rnd;
    use crate::img::Img;

    /// Every shape drawn by runs is, to the byte, the one `px` draws a pixel at a time: big and tiny ones, on pixel middles
    /// and edges, cut by the picture, crossing themselves.
    #[test]
    fn runs_are_the_pixels_of_px() {
        let mut lit = 0;
        for k in 0..750u64 {
            let r = |n: u64| rnd(77 + n, k);
            // (a third of them on whole and half pixels, where ties are)
            let snap = |v: f64| if k % 3 == 0 { (v * 2.0).round() / 2.0 } else { v };
            let at = |n: u64| (snap(r(n) * 90.0 - 15.0), snap(r(n + 1) * 80.0 - 15.0));
            let (col, a) = ([r(1) * 255.0, r(2) * 255.0, r(3) * 255.0], 0.1 + 0.9 * r(4));
            let size = snap(r(5) * r(6) * 50.0);
            let wide = snap(1.0 + 12.0 * r(7));
            let pts: Vec<(f64, f64)> = (0..3 + k % 6).map(|i| at(20 + 2 * i)).collect();
            let start: Img<u8> = Img::filled(60, 50, &[40, 90, 200]);
            let draw = |runs: bool| {
                let mut img = start.clone();
                match (k % 5, runs) {
                    (0 | 1, true) => poly(&mut img, &pts, col, a),
                    (0 | 1, false) => px::poly(&mut img, &pts, col, a),
                    (2, true) => disc(&mut img, at(10), size, col, a),
                    (2, false) => px::disc(&mut img, at(10), size, col, a),
                    (3, true) => line(&mut img, at(10), at(12), size.min(wide), col, a),
                    (3, false) => px::line(&mut img, at(10), at(12), size.min(wide), col, a),
                    (_, true) => arc(&mut img, at(10), size, wide, 0.0, dmath::TAU, col, a),
                    (_, false) => px::arc(&mut img, at(10), size, wide, 0.0, dmath::TAU, col, a),
                }
                img
            };
            let ours = draw(true);
            assert!(ours == draw(false), "shape {k}: {pts:?}, {:?} {size} {wide}", at(10));
            lit += usize::from(ours != start);
        }
        assert!(lit > 400, "{lit} shapes show");
    }
}

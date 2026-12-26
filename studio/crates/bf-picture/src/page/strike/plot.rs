//! Hard-edged shapes on a picture's pixels: a pixel belongs to a shape when its middle does, and none is half covered.
//! Everything a show draws ends here. Shapes are drawn a run of pixels at a time.

use crate::camera::V3;
use crate::img::Img;
use crate::page::glass::{grain, steps};

/// A point of the screen, in pixels.
pub(super) type S = (f64, f64);

/// Something shapes are drawn on.
pub(crate) trait Canvas {
    /// Its width and height, pixels.
    fn size(&self) -> (usize, usize);
    /// Mixes the pixel (`x`, `y`), which is on it, toward `col` by `a` (0 to 1).
    fn mix(&mut self, x: usize, y: usize, col: V3, a: f64);
    /// [`Canvas::mix`] on row `y` from column `from` up to `past`.
    fn run(&mut self, y: usize, from: usize, past: usize, col: V3, a: f64) {
        for x in from..past {
            self.mix(x, y, col, a);
        }
    }
}

/// `col` mixed onto the picture, 0 to 255 a channel.
impl Canvas for Img<f32> {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }
    fn mix(&mut self, x: usize, y: usize, col: V3, a: f64) {
        let (keep, a) = ((1.0 - a) as f32, a as f32);
        for (v, c) in self.px_mut(x, y).iter_mut().zip(col) {
            *v = *v * keep + c as f32 * a;
        }
    }
    fn run(&mut self, y: usize, from: usize, past: usize, col: V3, a: f64) {
        let (keep, col) = ((1.0 - a) as f32, col.map(|c| (c * a) as f32));
        let c = self.c;
        for px in self.row_mut(y)[from * c..past * c].chunks_exact_mut(c) {
            for (v, add) in px.iter_mut().zip(col) {
                *v = *v * keep + add;
            }
        }
    }
}

/// The first and last column and row of the box from (`x0`, `y0`) to (`x1`, `y1`) on a picture of `size`; `None` where
/// none of it is on it.
pub(super) fn span((w, h): (usize, usize), x0: f64, y0: f64, x1: f64, y1: f64) -> Option<(usize, usize, usize, usize)> {
    if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return None;
    }
    let (xa, ya) = (x0.floor().max(0.0), y0.floor().max(0.0));
    let (xb, yb) = (x1.ceil().min(w as f64 - 1.0), y1.ceil().min(h as f64 - 1.0));
    (xb >= xa && yb >= ya).then_some((xa as usize, ya as usize, xb as usize, yb as usize))
}

/// The first column from `xa` up to `past` whose middle lies at `x` or right of it.
fn column(x: f64, xa: usize, past: usize) -> usize {
    let mut c = (x - 0.5).ceil().clamp(xa as f64, past as f64) as usize;
    while c > xa && c as f64 - 0.5 >= x {
        c -= 1;
    }
    while c < past && (c as f64) + 0.5 < x {
        c += 1;
    }
    c
}

/// A filled polygon (a point is inside by the even-odd rule).
pub(super) fn poly(s: &mut impl Canvas, pts: &[S], col: V3, a: f64) {
    if pts.len() < 3 || a <= 0.0 {
        return;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in pts {
        if !(p.0.is_finite() && p.1.is_finite()) {
            return;
        }
        (x0, y0) = (x0.min(p.0), y0.min(p.1));
        (x1, y1) = (x1.max(p.0), y1.max(p.1));
    }
    let Some((xa, ya, xb, yb)) = span(s.size(), x0, y0, x1, y1) else {
        return;
    };
    let mut cuts: Vec<f64> = Vec::with_capacity(8);
    for y in ya..=yb {
        let cy = y as f64 + 0.5;
        // where the outline crosses the row: inside lies between every other pair of crossings
        cuts.clear();
        let mut pj = pts[pts.len() - 1];
        for &pi in pts {
            if (pi.1 > cy) != (pj.1 > cy) {
                cuts.push((pj.0 - pi.0) * (cy - pi.1) / (pj.1 - pi.1) + pi.0);
            }
            pj = pi;
        }
        cuts.sort_by(f64::total_cmp);
        for &[enters, leaves] in cuts.as_chunks::<2>().0 {
            let (from, to) = (column(enters, xa, xb + 1), column(leaves, xa, xb + 1));
            if from < to {
                s.run(y, from, to, col, a);
            }
        }
    }
}

/// The columns from `xa` to `xb` round `mid` that `inside` takes, the first and one past the last: they lie side by side,
/// about `half` to each side.
fn about(mid: f64, half: f64, (xa, xb): (usize, usize), inside: impl Fn(usize) -> bool) -> (usize, usize) {
    let to = |v: f64| v.clamp(xa as f64, xb as f64 + 1.0) as usize;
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

/// A filled disc round `c`.
pub(crate) fn disc(s: &mut impl Canvas, c: S, r: f64, col: V3, a: f64) {
    if r.is_nan() || r <= 0.0 || a <= 0.0 {
        return;
    }
    let Some((xa, ya, xb, yb)) = span(s.size(), c.0 - r, c.1 - r, c.0 + r, c.1 + r) else {
        return;
    };
    for y in ya..=yb {
        let dy = y as f64 + 0.5 - c.1;
        let half = (r * r - dy * dy).max(0.0).sqrt();
        let (from, past) = about(c.0, half, (xa, xb), |x| {
            let dx = x as f64 + 0.5 - c.0;
            dx * dx + dy * dy <= r * r
        });
        if from < past {
            s.run(y, from, past, col, a);
        }
    }
}

/// A ring round `c`, its middle line `r` out and `w` wide.
pub(super) fn ring(s: &mut impl Canvas, c: S, r: f64, w: f64, col: V3, a: f64) {
    if r.is_nan() || r <= 0.0 || w.is_nan() || w <= 0.0 || a <= 0.0 {
        return;
    }
    let (ro, ri) = (r + w / 2.0, (r - w / 2.0).max(0.0));
    let Some((xa, ya, xb, yb)) = span(s.size(), c.0 - ro, c.1 - ro, c.0 + ro, c.1 + ro) else {
        return;
    };
    for y in ya..=yb {
        let dy = y as f64 + 0.5 - c.1;
        let d2 = |x: usize| {
            let dx = x as f64 + 0.5 - c.0;
            dx * dx + dy * dy
        };
        let half = |r: f64| (r * r - dy * dy).max(0.0).sqrt();
        let (from, past) = about(c.0, half(ro), (xa, xb), |x| d2(x) <= ro * ro);
        if from >= past {
            continue;
        }
        // the hole in its middle
        let (h0, h1) = about(c.0, half(ri), (from, past - 1), |x| d2(x) < ri * ri);
        let runs = if h0 < h1 {
            [(from, h0), (h1, past)]
        } else {
            [(from, past), (past, past)]
        };
        for (from, past) in runs {
            if from < past {
                s.run(y, from, past, col, a);
            }
        }
    }
}

/// A line from `p` to `q`, `w` wide, with round ends.
pub(super) fn line(s: &mut impl Canvas, p: S, q: S, w: f64, col: V3, a: f64) {
    taper(s, (p, w / 2.0), (q, w / 2.0), col, a);
}

/// A stroke from `p` to `q`, each a point and the stroke's half width there, with round ends.
pub(super) fn taper(s: &mut impl Canvas, (p, r0): (S, f64), (q, r1): (S, f64), col: V3, a: f64) {
    if !(r0 > 0.0 || r1 > 0.0) || a <= 0.0 || r0.is_nan() || r1.is_nan() {
        return;
    }
    let (r0, r1) = (r0.max(0.0), r1.max(0.0));
    let Some((xa, ya, xb, yb)) = span(
        s.size(),
        (p.0 - r0).min(q.0 - r1),
        (p.1 - r0).min(q.1 - r1),
        (p.0 + r0).max(q.0 + r1),
        (p.1 + r0).max(q.1 + r1),
    ) else {
        return;
    };
    let (vx, vy) = (q.0 - p.0, q.1 - p.1);
    let len2 = vx * vx + vy * vy;
    let inside = |x: usize, cy: f64| {
        let (dx, dy) = (x as f64 + 0.5 - p.0, cy - p.1);
        let u = if len2 > 0.0 {
            ((dx * vx + dy * vy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (ex, ey) = (dx - u * vx, dy - u * vy);
        let r = r0 + (r1 - r0) * u;
        ex * ex + ey * ey <= r * r
    };
    // the row's part that can be inside: between where it crosses the stroke's middle line, a radius and a slant wide
    let big = r0.max(r1);
    for y in ya..=yb {
        let cy = y as f64 + 0.5;
        let (mut lo, mut hi) = (xa as f64, xb as f64);
        if vy.abs() > 1e-9 {
            let t = |y: f64| p.0 + vx * ((y - p.1) / vy).clamp(0.0, 1.0);
            let (t0, t1) = (t(cy - big), t(cy + big));
            lo = lo.max(t0.min(t1) - big - 1.0);
            hi = hi.min(t0.max(t1) + big + 1.0);
        }
        if lo > hi {
            continue;
        }
        let (mut from, mut past) = (lo.max(0.0) as usize, hi as usize + 1);
        while from < past && !inside(from, cy) {
            from += 1;
        }
        while past > from && !inside(past - 1, cy) {
            past -= 1;
        }
        if from < past {
            s.run(y, from, past, col, a);
        }
    }
}

/// Which pixels of a box shapes cover: what a small thing's outline, its lit edge and its shaded one are read from. The
/// box may reach past the picture, so an edge of the picture is no edge of the thing.
pub(super) struct Mask {
    /// The box's first column and row, and its size.
    at: (i32, i32),
    w: usize,
    h: usize,
    on: Vec<bool>,
}

impl Mask {
    /// An empty one round `pts` and `rim` pixels past them; `None` where none of it lies on a picture of `size`, or
    /// where it is no small thing.
    pub(super) fn round(pts: &[S], rim: f64, (w, h): (usize, usize)) -> Option<Mask> {
        const MOST: f64 = 512.0;
        let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
        for p in pts {
            lo = (lo.0.min(p.0 - rim), lo.1.min(p.1 - rim));
            hi = (hi.0.max(p.0 + rim), hi.1.max(p.1 + rim));
        }
        let shows = hi.0 > 0.0 && hi.1 > 0.0 && lo.0 < w as f64 && lo.1 < h as f64;
        (shows && hi.0 - lo.0 < MOST && hi.1 - lo.1 < MOST).then(|| {
            let (x, y) = (lo.0.floor(), lo.1.floor());
            let (w, h) = ((hi.0.ceil() - x) as usize, (hi.1.ceil() - y) as usize);
            Mask {
                at: (x as i32, y as i32),
                w,
                h,
                on: vec![false; w * h],
            }
        })
    }

    /// Takes the inside of the polygon `pts` in.
    pub(super) fn poly(&mut self, pts: &[S]) {
        let moved: Vec<S> = (pts.iter())
            .map(|p| (p.0 - f64::from(self.at.0), p.1 - f64::from(self.at.1)))
            .collect();
        poly(self, &moved, [0.0; 3], 1.0);
    }

    /// Takes the line from `p` to `q`, `w` wide, in.
    pub(super) fn line(&mut self, p: S, q: S, w: f64) {
        let (x, y) = (f64::from(self.at.0), f64::from(self.at.1));
        line(self, (p.0 - x, p.1 - y), (q.0 - x, q.1 - y), w, [0.0; 3], 1.0);
    }

    /// Whether the picture's pixel (`x`, `y`) is in it.
    pub(super) fn has(&self, x: i32, y: i32) -> bool {
        let (i, j) = (x - self.at.0, y - self.at.1);
        i >= 0 && j >= 0 && (i as usize) < self.w && (j as usize) < self.h && self.on[j as usize * self.w + i as usize]
    }

    /// Whether the pixel (`x`, `y`) touches it, side by side.
    pub(super) fn beside(&self, x: i32, y: i32) -> bool {
        self.has(x - 1, y) || self.has(x + 1, y) || self.has(x, y - 1) || self.has(x, y + 1)
    }

    /// Mixes every pixel of it on `img` toward `col` by as much as `much` says there, in six steps through the dither.
    pub(super) fn tint(&self, img: &mut Img<f32>, col: V3, much: impl Fn(i32, i32) -> f64) {
        for y in self.at.1.max(0)..(self.at.1 + self.h as i32).min(img.h as i32) {
            for x in self.at.0.max(0)..(self.at.0 + self.w as i32).min(img.w as i32) {
                if self.has(x, y) {
                    let (i, j) = (x as usize, y as usize);
                    img.mix(i, j, col, steps(much(x, y), 6.0, grain(i, j)));
                }
            }
        }
    }

    /// Paints every pixel of its box that lies on `img` the colour `tone` gives it, where it gives one.
    pub(super) fn paint(&self, img: &mut Img<f32>, tone: impl Fn(&Mask, i32, i32) -> Option<V3>) {
        for y in self.at.1.max(0)..(self.at.1 + self.h as i32).min(img.h as i32) {
            for x in self.at.0.max(0)..(self.at.0 + self.w as i32).min(img.w as i32) {
                if let Some(col) = tone(self, x, y) {
                    img.mix(x as usize, y as usize, col, 1.0);
                }
            }
        }
    }
}

impl Canvas for Mask {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }
    fn mix(&mut self, x: usize, y: usize, _: V3, _: f64) {
        self.on[y * self.w + x] = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bold::px::{self, rnd};

    /// Shapes drawn by runs are, pixel for pixel, the shapes of the bold look's own drawing.
    #[test]
    fn runs_are_the_pixels_of_px() {
        let mut lit = 0;
        for k in 0..600u64 {
            let r = |n: u64| rnd(77 + n, k);
            let snap = |v: f64| if k % 3 == 0 { (v * 2.0).round() / 2.0 } else { v };
            let at = |n: u64| (snap(r(n) * 90.0 - 15.0), snap(r(n + 1) * 80.0 - 15.0));
            let size = snap(r(5) * r(6) * 50.0);
            let wide = snap(1.0 + 12.0 * r(7));
            let pts: Vec<S> = (0..3 + k % 6).map(|i| at(20 + 2 * i)).collect();
            let start: Img<f32> = Img::filled(60, 50, &[0.0, 0.0, 0.0]);
            let (mut a, mut b) = (start.clone(), start.clone());
            let col = [255.0, 200.0, 90.0];
            match k % 5 {
                0 | 1 => {
                    poly(&mut a, &pts, col, 1.0);
                    px::poly(&mut b, &pts, col, 1.0);
                }
                2 => {
                    disc(&mut a, at(10), size, col, 1.0);
                    px::disc(&mut b, at(10), size, col, 1.0);
                }
                3 => {
                    line(&mut a, at(10), at(12), size.min(wide), col, 1.0);
                    px::line(&mut b, at(10), at(12), size.min(wide), col, 1.0);
                }
                _ => {
                    ring(&mut a, at(10), size, wide, col, 1.0);
                    px::arc(&mut b, at(10), size, wide, 0.0, bf_core::dmath::TAU, col, 1.0);
                }
            }
            assert!(a == b, "shape {k}: {pts:?}, {:?} {size} {wide}", at(10));
            lit += usize::from(a != start);
        }
        assert!(lit > 300, "{lit} shapes show");
    }
}

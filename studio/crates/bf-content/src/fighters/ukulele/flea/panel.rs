//! Its half of the VS card: a garden fence somebody has scratched at, and on it a sign: BEWARE OF THE DOG. The DOG is
//! crossed out, and over it is painted: FLEA. The painter hops along the top of the sign.

use bf_core::dmath::{self, PI};
use bf_picture::camera::V3;
use bf_picture::font;
use bf_picture::img::RgbF;
use bf_picture::title::layout;

use super::ink::{CREAM, INK, P2, PINK, PLUM, ROSE, WHITE, mix, rnd};

/// How many pictures the panel loops through.
pub(in crate::fighters::ukulele) const FRAMES: usize = 18;
/// How wide a board of the fence is.
const BOARD: f64 = 40.0;
/// The sign: half its width and half its height. (The card's panels drift apart while it is up: the left one's sign starts as
/// low as the name leaves room for.)
const SIGN: P2 = (104.0, 31.0);
const YELLOW: V3 = [255.0, 208.0, 64.0];
const YELLOW_D: V3 = [206.0, 146.0, 40.0];

/// A pencil on the panel that keeps to its own side of the divider.
struct Wall<'a> {
    base: &'a mut RgbF,
    /// 0 the top left panel, 1 the bottom right.
    k: usize,
}

impl Wall<'_> {
    fn mine(&self, x: usize, y: usize) -> bool {
        (layout::side().px(x, y)[0] > 0.0) == (self.k == 0)
    }

    fn dot(&mut self, x: f64, y: f64, col: V3) {
        let (x, y) = (x.round(), y.round());
        if x < 0.0 || y < 0.0 || x >= self.base.w as f64 || y >= self.base.h as f64 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if self.mine(x, y) {
            self.base.px_mut(x, y).copy_from_slice(&col);
        }
    }

    /// Everything of the sign's own drawing (`f` gives the colour at a place from its middle) at `c`, turned by `th`.
    fn sign(&mut self, c: P2, th: f64, f: impl Fn(f64, f64) -> Option<V3>) {
        let r = SIGN.0 + 14.0;
        let (cs, sn) = (dmath::cos(th), dmath::sin(th));
        for yy in -(r as i64)..=r as i64 {
            for xx in -(r as i64)..=r as i64 {
                let (x, y) = (xx as f64, yy as f64);
                if let Some(col) = f(x * cs + y * sn, y * cs - x * sn) {
                    self.dot(c.0 + x, c.1 + y, col);
                }
            }
        }
    }
}

/// Whether the word `s` in letters of `cell` pixels a font pixel, its top left corner at `at`, is on `q`.
fn on_word(s: &str, at: P2, cell: f64, q: P2) -> bool {
    let (x, y) = ((q.0 - at.0) / cell, (q.1 - at.1) / cell);
    if x < 0.0 || !(0.0..7.0).contains(&y) {
        return false;
    }
    let (i, gx) = ((x / 6.0) as usize, (x % 6.0) as usize);
    let glyph = s.chars().nth(i).and_then(font::glyph);
    gx < 5 && glyph.is_some_and(|g| g[y as usize][gx])
}

/// How far `q` is from the line `a` to `b`.
fn from_line(q: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let u = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    dmath::hypot(q.0 - a.0 - dx * u, q.1 - a.1 - dy * u)
}

/// The colour of the sign at `(x, y)` from its middle.
fn sign_at(x: f64, y: f64) -> Option<V3> {
    let (w, h) = SIGN;
    let out = (x.abs() - w).max(y.abs() - h);
    if out > 4.0 {
        // its shadow on the fence
        return None;
    }
    if out > 1.5 {
        return Some(INK);
    }
    if out > -1.0 {
        return Some(YELLOW_D);
    }
    if out > -3.0 {
        return Some(INK);
    }
    // four nails
    let nail = dmath::hypot(x.abs() - w + 8.0, y.abs() - h + 8.0);
    if nail < 2.6 {
        return Some(if nail < 1.2 { WHITE } else { INK });
    }
    // FLEA, painted over everything in a hurry: it runs down the board a little
    let (cs, sn) = (dmath::cos(-0.07), dmath::sin(-0.07));
    let q = (x * cs + y * sn, y * cs - x * sn);
    let flea = |q: P2| on_word("FLEA", (-20.0, -11.0), 5.0, q);
    let drip = |q: P2| {
        [(-17.5, 37.0), (12.5, 31.0), (72.5, 34.0)]
            .into_iter()
            .any(|(at, to)| (q.0 - at).abs() < 1.6 && q.1 > 10.0 && q.1 < to - 8.0)
    };
    if flea(q) || drip(q) {
        return Some(if q.1 < 6.0 { mix(PINK, PLUM, 0.25) } else { PLUM });
    }
    let near = [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0)];
    if near.into_iter().any(|(dx, dy)| flea((q.0 + dx, q.1 + dy))) {
        return Some(CREAM);
    }
    // DOG, crossed out twice
    let cross = from_line((x, y), (-93.0, 21.0), (-24.0, -7.0)).min(from_line((x, y), (-91.0, -7.0), (-26.0, 22.0)));
    if cross < 2.6 {
        return Some(PLUM);
    }
    if on_word("DOG", (-93.0, -7.0), 4.0, (x, y)) || on_word("BEWARE OF THE", (-77.0, -25.0), 2.0, (x, y)) {
        return Some(INK);
    }
    Some(if y < -h + 6.0 { mix(YELLOW, WHITE, 0.35) } else { YELLOW })
}

/// A board's own shade and its grain at `(x, y)`: what to multiply the panel by.
fn board(x: f64, y: f64) -> f64 {
    let n = (x / BOARD).floor();
    let u = x - n * BOARD;
    if !(1.5..BOARD - 1.5).contains(&u) {
        return 0.5;
    }
    let id = n as u64;
    let tone = 0.86 + 0.16 * rnd(id, 5);
    if u < 3.5 {
        return tone * 1.16;
    }
    // the grain bends round a knot
    let knot = (12.0 + 16.0 * rnd(id, 6), 60.0 + 520.0 * rnd(id, 7));
    let d = dmath::hypot(u - knot.0, (y - knot.1) * 0.45);
    if d < 3.0 {
        return tone * 0.66;
    }
    let bend = 9.0 * dmath::exp(-d / 9.0) * (u - knot.0).signum();
    let line = (u - bend + 1.4 * dmath::sin(y / 31.0 + 2.0 * n)) / 7.0;
    if line - line.floor() < 0.16 { tone * 0.86 } else { tone }
}

/// Picture `i` of [`FRAMES`] of the panel.
pub(in crate::fighters::ukulele) fn draw(base: &mut RgbF, i: usize) {
    for y in 0..base.h {
        for x in 0..base.w {
            let m = board(x as f64, y as f64);
            base.px_mut(x, y).iter_mut().for_each(|v| *v *= m);
        }
    }
    let u = i as f64 / FRAMES as f64;
    for (k, c, th) in [(0, (178.0, 56.0), -0.02), (1, (212.0, 556.0), 0.03)] {
        let mut wall = Wall { base, k };
        // where the dog has been at it: four claws, twice
        for (n, at) in [(0.0, -1.0), (1.0, 1.0)] {
            for claw in 0..4 {
                let from = (c.0 + at * 128.0 + 6.0 * f64::from(claw), c.1 + 52.0 + 12.0 * n);
                for s in 0..34 {
                    let s = f64::from(s);
                    wall.dot(from.0 - 0.32 * s, from.1 + s, ROSE);
                    wall.dot(from.0 - 0.32 * s + 1.0, from.1 + s, PLUM);
                }
            }
        }
        // the sign's shadow, then the sign
        wall.sign((c.0 + 4.0, c.1 + 6.0), th, |x, y| {
            ((x.abs() - SIGN.0).max(y.abs() - SIGN.1) < 4.0).then_some(mix(PLUM, INK, 0.6))
        });
        wall.sign(c, th, sign_at);
        // three hops along its top and one long one back
        let edge = |v: f64| (c.0 + v, c.1 - SIGN.1 - 7.0 + v * dmath::sin(th));
        let hop = |u: f64| {
            let p = 4.0 * u.rem_euclid(1.0);
            let (n, v) = (p.floor(), p - p.floor());
            let (a, b, h) = if n < 3.0 {
                (-78.0 + 52.0 * n, -26.0 + 52.0 * n, 15.0)
            } else {
                (78.0, -78.0, 24.0)
            };
            let q = edge(a + (b - a) * v);
            (q.0, (q.1 - h * dmath::sin(PI * v)).max(4.0))
        };
        for back in 1..7 {
            let q = hop(u - 0.02 * f64::from(back));
            wall.dot(q.0, q.1, CREAM);
        }
        let q = hop(u);
        for (dx, dy) in (-3..=3).flat_map(|a| (-3..=3).map(move |b| (f64::from(a), f64::from(b)))) {
            let r = dmath::hypot(dx, dy);
            if r < 3.3 {
                wall.dot(q.0 + dx, q.1 + dy, if r < 2.3 { INK } else { CREAM });
            }
        }
    }
}

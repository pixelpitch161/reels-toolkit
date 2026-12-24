//! The VS card: the herald's half is papered with crowns, its ball has its feather, and a red carpet rolls over the line between
//! the two and bumps into the enemy.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::title::Sticker;
use bf_picture::title::layout::{self, Layout};

use super::super::when::ROLLS_OVER;
use super::gear::Feather;
use super::kit::{P2, lerp, mix, polar};
use super::stamp::Stamp;
use super::tints::*;
use super::weave::runner;

/// Pixels between two crowns on the wall, along the divider and away from it.
const APART: P2 = (62.0, 50.0);

/// Whether a crown 2 wide and 1.6 tall, with its middle at the origin, is at `(x, y)` (y down).
fn crowned(x: f64, y: f64) -> bool {
    if x.abs() > 1.0 {
        return false;
    }
    if (0.42..0.8).contains(&y) {
        return x.abs() < 0.86;
    }
    // (three points, the middle one the tallest)
    (y < 0.3 && y > -0.8)
        && [(-0.68, 0.72), (0.0, 1.05), (0.68, 0.72)].iter().any(|&(c, tall)| {
            let up = (0.3 - y) / tall;
            up < 1.0 && (x - c).abs() < 0.36 * (1.0 - up)
        })
        || (y < 0.3 && y > 0.05 && x.abs() < 0.8)
}

/// Its half of the card.
pub(in crate::fighters::trumpet) fn panel(base: &mut RgbF) {
    let (side, dd, n) = (layout::side(), layout::dd(), layout::normal());
    for y in 0..H {
        for x in 0..W {
            let d = side.px(x, y)[0];
            let a = (x as f64 - 0.5 * W as f64) * dd[0] + (y as f64 - 0.5 * H as f64) * dd[1];
            let row = (d / APART.1).floor();
            let shift = if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 * APART.0 };
            let u = (a + shift).rem_euclid(APART.0) - 0.5 * APART.0;
            let v = d.rem_euclid(APART.1) - 0.5 * APART.1;
            // (upright, though the rows go along the divider)
            let (px, py) = (u * dd[0] + v * n[0], u * dd[1] + v * n[1]);
            // the lines of the paper go from crown to crown
            let (p, q) = (u / (0.5 * APART.0), v / (0.5 * APART.1));
            let net = (p.abs() + q.abs() - 1.0).abs() < 0.045;
            let on = crowned(px / 12.0, py / 12.0);
            let at = base.px_mut(x, y);
            let k = if on {
                0.74
            } else if net {
                0.86
            } else {
                continue;
            };
            for c in at {
                *c *= k;
            }
        }
    }
}

/// Behind its ball, and in front of it: the feather.
pub(in crate::fighters::trumpet) fn worn(side: usize, r: f64) -> [Img<u8>; 2] {
    let half = (2.9 * r).ceil();
    let n = 2 * half as usize + 1;
    // (where there is no word: the left ball's name is right over it)
    let (x, y, th) = if side == 0 {
        (0.82, -0.54, 0.86)
    } else {
        (0.1, -0.96, 0.05)
    };
    let mut s = Stamp::new((half, half), half);
    Feather {
        at: (half + x * r, half + y * r),
        k: r / 24.0,
        side: 1.0,
        th,
        blown: 0.1,
        clasp: true,
    }
    .draw(&mut s);
    let empty = Img::<u8>::new(n, n, 4);
    let mut front = empty.clone();
    s.onto(&mut front);
    [empty, front]
}

const FPS: f64 = 30.0;
/// Pictures after the bump.
const AFTER: usize = 8;
/// Half a picture, half the carpet's width, and how thick its roll is at first and at last.
const HALF: f64 = 236.0;
const WIDE: f64 = 27.0;
const ROLL: (f64, f64) = (19.0, 13.0);
/// Where it begins, from the enemy's ball (the left fighter's).
const BEGINS: P2 = (58.0, -216.0);

/// A roll that lies across the way `th` it goes, its middle at `c`, `thick` its radius, after `turn`.
fn roll(s: &mut Stamp, c: P2, th: f64, thick: f64, turn: f64) {
    let n = th + 0.5 * PI;
    let at = |v: f64, u: f64| polar(polar(c, n, v * WIDE * 1.06), th, u * thick);
    let band = |s: &mut Stamp, v0: f64, v1: f64, u0: f64, u1: f64, col: V3| {
        s.fill(&[at(v0, u0), at(v1, u0), at(v1, u1), at(v0, u1)], col);
    };
    band(s, -1.0, 1.0, -1.0, 1.0, RED);
    for v in [-0.81, 0.81] {
        band(s, v - 0.09, v + 0.09, -1.0, 1.0, GOLD);
    }
    // the diamonds go by, and its far side is dark
    for i in 0..3 {
        let u = (turn / PI + f64::from(i) * 0.66).rem_euclid(2.0) - 1.0;
        band(s, -0.16, 0.16, u - 0.14, u + 0.14, DRED);
    }
    for (u0, u1, k) in [(0.45, 1.0, 0.62), (-1.0, -0.72, 0.8)] {
        for (v0, v1, col) in [
            (-1.0, -0.9, RED),
            (-0.9, -0.72, GOLD),
            (-0.72, 0.72, RED),
            (0.72, 0.9, GOLD),
            (0.9, 1.0, RED),
        ] {
            band(s, v0, v1, u0, u1, mix(INK, col, k));
        }
    }
    band(s, -0.98, 0.98, -0.42, -0.24, LRED);
    s.ink();
    // its end, with the spiral
    let low = if dmath::sin(n) >= 0.0 { 1.0 } else { -1.0 };
    let e = at(low, 0.0);
    let ring = |r: f64, a: f64| {
        let (x, y) = (r * dmath::cos(a), 0.42 * r * dmath::sin(a));
        let q = polar(e, th, x);
        polar(q, n, y)
    };
    let disc: Vec<P2> = (0..20).map(|i| ring(thick, TAU * f64::from(i) / 20.0)).collect();
    s.fill(&disc, WHITE);
    for i in 0..26 {
        let q = |j: i32| {
            let u = f64::from(j) / 26.0;
            ring(thick * (0.1 + 0.76 * u), turn + 2.0 * TAU * u)
        };
        s.line(q(i), q(i + 1), 2.0, RED);
    }
    s.ink();
}

/// The carpet: over the line, and into the enemy.
pub(in crate::fighters::trumpet) fn sticker(own: usize, card: &Layout) -> Sticker {
    let foe = 1 - own;
    let ball = card.balls[foe];
    let c = (HALF, HALF);
    let m = if own == 0 { 1.0 } else { -1.0 };
    let from = (c.0 + m * BEGINS.0, c.1 + m * BEGINS.1);
    let (dx, dy) = (c.0 - from.0, c.1 - from.1);
    let long = dmath::hypot(dx, dy) - ball.r - ROLL.1;
    let th = dmath::atan2(dy, dx);
    let rolls = ((ROLLS_OVER.1 - ROLLS_OVER.0) * FPS).round() as usize;
    let pics = (0..=rolls + AFTER)
        .map(|i| {
            let u = (i as f64 / rolls as f64).min(1.0);
            let age = i as f64 - rolls as f64;
            // (it bounces off a little)
            let back = if age > 0.0 {
                9.0 * dmath::sin(PI * (age / 5.0).min(1.0))
            } else {
                0.0
            };
            let far = long * u - back;
            let thick = lerp(ROLL.0, ROLL.1, u);
            let mut s = Stamp::new(c, HALF);
            let n = th + 0.5 * PI;
            let end = polar(from, th, far);
            for v in [-1.0, 1.0] {
                // its shadow
                s.line(polar(from, n, v * WIDE), polar(end, n, v * WIDE), 5.0, INK);
            }
            s.bare();
            // the carpet
            let steps = far.max(0.0) as usize;
            for a in 0..=steps {
                for b in -(WIDE as i32) * 2..=WIDE as i32 * 2 {
                    let v = f64::from(b) / (2.0 * WIDE);
                    let q = polar(polar(from, th, a as f64), n, v * WIDE);
                    s.dot(q.0, q.1, runner(a as f64 / 44.0, v));
                }
            }
            s.ink();
            for b in 0..10 {
                // its tassels
                let q = polar(from, n, (f64::from(b) / 4.5 - 1.0) * WIDE * 0.94);
                s.line(q, polar(q, th, -6.0), 2.4, WHITE);
            }
            s.ink();
            roll(&mut s, polar(end, th, 0.2 * thick), th, thick, far / thick);
            if (0.0..4.0).contains(&age) {
                // the bump
                let at = polar(from, th, long + ROLL.1);
                for j in 0..9 {
                    let a = th + PI + (f64::from(j) - 4.0) * 0.36;
                    let (r0, r1) = (16.0 + 9.0 * age, 30.0 + 12.0 * age - 3.0 * age * age * 0.5);
                    if r1 > r0 {
                        s.line(
                            polar(at, a, r0),
                            polar(at, a, r1),
                            4.0 - 0.7 * age,
                            if j % 2 == 0 { WHITE } else { GLINT },
                        );
                    }
                }
                s.ink();
            }
            let mut out = Img::<u8>::new(2 * HALF as usize, 2 * HALF as usize, 4);
            s.onto(&mut out);
            out
        })
        .collect();
    Sticker {
        ball: foe,
        from: ROLLS_OVER.0,
        fps: FPS,
        pics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crown_has_a_foot_and_three_points() {
        assert!(crowned(0.0, 0.6) && crowned(0.0, -0.5) && crowned(0.68, 0.0) && crowned(-0.68, 0.0));
        assert!(!crowned(0.36, -0.4) && !crowned(0.0, 0.36) && !crowned(0.95, 0.6));
    }
}

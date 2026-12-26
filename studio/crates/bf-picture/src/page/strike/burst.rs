//! The shapes of a blow, drawn a pixel at a time (the better version, r02 3.4 and 3.5): the impact star in the three
//! drawings a cartoon has of it ([`Star`]), the hard ring that runs out over the page ([`wave`]) and the one frame of
//! ink behind a special's star ([`night`]). All of it has hard edges, one ink outline and at most three heats of one
//! colour; what goes away goes through the ordered dither, never by turning pale.

use bf_core::dmath::{PI, TAU, cos, sin};

use super::air::INK;
use super::geom::{P, polar, rnd};
use super::plot::{self, Canvas, S, span};
use crate::camera::V3;
use crate::config::ss;
use crate::page::glass::{NOMINAL, grain};

/// When a star's second drawing takes over from its first, when it breaks up into flying rays and when it is gone:
/// seconds after the touch.
pub(super) const DRAWN: [f64; 3] = [0.034, 0.10, 0.19];

/// An impact star.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Star {
    /// Its middle and its size in balls.
    pub(crate) at: P,
    pub(crate) r: f64,
    /// Its colour in three heats, the outer one first.
    pub(crate) heat: [V3; 3],
    pub(crate) spikes: usize,
    /// The angle the blow goes at: its spikes are longest along it and across it.
    pub(crate) way: f64,
    /// Seconds since the touch.
    pub(crate) t: f64,
    /// Whether it bursts out all round a ball that was hit from above: blunter, its heart hidden by the ball.
    pub(crate) round: bool,
    /// The round (its middle and radius in balls) none of it is drawn in: the dome it breaks on.
    pub(crate) cut: Option<(P, f64)>,
    pub(crate) seed: u64,
}

impl Star {
    /// Draws it round the screen point `c`, `q` pixels big: small and full as it touches, whole and turned a little
    /// from the second frame on, then only its rays, flying out and thinning.
    pub(super) fn draw(&self, img: &mut impl Canvas, c: S, q: f64) {
        if !(0.0..DRAWN[2]).contains(&self.t) || !(q >= 1.0 && c.0.is_finite() && c.1.is_finite()) {
            return;
        }
        let line = q / self.r.max(1e-6) / NOMINAL;
        // (each drawing: its size, how deep its notches are, how far its white heart reaches)
        let (first, whole) = if self.round {
            ((0.96, 0.62, 0.70), (1.14, 0.54, 0.62))
        } else {
            ((0.96, 0.46, 0.56), (1.22, 0.36, 0.44))
        };
        let turn = self.way + 0.17;
        if self.t < DRAWN[0] {
            let long = (!self.round).then_some(self.way + PI);
            self.pointed(img, c, q * first.0, self.way, (first.1, first.2), long, line, self.seed);
        } else if self.t < DRAWN[1] {
            let long = (!self.round).then_some(self.way + PI / 2.0);
            self.pointed(img, c, q * whole.0, turn, (whole.1, whole.2), long, line, self.seed + 1);
        } else {
            let w = (self.t - DRAWN[1]) / (DRAWN[2] - DRAWN[1]);
            if self.round {
                let (r0, r1) = (q * (0.62 + 0.42 * w), q * (1.25 + 0.32 * w));
                self.rays(img, c, (r0, r1), q * 0.20 * (1.0 - 0.55 * w), turn, line);
                return;
            }
            let (r0, r1) = (q * (0.42 + 0.62 * w), q * (1.50 + 0.42 * w));
            self.rays(img, c, (r0, r1), q * 0.30 * (1.0 - 0.55 * w), turn, line);
            if w < 0.6 {
                let heart = Star { spikes: 7, ..*self };
                heart.pointed(
                    img,
                    c,
                    q * 0.46 * (1.0 - 0.8 * w),
                    self.way,
                    (0.55, 0.60),
                    None,
                    line,
                    self.seed,
                );
            }
        }
    }

    /// The star whole, `r` pixels to its spikes, turned by `turn`: `inner` of that to its notches, `core` of it white;
    /// longer toward `long` and away from it, if there is one. `line` times two pixels of ink round it.
    #[allow(clippy::too_many_arguments)] // a drawing's own numbers
    fn pointed(
        &self,
        img: &mut impl Canvas,
        c: S,
        r: f64,
        turn: f64,
        (inner, core): (f64, f64),
        long: Option<f64>,
        line: f64,
        seed: u64,
    ) {
        let n = self.spikes.max(3);
        let shape = |r: f64, inner: f64| -> Vec<S> {
            (0..2 * n)
                .map(|i| {
                    let (a, one) = (turn + PI * i as f64 / n as f64, i as u64);
                    let k = if i % 2 == 0 {
                        // (the spikes along `long` are drawn out, sharply: the sixth power)
                        let on = long.map_or(0.0, |l| cos(a - l));
                        let six = (on * on * on) * (on * on * on);
                        (1.0 - 0.22 * rnd(seed, 40 + one)) * (1.0 + if on > 0.0 { 0.35 } else { 0.25 } * six)
                    } else {
                        inner * (1.0 + 0.16 * (rnd(seed, 140 + one) - 0.5))
                    };
                    polar(c, a, r * k)
                })
                .collect()
        };
        let whole = shape(r, inner);
        for (p, q) in whole.iter().zip(whole.iter().cycle().skip(1)) {
            plot::line(img, *p, *q, 4.0 * line.max(0.7), INK, 1.0);
        }
        plot::poly(img, &whole, self.heat[0], 1.0);
        plot::poly(img, &shape(0.74 * r, inner + 0.04), self.heat[1], 1.0);
        plot::poly(img, &shape(core * r, inner + 0.10), self.heat[2], 1.0);
    }

    /// Its rays alone, slivers from `r0` to `r1` pixels out and `wide` at their widest.
    fn rays(&self, img: &mut impl Canvas, c: S, (r0, r1): (f64, f64), wide: f64, turn: f64, line: f64) {
        let n = self.spikes.max(3);
        let across = turn + PI / 2.0;
        for i in 0..n {
            let one = i as u64;
            let a = turn + TAU * i as f64 / n as f64 + 0.18 * (rnd(self.seed, 240 + one) - 0.5);
            let on = if self.round { 0.0 } else { cos(a - across).max(0.0) };
            let six = (on * on * on) * (on * on * on);
            let end = r0 + (r1 - r0) * (1.0 - 0.25 * rnd(self.seed, 260 + one)) * (1.0 + 0.35 * six);
            let sliver = |from: f64, to: f64, w: f64| -> [S; 4] {
                let m = polar(c, a, r0 + (end - r0) * 0.35);
                let side = (-sin(a) * w, cos(a) * w);
                [
                    polar(c, a, r0 + from),
                    (m.0 + side.0, m.1 + side.1),
                    polar(c, a, r0 + (end - r0) * to),
                    (m.0 - side.0, m.1 - side.1),
                ]
            };
            let whole = sliver(0.0, 1.0, 0.5 * wide);
            for (p, q) in whole.iter().zip(whole.iter().cycle().skip(1)) {
                plot::line(img, *p, *q, 2.0 * line.max(0.7), INK, 1.0);
            }
            plot::poly(img, &whole, self.heat[0], 1.0);
            plot::poly(img, &sliver(line, 0.78, 0.28 * wide), self.heat[1], 1.0);
            if wide > 5.0 * line {
                plot::poly(img, &sliver(2.0 * line, 0.55, 0.12 * wide), self.heat[2], 1.0);
            }
        }
    }
}

/// A ring round `c` on the sheet `on`, its middle line `r` pixels out and `w` wide: white in its outer half, the deep
/// heat in its inner one, `ink` pixels of ink along both sides; `keep` of its pixels, 0 to 1, through the dither.
pub(super) fn wave(on: &mut impl Canvas, c: S, r: f64, w: f64, ink: f64, heat: &[V3; 3], keep: f64) {
    let (outer, inner) = (r + w / 2.0 + ink, (r - w / 2.0 - ink).max(0.0));
    if !(r > 0.0 && w > 0.0) || keep <= 0.0 {
        return;
    }
    let Some((xa, ya, xb, yb)) = span(on.size(), c.0 - outer, c.1 - outer, c.0 + outer, c.1 + outer) else {
        return;
    };
    for y in ya..=yb {
        let dy = y as f64 + 0.5 - c.1;
        let half = |r: f64| (r * r - dy * dy).max(0.0).sqrt();
        let (far, hole) = (half(outer), half(inner));
        for (from, to) in [(c.0 - far, c.0 - hole), (c.0 + hole, c.0 + far)] {
            let (from, to) = ((from - 1.0).max(xa as f64), (to + 1.0).min(xb as f64 + 1.0));
            let mut x = from as usize;
            while (x as f64) < to {
                let dx = x as f64 + 0.5 - c.0;
                let d = (dx * dx + dy * dy).sqrt();
                if d < outer && d >= inner && grain(x, y) < keep {
                    let col = if (d - r).abs() >= w / 2.0 {
                        INK
                    } else if d > r {
                        heat[2]
                    } else {
                        heat[0]
                    };
                    on.mix(x, y, col, 1.0);
                }
                x += 1;
            }
        }
    }
}

/// The frame of ink behind a special's star, on the sheet `on`: a disc of ink `r` pixels round `c`, breaking up at its
/// edge, `n` rays of the two outer heats standing in it from `from` pixels out.
pub(super) fn night(on: &mut impl Canvas, c: S, r: f64, from: f64, n: u32, heat: &[V3; 3], seed: u64) {
    let far = 1.04 * r;
    let Some((xa, ya, xb, yb)) = span(on.size(), c.0 - far, c.1 - far, c.0 + far, c.1 + far) else {
        return;
    };
    for y in ya..=yb {
        for x in xa..=xb {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            if grain(x, y) < 1.0 - ss(0.80 * r, far, (dx * dx + dy * dy).sqrt()) {
                on.mix(x, y, INK, 1.0);
            }
        }
    }
    for i in 0..n {
        let one = u64::from(i);
        let a = TAU * f64::from(i) / f64::from(n) + 0.16 * (rnd(seed, 300 + one) - 0.5);
        let end = r * (0.80 + 0.32 * rnd(seed, 340 + one));
        let (wide, col) = if i % 2 == 1 { (0.055, heat[0]) } else { (0.095, heat[1]) };
        plot::poly(
            on,
            &[polar(c, a, from), polar(c, a - wide, end), polar(c, a + wide, end)],
            col,
            1.0,
        );
    }
}

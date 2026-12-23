//! The glass that goes over at the K.O. (r01 3.9): the short glass nearest the blow tips toward the page, rolls a
//! little, and its fizz runs out over the music, where it stays to the end of the match.

use super::super::lit::{Tint, World, vnoise};
use super::{Cam, Layer, PAGE, Rgb, SMALL, W, bayer, by, front, hx, mix, times, tone};
use crate::config::{H, ease, ss};
use bf_core::dmath;

/// How long the glass takes to fall (seconds), how far it rolls on (radians) and how fast it comes to rest.
const FALLS: f64 = 0.24;
const ROLLS: (f64, f64) = (0.16, 5.0);
/// How far from straight at the page it may point (radians).
const ASIDE: f64 = 0.55;
/// The lying glass: how long it is, how round at its foot and at its mouth, and how deep its two ends' ellipses are.
const LONG: f64 = 125.0;
const ROUND: (f64, f64) = (36.0, 46.0);
const DEEP: (f64, f64) = (9.0, 16.0);
/// The clear glass, dark to light.
const CLEAR: [Rgb; 4] = [hx(0x24_1C_40), hx(0x5C_54_84), hx(0xA8_A0_C8), hx(0xFF_FF_FF)];
/// The puddle: how far it runs from the mouth and how wide it gets, and how long it takes to (seconds, from when the
/// glass is down).
const RUNS: (f64, f64, f64) = (270.0, 88.0, 1.5);

/// The glass that went over, in one frame.
pub(super) struct Spill {
    /// Which of the short glasses it is, and what was in it.
    pub glass: usize,
    drink: &'static [Rgb; 4],
    /// Where its foot is, and which way its mouth points (radians, from across the page downward).
    foot: (f64, f64),
    points: f64,
    /// How far it is over: 0 standing, 1 lying; and how far its fizz has run, 0 to 1.
    over: f64,
    run: f64,
}

impl Spill {
    /// The glass that has gone over in the frame of the world `w`: from the K.O. on.
    pub(super) fn of(w: &World) -> Option<Spill> {
        let (m, p) = (w.d.m(), w.d.p);
        let age = p - m.t_ko.filter(|&t| p >= t)?;
        let hit = (m.turns.iter().rev().flat_map(|turn| turn.hits.iter().rev())).find(|h| h.popped)?;
        let (x, y) = (m.balls[hit.ball].x * SMALL, m.balls[hit.ball].y * SMALL);
        let near = |i: &usize| (front::SHORTS[*i].0 - x).abs();
        let glass = (0..front::SHORTS.len()).min_by(|a, b| near(a).total_cmp(&near(b)))?;
        let foot = front::SHORTS[glass];
        let up = -dmath::PI / 2.0;
        let aims = (dmath::atan2(y - foot.1, x - foot.0) - up).clamp(-ASIDE, ASIDE);
        let fell = (age / FALLS).min(1.0);
        let since = (age - FALLS).max(0.0);
        let roll = ROLLS.0 * dmath::sin(9.0 * since) * dmath::exp(-ROLLS.1 * since);
        Some(Spill {
            glass,
            drink: front::fizz(m.seed, glass),
            foot,
            points: up + aims + roll,
            over: fell * fell,
            run: 1.0 - (1.0 - (since / RUNS.2).min(1.0)) * (1.0 - (since / RUNS.2).min(1.0)),
        })
    }

    /// Draws it in the light `t`.
    pub(super) fn draw(&self, layer: &mut Layer, cam: &Cam, t: &Tint) {
        layer.thing();
        let lit: Rgb = std::array::from_fn(|c| (t.amb[c] * 1.2 + t.key[c] * 1.05 + 0.20).min(1.05));
        let tilt = self.over * dmath::PI / 2.0;
        // as it goes over its length comes into sight and its mouth turns away
        let long = LONG * dmath::sin(tilt).max(0.02);
        let (r0, r1) = ROUND;
        let mouth = (DEEP.1 + (r1 - DEEP.1) * dmath::cos(tilt)).max(DEEP.1);
        let base = (DEEP.0 + (r0 - DEEP.0) * dmath::cos(tilt)).max(DEEP.0);
        let (ca, sa) = (dmath::cos(self.points), dmath::sin(self.points));
        let far = long + mouth + r1;
        let (c, z) = (cam.at(self.foot.0, self.foot.1), cam.z);
        let (x0, x1) = (
            (c.0 - far * z).max(0.0) as usize,
            (c.0 + far * z + 1.0).clamp(0.0, W as f64) as usize,
        );
        let (y0, y1) = (
            (c.1 - far * z).max(0.0) as usize,
            (c.1 + far * z + 1.0).clamp(0.0, H as f64) as usize,
        );
        for sy in y0..y1 {
            for sx in x0..x1 {
                if !layer.free(sx, sy) {
                    continue;
                }
                let (dx, dy) = ((sx as f64 + 0.5 - c.0) / z, (sy as f64 + 0.5 - c.1) / z);
                let (along, v) = (dx * ca + dy * sa, dy * ca - dx * sa);
                let u = along / long;
                let r = r0 + (r1 - r0) * u.clamp(0.0, 1.0);
                let ellipse = |at: f64, deep: f64, wide: f64| {
                    let (a, b) = ((along - at) / deep, v / wide);
                    a * a + b * b
                };
                let open = ellipse(long, mouth, r1);
                let body = u > 0.0 && u < 1.0 && v.abs() < r;
                if !body && open >= 1.0 && ellipse(0.0, base, r0) >= 1.0 {
                    continue;
                }
                let b = bayer(sx, sy);
                let col = if open < 1.0 {
                    // the lip round the mouth, and the dark inside
                    if ellipse(long, (mouth - 4.0).max(6.0), r1 - 5.0) >= 1.0 {
                        tone(&CLEAR, 0.80 - 0.35 * v / r1, b)
                    } else if self.over < 1.0 {
                        tone(self.drink, 0.45 - 0.3 * v / r1, b)
                    } else {
                        tone(&CLEAR, 0.18 + if v < -0.2 * r1 { 0.2 } else { 0.0 }, b)
                    }
                } else {
                    let q = v / r;
                    if v > r * 0.25 && u < 0.80 {
                        // what is left of the fizz, along its underside
                        let shine = if (q - 0.4).abs() < 0.05 { 0.3 } else { 0.0 };
                        tone(self.drink, 0.55 - 0.3 * q + shine, b)
                    } else if q.abs() > 0.92 {
                        tone(&CLEAR, 0.12, b)
                    } else {
                        let shine = if (q + 0.50).abs() < 0.10 { 0.7 } else { 0.0 };
                        tone(&CLEAR, 0.34 - 0.25 * q + shine, b)
                    }
                };
                layer.put(sx, sy, by(col, lit));
            }
        }
        layer.outline();
        layer.casts(self.foot, 60.0);
    }

    /// The lit paper `c` at the page's point (`x`, `y`), in the place's lengths, as the fizz has left it.
    pub(super) fn on(&self, x: f64, y: f64, c: Rgb) -> Rgb {
        if self.run <= 0.0 {
            return c;
        }
        let (long, wide) = (RUNS.0 * self.run, RUNS.1 * self.run.sqrt());
        let (ca, sa) = (dmath::cos(self.points), dmath::sin(self.points));
        // from just inside the page before the glass's mouth
        let from = (
            self.foot.0 + 0.9 * LONG * ca,
            (self.foot.1 + 0.9 * LONG * sa).min(PAGE.1),
        );
        let (dx, dy) = (x - from.0, y - from.1);
        let (u, v) = ((dx * ca + dy * sa) / long, (dy * ca - dx * sa) / wide);
        if !(-0.5..1.6).contains(&u) || v.abs() > 1.6 {
            return c;
        }
        let ragged = 0.9 * vnoise(x * 0.022, y * 0.022, 3) + 0.35 * vnoise(x * 0.07, y * 0.07, 4) - 0.62;
        let out = if u < 0.0 {
            dmath::hypot(3.0 * u, v)
        } else {
            dmath::hypot((u - 0.45).max(0.0) / 0.55, v / (0.35 + u.min(1.0)))
        } + ragged;
        if out >= 0.86 {
            return c;
        }
        if out >= 0.75 {
            // the wet paper's darker border
            return times(c, 1.0 - 0.28 * ss(0.86, 0.80, out));
        }
        let col = self.drink[2];
        let top = col[0].max(col[1]).max(col[2]);
        let body = vnoise(x * 0.03 + 5.0, y * 0.03, 10);
        let mut wet: Rgb =
            std::array::from_fn(|k| c[k] * (0.20 + 0.82 * col[k] / top) * (0.62 + 0.25 * body) + 0.16 * col[k]);
        if out > 0.66 {
            wet = times(wet, 0.55);
        } else if body > 0.62 && out < 0.55 {
            // the lamp's shine on it
            wet = std::array::from_fn(|k| wet[k] + 0.8 * [110.0, 84.0, 50.0][k]);
        }
        mix(c, wet, ease(self.run * 8.0))
    }
}

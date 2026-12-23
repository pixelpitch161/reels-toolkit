//! The glass that goes over at the K.O. (r01 3.9): the short glass nearest the blow tips toward the page and rolls a
//! little, its ice slides out, and its fizz runs over the music, where it stays to the end of the match.

use super::super::lit::{Tint, World, hash2, vnoise};
use super::glasses::lump;
use super::{Cam, Layer, PAGE, Rgb, SMALL, W, bayer, by, front, hx, mix, times, tone};
use crate::config::{H, ease, lerp, ss};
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
/// The glass itself, dark to light, how much of what lies under it shows through its side, and the haze its side lays
/// over that.
const GLASS: [Rgb; 4] = [hx(0x3A_2E_50), hx(0x8A_80_A0), hx(0xD8_D0_DC), hx(0xFF_FF_FF)];
const CLEAR: (f64, Rgb) = (0.62, hx(0x2C_26_38));
/// Its thick bottom (a length), and how far in from its edges its wall is seen (a share of its half width).
const BOTTOM: f64 = 14.0;
const WALL: f64 = 0.84;
/// What stays of the fizz in it: a pool from this share of its length on to its mouth, how wide at first and at last
/// (shares of the glass's width), its back end round over this share of the length.
const POOL: (f64, [f64; 2], f64) = (0.17, [0.84, 0.56], 0.20);
/// The lumps of ice: half their size, where each lies from the middle of the mouth (along the glass and across) while
/// it stands and when it is down, how far it slides out and how it lies (radians).
const LUMP: f64 = 12.0;
const LUMPS: [Lump; 2] = [
    Lump {
        from: (9.0, 11.0),
        to: (-29.0, 10.0),
        slides: 92.0,
        turn: 0.5,
    },
    Lump {
        from: (-8.0, -12.0),
        to: (-47.0, -12.0),
        slides: 34.0,
        turn: 1.2,
    },
];
/// The puddle: how far it runs from the mouth and how wide it gets, and how long it takes to (seconds, from when the
/// glass is down).
const RUNS: (f64, f64, f64) = (270.0, 88.0, 1.5);
/// The fizz's bubbles on the paper: one at a time in a square of this size, in what share of the squares at first, how
/// long until most are gone (seconds), how many come and pop in a square a second and how round the biggest gets.
const BUBBLES: (f64, f64, f64, f64, f64) = (11.0, 0.42, 5.0, 0.8, 2.7);

/// A lump of ice ([`LUMPS`]).
struct Lump {
    from: (f64, f64),
    to: (f64, f64),
    slides: f64,
    turn: f64,
}

/// The glass that went over, in one frame.
pub(super) struct Spill {
    /// Which of the short glasses it is, and what was in it.
    pub glass: usize,
    drink: &'static [Rgb; 4],
    /// Where its foot is, and which way its mouth points (radians, from across the page downward).
    foot: (f64, f64),
    points: f64,
    /// How far it is over: 0 standing, 1 lying; how long it has been down (seconds), and how far its fizz has run, 0
    /// to 1.
    over: f64,
    since: f64,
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
            since,
            run: 1.0 - (1.0 - (since / RUNS.2).min(1.0)) * (1.0 - (since / RUNS.2).min(1.0)),
        })
    }

    /// Draws it in the light `t`.
    pub(super) fn draw(&self, layer: &mut Layer, cam: &Cam, t: &Tint) {
        let lit: Rgb = std::array::from_fn(|c| (t.amb[c] * 1.2 + t.key[c] * 1.05 + 0.20).min(1.05));
        let tilt = self.over * dmath::PI / 2.0;
        // as it goes over its length comes into sight and its mouth turns away
        let long = LONG * dmath::sin(tilt).max(0.02);
        self.ice(layer, cam, long, lit);
        layer.thing();
        let (r0, r1) = ROUND;
        let mouth = (DEEP.1 + (r1 - DEEP.1) * dmath::cos(tilt)).max(DEEP.1);
        let base = (DEEP.0 + (r0 - DEEP.0) * dmath::cos(tilt)).max(DEEP.0);
        let (ca, sa) = (dmath::cos(self.points), dmath::sin(self.points));
        let (c, z) = (cam.at(self.foot.0, self.foot.1), cam.z);
        let far = (long + mouth + r1) * z;
        for (sx, sy) in around(c, far) {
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
            let side = u > 0.0 && u < 1.0 && v.abs() < r;
            if !side && open >= 1.0 && ellipse(0.0, base, r0) >= 1.0 {
                continue;
            }
            let (b, q) = (bayer(sx, sy), v / r);
            let lip = open < 1.0 && ellipse(long, (mouth - 4.0).max(6.0), r1 - 5.0) >= 1.0;
            // the pool, round at its back end, narrower as it runs out
            let back = ((u - POOL.0) / POOL.2).clamp(0.0, 1.0);
            let wide = lerp(POOL.1[0], POOL.1[1], self.run) * (back * (2.0 - back)).sqrt();
            let solid = if lip {
                Some(tone(&GLASS, 0.86 - 0.40 * q, b))
            } else if open < 1.0 && self.over < 1.0 {
                Some(tone(self.drink, 0.45 - 0.3 * q, b))
            } else if along < BOTTOM {
                let edge = if along > BOTTOM - 3.0 { -0.35 } else { 0.0 };
                Some(tone(&GLASS, 0.52 - 0.38 * q + edge, b))
            } else if q.abs() > WALL && open >= 1.0 {
                Some(tone(&GLASS, if q < 0.0 { 0.80 } else { 0.42 }, b))
            } else if (q + 0.58).abs() < 0.075 && (0.20..0.84).contains(&u) {
                Some(GLASS[3])
            } else if (q - 0.70).abs() < 0.035 && (0.35..0.90).contains(&u) {
                Some(GLASS[2])
            } else if q.abs() < wide {
                let rim = wide - q.abs();
                let v = if rim < 0.09 { 0.08 } else { 0.62 - 0.35 * q };
                let shine = if (0.09..0.17).contains(&rim) && q < 0.0 {
                    0.45
                } else {
                    0.0
                };
                Some(tone(self.drink, v + shine, b))
            } else {
                None
            };
            match solid {
                Some(col) => layer.put(sx, sy, by(col, lit)),
                None => layer.clear(sx, sy, CLEAR.0, by(CLEAR.1, lit)),
            }
        }
        layer.outline();
        layer.casts(self.foot, 60.0);
    }

    /// The ice that slides out of it, `long` as it is seen, lit by `lit`.
    fn ice(&self, layer: &mut Layer, cam: &Cam, long: f64, lit: Rgb) {
        let (ca, sa) = (dmath::cos(self.points), dmath::sin(self.points));
        for ice in &LUMPS {
            layer.thing();
            let along = long + lerp(ice.from.0, ice.to.0, self.over) + ice.slides * self.run;
            let across = lerp(ice.from.1, ice.to.1, self.over);
            let at = (
                self.foot.0 + along * ca - across * sa,
                self.foot.1 + along * sa + across * ca,
            );
            let c = cam.at(at.0, at.1);
            let turn = ice.turn + self.run;
            let (cb, sb) = (dmath::cos(turn), dmath::sin(turn));
            for (sx, sy) in around(c, 1.5 * LUMP * cam.z) {
                let (dx, dy) = ((sx as f64 + 0.5 - c.0) / cam.z, (sy as f64 + 0.5 - c.1) / cam.z);
                let (u, v) = (dx * cb + dy * sb, dy * cb - dx * sb);
                if let Some(col) = lump(u, v, LUMP, bayer(sx, sy)).filter(|_| layer.free(sx, sy)) {
                    layer.put(sx, sy, by(col, lit));
                }
            }
            layer.outline();
            layer.casts(at, 16.0);
        }
    }

    /// Whether a bubble of the fizz shows at the page's point (`x`, `y`): each grows and pops, and there are ever
    /// fewer.
    fn bubble(&self, x: f64, y: f64) -> bool {
        let (cell, many, last, often, most) = BUBBLES;
        let (i, j) = ((x / cell).floor(), (y / cell).floor());
        let age = self.since * often + hash2(i as i64, j as i64, 21);
        let (nth, grown) = (age.floor(), age - age.floor());
        let luck = |k: u64| hash2(i as i64, j as i64, 22 + 3 * nth as u64 + k);
        if luck(0) > many * dmath::exp(-self.since / last) {
            return false;
        }
        let r = most * (0.4 + 0.6 * grown);
        let (dx, dy) = (
            x - (i + 0.3 + 0.4 * luck(1)) * cell,
            y - (j + 0.3 + 0.4 * luck(2)) * cell,
        );
        let far = dmath::hypot(dx, dy);
        // a ring with the lamp in it
        far < r && (far > r - 1.1 || (dx < 0.0 && dy < 0.0 && far > 0.4))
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
        if !(-0.4..1.6).contains(&u) || v.abs() > 1.6 {
            return c;
        }
        let ragged = 0.9 * vnoise(x * 0.022, y * 0.022, 3) + 0.35 * vnoise(x * 0.07, y * 0.07, 4) - 0.62;
        let ahead = if u < 0.0 { -5.0 * u } else { (u - 0.45).max(0.0) / 0.55 };
        let out = dmath::hypot(ahead, v / (0.35 + u.clamp(0.0, 1.0))) + ragged;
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
        } else if (0.52..0.60).contains(&out) && vnoise(x * 0.05, y * 0.05, 12) > 0.45 {
            // the lamp along its edge
            wet = mix(wet, self.drink[3], 0.75);
        } else if out < 0.60 && self.bubble(x, y) {
            wet = mix(wet, self.drink[3], 0.9);
        }
        mix(c, wet, ease(self.run * 8.0))
    }
}

/// The pixels of the box `far` round the pixel point `c`, inside the frame.
fn around(c: (f64, f64), far: f64) -> impl Iterator<Item = (usize, usize)> {
    let span =
        |at: f64, most: usize| ((at - far).max(0.0) as usize)..((at + far + 1.0).clamp(0.0, most as f64) as usize);
    let (across, down) = (span(c.0, W), span(c.1, H));
    down.flat_map(move |y| across.clone().map(move |x| (x, y)))
}

//! The strikes' old shapes ([`Flat`]): flat stickers on the boards in the sizes of the sketch kit they were drawn for
//! ([`super::geo::Geo::k`]). The powers and specials not yet redrawn with [`super::fx::Fx`] still use them; the last one
//! redrawn takes this file with it.

use bf_core::dmath;

use super::fighters::RING;
use super::fx::{WHITE, dist, eo, polar};
use super::geo::Geo;
use super::pen::{INK, Pen};
use crate::bold::px;
use crate::camera::V3;

/// How far a fighter's ring reaches from its middle, in the sketch kit's pixels.
pub fn ring_reach() -> f64 {
    Geo::BALL_R * RING.1 / Geo::new(1).k()
}

/// The clear middle of a [`Flat::burst`], in the sketch kit's pixels: a fighter's ball and its ring, and a pixel more.
fn clear() -> f64 {
    ring_reach() + 1.0
}

/// The distance from `p` to the segment from `a` to `b`.
fn to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let u = if len > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dist(p, (a.0 + u * dx, a.1 + u * dy))
}

/// The distance from `p` to the triangle `tri` (0 inside it).
fn to_triangle(p: (f64, f64), tri: &[(f64, f64); 3]) -> f64 {
    let side = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let s = [side(tri[0], tri[1]), side(tri[1], tri[2]), side(tri[2], tri[0])];
    if s.iter().all(|&x| x >= 0.0) || s.iter().all(|&x| x <= 0.0) {
        return 0.0;
    }
    (0..3)
        .map(|i| to_segment(p, tri[i], tri[(i + 1) % 3]))
        .fold(f64::INFINITY, f64::min)
}

/// A pen with the stage's size: draws the sketch kit's shapes at floor points.
pub struct Flat<'a> {
    /// The pen it draws with.
    pub pen: Pen<'a>,
    /// The stage's size against the sketch kit's.
    pub k: f64,
    /// The fighters' balls on the stage (middle, radius) that a [`Flat::burst`]'s spikes and a [`Flat::shock`]'s ring
    /// keep off.
    pub clear: Vec<((f64, f64), f64)>,
}

impl Flat<'_> {
    /// A line `w` wide (kit pixels) over its dark outline.
    pub fn line(&mut self, p: (f64, f64), q: (f64, f64), w: f64, col: V3, a: f64) {
        let k = self.k;
        self.pen.line(p, q, (w + 3.0) * k, INK, a);
        self.pen.line(p, q, w * k, col, a);
    }

    /// A line through `pts`, `w` wide, over its dark outline (the whole outline first).
    pub fn path(&mut self, pts: &[(f64, f64)], w: f64, col: V3, a: f64) {
        let k = self.k;
        for pair in pts.windows(2) {
            self.pen.line(pair[0], pair[1], (w + 3.0) * k, INK, a);
        }
        for pair in pts.windows(2) {
            self.pen.line(pair[0], pair[1], w * k, col, a);
        }
    }

    /// A line with no outline.
    pub fn thin(&mut self, p: (f64, f64), q: (f64, f64), w: f64, col: V3, a: f64) {
        let k = self.k;
        self.pen.line(p, q, w * k, col, a);
    }

    /// A disc of radius `r` over its dark outline.
    pub fn disc(&mut self, c: (f64, f64), r: f64, col: V3, a: f64) {
        let k = self.k;
        self.pen.disc(c, (r + 1.5) * k, INK, a);
        self.pen.disc(c, r * k, col, a);
    }

    /// A disc with no outline.
    pub fn dot(&mut self, c: (f64, f64), r: f64, col: V3, a: f64) {
        let k = self.k;
        self.pen.disc(c, r * k, col, a);
    }

    /// A ring of radius `r`, `w` wide, over its dark outline.
    pub fn ring(&mut self, c: (f64, f64), r: f64, w: f64, col: V3, a: f64) {
        let k = self.k;
        self.pen.ring(c, r * k, (w + 3.0) * k, INK, a);
        self.pen.ring(c, r * k, w * k, col, a);
    }

    /// The part of a ring from angle `a0` to `a1`, over its dark outline.
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&mut self, c: (f64, f64), r: f64, w: f64, a0: f64, a1: f64, col: V3, a: f64) {
        let k = self.k;
        self.pen.arc(c, r * k, (w + 3.0) * k, a0, a1, INK, a);
        self.pen.arc(c, r * k, w * k, a0, a1, col, a);
    }

    /// A filled polygon in world points (not scaled), over a dark outline.
    pub fn poly(&mut self, pts: &[(f64, f64)], col: V3, a: f64) {
        if pts.len() < 3 {
            return;
        }
        let k = self.k;
        for i in 0..pts.len() {
            self.pen.line(pts[i], pts[(i + 1) % pts.len()], 2.6 * k, INK, a);
        }
        self.pen.poly(pts, col, a);
    }

    /// A soft glow of radius `r`: discs of light fading out (the kit's `glow`).
    pub fn glow(&mut self, c: (f64, f64), r: f64, col: V3, a: f64) {
        let k = self.k;
        for (s, w) in [(1.0, 0.18), (0.7, 0.22), (0.4, 0.3)] {
            self.pen.disc(c, r * s * k, col, w * a);
        }
    }

    /// A ring flattened to the floor (`sy` its height against its width) growing to radius `big` as `u` goes from
    /// 0 to 1 and fading (the kit's `shock`). It goes under the fighters it passes (stills #12), but for one standing
    /// at its middle, that it goes out round.
    pub fn shock(&mut self, c: (f64, f64), big: f64, u: f64, col: V3, sy: f64) {
        self.shock_keeping(None, c, big, u, col, sy);
    }

    /// A [`Flat::shock`] going out from the foot of the fighter whose ball's middle is `from` (a stomp, a burst round
    /// the mover, a landing): its ring stays whole round that fighter, and goes under only the others it passes.
    pub fn shock_from(&mut self, from: (f64, f64), c: (f64, f64), big: f64, u: f64, col: V3, sy: f64) {
        self.shock_keeping(Some(from), c, big, u, col, sy);
    }

    fn shock_keeping(&mut self, from: Option<(f64, f64)>, c: (f64, f64), big: f64, u: f64, col: V3, sy: f64) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let (r, a, k) = (big * eo(u), 1.0 - u, self.k);
        let pts: Vec<(f64, f64)> = (0..=32)
            .map(|i| {
                let an = f64::from(i) * dmath::TAU / 32.0;
                (c.0 + dmath::cos(an) * r * k, c.1 + dmath::sin(an) * r * k * sy)
            })
            .collect();
        let w = 7.0 * (1.0 - u);
        // no stretch of it over the ball of a fighter it passes; the one at its middle, or the one it goes out from,
        // aside
        let reach = (w + 3.0) * k / 2.0 + 2.0 * k;
        let own = |b: (f64, f64), br: f64| dist(b, c) < br / 2.0 || from.is_some_and(|f| dist(b, f) < br / 2.0);
        let pairs: Vec<[(f64, f64); 2]> = pts
            .windows(2)
            .map(|p| [p[0], p[1]])
            .filter(|p| {
                self.clear
                    .iter()
                    .all(|&(b, br)| own(b, br) || to_segment(b, p[0], p[1]) > br + reach)
            })
            .collect();
        for pair in &pairs {
            self.pen.line(pair[0], pair[1], (w + 3.0) * k, INK, a);
        }
        for pair in &pairs {
            self.pen.line(pair[0], pair[1], (w + 0.5) * k, col, a);
        }
    }

    /// A sound blast: `n` arcs travelling out from `c` along `ang`, `spread` either side, as `u` goes from 0 to 1
    /// (the kit's `cone2`).
    #[allow(clippy::too_many_arguments)]
    pub fn cone(&mut self, c: (f64, f64), ang: f64, len: f64, spread: f64, col: V3, u: f64, n: u32) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        for i in 0..n {
            let q = u * 1.3 - f64::from(i) * 0.18;
            if q <= 0.03 || q >= 1.0 {
                continue;
            }
            let (r, w) = (len * q, 3.0 + 4.0 * (1.0 - q));
            let a = ((1.0 - q) * 1.6).min(1.0);
            self.pen
                .arc(c, r, (w + 3.0) * self.k, ang - spread, ang + spread, INK, a);
            self.pen.arc(c, r, w * self.k, ang - spread, ang + spread, col, a);
        }
    }

    /// A bow slash: a crescent swept round `c` toward `ang` as `u` goes from 0 to 1 (the kit's `crescent`).
    #[allow(clippy::too_many_arguments)]
    pub fn crescent(&mut self, c: (f64, f64), ang: f64, r: f64, col: V3, u: f64, sweep: f64) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let a0 = ang - sweep / 2.0;
        let a1 = a0 + sweep * eo(u);
        let fade = ((1.0 - u) * 2.5).min(1.0);
        let k = self.k;
        for (w, col) in [(11.0, INK), (8.0, col), (3.0, WHITE)] {
            self.pen.arc(c, r * k, w * k, a0.max(a1 - 1.4), a1, col, fade);
        }
    }

    /// A star burst of `n` points, `r` out, over its dark outline (the kit's `star`).
    pub fn star(&mut self, c: (f64, f64), r: f64, n: usize, col: V3, a: f64) {
        if r <= 0.5 {
            return;
        }
        let (v, k) = (self.pen.view(), self.k);
        let (c, r) = (v.at(c), r * k * v.z);
        self.pen.raw(|s| px::ink_star(s, c, r, r * 0.4, n, 0.3, col, a));
    }

    /// A star burst landing on a fighter at `c`: `n` points reaching `r` past the fighter's ring, round a clear middle,
    /// so who was hit (its ball, its instrument and its ring's colour) shows through it (stills #12).
    pub fn burst(&mut self, c: (f64, f64), r: f64, n: usize, col: V3, a: f64) {
        if r <= 0.5 || n == 0 {
            return;
        }
        let (v, k) = (self.pen.view(), self.k);
        // a spike that would cross a fighter's ball and ring is left out (stills #12); one standing in the middle
        // keeps them all
        let (w0, w1) = (clear() * k, (clear() + 0.8 * r) * k);
        let half = dmath::PI / n as f64 * 0.55;
        let ways: Vec<f64> = (0..n)
            .map(|i| i as f64 * dmath::TAU / n as f64 + 0.3)
            .filter(|&an| {
                let tri = [polar(c, an - half, w0), polar(c, an, w1), polar(c, an + half, w0)];
                self.clear.iter().all(|&(b, br)| to_triangle(b, &tri) > br + 2.7 * k)
            })
            .collect();
        let (c, z) = (v.at(c), k * v.z);
        let (r0, r1) = (clear() * z, (clear() + 0.8 * r) * z);
        let spike = |an: f64| {
            let at = |an: f64, r: f64| (c.0 + dmath::cos(an) * r, c.1 + dmath::sin(an) * r);
            [at(an - half, r0), at(an, r1), at(an + half, r0)]
        };
        self.pen.raw(|s| {
            for &an in &ways {
                px::ink_poly(s, &spike(an), col, a);
            }
        });
    }

    /// `n` chips flying out from `c` about `reach` far, `age` seconds after the strike, gone after `life`; `seed` picks
    /// their ways (the kit's `chips`).
    #[allow(clippy::too_many_arguments)]
    pub fn chips(&mut self, c: (f64, f64), age: f64, life: f64, n: u64, seed: u64, reach: f64, col: V3) {
        let (v, k) = (self.pen.view(), self.k);
        let c = v.at(c);
        self.pen
            .raw(|s| px::chips(s, c, age, life, n, reach * k * v.z, seed, col));
    }

    /// A small eighth note at `c`, `s` high.
    pub fn note(&mut self, c: (f64, f64), s: f64, col: V3, a: f64) {
        let k = self.k * s / 10.0;
        let head = (c.0 - 2.0 * k, c.1 + 3.0 * k);
        let top = (c.0 + 1.5 * k, c.1 - 7.0 * k);
        self.pen.line((top.0, head.1), top, 4.5 * k, INK, a);
        self.pen.line(top, (top.0 + 5.0 * k, top.1 + 3.0 * k), 4.5 * k, INK, a);
        self.pen.disc(head, 4.6 * k, INK, a);
        self.pen.line((top.0, head.1), top, 2.0 * k, col, a);
        self.pen.line(top, (top.0 + 5.0 * k, top.1 + 3.0 * k), 2.0 * k, col, a);
        self.pen.disc(head, 3.4 * k, col, a);
    }
}

#[cfg(test)]
mod tests {
    use super::super::pen::View;
    use super::*;
    use crate::img::{Img, Rgb8};

    /// The pixels a shock from the foot of the ball at `me` (radius 16) draws on black, `others` standing about,
    /// `from` saying whether it goes out from that fighter ([`Flat::shock_from`]) or is a plain [`Flat::shock`].
    fn shock_px(me: (f64, f64), others: &[(f64, f64)], from: bool) -> usize {
        let mut img: Rgb8 = Img::new(360, 640, 3);
        let pen = Pen::new(&mut img, View::frame(180.0, 320.0, 1.0));
        let clear = [me].iter().chain(others).map(|&b| (b, 16.0)).collect();
        let mut fx = Flat { pen, k: 1.0, clear };
        let foot = (me.0, me.1 + 0.45 * 16.0 + 6.0);
        if from {
            fx.shock_from(me, foot, 54.0, 0.1, [250.0, 40.0, 40.0], 0.6);
        } else {
            fx.shock(foot, 54.0, 0.1, [250.0, 40.0, 40.0], 0.6);
        }
        img.data.chunks(3).filter(|p| p.iter().any(|&v| v > 0)).count()
    }

    /// Round 3: a shock going out from a fighter's foot keeps its ring whole round that fighter (as it is drawn with
    /// no one about), and still goes under the others it passes.
    #[test]
    fn a_shock_from_a_fighters_foot_keeps_its_ring_round_it() {
        let me = (180.0, 300.0);
        let alone = shock_px(me, &[], true);
        assert!(alone > 100, "{alone} px");
        // whole round its own fighter, with another far off
        assert_eq!(shock_px(me, &[(180.0, 600.0)], true), alone);
        // where a plain shock from below its middle broke
        let plain = shock_px(me, &[], false);
        assert!(plain < alone, "a plain shock: {plain} px of {alone}");
        // and broken round another on its ring (at the ring's right end, 14.6 px out)
        let other = shock_px(me, &[(180.0 + 14.6, 313.2)], true);
        assert!(other < alone, "past another: {other} px of {alone}");
    }
}

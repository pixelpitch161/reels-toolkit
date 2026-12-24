//! The ghost of the haunted pipes: out of one of them, right through whoever is in the way, and head first into the next.

use super::super::prelude::*;
use super::pipes::{HIGH, NIGHT};
use super::soft;

type P2 = (f64, f64);

pub const GHOST: V3 = [226.0, 246.0, 240.0];
pub const SLIME: V3 = [92.0, 236.0, 150.0];

/// When it leaves its pipe, and when it is in the next one. (On the big beat it is in the first one's ball.)
pub const LEAVES: f64 = -0.45;
const DIVES: f64 = 0.5;

/// How high the mouth at the top of a pipe is over the boards.
const TOP: f64 = HIGH * std::f64::consts::SQRT_2;

/// Its flight, as the rules have it.
pub struct Flight {
    /// Through whom it flies.
    pub through: Vec<usize>,
    /// Where it leaves, whom it hits first and last there, and where the new pipe is.
    from: P2,
    first: P2,
    last: P2,
    pub to: P2,
}

impl Flight {
    pub fn of(s: &Scene, p: &Played) -> Option<Flight> {
        let t = p.told("flies")?;
        let at = |i: usize| t.sq.get(i).map(|&q| s.at(q));
        let foot = |v: Option<&usize>| v.map(|&v| s.foot(v));
        Some(Flight {
            first: foot(t.who.first())?,
            last: foot(t.who.last())?,
            through: t.who.clone(),
            from: at(0)?,
            to: at(1)?,
        })
    }

    /// Where on its way fighter number `i` of those it flies through is reached: the beat.
    pub fn meets(&self, s: &Scene, i: usize) -> f64 {
        let Some(&v) = self.through.get(i) else { return 0.0 };
        let long = dist(self.first, self.to).max(1.0);
        DIVES * (dist(self.first, s.foot(v)) / long).min(1.0)
    }

    /// Where its head is at beat `b`: a point in the air.
    fn at(&self, b: f64) -> P3 {
        if b < 0.0 {
            // out of the top, and down on the first one
            let u = seg(b, LEAVES, 0.0);
            let (x, y) = along(self.from, self.first, dmath::pow(u, 1.5));
            let h = lerp(TOP + 20.0, MID, soft(seg(u, 0.12, 0.9))) + 26.0 * bump(seg(u, 0.0, 0.4));
            return (x, y, h);
        }
        let u = seg(b, 0.0, DIVES);
        let (one, two) = (dist(self.first, self.last), dist(self.last, self.to));
        let z = one / (one + two).max(1.0);
        let (x, y) = if u < z {
            along(self.first, self.last, u / z)
        } else {
            along(self.last, self.to, (u - z) / (1.0 - z))
        };
        let v = seg(u, z, 1.0);
        let h = lerp(MID, TOP + 40.0, soft(seg(v, 0.1, 0.8)));
        (x, y, h - 60.0 * seg(v, 0.82, 1.0) * seg(v, 0.82, 1.0))
    }

    /// The ghost at beat `b`, with a tail as long as the way it came.
    pub fn draw(&self, fx: &mut Fx, b: f64) {
        /// How long ago the end of its tail was where its head is now, beats.
        const TAIL: f64 = 0.34;
        if !(LEAVES..DIVES + TAIL).contains(&b) {
            return;
        }
        let head = self.at(b);
        let page = Place::facing(head, 0.0);
        let on = |p: P3| {
            let y = (p.2 - head.2 - p.1 + head.1) * std::f64::consts::FRAC_1_SQRT_2;
            (p.0 - head.0, y)
        };
        // (it is thin where it comes out, and where it goes in)
        let thin = |b: f64| seg(b, LEAVES, LEAVES + 0.12) * (1.0 - seg(b, DIVES - 0.1, DIVES + 0.02));
        let size = thin(b);
        let wide = |i: usize, r: f64| r * thin(b - TAIL * i as f64 / 9.0).max(0.24);
        let ahead = on(self.at((b + 0.05).min(DIVES)));
        let back = on(self.at(b - 0.05));
        let way = dmath::atan2(ahead.1 - back.1, ahead.0 - back.0);
        let (c, d) = (dmath::cos(way), dmath::sin(way));
        let tail: Vec<P2> = (0..=9)
            .map(|i| {
                let u = f64::from(i) / 9.0;
                let (x, y) = on(self.at((b - TAIL * u).max(LEAVES)));
                let off = 13.0 * u * wave(2.2 * b - 1.1 * u);
                (x - d * off, y + c * off)
            })
            .collect();
        let mut ghost = Tool::new(page);
        ghost
            .taper(&tail[5..], wide(5, 17.0), 4.0, SLIME)
            .taper(&tail[2..=5], wide(2, 27.0), wide(5, 17.0), mix(GHOST, SLIME, 0.6))
            .taper(&tail[..=2], wide(0, 36.0), wide(2, 27.0), mix(GHOST, SLIME, 0.18));
        if size > 0.1 {
            let k = size;
            let p = |x: f64, y: f64| (k * x, k * y);
            // two arms stretched out, a round head, and a howl
            for side in [-1.0, 1.0] {
                let hand = p(52.0 * c - 24.0 * side * d, 52.0 * d + 24.0 * side * c);
                ghost.rod(p(-26.0 * side * d, 26.0 * side * c), hand, 8.5 * k, GHOST);
            }
            ghost
                .dot((0.0, 0.0), 40.0 * k, GHOST)
                .oval(p(-11.0, 16.0), 20.0 * k, 14.0 * k, WHITE)
                .flat();
            let (x, y) = (10.0 * c, 8.0 * d);
            for side in [-1.0, 1.0] {
                ghost.oval(p(x + 13.5 * side, y + 7.0), 7.6 * k, 12.0 * k, NIGHT).flat();
            }
            ghost.oval(p(x, y - 17.0), 10.5 * k, 13.0 * k, NIGHT).flat();
        }
        fx.tool(ghost);
        fx.glow(head, 96.0, SLIME, 0.5 * size);
        fx.lit(up((head.0, head.1), 90.0), SLIME, 1.5 * size, 230.0);
    }
}

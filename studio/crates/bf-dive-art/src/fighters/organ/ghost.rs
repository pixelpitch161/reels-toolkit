//! The ghost of the haunted pipes: out of one of them, right through whoever is in the way, and head first into the next.

use super::super::prelude::*;
use super::pipes::{HIGH, NIGHT, tall};
use super::sleeper::{PALE, PALE_DARK, PALE_LIT};
use super::soft;

type P2 = (f64, f64);

/// The light round it.
pub const SLIME: V3 = [92.0, 236.0, 150.0];

/// When it leaves its pipe, and when it is in the next one. (On the big beat it is in the first one's ball.)
pub const LEAVES: f64 = -0.45;
const DIVES: f64 = 0.5;
/// So long after its head all of it is in there.
const GONE: f64 = 0.24;

/// How long it is from the middle of its head to its hem, and half of how wide.
const LONG: f64 = 118.0;
const WIDE: f64 = 42.0;
/// So far across from where the light lies on it it is dark, against [`WIDE`].
const DARK: f64 = 1.4;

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
    /// How much of their height the Organ's own pipes have.
    pub high: f64,
    /// How high the mouths are that it leaves and dives into, and how far over them it goes.
    leaves: (f64, f64),
    dives: (f64, f64),
}

impl Flight {
    pub fn of(s: &Scene, p: &Played) -> Option<Flight> {
        let t = p.told("flies")?;
        let at = |i: usize| t.sq.get(i).map(|&q| s.at(q));
        let foot = |v: Option<&usize>| v.map(|&v| s.foot(v));
        // (the Organ's pipes stay low before whoever is hit behind them, one square away or two)
        let own = s.foot(p.who);
        let clear = |v: &usize| {
            let foe = s.foot(*v);
            let back = own.1 - foe.1;
            if (foe.0 - own.0).abs() >= 75.0 || !(30.0..250.0).contains(&back) {
                1.0
            } else if back < 150.0 {
                0.5
            } else {
                0.72
            }
        };
        let high = t.who.iter().map(clear).fold(tall(s, own), f64::min);
        let (from, to) = (at(0)?, at(1)?);
        let leaves = if dist(from, own) < 30.0 { high } else { tall(s, from) };
        // (at the back of the stage there is little room over a pipe)
        let mouth = |q: P2, k: f64| {
            let h = k * TOP;
            (h, (headroom(s, up(q, 0.0)) - h).clamp(14.0, 50.0))
        };
        Some(Flight {
            high,
            leaves: mouth(from, leaves),
            dives: mouth(to, tall(s, to)),
            first: foot(t.who.first())?,
            last: foot(t.who.last())?,
            through: t.who.clone(),
            from,
            to,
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
            let h = lerp(self.leaves.0, MID, soft(seg(u, 0.12, 0.9))) + self.leaves.1 * bump(seg(u, 0.0, 0.5));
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
        let (mouth, over) = self.dives;
        let h = lerp(MID, mouth + over, soft(seg(v, 0.05, 0.75)));
        (x, y, h - over * seg(v, 0.8, 1.0) * seg(v, 0.8, 1.0))
    }

    /// The ghost at beat `b`: a bedsheet with a howling face. All of it follows the way that its head went; it is thin
    /// where it is squeezed out of its pipe, and where the next one swallows it.
    pub fn draw(&self, fx: &mut Fx, b: f64) {
        if !(LEAVES..DIVES + GONE).contains(&b) {
            return;
        }
        let head = self.at(b.min(DIVES));
        let way = Way::of(self, head);
        // so far its head has come, and that much of the sheet is between the two pipes
        let far = if b < DIVES {
            way.far(b)
        } else {
            way.long() + LONG * (b - DIVES) / GONE
        };
        let (near, hem) = ((far - way.long()).max(0.0), far.min(LONG));
        if hem - near < 3.0 {
            return;
        }
        let free = |s: f64| soft(s / 110.0).min(soft((way.long() - s) / 110.0));
        let slim = |s: f64| lerp(0.42, 1.0, free(s));
        // the middle of the sheet `d` behind its head: the more of it is behind, the more it hangs and waves
        let spine = |d: f64| {
            let (s, u) = (far - d, d / LONG);
            let (x, y) = way.drawn(s);
            let waves = 9.0 * u * wave(1.9 * b - 1.0 * u);
            (x, y + free(s) * (waves - 40.0 * u * u))
        };
        let back = |d: f64| {
            let (p, q) = (spine((d - 6.0).max(near)), spine((d + 6.0).min(hem)));
            let l = dist(p, q).max(1e-6);
            ((q.0 - p.0) / l, (q.1 - p.1) / l)
        };
        // a point of the sheet: `d` behind its head and `a` across, -1 on its right side and 1 on its left one
        let sheet = |d: f64, a: f64| {
            let (m, t) = (spine(d), back(d));
            let w = a * WIDE * slim(far - d) * (1.0 + 0.2 * d / LONG);
            (m.0 + t.1 * w, m.1 - t.0 * w)
        };
        // how far across the light lies on it there: it comes from the upper left
        let light = |d: f64| {
            let t = back(d);
            -0.5 * t.1 - 0.87 * t.0
        };
        let mut ghost = Tool::new(Place::facing(head, 0.0));
        let ahead = back(near);
        let (c, d) = (-ahead.0, -ahead.1);
        let k = slim(far) * seg(way.long() - far, 0.0, 34.0) * seg(far, 0.0, 22.0);
        let face = spine(near);
        let p = |x: f64, y: f64| (face.0 + k * x, face.1 + k * y);
        // its two arms reach out for whoever is before it, under its chin
        let reach = k * seg(c.abs(), 0.35, 0.8);
        let belly = if c < 0.0 { (-d, c) } else { (d, -c) };
        let arm = |tool: &mut Tool, up: f64, long: f64| {
            let from = spine((40.0 * k).clamp(near, hem));
            let from = (from.0 + 28.0 * k * belly.0, from.1 + 28.0 * k * belly.1 + up * k);
            let on = |x: f64, y: f64| (from.0 + reach * (c * x), from.1 + reach * (d * x + y));
            tool.taper(
                &[from, on(0.6 * long, 5.0), on(long, 1.0), on(long + 9.0, -11.0)],
                11.0 * k,
                8.0 * k,
                PALE,
            );
        };
        if reach > 0.1 {
            arm(&mut ghost, 15.0, 92.0);
        }
        // the sheet: one side of it dark, and the light along the other
        const N: u32 = 9;
        let at = |i: u32| lerp(near, hem, f64::from(i) / f64::from(N));
        for i in 0..N {
            let (u, v) = (at(i), at(i + 1));
            let (p, q) = (light(u), light(v));
            let mut strip = |(a, c): P2, (z, d): P2, col: V3| {
                ghost
                    .slab(&[sheet(u, a), sheet(v, c), sheet(v, d), sheet(u, z)], col)
                    .flat();
            };
            strip((-1.0, -1.0), (1.0, 1.0), PALE);
            let dark = |l: f64, side: f64| (side * (l * side + DARK)).clamp(-1.0, 1.0);
            strip((-1.0, -1.0), (dark(p, -1.0), dark(q, -1.0)), PALE_DARK);
            strip((dark(p, 1.0), dark(q, 1.0)), (1.0, 1.0), PALE_DARK);
            strip(
                (0.7 * p - 0.15, 0.7 * q - 0.15),
                (0.7 * p + 0.15, 0.7 * q + 0.15),
                PALE_LIT,
            );
        }
        // and its hem in rags, as soon as it is out
        let out = seg(far, LONG, LONG + 30.0) * slim(far - LONG);
        if out > 0.0 {
            let (t, l) = (back(hem), light(hem));
            for (a, tip, z, long) in [
                (-1.0, -0.95, -0.55, 28.0),
                (-0.6, -0.3, 0.02, 36.0),
                (-0.02, 0.36, 0.64, 33.0),
                (0.6, 0.98, 1.0, 26.0),
            ] {
                let long = out * (long + 4.0 * wave(1.7 * b + 0.4 * tip));
                let end = sheet(hem, tip);
                let end = (end.0 + long * t.0, end.1 + long * t.1);
                let col = if (tip - l).abs() > DARK - 0.15 { PALE_DARK } else { PALE };
                ghost.slab(&[sheet(hem - 6.0, a), end, sheet(hem - 6.0, z)], col).flat();
            }
        }
        if k > 0.05 {
            ghost
                .dot(face, WIDE * k, PALE_DARK)
                .flat()
                .dot(p(-3.0, 5.0), (WIDE - 5.0) * k, PALE)
                .flat()
                .oval(p(-14.0, 26.0), 15.0 * k, 9.0 * k, PALE_LIT)
                .flat();
            if reach > 0.1 {
                arm(&mut ghost, 0.0, 80.0);
            }
            // two big eyes, and under them a mouth wide open
            let (x, y) = (9.0 * c, 5.0 * d);
            for side in [-1.0, 1.0] {
                ghost
                    .oval(p(x + 15.0 * side, y + 11.0), 8.4 * k, 12.5 * k, NIGHT)
                    .flat();
            }
            let mouth = [
                (-15.0, -8.0),
                (15.0, -8.0),
                (13.0, -19.0),
                (6.0, -27.0),
                (-6.0, -27.0),
                (-13.0, -19.0),
            ];
            ghost.slab(&mouth.map(|q| p(x + q.0, y + q.1)), NIGHT).flat();
        }
        fx.tool(ghost);
        fx.glow(head, 96.0, SLIME, 0.22 * k);
        fx.lit(up((head.0, head.1), 90.0), SLIME, 1.1 * k, 230.0);
    }
}

/// The way of a ghost on the page round where its head is, in steps: how far it is to each of them, and where that is.
struct Way(Vec<(f64, P2)>);

impl Way {
    const STEPS: usize = 48;

    fn of(f: &Flight, head: P3) -> Way {
        let mut steps: Vec<(f64, P2)> = Vec::with_capacity(Way::STEPS + 1);
        for i in 0..=Way::STEPS {
            let p = f.at(lerp(LEAVES, DIVES, i as f64 / Way::STEPS as f64));
            let y = (p.2 - head.2 - p.1 + head.1) * std::f64::consts::FRAC_1_SQRT_2;
            let on = (p.0 - head.0, y);
            let far = steps.last().map_or(0.0, |l| l.0 + dist(l.1, on));
            steps.push((far, on));
        }
        Way(steps)
    }

    /// How long it is.
    fn long(&self) -> f64 {
        self.0.last().map_or(0.0, |l| l.0)
    }

    /// How much of it is done at beat `b`.
    fn far(&self, b: f64) -> f64 {
        let x = seg(b, LEAVES, DIVES) * Way::STEPS as f64;
        let i = (x as usize).min(Way::STEPS - 1);
        lerp(self.0[i].0, self.0[i + 1].0, x - i as f64)
    }

    /// Where a sheet is that is drawn along it, after `far`: it cuts the corners.
    fn drawn(&self, far: f64) -> P2 {
        let r = far.min(self.long() - far).clamp(0.0, 30.0);
        let (x, y) = [-1.0, -0.5, 0.0, 0.5, 1.0]
            .map(|k| self.at(far + k * r))
            .iter()
            .fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
        (x / 5.0, y / 5.0)
    }

    /// Where it is after `far`.
    fn at(&self, far: f64) -> P2 {
        let i = self.0.partition_point(|l| l.0 < far).clamp(1, Way::STEPS);
        let (a, z) = (self.0[i - 1], self.0[i]);
        along(a.1, z.1, ((far - a.0) / (z.0 - a.0).max(1e-6)).clamp(0.0, 1.0))
    }
}

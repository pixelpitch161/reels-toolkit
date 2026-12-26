//! The mountain of sweets: it grows load by load out of the broken star, the enemy's top still looks out of it, and the
//! children carry it off.

use bf_core::dmath::{self, TAU};

use super::act::Scene;
use super::can::{Can, PLAIN, Paper};
use super::kit::{W2, deep, lerp, lerp2, rnd, ss};
use super::marks;
use super::sprites::{Lay, sweet};

/// How wide it is to each side on the picture, how deep to us and away from us, and how high (ring units).
const WIDE: f64 = 1.78;
const DEEP: f64 = 1.05;
const HIGH: f64 = 0.98;
/// How many sweets are seen of it.
const GRAINS: usize = 128;
/// Seconds one falls, and seconds one needs to go when a child has it.
const FALLS: f64 = 0.2;
const GOES: f64 = 0.16;

/// One sweet of it: where it lies (to the right on the picture, to us, high; ring units), which it is and how it lies, with
/// which load it comes, and when it goes among the others (0 to 1).
#[derive(Clone, Copy, Debug)]
struct Grain {
    x: f64,
    y: f64,
    h: f64,
    which: i64,
    th: f64,
    load: usize,
    late: f64,
    goes: f64,
}

/// The mountain.
#[derive(Clone, Debug, Default)]
pub(super) struct Heap {
    grains: Vec<Grain>,
    /// When each load comes; when the children begin with it and when it is gone.
    loads: Vec<f64>,
    taken: (f64, f64),
}

/// How high its surface is there.
fn surface(x: f64, y: f64) -> f64 {
    let d = (x / WIDE) * (x / WIDE) + (y / DEEP) * (y / DEEP);
    HIGH * (1.0 - d).max(0.0).sqrt()
}

/// The place in the ring, `x` to the right on the picture and `y` to us from `at`.
pub(super) fn beside(at: W2, x: f64, y: f64) -> W2 {
    let k = std::f64::consts::FRAC_1_SQRT_2;
    [at[0] + (x + y) * k, at[1] + (y - x) * k]
}

impl Heap {
    pub(super) fn new(loads: Vec<f64>, taken: (f64, f64)) -> Heap {
        let mut grains: Vec<Grain> = (0..GRAINS)
            .map(|i| {
                let sd = 1500 + 11 * i as u64;
                // (evenly over it, by the golden angle)
                let r = ((i as f64 + 0.5) / GRAINS as f64).sqrt();
                let a = 2.399_963 * i as f64 + 0.5 * rnd(sd, 1);
                let (x, y) = (WIDE * r * dmath::cos(a), DEEP * r * dmath::sin(a));
                Grain {
                    x,
                    y,
                    h: surface(x, y) * (0.9 + 0.16 * rnd(sd, 2)),
                    which: (rnd(sd, 3) * 10.0) as i64,
                    th: 1.5 * (rnd(sd, 4) - 0.5),
                    load: 0,
                    late: rnd(sd, 5),
                    goes: rnd(sd, 6),
                }
            })
            .collect();
        // the lowest come first and go last
        grains.sort_by(|a, b| a.h.total_cmp(&b.h));
        let n = loads.len().max(1);
        for (i, g) in grains.iter_mut().enumerate() {
            let u = i as f64 / GRAINS as f64;
            g.load = ((u * 8.0) as usize).min(7);
            g.goes = lerp(1.0 - u, g.goes, 0.3);
        }
        grains.retain(|g| g.load < n);
        // and those further back are drawn first
        grains.sort_by(|a, b| (a.y - 0.4 * a.h).total_cmp(&(b.y - 0.4 * b.h)));
        Heap { grains, loads, taken }
    }

    /// How much of it is there (0 to 1).
    pub(super) fn much(&self, t: f64) -> f64 {
        let n = self.loads.iter().map(|l| ss(*l, l + 0.24, t)).sum::<f64>() / 8.0;
        n * (1.0 - ss(self.taken.0, self.taken.1, t))
    }

    /// How high one stands who stands on it at `q`, when it lies at `at`.
    pub(super) fn height(&self, at: W2, q: W2, t: f64) -> f64 {
        let k = std::f64::consts::FRAC_1_SQRT_2;
        let (dx, dy) = (q[0] - at[0], q[1] - at[1]);
        surface((dx - dy) * k, (dx + dy) * k) * self.much(t) * 0.85
    }

    /// The sweets themselves: `front`: those before the enemy's middle, or those behind it. `from`: how high they fall from.
    pub(super) fn draw(&self, s: &Scene<'_>, at: W2, from: f64, front: bool, on: &mut dyn Paper) {
        let much = self.much(s.t);
        if front && much > 0.05 {
            // what is under them, so that nobody looks through
            let c = s.px(at, 0.0);
            let one = s.px(beside(at, 1.0, 0.0), 0.0).0 - c.0;
            let w = one * WIDE * 0.93 * much.sqrt();
            let mut under = Can::round(c, w + 3.0, w + 3.0);
            let m = under.mask(|x, y| {
                let (u, v) = ((x - c.0) / w, y - c.1);
                let high = 0.56 * one * much * (1.0 - u * u).max(0.0).sqrt();
                let low = 0.78 * one * DEEP * much.sqrt() * (1.0 - u * u).max(0.0).sqrt();
                u.abs() < 1.0 && v > -high && v < low
            });
            under.part(&m, b'P', PLAIN);
            under.outline();
            under.lay(on);
        }
        for g in self.grains.iter().filter(|g| (g.y >= -0.12) == front) {
            let Some((q, h, k, th, _)) = self.grain(g, s.t, at, from).filter(|g| !g.4) else {
                continue;
            };
            lay(s, on, g.which, q, h, k, th);
        }
    }

    /// Those that are still in the air, or on their way with a child.
    pub(super) fn draw_loose(&self, s: &Scene<'_>, at: W2, from: f64, on: &mut dyn Paper) {
        for g in &self.grains {
            if let Some((q, h, k, th, true)) = self.grain(g, s.t, at, from) {
                lay(s, on, g.which, q, h, k, th);
            }
        }
    }

    /// Where a sweet is: its place, how high, how big, how it is turned, and whether it is loose.
    fn grain(&self, g: &Grain, t: f64, at: W2, from: f64) -> Option<(W2, f64, f64, f64, bool)> {
        let t0 = self.loads.get(g.load)? + 0.02 + 0.13 * g.late;
        let age = t - t0;
        if age < 0.0 {
            return None;
        }
        let there = beside(at, g.x, g.y);
        let gone = lerp(self.taken.0, self.taken.1 - GOES, g.goes);
        if t >= gone {
            let v = (t - gone) / GOES;
            return (v < 1.0).then(|| (there, g.h + 0.9 * v, 1.0 - ss(0.5, 1.0, v), g.th + 3.0 * v, true));
        }
        if age < FALLS {
            let v = age / FALLS;
            let q = lerp2(at, there, v);
            let spin = g.th + TAU * (1.0 - v) * if g.late > 0.5 { 1.0 } else { -1.0 };
            return Some((q, lerp(from, g.h, v * v), 1.0, spin, true));
        }
        // it sinks in a little when it lands, and the next load makes it jump
        let jolt: f64 = self
            .loads
            .iter()
            .map(|l| t - l - 0.12)
            .filter(|a| (0.0..0.16).contains(a))
            .map(|a| 0.1 * super::gear::hop(a / 0.16))
            .sum();
        Some((
            there,
            g.h - 0.1 * (1.0 - ss(0.0, 0.1, age - FALLS)) + jolt * g.late,
            1.0,
            g.th,
            false,
        ))
    }

    /// Its shadow.
    pub(super) fn shade(&self, s: &Scene<'_>, at: W2, on: &mut dyn Paper) {
        let k = self.much(s.t).sqrt();
        for x in [-0.8, 0.0, 0.8] {
            marks::shade(on, s.cam(), beside(at, x * k, 0.12), 1.12 * k, 0.3);
        }
    }

    pub(super) fn deep(&self, s: &Scene<'_>, at: W2) -> f64 {
        deep(s.cam(), beside(at, 0.0, 0.3), 0.7)
    }
}

/// One sweet.
pub(super) fn lay(s: &Scene<'_>, on: &mut dyn Paper, which: i64, q: W2, h: f64, k: f64, th: f64) {
    if k < 0.08 {
        return;
    }
    let c = s.px(q, h);
    sweet(which).draw(
        on,
        c,
        &Lay {
            th,
            k: (k, k),
            ..Lay::default()
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_grows_and_is_carried_off() {
        let h = Heap::new((0..8).map(|i| 5.0 + 0.1 * f64::from(i)).collect(), (7.0, 8.0));
        assert_eq!(h.grains.len(), GRAINS);
        assert!(h.much(4.9) == 0.0 && (h.much(6.5) - 1.0).abs() < 1e-9 && h.much(8.0) < 1e-9);
        let at = [0.0, 0.0];
        assert!(h.height(at, at, 6.5) > 0.7 && h.height(at, [3.0, 0.0], 6.5) == 0.0);
        let there = |t: f64| h.grains.iter().filter(|g| h.grain(g, t, at, 3.0).is_some()).count();
        assert_eq!((there(4.9), there(6.5), there(8.0)), (0, GRAINS, 0));
        // (a K.O. between two loads leaves a smaller one)
        assert!(Heap::new(vec![5.0, 5.1], (7.0, 8.0)).much(6.0) < 0.3);
        assert_eq!(Heap::new(Vec::new(), (7.0, 8.0)).much(6.0), 0.0);
    }
}

//! Its drill: steel, with three yellow stripes that wind round it, on the wide white bell it comes out of.

use super::facets::{Cut, Pose, Stone};
use crate::fighters::prelude::*;

const STEEL: Stone = Stone([238.0, 244.0, 255.0], [148.0, 160.0, 190.0], [72.0, 80.0, 112.0]);
const DEEP: Stone = Stone([92.0, 98.0, 126.0], [52.0, 56.0, 80.0], [30.0, 30.0, 50.0]);
const GROOVE: Stone = Stone([150.0, 158.0, 186.0], [92.0, 100.0, 130.0], [48.0, 52.0, 78.0]);
const YELLOW: Stone = Stone([255.0, 226.0, 84.0], [244.0, 172.0, 20.0], [160.0, 90.0, 16.0]);
/// What the lamps make of it when it points up at them: no paler than this.
const LAMPS: V3 = [0.8, 0.82, 0.88];
const FIBER: Stone = Stone([255.0, 254.0, 248.0], [226.0, 222.0, 220.0], [146.0, 142.0, 164.0]);

/// How long and how thick it is at size 1, from the bell on.
pub const LONG: f64 = 128.0;
const THICK: f64 = 37.0;

/// How thick it is so far along it.
const SHAPE: [(f64, f64); 11] = [
    (0.0, 1.0),
    (0.1, 0.96),
    (0.2, 0.9),
    (0.3, 0.83),
    (0.4, 0.74),
    (0.5, 0.64),
    (0.6, 0.53),
    (0.7, 0.41),
    (0.8, 0.28),
    (0.9, 0.14),
    (1.0, 0.0),
];

/// Draws it with the middle of its bell at `at`, pointing the way `dir`, turned by `spin`, `size` big. What of it is under
/// the boards isn't seen (or lower than `floor`).
pub fn drill(fx: &mut Fx, at: P3, dir: P3, spin: f64, size: f64, floor: Option<f64>) {
    if size < 0.06 {
        return;
    }
    let pose = Pose::axis(at, dir, 0.0, size);
    let mut cut = Cut::new();
    // three flutes, each with a wide steel edge, a groove and a yellow edge
    const FLUTE: [(f64, f64); 4] = [(0.0, 1.0), (0.42, 1.0), (0.58, 0.66), (0.76, 1.0)];
    const N: usize = FLUTE.len() * 3;
    let ring = |i: usize| -> Vec<P3> {
        let (u, r) = SHAPE[i];
        (0..N)
            .map(|j| {
                let (part, out) = FLUTE[j % FLUTE.len()];
                let turn = ((j / FLUTE.len()) as f64 + part) / 3.0 + 1.15 * u;
                let a = turn * dmath::TAU + spin;
                let r = THICK * r * out;
                (LONG * u, r * dmath::cos(a), r * dmath::sin(a))
            })
            .collect()
    };
    let lamps = lerp(1.0, 0.0, seg(dir.2, 0.0, 0.7));
    let dim = |Stone(a, b, c): Stone| {
        let a = std::array::from_fn(|i| a[i] * lerp(LAMPS[i], 1.0, lamps));
        Stone(mix(a, b, 0.35 * (1.0 - lamps)), b, c)
    };
    cut.part(3.0);
    for i in 0..SHAPE.len() - 1 {
        let (p, q) = (ring(i), ring(i + 1));
        for j in 0..N {
            let k = (j + 1) % N;
            let stone = match j % FLUTE.len() {
                0 => STEEL,
                1 => DEEP,
                2 => GROOVE,
                _ => YELLOW,
            };
            cut.face(&pose, &[p[j], p[k], q[k], q[j]], dim(stone));
        }
    }
    // the bell
    cut.part(3.0);
    let rings = [(-20.0, 20.0), (-9.0, 30.0), (-3.0, 47.0), (3.0, 50.0), (4.0, 40.0)];
    let rings: Vec<(P3, f64, f64)> = rings.map(|(a, r)| ((a, 0.0, 0.0), r, r)).to_vec();
    cut.loft(&pose, &rings, 14, |_, _, _| FIBER);
    // (which of the two hides the other)
    let toward = dir.1 + dir.2;
    cut.nearer(if toward > 0.0 { -60.0 } else { 60.0 } * size);
    let mid = Pose::axis(at, dir, 0.0, size).at((0.4 * LONG, 0.0, 0.0));
    cut.draw(fx, mid, floor);
}

//! The Dad's camera, while it runs.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;

use super::{add, count, puff, ring, trimmed};

/// Pictures a second: an old one, with a spring.
const PICTURES: f64 = 18.0;

/// The film runs through it for `secs`: a tooth a picture, and the little wheels.
pub(in super::super) fn whirr(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs.max(0.1));
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let turns = 1.0 + 0.35 * dmath::sin(TAU * PICTURES * t);
            0.1 * turns * (dmath::sin(TAU * 610.0 * t) + 0.6 * dmath::sin(TAU * 1235.0 * t))
        })
        .collect();
    let tooth = ring(count(0.02), 0.0, &[(1650.0, 1.0, 0.004), (2900.0, 0.6, 0.003)]);
    for j in 0..(secs * PICTURES) as u64 {
        let t = j as f64 / PICTURES;
        add(&mut x, &tooth, t, if j % 2 == 0 { 0.8 } else { 0.62 });
        add(
            &mut x,
            &puff(count(0.02), 1800.0, 7000.0, 0.004, seed + j),
            t + 0.012,
            0.3,
        );
    }
    trimmed(x, 0.02, 0.05)
}

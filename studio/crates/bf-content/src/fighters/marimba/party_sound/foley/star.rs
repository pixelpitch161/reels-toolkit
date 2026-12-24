//! The star of EVERYBODY'S TURN: the little one, and the one as big as the ring.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

use super::{add, count, creak, fall, mix, pressed, puff, ring, rip, trimmed};

/// *Tik.* The whole might of the Marimba on the little star.
pub(in super::super) fn tik(seed: u64) -> Vec<f64> {
    let n = count(0.08);
    let paper = ring(n, 0.0, &[(1720.0, 1.0, 0.007), (2950.0, 0.4, 0.004)]);
    trimmed(
        mix(n, &[(&paper, 1.0), (&puff(n, 2500.0, 8000.0, 0.002, seed), 0.2)]),
        0.0006,
        0.01,
    )
}

/// The one as big as the ring comes down on its rope for `secs`: cardboard, paper fringes, and a rope that was not made for
/// this.
pub(in super::super) fn descent(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let paper = synth::bp(&synth::noise(seed, n), 500.0, 3800.0, 2);
    let mut turn = 0.0;
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let t = i as f64 / SRF;
            turn += (96.0 - 38.0 * u) / SRF;
            let low: f64 = (1..=8)
                .map(|h| dmath::sin(TAU * f64::from(h) * turn) / f64::from(h).sqrt())
                .sum();
            let sway = 0.6 + 0.4 * dmath::sin(TAU * 3.1 * t);
            (0.3 * low + 0.6 * paper[i] * sway) * (0.25 + 0.75 * u)
        })
        .collect();
    add(&mut x, &creak(secs, -0.7, seed + 1), 0.0, 0.5);
    trimmed(x, 0.03, 0.05)
}

/// It swings through the ring, a wrecking ball: `secs` of air.
pub(in super::super) fn swing(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let low = synth::bp(&synth::noise(seed, n), 90.0, 420.0, 2);
    let high = synth::bp(&synth::noise(seed + 1, n), 500.0, 2400.0, 2);
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let near = dmath::pow(u, 2.2) * (1.0 - u).min(0.12) / 0.12;
            (low[i] * 1.6 + 0.6 * high[i] * u) * near
        })
        .collect();
    trimmed(x, 0.01, 0.03)
}

/// And hits: a cardboard box as big as a house.
pub(in super::super) fn bowl(seed: u64) -> Vec<f64> {
    let n = count(0.8);
    let mut x = fall(n, 170.0, 52.0, 0.05, 0.16);
    let board = ring(n, 0.002, &[(233.0, 1.0, 0.07), (447.0, 0.7, 0.05), (870.0, 0.4, 0.03)]);
    add(&mut x, &board, 0.0, 1.25);
    add(&mut x, &puff(n, 200.0, 2800.0, 0.025, seed), 0.0, 0.9);
    add(&mut x, &rip(0.35, seed + 1), 0.03, 0.3);
    trimmed(pressed(x, 2.4), 0.0008, 0.1)
}

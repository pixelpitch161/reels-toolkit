//! The sounds of scenery, made from what makes them: wood is a few short modes of a board and the knock that wakes them,
//! glass is many small bells that start at once and go on dropping, a creak is wood that sticks and slips. Mono, at the
//! mix's rate, peaking at 1.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

use super::bits::rnd;

/// `x` brought to a peak of 1.
fn level(mut x: Vec<f64>) -> Vec<f64> {
    let p = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= p);
    x
}

fn silence(secs: f64) -> Vec<f64> {
    vec![0.0; (secs * SRF) as usize]
}

/// Adds a struck mode to `x`: from `at` seconds, `f` Hz, dying away over `decay` seconds, `g` loud.
fn mode(x: &mut [f64], at: f64, f: f64, decay: f64, g: f64) {
    let from = (at * SRF) as usize;
    let n = ((decay * 7.0) * SRF) as usize;
    for (i, v) in x.iter_mut().skip(from).take(n).enumerate() {
        let t = i as f64 / SRF;
        // (a knock takes a moment to get in: no click)
        let a = (t / 0.0008).min(1.0);
        *v += g * a * dmath::sin(TAU * f * t) * dmath::exp(-t / decay);
    }
}

/// Adds a puff of noise between `lo` and `hi` Hz to `x`.
fn puff(x: &mut [f64], at: f64, lo: f64, hi: f64, decay: f64, g: f64, seed: u64) {
    let from = (at * SRF) as usize;
    let n = (((decay * 7.0) * SRF) as usize).min(x.len().saturating_sub(from));
    if n < 64 {
        return;
    }
    let y = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    for (i, (v, y)) in x[from..].iter_mut().zip(&y).enumerate() {
        *v += g * y * dmath::exp(-(i as f64) / SRF / decay);
    }
}

/// A knock of wood on wood in `x`; `size` 1 is a door, more is bigger and lower.
fn knock(x: &mut [f64], at: f64, size: f64, g: f64, seed: u64) {
    for (i, (f, d, a)) in [
        (310.0, 0.05, 1.0),
        (640.0, 0.034, 0.8),
        (1120.0, 0.022, 0.62),
        (1870.0, 0.014, 0.5),
        (2900.0, 0.009, 0.34),
    ]
    .into_iter()
    .enumerate()
    {
        let f = f * (0.93 + 0.14 * rnd(seed, i as u64)) / size;
        mode(x, at, f, d * size.sqrt(), a * g);
    }
    puff(x, at, 900.0, 7000.0, 0.006, 1.6 * g, seed + 5);
}

/// CLACK: a board snaps upright.
pub(super) fn clack(size: f64, seed: u64) -> Vec<f64> {
    let mut x = silence(0.32);
    knock(&mut x, 0.0, size, 1.0, seed);
    knock(&mut x, 0.028, size * 0.8, 0.4, seed + 1);
    level(x)
}

/// A piston valve going down: a small metal click and its felt.
pub(super) fn valve(seed: u64) -> Vec<f64> {
    let mut x = silence(0.09);
    mode(&mut x, 0.0, 2300.0 + 300.0 * rnd(seed, 1), 0.006, 1.0);
    mode(&mut x, 0.0, 5100.0, 0.003, 0.5);
    mode(&mut x, 0.022, 420.0, 0.012, 0.6);
    puff(&mut x, 0.0, 2000.0, 9000.0, 0.002, 0.8, seed);
    level(x)
}

/// A whole front lands flat: the floor's boom, the board's slap, everything on it jumping once more. `size` 1 is a house.
pub(super) fn slam(size: f64, seed: u64) -> Vec<f64> {
    let secs = 0.9 * size.max(1.0);
    let mut x = silence(secs);
    // the boom: air pushed out from under it and the floor's own low note
    let n = x.len();
    let mut ph = 0.0;
    for (i, v) in x.iter_mut().enumerate().take(n) {
        let t = i as f64 / SRF;
        let f = (44.0 + 62.0 * dmath::exp(-t / 0.045)) / size.sqrt();
        ph += f / SRF;
        *v += 1.5 * dmath::sin(TAU * ph) * dmath::exp(-t / (0.16 * size)) * (t / 0.002).min(1.0);
    }
    // the slap of the boards
    for i in 0..9u64 {
        let f = 105.0 * dmath::pow(1.47, i as f64) * (0.92 + 0.16 * rnd(seed, i)) / size.sqrt();
        mode(&mut x, 0.0, f, (0.1 / (1.0 + 0.35 * i as f64)) * size.sqrt(), 0.52);
    }
    puff(&mut x, 0.0, 250.0, 6000.0, 0.03, 2.6, seed + 20);
    puff(&mut x, 0.0, 120.0, 900.0, 0.12 * size, 1.4, seed + 21);
    // what stood on it lands again
    for i in 0..6u64 {
        let at = 0.07 + 0.3 * rnd(seed, 40 + i);
        knock(
            &mut x,
            at,
            0.7 + 0.6 * rnd(seed, 50 + i),
            0.2 * (1.0 - at),
            seed + 60 + i,
        );
    }
    level(x)
}

/// Big wood leaning over: it sticks and slips, faster and higher as it goes, over `secs`.
pub(super) fn creak(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = silence(secs + 0.15);
    let (mut t, mut i) = (0.0, 0u64);
    while t < secs {
        let u = t / secs;
        let rate = 16.0 + 62.0 * u * u + 9.0 * dmath::sin(t * 13.0);
        let g = (0.35 + 0.65 * u) * (0.6 + 0.8 * rnd(seed, i));
        let up = 1.0 + 0.55 * u;
        for (f, d, a) in [
            (390.0, 0.017, 1.0),
            (735.0, 0.012, 0.8),
            (1290.0, 0.008, 0.6),
            (2350.0, 0.005, 0.4),
        ] {
            mode(&mut x, t, f * up * (0.97 + 0.06 * rnd(seed, i + 500)), d, a * g);
        }
        t += (0.75 + 0.5 * rnd(seed, i + 900)) / rate;
        i += 1;
    }
    level(x)
}

/// A pane breaks: the blow, a hundred small bells, and the last of them still dropping. `size` 1 is the first pane.
pub(super) fn glass(size: f64, seed: u64) -> Vec<f64> {
    let secs = 1.25;
    let mut x = silence(secs);
    puff(&mut x, 0.0, 2600.0, 12000.0, 0.045, 3.0, seed);
    puff(&mut x, 0.02, 5200.0, 15000.0, 0.16, 1.1, seed + 1);
    mode(&mut x, 0.0, 180.0 / size, 0.05, 1.2);
    for i in 0..110u64 {
        let r = |n: u64| rnd(seed * 7 + 3, i * 5 + n);
        // most at once, then fewer and fewer
        let at = if i < 38 { 0.03 * r(0) } else { 0.04 + 0.85 * r(0) * r(0) };
        let f = 1500.0 * dmath::pow(6.4, r(1)) / size.sqrt();
        let d = 0.02 + 0.13 * r(2) * r(2);
        let g = (0.3 + 0.5 * r(3)) * dmath::exp(-at / 0.42) * if i < 38 { 0.8 } else { 1.0 };
        mode(&mut x, at, f, d, g);
        mode(&mut x, at, f * 2.76, d * 0.5, g * 0.4);
    }
    level(x)
}

/// *Tink.*
pub(super) fn tink() -> Vec<f64> {
    let mut x = silence(0.9);
    for (f, d, g) in [(3520.0, 0.16, 1.0), (5840.0, 0.1, 0.55), (9130.0, 0.06, 0.4)] {
        mode(&mut x, 0.0, f, d, g);
        mode(&mut x, 0.09, f * 1.19, d * 0.5, g * 0.35);
    }
    mode(&mut x, 0.17, 6900.0, 0.03, 0.22);
    level(x)
}

/// The ropes let go: a big slack string, plucked, its pitch wobbling as it settles.
pub(super) fn twang(seed: u64) -> Vec<f64> {
    let secs = 0.95;
    let n = (secs * SRF) as usize;
    let mut ph = 0.0;
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let f = 78.0
                * (1.0 + 0.55 * dmath::exp(-t / 0.05))
                * (1.0 + 0.09 * dmath::exp(-t / 0.4) * dmath::sin(TAU * 11.0 * t));
            ph += f / SRF;
            let mut v = 0.0;
            for h in 1..12 {
                let h = f64::from(h);
                v += dmath::sin(TAU * ph * h) / h * dmath::exp(-t * (2.6 + 1.5 * h));
            }
            v * (t / 0.0015).min(1.0)
        })
        .collect();
    puff(&mut x, 0.0, 300.0, 2400.0, 0.018, 0.9, seed);
    level(x)
}

/// A door slams: its frame, its panel, the latch.
pub(super) fn door(seed: u64) -> Vec<f64> {
    let mut x = silence(0.5);
    for (f, d, g) in [(86.0, 0.09, 1.3), (143.0, 0.07, 1.0), (227.0, 0.045, 0.7)] {
        mode(&mut x, 0.0, f * (0.96 + 0.08 * rnd(seed, 1)), d, g);
    }
    knock(&mut x, 0.0, 1.25, 0.9, seed);
    puff(&mut x, 0.0, 200.0, 2600.0, 0.03, 1.5, seed + 3);
    mode(&mut x, 0.034, 1900.0, 0.008, 0.35);
    mode(&mut x, 0.034, 3300.0, 0.005, 0.25);
    level(x)
}

/// A door shaken from behind, for `secs`, harder and harder.
pub(super) fn rattle(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = silence(secs + 0.2);
    let n = (secs / 0.042).max(1.0) as u64;
    for i in 0..n {
        let u = i as f64 / n as f64;
        let g = 0.35 + 0.65 * u;
        knock(
            &mut x,
            secs * u + 0.006 * rnd(seed, i),
            0.95,
            g * if i % 2 == 0 { 1.0 } else { 0.6 },
            seed + i,
        );
    }
    level(x)
}

/// A flower pot meets the floor.
pub(super) fn pot(seed: u64) -> Vec<f64> {
    let mut x = silence(0.6);
    for (f, d, g) in [
        (880.0, 0.03, 1.0),
        (1430.0, 0.022, 0.8),
        (2210.0, 0.016, 0.7),
        (3350.0, 0.01, 0.5),
    ] {
        mode(&mut x, 0.0, f, d, g);
    }
    puff(&mut x, 0.0, 700.0, 6000.0, 0.02, 1.2, seed);
    for i in 0..10u64 {
        let at = 0.03 + 0.22 * rnd(seed, i);
        mode(
            &mut x,
            at,
            1500.0 + 2600.0 * rnd(seed, i + 30),
            0.012,
            0.35 * (1.0 - 3.0 * at),
        );
    }
    level(x)
}

/// The house claps, for `secs`: many hands, all at once and then fewer.
pub(super) fn applause(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = silence(secs + 0.1);
    let hand: Vec<Vec<f64>> = (0..5u64)
        .map(|j| {
            let n = (0.03 * SRF) as usize;
            let lo = 700.0 + 260.0 * j as f64;
            synth::bp(&synth::noise(seed + j, n), lo, lo * 2.6, 2)
                .iter()
                .enumerate()
                .map(|(i, v)| v * dmath::exp(-(i as f64) / SRF / 0.006))
                .collect()
        })
        .collect();
    let n = (secs * 170.0) as u64;
    for i in 0..n {
        let at = secs * rnd(seed + 9, i);
        let u = at / secs;
        let g = (u / 0.12).min(1.0) * dmath::pow(1.0 - u, 0.8) * (0.4 + 0.6 * rnd(seed + 9, i + 5000));
        let h = &hand[(i % 5) as usize];
        let from = (at * SRF) as usize;
        for (v, y) in x[from.min(n_at(secs))..].iter_mut().zip(h) {
            *v += g * y;
        }
    }
    level(x)
}

fn n_at(secs: f64) -> usize {
    (secs * SRF) as usize
}

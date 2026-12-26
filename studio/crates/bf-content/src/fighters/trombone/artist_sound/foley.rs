//! What the Artist's moves need besides its horn: wet paint, bristles, a slide's tube on glass, wood, canvas, and one steam
//! train. All made here; every function gives mono samples at [`SRF`] that start and end in silence and peak at 1, and the
//! same call gives the same samples.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

fn count(secs: f64) -> usize {
    ((secs.clamp(0.005, 12.0) * SRF) as usize).max(64)
}

/// `x` with its highest peak at 1, its first `a` and its last `z` seconds faded.
fn trimmed(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let peak = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    let n = x.len();
    for (i, v) in x.iter_mut().enumerate() {
        let (from, left) = (i as f64 / SRF, (n - 1 - i) as f64 / SRF);
        *v *= (from / a).min(1.0) * (left / z).min(1.0) / peak;
    }
    x
}

/// Adds `y` times `g` into `x` from `at` seconds on (what does not fit is left out).
fn add(x: &mut [f64], y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    for (a, b) in x.iter_mut().skip(from).zip(y) {
        *a += g * b;
    }
}

/// A number from 0 to 1 for each of `n` things.
fn spread(seed: u64, n: usize) -> Vec<f64> {
    synth::noise(seed, n)
        .iter()
        .map(|v| {
            let u = v * 7.31;
            u - u.floor()
        })
        .collect()
}

/// A drop falling into something wet: a short note that leaps up, from `f` Hz.
pub(super) fn drop(f: f64) -> Vec<f64> {
    let n = count(0.07);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            turn += f * (1.0 + 1.7 * (t / 0.07) * (t / 0.07)) / SRF;
            dmath::sin(TAU * turn) * dmath::exp(-t / 0.022)
        })
        .collect();
    trimmed(x, 0.002, 0.01)
}

/// SPLAT: a flat wet slap, the squelch of the bristles, and drops falling after it. `size` 1 is a brush of paint; more is
/// lower and longer.
pub(super) fn splat(size: f64, seed: u64) -> Vec<f64> {
    let secs = 0.34 * size;
    let n = count(secs + 0.12);
    let mut x = vec![0.0; n];
    // the slap: everything at once, gone at once
    let slap = synth::bp(&synth::noise(seed, n), 260.0 / size, 3800.0, 2);
    for (i, (v, s)) in x.iter_mut().zip(&slap).enumerate() {
        let t = i as f64 / SRF;
        *v += s * (dmath::exp(-t / (0.016 * size)) + 0.28 * dmath::exp(-t / (0.075 * size)));
    }
    // the squelch: a mouth of paint closing, its tone sliding down
    let body = synth::bp(&synth::noise(seed + 1, n), 160.0, 900.0, 2);
    let mut turn = 0.0;
    for (i, v) in x.iter_mut().enumerate() {
        let t = i as f64 / SRF;
        turn += (120.0 + 380.0 * dmath::exp(-t / 0.05)) / size / SRF;
        *v += (0.55 * dmath::sin(TAU * turn) + 0.6 * body[i]) * dmath::exp(-t / (0.06 * size)) * (t / 0.004).min(1.0);
    }
    let (when, high) = (spread(seed + 2, 6), spread(seed + 3, 6));
    for j in 0..6 {
        add(&mut x, &drop(500.0 + 900.0 * high[j]), 0.07 + secs * when[j], 0.13);
    }
    trimmed(x, 0.0004, 0.03)
}

/// A brush drawn over canvas for `secs`: hundreds of wet hairs, each letting go for itself. `wide` 1 is a stroke; less is
/// thinner and higher.
pub(super) fn stroke(secs: f64, wide: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let (lo, hi) = (420.0 / wide.max(0.2), 4200.0 / wide.max(0.2).sqrt());
    let hiss = synth::bp(&synth::noise(seed, n), lo, hi.min(9000.0), 2);
    // (the hairs: a slow flutter in it)
    let hairs = synth::lp(&synth::noise(seed + 1, n), 38.0, 2);
    let most = hairs.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let hump = (u / 0.16).min(1.0) * dmath::pow(1.0 - u, 0.7);
            hiss[i] * hump * (0.62 + 0.38 * hairs[i] / most)
        })
        .collect();
    trimmed(x, 0.004, 0.02)
}

/// A squeak: a thumb rubbed over wet glass, from `a` Hz to `b` Hz.
pub(super) fn squeak(secs: f64, a: f64, b: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let rub = synth::bp(&synth::noise(seed, n), 1200.0, 6000.0, 2);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            turn += (a + (b - a) * u) * (1.0 + 0.012 * dmath::sin(TAU * 27.0 * u * secs)) / SRF;
            let s = dmath::sin(TAU * turn);
            let tone = s + 0.4 * dmath::sin(2.0 * TAU * turn) + 0.2 * s * s * s;
            (tone + 0.25 * rub[i]) * dmath::sin(0.5 * TAU * u).max(0.0)
        })
        .collect();
    trimmed(x, 0.004, 0.008)
}

/// BONK: the bend of the slide on glass, a hollow brass tube. `size` 1 is a poke; more is lower and rings longer.
pub(super) fn bonk(size: f64, seed: u64) -> Vec<f64> {
    let n = count(0.5 * size);
    let f = 430.0 / size;
    let click = synth::bp(&synth::noise(seed, n), 1800.0, 7000.0, 2);
    let modes = [
        (1.0, 1.0, 0.075),
        (2.32, 0.55, 0.05),
        (4.25, 0.42, 0.11),
        (6.63, 0.2, 0.05),
    ];
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let tube: f64 = modes
                .iter()
                // (it is knocked out of shape for a moment: the pitch dips and comes back)
                .map(|(r, g, d)| {
                    let turn = f * r * (t + 0.0025 * dmath::exp(-t / 0.012));
                    g * dmath::sin(TAU * turn) * dmath::exp(-t / (d * size))
                })
                .sum();
            tube + 0.5 * click[i] * dmath::exp(-t / 0.003)
        })
        .collect();
    add(
        &mut x,
        &synth::thud(0.2 * size, 210.0 / size, 90.0 / size, seed + 1),
        0.0,
        0.9,
    );
    trimmed(x, 0.0006, 0.02)
}

/// Wood on wood: a beam `heft` heavy comes down (1: a picture frame's side).
pub(super) fn beam(heft: f64, seed: u64) -> Vec<f64> {
    let n = count(0.4 * heft);
    let f = 190.0 / heft;
    let click = synth::bp(&synth::noise(seed, n), 900.0, 5200.0, 2);
    let modes = [
        (1.0, 1.0, 0.05),
        (2.41, 0.7, 0.032),
        (4.2, 0.45, 0.02),
        (6.9, 0.25, 0.012),
    ];
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let wood: f64 = modes
                .iter()
                .map(|(r, g, d)| g * dmath::sin(TAU * f * r * t) * dmath::exp(-t / (d * heft)))
                .sum();
            wood + 0.7 * click[i] * dmath::exp(-t / 0.005)
        })
        .collect();
    add(
        &mut x,
        &synth::thud(0.3 * heft, 130.0 / heft, 52.0 / heft, seed + 1),
        0.0,
        0.8,
    );
    trimmed(x, 0.0006, 0.02)
}

/// The floor's answer to something heavy: a boom with enough over 100 Hz in it to be heard on a phone.
pub(super) fn boom(heft: f64, seed: u64) -> Vec<f64> {
    let secs = 0.55 * heft;
    let mut x = vec![0.0; count(secs + 0.1)];
    add(&mut x, &synth::thud(secs, 110.0, 38.0, seed), 0.0, 1.0);
    add(&mut x, &synth::thud(0.45 * secs, 320.0, 120.0, seed + 1), 0.0, 0.6);
    let grit = synth::bp(&synth::noise(seed + 2, count(0.12)), 700.0, 4200.0, 2);
    let grit: Vec<f64> = grit
        .iter()
        .enumerate()
        .map(|(i, v)| v * dmath::exp(-(i as f64) / (0.018 * SRF)))
        .collect();
    add(&mut x, &grit, 0.0, 1.1);
    trimmed(x, 0.0006, 0.03)
}

/// Something pulled off something wet: a pop.
pub(super) fn pop(seed: u64) -> Vec<f64> {
    let n = count(0.12);
    let wet = synth::bp(&synth::noise(seed, n), 600.0, 3200.0, 2);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            turn += (240.0 + 900.0 * (t / 0.05).min(1.0)) / SRF;
            let suck = 0.4 * wet[i] * (t / 0.04).min(1.0) * dmath::exp(-(t - 0.04).max(0.0) / 0.01);
            suck + dmath::sin(TAU * turn) * (t / 0.03).min(1.0) * dmath::exp(-(t - 0.03).max(0.0) / 0.016)
        })
        .collect();
    trimmed(x, 0.003, 0.01)
}

/// A canvas in the wind, and flat on the floor at the end of `secs`.
pub(super) fn flop(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(secs + 0.4)];
    add(&mut x, &synth::whoosh(secs, 180.0, 1500.0, true, seed), 0.0, 0.4);
    let n = count(0.35);
    let slap = synth::bp(&synth::noise(seed + 1, n), 150.0, 1900.0, 2);
    let slap: Vec<f64> = slap
        .iter()
        .enumerate()
        .map(|(i, v)| v * dmath::exp(-(i as f64) / (0.045 * SRF)))
        .collect();
    add(&mut x, &trimmed(slap, 0.0005, 0.02), secs, 0.9);
    add(&mut x, &beam(1.2, seed + 2), secs, 0.7);
    trimmed(x, 0.01, 0.03)
}

/// One breath of a steam train: chuff. `open` 0 is far off in a tunnel, 1 right here.
pub(super) fn chuff(open: f64, seed: u64) -> Vec<f64> {
    let n = count(0.24);
    let steam = synth::bp(&synth::noise(seed, n), 190.0, 700.0 + 2600.0 * open, 2);
    let x = steam
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = i as f64 / SRF;
            v * (t / 0.007).min(1.0) * dmath::exp(-t / 0.055)
        })
        .collect();
    trimmed(x, 0.002, 0.04)
}

/// Iron wheels for `secs`, coming (louder toward the end) or going.
pub(super) fn wheels(secs: f64, coming: bool, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let low = synth::bp(&synth::noise(seed, n), 55.0, 330.0, 2);
    let iron = synth::bp(&synth::noise(seed + 1, n), 1400.0, 3200.0, 2);
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let near = if coming { u * u } else { (1.0 - u) * (1.0 - u) };
            // (the joints of the rails: two knocks, and a gap)
            let t = i as f64 / SRF;
            let joint = (t * 5.2).fract();
            let knock =
                dmath::exp(-joint / 0.05) + 0.7 * dmath::exp(-(joint - 0.24).max(0.0) / 0.05) * f64::from(joint > 0.24);
            near * (low[i] * (0.7 + 0.5 * knock) + 0.14 * iron[i] * (0.3 + knock))
        })
        .collect();
    trimmed(x, 0.02, 0.05)
}

/// A machine that goes backwards: one beep of `secs` at `f` Hz.
pub(super) fn beep(f: f64, secs: f64) -> Vec<f64> {
    let n = count(secs);
    let x = (0..n)
        .map(|i| {
            let s = dmath::sin(TAU * f * i as f64 / SRF);
            s + 0.22 * dmath::sin(3.0 * TAU * f * i as f64 / SRF)
        })
        .collect();
    trimmed(x, 0.006, 0.012)
}

/// A clown's nose, squeezed: honk.
pub(super) fn honk(f: f64) -> Vec<f64> {
    let n = count(0.26);
    let mut turn = 0.0;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            turn += f * (1.0 - 0.22 * (t / 0.26)) / SRF;
            let u = turn.fract();
            (2.0 * u - 1.0) + if u < 0.24 { 0.8 } else { -0.25 }
        })
        .collect();
    let mut x = synth::bp(&raw, 380.0, 1500.0, 2);
    for (i, v) in x.iter_mut().enumerate() {
        let t = i as f64 / SRF;
        *v *= (t / 0.008).min(1.0) * dmath::exp(-(t - 0.12).max(0.0) / 0.03);
    }
    trimmed(x, 0.002, 0.02)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sound is there, at its level, and starts and ends without a click.
    #[test]
    fn they_sound_and_do_not_click() {
        for (name, x) in [
            ("drop", drop(700.0)),
            ("splat", splat(1.0, 5)),
            ("big splat", splat(1.8, 5)),
            ("stroke", stroke(0.4, 1.0, 5)),
            ("thin stroke", stroke(0.1, 0.3, 5)),
            ("squeak", squeak(0.2, 900.0, 1200.0, 5)),
            ("bonk", bonk(1.0, 5)),
            ("beam", beam(1.0, 5)),
            ("boom", boom(1.5, 5)),
            ("pop", pop(5)),
            ("flop", flop(0.2, 5)),
            ("chuff", chuff(0.5, 5)),
            ("wheels", wheels(0.8, true, 5)),
            ("beep", beep(1000.0, 0.1)),
            ("honk", honk(300.0)),
        ] {
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(peak <= 1.0 + 1e-9 && peak > 0.5, "{name}: {peak}");
            assert!(x[0].abs() < 0.03, "{name} starts at {}", x[0]);
            let end = x[x.len() - 24..].iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(end < 0.05, "{name} ends at {end}");
        }
    }
}

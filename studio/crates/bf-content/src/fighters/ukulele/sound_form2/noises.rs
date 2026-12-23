//! What is not a string: the small box knocked with a thumb, a fingernail, fingertips; ropes that creak, an iron post, a
//! fuse, a cannon, and the biggest sneeze there is.
//!
//! Nothing here is a recording. Every function gives mono samples at [`SRF`] that start and end in silence and peak at
//! [`TOP`]; the same call gives the same samples.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;
use bf_sound::synth;

use super::super::look::form2::rnd;
use super::strings::add;

/// What every sound here peaks at.
pub(super) const TOP: f64 = 0.9;

fn len(secs: f64) -> usize {
    ((secs.clamp(0.01, 12.0) * SRF) as usize).max(16)
}

/// Smoothly from 0 to 1 as `u` goes from 0 to 1.
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `x` peaking at [`TOP`], its first `a` and its last `z` seconds faded.
fn trimmed(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
    let g = if peak > 1e-9 { TOP / peak } else { 0.0 };
    let n = x.len();
    for (i, v) in x.iter_mut().enumerate() {
        let (from, left) = (i as f64 / SRF, (n - 1 - i) as f64 / SRF);
        *v *= g * ease(from / a.max(1e-5)) * ease(left / z.max(1e-5));
    }
    x
}

/// Something struck: `modes` (pitch in Hz, how long it rings, how loud), and `click` of noise between `lo` and `hi` Hz.
fn struck(secs: f64, modes: &[(f64, f64, f64)], (click, lo, hi): (f64, f64, f64), seed: u64) -> Vec<f64> {
    let n = len(secs);
    let hiss = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let ring: f64 = modes
                .iter()
                .map(|(f, d, g)| g * dmath::sin(TAU * f * t) * dmath::exp(-t / d))
                .sum();
            ring + click * hiss[i] * dmath::exp(-t / 0.004)
        })
        .collect();
    trimmed(x, 0.0004, 0.25 * secs)
}

/// The thumb on the small box: a round, hollow, wooden knock, `size` 0 (a fingertip) to 1 (all the hand).
pub(super) fn knock(size: f64, seed: u64) -> Vec<f64> {
    let size = size.clamp(0.0, 1.0);
    let f = (250.0 - 70.0 * size) * (0.97 + 0.06 * rnd(seed, 1));
    let modes = [
        (f, 0.035 + 0.03 * size, 1.0),
        (2.13 * f, 0.022 + 0.012 * size, 0.62),
        (3.9 * f, 0.012, 0.35),
        (6.2 * f, 0.007, 0.18),
    ];
    struck(0.22 + 0.1 * size, &modes, (0.5, 700.0, 4200.0), seed)
}

/// A fingernail on the wood: *tick*.
pub(super) fn nail(seed: u64) -> Vec<f64> {
    let f = 1480.0 * (0.94 + 0.12 * rnd(seed, 2));
    let modes = [
        (0.36 * f, 0.014, 0.5),
        (f, 0.009, 1.0),
        (1.87 * f, 0.005, 0.7),
        (2.9 * f, 0.003, 0.4),
    ];
    struck(0.09, &modes, (1.2, 2200.0, 9000.0), seed)
}

/// A stick on a head: one hollow, stupid, wooden note.
pub(super) fn bonk(seed: u64) -> Vec<f64> {
    let modes = [
        (392.0, 0.075, 1.0),
        (404.0, 0.06, 0.4),
        (1015.0, 0.03, 0.5),
        (1890.0, 0.012, 0.35),
        (118.0, 0.07, 0.8),
    ];
    struck(0.42, &modes, (0.9, 900.0, 5200.0), seed)
}

/// The iron post of a corner with somebody in it.
pub(super) fn post(seed: u64) -> Vec<f64> {
    let modes = [
        (207.0, 0.34, 0.9),
        (571.0, 0.27, 0.7),
        (583.0, 0.24, 0.5),
        (1121.0, 0.16, 0.45),
        (1853.0, 0.1, 0.3),
        (2764.0, 0.06, 0.2),
    ];
    struck(0.95, &modes, (0.7, 500.0, 3600.0), seed)
}

/// Something small slides into a pipe: a cork the wrong way round.
pub(super) fn plop(from: f64, to: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += from * dmath::pow(to / from, dmath::pow(u, 0.6)) / SRF;
            dmath::sin(TAU * ph) * dmath::sin(PI * dmath::pow(u, 0.35)) * (1.0 - u)
        })
        .collect();
    trimmed(x, 0.001, 0.02)
}

/// Rope under weight for `secs`: it sticks, gives, sticks, each time a little higher.
pub(super) fn creak(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut x = vec![0.0; n];
    let (mut t, mut k) = (0.0, 0u64);
    while t < secs - 0.03 && k < 4000 {
        let u = t / secs;
        // one slip: a short knock of the cord's two tones
        let f = 330.0 + 190.0 * u + 60.0 * dmath::sin(TAU * 1.7 * u);
        let g = dmath::sin(PI * u) * (0.6 + 0.4 * rnd(seed, 2 * k));
        let from = (t * SRF) as usize;
        for (j, v) in x.iter_mut().skip(from).take((0.02 * SRF) as usize).enumerate() {
            let s = j as f64 / SRF;
            *v += g * dmath::exp(-s / 0.0045) * (dmath::sin(TAU * f * s) + 0.6 * dmath::sin(TAU * 2.67 * f * s));
        }
        t += (1.0 / (24.0 + 34.0 * u)) * (0.75 + 0.5 * rnd(seed, 2 * k + 1));
        k += 1;
    }
    trimmed(x, 0.02, 0.05)
}

/// A fuse for `secs`: it spits, and spits faster.
pub(super) fn fizz(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let hiss = synth::bp(&synth::noise(seed, n), 2600.0, 8200.0, 2);
    let mut env = vec![0.16; n];
    let (mut t, mut k) = (0.0, 0u64);
    while t < secs && k < 20_000 {
        let u = t / secs;
        let size = 0.3 + 0.7 * rnd(seed, 2 * k);
        let from = (t * SRF) as usize;
        for (j, v) in env.iter_mut().skip(from).take((0.02 * SRF) as usize).enumerate() {
            *v += size * dmath::exp(-(j as f64 / SRF) / 0.004);
        }
        t += (0.03 - 0.018 * u) * (0.3 + 1.4 * rnd(seed, 2 * k + 1));
        k += 1;
    }
    let x = (0..n)
        .map(|i| hiss[i] * env[i] * (0.5 + 0.5 * i as f64 / n as f64))
        .collect();
    trimmed(x, 0.02, 0.01)
}

/// The big drum of a small circus, `hard` 0 to 1.
pub(super) fn drum(hard: f64, seed: u64) -> Vec<f64> {
    let mut x = synth::kick(1.0, 0.24 + 0.12 * hard, 118.0, 46.0);
    let n = x.len();
    let skin = synth::lp(&synth::noise(seed, n), 900.0, 2);
    for (i, v) in x.iter_mut().enumerate() {
        *v += 0.5 * hard * skin[i] * dmath::exp(-(i as f64 / SRF) / 0.012);
    }
    trimmed(x, 0.0006, 0.05)
}

/// BOOM: a cannon much too big for what is in it.
pub(super) fn boom(seed: u64) -> Vec<f64> {
    let n = len(1.5);
    let noise = synth::noise(seed, n);
    let crack = synth::bp(&noise, 420.0, 5200.0, 2);
    let roar = synth::lp(&noise, 520.0, 2);
    let low = synth::lp(&noise, 130.0, 2);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            ph += (31.0 + 96.0 * dmath::exp(-t / 0.05)) / SRF;
            1.5 * dmath::sin(TAU * ph) * dmath::exp(-t / 0.34)
                + 1.3 * crack[i] * dmath::exp(-t / 0.03)
                + 2.2 * roar[i] * dmath::exp(-t / 0.13) * ease(t / 0.004)
                + 5.0 * low[i] * dmath::exp(-t / 0.45) * ease(t / 0.05)
        })
        .collect();
    trimmed(x, 0.0008, 0.3)
}

/// A nose as big as a door drawing breath for `secs`: AH.
pub(super) fn gasp(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (dark, bright) = (synth::bp(&noise, 260.0, 760.0, 2), synth::bp(&noise, 700.0, 2300.0, 2));
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let shake = 0.8 + 0.2 * dmath::sin(TAU * 11.0 * i as f64 / SRF);
            (dark[i] * (1.0 - 0.6 * u) + 1.1 * bright[i] * u) * dmath::pow(u, 0.8) * shake
        })
        .collect();
    trimmed(x, 0.05, 0.015)
}

/// CHOO: a tooth-and-tongue crack, then all that air at once, sinking.
pub(super) fn choo(seed: u64) -> Vec<f64> {
    let n = len(1.35);
    let noise = synth::noise(seed, n);
    let ch = synth::bp(&noise, 1700.0, 6800.0, 2);
    let oo = synth::bp(&noise, 240.0, 720.0, 2);
    let air = synth::bp(&noise, 600.0, 2400.0, 2);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            // the voice in it: a big dog's
            let f = 96.0 + 150.0 * dmath::exp(-t / 0.09);
            ph += f / SRF;
            let v = (0..5)
                .map(|h| dmath::sin(TAU * ph * f64::from(h + 1)) / f64::from(h + 1))
                .sum::<f64>();
            let flap = 0.75 + 0.25 * dmath::sin(TAU * 26.0 * t);
            1.5 * ch[i] * dmath::exp(-t / 0.07) * ease(t / 0.006)
                + 2.4 * oo[i] * dmath::exp(-t / 0.3) * ease((t - 0.02) / 0.03) * flap
                + 1.2 * air[i] * dmath::exp(-t / 0.22) * ease((t - 0.03) / 0.03)
                + 0.55 * v * dmath::exp(-t / 0.17) * ease((t - 0.02) / 0.02)
        })
        .collect();
    trimmed(x, 0.001, 0.4)
}

/// A paw as big as a drum, asleep, comes down on the floor.
pub(super) fn paw(seed: u64) -> Vec<f64> {
    let mut x = drum(0.6, seed);
    add(&mut x, &knock(1.0, seed + 1), 0.0, 0.35);
    trimmed(x, 0.0006, 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_noise_peaks_where_it_should_and_ends_in_silence() {
        let all: [(&str, Vec<f64>); 13] = [
            ("knock", knock(0.8, 1)),
            ("nail", nail(1)),
            ("bonk", bonk(1)),
            ("post", post(1)),
            ("plop", plop(190.0, 90.0, 0.16)),
            ("creak", creak(0.8, 1)),
            ("fizz", fizz(0.5, 1)),
            ("drum", drum(0.8, 1)),
            ("boom", boom(1)),
            ("gasp", gasp(0.8, 1)),
            ("choo", choo(1)),
            ("paw", paw(1)),
            ("short", nail(2)),
        ];
        for (name, x) in &all {
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            assert!((0.5..=TOP + 1e-9).contains(&peak), "{name}: {peak}");
            assert!(x[0].abs() < 0.02 && x[x.len() - 1].abs() < 0.02, "{name}");
        }
        assert_ne!(nail(1), nail(2));
    }
}

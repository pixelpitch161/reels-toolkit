//! What is not a string: the small box knocked with a thumb or a fingernail, the coconut, wood that creaks, twangs and breaks,
//! a hand as large as a tree, toms; and water: a wave on its way, one that breaks, its spray, its inside, and what it does to
//! hot stone.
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

/// A coconut on a head: one hollow, stupid, wooden note.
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

/// Wood that is bent for `secs`: it sticks, gives, sticks, each time a little higher.
pub(super) fn creak(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut x = vec![0.0; n];
    let (mut t, mut k) = (0.0, 0u64);
    while t < secs - 0.03 && k < 4000 {
        let u = t / secs;
        // one slip: a short knock of the wood's two tones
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

/// The largest drum there is under all this water, `hard` 0 to 1.
pub(super) fn drum(hard: f64, seed: u64) -> Vec<f64> {
    let mut x = synth::kick(1.0, 0.24 + 0.12 * hard, 118.0, 46.0);
    let n = x.len();
    let skin = synth::lp(&synth::noise(seed, n), 900.0, 2);
    for (i, v) in x.iter_mut().enumerate() {
        *v += 0.5 * hard * skin[i] * dmath::exp(-(i as f64 / SRF) / 0.012);
    }
    trimmed(x, 0.0006, 0.05)
}

/// A tom at `f` Hz, `hard` 0 to 1.
pub(super) fn tom(f: f64, hard: f64, seed: u64) -> Vec<f64> {
    let n = len(0.3 + 0.25 * hard);
    let skin = synth::lp(&synth::noise(seed, n), 1500.0, 2);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            ph += f * (1.0 + (0.25 + 0.35 * hard) * dmath::exp(-t / 0.035)) / SRF;
            dmath::sin(TAU * ph) * dmath::exp(-t / (0.09 + 0.08 * hard))
                + 0.25 * dmath::sin(TAU * 1.52 * ph) * dmath::exp(-t / 0.05)
                + (0.2 + 0.5 * hard) * skin[i] * dmath::exp(-t / 0.014)
        })
        .collect();
    trimmed(x, 0.0008, 0.06)
}

/// A wave on its way for `secs`, `big` 0 to 1: a dark rush that comes nearer and gets brighter, never quite even.
pub(super) fn surge(secs: f64, big: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (deep, dark, bright) = (
        synth::lp(&noise, 170.0, 2),
        synth::bp(&noise, 220.0, 800.0, 2),
        synth::bp(&noise, 900.0, 3800.0, 2),
    );
    let x = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            let roll = 0.82 + 0.18 * dmath::sin(TAU * (2.3 + rnd(seed, 3)) * t);
            (2.6 * big * deep[i] + dark[i] + (0.15 + 0.6 * u) * bright[i]) * dmath::pow(u, 1.3) * roll
        })
        .collect();
    trimmed(x, 0.05, 0.03)
}

/// A wave breaks, `big` 0 (a lap) to 1 (over the falls): the weight of it, the white rush, and the foam that is left talking.
pub(super) fn breaks(big: f64, seed: u64) -> Vec<f64> {
    let big = big.clamp(0.0, 1.0);
    let n = len(0.6 + 0.9 * big);
    let noise = synth::noise(seed, n);
    let (deep, rush, white) = (
        synth::lp(&noise, 150.0, 2),
        synth::bp(&noise, 300.0, 1600.0, 2),
        synth::bp(&noise, 1800.0, 7500.0, 2),
    );
    // the foam: small bubbles, fewer and fewer
    let mut foam = vec![0.0; n];
    let (mut t, mut k) = (0.05, 0u64);
    while t < n as f64 / SRF && k < 4000 {
        let g = 0.4 + 0.6 * rnd(seed, 3 * k);
        let f = 900.0 + 2600.0 * rnd(seed, 3 * k + 1);
        let from = (t * SRF) as usize;
        for (j, v) in foam.iter_mut().skip(from).take((0.012 * SRF) as usize).enumerate() {
            let s = j as f64 / SRF;
            *v += g * dmath::exp(-s / 0.003) * dmath::sin(TAU * f * (1.0 + 9.0 * s) * s);
        }
        t += (0.004 + 0.02 * t) * (0.4 + 1.2 * rnd(seed, 3 * k + 2));
        k += 1;
    }
    let slow = 0.09 + 0.2 * big;
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            ph += (44.0 + 70.0 * dmath::exp(-t / 0.05)) / SRF;
            (0.4 + 1.3 * big) * dmath::sin(TAU * ph) * dmath::exp(-t / (0.06 + 0.1 * big))
                + 3.4 * big * deep[i] * dmath::exp(-t / slow)
                + 1.6 * rush[i] * ease(t / 0.008) * dmath::exp(-t / slow)
                + 0.9 * white[i] * ease(t / 0.014) * dmath::exp(-t / (1.5 * slow))
                + 0.16 * foam[i] * dmath::exp(-t / (2.4 * slow))
        })
        .collect();
    trimmed(x, 0.001, 0.35 * n as f64 / SRF)
}

/// Spray: a handful of water thrown off an edge.
pub(super) fn spray(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (mid, top) = (
        synth::bp(&noise, 1200.0, 4200.0, 2),
        synth::bp(&noise, 4200.0, 11000.0, 2),
    );
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            (mid[i] * (1.0 - 0.7 * u) + 0.8 * top[i]) * dmath::pow(1.0 - u, 2.2)
        })
        .collect();
    trimmed(x, 0.004, 0.3 * secs)
}

/// Inside the wave for `secs`: the whole sea from the other side of a wall, breathing.
pub(super) fn inside(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (low, body) = (synth::lp(&noise, 210.0, 2), synth::bp(&noise, 210.0, 620.0, 2));
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let wheel = 0.75 + 0.25 * dmath::sin(TAU * 1.17 * t + 0.6 * dmath::sin(TAU * 0.31 * t));
            (1.8 * low[i] + body[i] * wheel) * (0.9 + 0.1 * dmath::sin(TAU * 5.3 * t))
        })
        .collect();
    trimmed(x, 0.12, 0.12)
}

/// Water on red hot stone for `secs`.
pub(super) fn hiss(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (mid, top) = (synth::bp(&noise, 1500.0, 5000.0, 2), synth::hp(&noise, 5000.0, 2));
    let mut spit = vec![0.0; n];
    let (mut t, mut k) = (0.02, 0u64);
    while t < secs && k < 4000 {
        let from = (t * SRF) as usize;
        let g = rnd(seed, 2 * k);
        for (j, v) in spit.iter_mut().skip(from).take((0.01 * SRF) as usize).enumerate() {
            *v += g * dmath::exp(-(j as f64 / SRF) / 0.002);
        }
        t += (0.006 + 0.03 * t / secs) * (0.4 + 1.2 * rnd(seed, 2 * k + 1));
        k += 1;
    }
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            (mid[i] + 0.9 * top[i]) * (0.55 + 0.9 * spit[i]) * dmath::exp(-t / (0.34 * secs)) * ease(t / 0.012)
        })
        .collect();
    trimmed(x, 0.002, 0.4 * secs)
}

/// Something under the floor for `secs`, nearer and nearer: thick, slow, with bubbles in it.
pub(super) fn rumble(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let low = synth::lp(&noise, 140.0, 4);
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            (5.0 * low[i] + 0.35 * dmath::sin(TAU * (38.0 + 9.0 * u) * t))
                * (0.25 + 0.75 * u)
                * (0.8 + 0.2 * dmath::sin(TAU * 8.0 * t))
        })
        .collect();
    let (mut t, mut k) = (0.15, 0u64);
    while t < secs - 0.1 && k < 400 {
        let u = t / secs;
        add(&mut x, &blub(90.0 + 130.0 * rnd(seed, 2 * k), 0.09), t, 0.25 + 0.35 * u);
        t += (0.2 - 0.1 * u) * (0.5 + rnd(seed, 2 * k + 1));
        k += 1;
    }
    x.truncate(n);
    trimmed(x, 0.06, 0.03)
}

/// A bubble comes up at `f` Hz and is gone.
pub(super) fn blub(f: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += f * (1.0 + 1.6 * u * u) / SRF;
            dmath::sin(TAU * ph) * dmath::sin(PI * dmath::pow(u, 0.4)) * (1.0 - 0.5 * u)
        })
        .collect();
    trimmed(x, 0.002, 0.01)
}

/// A hand as large as a tree comes down flat on somebody: SMACK.
pub(super) fn slap(seed: u64) -> Vec<f64> {
    let n = len(0.7);
    let noise = synth::noise(seed, n);
    let (skin, air, low) = (
        synth::bp(&noise, 700.0, 3400.0, 2),
        synth::bp(&noise, 250.0, 900.0, 2),
        synth::lp(&noise, 160.0, 2),
    );
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            // four fingers and a palm are not there at one time
            let hits: f64 = [0.0, 0.004, 0.009, 0.013]
                .iter()
                .map(|h| if t >= *h { dmath::exp(-(t - h) / 0.007) } else { 0.0 })
                .sum();
            ph += (52.0 + 120.0 * dmath::exp(-t / 0.03)) / SRF;
            1.7 * skin[i] * (hits + 0.4 * dmath::exp(-t / 0.05))
                + 1.4 * air[i] * dmath::exp(-t / 0.045)
                + 1.3 * dmath::sin(TAU * ph) * dmath::exp(-t / 0.11)
                + 3.0 * low[i] * dmath::exp(-t / 0.16)
        })
        .collect();
    trimmed(x, 0.0005, 0.2)
}

/// A trunk that is let go at `f` Hz and does not know where to stop, for `secs`.
pub(super) fn boing(f: f64, secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = rnd(seed, 1);
    let x = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            let sway = 7.5 - 2.5 * u;
            ph += f * (1.0 + 0.34 * dmath::sin(TAU * sway * t) * dmath::pow(1.0 - u, 1.4)) / SRF;
            let tone = dmath::sin(TAU * ph) + 0.45 * dmath::sin(TAU * 2.0 * ph) + 0.2 * dmath::sin(TAU * 3.0 * ph);
            tone * dmath::pow(1.0 - u, 1.8) * (0.7 + 0.3 * dmath::cos(TAU * sway * t))
        })
        .collect();
    trimmed(x, 0.002, 0.08)
}

/// Wood breaks across: a crack, its splinters, and the two halves of what was one tone.
pub(super) fn snap(seed: u64) -> Vec<f64> {
    let mut x = struck(
        0.5,
        &[
            (174.0, 0.05, 1.0),
            (262.0, 0.045, 0.7),
            (640.0, 0.02, 0.6),
            (1490.0, 0.009, 0.5),
        ],
        (3.0, 900.0, 7000.0),
        seed,
    );
    let (mut t, mut k) = (0.012, 0u64);
    while t < 0.22 && k < 60 {
        add(
            &mut x,
            &nail(seed + 11 + k),
            t,
            0.5 * (1.0 - t / 0.24) * (0.4 + 0.6 * rnd(seed, 2 * k)),
        );
        t += 0.008 + 0.03 * rnd(seed, 2 * k + 1);
        k += 1;
    }
    trimmed(x, 0.0004, 0.1)
}

/// `x` through a long loose spring: the wet sound every surf guitar has.
pub(super) fn spring(x: &[f64], wet: f64) -> Vec<f64> {
    let mut out = x.to_vec();
    let mut last = synth::bp(x, 350.0, 3600.0, 2);
    let mut at = 0.0;
    for (i, gap) in [0.037, 0.041, 0.043, 0.047, 0.053, 0.059].into_iter().enumerate() {
        at += gap;
        add(&mut out, &last, at, wet * dmath::pow(0.72, i as f64));
        // (each time round it is duller)
        last = synth::lp(&last, 3300.0 - 380.0 * i as f64, 2);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_noise_peaks_where_it_should_and_ends_in_silence() {
        let all: [(&str, Vec<f64>); 18] = [
            ("knock", knock(0.8, 1)),
            ("nail", nail(1)),
            ("bonk", bonk(1)),
            ("creak", creak(0.8, 1)),
            ("tom", tom(90.0, 0.8, 1)),
            ("surge", surge(0.5, 0.8, 1)),
            ("a lap", breaks(0.0, 1)),
            ("breaks", breaks(1.0, 1)),
            ("spray", spray(0.3, 1)),
            ("inside", inside(1.2, 1)),
            ("hiss", hiss(1.0, 1)),
            ("rumble", rumble(0.9, 1)),
            ("blub", blub(180.0, 0.1)),
            ("slap", slap(1)),
            ("boing", boing(140.0, 0.6, 1)),
            ("snap", snap(1)),
            ("short", nail(2)),
            ("a second tom", tom(140.0, 0.2, 2)),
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

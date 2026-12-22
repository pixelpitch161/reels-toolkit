//! The noises ALTO CLARINET's furniture makes. 150 to 1,500 Hz is the clarinet's own, so metal rings above it and weight
//! lands below it. Each one peaks near 1.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

/// Samples in `secs`.
fn len(secs: f64) -> usize {
    (secs.max(0.0) * SRF) as usize
}

/// `x` brought to a peak of 1.
fn full(mut x: Vec<f64>) -> Vec<f64> {
    let top = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= top);
    x
}

/// Adds `x` into `out` from `at` seconds on, times `g`.
fn lay(out: &mut [f64], x: &[f64], at: f64, g: f64) {
    for (o, v) in out.iter_mut().skip(len(at)).zip(x) {
        *o += v * g;
    }
}

/// A steel tube struck: three partials of a bar over `f0`, dead within `secs`.
pub fn clank(f0: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    full(
        (0..n)
            .map(|j| {
                let t = j as f64 / SRF;
                let tail = 1.0 - j as f64 / n as f64;
                let part = |r: f64, d: f64, a: f64| a * dmath::sin(TAU * f0 * r * t) * dmath::exp(-t / (d * secs));
                tail * (part(1.0, 0.34, 1.0) + part(2.76, 0.24, 0.7) + part(5.4, 0.12, 0.4))
            })
            .collect(),
    )
}

/// A folding chair snapping shut: two dry clicks, the frame's and the seat's, 25 ms apart, over a small clank. `big` 1 for
/// an ordinary chair; more is a bigger one, lower and longer.
pub fn snap(big: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(0.12 + 0.1 * big)];
    let click = synth::hp(&synth::noise(seed, len(0.03)), 1700.0 / big.sqrt(), 2);
    let click: Vec<f64> = (click.iter().enumerate())
        .map(|(j, v)| v * dmath::exp(-(j as f64) / (0.004 * big.sqrt() * SRF)))
        .collect();
    let click = full(click);
    lay(&mut x, &click, 0.0, 0.7);
    lay(&mut x, &click, 0.025 * big.sqrt(), 1.0);
    lay(&mut x, &clank(1650.0 / big, 0.1 * big), 0.025 * big.sqrt(), 0.5);
    full(x)
}

/// Something heavy and padded landing: a low thump, then the cushion's air.
pub fn whump(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(0.42)];
    lay(&mut x, &full(synth::thud(0.2, 92.0, 44.0, seed)), 0.0, 1.0);
    lay(
        &mut x,
        &full(synth::whoosh(0.3, 1700.0, 4200.0, false, seed + 1)),
        0.05,
        0.16,
    );
    x
}

/// A spring let go: short falling chirps, each softer.
pub fn spring(chirps: usize) -> Vec<f64> {
    let mut x = vec![0.0; len(0.07 * chirps as f64 + 0.06)];
    for i in 0..chirps {
        let n = len(0.06);
        let mut ph = 0.0;
        let one: Vec<f64> = (0..n)
            .map(|j| {
                let u = j as f64 / n as f64;
                ph += 4000.0 * dmath::pow(0.4, u) / SRF;
                dmath::sin(TAU * ph) * (1.0 - u) * (u * 20.0).min(1.0)
            })
            .collect();
        lay(&mut x, &one, 0.07 * i as f64, dmath::pow(0.72, i as f64));
    }
    x
}

/// Castors over boards for `secs`, faster and faster, stopped dead.
pub fn castors(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let hiss = synth::bp(&synth::noise(seed, n), 2000.0, 5000.0, 2);
    let mut ph = 0.0;
    let x = (hiss.iter().enumerate())
        .map(|(j, v)| {
            let u = j as f64 / n as f64;
            ph += (20.0 + 25.0 * u) / SRF;
            let tick = 1.0 - (ph - ph.floor());
            v * tick * tick * (0.4 + 0.6 * u) * (u * 12.0).min(1.0) * ((1.0 - u) * secs / 0.02).min(1.0)
        })
        .collect();
    full(x)
}

/// A hinge creaking for `secs`: clicks from `r0` to `r1` a second, through two narrow peaks.
pub fn creak(secs: f64, r0: f64, r1: f64) -> Vec<f64> {
    let n = len(secs);
    let (mut ph, mut last) = (0.0, 0usize);
    let x = (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            let before = ph;
            ph += (r0 + (r1 - r0) * u) / SRF;
            if f64::floor(ph) > f64::floor(before) {
                last = j;
            }
            let t = (j - last) as f64 / SRF;
            let peak = |f: f64, a: f64| a * dmath::sin(TAU * f * t) * dmath::exp(-t * 260.0);
            (peak(1700.0, 1.0) + peak(2900.0, 0.7)) * (0.3 + 0.7 * u) * ((1.0 - u) * 20.0).min(1.0)
        })
        .collect();
    full(x)
}

/// A light tube or a coin: two high sines, gone in 60 ms.
pub fn tink() -> Vec<f64> {
    let n = len(0.09);
    (0..n)
        .map(|j| {
            let t = j as f64 / SRF;
            let two = 0.6 * dmath::sin(TAU * 2300.0 * t) + 0.4 * dmath::sin(TAU * 3700.0 * t);
            two * dmath::exp(-t / 0.018) * (1.0 - j as f64 / n as f64)
        })
        .collect()
}

/// Rubber or skin squeaking on something smooth: a stuttering tone from `f0` to `f1`.
pub fn squeak(secs: f64, f0: f64, f1: f64) -> Vec<f64> {
    let n = len(secs);
    let (mut ph, mut st) = (0.0, 0.0);
    (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            st += (70.0 - 25.0 * u) / SRF;
            ph += f0 * dmath::pow(f1 / f0, u) * (1.0 + 0.03 * dmath::sin(TAU * st)) / SRF;
            let stick = 0.55 + 0.45 * dmath::sin(TAU * st);
            let tone = dmath::sin(TAU * ph) + 0.35 * dmath::sin(2.0 * TAU * ph);
            tone / 1.35 * stick * (u * 25.0).min(1.0) * ((1.0 - u) * 12.0).min(1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_noise_is_clean_and_about_full() {
        let all = [
            clank(1600.0, 0.12),
            snap(1.0, 3),
            snap(5.0, 3),
            whump(3),
            spring(5),
            castors(0.4, 3),
            creak(0.4, 25.0, 60.0),
            tink(),
            squeak(0.3, 2200.0, 1500.0),
        ];
        for (i, x) in all.iter().enumerate() {
            let top = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "{i}");
            assert!((0.4..1.7).contains(&top), "{i}: {top}");
        }
    }
}

//! What the second form's part has besides strings: wood, glass, wire and whatever falls out of a guitar. Everything is made from ringing modes
//! and short bursts of noise, starts and ends at nothing, and draws no shared noise.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;
use bf_sound::synth::{self, FILTER_O};

fn len(secs: f64) -> usize {
    (secs.max(0.0) * SRF) as usize
}

/// A number from 0 to 1 for `n` of the sound with seed `seed`.
fn dice(seed: u64, n: u64) -> f64 {
    let x = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(n.wrapping_mul(1_442_695_040_888_963_407) ^ 0x9E37_79B9);
    let x = (x ^ (x >> 33)).wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    ((x ^ (x >> 33)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Lays `x`, `g` loud, on `out` at `at` seconds.
fn lay(out: &mut Vec<f64>, x: &[f64], at: f64, g: f64) {
    let i0 = len(at);
    if out.len() < i0 + x.len() {
        out.resize(i0 + x.len(), 0.0);
    }
    for (o, v) in out[i0..].iter_mut().zip(x) {
        *o += v * g;
    }
}

/// Something that rings at `f`, struck at `at`: gone to a third after `tau` seconds.
fn ring(out: &mut Vec<f64>, at: f64, f: f64, tau: f64, g: f64) {
    let n = len(7.0 * tau);
    let x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let end = ((n - i) as f64 / (0.1 * n as f64)).min(1.0);
            dmath::sin(TAU * f * t) * dmath::exp(-t / tau) * end
        })
        .collect();
    lay(out, &x, at, g);
}

/// A burst of noise between `lo` and `hi`, gone to a third after `tau` seconds.
fn grit(out: &mut Vec<f64>, at: f64, seed: u64, band: (f64, f64), tau: f64, g: f64) {
    let n = len(7.0 * tau).max(64);
    let x = synth::bp(&synth::noise(seed, n), band.0, band.1, FILTER_O);
    let x: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = i as f64 / SRF;
            v * dmath::exp(-t / tau) * ((n - i) as f64 / (0.1 * n as f64)).min(1.0)
        })
        .collect();
    lay(out, &x, at, g);
}

/// The lost pick on glass: always this one sound, and nothing else ever makes it.
pub(super) fn tock() -> Vec<f64> {
    let mut x = Vec::new();
    grit(&mut x, 0.0, 11, (3000.0, 6000.0), 0.002, 0.7);
    ring(&mut x, 0.0, 2100.0, 0.018, 0.55);
    ring(&mut x, 0.0, 4310.0, 0.007, 0.2);
    ring(&mut x, 0.0, 220.0, 0.016, 0.7);
    x
}

/// It turns over in the air, or touches wood: a small tick, `hard` from 0 to 1.
pub(super) fn tick(hard: f64, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    grit(&mut x, 0.0, seed, (2800.0, 6200.0), 0.0016, 0.4 + 0.5 * hard);
    ring(&mut x, 0.0, 3100.0 + 900.0 * dice(seed, 1), 0.006, 0.2);
    ring(&mut x, 0.0, 480.0 + 120.0 * dice(seed, 2), 0.008, 0.35 * hard);
    x
}

/// A knock on a guitar's box, `size` 1 for the usual one (a giant's: 1.8).
pub(super) fn knock(size: f64, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    for (i, (f, tau, g)) in [
        (105.0, 0.05, 1.0),
        (200.0, 0.035, 0.75),
        (370.0, 0.022, 0.5),
        (545.0, 0.012, 0.25),
    ]
    .into_iter()
    .enumerate()
    {
        let off = 1.0 + 0.04 * (dice(seed, i as u64) - 0.5);
        ring(&mut x, 0.0, f / size * off, tau * size, g);
    }
    grit(&mut x, 0.0, seed + 3, (300.0, 1900.0), 0.005, 0.35);
    x
}

/// A guitar goes to pieces.
pub(super) fn crack(seed: u64) -> Vec<f64> {
    let mut x = knock(1.0, seed);
    for (i, (at, g)) in [(0.0, 1.0), (0.018, 0.7), (0.047, 0.5)].into_iter().enumerate() {
        let i = i as u64;
        let at = at * (0.8 + 0.4 * dice(seed, 20 + i));
        grit(&mut x, at, seed + 40 + i, (800.0, 3500.0), 0.008, 1.1 * g);
        ring(&mut x, at, 620.0 + 500.0 * dice(seed, 30 + i), 0.012, 0.35 * g);
    }
    x
}

/// A piece of wood lands.
pub(super) fn splinter(seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    let f = 560.0 + 620.0 * dice(seed, 1);
    ring(&mut x, 0.0, f, 0.014, 0.7);
    ring(&mut x, 0.0, f * 2.3, 0.007, 0.35);
    grit(&mut x, 0.0, seed, (1200.0, 4200.0), 0.003, 0.4);
    x
}

/// A finger slides along a wound string (or something thin along glass), from pitch `f0` to `f1`.
pub(super) fn squeak(secs: f64, f0: f64, f1: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let rough = synth::lp(&synth::noise(seed, n), 90.0, FILTER_O);
    let hiss = synth::bp(&synth::noise(seed + 1, n), f0.min(f1), 2.2 * f0.max(f1), FILTER_O);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let f = f0 + (f1 - f0) * u;
            ph += f * (1.0 + 0.25 * rough[i].clamp(-0.4, 0.4)) / SRF;
            let e = dmath::sin(PI * u);
            e * e * (0.35 * dmath::sin(TAU * ph) + 0.16 * dmath::sin(2.0 * TAU * ph) + 0.35 * hiss[i])
        })
        .collect()
}

/// Wood under a load: it creaks, `f` its pitch.
pub(super) fn creak(secs: f64, f: f64, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    let (mut t, mut i) = (0.0, 0);
    while t < secs {
        let u = t / secs;
        let g = dmath::sin(PI * (0.08 + 0.9 * u)) * (0.6 + 0.4 * dice(seed, i));
        for (m, tau, h) in [(1.0, 0.012, 0.6), (1.93, 0.008, 0.4), (3.1, 0.005, 0.25)] {
            ring(&mut x, t, f * m * (1.0 + 0.12 * u), tau, 0.5 * g * h);
        }
        grit(&mut x, t, seed + i, (900.0, 3000.0), 0.0015, 0.2 * g);
        t += (0.011 + 0.017 * dmath::sin(PI * u)) * (0.75 + 0.5 * dice(seed, 100 + i));
        i += 1;
    }
    x
}

/// A tuning peg goes into glass.
pub(super) fn thock() -> Vec<f64> {
    let mut x = knock(0.7, 71);
    for (f, tau, g) in [(1240.0, 0.07, 0.5), (2690.0, 0.05, 0.35), (4130.0, 0.025, 0.25)] {
        ring(&mut x, 0.0, f, tau, g);
    }
    grit(&mut x, 0.0, 72, (2000.0, 7000.0), 0.003, 0.7);
    x
}

/// The peg turns: `n` teeth over `secs`.
pub(super) fn ratchet(n: usize, secs: f64, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    for i in 0..n {
        let at = secs * i as f64 / n as f64;
        grit(&mut x, at, seed + i as u64, (1800.0, 6000.0), 0.002, 0.8);
        ring(&mut x, at, 1750.0, 0.006, 0.4);
        ring(&mut x, at, 610.0, 0.008, 0.4);
    }
    x
}

/// A string snaps: bright for a moment, then its loose end whirrs down.
pub(super) fn snap() -> Vec<f64> {
    let mut x = Vec::new();
    grit(&mut x, 0.0, 91, (2500.0, 9000.0), 0.006, 1.0);
    for (f, g) in [(2350.0, 0.6), (3920.0, 0.4), (5480.0, 0.25)] {
        ring(&mut x, 0.0, f, 0.03, g);
    }
    let n = len(0.55);
    let mut ph = 0.0;
    let whirr: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += (1500.0 * dmath::exp(-2.6 * u) + 60.0) / SRF;
            let flap = 0.5 + 0.5 * dmath::sin(TAU * (34.0 * u - 11.0 * u * u));
            (1.0 - u) * (1.0 - u) * flap * (dmath::sin(TAU * ph) + 0.4 * dmath::sin(3.0 * TAU * ph))
        })
        .collect();
    lay(&mut x, &whirr, 0.02, 0.45);
    x
}

/// Dead strings buzz against the frets.
pub(super) fn buzz(secs: f64, f: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let grain = synth::noise(seed, n);
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let ph = (f * t).fract();
            // the string slaps the wire once every turn
            let slap = dmath::exp(-ph * 9.0) * (1.0 + 0.5 * grain[i].clamp(-1.0, 1.0));
            slap * dmath::exp(-t / (0.35 * secs)) * (1.0 - i as f64 / n as f64)
        })
        .collect();
    synth::bp(&raw, 700.0, 4200.0, FILTER_O)
}

/// Hundreds of picks pour out of a hole, `secs` long: nearly all of them at once, then a few, then one.
pub(super) fn pour(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    for i in 0..170u64 {
        let u = dice(seed, i);
        let at = secs * u * u * (0.35 + 0.65 * dice(seed, 500 + i));
        let y = tick(0.4 + 0.6 * dice(seed, 900 + i), seed + i);
        lay(&mut x, &y, at, 0.16 + 0.22 * dice(seed, 1300 + i));
    }
    x
}

/// One drop of sweat.
pub(super) fn drip() -> Vec<f64> {
    let n = len(0.09);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += (900.0 + 1500.0 * u) / SRF;
            dmath::sin(TAU * ph) * dmath::sin(PI * u.min(1.0)) * dmath::exp(-3.0 * u)
        })
        .collect()
}

/// Whatever lands: by the name its picture has. A sock makes no sound.
pub(super) fn thing(name: &str, seed: u64) -> Option<Vec<f64>> {
    let mut x = Vec::new();
    match name {
        "coin" => {
            for (at, g) in [
                (0.0, 1.0),
                (0.13, 0.6),
                (0.21, 0.4),
                (0.26, 0.3),
                (0.295, 0.22),
                (0.32, 0.18),
            ] {
                for (f, h) in [(4180.0, 0.5), (6730.0, 0.35), (9120.0, 0.2)] {
                    ring(&mut x, at, f, 0.05, g * h);
                }
            }
        }
        "keys" => {
            for i in 0..11 {
                let at = 0.24 * dice(seed, i) * dice(seed, 60 + i);
                ring(&mut x, at, 3100.0 + 4300.0 * dice(seed, 20 + i), 0.03, 0.35);
                grit(&mut x, at, seed + i, (3000.0, 8000.0), 0.002, 0.3);
            }
        }
        "gnome" => {
            for (f, tau, g) in [(870.0, 0.03, 0.8), (1430.0, 0.025, 0.5), (2310.0, 0.014, 0.35)] {
                ring(&mut x, 0.0, f, tau, g);
                ring(&mut x, 0.12, f * 1.02, tau, 0.35 * g);
            }
            grit(&mut x, 0.0, seed, (600.0, 3000.0), 0.004, 0.5);
        }
        "toaster" => {
            // the spring, and it is done
            let n = len(0.28);
            let mut ph = 0.0;
            let spring: Vec<f64> = (0..n)
                .map(|i| {
                    let u = i as f64 / n as f64;
                    ph += (420.0 + 260.0 * dmath::sin(TAU * 5.0 * u)) / SRF;
                    (1.0 - u) * dmath::sin(TAU * ph)
                })
                .collect();
            lay(&mut x, &spring, 0.0, 0.4);
            grit(&mut x, 0.0, seed, (500.0, 3500.0), 0.006, 0.6);
            for (f, g) in [(1568.0, 0.6), (3140.0, 0.3), (4720.0, 0.15)] {
                ring(&mut x, 0.26, f, 0.16, g);
            }
        }
        "glasses" => {
            for (at, k) in [(0.0, 1.0), (0.07, 0.5)] {
                for (f, g) in [(2620.0, 0.5), (4170.0, 0.4), (5870.0, 0.25)] {
                    ring(&mut x, at, f, 0.035, g * k);
                }
            }
        }
        "plant" => {
            for (f, tau, g) in [(520.0, 0.03, 0.8), (990.0, 0.022, 0.5), (1610.0, 0.012, 0.3)] {
                ring(&mut x, 0.0, f, tau, g);
            }
            grit(&mut x, 0.03, seed, (1500.0, 6000.0), 0.05, 0.25);
        }
        "sandwich" => {
            ring(&mut x, 0.0, 145.0, 0.03, 0.9);
            grit(&mut x, 0.0, seed, (200.0, 900.0), 0.012, 0.6);
        }
        "dust_bunny" => grit(&mut x, 0.0, seed, (300.0, 1100.0), 0.05, 0.4),
        "pick" => x = tick(0.9, seed),
        _ => return None,
    }
    Some(x)
}

/// `x` played back `cents(seconds)` higher (lower: under 0), for `secs`.
pub(super) fn glide(x: &[f64], secs: f64, cents: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut at = 0.0;
    (0..len(secs))
        .map(|i| {
            let j = at as usize;
            let u = at - j as f64;
            let s = |k: usize| x.get(k).copied().unwrap_or(0.0);
            let (a, b, c, d) = (if j > 0 { s(j - 1) } else { 0.0 }, s(j), s(j + 1), s(j + 2));
            at += dmath::pow(2.0, cents(i as f64 / SRF) / 1200.0);
            // (a cubic through the four samples round the place)
            b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a)))
        })
        .collect()
}

/// `x` up to `secs`, its last `fade` seconds of that faded out: a hand on the strings.
pub(super) fn upto(mut x: Vec<f64>, secs: f64, fade: f64) -> Vec<f64> {
    let n = len(secs);
    if n < x.len() {
        x.truncate(n);
        for (i, v) in x.iter_mut().enumerate() {
            *v *= ((n - 1 - i) as f64 / SRF / fade.max(1e-4)).min(1.0);
        }
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_whole_and_dies_away() {
        let all = [
            tock(),
            tick(1.0, 3),
            knock(1.8, 4),
            crack(5),
            splinter(6),
            squeak(0.12, 1500.0, 3000.0, 7),
            creak(0.3, 420.0, 8),
            thock(),
            ratchet(4, 0.3, 9),
            snap(),
            buzz(0.4, 87.0, 10),
            pour(1.0, 11),
            drip(),
        ];
        let things = [
            "coin",
            "keys",
            "gnome",
            "toaster",
            "glasses",
            "plant",
            "sandwich",
            "dust_bunny",
            "pick",
        ];
        for (i, x) in all
            .into_iter()
            .chain(things.iter().map(|n| thing(n, 12).expect("it sounds")))
            .enumerate()
        {
            let peak = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            assert!(
                peak > 0.05 && peak < 6.0 && x.iter().all(|v| v.is_finite()),
                "{i}: {peak}"
            );
            assert!(x[x.len() - 1].abs() < 0.03 * peak, "{i} is cut off");
        }
        assert!(thing("sock", 1).is_none(), "a sock makes no sound");
    }
}

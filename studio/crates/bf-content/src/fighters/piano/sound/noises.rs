//! What the second form's part has besides strings: felt, wood, a wire that sparks, a rope, and what comes after the A.
//!
//! Nothing here is a recording. Every function gives mono samples at [`SRF`] that start and end in silence and peak at
//! [`TOP`]; the same call gives the same samples.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;
use bf_sound::synth;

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

/// A number from 0 to 1 for `n` of the sound with seed `seed`.
fn dice(seed: u64, n: u64) -> f64 {
    let x = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(n.wrapping_mul(1_442_695_040_888_963_407) ^ 0x9E37_79B9);
    let x = (x ^ (x >> 33)).wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    ((x ^ (x >> 33)) >> 11) as f64 / (1u64 << 53) as f64
}

/// `x` peaking at [`TOP`], its first `a` and its last `z` seconds faded.
fn trimmed(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let n = x.len();
    for (i, v) in x.iter_mut().enumerate() {
        let (from, left) = (i as f64 / SRF, (n - 1 - i) as f64 / SRF);
        *v *= ease(from / a.max(1e-5)) * ease(left / z.max(1e-5));
    }
    let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
    if peak > 1e-9 {
        x.iter_mut().for_each(|v| *v *= TOP / peak);
    }
    x
}

/// `y` added to `x` from `at` seconds on, times `g`.
fn add(x: &mut Vec<f64>, y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    if x.len() < from + y.len() {
        x.resize(from + y.len(), 0.0);
    }
    for (o, v) in x[from..].iter_mut().zip(y) {
        *o += g * v;
    }
}

/// Struck for `secs`: `modes` (Hz, gone to a third after so many seconds, how loud), and a burst of noise between two pitches
/// (how loud, from, to, gone to a third after).
fn struck(secs: f64, modes: &[(f64, f64, f64)], noise: (f64, f64, f64, f64), seed: u64) -> Vec<f64> {
    let n = len(secs);
    let (g, lo, hi, tau) = noise;
    let hiss = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let ring: f64 = modes
                .iter()
                .map(|(f, d, a)| a * dmath::sin(TAU * f * t) * dmath::exp(-t / d))
                .sum();
            ring + g * hiss[i] * dmath::exp(-t / tau)
        })
        .collect();
    trimmed(x, 0.0004, 0.25 * secs)
}

/// All the dampers of a piano at once: *tock*, felt on wood, and after it there is nothing.
pub(super) fn tock() -> Vec<f64> {
    let modes = [(142.0, 0.035, 1.0), (233.0, 0.024, 0.6), (388.0, 0.012, 0.35)];
    struck(0.2, &modes, (0.55, 250.0, 1500.0, 0.006), 401)
}

/// A handle pokes a key that does nothing: *tok*, dry.
pub(super) fn tok() -> Vec<f64> {
    let modes = [
        (212.0, 0.016, 0.7),
        (655.0, 0.013, 1.0),
        (1340.0, 0.007, 0.55),
        (2210.0, 0.004, 0.3),
    ];
    struck(0.1, &modes, (0.8, 1500.0, 5000.0, 0.002), 402)
}

/// A spark goes out: *pff*.
pub(super) fn pff(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (air, dust) = (
        synth::bp(&noise, 700.0, 3200.0, 2),
        synth::bp(&noise, 3000.0, 8000.0, 2),
    );
    let x = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            (air[i] + 0.9 * dust[i] * dmath::exp(-t / 0.03)) * (1.0 - u) * (1.0 - u)
        })
        .collect();
    trimmed(x, 0.012, 0.4 * secs)
}

/// The red key has gone down a little: *click*, a small thing of metal, and its spring.
pub(super) fn click() -> Vec<f64> {
    let one = |f: f64, seed: u64| {
        let modes = [(f, 0.006, 1.0), (1.71 * f, 0.004, 0.7), (0.31 * f, 0.008, 0.6)];
        struck(0.05, &modes, (0.9, 2500.0, 9000.0, 0.0015), seed)
    };
    let mut x = one(2350.0, 403);
    add(&mut x, &one(2900.0, 404), 0.021, 0.55);
    trimmed(x, 0.0003, 0.01)
}

/// A leg of rubber comes after its foot: *thwip*.
pub(super) fn thwip() -> Vec<f64> {
    let n = len(0.2);
    let mut ph = 0.0;
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let u = (t / 0.11).min(1.0);
            ph += (150.0 + 620.0 * u * u) * (1.0 + 0.10 * dmath::sin(TAU * 34.0 * t)) / SRF;
            let g = if t < 0.11 {
                0.3 + 0.7 * u
            } else {
                dmath::exp(-(t - 0.11) / 0.018)
            };
            g * (dmath::sin(TAU * ph) + 0.4 * dmath::sin(2.0 * TAU * ph) + 0.25 * dmath::sin(3.0 * TAU * ph))
        })
        .collect();
    let slap = struck(0.08, &[(320.0, 0.012, 0.7)], (1.0, 800.0, 4500.0, 0.005), 405);
    add(&mut x, &slap, 0.108, 1.1);
    trimmed(x, 0.004, 0.03)
}

/// A lid of a piano claps shut, `big` 0 (the one over its keys) to 1 (the grand's): wood on wood, and the box under it.
pub(super) fn lid(big: f64, seed: u64) -> Vec<f64> {
    let big = big.clamp(0.0, 1.0);
    let f = (1.0 - 0.32 * big) * (0.98 + 0.04 * dice(seed, 1));
    let long = 1.0 + 1.1 * big;
    let modes = [
        (96.0 * f, 0.06 * long, 0.4 + 0.3 * big),
        (238.0 * f, 0.042 * long, 0.9),
        (407.0 * f, 0.03 * long, 0.9),
        (731.0 * f, 0.017 * long, 0.7),
        (1190.0 * f, 0.009 * long, 0.5),
    ];
    let mut x = struck(
        0.3 + 0.35 * big,
        &modes,
        (5.0, 450.0, 3800.0, 0.007 + 0.007 * big),
        seed,
    );
    // it touches again, once
    let again = struck(0.12, &modes[1..4], (0.5, 500.0, 3000.0, 0.004), seed + 1);
    add(&mut x, &again, 0.045 + 0.02 * big, 0.28);
    trimmed(
        x.into_iter().map(|v| dmath::tanh((1.2 + 1.3 * big) * v)).collect(),
        0.0004,
        0.08,
    )
}

/// Two giant chopsticks clap together: *clack*.
pub(super) fn clack() -> Vec<f64> {
    let stick = |f: f64, seed: u64| {
        let modes = [
            (f, 0.03, 1.0),
            (1.58 * f, 0.017, 0.7),
            (2.74 * f, 0.009, 0.45),
            (0.42 * f, 0.03, 0.5),
        ];
        struck(0.2, &modes, (1.0, 1800.0, 7000.0, 0.0025), seed)
    };
    let mut x = stick(905.0, 406);
    add(&mut x, &stick(1130.0, 407), 0.007, 0.8);
    trimmed(x, 0.0003, 0.04)
}

/// Something of felt, as big as a ball, lands on one: soft, `hard` 0 (a small hammer) to 1 (the big one).
pub(super) fn felt(hard: f64, seed: u64) -> Vec<f64> {
    let hard = hard.clamp(0.0, 1.0);
    let secs = 0.16 + 0.34 * hard;
    let deep = synth::thud(secs, 190.0 - 50.0 * hard, 82.0 - 40.0 * hard, seed);
    let core = [
        (188.0 - 30.0 * hard, 0.03 + 0.03 * hard, 1.0),
        (322.0 - 50.0 * hard, 0.02 + 0.025 * hard, 0.8),
        (541.0 - 70.0 * hard, 0.012 + 0.012 * hard, 0.5),
    ];
    let wool = (4.5, 220.0, 1500.0 + 1200.0 * hard, 0.010 + 0.016 * hard);
    blow(&deep, 0.5, &struck(secs, &core, wool, seed + 1), 1.2 + 1.2 * hard, secs)
}

/// Somebody lands on the floor, or on something as large: `hard` 0 to 1.
pub(super) fn floor(hard: f64, seed: u64) -> Vec<f64> {
    let hard = hard.clamp(0.0, 1.0);
    let secs = 0.3 + 0.4 * hard;
    let mut deep = synth::thud(secs, 120.0, 52.0 - 12.0 * hard, seed);
    add(&mut deep, &synth::kick(1.0, 0.16 + 0.1 * hard, 130.0, 44.0), 0.0, 0.6);
    let boards = [
        (171.0, 0.05 + 0.03 * hard, 1.0),
        (296.0, 0.035 + 0.02 * hard, 0.8),
        (478.0, 0.02 + 0.015 * hard, 0.6),
        (820.0, 0.01, 0.3),
    ];
    let dust = (3.6, 250.0, 2400.0, 0.012 + 0.03 * hard);
    blow(
        &deep,
        0.55,
        &struck(secs, &boards, dust, seed + 1),
        1.3 + 1.2 * hard,
        secs,
    )
}

/// A blow: what is deep in it, at most `low` of what is not, and both driven by `drive`: a small loudspeaker plays only what
/// is over the bass, and that has to be the blow as well.
fn blow(deep: &[f64], low: f64, rest: &[f64], drive: f64, secs: f64) -> Vec<f64> {
    let peak = deep.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    let mut x = rest.to_vec();
    add(&mut x, deep, 0.0, low * TOP / peak);
    x.truncate(len(secs).max(rest.len()));
    trimmed(
        x.into_iter().map(|v| dmath::tanh(drive * v)).collect(),
        0.0006,
        0.3 * secs,
    )
}

/// Thrown into the ropes: they take it, and swing.
pub(super) fn ropes(seed: u64) -> Vec<f64> {
    let n = len(0.5);
    let twang: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            // (three ropes, none quite like the others)
            let swing = t + 0.0006 * dmath::sin(TAU * 11.0 * t);
            [
                (78.0, 0.8),
                (157.0, 0.9),
                (236.0, 1.0),
                (331.0, 0.8),
                (412.0, 0.55),
                (655.0, 0.3),
            ]
            .iter()
            .map(|(f, g)| g * dmath::sin(TAU * f * swing) * dmath::exp(-t / (0.02 + 34.0 / f)))
            .sum()
        })
        .collect();
    let mut x = trimmed(twang, 0.002, 0.2);
    add(&mut x, &felt(0.6, seed), 0.0, 1.0);
    trimmed(x.into_iter().map(|v| dmath::tanh(1.3 * v)).collect(), 0.001, 0.15)
}

/// It slips out from between two sticks: a small squeak, down.
pub(super) fn squeak() -> Vec<f64> {
    let secs = 0.17;
    let n = len(secs);
    let rough = synth::lp(&synth::noise(408, n), 120.0, 2);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let f = 760.0 - 470.0 * ease(u);
            ph += f * (1.0 + 0.2 * rough[i].clamp(-0.5, 0.5)) / SRF;
            let g = dmath::sin(PI * dmath::pow(u, 0.7));
            g * (dmath::sin(TAU * ph) + 0.45 * dmath::sin(2.0 * TAU * ph) + 0.3 * dmath::sin(3.0 * TAU * ph))
        })
        .collect();
    trimmed(x, 0.006, 0.03)
}

/// A grand piano rolls on its castors for `secs`: iron wheels on boards, nearer and nearer.
pub(super) fn castors(secs: f64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(409, n);
    let (boards, iron) = (synth::bp(&noise, 60.0, 260.0, 2), synth::bp(&noise, 500.0, 1600.0, 2));
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            let turn = 0.72 + 0.28 * dmath::sin(TAU * (9.0 + 5.0 * u) * t);
            (2.2 * boards[i] + 0.35 * iron[i]) * turn * (0.35 + 0.65 * u)
        })
        .collect();
    // a gap between two boards every now and then
    let (mut t, mut k) = (0.06, 0);
    while t < secs - 0.05 {
        let bump = struck(
            0.09,
            &[(148.0 + 60.0 * dice(409, k), 0.018, 1.0), (520.0, 0.008, 0.4)],
            (0.6, 400.0, 2200.0, 0.004),
            410 + k,
        );
        add(&mut x, &bump, t, 0.3 + 0.3 * t / secs);
        t += 0.11 + 0.07 * dice(409, 50 + k);
        k += 1;
    }
    x.truncate(n);
    trimmed(x, 0.08, 0.03)
}

/// Somebody knocks from inside a piano: hollow, and far away.
pub(super) fn inside() -> Vec<f64> {
    let modes = [
        (118.0, 0.06, 0.7),
        (197.0, 0.05, 1.0),
        (331.0, 0.035, 0.8),
        (468.0, 0.02, 0.4),
    ];
    struck(0.3, &modes, (1.2, 150.0, 900.0, 0.008), 411)
}

/// Something in the dark of the bundle: a tiny *tick*.
pub(super) fn tick() -> Vec<f64> {
    struck(
        0.04,
        &[(1720.0, 0.005, 1.0), (2960.0, 0.003, 0.5)],
        (0.5, 2500.0, 8000.0, 0.001),
        412,
    )
}

/// A key as long as a plank comes down on the floor.
pub(super) fn plank(seed: u64) -> Vec<f64> {
    let f = 300.0 + 190.0 * dice(seed, 1);
    let modes = [
        (f, 0.034, 1.0),
        (2.71 * f, 0.016, 0.5),
        (5.1 * f, 0.007, 0.25),
        (108.0, 0.04, 0.6),
    ];
    let mut x = struck(0.26, &modes, (0.8, 700.0, 4500.0, 0.004), seed);
    add(
        &mut x,
        &struck(0.12, &modes[..2], (0.4, 700.0, 3500.0, 0.003), seed + 1),
        0.07 + 0.03 * dice(seed, 2),
        0.3,
    );
    trimmed(x, 0.0004, 0.06)
}

/// The bundle goes off, `size` 1; the last stick: 0.4. The bass is only its floor: what makes it large is the roar over that,
/// which every loudspeaker has.
pub(super) fn bang(size: f64, seed: u64) -> Vec<f64> {
    let size = size.clamp(0.2, 1.0);
    let secs = 0.6 + 1.2 * size;
    let n = len(secs);
    let mut deep = synth::thud(secs, 120.0, 58.0 - 26.0 * size, seed);
    add(&mut deep, &synth::kick(1.0, 0.3 + 0.12 * size, 150.0, 40.0), 0.0, 0.8);
    let noise = synth::noise(seed + 1, n);
    let (roar, tear, spray) = (
        synth::bp(&noise, 110.0, 620.0, 2),
        synth::bp(&noise, 600.0, 2800.0, 2),
        synth::bp(&noise, 2800.0, 9000.0, 2),
    );
    let mut rest: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let grumble = 1.0 + 0.35 * dmath::sin(TAU * 13.0 * t) * ease(t / 0.2);
            5.0 * roar[i] * grumble * dmath::exp(-t / (0.10 + 0.32 * size))
                + 3.0 * tear[i] * dmath::exp(-t / (0.05 + 0.10 * size))
                + 1.3 * spray[i] * dmath::exp(-t / (0.03 + 0.05 * size))
        })
        .collect();
    // and bits of it come down
    for k in 0..(26.0 * size) as u64 {
        let f = 500.0 + 1500.0 * dice(seed, 3 * k);
        let bit = struck(0.05, &[(f, 0.008, 1.0)], (0.8, 700.0, 4000.0, 0.003), seed + 60 + k);
        add(
            &mut rest,
            &bit,
            (0.25 + 0.6 * dice(seed, 3 * k + 1)) * secs,
            0.10 + 0.18 * dice(seed, 3 * k + 2),
        );
    }
    rest.truncate(n);
    blow(&deep, 0.8, &rest, 1.6, secs)
}

/// The red key comes down on wood, or on a head: *bonk*, on the pitch `f`.
pub(super) fn bonk(f: f64) -> Vec<f64> {
    let modes = [
        (f, 0.075, 1.0),
        (2.63 * f, 0.034, 0.5),
        (4.9 * f, 0.013, 0.3),
        (0.41 * f, 0.07, 0.45),
    ];
    let x = struck(0.45, &modes, (2.5, 800.0, 5000.0, 0.004), 413);
    trimmed(x.into_iter().map(|v| dmath::tanh(1.8 * v)).collect(), 0.0004, 0.1)
}

/// A fuse burns for `secs`, nearer and nearer, and stops where it is over.
pub(super) fn fuse(secs: f64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(414, n);
    let hiss = synth::bp(&noise, 2600.0, 9000.0, 2);
    let mut x: Vec<f64> = hiss
        .iter()
        .enumerate()
        .map(|(i, v)| v * (0.8 + 0.2 * dmath::sin(TAU * 23.0 * i as f64 / SRF)))
        .collect();
    let (mut t, mut k) = (0.01, 0);
    while t < secs - 0.02 {
        let f = 2200.0 + 3800.0 * dice(414, 2 * k);
        let spit = struck(0.02, &[(f, 0.002, 0.6)], (1.0, 2500.0, 9000.0, 0.0012), 415 + k % 40);
        add(&mut x, &spit, t, 1.2 + 2.0 * dice(414, 2 * k + 1));
        t += 0.012 + 0.05 * dice(414, 5000 + k);
        k += 1;
    }
    x.truncate(n);
    for (i, v) in x.iter_mut().enumerate() {
        let u = i as f64 / n as f64;
        *v *= 0.12 + 0.88 * u * u;
    }
    trimmed(x, 0.03, 0.002)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_noise_is_whole_and_ends_in_silence() {
        let all: [(&str, Vec<f64>); 21] = [
            ("tock", tock()),
            ("tok", tok()),
            ("pff", pff(0.2, 1)),
            ("click", click()),
            ("thwip", thwip()),
            ("lid", lid(0.0, 1)),
            ("the grand's", lid(1.0, 1)),
            ("clack", clack()),
            ("a small hammer", felt(0.0, 1)),
            ("the big one", felt(1.0, 1)),
            ("floor", floor(1.0, 1)),
            ("ropes", ropes(1)),
            ("squeak", squeak()),
            ("castors", castors(0.7)),
            ("inside", inside()),
            ("tick", tick()),
            ("plank", plank(1)),
            ("KABOOM", bang(1.0, 11)),
            ("the last stick", bang(0.4, 12)),
            ("bonk", bonk(220.0)),
            ("fuse", fuse(2.0)),
        ];
        for (name, x) in all {
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((peak - TOP).abs() < 1e-9, "{name} peaks at {peak}");
            assert!(x[0].abs() < 1e-3 && x[x.len() - 1].abs() < 1e-3, "{name} has an edge");
        }
    }
}

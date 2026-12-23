//! What the wind-up drummer's music ([`super::windup`]) is made of: its skins and plates, the key in its back, the toys, and the giant ones.
//! Every sound here is made new, is the same in every render, and is 1 at its loudest; how loud it is played is the music's business.
//!
//! The drums have a pitch: the music tunes them to the song's chord. Every one of them has a slap and a knock over its note, for a phone has
//! nothing under 200 Hz. Nothing here is a voice.

use bf_core::dmath::{self, PI};
use bf_sound::SRF;
use bf_sound::synth::{self, FILTER_O};

const TAU: f64 = 2.0 * PI;

pub(super) fn samples(seconds: f64) -> usize {
    (seconds.max(0.001) * SRF) as usize
}

/// `x`, 1 at its loudest.
fn unit(mut x: Vec<f64>) -> Vec<f64> {
    let top = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if top > 1e-9 {
        for v in &mut x {
            *v /= top;
        }
    }
    x
}

/// A number from 0 to 1 for the `i`th of something: scattered, and the same every time.
pub(super) fn dice(i: usize, seed: u64) -> f64 {
    let x = dmath::sin(12.9898 * (i as f64 + 1.0) + 78.233 * (seed % 1000) as f64) * 43758.5453;
    x - x.floor()
}

/// `dur` seconds of noise between `lo` and `hi` Hz.
fn hiss(dur: f64, lo: f64, hi: f64, seed: u64) -> Vec<f64> {
    synth::bp(&synth::noise(seed, samples(dur)), lo, hi, FILTER_O)
}

/// Every sample of `x` by what `f` gives for its time.
fn shaped(x: &[f64], f: impl Fn(f64) -> f64) -> Vec<f64> {
    x.iter().enumerate().map(|(i, v)| v * f(i as f64 / SRF)).collect()
}

/// `x` added on to `to` from `at` seconds on, `g` loud.
fn lay(to: &mut Vec<f64>, x: &[f64], at: f64, g: f64) {
    let i0 = (at.max(0.0) * SRF) as usize;
    if to.len() < i0 + x.len() {
        to.resize(i0 + x.len(), 0.0);
    }
    for (o, v) in to[i0..].iter_mut().zip(x) {
        *o += g * v;
    }
}

/// Several sounds struck at once, each as loud as it says, pressed into one: as loud as they are together, and no peak stands out of it.
pub(super) fn as_one(parts: &[(&[f64], f64)]) -> Vec<f64> {
    let mut out = Vec::new();
    for (x, g) in parts {
        lay(&mut out, x, 0.0, *g);
    }
    unit(out.iter().map(|v| dmath::tanh(1.5 * v)).collect())
}

/// `x` stopped with the hand after `at` seconds: it is gone within `fall`.
pub(super) fn choke(mut x: Vec<f64>, at: f64, fall: f64) -> Vec<f64> {
    let i0 = samples(at);
    let n = samples(fall).max(1);
    x.truncate(i0 + n);
    for (i, v) in x.iter_mut().skip(i0).enumerate() {
        let u = 1.0 - i as f64 / n as f64;
        *v *= u * u;
    }
    x
}

/// `x` at `rate` times its speed (a bigger one of the same thing is slower).
fn sped(x: &[f64], rate: f64) -> Vec<f64> {
    let n = (x.len() as f64 / rate) as usize;
    (0..n)
        .map(|i| {
            let at = i as f64 * rate;
            let j = at as usize;
            let u = at - j as f64;
            x.get(j).copied().unwrap_or(0.0) * (1.0 - u) + x.get(j + 1).copied().unwrap_or(0.0) * u
        })
        .collect()
}

/// A round skin's first modes: its pitch, how loud it is, how much sooner than the first it is gone.
const MODES: [(f64, f64, f64); 5] = [
    (1.0, 1.0, 1.0),
    (1.594, 0.55, 1.9),
    (2.136, 0.38, 2.6),
    (2.653, 0.22, 3.4),
    (3.156, 0.14, 4.2),
];

/// A drum of the pitch `f` Hz that rings for `ring` seconds, struck with a stick `slap` hard.
pub(super) fn skin(f: f64, ring: f64, slap: f64, seed: u64) -> Vec<f64> {
    let dur = 1.5 * ring + 0.03;
    let stick = hiss(dur, 1000.0, 5200.0, seed);
    let mut ph = 0.0;
    let x = stick
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = i as f64 / SRF;
            // the stroke stretches the skin: it starts sharp
            ph += TAU * f * (1.0 + 0.5 * dmath::exp(-t / 0.014)) / SRF;
            let body: f64 = MODES
                .iter()
                .map(|&(r, a, q)| a * dmath::exp(-2.3 * q * t / ring) * dmath::sin(ph * r))
                .sum();
            let knock = 0.35 * dmath::sin(TAU * 330.0 * t) * dmath::exp(-t / 0.014);
            let end = ((dur - t) / 0.02).clamp(0.0, 1.0);
            dmath::tanh(1.4 * (body + knock) + 1.5 * slap * v * dmath::exp(-t / 0.007)) * (t / 0.0006).min(1.0) * end
        })
        .collect();
    unit(x)
}

/// Its left foot: a kick drum whose note comes to rest at `f` Hz.
pub(super) fn kick(f: f64) -> Vec<f64> {
    let dur = 0.32;
    let click = hiss(dur, 1500.0, 6000.0, 211);
    let mut ph = 0.0;
    let x = click
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = i as f64 / SRF;
            ph += TAU * f * (1.0 + 3.4 * dmath::exp(-t / 0.017)) / SRF;
            let body = dmath::sin(ph) * dmath::exp(-t / 0.085);
            let knock = 0.5 * dmath::sin(TAU * 215.0 * t) * dmath::exp(-t / 0.022);
            dmath::tanh(1.7 * (body + knock) + 1.1 * v * dmath::exp(-t / 0.004)) * ((dur - t) / 0.04).clamp(0.0, 1.0)
        })
        .collect();
    unit(x)
}

/// The small drum on its head, struck by the stick in its tail.
pub(super) fn hat_drum(seed: u64) -> Vec<f64> {
    let wires = hiss(0.17, 2300.0, 9500.0, seed);
    let x = shaped(&wires, |t| 1.5 * dmath::exp(-t / 0.036));
    let tone: Vec<f64> = synth::tt(x.len())
        .iter()
        .map(|&t| {
            0.55 * dmath::sin(TAU * 345.0 * t) * dmath::exp(-t / 0.028)
                + 0.3 * dmath::sin(TAU * 552.0 * t) * dmath::exp(-t / 0.018)
        })
        .collect();
    unit(x.iter().zip(&tone).map(|(a, b)| a + b).collect())
}

/// The snare in the kit in its belly: it cracks with every clap.
pub(super) fn snare() -> Vec<f64> {
    let wires = hiss(0.26, 1300.0, 8500.0, 212);
    let x = shaped(&wires, |t| 1.3 * dmath::exp(-t / 0.055) + 1.2 * dmath::exp(-t / 0.008));
    let tone: Vec<f64> = synth::tt(x.len())
        .iter()
        .map(|&t| 0.8 * dmath::sin(TAU * (205.0 + 60.0 * dmath::exp(-t / 0.01)) * t) * dmath::exp(-t / 0.05))
        .collect();
    unit(x.iter().zip(&tone).map(|(a, b)| a + b).collect())
}

/// Two brass plates struck together: they ring for `ring` seconds, the lowest note in them `lo` Hz. The bigger, the lower.
pub(super) fn brass(ring: f64, lo: f64, seed: u64) -> Vec<f64> {
    let dur = 1.15 * ring + 0.05;
    let air = hiss(dur, 3200.0, 14000.0, seed);
    let mut x = shaped(&air, |t| {
        (1.1 * dmath::exp(-2.6 * t / ring) + 1.4 * dmath::exp(-t / 0.011)) * ((dur - t) / 0.03).clamp(0.0, 1.0)
    });
    // a plate has no note of its own: its partials stand close, and nowhere in a row
    for i in 0..30 {
        let f = lo * dmath::pow(1.0 + 0.62 * i as f64 + 0.5 * dice(i, seed), 1.12);
        if f > 13_000.0 {
            break;
        }
        let a = (0.35 + 0.65 * dice(i, seed + 7)) * 0.30 / (1.0 + 0.05 * i as f64);
        let fall = ring / 2.3 * (1.15 - 0.55 * i as f64 / 30.0);
        let at = dice(i, seed + 13);
        // the high ones only come once it has spread through the plate
        let bloom = 0.002 + 0.02 * ring.min(1.0) * i as f64 / 30.0;
        for (j, v) in x.iter_mut().enumerate() {
            let t = j as f64 / SRF;
            *v += a
                * dmath::sin(TAU * (f * t + at))
                * dmath::exp(-t / fall)
                * (t / bloom).min(1.0)
                * ((dur - t) / 0.03).clamp(0.0, 1.0);
        }
    }
    unit(x.iter().map(|v| dmath::tanh(1.3 * v)).collect())
}

/// One click of a ratchet that sounds at `f` Hz: the pawl drops off a tooth on to the box.
pub(super) fn click(f: f64) -> Vec<f64> {
    let x = hiss(0.05, 2400.0, 9000.0, 213);
    unit(
        x.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                1.2 * v * dmath::exp(-t / 0.0022)
                    + 0.6 * dmath::sin(TAU * f * t) * dmath::exp(-t / 0.011)
                    + 0.35 * dmath::sin(TAU * 2.76 * f * t) * dmath::exp(-t / 0.006)
                    + 0.35 * dmath::sin(TAU * 0.31 * f * t) * dmath::exp(-t / 0.013)
            })
            .collect(),
    )
}

/// The key turned: `n` clicks in `dur` seconds, the last one, on its time, the hardest: krr-r-r-k. They come wider apart for `bend` over 1, closer
/// under it; each a little higher than the one before.
pub(super) fn ratchet(n: usize, dur: f64, f: f64, bend: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for i in 0..n {
        let u = i as f64 / (n.max(2) - 1) as f64;
        let last = i + 1 == n;
        let x = click(f * (1.0 + 0.16 * u));
        lay(
            &mut out,
            &x,
            dur * dmath::pow(u, bend),
            if last { 1.0 } else { 0.45 + 0.2 * u },
        );
    }
    unit(out)
}

/// The same key as tall as a house.
pub(super) fn big_ratchet(n: usize, dur: f64, f: f64, seed: u64) -> Vec<f64> {
    let mut out = Vec::new();
    for i in 0..n {
        let u = i as f64 / (n.max(2) - 1) as f64;
        let mut one = sped(&click(3.0 * f * (1.0 + 0.1 * u)), 0.5);
        lay(&mut one, &skin(0.5 * f, 0.10, 0.7, seed + i as u64), 0.0, 0.9);
        lay(
            &mut out,
            &one,
            dur * dmath::pow(u, 1.25),
            if i + 1 == n { 1.0 } else { 0.5 + 0.2 * u },
        );
    }
    unit(out)
}

/// A wooden block of the pitch `f` Hz: tok.
pub(super) fn tok(f: f64) -> Vec<f64> {
    let x = hiss(0.16, 1500.0, 6000.0, 214);
    unit(
        x.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                0.4 * v * dmath::exp(-t / 0.003)
                    + dmath::sin(TAU * f * (1.0 + 0.05 * dmath::exp(-t / 0.006)) * t) * dmath::exp(-t / 0.034)
                    + 0.35 * dmath::sin(TAU * 2.42 * f * t) * dmath::exp(-t / 0.012)
            })
            .collect(),
    )
}

/// Two sticks as long as the ring click together.
pub(super) fn log(f: f64, seed: u64) -> Vec<f64> {
    let mut x = sped(&tok(1.6 * f), 0.62);
    lay(&mut x, &skin(0.5 * f, 0.10, 1.0, seed), 0.0, 0.5);
    unit(x)
}

/// The closed hi-hat: tsk.
pub(super) fn tsk() -> Vec<f64> {
    let x = hiss(0.09, 5200.0, 14000.0, 215);
    unit(shaped(&x, |t| {
        dmath::exp(-t / 0.014) * (0.8 + 0.2 * dmath::sin(TAU * 6100.0 * t))
    }))
}

/// The plates tremble against each other for `dur` seconds: it shivers.
pub(super) fn shiver(dur: f64, seed: u64) -> Vec<f64> {
    let one = choke(brass(0.05, 1500.0, seed), 0.012, 0.012);
    let mut out = Vec::new();
    let mut t = 0.0;
    let mut i = 0;
    while t < dur {
        let u = t / dur;
        lay(
            &mut out,
            &one,
            t,
            (1.0 - 0.75 * u) * (0.55 + 0.45 * dice(i, seed)) * if i % 2 == 0 { 1.0 } else { 0.7 },
        );
        t += 0.034 + 0.008 * dice(i, seed + 3) + 0.02 * u;
        i += 1;
    }
    unit(out)
}

/// A metal disc of the pitch `f` Hz that rolls on its edge for `dur` seconds and spins down: wub, wub, wub-wub-wubwub, and it lies.
pub(super) fn coin(dur: f64, f: f64, seed: u64) -> Vec<f64> {
    let rub = hiss(dur + 0.08, 900.0, 4200.0, seed);
    let mut turn = 0.0;
    let x = rub
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = i as f64 / SRF;
            let u = (t / dur).min(1.0);
            // the lower it leans the faster it goes round
            turn += (3.5 + 1.2 / (1.06 - u)) / SRF;
            let on = 0.5 + 0.5 * dmath::sin(TAU * turn);
            let wub = on * on * on;
            let ring = 0.6 * dmath::sin(TAU * f * t)
                + 0.4 * dmath::sin(TAU * 1.51 * f * t)
                + 0.35 * dmath::sin(TAU * 2.76 * f * t)
                + 0.2 * dmath::sin(TAU * 4.07 * f * t);
            let end = if t > dur { dmath::exp(-(t - dur) / 0.012) } else { 1.0 };
            (0.16 + wub) * (0.75 * ring + 0.7 * v) * (0.55 + 0.45 * (1.0 - u)) * end * (t / 0.01).min(1.0)
        })
        .collect();
    let mut x = unit(x);
    lay(&mut x, &choke(brass(0.12, 900.0, seed + 1), 0.03, 0.03), dur, 0.5);
    unit(x)
}

/// One of its plates rolled across the floor for `dur` seconds, on its rim.
pub(super) fn rolling(dur: f64, seed: u64) -> Vec<f64> {
    let rub = hiss(dur, 500.0, 3000.0, seed);
    unit(
        rub.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let u = t / dur;
                // a flat spot comes round with every turn
                let turn = (t * 9.0).fract();
                let bump = dmath::exp(-turn * 6.0);
                let ring = 0.3 * dmath::sin(TAU * 831.0 * t)
                    + 0.25 * dmath::sin(TAU * 1394.0 * t)
                    + 0.18 * dmath::sin(TAU * 2215.0 * t);
                (1.2 * v + ring) * (0.35 + 0.65 * bump) * (u * 8.0).min(1.0) * ((1.0 - u) * 6.0).min(1.0)
            })
            .collect(),
    )
}

/// Something wet slips out from between two plates, `dur` seconds long.
pub(super) fn squeak(dur: f64) -> Vec<f64> {
    let wet = hiss(dur, 1200.0, 6000.0, 216);
    let mut ph = 0.0;
    unit(
        wet.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let u = t / dur;
                // it sticks, it slips: up, and off
                let f = 620.0 + 1700.0 * u * u + 140.0 * dmath::sin(TAU * 3.0 * u);
                ph += TAU * f / SRF;
                let grain = 0.6 + 0.4 * dmath::sin(TAU * 64.0 * t);
                (dmath::sin(ph) + 0.3 * dmath::sin(3.0 * ph) + 0.5 * v)
                    * grain
                    * (t / 0.012).min(1.0)
                    * ((1.0 - u) * 5.0).min(1.0)
            })
            .collect(),
    )
}

/// A pop from `f0` to `f1` Hz in `dur` seconds.
pub(super) fn pop(f0: f64, f1: f64, dur: f64) -> Vec<f64> {
    let air = hiss(dur + 0.05, 800.0, 5000.0, 217);
    let mut ph = 0.0;
    unit(
        air.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let u = (t / dur).min(1.0);
                ph += TAU * f0 * dmath::pow(f1 / f0, u) / SRF;
                dmath::sin(ph) * (t / 0.002).min(1.0) * dmath::exp(-3.0 * t / dur) + 0.6 * v * dmath::exp(-t / 0.003)
            })
            .collect(),
    )
}

/// Something small falls into a full glass: down goes the note, and up.
pub(super) fn plop() -> Vec<f64> {
    let mut x = pop(760.0, 260.0, 0.07);
    lay(&mut x, &pop(300.0, 980.0, 0.13), 0.055, 0.9);
    lay(&mut x, &pop(620.0, 1500.0, 0.06), 0.20, 0.35);
    unit(x)
}

/// A cork shoots out of a bottle.
pub(super) fn cork() -> Vec<f64> {
    let mut x = pop(420.0, 1150.0, 0.075);
    lay(
        &mut x,
        &unit(shaped(&hiss(0.2, 300.0, 1800.0, 218), |t| dmath::exp(-t / 0.018))),
        0.0,
        0.9,
    );
    unit(x)
}

/// The toy kit in the enemy's head: feet of `f` Hz in a tin box.
pub(super) fn toy_drum(f: f64, wires: bool, seed: u64) -> Vec<f64> {
    let rattle = hiss(0.12, 2600.0, 8000.0, seed);
    unit(
        rattle
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let body = dmath::sin(TAU * f * (1.0 + 0.4 * dmath::exp(-t / 0.008)) * t) * dmath::exp(-t / 0.022)
                    + 0.5 * dmath::sin(TAU * 2.1 * f * t) * dmath::exp(-t / 0.012);
                let hit = if wires {
                    1.4 * dmath::exp(-t / 0.024)
                } else {
                    0.7 * dmath::exp(-t / 0.003)
                };
                body * if wires { 0.6 } else { 1.0 } + v * hit
            })
            .collect(),
    )
}

/// A tooth of a music box's comb, tuned to `f` Hz.
pub(super) fn tine(f: f64) -> Vec<f64> {
    let n = samples(0.55);
    unit(
        synth::tt(n)
            .iter()
            .map(|&t| {
                let end = ((0.55 - t) / 0.05).clamp(0.0, 1.0);
                (dmath::sin(TAU * f * t) * dmath::exp(-t / 0.16)
                    + 0.4 * dmath::sin(TAU * 2.0 * f * t) * dmath::exp(-t / 0.08)
                    + 0.3 * dmath::sin(TAU * 5.41 * f * t) * dmath::exp(-t / 0.025))
                    * (t / 0.0008).min(1.0)
                    * end
            })
            .collect(),
    )
}

/// The drum the ring has become, tuned to `f` Hz: it rings for `ring` seconds, and so do its octave and its twelfth, which a phone can play.
pub(super) fn giant(f: f64, ring: f64, seed: u64) -> Vec<f64> {
    let mut x = skin(f, ring, 0.6, seed);
    lay(&mut x, &skin(2.0 * f, 0.7 * ring, 0.8, seed + 1), 0.0, 0.75);
    lay(&mut x, &skin(3.0 * f, 0.45 * ring, 0.3, seed + 2), 0.0, 0.4);
    // the flat of a stick as thick as a tree
    let slap = shaped(&hiss(0.12, 180.0, 1500.0, seed + 3), |t| dmath::exp(-t / 0.02));
    lay(&mut x, &unit(slap), 0.0, 0.8);
    unit(x.iter().map(|v| dmath::tanh(1.25 * v)).collect())
}

/// A skin that is tightened, or let go, while it hums: from `f0` to `f1` Hz in `dur` seconds, as the pedal of a kettle drum does it.
pub(super) fn pedal(f0: f64, f1: f64, dur: f64, seed: u64) -> Vec<f64> {
    let grain = hiss(dur, 300.0, 1600.0, seed);
    let mut ph = 0.0;
    unit(
        grain
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let u = t / dur;
                ph += TAU * f0 * dmath::pow(f1 / f0, u * u * (3.0 - 2.0 * u)) / SRF;
                // the rope that pulls it creaks
                let creak = dmath::exp(-(t * (17.0 + 12.0 * u)).fract() * 5.0);
                let hum: f64 = [(1.0, 1.0), (2.0, 0.7), (2.99, 0.4), (4.02, 0.2)]
                    .iter()
                    .map(|&(r, a)| a * dmath::sin(ph * r))
                    .sum();
                (hum * (0.7 + 0.3 * creak) + 1.6 * v * creak) * (u * 6.0).min(1.0) * ((1.0 - u) * 7.0).min(1.0)
            })
            .collect(),
    )
}

/// Many people clap once, nearly together: `n` of them within `spread` seconds.
pub(super) fn crowd(n: usize, spread: f64, seed: u64) -> Vec<f64> {
    let mut out = vec![0.0; samples(0.05)];
    for i in 0..n {
        let (a, b, c) = (dice(i, seed), dice(i, seed + 5), dice(i, seed + 9));
        let mid = 800.0 + 1700.0 * b;
        let hand = hiss(0.12, 0.62 * mid, 1.7 * mid, seed + 31 * i as u64);
        let hand = shaped(&hand, |t| {
            dmath::exp(-t / (0.006 + 0.008 * c)) + 0.10 * dmath::exp(-t / 0.035)
        });
        // most are on it, a few are not
        let at = spread * (0.5 + 0.5 * (a - dice(i, seed + 17)));
        lay(&mut out, &unit(hand), at, 0.35 + 0.65 * c);
    }
    unit(out)
}

/// A sheet of brass that bends: it wobbles `from` times a second and ever slower, for `dur` seconds, and is tuned to `f` Hz.
pub(super) fn sheet(f: f64, from: f64, dur: f64, seed: u64) -> Vec<f64> {
    let shine = hiss(dur, 2500.0, 9000.0, seed);
    let (mut ph, mut wave) = (0.0, 0.0);
    unit(
        shine
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let u = t / dur;
                wave += TAU * from * (1.0 - 0.55 * u) / SRF;
                let bent = dmath::sin(wave);
                ph += TAU * f * (1.0 + 0.13 * bent * (1.0 - 0.5 * u)) / SRF;
                let ring: f64 = [
                    (1.0, 0.7),
                    (1.83, 0.55),
                    (2.71, 0.5),
                    (3.94, 0.4),
                    (5.12, 0.3),
                    (6.87, 0.2),
                ]
                .iter()
                .map(|&(r, a)| a * dmath::sin(ph * r))
                .sum();
                (ring + 0.9 * v)
                    * (0.35 + 0.65 * (0.5 + 0.5 * bent))
                    * (t / 0.01).min(1.0)
                    * (1.0 - u)
                    * ((1.0 - u) * 8.0).min(1.0)
            })
            .collect(),
    )
}

/// Its mainspring jumps out.
pub(super) fn spring(dur: f64, seed: u64) -> Vec<f64> {
    let snap = hiss(dur, 1500.0, 9000.0, seed);
    let (mut ph, mut wave) = (0.0, 0.0);
    unit(
        snap.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let u = t / dur;
                wave += TAU * (15.0 - 9.0 * u) / SRF;
                ph += TAU * (235.0 + 60.0 * u) * (1.0 + 0.30 * dmath::sin(wave) * (1.0 - 0.6 * u)) / SRF;
                let coil: f64 = [(1.0, 0.8), (2.76, 0.6), (5.4, 0.45), (8.9, 0.25)]
                    .iter()
                    .map(|&(r, a)| a * dmath::sin(ph * r))
                    .sum();
                coil * dmath::exp(-2.8 * u) * ((1.0 - u) * 8.0).min(1.0) + 1.3 * v * dmath::exp(-t / 0.006)
            })
            .collect(),
    )
}

/// A stick on the flat enemy: a ride cymbal whose bell sounds `f` Hz.
pub(super) fn ride(f: f64, seed: u64) -> Vec<f64> {
    let dur = 0.95;
    let wash = hiss(dur, 4800.0, 13000.0, seed);
    unit(
        wash.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f64 / SRF;
                let ping = 0.55 * dmath::sin(TAU * f * t) * dmath::exp(-t / 0.30)
                    + 0.38 * dmath::sin(TAU * 2.41 * f * t + 1.0) * dmath::exp(-t / 0.22)
                    + 0.30 * dmath::sin(TAU * 3.73 * f * t + 2.0) * dmath::exp(-t / 0.16)
                    + 0.22 * dmath::sin(TAU * 5.18 * f * t) * dmath::exp(-t / 0.10);
                let end = ((dur - t) / 0.06).clamp(0.0, 1.0);
                (ping + v * (0.34 * dmath::exp(-t / 0.22) + 0.9 * dmath::exp(-t / 0.004))) * end
            })
            .collect(),
    )
}

/// A thing is dragged off over the floor in `heaves` heaves, `dur` seconds in all.
pub(super) fn drag(dur: f64, heaves: usize, seed: u64) -> Vec<f64> {
    let rub = hiss(dur, 900.0, 5200.0, seed);
    let ring = hiss(dur, 2700.0, 3300.0, seed + 1);
    unit(
        rub.iter()
            .zip(&ring)
            .enumerate()
            .map(|(i, (v, r))| {
                let t = i as f64 / SRF;
                let u = t / dur;
                let h = (u * heaves as f64).fract();
                let pull = if h < 0.6 { dmath::sin(PI * h / 0.6) } else { 0.0 };
                (v + 0.8 * r) * pull * pull * (1.0 - 0.75 * u)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything in the box sounds, is as loud as 1 at its loudest and has ended when it stops.
    #[test]
    fn every_toy_works() {
        let all: [(&str, Vec<f64>); 26] = [
            ("skin", skin(110.0, 0.2, 1.0, 1)),
            ("kick", kick(55.0)),
            ("hat drum", hat_drum(3)),
            ("snare", snare()),
            ("brass", brass(0.6, 420.0, 4)),
            ("click", click(900.0)),
            ("ratchet", ratchet(5, 0.3, 900.0, 1.4)),
            ("big ratchet", big_ratchet(4, 0.4, 220.0, 5)),
            ("tok", tok(660.0)),
            ("log", log(330.0, 6)),
            ("tsk", tsk()),
            ("shiver", shiver(0.3, 7)),
            ("coin", coin(0.6, 1400.0, 8)),
            ("rolling", rolling(0.6, 9)),
            ("squeak", squeak(0.25)),
            ("pop", pop(400.0, 900.0, 0.08)),
            ("plop", plop()),
            ("cork", cork()),
            ("toy drum", toy_drum(300.0, true, 10)),
            ("tine", tine(880.0)),
            ("giant", giant(55.0, 0.9, 11)),
            ("pedal", pedal(40.0, 80.0, 0.6, 12)),
            ("crowd", crowd(12, 0.04, 13)),
            ("sheet", sheet(220.0, 9.0, 0.8, 14)),
            ("spring", spring(0.8, 15)),
            ("ride", ride(1100.0, 16)),
        ];
        for (name, x) in &all {
            let top = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!((top - 1.0).abs() < 1e-6, "{name}: {top}");
            let end = x.iter().rev().take(24).fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(end < 0.05, "{name} stops at {end}");
        }
    }

    /// A drum sounds the note it is tuned to.
    #[test]
    fn the_drums_have_a_pitch() {
        for f in [82.4, 110.0, 164.8] {
            let x = skin(f, 0.5, 0.5, 1);
            // from where the stroke has died away: how much of each pitch is in it
            let at = |g: f64| {
                let (mut a, mut b) = (0.0, 0.0);
                for (i, v) in x.iter().enumerate().skip(samples(0.06)) {
                    let p = TAU * g * i as f64 / SRF;
                    a += v * dmath::sin(p);
                    b += v * dmath::cos(p);
                }
                (a * a + b * b).sqrt()
            };
            let own = at(f);
            for off in [0.94, 1.06, 1.26, 0.8] {
                assert!(own > 1.5 * at(f * off), "{f} Hz, {off}");
            }
        }
    }

    #[test]
    fn a_choked_plate_is_quiet() {
        let x = choke(brass(1.0, 420.0, 4), 0.12, 0.03);
        assert_eq!(x.len(), samples(0.12) + samples(0.03));
        assert!(x.last().is_some_and(|v| v.abs() < 1e-3));
    }
}

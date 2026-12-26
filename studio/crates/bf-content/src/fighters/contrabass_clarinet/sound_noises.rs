//! What a harbour in the fog makes besides notes: a small motor, tyres, a wet rope, bells, a mine, a kraken's arms, a ship's horn,
//! steel and water.
//!
//! Nothing here is a recording. A rope is a plucked string that goes slack at once, a creak is fibres that stick and slip a few
//! dozen times a second, a ship's horn is a steel plate that opens and shuts like a very large reed.
//!
//! Every function gives mono samples at [`SRF`] that start and end in silence and peak at [`TOP`]; the same call gives the same
//! samples. What is low has something between 200 and 2000 Hz too, because a telephone has nothing under that.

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

fn two_to(x: f64) -> f64 {
    dmath::pow(2.0, x)
}

/// A number from 0 to 1 that is always the same for `a` and `b`.
fn chance(a: u64, b: u64) -> f64 {
    let v = dmath::sin(a as f64 * 12.9898 + b as f64 * 78.233 + 1.7) * 43758.5453;
    v - v.floor()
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

/// `x` up to `secs`, its last `fade` seconds of that faded out.
pub(super) fn upto(mut x: Vec<f64>, secs: f64, fade: f64) -> Vec<f64> {
    let n = (secs.max(0.0) * SRF) as usize;
    if n < x.len() {
        x.truncate(n);
        for (i, v) in x.iter_mut().enumerate() {
            *v *= ease((n - 1 - i) as f64 / SRF / fade.max(1e-4));
        }
    }
    x
}

/// `y` added to `x` from `at` seconds on, times `g`.
pub(super) fn add(x: &mut Vec<f64>, y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    if x.len() < from + y.len() {
        x.resize(from + y.len(), 0.0);
    }
    for (o, v) in x[from..].iter_mut().zip(y) {
        *o += g * v;
    }
}

/// `x` peaking at [`TOP`].
pub(super) fn evened(x: Vec<f64>) -> Vec<f64> {
    trimmed(x, 0.003, 0.03)
}

/// `x` played `cents(seconds)` higher (lower: under 0), as long as it lasts.
pub(super) fn glide(x: &[f64], cents: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut at = 0.0;
    let mut out = Vec::with_capacity(x.len());
    while (at as usize) + 2 < x.len() && out.len() < 2 * x.len() {
        let j = at as usize;
        let u = at - j as f64;
        out.push(x[j] * (1.0 - u) + x[j + 1] * u);
        at += two_to(cents((out.len() - 1) as f64 / SRF) / 1200.0);
    }
    out
}

/// Struck and ringing: `parts` of (Hz, how loud, seconds until a third is left).
fn rings(parts: &[(f64, f64, f64)], secs: f64) -> Vec<f64> {
    (0..len(secs))
        .map(|i| {
            let t = i as f64 / SRF;
            parts
                .iter()
                .map(|&(f, a, d)| a * dmath::sin(TAU * f * t) * dmath::exp(-t / d))
                .sum()
        })
        .collect()
}

/// Noise between `lo` and `hi` Hz that is over in about `d` seconds.
fn tick(seed: u64, lo: f64, hi: f64, d: f64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, len(6.0 * d)), lo, hi, 2);
    let y = x
        .iter()
        .enumerate()
        .map(|(i, v)| v * dmath::exp(-(i as f64) / SRF / d))
        .collect();
    trimmed(y, 0.0004, d)
}

/// A tone from `from` to `to` Hz, most of the way in the first `quick` seconds, a third of it left after `dies`.
fn falling(from: f64, to: f64, quick: f64, dies: f64, secs: f64) -> Vec<f64> {
    let mut ph = 0.0;
    (0..len(secs))
        .map(|i| {
            let t = i as f64 / SRF;
            ph += TAU * (to + (from - to) * dmath::exp(-t / quick)) / SRF;
            (dmath::sin(ph) + 0.3 * dmath::sin(2.0 * ph)) * dmath::exp(-t / dies)
        })
        .collect()
}

/// `x` through a ring at `f(u)` Hz (`u` 0 to 1 over its length), `q` sharp.
fn through(x: &[f64], f: impl Fn(f64) -> f64, q: f64) -> Vec<f64> {
    let (mut low, mut band) = (0.0, 0.0);
    let n = x.len();
    x.iter()
        .enumerate()
        .map(|(i, v)| {
            let a = dmath::tan(PI * f(i as f64 / n as f64).clamp(20.0, 12000.0) / SRF);
            let d = 1.0 / (1.0 + a * (a + 1.0 / q));
            let high = d * (v - (a + 1.0 / q) * band - low);
            let b = a * high + band;
            let l = a * b + low;
            band = a * high + b;
            low = a * b + l;
            b
        })
        .collect()
}

// ------------------------------------------------------------------------------------------------------------- the tug

/// The knock a toot begins with, the flap over the pipe: what a telephone hears of it first.
pub(super) fn flap(seed: u64) -> Vec<f64> {
    let mut x = rings(&[(410.0, 1.0, 0.018), (930.0, 0.6, 0.010), (1650.0, 0.35, 0.006)], 0.09);
    add(&mut x, &tick(seed, 500.0, 3000.0, 0.006), 0.0, 0.8);
    trimmed(x, 0.0005, 0.03)
}

/// One stroke of the motor; `load` 0 (running light) to 1 (pushing): lower, longer and rougher.
pub(super) fn putt(load: f64, seed: u64) -> Vec<f64> {
    let secs = 0.075 + 0.03 * load;
    let mut x = falling(
        190.0 - 40.0 * load,
        72.0 - 12.0 * load,
        0.012,
        0.024 + 0.012 * load,
        secs,
    );
    let puff = synth::bp(&synth::noise(seed, len(secs)), 260.0, 1500.0 - 400.0 * load, 2);
    for (i, (v, p)) in x.iter_mut().zip(&puff).enumerate() {
        *v = 0.8 * *v + (0.9 + 0.6 * load) * p * dmath::exp(-(i as f64) / SRF / (0.014 + 0.01 * load));
    }
    trimmed(x, 0.001, 0.02)
}

/// The motor chokes: strokes that come slower and slower for `secs`, and one last cough.
pub(super) fn choke(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs)];
    let (mut t, mut i, mut gap) = (0.0, 0u64, 0.045);
    while t < secs - 0.12 {
        add(
            &mut x,
            &putt(chance(seed, i), seed + i),
            t,
            0.5 + 0.5 * chance(seed + 1, i),
        );
        t += gap * (0.7 + 0.6 * chance(seed + 2, i));
        gap *= 1.16;
        i += 1;
    }
    add(&mut x, &putt(1.0, seed + 91), (secs - 0.11).max(0.0), 1.0);
    trimmed(x, 0.001, 0.03)
}

/// BOMP: a tyre on something round. It gives, and gives back.
pub(super) fn bomp(seed: u64) -> Vec<f64> {
    let secs = 0.34;
    let n = len(secs);
    let mut ph = 0.0;
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            // (down while it is squashed, up again as it swells)
            let f = 120.0 + 210.0 * dmath::exp(-t / 0.014) + 46.0 * ease((t - 0.05) / 0.09);
            ph += TAU * f / SRF;
            let y = dmath::sin(ph) + 0.55 * dmath::sin(2.0 * ph) + 0.3 * dmath::sin(3.0 * ph);
            y * dmath::exp(-t / 0.085)
        })
        .collect();
    add(&mut x, &tick(seed, 350.0, 2200.0, 0.014), 0.0, 0.8);
    add(&mut x, &synth::thud(0.25, 130.0, 48.0, seed + 1), 0.0, 0.6);
    trimmed(x, 0.0008, 0.08)
}

/// TWANG: a thick rope pulled straight. `slack` 0 to 1: how far the note sinks after it.
pub(super) fn twang(secs: f64, slack: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let period = (SRF / 98.0) as usize;
    // a string plucked near its end, that loses its brightness fast (it is hemp, and wet)
    let mut line: Vec<f64> = synth::lp(&synth::noise(seed, period), 3800.0, 2);
    let mut raw = Vec::with_capacity(n);
    let mut last = 0.0;
    for i in 0..n {
        let j = i % period;
        let v = line[j];
        line[j] = 0.988 * (0.62 * v + 0.38 * last);
        last = v;
        raw.push(v);
    }
    // the pull lets go: the note sinks
    let mut out = Vec::with_capacity(n);
    let mut at = 0.0f64;
    while (at as usize) + 1 < n && out.len() < n {
        let (j, u) = (at as usize, at - at.floor());
        out.push(raw[j] * (1.0 - u) + raw[j + 1] * u);
        let t = out.len() as f64 / SRF;
        at += 0.62 + 0.38 * (1.0 - slack * ease(t / (0.6 * secs))) + 0.4 * dmath::exp(-t / 0.018);
    }
    let body = through(&out, |_| 200.0, 5.0);
    let nose = through(&out, |_| 760.0, 3.0);
    let mut x: Vec<f64> = (0..out.len())
        .map(|i| {
            let t = i as f64 / SRF;
            (0.5 * out[i] + 1.1 * body[i] + 0.9 * nose[i]) * dmath::exp(-t / (0.4 * secs))
        })
        .collect();
    add(&mut x, &tick(seed + 1, 700.0, 4200.0, 0.007), 0.0, 0.7);
    trimmed(x, 0.0006, 0.25 * secs)
}

/// The whip's crack at the end of a loop that snaps shut: it cuts through the air for `swish` seconds first.
pub(super) fn whip(swish: f64, seed: u64) -> Vec<f64> {
    let n = len(swish);
    let air = synth::noise(seed, n);
    let mut x: Vec<f64> = through(&air, |u| 420.0 + 2600.0 * u * u, 3.0)
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let u = i as f64 / n as f64;
            0.5 * v * u * u
        })
        .collect();
    let crack = tick(seed + 1, 900.0, 7000.0, 0.011);
    add(&mut x, &crack, swish, 1.6);
    add(&mut x, &tick(seed + 2, 400.0, 1800.0, 0.03), swish + 0.004, 0.7);
    trimmed(x, 0.01, 0.05)
}

/// A rope under strain for `secs`: its fibres stick and slip `from` times a second at first and `to` at the end.
pub(super) fn creak(secs: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut push = vec![0.0; n];
    let (mut t, mut i) = (0.004, 0u64);
    while t < secs - 0.02 {
        let u = t / secs;
        let loud = (0.4 + 0.6 * chance(seed, i)) * (0.5 + 0.5 * u);
        for (j, v) in push.iter_mut().skip((t * SRF) as usize).take(34).enumerate() {
            *v += loud * dmath::sin(TAU * j as f64 / 34.0);
        }
        t += (0.8 + 0.4 * chance(seed + 1, i)) / (from + (to - from) * u);
        i += 1;
    }
    let mut y = vec![0.0; n];
    for (f, g, q) in [(330.0, 1.0, 9.0), (820.0, 0.9, 11.0), (1540.0, 0.6, 10.0)] {
        for (o, v) in y.iter_mut().zip(through(&push, |u| f * (0.88 + 0.3 * u), q)) {
            *o += g * v;
        }
    }
    trimmed(y, 0.004, 0.04)
}

/// A small brass bell on the note `midi`.
pub(super) fn bell(midi: f64, secs: f64) -> Vec<f64> {
    let f = synth::mtof(midi);
    let d = 0.4 * secs;
    let mut x = rings(
        &[
            (0.5 * f, 0.35, d),
            (f, 1.0, d),
            (1.19 * f, 0.4, 0.7 * d),
            (1.5 * f, 0.25, 0.6 * d),
            (2.0 * f, 0.55, 0.5 * d),
            (2.66 * f, 0.3, 0.3 * d),
            (4.1 * f, 0.2, 0.15 * d),
        ],
        secs,
    );
    add(&mut x, &tick(23, 1800.0, 7000.0, 0.003), 0.0, 0.35);
    trimmed(x, 0.0006, 0.4 * secs)
}

/// `x` as it comes out of the fog: dull, and once more from further off, and once more.
pub(super) fn far(x: &[f64], dull: f64) -> Vec<f64> {
    let near = synth::lp(x, dull, 2);
    let mut y = near.clone();
    let mut echo = near;
    for (i, g) in [0.42, 0.25, 0.14, 0.08].into_iter().enumerate() {
        echo = synth::lp(&echo, 0.8 * dull, 2);
        add(&mut y, &echo, 0.11 * (i + 1) as f64 + 0.013 * (i * i) as f64, g);
    }
    trimmed(y, 0.002, 0.12)
}

// ------------------------------------------------------------------------------------------------------------- the mine

/// The cap flies off, and eight steel horns come out one after the other.
pub(super) fn armed(seed: u64) -> Vec<f64> {
    let mut x = falling(520.0, 130.0, 0.02, 0.04, 0.14);
    add(&mut x, &tick(seed, 700.0, 4200.0, 0.007), 0.0, 0.5);
    for i in 0..8 {
        add(
            &mut x,
            &click(1.0 + 0.05 * f64::from(i % 3), seed + i as u64),
            0.11 + 0.032 * f64::from(i),
            0.62,
        );
    }
    trimmed(x, 0.0006, 0.02)
}

/// A small steel click, `k` times as high as the lowest.
pub(super) fn click(k: f64, seed: u64) -> Vec<f64> {
    let mut x = rings(
        &[
            (1380.0 * k, 1.0, 0.009),
            (2270.0 * k, 0.7, 0.007),
            (3610.0 * k, 0.4, 0.004),
        ],
        0.05,
    );
    add(&mut x, &tick(seed, 1500.0, 6000.0, 0.002), 0.0, 0.6);
    trimmed(x, 0.0003, 0.015)
}

/// A mine that somebody bumps: a thick empty steel ball.
pub(super) fn tonk(seed: u64) -> Vec<f64> {
    let mut x = rings(
        &[
            (236.0, 1.0, 0.09),
            (521.0, 0.8, 0.07),
            (883.0, 0.5, 0.05),
            (1490.0, 0.35, 0.03),
        ],
        0.36,
    );
    add(&mut x, &tick(seed, 400.0, 2600.0, 0.006), 0.0, 0.7);
    trimmed(x, 0.0006, 0.1)
}

/// A glass quarter lights, on the note `midi`.
pub(super) fn ting(midi: f64) -> Vec<f64> {
    let f = synth::mtof(midi);
    let mut x = rings(&[(f, 1.0, 0.24), (2.32 * f, 0.5, 0.14), (4.25 * f, 0.3, 0.07)], 0.62);
    add(&mut x, &tick(41, 3000.0, 9000.0, 0.002), 0.0, 0.3);
    trimmed(x, 0.0006, 0.2)
}

/// BOOM: under water first, then out of it.
pub(super) fn boom(seed: u64) -> Vec<f64> {
    let secs = 1.1;
    let n = len(secs);
    let mut x = falling(150.0, 34.0, 0.09, 0.34, secs);
    let body = synth::bp(&synth::noise(seed, n), 160.0, 900.0, 2);
    let edge = synth::bp(&synth::noise(seed + 1, n), 700.0, 3600.0, 2);
    for (i, v) in x.iter_mut().enumerate() {
        let t = i as f64 / SRF;
        // (what of it is loud is loud past the edge: that is what a small speaker gets)
        let y = 0.9 * *v + 2.3 * body[i] * dmath::exp(-t / 0.15) + 1.2 * edge[i] * dmath::exp(-t / 0.045);
        *v = y / (1.0 + 0.6 * y.abs());
    }
    trimmed(x, 0.001, 0.3)
}

/// The column of water: up at once, and down again for the rest of `secs`.
pub(super) fn water(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let raw = synth::noise(seed, n);
    let (low, high) = (synth::bp(&raw, 300.0, 1300.0, 2), synth::bp(&raw, 1400.0, 5200.0, 2));
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let up = dmath::exp(-u / 0.16);
            let down = 0.75 * ease((u - 0.25) / 0.35) * ease((1.0 - u) / 0.4);
            low[i] * (up + down) + 0.6 * high[i] * (up + 0.7 * down)
        })
        .collect();
    for i in 0..(16.0 * secs) as u64 {
        let u = 0.45 + 0.5 * chance(seed, i);
        let drop = falling(
            700.0 + 900.0 * chance(seed + 2, i),
            900.0 + 900.0 * chance(seed + 2, i),
            0.02,
            0.02,
            0.08,
        );
        add(&mut x, &drop, u * secs, 0.10);
    }
    x.truncate(n);
    trimmed(x, 0.004, 0.2 * secs)
}

// ----------------------------------------------------------------------------------------------------------- the kraken

/// Something very big wakes up at the other end of the rope: a groan that sinks for `secs`.
pub(super) fn groan(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += (74.0 - 26.0 * ease(u) + 5.0 * dmath::sin(TAU * 1.7 * u)) / SRF;
            let p = ph - ph.floor();
            // (a throat that opens a little and shuts hard)
            let open = if p < 0.44 { dmath::sin(PI * p / 0.44) } else { 0.0 };
            open - 0.28
        })
        .collect();
    let mut x: Vec<f64> = raw.iter().map(|v| 0.5 * v).collect();
    for (a, b, g, q) in [
        (250.0, 170.0, 1.3, 4.0),
        (620.0, 390.0, 1.2, 6.0),
        (1150.0, 820.0, 0.6, 7.0),
    ] {
        for (o, v) in x.iter_mut().zip(through(&raw, |u| a + (b - a) * u, q)) {
            *o += g * v;
        }
    }
    let air = synth::bp(&synth::noise(seed, n), 200.0, 900.0, 2);
    for (o, v) in x.iter_mut().zip(&air) {
        *o += 0.18 * v;
    }
    trimmed(x, 0.12 * secs, 0.3 * secs)
}

/// An arm slaps the canvas: wet, flat and heavy.
pub(super) fn slap(big: f64, seed: u64) -> Vec<f64> {
    let secs = 0.4 * big;
    let n = len(secs);
    let skin = synth::bp(&synth::noise(seed, n), 500.0 / big, 4600.0, 2);
    let wet = synth::bp(&synth::noise(seed + 1, n), 260.0, 1000.0, 2);
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let late = t - 0.012 * big;
            let hit = dmath::exp(-t / 0.009)
                + if late > 0.0 {
                    0.85 * dmath::exp(-late / (0.026 * big))
                } else {
                    0.0
                };
            let suck = dmath::sin(TAU * 6.0 * t / big).abs() * dmath::exp(-t / (0.09 * big));
            skin[i] * hit + 0.8 * wet[i] * suck
        })
        .collect();
    add(&mut x, &synth::thud(0.3 * big, 170.0, 50.0, seed + 2), 0.0, 0.8);
    trimmed(x, 0.0008, 0.1)
}

/// It has somebody: rubber drawn tight for `secs`, higher and higher, with suckers that take hold one after the other.
pub(super) fn squeeze(secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += (120.0 + 130.0 * u * u + 14.0 * dmath::sin(TAU * 23.0 * u * secs)) / SRF;
            let p = ph - ph.floor();
            (if p < 0.3 { 1.0 - p / 0.3 } else { 0.0 }) - 0.15
        })
        .collect();
    let mut x: Vec<f64> = through(&raw, |u| 480.0 + 700.0 * u, 5.0)
        .iter()
        .enumerate()
        .map(|(i, v)| v * (0.35 + 0.65 * i as f64 / n as f64))
        .collect();
    let mut t = 0.03;
    let mut i = 0;
    while t < secs - 0.05 {
        let pop = falling(260.0 + 70.0 * i as f64, 520.0 + 70.0 * i as f64, 0.012, 0.014, 0.06);
        add(&mut x, &pop, t, 0.5);
        t += 0.085 - 0.004 * f64::from(i.min(10));
        i += 1;
    }
    x.truncate(n);
    trimmed(x, 0.02, 0.05)
}

/// One of its eyes lights up: a big dull lamp, *ping*.
pub(super) fn ping(midi: f64) -> Vec<f64> {
    let f = synth::mtof(midi);
    let mut x = rings(&[(f, 1.0, 0.3), (2.0 * f, 0.2, 0.2), (3.01 * f, 0.25, 0.09)], 0.8);
    add(&mut x, &tick(43, 900.0, 3000.0, 0.004), 0.0, 0.25);
    trimmed(x, 0.001, 0.3)
}

// ------------------------------------------------------------------------------------------------------------- the ship

/// A ship's horn on the note `midi`, blown for `secs`, its last air gone `tail` seconds later: a steel plate as wide as a door.
/// It starts a little flat, beats against itself, and what one hears on a small speaker is the edge of the plate.
pub(super) fn horn(midi: f64, secs: f64, tail: f64, seed: u64) -> Vec<f64> {
    let f = synth::mtof(midi);
    let n = len(secs + tail);
    let rise = (0.09f64).min(0.3 * secs);
    let loud = |h: f64| {
        let hz = h * f;
        // (round 260 and 650 Hz the horn's mouth helps)
        let mouth = |c: f64, w: f64| {
            let d = (hz - c) / w;
            dmath::exp(-d * d)
        };
        dmath::pow(h, -0.85) * (1.0 + 1.6 * mouth(260.0, 120.0) + 2.0 * mouth(650.0, 260.0))
            / (1.0 + dmath::pow(hz / 1900.0, 4.0))
    };
    let count = ((3600.0 / f) as usize).clamp(4, 60);
    let mut x = vec![0.0; n];
    for (voice, cents) in [(0u64, -5.0), (1, 4.0)] {
        let k = two_to(cents / 1200.0);
        // one turn of the wave, read at the pitch of the moment
        const TURN: usize = 4096;
        let mut turn = vec![0.0; TURN + 1];
        for h in 1..=count {
            let (a, ph) = (loud(h as f64), TAU * chance(seed + voice, h as u64));
            for (i, v) in turn.iter_mut().enumerate() {
                *v += a * dmath::sin(TAU * ((h * i) % TURN) as f64 / TURN as f64 + ph);
            }
        }
        let mut at = 0.0;
        for (i, v) in x.iter_mut().enumerate() {
            let t = i as f64 / SRF;
            let flat = -0.9 * dmath::exp(-t / 0.05) - 1.2 * ease((t - secs) / tail);
            at += f * k * two_to(flat / 12.0) / SRF;
            at -= f64::floor(at);
            let p = at * TURN as f64;
            let j = p as usize;
            *v += turn[j] + (turn[j + 1] - turn[j]) * (p - j as f64);
        }
    }
    let steam = synth::bp(&synth::noise(seed + 5, n), 300.0, 2400.0, 2);
    let most = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    for (i, v) in x.iter_mut().enumerate() {
        let t = i as f64 / SRF;
        // (the plate rattles)
        let y = 2.2 * *v / most * (1.0 + 0.1 * dmath::sin(TAU * 24.0 * t)) + 0.10 * steam[i];
        let on = ease(t / rise) * ease((secs + tail - t) / tail);
        *v = y / (1.0 + 0.5 * y.abs()) * on;
    }
    trimmed(x, 0.004, 0.05)
}

/// The hull comes nearer for `secs`: engines far down, plates that groan, water before the bow.
pub(super) fn hull(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let raw = synth::noise(seed, n);
    let deep = synth::bp(&raw, 34.0, 95.0, 2);
    let mid = synth::bp(&synth::noise(seed + 1, n), 170.0, 520.0, 2);
    let foam = synth::bp(&synth::noise(seed + 2, n), 900.0, 3200.0, 2);
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            let turns = 0.6 + 0.4 * dmath::sin(TAU * (3.0 + u) * t);
            (1.3 * deep[i] + 1.1 * mid[i] * turns + 0.5 * foam[i] * u) * (0.12 + 0.88 * u * u)
        })
        .collect();
    let mut i = 0;
    while 0.5 + 0.75 * f64::from(i) < secs - 0.4 {
        let at = 0.5 + 0.75 * f64::from(i);
        add(
            &mut x,
            &creak(0.42, 26.0, 44.0, seed + 11 + i as u64),
            at,
            0.16 + 0.3 * at / secs,
        );
        i += 1;
    }
    x.truncate(n);
    trimmed(x, 0.2, 0.012)
}

/// The bow touches somebody: *tink*, the smallest steel sound there is.
pub(super) fn tink() -> Vec<f64> {
    let mut x = rings(&[(2093.0, 1.0, 0.16), (3340.0, 0.6, 0.12), (5210.0, 0.35, 0.06)], 0.6);
    add(&mut x, &tick(47, 2500.0, 8000.0, 0.0015), 0.0, 0.4);
    trimmed(x, 0.0004, 0.2)
}

/// A tyre on a very big hull: *boop*.
pub(super) fn boop() -> Vec<f64> {
    let mut ph = 0.0;
    let x = (0..len(0.17))
        .map(|i| {
            let t = i as f64 / SRF;
            ph += TAU * (270.0 + 150.0 * ease(t / 0.09)) / SRF;
            (dmath::sin(ph) + 0.35 * dmath::sin(2.0 * ph)) * dmath::exp(-t / 0.06)
        })
        .collect();
    trimmed(x, 0.004, 0.05)
}

/// An anchor's chain runs out for `secs`: thick links, more and more of them.
pub(super) fn chain(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs)];
    let (mut t, mut i) = (0.0, 0u64);
    while t < secs - 0.05 {
        let u = t / secs;
        let f = 720.0 + 620.0 * chance(seed, i);
        let link = rings(
            &[
                (f, 1.0, 0.02),
                (1.57 * f, 0.7, 0.014),
                (2.9 * f, 0.5, 0.008),
                (0.52 * f, 0.5, 0.02),
            ],
            0.09,
        );
        add(&mut x, &link, t, (0.45 + 0.55 * chance(seed + 1, i)) * (0.6 + 0.4 * u));
        t += (0.05 - 0.028 * u) * (0.7 + 0.6 * chance(seed + 2, i));
        i += 1;
    }
    trimmed(x, 0.001, 0.02)
}

/// CLANG: the anchor. A ton of iron on a round head, and it rings on for `secs`.
pub(super) fn clang(secs: f64, seed: u64) -> Vec<f64> {
    let off = |i: u64| 1.0 + 0.012 * (chance(seed, i) - 0.5);
    let f = 312.0;
    let mut x = rings(
        &[
            (0.5 * f, 0.9, 0.22 * secs),
            (f * off(1), 1.0, 0.30 * secs),
            (1.71 * f * off(2), 0.9, 0.24 * secs),
            (2.83 * f * off(3), 0.8, 0.17 * secs),
            (4.36 * f * off(4), 0.5, 0.10 * secs),
            (6.9 * f * off(5), 0.3, 0.05 * secs),
        ],
        secs,
    );
    add(&mut x, &tick(seed + 7, 700.0, 6000.0, 0.007), 0.0, 1.3);
    add(&mut x, &synth::thud(0.5, 140.0, 38.0, seed + 8), 0.0, 1.0);
    trimmed(x, 0.0005, 0.3 * secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_noise_is_whole_and_has_something_for_a_small_speaker() {
        let all: Vec<(&str, Vec<f64>)> = vec![
            ("flap", flap(1)),
            ("putt", putt(0.0, 1)),
            ("putt under load", putt(1.0, 1)),
            ("choke", choke(0.7, 1)),
            ("bomp", bomp(1)),
            ("twang", twang(0.7, 1.0, 1)),
            ("whip", whip(0.2, 1)),
            ("creak", creak(0.4, 20.0, 40.0, 1)),
            ("bell", bell(76.0, 0.8)),
            ("far", far(&bell(76.0, 0.8), 2000.0)),
            ("armed", armed(1)),
            ("click", click(1.0, 1)),
            ("tonk", tonk(1)),
            ("ting", ting(84.0)),
            ("boom", boom(1)),
            ("water", water(1.0, 1)),
            ("groan", groan(0.8, 1)),
            ("slap", slap(1.0, 1)),
            ("squeeze", squeeze(0.5)),
            ("ping", ping(69.0)),
            ("horn", horn(33.0, 0.8, 0.3, 1)),
            ("hull", hull(1.7, 1)),
            ("tink", tink()),
            ("boop", boop()),
            ("chain", chain(0.3, 1)),
            ("clang", clang(1.4, 1)),
        ];
        for (name, x) in all {
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            assert!((peak - TOP).abs() < 1e-9, "{name}: {peak}");
            assert!(
                x[0].abs() < 0.01 && x[x.len() - 1].abs() < 0.01,
                "{name} starts or ends with a click"
            );
            let power = |x: &[f64]| x.iter().map(|v| v * v).sum::<f64>();
            let phone = power(&synth::bp(&x, 200.0, 4000.0, 2)) / power(&x);
            assert!(phone > 0.12, "{name}: {phone} of it is where a telephone plays");
        }
    }
}

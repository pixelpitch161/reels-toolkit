//! What a plumber makes besides notes: steel on steel, pipes knocked from outside, threads that creak, corks, jets, drops,
//! chains, porcelain, glass and one rubber duck.
//!
//! Nothing here is a recording. A drop that falls into water is a bubble ringing under it, a creak is a nut that sticks and
//! slips a few dozen times a second, a duck is a reed in a very small mouth.
//!
//! Every function gives mono samples at [`SRF`] that start and end in silence and peak at [`TOP`]; the same call gives the
//! same samples.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

/// What every sound here peaks at.
const TOP: f64 = 0.9;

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

/// `x` played `cents(seconds)` higher (lower: under 0), as long as it lasts.
pub(super) fn glide(x: &[f64], cents: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut at = 0.0;
    let mut out = Vec::with_capacity(x.len());
    while (at as usize) + 2 < x.len() && out.len() < 2 * x.len() {
        let j = at as usize;
        let u = at - j as f64;
        let s = |k: usize| x.get(k).copied().unwrap_or(0.0);
        let (a, b, c, d) = (if j > 0 { s(j - 1) } else { 0.0 }, s(j), s(j + 1), s(j + 2));
        // (a cubic through the four samples round the place)
        out.push(b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a))));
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

/// The jaws closing on something, or the wrench dropped: a big steel tool, `f` Hz (900 is the wrench), `secs` long.
pub(super) fn clang(f: f64, secs: f64, seed: u64) -> Vec<f64> {
    let off = |i: u64| 1.0 + 0.012 * (chance(seed, i) - 0.5);
    let mut x = rings(
        &[
            (f * off(1), 1.0, 0.30 * secs),
            (1.644 * f * off(2), 0.85, 0.22 * secs),
            (2.61 * f * off(3), 0.6, 0.16 * secs),
            (4.19 * f * off(4), 0.35, 0.09 * secs),
            (5.93 * f * off(5), 0.2, 0.06 * secs),
            (0.31 * f, 0.5, 0.05),
        ],
        secs,
    );
    add(&mut x, &tick(seed + 7, 1500.0, 7000.0, 0.004), 0.0, 0.8);
    trimmed(x, 0.0004, 0.2 * secs)
}

/// A knock on a fat pipe from outside, on the note `midi`: the pipe's wall, and the long air in it.
pub(super) fn knock(midi: f64, secs: f64, seed: u64) -> Vec<f64> {
    let f = synth::mtof(midi);
    let mut x = rings(
        &[
            (f, 1.0, 0.36 * secs),
            (2.0 * f, 0.45, 0.24 * secs),
            (3.01 * f, 0.3, 0.17 * secs),
            (5.6 * f, 0.32, 0.12 * secs),
            (8.9 * f, 0.26, 0.08 * secs),
            (13.3 * f, 0.14, 0.05 * secs),
        ],
        secs,
    );
    add(&mut x, &tick(seed, 500.0, 3200.0, 0.006), 0.0, 0.7);
    trimmed(x, 0.0004, 0.25 * secs)
}

/// A rusty thread that turns: it sticks and slips, `from` times a second at first and `to` in the end, and every slip rings
/// the steel round it. `up`: it goes the other way, and its voice up.
pub(super) fn creak(secs: f64, from: f64, to: f64, up: bool, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut push = vec![0.0; n];
    let (mut t, mut i) = (0.004, 0u64);
    while t < secs - 0.02 {
        let u = t / secs;
        let loud = 0.55 + 0.45 * chance(seed, i);
        let at = (t * SRF) as usize;
        for (j, v) in push.iter_mut().skip(at).take(26).enumerate() {
            *v += loud * dmath::sin(TAU * j as f64 / 26.0);
        }
        let rate = (from + (to - from) * u) * (0.86 + 0.28 * chance(seed + 1, i));
        t += 1.0 / rate;
        i += 1;
    }
    // the steel: three rings that bend with the strain
    let mut y = vec![0.0; n];
    for (f, g, q) in [(560.0, 1.0, 11.0), (1240.0, 0.8, 14.0), (2580.0, 0.5, 12.0)] {
        let (mut low, mut band) = (0.0, 0.0);
        for (i, v) in y.iter_mut().enumerate() {
            let u = i as f64 / n as f64;
            let bend = if up { 0.86 + 0.34 * u } else { 1.14 - 0.3 * u };
            let a = dmath::tan(std::f64::consts::PI * (f * bend) / SRF);
            let d = 1.0 / (1.0 + a * (a + 1.0 / q));
            let high = d * (push[i] - (a + 1.0 / q) * band - low);
            let b = a * high + band;
            let l = a * b + low;
            band = a * high + b;
            low = a * b + l;
            *v += g * b;
        }
    }
    trimmed(y, 0.004, 0.03)
}

/// A cork out of a bottle, a very big one: `f` Hz down to a quarter of that.
pub(super) fn cork(f: f64, seed: u64) -> Vec<f64> {
    let mut ph = 0.0;
    let mut x: Vec<f64> = (0..len(0.16))
        .map(|i| {
            let t = i as f64 / SRF;
            ph += TAU * f * (0.22 + 0.78 * dmath::exp(-t / 0.022)) / SRF;
            dmath::sin(ph) * dmath::exp(-t / 0.045)
        })
        .collect();
    add(&mut x, &tick(seed, 700.0, 4200.0, 0.007), 0.0, 0.45);
    trimmed(x, 0.0006, 0.05)
}

/// Water under pressure for `secs`: it is there at once, and thins out to `left` of itself; `hz` where most of it is.
pub(super) fn jet(secs: f64, hz: f64, left: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let raw = synth::noise(seed, n);
    let body = synth::bp(&raw, 0.3 * hz, 1.1 * hz, 2);
    let spray = synth::bp(&raw, 1.2 * hz, 3.6 * hz, 2);
    let mut wob = 0.0;
    let x = body
        .iter()
        .zip(&spray)
        .enumerate()
        .map(|(i, (b, s))| {
            let u = i as f64 / n as f64;
            // (it sputters a little)
            wob += TAU * (17.0 + 6.0 * dmath::sin(9.0 * u)) / SRF;
            (b + 0.6 * s) * (1.0 - (1.0 - left) * u) * (1.0 - u * u * u) * (0.86 + 0.14 * dmath::sin(wob))
        })
        .collect();
    trimmed(x, 0.006, 0.25 * secs)
}

/// Water that hits something flat.
pub(super) fn splash(secs: f64, seed: u64) -> Vec<f64> {
    let mut x: Vec<f64> = jet(secs, 1500.0, 0.05, seed)
        .iter()
        .enumerate()
        .map(|(i, v)| v * dmath::exp(-(i as f64) / SRF / (0.3 * secs)))
        .collect();
    add(&mut x, &synth::thud(0.12, 150.0, 60.0, seed + 1), 0.0, 0.5);
    for i in 0..(9.0 * secs) as u64 {
        let at = secs * (0.25 + 0.6 * chance(seed, i));
        add(
            &mut x,
            &plink(62.0 + 26.0 * chance(seed + 2, i), 0.7),
            at,
            0.16 * (1.0 - at / secs),
        );
    }
    trimmed(x, 0.001, 0.2 * secs)
}

/// A drop into water, on the note `midi`: the bubble it leaves rings, a semitone higher as it rises. `k` how long.
pub(super) fn plink(midi: f64, k: f64) -> Vec<f64> {
    let f = synth::mtof(midi);
    let mut ph = 0.0;
    let x = (0..len(0.3 * k))
        .map(|i| {
            let t = i as f64 / SRF;
            let up = two_to((1.5 * ease(t / 0.05) - 0.5) / 12.0);
            ph += TAU * f * up / SRF;
            (dmath::sin(ph) + 0.12 * dmath::sin(2.0 * ph)) * dmath::exp(-t / (0.055 * k))
        })
        .collect();
    trimmed(x, 0.0015, 0.05 * k)
}

/// Bubbles for `secs`, one after the other from the note `from` to the note `to`, `rate` a second.
pub(super) fn gurgle(from: f64, to: f64, secs: f64, rate: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs)];
    let (mut t, mut i) = (0.0, 0u64);
    while t < secs - 0.05 {
        let u = t / secs;
        let m = from + (to - from) * u + 5.0 * (chance(seed, i) - 0.5);
        let k = 0.7 + 0.7 * chance(seed + 3, i);
        add(&mut x, &plink(m, k), t, 0.5 + 0.5 * chance(seed + 1, i));
        t += (0.65 + 0.7 * chance(seed + 2, i)) / rate;
        i += 1;
    }
    trimmed(synth::lp(&x, 2200.0, 2), 0.002, 0.06)
}

/// The last of the water going down a hole: three big bubbles, each lower, and the air sucked in after them.
pub(super) fn glug(seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    for (at, m, g) in [(0.0, 47.0, 1.0), (0.13, 43.0, 0.95), (0.29, 38.0, 1.0)] {
        let f = synth::mtof(m);
        let mut ph = 0.0;
        let b: Vec<f64> = (0..len(0.26))
            .map(|i| {
                let t = i as f64 / SRF;
                ph += TAU * f * two_to((9.0 * ease(t / 0.12)) / 12.0) / SRF;
                let y = dmath::sin(ph) + 0.4 * dmath::sin(2.0 * ph) + 0.2 * dmath::sin(3.0 * ph);
                y * ease(t / 0.02) * dmath::exp(-t / 0.075)
            })
            .collect();
        add(&mut x, &b, at, g);
    }
    let n = len(0.42);
    let suck = synth::bp(&synth::noise(seed, n), 500.0, 2400.0, 2);
    let suck: Vec<f64> = suck
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let u = i as f64 / n as f64;
            let flap = 0.5 + 0.5 * dmath::sin(TAU * (26.0 - 13.0 * u) * i as f64 / SRF);
            v * ease(u / 0.5) * ease((1.0 - u) / 0.12) * flap
        })
        .collect();
    add(&mut x, &trimmed(suck, 0.01, 0.02), 0.4, 0.34);
    trimmed(x, 0.004, 0.02)
}

/// Water that goes round and round in a bowl for `secs`, `laps` times, faster and deeper.
pub(super) fn whirl(secs: f64, laps: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let raw = synth::noise(seed, n);
    let (low, high) = (synth::bp(&raw, 180.0, 900.0, 2), synth::bp(&raw, 1100.0, 3400.0, 2));
    let x = low
        .iter()
        .zip(&high)
        .enumerate()
        .map(|(i, (l, h))| {
            let u = i as f64 / n as f64;
            let a = 0.5 + 0.5 * dmath::sin(TAU * laps * u * (0.75 + 0.25 * u));
            l * (0.55 + 0.45 * a) + 0.5 * h * a * (1.0 - 0.5 * u)
        })
        .collect();
    trimmed(x, 0.12, 0.12)
}

/// A wine glass, or a glass ball, tapped on the note `midi`; `fuller` (0 to 1) the shorter.
pub(super) fn ting(midi: f64, fuller: f64) -> Vec<f64> {
    let f = synth::mtof(midi);
    let d = 0.5 - 0.3 * fuller;
    let mut x = rings(
        &[
            (f, 1.0, d),
            (2.32 * f, 0.5, 0.6 * d),
            (4.25 * f, 0.3, 0.3 * d),
            (6.63 * f, 0.14, 0.16 * d),
        ],
        2.6 * d,
    );
    add(&mut x, &tick(41, 3000.0, 9000.0, 0.002), 0.0, 0.3);
    trimmed(x, 0.0006, 0.3 * d)
}

/// Something heavy of porcelain or wood that shuts.
pub(super) fn clap(seed: u64) -> Vec<f64> {
    let mut x = rings(
        &[
            (196.0, 1.0, 0.05),
            (431.0, 0.7, 0.035),
            (912.0, 0.4, 0.02),
            (1730.0, 0.22, 0.012),
        ],
        0.24,
    );
    add(&mut x, &tick(seed, 300.0, 2600.0, 0.008), 0.0, 0.9);
    // (it bounces once)
    let y = x.clone();
    add(&mut x, &y, 0.075, 0.28);
    trimmed(x, 0.0005, 0.08)
}

/// A chain for `secs`: link on link, thicker towards the end if it is about to be pulled.
pub(super) fn chain(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs)];
    let (mut t, mut i) = (0.0, 0u64);
    while t < secs - 0.04 {
        let f = 2100.0 + 1700.0 * chance(seed, i);
        let link = rings(&[(f, 1.0, 0.012), (1.57 * f, 0.6, 0.008), (0.52 * f, 0.4, 0.01)], 0.07);
        add(&mut x, &link, t, 0.35 + 0.65 * chance(seed + 1, i));
        t += 0.012 + 0.05 * chance(seed + 2, i);
        i += 1;
    }
    trimmed(x, 0.001, 0.04)
}

/// One quack: a small reed in a small mouth that opens and shuts, a little lower at the end.
pub(super) fn quack(secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += (268.0 - 74.0 * u + 26.0 * ease(1.0 - 9.0 * u)) / SRF;
            // (its reed shuts hard and stays shut for a moment)
            let p = ph - ph.floor();
            let open = if p < 0.38 {
                dmath::sin(std::f64::consts::PI * p / 0.38)
            } else {
                0.0
            };
            (open - 0.24) * (0.82 + 0.18 * dmath::sin(TAU * 38.0 * i as f64 / SRF))
        })
        .collect();
    let mut y = vec![0.0; n];
    for (from, top, to, q, g) in [
        (720.0, 1180.0, 820.0, 6.0, 1.0),
        (1700.0, 2250.0, 1900.0, 8.0, 0.8),
        (3100.0, 3300.0, 3000.0, 8.0, 0.35),
    ] {
        let (mut low, mut band) = (0.0, 0.0);
        for (i, v) in y.iter_mut().enumerate() {
            let u = i as f64 / n as f64;
            let f = if u < 0.3 {
                from + (top - from) * ease(u / 0.3)
            } else {
                top + (to - top) * ease((u - 0.3) / 0.7)
            };
            let a = dmath::tan(std::f64::consts::PI * f / SRF);
            let d = 1.0 / (1.0 + a * (a + 1.0 / q));
            let high = d * (raw[i] - (a + 1.0 / q) * band - low);
            let b = a * high + band;
            let l = a * b + low;
            band = a * high + b;
            low = a * b + l;
            *v += g * b;
        }
    }
    for (i, v) in y.iter_mut().enumerate() {
        let u = i as f64 / n as f64;
        *v *= ease(u / 0.08) * ease((1.0 - u) / 0.35);
    }
    trimmed(y, 0.003, 0.02)
}

/// The rubber duck, squeezed: up, and down again.
pub(super) fn squeak(seed: u64) -> Vec<f64> {
    let n = len(0.19);
    let hiss = synth::bp(&synth::noise(seed, n), 2200.0, 6000.0, 2);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let f = 1250.0 + 900.0 * dmath::sin(dmath::PI * dmath::pow(u, 0.8));
            ph += TAU * f / SRF;
            (dmath::sin(ph) + 0.35 * dmath::sin(2.0 * ph) + 0.2 * hiss[i]) * ease(u / 0.12) * ease((1.0 - u) / 0.3)
        })
        .collect();
    trimmed(x, 0.002, 0.02)
}

/// The rattle of a reed that is far too low for its own good: `rate` slaps a second for `secs`.
pub(super) fn rattle(rate: f64, secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let raw = synth::noise(seed, n);
    let (low, high) = (synth::bp(&raw, 380.0, 1250.0, 2), synth::bp(&raw, 180.0, 460.0, 2));
    let mut ph = 0.0;
    let x = low
        .iter()
        .zip(&high)
        .enumerate()
        .map(|(i, (a, b))| {
            let u = i as f64 / n as f64;
            ph += rate * (1.0 - 0.16 * u) * (0.94 + 0.12 * chance(seed, f64::floor(ph) as u64)) / SRF;
            let p = ph - ph.floor();
            (a + 0.7 * b) * dmath::exp(-p / 0.16) * ease(p / 0.04) * dmath::pow(1.0 - u, 0.7)
        })
        .collect();
    trimmed(x, 0.004, 0.08)
}

/// Something that falls past: a whistle that comes down.
pub(super) fn falls(secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += TAU * (1900.0 - 1250.0 * u) / SRF;
            (dmath::sin(ph) + 0.15 * dmath::sin(2.0 * ph)) * (0.25 + 0.75 * u) * (1.0 + 0.2 * dmath::sin(TAU * 7.0 * u))
        })
        .collect();
    trimmed(x, 0.02, 0.01)
}

/// Paper off a roll, for `secs`.
pub(super) fn paper(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let raw = synth::bp(&synth::noise(seed, n), 1500.0, 7000.0, 2);
    let x = raw
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let u = i as f64 / n as f64;
            let flap = dmath::sin(TAU * 34.0 * i as f64 / SRF);
            v * (0.6 + 0.4 * flap) * ease(u / 0.1)
        })
        .collect();
    trimmed(x, 0.004, 0.01)
}

/// `x` as if heard from under water, where it is `wet` (0 to 1, by its seconds): dull, wobbling, and nearly as loud as it was
/// (a bright part has little left down there).
pub(super) fn drown(x: &mut [[f64; 2]], wet: impl Fn(f64) -> f64) {
    let follow = 1.0 - dmath::exp(-1.0 / (0.05 * SRF));
    for c in 0..2 {
        let mut s = [0.0; 4];
        let (mut dry, mut low) = (0.0, 0.0);
        for (i, v) in x.iter_mut().enumerate() {
            let t = i as f64 / SRF;
            let w = wet(t).clamp(0.0, 1.0);
            let cut = 620.0 + 260.0 * dmath::sin(TAU * 2.3 * t);
            let a = 1.0 - dmath::exp(-TAU * cut / SRF);
            let mut y = v[c];
            for q in &mut s {
                *q += a * (y - *q);
                y = *q;
            }
            dry += follow * (v[c] * v[c] - dry);
            low += follow * (y * y - low);
            let up = (dry / (low + 1e-9)).sqrt().min(9.0);
            let wob = 0.72 + 0.28 * dmath::sin(TAU * 5.0 * t);
            v[c] += w * (0.85 * up * wob * y - v[c]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each starts and ends in silence, peaks where it should and is what it was the last time.
    #[test]
    fn they_start_and_end_in_silence() {
        type Make = fn() -> Vec<f64>;
        let all: [(&str, Make); 20] = [
            ("clang", || clang(900.0, 0.5, 3)),
            ("knock", || knock(53.0, 0.5, 3)),
            ("creak", || creak(0.4, 40.0, 25.0, false, 3)),
            ("cork", || cork(400.0, 3)),
            ("jet", || jet(0.3, 2200.0, 0.2, 3)),
            ("splash", || splash(0.6, 3)),
            ("plink", || plink(74.0, 1.0)),
            ("gurgle", || gurgle(53.0, 41.0, 0.8, 14.0, 3)),
            ("glug", || glug(3)),
            ("whirl", || whirl(1.6, 3.0, 3)),
            ("ting", || ting(74.0, 0.3)),
            ("clap", || clap(3)),
            ("chain", || chain(0.5, 3)),
            ("quack", || quack(0.2)),
            ("squeak", || squeak(3)),
            ("rattle", || rattle(29.0, 0.8, 3)),
            ("falls", || falls(0.4)),
            ("paper", || paper(0.2, 3)),
            ("glide", || {
                trimmed(glide(&ting(74.0, 0.0), |t| -300.0 * t), 0.001, 0.05)
            }),
            ("upto", || trimmed(upto(ting(74.0, 0.0), 0.2, 0.03), 0.001, 0.001)),
        ];
        for (name, make) in all {
            let x = make();
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((peak - TOP).abs() < 0.02, "{name} peaks at {peak}");
            assert!(x[0].abs() < 0.01 && x[x.len() - 1].abs() < 0.01, "{name}");
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            assert_eq!(x, make(), "{name}");
        }
    }

    /// Under water the low part of a sound stays and the high part is nearly gone; what is dry stays as it was.
    #[test]
    fn under_water_it_is_dull() {
        let wave = |f: f64, i: usize| dmath::sin(TAU * f * i as f64 / SRF);
        let both: Vec<[f64; 2]> = (0..len(0.4))
            .map(|i| [0.5 * (wave(150.0, i) + wave(4000.0, i)); 2])
            .collect();
        // how much of `x` is the tone `f`, whatever its phase
        let part = |x: &[[f64; 2]], f: f64| {
            let (mut c, mut s) = (0.0, 0.0);
            for (i, v) in x.iter().enumerate() {
                s += v[0] * wave(f, i);
                c += v[0] * dmath::cos(TAU * f * i as f64 / SRF);
            }
            2.0 * (c * c + s * s).sqrt() / x.len() as f64
        };
        let (mut wet, mut dry) = (both.clone(), both.clone());
        drown(&mut wet, |_| 1.0);
        drown(&mut dry, |_| 0.0);
        let (low, high) = (part(&wet, 150.0), part(&wet, 4000.0));
        assert!(low > 0.4 && high < 0.02, "{low} {high}");
        assert_eq!(dry, both);
    }
}

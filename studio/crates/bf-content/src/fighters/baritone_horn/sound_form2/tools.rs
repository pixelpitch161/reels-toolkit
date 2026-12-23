//! What the noises of this part are put together from: something struck, a click, a boom, moving air, a tube that hums, a throat.
//! Every function gives mono samples at [`SRF`]; the same call gives the same samples.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;
use bf_sound::synth;

/// Samples in `secs` (at least the few a filter wants).
pub(super) fn len(secs: f64) -> usize {
    ((secs.clamp(0.0, 12.0) * SRF) as usize).max(64)
}

/// Smoothly from 0 to 1 as `u` goes from 0 to 1.
pub(super) fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `x` brought to a peak of 1.
pub(super) fn full(mut x: Vec<f64>) -> Vec<f64> {
    let top = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= top);
    x
}

/// `x` eased in over `a` seconds and out over its last `z`.
pub(super) fn edges(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let n = x.len();
    for (j, v) in x.iter_mut().enumerate() {
        let (from, left) = (j as f64 / SRF, (n - 1 - j) as f64 / SRF);
        *v *= ease(from / a.max(1e-5)) * ease(left / z.max(1e-5));
    }
    x
}

/// `x` up to `secs`, its last `fade` seconds of that going out: a sound somebody puts a hand on.
pub(super) fn upto(mut x: Vec<f64>, secs: f64, fade: f64) -> Vec<f64> {
    let n = (secs.clamp(0.0, 60.0) * SRF) as usize;
    if n < x.len() {
        x.truncate(n);
        for (j, v) in x.iter_mut().enumerate() {
            *v *= ease((n - 1 - j) as f64 / SRF / fade.max(1e-4));
        }
    }
    x
}

/// Adds `y` onto `x` from `at` seconds in, times `g`, making room for it.
pub(super) fn lay(x: &mut Vec<f64>, y: &[f64], at: f64, g: f64) {
    let from = (at.clamp(0.0, 12.0) * SRF) as usize;
    if x.len() < from + y.len() {
        x.resize(from + y.len(), 0.0);
    }
    for (o, v) in x[from..].iter_mut().zip(y) {
        *o += g * v;
    }
}

/// `n` numbers from 0 to 1.
pub(super) fn dice(seed: u64, n: usize) -> Vec<f64> {
    synth::noise(seed, n)
        .iter()
        .map(|v| {
            let u = v * 7.31;
            u - u.floor()
        })
        .collect()
}

/// A line through `points` (a place 0 to 1 and a value), level before the first and after the last.
pub(super) fn line(points: &[(f64, f64)], u: f64) -> f64 {
    let Some(first) = points.first() else {
        return 0.0;
    };
    let mut was = *first;
    for p in points {
        if u < p.0 {
            return was.1 + (p.1 - was.1) * ease((u - was.0) / (p.0 - was.0).max(1e-9));
        }
        was = *p;
    }
    was.1
}

/// Something struck at `f` Hz: its partials (ratio, seconds to fall to a third, weight) under a touch of 0.4 ms.
pub(super) fn struck(f: f64, secs: f64, partials: &[(f64, f64, f64)]) -> Vec<f64> {
    let n = len(secs);
    let mut x = vec![0.0; n];
    for &(ratio, fall, weight) in partials.iter().filter(|p| f * p.0 < 0.45 * SRF) {
        let w = TAU * f * ratio / SRF;
        for (j, v) in x.iter_mut().enumerate() {
            *v += weight * dmath::sin(w * j as f64) * dmath::exp(-(j as f64) / (fall * SRF));
        }
    }
    full(edges(x, 0.0004, 0.2 * secs))
}

/// A click of something hard: noise between `lo` and `hi` Hz, gone in a few times `fall` seconds.
pub(super) fn click(lo: f64, hi: f64, fall: f64, seed: u64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, len(8.0 * fall)), lo, hi, 2);
    let one = |(j, v): (usize, &f64)| v * dmath::exp(-(j as f64) / (fall * SRF)) * (j as f64 / 12.0).min(1.0);
    full(x.iter().enumerate().map(one).collect())
}

/// `x` pushed `k` times over a soft limit: the blow in it stays, all that is under it comes up.
pub(super) fn driven(x: Vec<f64>, k: f64) -> Vec<f64> {
    let n = x.len() as f64;
    let out = |j: usize| (3.0 * (1.0 - j as f64 / n)).min(1.0);
    let x = full(x);
    full(
        x.iter()
            .enumerate()
            .map(|(j, v)| out(j) * k * v / (1.0 + k * v.abs()))
            .collect(),
    )
}

/// A boom from `f0` down to `f1` Hz with its overtones brought up, so that a phone plays it too.
pub(super) fn boom(secs: f64, f0: f64, f1: f64, seed: u64) -> Vec<f64> {
    driven(synth::thud(secs, f0, f1, seed), 4.0)
}

/// Air between `lo` and `hi` Hz for `secs`, as loud as `loud` says (by the place in it, 0 to 1).
pub(super) fn air(secs: f64, lo: f64, hi: f64, seed: u64, loud: impl Fn(f64) -> f64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, len(secs)), lo, hi, 2);
    let n = x.len() as f64;
    let x = x.iter().enumerate().map(|(j, v)| v * loud(j as f64 / n)).collect();
    full(edges(x, 0.002, 0.004))
}

/// A tone that slides from `f0` to `f1` Hz within `secs` and is gone: a bubble, a pop.
pub(super) fn bubble(f0: f64, f1: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut turn = 0.0;
    let one = |j: usize| {
        let u = j as f64 / n as f64;
        turn += f0 * dmath::pow(f1 / f0, u) / SRF;
        dmath::sin(TAU * turn) * (u / 0.08).min(1.0) * (1.0 - u) * (1.0 - u)
    };
    full((0..n).map(one).collect())
}

/// A resonance whose pitch moves (a state-variable filter keeps still while it does): `x` through it, `hz` its pitch by the
/// time in seconds, `q` how sharp.
pub(super) fn sweep(x: &[f64], q: f64, hz: impl Fn(f64) -> f64) -> Vec<f64> {
    let (mut low, mut band, mut a) = (0.0, 0.0, 0.0);
    x.iter()
        .enumerate()
        .map(|(j, v)| {
            if j % 16 == 0 {
                a = dmath::tan(PI * hz(j as f64 / SRF).clamp(20.0, 0.4 * SRF) / SRF);
            }
            let high = (v - (a + 1.0 / q) * band - low) / (1.0 + a * (a + 1.0 / q));
            let b = a * high + band;
            let l = a * b + low;
            band = a * high + b;
            low = a * b + l;
            b / q
        })
        .collect()
}

/// A mouth: its three resonances, Hz.
pub(super) type Mouth = [f64; 3];

/// What a throat does in one word: its pitch, its mouth and its loudness, each by the place in the word (0 to 1).
pub(super) struct Word<'a> {
    pub(super) secs: f64,
    pub(super) hz: &'a [(f64, f64)],
    pub(super) mouth: &'a [(f64, Mouth)],
    pub(super) loud: &'a [(f64, f64)],
    /// How much breath is in it, 0 to 1, and how unsteady it is (a part of its pitch).
    pub(super) breath: f64,
    pub(super) rough: f64,
    /// How bright it can get, Hz.
    pub(super) top: f64,
}

/// `w` out of a throat: folds that open slowly and clap shut, breath, and a mouth of three resonances that move.
pub(super) fn throat(w: &Word, seed: u64) -> Vec<f64> {
    let n = len(w.secs);
    let place = |t: f64| t / w.secs.max(1e-6);
    // (breath, not a hiss)
    let wind = synth::lp(&synth::noise(seed, n), 2600.0, 2);
    // (unsteady ten to twenty times a second)
    let shake = synth::lp(&synth::noise(seed + 1, n), 14.0, 2);
    let most = shake.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let (mut turn, mut hz) = (0.0, 0.0);
    let folds: Vec<f64> = (0..n)
        .map(|j| {
            if j % 32 == 0 {
                hz = line(w.hz, place(j as f64 / SRF));
            }
            turn += hz * (1.0 + w.rough * shake[j] / most) / SRF;
            let u = turn - turn.floor();
            // the flow: open for 0.62 of the turn, shut fast
            let flow = if u < 0.5 {
                0.5 - 0.5 * dmath::cos(PI * u / 0.5)
            } else if u < 0.62 {
                dmath::cos(PI * (u - 0.5) / 0.24)
            } else {
                0.0
            };
            flow + w.breath * 0.25 * wind[j] * (0.3 + flow)
        })
        .collect();
    // what leaves the lips is how the flow changes
    let mut was = 0.0;
    let out: Vec<f64> = folds
        .iter()
        .map(|v| {
            let d = v - was;
            was = *v;
            d * 12.0
        })
        .collect();
    let mut y = vec![0.0; n];
    for (k, (q, g)) in [(5.5, 1.0), (8.0, 0.7), (9.0, 0.35)].into_iter().enumerate() {
        let points: Vec<(f64, f64)> = w.mouth.iter().map(|m| (m.0, m.1[k])).collect();
        for (o, v) in y.iter_mut().zip(sweep(&out, q, |t| line(&points, place(t)))) {
            *o += g * v;
        }
    }
    for (j, v) in y.iter_mut().enumerate() {
        *v *= line(w.loud, j as f64 / n as f64);
    }
    full(edges(synth::lp(&y, w.top, 2), 0.004, 0.01))
}

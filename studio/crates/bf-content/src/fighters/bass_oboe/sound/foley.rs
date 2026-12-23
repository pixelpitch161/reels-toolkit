//! What BASS OBOE's clock is made of: African blackwood (the long body), silver keywork (the crook), brass wheels, a
//! church bell, glass, sand, canvas and fire. The reed is loudest from 150 to 1,200 Hz, so weight lands under it, wood
//! and metal ring just over it, and nothing here is a bare hiss: every noise stops near 5 kHz. Each sound peaks at 1.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

/// Samples in `secs` (at least the few a filter wants).
fn len(secs: f64) -> usize {
    ((secs * SRF) as usize).max(64)
}

/// `x` brought to a peak of 1.
fn full(mut x: Vec<f64>) -> Vec<f64> {
    let top = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= top);
    x
}

/// Adds `x` into `out` from `at` seconds on, times `g`.
fn lay(out: &mut [f64], x: &[f64], at: f64, g: f64) {
    for (o, v) in out.iter_mut().skip((at.max(0.0) * SRF) as usize).zip(x) {
        *o += v * g;
    }
}

/// `n` numbers from 0 to 1.
fn dice(seed: u64, n: usize) -> Vec<f64> {
    synth::noise(seed, n)
        .iter()
        .map(|v| {
            let u = v * 7.31;
            u - u.floor()
        })
        .collect()
}

/// Something struck at `f` Hz: its partials (ratio, seconds to fall to a third, weight) under a 0.4 ms touch.
fn struck(f: f64, secs: f64, partials: &[(f64, f64, f64)]) -> Vec<f64> {
    let n = len(secs);
    let mut x = vec![0.0; n];
    for &(ratio, fall, weight) in partials {
        let w = TAU * f * ratio / SRF;
        for (j, v) in x.iter_mut().enumerate() {
            *v += weight * dmath::sin(w * j as f64) * dmath::exp(-(j as f64) / (fall * SRF));
        }
    }
    let (rise, tail) = (0.0004 * SRF, (0.2 * n as f64).max(1.0));
    for (j, v) in x.iter_mut().enumerate() {
        *v *= (j as f64 / rise).min(1.0) * ((n - j) as f64 / tail).min(1.0);
    }
    full(x)
}

/// The TICK: a short knock on the wooden body, at MIDI note `m`.
pub fn wood(m: f64) -> Vec<f64> {
    struck(synth::mtof(m), 0.07, &[(1.0, 0.013, 1.0), (2.57, 0.007, 0.5)])
}

/// The TOCK: a silver key, at `m`.
pub fn silver(m: f64) -> Vec<f64> {
    struck(
        synth::mtof(m),
        0.2,
        &[(1.0, 0.04, 1.0), (2.76, 0.02, 0.4), (5.4, 0.008, 0.12)],
    )
}

/// The rim of a glass touched, at `m`, ringing `secs`.
pub fn glass(m: f64, secs: f64) -> Vec<f64> {
    let d = secs / 5.0;
    struck(
        synth::mtof(m),
        secs,
        &[(1.0, d, 1.0), (1.003, d, 0.5), (2.32, 0.4 * d, 0.3)],
    )
}

/// A tooth of a brass wheel, at `m`, ringing `secs`.
pub fn brass(m: f64, secs: f64) -> Vec<f64> {
    struck(
        synth::mtof(m),
        secs,
        &[
            (1.0, 0.24 * secs, 1.0),
            (1.51, 0.17 * secs, 0.6),
            (2.9, 0.1 * secs, 0.35),
        ],
    )
}

/// A church bell struck at `m`. The third inside a bell is a minor one; `major` is the rarer bell cast with a major
/// third, for a major chord.
pub fn bell(m: f64, secs: f64, major: bool) -> Vec<f64> {
    let d = secs / 4.0;
    let tierce = if major { 1.26 } else { 1.19 };
    struck(
        synth::mtof(m),
        secs,
        &[
            (0.5, 1.3 * d, 0.4),
            (1.0, d, 0.8),
            (tierce, 0.8 * d, 0.5),
            (1.5, 0.5 * d, 0.25),
            (2.0, 0.6 * d, 0.9),
            (2.5, 0.35 * d, 0.2),
            (3.0, 0.3 * d, 0.3),
            (4.1, 0.15 * d, 0.16),
        ],
    )
}

/// A click of something hard: noise between `lo` and `hi` Hz, gone in a few ms.
fn click(lo: f64, hi: f64, fall: f64, seed: u64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, len(8.0 * fall)), lo, hi, 2);
    full(
        x.iter()
            .enumerate()
            .map(|(j, v)| v * dmath::exp(-(j as f64) / (fall * SRF)) * (j as f64 / 12.0).min(1.0))
            .collect(),
    )
}

/// `x` pushed `k` times over a soft limit: the blow in it stays, all that is under it comes up (and its end is faded out
/// over the last third).
fn driven(x: Vec<f64>, k: f64) -> Vec<f64> {
    let n = x.len() as f64;
    let out = |j: usize| (3.0 * (1.0 - j as f64 / n)).min(1.0);
    full(
        full(x)
            .iter()
            .enumerate()
            .map(|(j, v)| out(j) * k * v / (1.0 + k * v.abs()))
            .collect(),
    )
}

/// A boom from `f0` down to `f1` Hz with its overtones brought up, so a phone plays it too.
pub fn boom(secs: f64, f0: f64, f1: f64, seed: u64) -> Vec<f64> {
    driven(synth::thud(secs, f0, f1, seed), 5.0)
}

/// The wheels bite into something: a boom, the crack of it (all of the crunch that a phone plays), splinters over 90 ms
/// and a bent plate under them. `big` 1 is the first bite.
pub fn crunch(big: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(0.5 + 0.2 * big)];
    lay(&mut x, &boom(0.3 * big, 110.0, 38.0, seed), 0.0, 0.8);
    lay(&mut x, &boom(0.12, 300.0, 130.0, seed + 1), 0.0, 0.8);
    lay(&mut x, &click(280.0, 1900.0, 0.02 * big, seed + 9), 0.0, 1.1);
    let n = (14.0 * big) as usize;
    let (when, tone) = (dice(seed + 2, n), dice(seed + 3, n));
    for j in 0..n {
        let lo = 700.0 + 1400.0 * tone[j];
        let bit = click(lo, 2.2 * lo, 0.004, seed + 10 + j as u64);
        lay(&mut x, &bit, 0.09 * big * when[j], 0.75 - 0.4 * when[j]);
    }
    let plate = [(1.0, 0.13, 1.0), (1.34, 0.1, 0.75), (2.2, 0.06, 0.5), (3.1, 0.04, 0.25)];
    lay(&mut x, &struck(196.0 / big, 0.5, &plate), 0.004, 0.7);
    driven(x, 4.0)
}

/// Something under strain that slips and sticks, `from` to `to` times a second over `secs`; `f` is its lowest tone.
pub fn creak(secs: f64, from: f64, to: f64, f: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs + 0.05)];
    let size = dice(seed, (secs * from.max(to)) as usize + 8);
    let mut t = 0.0;
    for s in &size {
        if t >= secs {
            break;
        }
        let u = t / secs;
        let slip = struck(
            f * (1.0 + 0.3 * u + 0.05 * s),
            0.035,
            &[(1.0, 0.008, 1.0), (1.83, 0.006, 0.7), (3.05, 0.004, 0.35)],
        );
        lay(&mut x, &slip, t, (0.45 + 0.35 * s) * (0.5 + 0.5 * u));
        t += (0.85 + 0.3 * s) / (from + (to - from) * u);
    }
    full(x)
}

/// Clicks of a pawl over a ratchet: `n` of them over `secs`, closing up when `quick`, slowing down when not.
pub fn ratchet(secs: f64, n: usize, m: f64, quick: bool) -> Vec<f64> {
    let mut x = vec![0.0; len(secs + 0.08)];
    let one = brass(m, 0.06);
    for j in 0..n {
        let u = j as f64 / n.max(1) as f64;
        let at = if quick { dmath::pow(u, 0.6) } else { dmath::pow(u, 1.6) };
        lay(
            &mut x,
            &one,
            secs * at,
            if quick { 0.5 + 0.5 * u } else { 1.0 - 0.7 * u },
        );
    }
    full(x)
}

/// Air moving, `secs` of it between `lo` and `hi` Hz, rising or falling.
pub fn air(secs: f64, lo: f64, hi: f64, rise: bool, seed: u64) -> Vec<f64> {
    full(synth::lp(&synth::whoosh(secs, lo, hi, rise, seed), 1.6 * hi, 2))
}

/// A sheet of canvas torn open: air, and its threads going one after another, quicker and quicker.
pub fn rip(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs + 0.05)];
    lay(&mut x, &air(secs, 200.0, 1500.0, true, seed), 0.0, 0.8);
    let thread = click(500.0, 2200.0, 0.005, seed + 1);
    let n = (secs * 55.0) as usize;
    for (j, s) in dice(seed + 2, n).iter().enumerate() {
        let u = j as f64 / n as f64;
        lay(
            &mut x,
            &thread,
            secs * dmath::pow(u, 0.7),
            (0.2 + 0.3 * s) * (0.4 + 0.6 * u),
        );
    }
    full(x)
}

/// Sand running for `secs`: its grains, not a hiss, from `g0` to `g1` as loud.
pub fn sand(secs: f64, g0: f64, g1: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let fine = synth::bp(&synth::noise(seed, n), 1400.0, 4000.0, 4);
    // the grains come in little rushes: the noise's own size, slowed down to some 30 a second
    let rough: Vec<f64> = synth::noise(seed + 1, n).iter().map(|v| v.abs()).collect();
    let rush = full(synth::lp(&rough, 28.0, 2));
    let edge = (0.2 * secs).min(0.08) * SRF;
    full(
        (0..n)
            .map(|j| {
                let u = j as f64 / n as f64;
                let ends = (j as f64 / edge).min((n - j) as f64 / edge).min(1.0);
                fine[j] * rush[j] * rush[j] * (g0 + (g1 - g0) * u) * ends
            })
            .collect(),
    )
}

/// A fire of `secs`: it roars low and flutters, spits now and then, and dies over the last `dying` seconds.
pub fn fire(secs: f64, dying: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let roar = full(synth::bp(&synth::noise(seed, n), 90.0, 650.0, 2));
    let rough: Vec<f64> = synth::noise(seed + 1, n).iter().map(|v| v.abs()).collect();
    let flutter = full(synth::lp(&rough, 9.0, 2));
    let mut x: Vec<f64> = (0..n).map(|j| roar[j] * (0.35 + 0.65 * flutter[j])).collect();
    let spits = (secs * 9.0) as usize;
    let (when, loud) = (dice(seed + 2, spits), dice(seed + 3, spits));
    for j in 0..spits {
        let bit = click(900.0, 3000.0, 0.003, seed + 4 + j as u64);
        lay(&mut x, &bit, secs * when[j], 0.12 + 0.3 * loud[j] * loud[j]);
    }
    for (j, v) in x.iter_mut().enumerate() {
        let left = ((n - j) as f64 / (dying.max(0.02) * SRF)).min(1.0);
        *v *= (j as f64 / (0.03 * SRF)).min(1.0) * left * left;
    }
    full(x)
}

/// It catches: the soft boom of a flame that takes all at once.
pub fn whoomp(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(0.6)];
    lay(&mut x, &boom(0.35, 120.0, 52.0, seed), 0.0, 1.0);
    lay(&mut x, &air(0.45, 160.0, 1100.0, false, seed + 1), 0.0, 0.6);
    driven(x, 2.0)
}

/// A match drawn over a box: a scrape that flares and is gone.
pub fn scratch(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let x = synth::bp(&synth::noise(seed, n), 1300.0, 3600.0, 4);
    let grit = dice(seed + 1, n / 96 + 1);
    full(
        x.iter()
            .enumerate()
            .map(|(j, v)| {
                let u = j as f64 / n as f64;
                v * (0.4 + 0.6 * grit[j / 96]) * (u / 0.15).min(1.0) * (1.0 - u) * (1.0 - u)
            })
            .collect(),
    )
}

/// A heavy thing into a soft wet one: a slap, a dull splash and three bubbles of cream.
pub fn splat(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(0.5)];
    lay(&mut x, &boom(0.22, 170.0, 60.0, seed), 0.0, 1.0);
    lay(&mut x, &click(250.0, 1500.0, 0.03, seed + 1), 0.0, 0.7);
    for (at, f, g) in [(0.07, 210.0, 0.4), (0.13, 290.0, 0.3), (0.21, 240.0, 0.22)] {
        lay(&mut x, &bubble(f, 1.9 * f, 0.05), at, g);
    }
    driven(x, 3.0)
}

/// A tone that slides from `f0` to `f1` Hz within `secs` and is gone.
fn bubble(f0: f64, f1: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut turn = 0.0;
    full(
        (0..n)
            .map(|j| {
                let u = j as f64 / n as f64;
                turn += f0 * dmath::pow(f1 / f0, u) / SRF;
                dmath::sin(TAU * turn) * (u / 0.08).min(1.0) * (1.0 - u) * (1.0 - u)
            })
            .collect(),
    )
}

/// A cork out of its hole.
pub fn cork(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(0.09)];
    lay(&mut x, &bubble(330.0, 760.0, 0.07), 0.0, 1.0);
    lay(&mut x, &click(600.0, 2400.0, 0.003, seed), 0.0, 0.35);
    full(x)
}

/// A string plucked at `m` and drawn up to `to` within 0.12 s: BOINK.
pub fn boink(m: f64, to: f64) -> Vec<f64> {
    let n = len(0.4);
    let (mut turn, f0, ratio) = (0.0, synth::mtof(m), dmath::pow(2.0, (to - m) / 12.0));
    full(
        (0..n)
            .map(|j| {
                let t = j as f64 / SRF;
                turn += f0 * dmath::pow(ratio, (t / 0.12).min(1.0)) / SRF;
                let tone = dmath::sin(TAU * turn) + 0.35 * dmath::sin(2.0 * TAU * turn) * dmath::exp(-t / 0.08);
                tone * (t / 0.002).min(1.0) * dmath::exp(-t / 0.1) * ((0.4 - t) / 0.05).min(1.0)
            })
            .collect(),
    )
}

/// Glass giving way: `n` cracks over `secs`, quicker and louder to the end.
pub fn cracks(secs: f64, n: usize, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs + 0.12)];
    for (j, s) in dice(seed, n).iter().enumerate() {
        let u = j as f64 / n.max(1) as f64;
        let one = struck(
            1250.0 + 1100.0 * s,
            0.09,
            &[(1.0, 0.012, 1.0), (1.62, 0.02, 0.5), (2.41, 0.008, 0.3)],
        );
        lay(
            &mut x,
            &one,
            secs * dmath::pow(u, 0.55),
            0.25 + 0.75 * u * (0.5 + 0.5 * s),
        );
    }
    full(x)
}

/// The glass bursts: a boom, forty shards that ring as they fall, and the sand pouring out.
pub fn shatter(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(1.3)];
    lay(&mut x, &boom(0.4, 130.0, 45.0, seed), 0.0, 1.0);
    lay(&mut x, &click(500.0, 3200.0, 0.022, seed + 1), 0.0, 1.0);
    let n = 40;
    let (when, tone, ring) = (dice(seed + 2, n), dice(seed + 3, n), dice(seed + 4, n));
    for j in 0..n {
        let shard = struck(
            1300.0 + 2300.0 * tone[j],
            0.25,
            &[(1.0, 0.015 + 0.045 * ring[j], 1.0), (1.47, 0.012, 0.4)],
        );
        let at = 0.7 * when[j] * when[j];
        lay(&mut x, &shard, at, (0.16 + 0.24 * ring[j]) * (1.0 - at));
    }
    lay(&mut x, &sand(0.9, 1.0, 0.1, seed + 5), 0.05, 0.22);
    driven(x, 4.0)
}

/// `x` backwards.
pub fn reversed(mut x: Vec<f64>) -> Vec<f64> {
    x.reverse();
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much of the energy of `x` lies over `f` Hz.
    fn over(x: &[f64], f: f64) -> f64 {
        let e = |y: &[f64]| y.iter().map(|v| v * v).sum::<f64>();
        e(&synth::hp(x, f, 4)) / e(x)
    }

    #[test]
    fn every_sound_peaks_at_one_starts_and_ends_without_a_click_and_never_hisses() {
        let all = [
            ("wood", wood(83.0)),
            ("silver", silver(79.0)),
            ("glass", glass(91.0, 0.6)),
            ("brass", brass(67.0, 0.2)),
            ("bell", bell(55.0, 1.2, false)),
            ("boom", boom(0.5, 92.0, 38.0, 2)),
            ("crunch", crunch(1.4, 3)),
            ("creak", creak(0.5, 18.0, 60.0, 700.0, 4)),
            ("ratchet", ratchet(0.4, 7, 76.0, true)),
            ("air", air(0.4, 200.0, 1800.0, true, 5)),
            ("rip", rip(0.4, 6)),
            ("sand", sand(0.8, 0.3, 1.0, 7)),
            ("fire", fire(1.2, 0.4, 8)),
            ("whoomp", whoomp(9)),
            ("scratch", scratch(0.18, 10)),
            ("splat", splat(11)),
            ("cork", cork(12)),
            ("boink", boink(59.0, 66.0)),
            ("cracks", cracks(0.5, 14, 13)),
            ("shatter", shatter(14)),
        ];
        for (name, x) in all {
            let top = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!((top - 1.0).abs() < 1e-9, "{name}: {top}");
            assert!(x[0].abs() < 0.05, "{name} starts at {}", x[0]);
            let last = x[x.len() - 48..].iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(last < 0.05, "{name} ends at {last}");
            assert!(over(&x, 6000.0) < 0.02, "{name}: {}", over(&x, 6000.0));
        }
    }
}

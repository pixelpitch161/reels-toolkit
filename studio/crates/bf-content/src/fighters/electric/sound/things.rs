//! What the ELECTRIC's second form ([`super::form2`]) is heard with besides its strings: the switch, the box, the plank, the
//! fuse, the air of the thunder. Each is a sound at the engine's rate whose loudest sample is 1.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

/// `secs` in samples.
pub(super) fn samples(secs: f64) -> usize {
    (secs.clamp(0.0, 12.0) * SRF) as usize
}

/// `x` with its loudest sample at 1.
pub(super) fn full(mut x: Vec<f64>) -> Vec<f64> {
    let peak = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= peak);
    x
}

/// `secs` of a sound worked out from the time (s).
fn drawn(secs: f64, f: impl Fn(f64) -> f64) -> Vec<f64> {
    full((0..samples(secs)).map(|i| f(i as f64 / SRF)).collect())
}

/// Noise between `lo` and `hi` Hz under `env` (of the time, s).
fn hush(secs: f64, lo: f64, hi: f64, seed: u64, env: impl Fn(f64) -> f64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, samples(secs).max(64)), lo, hi, 2);
    full(x.iter().enumerate().map(|(i, v)| v * env(i as f64 / SRF)).collect())
}

/// Several things in one, each `(seconds in, how loud, what)`.
pub(super) fn together(parts: &[(f64, f64, Vec<f64>)]) -> Vec<f64> {
    let n = parts.iter().map(|(t, _, x)| samples(*t) + x.len()).max().unwrap_or(0);
    let mut out = vec![0.0; n];
    for (t, g, x) in parts {
        for (o, v) in out[samples(*t)..].iter_mut().zip(x) {
            *o += g * v;
        }
    }
    full(out)
}

/// `x` pressed together `by` so much: louder, and no higher.
fn dense(x: &[f64], by: f64) -> Vec<f64> {
    full(x.iter().map(|v| dmath::tanh(by * v)).collect())
}

/// A number between 0 and 1 out of a seed, the same every time.
fn chance(seed: u64) -> f64 {
    let x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5851_F42D_4C95_7F2D;
    let x = (x ^ (x >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (x >> 40) as f64 / (1u64 << 24) as f64
}

/// A small dry tick.
pub(super) fn tick(seed: u64) -> Vec<f64> {
    hush(0.02, 1800.0, 8000.0, seed, |t| dmath::exp(-t / 0.002))
}

/// CLICK: a foot switch, two ticks 12 ms apart, and its spring.
pub(super) fn click(seed: u64) -> Vec<f64> {
    let tin = drawn(0.05, |t| dmath::sin(TAU * 2350.0 * t) * dmath::exp(-t / 0.007));
    let x = together(&[
        (0.0, 1.0, tick(seed)),
        (0.0, 0.5, tin.clone()),
        (0.012, 0.8, tick(seed + 1)),
        (0.012, 0.3, tin),
        (0.012, 0.6, knock(210.0, 0.012, seed + 2)),
    ]);
    dense(&x, 1.8)
}

/// A dull knock at `f` Hz that is over in about four times `dies` seconds.
pub(super) fn knock(f: f64, dies: f64, seed: u64) -> Vec<f64> {
    together(&[
        (
            0.0,
            1.0,
            drawn(6.0 * dies, |t| {
                (dmath::sin(TAU * f * t) + 0.4 * dmath::sin(TAU * 2.7 * f * t)) * dmath::exp(-t / dies)
            }),
        ),
        (0.0, 0.35, hush(0.02, 600.0, 2600.0, seed, |t| dmath::exp(-t / 0.003))),
    ])
}

/// TOCK: a plank of maple goes into something and stays there.
pub(super) fn tock(seed: u64) -> Vec<f64> {
    let x = together(&[
        (
            0.0,
            1.0,
            drawn(0.16, |t| {
                let bar = |f: f64, d: f64| dmath::sin(TAU * f * t) * dmath::exp(-t / d);
                bar(330.0, 0.022) + 0.7 * bar(905.0, 0.012) + 0.35 * bar(1770.0, 0.006)
            }),
        ),
        (0.0, 0.6, hush(0.05, 250.0, 1500.0, seed, |t| dmath::exp(-t / 0.012))),
        (
            0.0,
            0.45,
            hush(0.012, 1500.0, 6000.0, seed + 1, |t| dmath::exp(-t / 0.002)),
        ),
        // (its loose tuners)
        (0.034, 0.12, tick(seed + 2)),
        (0.071, 0.08, tick(seed + 3)),
    ]);
    dense(&x, 2.6)
}

/// Ka-CHUNK: the big switch of the lights, in and home.
pub(super) fn relay(seed: u64) -> Vec<f64> {
    together(&[
        (0.0, 0.45, tick(seed)),
        (0.0, 0.4, knock(300.0, 0.012, seed + 1)),
        (0.085, 1.0, knock(105.0, 0.045, seed + 2)),
        (0.085, 0.5, knock(610.0, 0.015, seed + 3)),
        (
            0.085,
            0.4,
            hush(0.09, 900.0, 5200.0, seed + 4, |t| dmath::exp(-t / 0.014)),
        ),
    ])
}

/// CLANK: a steel box as big as the enemy, on the floor.
pub(super) fn clank(seed: u64) -> Vec<f64> {
    const PARTIALS: [(f64, f64, f64); 6] = [
        (180.0, 1.0, 0.13),
        (430.0, 0.8, 0.10),
        (790.0, 0.6, 0.075),
        (1210.0, 0.4, 0.05),
        (2030.0, 0.3, 0.035),
        (3170.0, 0.2, 0.02),
    ];
    let x = together(&[
        (
            0.0,
            1.0,
            drawn(0.6, |t| {
                PARTIALS
                    .iter()
                    .map(|&(f, g, d)| g * dmath::sin(TAU * f * t) * dmath::exp(-t / d))
                    .sum()
            }),
        ),
        (0.0, 0.8, hush(0.05, 700.0, 6000.0, seed, |t| dmath::exp(-t / 0.006))),
        (0.0, 0.8, full(synth::thud(0.35, 120.0, 45.0, seed + 1))),
        // (it settles)
        (0.11, 0.22, knock(430.0, 0.03, seed + 2)),
        (0.17, 0.12, knock(455.0, 0.02, seed + 3)),
    ]);
    // (pressed together: a box that size is loud, not sharp)
    dense(&x, 2.4)
}

/// Something heavy and square comes down on its next side; `big` 0 to 1.
pub(super) fn whump(big: f64, seed: u64) -> Vec<f64> {
    together(&[
        (
            0.0,
            1.0,
            full(synth::thud(0.22 + 0.2 * big, 150.0 - 30.0 * big, 48.0, seed)),
        ),
        (0.0, 0.5, knock(240.0 - 60.0 * big, 0.03, seed + 1)),
        (
            0.0,
            0.35,
            hush(0.06, 400.0, 2600.0, seed + 2, |t| dmath::exp(-t / 0.012)),
        ),
    ])
}

/// It is round again.
pub(super) fn pop(seed: u64) -> Vec<f64> {
    let cork = drawn(0.045, |t| {
        dmath::sin(TAU * (380.0 * t + 0.5 * 21_000.0 * t * t)) * dmath::exp(-t / 0.012) * (1.0 - t / 0.045)
    });
    together(&[(0.0, 1.0, cork), (0.0, 0.5, tick(seed))])
}

/// A thin thing through the air.
pub(super) fn fwip(secs: f64, seed: u64) -> Vec<f64> {
    full(synth::whoosh(secs, 700.0, 6500.0, synth::WHOOSH_RISE, seed))
}

/// The fuse of the bolt: a hiss that spits four times a beat and gets keener toward its end.
pub(super) fn fuse(secs: f64, beat: f64, seed: u64) -> Vec<f64> {
    let long = secs.max(0.05);
    hush(long, 2200.0, 5200.0, seed, |t| {
        let u = (t / long).min(1.0);
        let spit = dmath::exp(-bf_core::py::fmod_py(t, 0.25 * beat) / (0.09 * beat));
        (0.4 + 0.6 * spit) * (0.55 + 0.45 * u) * (t / 0.004).min(1.0) * ((long - t) / 0.004).clamp(0.0, 1.0)
    })
}

/// The hum of a plug that is touched: 60 Hz and what comes with it.
pub(super) fn hum(secs: f64) -> Vec<f64> {
    let long = secs.max(0.05);
    drawn(long, |t| {
        let x: f64 = [1.0, 2.0, 3.0, 4.0, 5.0, 7.0]
            .iter()
            .map(|&k| dmath::sin(TAU * 60.0 * k * t) / k)
            .sum();
        x * (t / 0.05).min(1.0) * ((long - t) / 0.02).clamp(0.0, 1.0)
    })
}

/// Wood that is about to give, stick and slip.
pub(super) fn creak(secs: f64, f: f64, seed: u64) -> Vec<f64> {
    let (mut ph, mut since, mut n, mut jerk) = (0.0, 0.0, seed, 1.0);
    let raw = (0..samples(secs))
        .map(|i| {
            let u = i as f64 / SRF / secs;
            ph += (16.0 + 34.0 * u) * (0.8 + 0.4 * chance(n)) / SRF;
            if ph >= 1.0 {
                ph -= 1.0;
                since = 0.0;
                n += 1;
                jerk = 0.6 + 0.4 * chance(n + 77);
            }
            since += 1.0 / SRF;
            let g = f * (1.0 + 0.3 * u);
            let ring = dmath::sin(TAU * g * since) + 0.6 * dmath::sin(TAU * 2.31 * g * since);
            ring * jerk * dmath::exp(-since / 0.008) * dmath::sin(dmath::PI * u.sqrt())
        })
        .collect();
    full(raw)
}

/// A plank breaks: a crack and its splinters.
pub(super) fn splinters(seed: u64) -> Vec<f64> {
    let mut parts = vec![
        (0.0, 1.0, hush(0.12, 150.0, 2500.0, seed, |t| dmath::exp(-t / 0.028))),
        (
            0.0,
            0.8,
            hush(0.03, 1500.0, 7500.0, seed + 1, |t| dmath::exp(-t / 0.004)),
        ),
        (0.0, 0.7, knock(140.0, 0.05, seed + 2)),
    ];
    for j in 0..12u64 {
        let u = chance(seed + 11 * j);
        parts.push((
            0.03 + 0.5 * u * u,
            0.3 * (1.0 - 0.75 * u),
            knock(700.0 + 1500.0 * chance(seed + 31 * j), 0.006, seed + 3 + j),
        ));
    }
    together(&parts)
}

/// The whole arena puts its foot down.
pub(super) fn stamp(seed: u64) -> Vec<f64> {
    let parts: Vec<_> = (0..14u64)
        .map(|j| {
            (
                0.05 * chance(seed + j) * chance(seed + 40 + j),
                0.4 + 0.6 * chance(seed + 80 + j),
                knock(62.0 + 60.0 * chance(seed + 120 + j), 0.035, seed + j),
            )
        })
        .collect();
    let air = hush(0.35, 120.0, 900.0, seed + 200, |t| {
        (t / 0.01).min(1.0) * dmath::exp(-t / 0.07)
    });
    together(&[(0.0, 1.0, together(&parts)), (0.004, 0.35, air)])
}

/// Its boots.
pub(super) fn boot(seed: u64) -> Vec<f64> {
    together(&[
        (0.0, 1.0, knock(92.0, 0.03, seed)),
        (
            0.0,
            0.35,
            hush(0.04, 500.0, 2800.0, seed + 1, |t| dmath::exp(-t / 0.007)),
        ),
        (0.055, 0.35, knock(150.0, 0.014, seed + 2)),
    ])
}

/// Its glasses, put down or put on: thin and light.
pub(super) fn glasses(seed: u64) -> Vec<f64> {
    let ring = |f: f64| drawn(0.09, move |t| dmath::sin(TAU * f * t) * dmath::exp(-t / 0.013));
    together(&[
        (0.0, 1.0, tick(seed)),
        (0.0, 0.6, ring(3150.0)),
        (0.05, 0.5, tick(seed + 1)),
        (0.05, 0.35, ring(2740.0)),
    ])
}

/// Something small up into the sky, or down out of it.
pub(super) fn whistle(secs: f64, from: f64, to: f64) -> Vec<f64> {
    let mut ph = 0.0;
    let n = samples(secs);
    let raw = (0..n)
        .map(|i| {
            let u = i as f64 / n.max(1) as f64;
            let t = i as f64 / SRF;
            ph += from * dmath::pow(to / from, u) * (1.0 + 0.008 * dmath::sin(TAU * 6.5 * t)) / SRF;
            dmath::sin(TAU * ph) * (t / 0.03).min(1.0) * ((1.0 - u) / 0.12).min(1.0)
        })
        .collect();
    full(raw)
}

/// A kicked reverb tank: chirps that fall, one after another.
fn spring(secs: f64) -> Vec<f64> {
    let n = samples(secs);
    let mut out = vec![0.0; n];
    for k in 0..9 {
        let g = dmath::pow(0.75, f64::from(k));
        for (i, o) in out.iter_mut().enumerate().skip(samples(f64::from(k) * 0.043)) {
            let u = i as f64 / SRF - f64::from(k) * 0.043;
            let ph = 260.0 * u + 3400.0 * 0.03 * (1.0 - dmath::exp(-u / 0.03));
            *o += g * dmath::sin(TAU * ph) * dmath::exp(-u / 0.05);
        }
    }
    full(out)
}

/// The air of a thunder: how hard it tears (`crack`), how long and how much it rolls. Without its chord.
pub(super) fn air(secs: f64, crack: f64, roll: f64, seed: u64) -> Vec<f64> {
    let mut parts = vec![
        (0.0, crack, hush(0.25, 250.0, 3800.0, seed, |t| dmath::exp(-t / 0.03))),
        (0.0, 0.35 * crack, spring(secs.min(1.1))),
    ];
    // (the bolt has many bends, and each of them cracks by itself)
    for j in 0..7u64 {
        parts.push((
            0.008 + 0.13 * chance(seed + j),
            0.6 * crack * (0.4 + 0.6 * chance(seed + 20 + j)),
            hush(0.03, 700.0, 6500.0, seed + 40 + j, |t| dmath::exp(-t / 0.004)),
        ));
    }
    let wander: Vec<f64> = (0..40).map(|j| 0.45 + 0.55 * chance(seed + 60 + j)).collect();
    let rolls = hush(secs, 50.0, 620.0, seed + 9, |t| {
        let x = t / 0.11;
        let i = (x as usize).min(wander.len() - 2);
        let w = wander[i] + (wander[i + 1] - wander[i]) * (x - i as f64).min(1.0);
        w * dmath::exp(-t / (0.3 * secs)) * ((secs - t) / (0.25 * secs)).clamp(0.0, 1.0)
    });
    parts.push((0.0, roll, rolls));
    together(&parts)
}

/// A low note that is felt more than heard, `f` Hz.
pub(super) fn sub(secs: f64, f: f64) -> Vec<f64> {
    drawn(secs, |t| {
        let ph = f * t + 1.6 * (1.0 - dmath::exp(-t / 0.04));
        (dmath::sin(TAU * ph) + 0.35 * dmath::sin(2.0 * TAU * ph))
            * dmath::exp(-t / (0.35 * secs))
            * (t / 0.002).min(1.0)
            * ((secs - t) / 0.05).clamp(0.0, 1.0)
    })
}

/// The kick of a drummer who thought that it would come now.
pub(super) fn kick() -> Vec<f64> {
    full(synth::kick(1.0, 0.16, 150.0, 48.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_thing_is_whole_and_peaks_at_one() {
        let all = [
            tick(1),
            click(2),
            tock(3),
            relay(4),
            clank(5),
            whump(1.0, 6),
            pop(7),
            fwip(0.2, 8),
            fuse(1.2, 0.43, 9),
            hum(0.4),
            creak(0.5, 200.0, 10),
            splinters(11),
            stamp(12),
            boot(13),
            glasses(14),
            whistle(0.5, 500.0, 2400.0),
            air(1.7, 0.7, 0.8, 15),
            sub(1.0, 36.7),
            kick(),
        ];
        for (i, x) in all.iter().enumerate() {
            let top = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "thing {i}");
            assert!((top - 1.0).abs() < 1e-9, "thing {i} peaks at {top}");
        }
    }

    #[test]
    fn a_click_is_two() {
        let x = click(2);
        let loud = |a: f64, z: f64| x[samples(a)..samples(z)].iter().fold(0.0f64, |m, v| m.max(v.abs()));
        assert!(loud(0.0, 0.003) > 2.0 * loud(0.009, 0.0118));
        assert!(loud(0.012, 0.015) > 2.0 * loud(0.009, 0.0118));
    }
}

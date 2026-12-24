//! What the second form's moves need besides reeds: two boards, card pleats, a lot of air, paper dolls, glass, stairs
//! that run, a rope. All made here; every function gives mono samples at [`SRF`] that start and end in silence and
//! peak at 1, and the same call gives the same samples.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

pub(super) fn count(secs: f64) -> usize {
    ((secs.clamp(0.005, 12.0) * SRF) as usize).max(64)
}

/// `x` with its highest peak at 1, its first `a` and its last `z` seconds faded.
pub(super) fn trimmed(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let n = x.len();
    for (i, v) in x.iter_mut().enumerate() {
        let (from, left) = (i as f64 / SRF, (n - 1 - i) as f64 / SRF);
        *v *= (from / a).min(1.0) * (left / z).min(1.0);
    }
    let peak = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    for v in &mut x {
        *v /= peak;
    }
    x
}

/// Adds `y` times `g` into `x` from `at` seconds on (what does not fit is left out).
pub(super) fn add(x: &mut [f64], y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    for (a, b) in x.iter_mut().skip(from).zip(y) {
        *a += g * b;
    }
}

/// A number from 0 to 1 for each of `n` things.
fn spread(seed: u64, n: usize) -> Vec<f64> {
    synth::noise(seed, n)
        .iter()
        .map(|v| {
            let u = v * 7.31;
            u - u.floor()
        })
        .collect()
}

/// `x` read at a speed that changes: `bend(t)` semitones up from what it was at `t` seconds of the result, which is
/// as long as `x` or ends with it.
pub(super) fn bent(x: &[f64], bend: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(x.len());
    let (mut p, mut rate) = (0.0f64, 1.0);
    let at = |i: usize| x.get(i).copied().unwrap_or(0.0);
    for n in 0..x.len() {
        let i = p as usize;
        if i + 1 >= x.len() {
            break;
        }
        // (Catmull and Rom's curve through the four samples around)
        let u = p - i as f64;
        let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
        out.push(b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a))));
        if n % 32 == 0 {
            rate = dmath::pow(2.0, bend(n as f64 / SRF) / 12.0);
        }
        p += rate;
    }
    // (whatever it was doing where it ends)
    let ends = 960;
    for (i, v) in out.iter_mut().rev().take(ends).enumerate() {
        *v *= i as f64 / ends as f64;
    }
    out
}

/// Struck things: partials of `f` as `(times f, how loud, how long it rings)`, and the click of the stroke (`hard` 0
/// to 1).
fn struck(secs: f64, f: f64, partials: &[(f64, f64, f64)], hard: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let click = synth::bp(&synth::noise(seed, n), 1100.0, 6200.0, 2);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let body: f64 = partials
                .iter()
                .map(|(r, g, d)| g * dmath::sin(TAU * f * r * t) * dmath::exp(-t / d))
                .sum();
            body + hard * click[i] * dmath::exp(-t / 0.0035)
        })
        .collect()
}

/// A knock on wood, dry: `heft` 1 is a knuckle on a door, more is lower and longer.
pub(super) fn knock(heft: f64, seed: u64) -> Vec<f64> {
    let wood = [
        (1.0, 1.0, 0.032 * heft),
        (2.33, 0.62, 0.02 * heft),
        (3.9, 0.4, 0.012 * heft),
        (6.4, 0.22, 0.008 * heft),
    ];
    trimmed(struck(0.16 * heft + 0.04, 330.0 / heft, &wood, 0.8, seed), 0.0005, 0.02)
}

/// CLAP: the two boards of an accordion meet. Two flat pieces of wood a few thousandths of a second apart, the air
/// that is slapped out between them, and the hollow of the box after it.
pub(super) fn boards(heft: f64, seed: u64) -> Vec<f64> {
    let secs = 0.26 * heft + 0.06;
    let mut x = vec![0.0; count(secs)];
    add(&mut x, &knock(1.15 * heft, seed), 0.0, 0.9);
    add(&mut x, &knock(1.5 * heft, seed + 1), 0.006, 1.0);
    let slap = synth::bp(&synth::noise(seed + 2, x.len()), 500.0 / heft, 3600.0, 2);
    let slap: Vec<f64> = (slap.iter().enumerate())
        .map(|(i, v)| v * dmath::exp(-(i as f64) / (0.014 * heft * SRF)))
        .collect();
    add(&mut x, &trimmed(slap, 0.0003, 0.02), 0.002, 0.75);
    add(
        &mut x,
        &synth::thud(0.24 * heft, 200.0 / heft, 92.0 / heft, seed + 3),
        0.0,
        0.8,
    );
    trimmed(x, 0.0005, 0.03)
}

/// Card pleats that fold (or spring open) one after another: `n` dry clicks in `secs`, closer and closer together if
/// they `shut`, further and further apart if they open.
pub(super) fn pleats(n: usize, secs: f64, shut: bool, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(secs + 0.07)];
    for (j, high) in spread(seed + 9, n).into_iter().enumerate() {
        let u = j as f64 / (n.max(2) - 1) as f64;
        // (the last one of a stack is the loudest: all the others are behind it)
        let (at, g) = if shut {
            (1.0 - (1.0 - u) * (1.0 - u) * 0.6 - 0.4 * (1.0 - u), 0.55 + 0.45 * u)
        } else {
            (0.4 * u + 0.6 * u * u, 1.0 - 0.45 * u)
        };
        let m = count(0.05);
        let card = synth::bp(&synth::noise(seed + 10 + j as u64, m), 850.0 + 500.0 * high, 4600.0, 2);
        let click: Vec<f64> = (0..m)
            .map(|i| {
                let t = i as f64 / SRF;
                let flap = dmath::sin(TAU * (290.0 + 60.0 * high) * t) * dmath::exp(-t / 0.012);
                2.2 * card[i] * (dmath::exp(-t / 0.004) + 0.3 * dmath::exp(-t / 0.016)) + 0.5 * flap
            })
            .collect();
        add(&mut x, &trimmed(click, 0.0004, 0.012), at * secs, g);
    }
    trimmed(x, 0.0004, 0.02)
}

/// Bellows: air for `secs`, drawn in (`pull`: it grows, and stops) or pressed out (all at once, and dies away). `big`
/// 1 is the instrument's own; more is lower.
pub(super) fn air(secs: f64, pull: bool, big: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let low = synth::bp(&synth::noise(seed, n), 260.0 / big, 1500.0 / big.sqrt(), 2);
    let hiss = synth::bp(&synth::noise(seed + 1, n), 1500.0, 5600.0, 2);
    // (cloth and card give a little as it goes: a slow flutter)
    let give = synth::lp(&synth::noise(seed + 2, n), 22.0, 2);
    let most = give.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let hump = if pull {
                dmath::pow(u, 0.8) * ((1.0 - u) / 0.12).min(1.0)
            } else {
                (u / 0.08).min(1.0) * dmath::pow(1.0 - u, 1.5)
            };
            (low[i] + 0.55 * hiss[i]) * hump * (0.8 + 0.2 * give[i] / most)
        })
        .collect();
    trimmed(x, 0.004, 0.012)
}

/// Dry paper, snapped: a kick of a paper doll.
pub(super) fn paper(seed: u64) -> Vec<f64> {
    let n = count(0.09);
    let crisp = synth::bp(&synth::noise(seed, n), 1500.0, 9000.0, 2);
    let sheet = synth::bp(&synth::noise(seed + 1, n), 420.0, 1500.0, 2);
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            // (it crackles, and then the edge cracks like a small whip)
            let late = t - 0.018;
            let crack = if late > 0.0 { dmath::exp(-late / 0.006) } else { 0.0 };
            let before = 0.28 * (t / 0.018).min(1.0) * f64::from(late <= 0.0);
            crisp[i] * (before + crack) + 0.8 * sheet[i] * (0.5 * before + crack)
        })
        .collect();
    trimmed(x, 0.001, 0.015)
}

/// Paper folded away: two flaps and a rustle.
pub(super) fn folded(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.2)];
    let n = count(0.16);
    let rub = synth::bp(&synth::noise(seed, n), 1800.0, 7000.0, 2);
    let rub: Vec<f64> = (rub.iter().enumerate())
        .map(|(i, v)| v * dmath::sin(0.5 * TAU * i as f64 / n as f64))
        .collect();
    add(&mut x, &rub, 0.0, 0.35);
    add(&mut x, &paper(seed + 3), 0.02, 0.8);
    add(&mut x, &paper(seed + 5), 0.1, 1.0);
    trimmed(x, 0.002, 0.02)
}

/// His ball is glass: a small tink at `f` Hz.
pub(super) fn tink(f: f64, seed: u64) -> Vec<f64> {
    let glass = [
        (1.0, 1.0, 0.09),
        (2.32, 0.5, 0.05),
        (4.25, 0.3, 0.03),
        (6.63, 0.12, 0.015),
    ];
    trimmed(struck(0.32, f, &glass, 0.25, seed), 0.0005, 0.05)
}

/// One tooth of a running stair, or a fingertip on card.
pub(super) fn tick(seed: u64) -> Vec<f64> {
    let metal = [(1.0, 0.7, 0.008), (1.71, 0.6, 0.006), (3.3, 0.4, 0.004)];
    trimmed(struck(0.05, 1150.0, &metal, 0.9, seed), 0.0004, 0.01)
}

/// A stair that runs, for `secs`: its motor under the floor, and its steps coming out of it, `rate` a second.
pub(super) fn escalator(secs: f64, rate: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let rub = synth::bp(&synth::noise(seed, n), 240.0, 1100.0, 2);
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let hum: f64 = [(100.0, 0.5), (150.0, 0.45), (200.0, 0.5), (300.0, 0.34), (450.0, 0.16)]
                .iter()
                .map(|(f, g)| g * dmath::sin(TAU * f * t + 0.3 * dmath::sin(TAU * 3.1 * t)))
                .sum();
            let on = (t / 0.12).min(1.0) * ((secs - t) / 0.08).clamp(0.0, 1.0);
            on * (0.32 * hum + 1.1 * rub[i] * (0.75 + 0.25 * dmath::sin(TAU * rate * t)))
        })
        .collect();
    let loud = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let mut j = 1.0;
    while j / rate < secs - 0.06 {
        add(&mut x, &tick(seed + 20 + j as u64), j / rate, 0.8 * loud);
        j += 1.0;
    }
    trimmed(x, 0.01, 0.03)
}

/// A head and the ring's post: padded iron.
pub(super) fn bonk(seed: u64) -> Vec<f64> {
    let post = [
        (1.0, 1.0, 0.13),
        (2.71, 0.5, 0.09),
        (4.9, 0.32, 0.05),
        (7.7, 0.14, 0.03),
    ];
    let mut x = struck(0.6, 196.0, &post, 0.7, seed);
    add(&mut x, &synth::thud(0.3, 190.0, 62.0, seed + 1), 0.0, 1.1);
    trimmed(x, 0.0005, 0.05)
}

/// Something very heavy is set down, with enough over 100 Hz in it to be heard on a phone.
pub(super) fn boom(heft: f64, seed: u64) -> Vec<f64> {
    let secs = 0.5 * heft;
    let mut x = vec![0.0; count(secs + 0.1)];
    add(&mut x, &synth::thud(secs, 115.0, 40.0, seed), 0.0, 1.0);
    add(&mut x, &synth::thud(0.45 * secs, 330.0, 120.0, seed + 1), 0.0, 0.7);
    add(&mut x, &knock(2.6, seed + 2), 0.0, 0.7);
    trimmed(x, 0.0006, 0.04)
}

/// Old wood under a load: it sticks, and lets go, and sticks.
pub(super) fn creak(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let rough = spread(seed, 400);
    let mut raw = vec![0.0; n];
    let (mut t, mut j) = (0.0, 0usize);
    while t < secs - 0.02 && j < rough.len() {
        let u = t / secs;
        if let Some(v) = raw.get_mut((t * SRF) as usize) {
            *v = (0.5 + 0.5 * rough[j]) * dmath::sin(0.5 * TAU * u).max(0.0);
        }
        // (slower and slower: it settles)
        t += (0.0085 + 0.012 * u) * (0.8 + 0.4 * rough[j]);
        j += 1;
    }
    let mut x = vec![0.0; n];
    for (lo, hi, g) in [(480.0, 620.0, 1.0), (1050.0, 1300.0, 0.8), (2100.0, 2500.0, 0.45)] {
        for (a, b) in x.iter_mut().zip(synth::bp(&raw, lo, hi, 2)) {
            *a += g * b;
        }
    }
    trimmed(x, 0.004, 0.02)
}

/// A clasp: tick, clack.
pub(super) fn clasp(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.16)];
    let iron = [
        (1.0, 0.8, 0.02),
        (1.47, 0.6, 0.016),
        (2.9, 0.5, 0.01),
        (5.1, 0.3, 0.006),
    ];
    add(&mut x, &tick(seed), 0.0, 0.6);
    add(
        &mut x,
        &trimmed(struck(0.1, 840.0, &iron, 0.8, seed + 1), 0.0004, 0.02),
        0.045,
        1.0,
    );
    add(&mut x, &knock(1.0, seed + 2), 0.045, 0.6);
    trimmed(x, 0.0004, 0.02)
}

/// A board rubbed over paper to and fro, `n` strokes in `secs`.
pub(super) fn rub(secs: f64, n: usize, seed: u64) -> Vec<f64> {
    let m = count(secs);
    let grain = synth::bp(&synth::noise(seed, m), 700.0, 4800.0, 2);
    let hand = synth::bp(&synth::noise(seed + 1, m), 220.0, 700.0, 2);
    let x = (0..m)
        .map(|i| {
            let u = i as f64 / m as f64 * n as f64;
            let s = dmath::sin(0.5 * TAU * u.fract());
            let back = if u as usize % 2 == 1 { 0.7 } else { 1.0 };
            (grain[i] + 0.8 * hand[i]) * dmath::pow(s.max(0.0), 0.7) * back
        })
        .collect();
    trimmed(x, 0.01, 0.03)
}

/// A limp board on a shoulder.
pub(super) fn pat(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.22)];
    add(&mut x, &synth::thud(0.18, 240.0, 120.0, seed), 0.0, 1.0);
    let cloth = synth::bp(&synth::noise(seed + 1, count(0.09)), 350.0, 2000.0, 2);
    let cloth: Vec<f64> = (cloth.iter().enumerate())
        .map(|(i, v)| v * dmath::exp(-(i as f64) / (0.02 * SRF)))
        .collect();
    add(&mut x, &trimmed(cloth, 0.002, 0.02), 0.0, 0.6);
    trimmed(x, 0.002, 0.03)
}

/// A ring rope, hit by a ball: a fat string at `f` Hz whose pitch sags as it comes to rest.
pub(super) fn rope(f: f64, seed: u64) -> Vec<f64> {
    let secs = 0.55;
    let n = count(secs);
    let slap = synth::bp(&synth::noise(seed, n), 300.0, 2600.0, 2);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            turn += f * (1.0 + 0.09 * dmath::exp(-t / 0.05)) / SRF;
            let string: f64 = (1..7)
                .map(|h| {
                    let h = f64::from(h);
                    dmath::sin(TAU * h * turn) / h * dmath::exp(-t * (3.6 + 2.4 * h))
                })
                .sum();
            string + 0.9 * slap[i] * dmath::exp(-t / 0.012)
        })
        .collect();
    trimmed(x, 0.0006, 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sound is there, at its level, and starts and ends without a click.
    #[test]
    fn they_sound_and_do_not_click() {
        for (name, x) in [
            ("knock", knock(1.0, 5)),
            ("boards", boards(1.0, 5)),
            ("big boards", boards(2.2, 5)),
            ("pleats shut", pleats(4, 0.12, true, 5)),
            ("pleats open", pleats(7, 0.3, false, 5)),
            ("one pleat", pleats(1, 0.05, true, 5)),
            ("in", air(0.4, true, 1.0, 5)),
            ("out", air(0.2, false, 1.0, 5)),
            ("a room's", air(2.0, true, 4.0, 5)),
            ("paper", paper(5)),
            ("folded", folded(5)),
            ("tink", tink(1900.0, 5)),
            ("tick", tick(5)),
            ("escalator", escalator(1.2, 5.0, 5)),
            ("bonk", bonk(5)),
            ("boom", boom(1.5, 5)),
            ("creak", creak(0.3, 5)),
            ("clasp", clasp(5)),
            ("rub", rub(0.8, 2, 5)),
            ("pat", pat(5)),
            ("rope", rope(110.0, 5)),
        ] {
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(peak <= 1.0 + 1e-9 && peak > 0.99, "{name}: {peak}");
            assert!(x[0].abs() < 0.03, "{name} starts at {}", x[0]);
            let end = x[x.len() - 24..].iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(end < 0.05, "{name} ends at {end}");
        }
    }

    /// The pleats are counted: as many clicks as he has folds, closer together as they shut.
    #[test]
    fn pleats_shut_faster_and_faster() {
        let x = pleats(4, 0.4, true, 3);
        let loud = |a: f64, z: f64| {
            x[(a * SRF) as usize..(z * SRF) as usize]
                .iter()
                .fold(0.0f64, |p, v| p.max(v.abs()))
        };
        // (at 0, 0.19, 0.32 and 0.4 seconds)
        assert!(loud(0.0, 0.03) > 0.2 && loud(0.08, 0.17) < 0.02);
        assert!(loud(0.18, 0.22) > 0.2 && loud(0.4, 0.43) > 0.5);
    }

    #[test]
    fn a_bend_reads_faster_and_ends_with_the_sound() {
        let tone: Vec<f64> = (0..48_000).map(|i| dmath::sin(TAU * 100.0 * i as f64 / SRF)).collect();
        let ups = |x: &[f64]| x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f64 / x.len() as f64 * SRF;
        assert!((ups(&bent(&tone, |_| 0.0)) - 100.0).abs() < 1.5);
        let up = bent(&tone, |_| 12.0);
        assert!((ups(&up) - 200.0).abs() < 3.0 && up.len() <= 24_002);
    }
}

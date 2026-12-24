//! What is not a note: brass on canvas, keys, jaws, the whip, the ropes, an apple, a storm, a game's clicks, snakes, stone, a
//! cup; and the few players the snake brings along where the band is out (plucked strings, a bell, brushes, a drum roll, everybody).
//!
//! Nothing here is a recording. Every function gives mono samples at [`SRF`] that start and end in silence and peak at
//! [`TOP`]; the same call gives the same samples.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;
use bf_sound::synth;

/// What every sound here peaks at.
pub(super) const TOP: f64 = 0.9;

fn len(secs: f64) -> usize {
    ((secs.clamp(0.01, 12.0) * SRF) as usize).max(32)
}

/// A number from 0 to 1 for throw `k` of the dice `seed`.
fn rnd(seed: u64, k: u64) -> f64 {
    let mut x = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(k.wrapping_mul(0xD1B5_4A32_D192_ED03))
        .wrapping_add(0x632B_E59B_D9B4_E019);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Smoothly from 0 to 1 as `u` goes from 0 to 1.
pub(super) fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `x` peaking at [`TOP`], its first `a` and its last `z` seconds faded.
fn trimmed(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
    let g = if peak > 1e-9 { TOP / peak } else { 0.0 };
    let n = x.len();
    for (i, v) in x.iter_mut().enumerate() {
        let (from, left) = (i as f64 / SRF, (n - 1 - i) as f64 / SRF);
        *v *= g * ease(from / a.max(1e-5)) * ease(left / z.max(1e-5));
    }
    x
}

/// Above this the pressed sounds have nothing, Hz: a flattened hiss swings between two samples far over both, and the master
/// would turn the whole video down for it.
const AIR: f64 = 9000.0;

/// `x` pressed as a desk's limiter presses it: `drive` times as loud, its peaks rounded off at [`TOP`]. A hit is heard over a band
/// by its body, not by its first millisecond.
fn pressed(mut x: Vec<f64>, drive: f64) -> Vec<f64> {
    for v in &mut x {
        *v = dmath::tanh(drive * *v / TOP);
    }
    trimmed(synth::lp(&x, AIR, 4), 0.0002, 0.01)
}

/// Adds `y` to `x` from `at` seconds on, `g` times; `x` grows as it needs to.
pub(super) fn add(x: &mut Vec<f64>, y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    if x.len() < from + y.len() {
        x.resize(from + y.len(), 0.0);
    }
    for (a, b) in x[from..].iter_mut().zip(y) {
        *a += g * b;
    }
}

/// `n` samples made one by one from their time in seconds and their index.
fn made(n: usize, mut f: impl FnMut(f64, usize) -> f64) -> Vec<f64> {
    (0..n).map(|i| f(i as f64 / SRF, i)).collect()
}

/// A tone from `from` to `to` Hz over `secs`, with a little of its octave, faded in over `rise` s and out at its end.
fn slur(from: f64, to: f64, secs: f64, rise: f64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    made(n, |t, i| {
        let u = i as f64 / n as f64;
        ph += from * dmath::pow(to / from, ease(u)) / SRF;
        (dmath::sin(TAU * ph) + 0.35 * dmath::sin(2.0 * TAU * ph)) * ease(t / rise) * ease((1.0 - u) / 0.25)
    })
}

/// Something struck: `modes` (pitch in Hz, how long it rings, how loud), and a click of noise between `lo` and `hi` Hz.
fn struck(secs: f64, modes: &[(f64, f64, f64)], (click, lo, hi): (f64, f64, f64), seed: u64) -> Vec<f64> {
    let n = len(secs);
    let hiss = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    let x = made(n, |t, i| {
        let ring: f64 = modes
            .iter()
            .map(|(f, d, g)| g * dmath::sin(TAU * f * t) * dmath::exp(-t / d))
            .sum();
        ring + click * hiss[i] * dmath::exp(-t / 0.0035)
    });
    trimmed(x, 0.0004, 0.25 * secs)
}

// ------------------------------------------------------------------------------------------- the snake

/// A heavy brass body drawn over canvas for `secs`: a deep rub that catches and lets go, and the tube humming with it.
pub(super) fn slide(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (deep, rub, grit) = (
        synth::bp(&noise, 70.0, 190.0, 2),
        synth::bp(&noise, 260.0, 1100.0, 2),
        synth::bp(&noise, 1600.0, 4800.0, 2),
    );
    let mut ph = 0.0;
    let x = made(n, |t, i| {
        let u = i as f64 / n as f64;
        // it catches some twenty times a second, faster in the middle of the way
        ph += (13.0 + 15.0 * dmath::sin(PI * u)) / SRF;
        let catch = 0.45 + 0.55 * dmath::exp(-3.5 * ph.rem_euclid(1.0));
        let tube = 0.16 * dmath::sin(TAU * 233.0 * t) + 0.10 * dmath::sin(TAU * 587.0 * t);
        (1.6 * deep[i] + 1.5 * rub[i] * catch + 0.5 * grit[i] * catch + tube * catch)
            * dmath::sin(PI * dmath::pow(u, 0.7))
    });
    pressed(trimmed(x, 0.02, 0.05), 1.8)
}

/// One key clacks shut, `hard` 0 to 1: leather and brass on the tube, no pitch to speak of. The rattle.
pub(super) fn clack(hard: f64, seed: u64) -> Vec<f64> {
    let hard = hard.clamp(0.0, 1.0);
    let off = 0.97 + 0.06 * rnd(seed, 1);
    let modes = [
        (188.0 * off, 0.022, 0.75),
        (655.0 * off, 0.016, 1.0),
        (1430.0 * off, 0.011, 0.9),
        (2390.0 * off, 0.008, 0.35 + 0.5 * hard),
        (3720.0 * off, 0.005, 0.15 + 0.5 * hard),
    ];
    pressed(struck(0.14, &modes, (0.6 + 1.1 * hard, 1700.0, 8000.0), seed), 2.4)
}

/// One key put down gently.
pub(super) fn soft_key(seed: u64) -> Vec<f64> {
    let modes = [(170.0, 0.03, 1.0), (520.0, 0.018, 0.8), (1210.0, 0.009, 0.3)];
    struck(0.14, &modes, (0.25, 900.0, 3600.0), seed)
}

/// Jaws snap shut, `big` 0 (the little snake) to 1 (one that leaps out of the hair of a giantess).
pub(super) fn jaws(big: f64, seed: u64) -> Vec<f64> {
    let f = 1.0 - 0.45 * big;
    let teeth = [
        (410.0 * f, 0.03, 1.0),
        (905.0 * f, 0.018, 0.9),
        (1960.0 * f, 0.010, 0.7),
        (3300.0 * f, 0.006, 0.5),
    ];
    let one = struck(0.2, &teeth, (1.6, 1200.0, 7000.0), seed);
    let mut x: Vec<f64> = synth::thud(0.2 + 0.15 * big, 230.0 * f, 82.0 * f, seed + 1);
    x.iter_mut().for_each(|v| *v *= 0.5 + 0.4 * big);
    // the upper jaw, then the lower
    add(&mut x, &one, 0.0, 0.8);
    add(&mut x, &one, 0.013 + 0.008 * big, 1.0);
    pressed(trimmed(x, 0.0004, 0.06), 2.6)
}

/// Jaws that shut on nothing.
pub(super) fn snap_air(seed: u64) -> Vec<f64> {
    let modes = [(1250.0, 0.009, 1.0), (2680.0, 0.006, 0.8), (640.0, 0.012, 0.5)];
    pressed(struck(0.12, &modes, (1.4, 2000.0, 9000.0), seed), 2.0)
}

/// Breath through a wide brass tube for `secs`, and no note.
pub(super) fn breath(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs + 0.1);
    let noise = synth::noise(seed, n);
    let (tube, air) = (synth::bp(&noise, 260.0, 900.0, 2), synth::bp(&noise, 900.0, 3600.0, 2));
    let x = made(n, |_, i| {
        let u = i as f64 / n as f64;
        (1.2 * tube[i] + 0.8 * air[i]) * ease(u / 0.1) * dmath::pow(1.0 - u, 1.2)
    });
    trimmed(x, 0.01, 0.06)
}

/// The end of a whip is faster than sound: a crack, and the hall that hears it.
pub(super) fn whip(seed: u64) -> Vec<f64> {
    let n = len(0.5);
    let noise = synth::noise(seed, n);
    let (edge, body, hall) = (
        synth::hp(&noise, 1500.0, 2),
        synth::bp(&noise, 380.0, 2200.0, 2),
        synth::bp(&noise, 600.0, 3800.0, 2),
    );
    let at = |t: f64, t0: f64, d: f64| if t < t0 { 0.0 } else { dmath::exp(-(t - t0) / d) };
    let x = made(n, |t, i| {
        1.5 * edge[i] * (at(t, 0.0, 0.0045) + 0.30 * at(t, 0.052, 0.006) + 0.14 * at(t, 0.105, 0.008))
            + 1.5 * body[i] * at(t, 0.0, 0.024)
            + 0.30 * hall[i] * at(t, 0.004, 0.085)
            + 0.6 * dmath::sin(TAU * (90.0 + 160.0 * dmath::exp(-t / 0.012)) * t) * at(t, 0.0, 0.03)
    });
    pressed(trimmed(x, 0.0003, 0.2), 4.0)
}

/// The air before it: something thin comes round, faster and faster, for `secs`.
pub(super) fn swish(secs: f64, seed: u64) -> Vec<f64> {
    trimmed(
        synth::whoosh(secs.clamp(0.04, 2.0), 350.0, 3600.0, true, seed),
        0.01,
        0.004,
    )
}

/// A soft head is pressed flat into the ropes: a dull thump, and the ropes stretch.
pub(super) fn squash(seed: u64) -> Vec<f64> {
    let mut x = synth::thud(0.26, 150.0, 58.0, seed);
    let n = len(0.3);
    let rope = synth::bp(&synth::noise(seed + 1, n), 240.0, 1300.0, 2);
    let mut ph = 0.0;
    let stretch = made(n, |_, i| {
        let u = i as f64 / n as f64;
        ph += (34.0 + 70.0 * u) / SRF;
        rope[i] * dmath::exp(-5.0 * ph.rem_euclid(1.0)) * dmath::sin(PI * dmath::pow(u, 0.6))
    });
    add(&mut x, &stretch, 0.01, 1.7);
    pressed(trimmed(x, 0.001, 0.08), 2.2)
}

/// The ropes throw it back: a thick string, let go, that swings above and below its note.
pub(super) fn twang(f: f64, seed: u64) -> Vec<f64> {
    let secs = 0.46;
    let n = len(secs);
    let mut ph = rnd(seed, 1);
    let x = made(n, |t, i| {
        let u = i as f64 / n as f64;
        ph += f * (1.0 + 0.22 * dmath::exp(-t / 0.09) * dmath::cos(TAU * 11.0 * t)) / SRF;
        let tone: f64 = (1..=6)
            .map(|k| {
                let k = f64::from(k);
                dmath::sin(TAU * k * ph) * dmath::exp(-t * (3.0 + 4.0 * k)) / dmath::pow(k, 0.7)
            })
            .sum();
        tone * (1.0 - u)
    });
    pressed(trimmed(x, 0.0015, 0.1), 1.6)
}

/// A top, wound off the neck and let go, for `secs`: it whirs, slower and slower.
pub(super) fn whir(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let air = synth::bp(&synth::noise(seed, n), 500.0, 3000.0, 2);
    let (mut ph, mut turn) = (0.0, 0.0);
    let x = made(n, |_, i| {
        let u = i as f64 / n as f64;
        ph += (520.0 - 290.0 * u) / SRF;
        turn += (24.0 - 17.0 * u) / SRF;
        let side = 0.5 + 0.5 * dmath::sin(TAU * turn);
        let hum = dmath::sin(TAU * ph) + 0.5 * dmath::sin(TAU * 1.5 * ph) + 0.25 * dmath::sin(TAU * 3.0 * ph);
        (0.55 * hum + 0.8 * air[i]) * (0.25 + 0.75 * side * side) * (1.0 - 0.75 * u)
    });
    pressed(trimmed(x, 0.004, 0.2), 1.8)
}

/// It lets itself fall on its back: a long, limp, heavy thing, the middle of it last.
pub(super) fn flop(seed: u64) -> Vec<f64> {
    let mut x = synth::thud(0.32, 150.0, 48.0, seed);
    let slap = synth::bp(&synth::noise(seed + 1, len(0.1)), 350.0, 2600.0, 2);
    let slap = made(slap.len(), |t, i| slap[i] * dmath::exp(-t / 0.018));
    for (at, g) in [(0.0, 1.0), (0.045, 0.75), (0.1, 0.5)] {
        add(&mut x, &slap, at, 1.4 * g);
        add(&mut x, &soft_key(seed + 3 + (at * 100.0) as u64), at + 0.02, 0.22 * g);
    }
    pressed(trimmed(x, 0.001, 0.12), 1.8)
}

/// Dry old skin that somebody hits, for `secs`: paper, and nobody in it.
pub(super) fn husk(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let paper = synth::bp(&synth::noise(seed, n), 1500.0, 7000.0, 2);
    let mut x = made(n, |t, i| {
        let u = i as f64 / n as f64;
        let flake = 0.5 + 0.5 * dmath::sin(TAU * (31.0 + 26.0 * u) * t);
        paper[i] * flake * flake * dmath::sin(PI * dmath::pow(u, 0.45)) * 0.7
    });
    add(
        &mut x,
        &struck(
            0.16,
            &[(300.0, 0.03, 1.0), (760.0, 0.015, 0.6)],
            (0.8, 900.0, 5000.0),
            seed + 1,
        ),
        0.0,
        0.6,
    );
    pressed(trimmed(x, 0.001, 0.1), 1.8)
}

// ------------------------------------------------------------------------------------- the apple and the storm

/// Teeth in a hard apple: the skin breaks, the flesh tears.
pub(super) fn crunch(seed: u64) -> Vec<f64> {
    let secs = 0.34;
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (wet, crisp) = (
        synth::bp(&noise, 420.0, 1900.0, 2),
        synth::bp(&noise, 2200.0, 8500.0, 2),
    );
    let mut cracks = vec![0.0f64; n];
    let (mut t, mut k) = (0.0, 0u64);
    while t < secs - 0.03 && k < 400 {
        let (from, g) = (
            (t * SRF) as usize,
            (0.35 + 0.65 * rnd(seed, 2 * k)) * (1.0 - 0.8 * t / secs),
        );
        for (j, c) in cracks.iter_mut().skip(from).take(700).enumerate() {
            *c = c.max(g * dmath::exp(-(j as f64) / 95.0));
        }
        t += (0.004 + 0.05 * t) * (0.4 + 1.2 * rnd(seed, 2 * k + 1));
        k += 1;
    }
    let mut x = made(n, |_, i| (1.2 * crisp[i] + 1.1 * wet[i]) * cracks[i]);
    add(
        &mut x,
        &struck(
            0.12,
            &[(240.0, 0.03, 1.0), (520.0, 0.018, 0.7)],
            (0.0, 500.0, 2000.0),
            seed + 1,
        ),
        0.0,
        0.7,
    );
    pressed(trimmed(x, 0.0005, 0.08), 2.0)
}

/// An apple on a ball of glass.
pub(super) fn bonk(seed: u64) -> Vec<f64> {
    let modes = [
        (330.0, 0.06, 1.0),
        (346.0, 0.05, 0.5),
        (880.0, 0.03, 0.45),
        (2350.0, 0.05, 0.22),
        (120.0, 0.06, 0.7),
    ];
    struck(0.4, &modes, (0.8, 800.0, 4600.0), seed)
}

/// Thunder far off for `secs`: it rolls, comes nearer and does not break.
pub(super) fn thunder(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (low, mid) = (synth::lp(&noise, 130.0, 2), synth::bp(&noise, 130.0, 520.0, 2));
    let slow = synth::lp(&synth::noise(seed + 1, n), 5.0, 2);
    let most = slow.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let x = made(n, |_, i| {
        let u = i as f64 / n as f64;
        let roll = 0.35 + 0.65 * (slow[i] / most).abs();
        (3.2 * low[i] + 1.1 * mid[i]) * roll * dmath::sin(PI * dmath::pow(u, 1.3))
    });
    trimmed(x, 0.05, 0.05)
}

/// The bolt, and the thunder right behind it.
pub(super) fn bolt(seed: u64) -> Vec<f64> {
    let secs = 1.5;
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (air, tear, low) = (
        synth::hp(&noise, 2000.0, 2),
        synth::bp(&noise, 300.0, 2400.0, 2),
        synth::lp(&noise, 150.0, 2),
    );
    // it forks: strokes that follow each other ever more slowly
    let mut forks = vec![0.0f64; n];
    let (mut t, mut k) = (0.0, 0u64);
    while t < 0.5 && k < 200 {
        let (from, g) = (
            (t * SRF) as usize,
            dmath::exp(-t / 0.16) * (0.5 + 0.5 * rnd(seed, 2 * k)),
        );
        for (j, c) in forks.iter_mut().skip(from).take(900).enumerate() {
            *c = c.max(g * dmath::exp(-(j as f64) / 160.0));
        }
        t += (0.006 + 0.09 * t) * (0.5 + rnd(seed, 2 * k + 1));
        k += 1;
    }
    let mut ph = 0.0;
    let x = made(n, |t, i| {
        ph += (36.0 + 95.0 * dmath::exp(-t / 0.05)) / SRF;
        1.5 * air[i] * forks[i]
            + 1.7 * tear[i] * (forks[i] + 0.35 * dmath::exp(-t / 0.18))
            + 1.0 * dmath::sin(TAU * ph) * dmath::exp(-t / 0.26)
            + 2.0 * low[i] * dmath::exp(-t / 0.42) * (0.7 + 0.3 * dmath::sin(TAU * 7.0 * t))
    });
    pressed(trimmed(x, 0.0004, 0.5), 2.6)
}

// --------------------------------------------------------------------------------------------- the game

/// A square of the board is full: a small dry click of plastic.
pub(super) fn click(seed: u64) -> Vec<f64> {
    let f = 0.96 + 0.08 * rnd(seed, 1);
    let modes = [
        (980.0 * f, 0.010, 1.0),
        (2150.0 * f, 0.006, 0.8),
        (3900.0 * f, 0.003, 0.4),
    ];
    struck(0.07, &modes, (0.8, 2500.0, 9000.0), seed)
}

/// A cork leaves a bottle: a hollow tube that is suddenly longer, and the air behind it.
pub(super) fn cork(seed: u64) -> Vec<f64> {
    let n = len(0.34);
    let noise = synth::noise(seed, n);
    let (puff, fizz) = (
        synth::bp(&noise, 300.0, 1800.0, 2),
        synth::bp(&noise, 3000.0, 9000.0, 2),
    );
    let mut ph = 0.0;
    let x = made(n, |t, i| {
        ph += (240.0 + 620.0 * ease(t / 0.035)) / SRF;
        1.5 * dmath::sin(TAU * ph) * dmath::exp(-t / 0.028)
            + 0.8 * dmath::sin(TAU * 105.0 * t) * dmath::exp(-t / 0.06)
            + 1.2 * puff[i] * dmath::exp(-t / 0.02)
            + 0.25 * fizz[i] * dmath::exp(-t / 0.09)
    });
    pressed(trimmed(x, 0.0005, 0.1), 1.8)
}

/// Eleven keys spring open one after the other over `secs`, each a little higher.
pub(super) fn springs(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs + 0.15)];
    for j in 0..11u32 {
        let u = f64::from(j) / 11.0;
        let f = 720.0 * dmath::pow(2.0, 1.1 * u);
        let modes = [(f, 0.02, 1.0), (2.76 * f, 0.012, 0.5), (0.4 * f, 0.012, 0.6)];
        let one = struck(0.12, &modes, (0.5, 2000.0, 8000.0), seed + u64::from(j));
        add(&mut x, &one, secs * dmath::pow(u, 0.8), 0.7 + 0.3 * u);
    }
    trimmed(x, 0.0005, 0.05)
}

// -------------------------------------------------------------------------------------------- Medusa

/// Ten snakes hiss for `secs`, none of them together with another.
pub(super) fn hiss(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut x = vec![0.0; n];
    for s in 0..5u64 {
        let lo = 2600.0 + 3400.0 * rnd(seed, 3 * s);
        let breath = synth::bp(&synth::noise(seed + 17 * s, n), lo, 1.7 * lo, 2);
        let (rate, off) = (1.3 + 2.2 * rnd(seed, 3 * s + 1), rnd(seed, 3 * s + 2));
        for (i, v) in x.iter_mut().enumerate() {
            let sway = 0.35 + 0.65 * dmath::sin(PI * (rate * i as f64 / SRF + off)).abs();
            *v += breath[i] * sway;
        }
    }
    let shaped = made(n, |_, i| x[i] * dmath::sin(PI * dmath::pow(i as f64 / n as f64, 0.6)));
    trimmed(shaped, 0.02, 0.06)
}

/// Her two beams for `secs`, from `from` to `to` Hz: a hard hum with a beat in it.
pub(super) fn beams(secs: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let air = synth::bp(&synth::noise(seed, n), 1200.0, 4200.0, 2);
    let (mut a, mut b) = (0.0, 0.0);
    let x = made(n, |t, i| {
        let u = i as f64 / n as f64;
        let f = from * dmath::pow(to / from, ease(u));
        a += f / SRF;
        b += (1.007 * f) / SRF;
        let voice = |p: f64| -> f64 {
            (1..=9)
                .map(|k| dmath::sin(TAU * f64::from(k) * p) / dmath::pow(f64::from(k), 0.8))
                .sum()
        };
        (voice(a) + voice(b)) * 0.4 * (0.8 + 0.2 * dmath::sin(TAU * 31.0 * t)) + 0.25 * air[i]
    });
    trimmed(x, 0.03, 0.03)
}

/// Stones knocking: each at `at` s, `g` loud, about `f` Hz.
fn stones(x: &mut Vec<f64>, all: impl Iterator<Item = (f64, f64, f64)>, seed: u64) {
    for (j, (at, g, f)) in all.enumerate() {
        let modes = [(f, 0.016, 1.0), (2.3 * f, 0.009, 0.7), (4.1 * f, 0.005, 0.4)];
        add(x, &struck(0.09, &modes, (1.1, 700.0, 5200.0), seed + j as u64), at, g);
    }
}

/// Glass turns to stone from the floor up, for `secs`: it creeps, grinds and sets.
pub(super) fn creep(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (grind, deep) = (synth::bp(&noise, 380.0, 1900.0, 2), synth::bp(&noise, 60.0, 180.0, 2));
    let mut ph = 0.0;
    let mut x = made(n, |_, i| {
        let u = i as f64 / n as f64;
        ph += (26.0 + 50.0 * u) / SRF;
        (1.3 * grind[i] * dmath::exp(-4.0 * ph.rem_euclid(1.0)) + 1.2 * deep[i]) * (0.35 + 0.65 * u)
    });
    let ticks = (0..(26.0 * secs) as u64).map(|k| {
        let u = rnd(seed, 3 * k);
        (
            0.94 * secs * u,
            0.2 + 0.4 * rnd(seed, 3 * k + 1),
            500.0 + 1500.0 * rnd(seed, 3 * k + 2),
        )
    });
    stones(&mut x, ticks, seed + 40);
    trimmed(x, 0.02, 0.03)
}

/// It has set: a slab put down.
pub(super) fn slab(seed: u64) -> Vec<f64> {
    let mut x = synth::thud(0.3, 170.0, 62.0, seed);
    stones(&mut x, [(0.0, 1.0, 310.0), (0.012, 0.8, 470.0)].into_iter(), seed + 1);
    pressed(trimmed(x, 0.0005, 0.1), 2.0)
}

/// A statue bursts: the blow, and everything that comes down after it.
pub(super) fn burst(seed: u64) -> Vec<f64> {
    let n = len(1.3);
    let noise = synth::noise(seed, n);
    let (hard, low) = (synth::bp(&noise, 500.0, 6000.0, 2), synth::lp(&noise, 170.0, 2));
    let mut ph = 0.0;
    let mut x = made(n, |t, i| {
        ph += (40.0 + 120.0 * dmath::exp(-t / 0.035)) / SRF;
        1.9 * hard[i] * (dmath::exp(-t / 0.014) + 0.22 * dmath::exp(-t / 0.13))
            + 1.7 * dmath::sin(TAU * ph) * dmath::exp(-t / 0.16)
            + 2.4 * low[i] * dmath::exp(-t / 0.2)
    });
    let rain = (0..46u64).map(|k| {
        let u = rnd(seed, 3 * k);
        let at = 0.04 + 1.05 * dmath::pow(u, 1.5);
        (
            at,
            (0.95 - 0.6 * u) * (0.35 + 0.65 * rnd(seed, 3 * k + 1)),
            260.0 + 1300.0 * rnd(seed, 3 * k + 2),
        )
    });
    stones(&mut x, rain, seed + 60);
    pressed(trimmed(x, 0.0004, 0.3), 2.0)
}

/// A beam comes back off clean glass: up like a ricochet.
pub(super) fn bounce(seed: u64) -> Vec<f64> {
    let n = len(0.5);
    let mut ph = rnd(seed, 1);
    let mut x = made(n, |t, _| {
        ph += (820.0 + 1900.0 * ease(t / 0.16) - 500.0 * ease((t - 0.16) / 0.3)) / SRF;
        (dmath::sin(TAU * ph) + 0.4 * dmath::sin(TAU * 2.01 * ph))
            * dmath::exp(-t / 0.13)
            * (0.75 + 0.25 * dmath::sin(TAU * 27.0 * t))
    });
    add(
        &mut x,
        &struck(
            0.2,
            &[(1720.0, 0.05, 1.0), (2890.0, 0.03, 0.6)],
            (0.8, 2500.0, 9000.0),
            seed + 1,
        ),
        0.0,
        0.8,
    );
    trimmed(x, 0.0005, 0.12)
}

/// Something very large comes down in pieces for `secs`, and the last ones roll away.
pub(super) fn rubble(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let noise = synth::noise(seed, n);
    let (low, dust) = (synth::lp(&noise, 160.0, 2), synth::bp(&noise, 300.0, 1600.0, 2));
    let mut x = made(n, |_, i| {
        let u = i as f64 / n as f64;
        (2.4 * low[i] + 0.7 * dust[i]) * dmath::pow(1.0 - u, 1.4) * ease(u / 0.04)
    });
    let count = (44.0 * secs) as u64;
    let fall = (0..count).map(|k| {
        let u = dmath::pow(rnd(seed, 3 * k), 1.6);
        (
            0.9 * secs * u,
            (1.0 - 0.75 * u) * (0.4 + 0.6 * rnd(seed, 3 * k + 1)),
            130.0 + 620.0 * rnd(seed, 3 * k + 2),
        )
    });
    stones(&mut x, fall, seed + 90);
    pressed(trimmed(x, 0.004, 0.25 * secs), 2.0)
}

// ------------------------------------------------------------------------------------------------ the cup

/// A silver cup comes down on its foot.
pub(super) fn cup(seed: u64) -> Vec<f64> {
    let ring = [
        (1174.0, 0.30, 0.9),
        (1181.0, 0.28, 0.5),
        (2790.0, 0.20, 0.7),
        (4470.0, 0.12, 0.4),
        (6030.0, 0.07, 0.25),
        (205.0, 0.03, 0.8),
    ];
    struck(0.9, &ring, (0.7, 1500.0, 7000.0), seed)
}

/// A throat shuts behind something far too big for it.
pub(super) fn gulp(seed: u64) -> Vec<f64> {
    let mut x = slur(300.0, 118.0, 0.12, 0.006);
    add(&mut x, &slur(128.0, 265.0, 0.13, 0.01), 0.14, 0.85);
    let wet = synth::bp(&synth::noise(seed, x.len()), 350.0, 1500.0, 2);
    let mut x = made(x.len(), |_, i| x[i] + 0.7 * wet[i] * x[i].abs());
    // what it swallowed is silver
    add(&mut x, &cup(seed + 1), 0.05, 0.12);
    trimmed(x, 0.002, 0.3)
}

/// One hiccup, with a cup inside.
pub(super) fn hiccup(seed: u64) -> Vec<f64> {
    let n = len(0.09);
    let mut ph = 0.0;
    let mut x = made(n, |t, i| {
        let u = i as f64 / n as f64;
        ph += (230.0 + 420.0 * ease(u / 0.7)) / SRF;
        let voice: f64 = (1..=6)
            .map(|k| dmath::sin(TAU * f64::from(k) * ph) / f64::from(k))
            .sum();
        // the throat shuts on it: it stops dead
        voice * ease(t / 0.008) * ease((1.0 - u) / 0.06)
    });
    add(&mut x, &cup(seed), 0.075, 0.30);
    trimmed(x, 0.001, 0.4)
}

// ------------------------------------------------------------------------------- the players it brings along

/// A string of the basses, plucked: `m` MIDI, ringing `secs`.
pub(super) fn pizz(m: f64, secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let f = synth::mtof(m);
    let thumb = synth::bp(&synth::noise(seed, n), 200.0, 1400.0, 2);
    let x = made(n, |t, i| {
        let string: f64 = (1..=14)
            .map(f64::from)
            .take_while(|k| k * f < 5000.0)
            .map(|k| dmath::sin(PI * k / 5.5) / k * dmath::sin(TAU * k * f * t) * dmath::exp(-t * (3.0 + 2.1 * k)))
            .sum();
        string + 0.35 * thumb[i] * dmath::exp(-t / 0.007)
    });
    trimmed(x, 0.0015, 0.25 * secs)
}

/// A low church bell, `m` its note.
pub(super) fn bell(m: f64, seed: u64) -> Vec<f64> {
    let f = synth::mtof(m);
    let modes = [
        (0.5 * f, 1.5, 0.5),
        (f, 0.95, 0.75),
        (1.19 * f, 0.8, 0.6),
        (1.5 * f, 0.5, 0.35),
        (2.0 * f, 0.7, 0.9),
        (2.51 * f, 0.35, 0.35),
        (2.66 * f, 0.3, 0.25),
        (3.01 * f, 0.3, 0.3),
        (4.17 * f, 0.16, 0.2),
    ];
    struck(2.2, &modes, (0.25, 1200.0, 5000.0), seed)
}

/// A brush on a snare, `hard` 0 to 1.
pub(super) fn brush(hard: f64, seed: u64) -> Vec<f64> {
    let n = len(0.13);
    let noise = synth::noise(seed, n);
    let (wire, head) = (synth::bp(&noise, 1700.0, 8000.0, 2), synth::bp(&noise, 220.0, 700.0, 2));
    let x = made(n, |t, i| {
        (wire[i] + (0.3 + 0.7 * hard) * head[i])
            * ease(t / (0.010 - 0.007 * hard))
            * dmath::exp(-t / (0.022 + 0.014 * hard))
    });
    trimmed(x, 0.001, 0.03)
}

/// A drum of `f` Hz struck once.
pub(super) fn drum(f: f64, hard: f64, seed: u64) -> Vec<f64> {
    let n = len(0.45);
    let skin = synth::lp(&synth::noise(seed, n), 1600.0, 2);
    let mut ph = 0.0;
    let x = made(n, |t, i| {
        ph += f * (1.0 + 0.5 * hard * dmath::exp(-t / 0.03)) / SRF;
        dmath::sin(TAU * ph) * dmath::exp(-t / 0.13)
            + 0.3 * dmath::sin(TAU * 1.5 * ph) * dmath::exp(-t / 0.06)
            + (0.25 + 0.6 * hard) * skin[i] * dmath::exp(-t / 0.012)
    });
    trimmed(x, 0.0006, 0.1)
}

/// A roll on a kettle of note `m` for `secs`, from `from` to `to` loud (each 0 to 1).
pub(super) fn roll(m: f64, secs: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
    let f = synth::mtof(m);
    let mut x = vec![0.0; len(secs)];
    let one = {
        let n = len(0.5);
        let felt = synth::lp(&synth::noise(seed, n), 900.0, 2);
        made(n, |t, i| {
            dmath::sin(TAU * f * t) * dmath::exp(-t / 0.16)
                + 0.5 * dmath::sin(TAU * 1.5 * f * t) * dmath::exp(-t / 0.10)
                + 0.3 * dmath::sin(TAU * 1.98 * f * t) * dmath::exp(-t / 0.08)
                + 0.55 * felt[i] * dmath::exp(-t / 0.012)
        })
    };
    let (mut t, mut k) = (0.0, 0u64);
    while t < secs && k < 400 {
        let g = (from + (to - from) * t / secs) * (0.8 + 0.4 * rnd(seed, 2 * k));
        add(&mut x, &one, t, g);
        t += 0.058 * (0.85 + 0.3 * rnd(seed, 2 * k + 1));
        k += 1;
    }
    x.truncate(len(secs));
    trimmed(x, 0.004, 0.06)
}

/// Everybody at once on the notes `ms` for `secs`: brass, bright at the start.
pub(super) fn tutti(ms: &[f64], secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let mut x = vec![0.0; n];
    for (j, &m) in ms.iter().enumerate() {
        for (d, side) in [(-0.05, 0u64), (0.06, 1)] {
            let f = synth::mtof(m + d);
            let off = rnd(seed, 2 * j as u64 + side);
            for k in (1..=16).map(f64::from).take_while(|k| k * f < 6000.0) {
                let g = 1.0 / dmath::pow(k, 0.9);
                for (i, v) in x.iter_mut().enumerate() {
                    let t = i as f64 / SRF;
                    let shine = 0.05 + 0.13 * ease(t / 0.35);
                    *v += g * dmath::exp(-shine * (k - 1.0)) * dmath::sin(TAU * k * (f * t + off));
                }
            }
        }
    }
    let shaped = made(n, |t, i| {
        let u = i as f64 / n as f64;
        x[i] * ease(t / 0.012) * (0.72 + 0.28 * dmath::exp(-t / 0.12)) * ease((1.0 - u) / 0.18)
    });
    trimmed(shaped, 0.002, 0.05)
}

/// The band's own blow: its big drum, its snare, and a note `m` under them.
pub(super) fn blow(m: f64, hard: f64, seed: u64) -> Vec<f64> {
    let mut x = synth::kick(1.0, 0.30, 125.0, 47.0);
    add(&mut x, &synth::snare(0.16), 0.0, 0.35 + 0.35 * hard);
    add(&mut x, &pizz(m, 0.5, seed), 0.0, 0.6);
    trimmed(x, 0.0005, 0.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_noise_peaks_where_it_should_and_ends_in_silence() {
        let all: Vec<(&str, Vec<f64>)> = vec![
            ("slide", slide(0.4, 1)),
            ("clack", clack(0.8, 1)),
            ("soft key", soft_key(1)),
            ("jaws", jaws(0.0, 1)),
            ("big jaws", jaws(1.0, 1)),
            ("air", snap_air(1)),
            ("breath", breath(0.2, 1)),
            ("whip", whip(1)),
            ("swish", swish(0.1, 1)),
            ("squash", squash(1)),
            ("twang", twang(110.0, 1)),
            ("whir", whir(0.8, 1)),
            ("flop", flop(1)),
            ("husk", husk(0.3, 1)),
            ("crunch", crunch(1)),
            ("bonk", bonk(1)),
            ("thunder", thunder(1.0, 1)),
            ("bolt", bolt(1)),
            ("click", click(1)),
            ("cork", cork(1)),
            ("springs", springs(0.3, 1)),
            ("hiss", hiss(0.6, 1)),
            ("beams", beams(0.6, 220.0, 260.0, 1)),
            ("creep", creep(0.4, 1)),
            ("slab", slab(1)),
            ("burst", burst(1)),
            ("bounce", bounce(1)),
            ("rubble", rubble(1.0, 1)),
            ("cup", cup(1)),
            ("gulp", gulp(1)),
            ("hiccup", hiccup(1)),
            ("pizz", pizz(38.0, 0.5, 1)),
            ("bell", bell(47.0, 1)),
            ("brush", brush(0.5, 1)),
            ("drum", drum(90.0, 0.8, 1)),
            ("roll", roll(38.0, 0.8, 0.2, 1.0, 1)),
            ("tutti", tutti(&[38.0, 42.0, 45.0, 50.0], 0.5, 1)),
            ("blow", blow(38.0, 1.0, 1)),
        ];
        for (name, x) in &all {
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            assert!((0.5..=TOP + 1e-9).contains(&peak), "{name}: {peak}");
            assert!(x[0].abs() < 0.02 && x[x.len() - 1].abs() < 0.02, "{name}");
        }
        assert_ne!(clack(0.5, 1), clack(0.5, 2));
        assert_eq!(bolt(3), bolt(3));
    }
}

//! What the Herald's court needs besides its trumpets: a heavy roll of carpet, dust, gloves, ropes, a sword on glass, a pan, a
//! spring, boots, a crown of four hundredweight, and a king's slippers. All made here; every function gives mono samples at
//! [`SRF`] that start and end in silence and peak at 1, and the same call gives the same samples.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;
use bf_sound::synth;

fn count(secs: f64) -> usize {
    ((secs.clamp(0.005, 14.0) * SRF) as usize).max(64)
}

/// `x` with its highest peak at 1, its first `a` and its last `z` seconds faded.
fn trimmed(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let peak = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    let n = x.len();
    for (i, v) in x.iter_mut().enumerate() {
        let (from, left) = (i as f64 / SRF, (n - 1 - i) as f64 / SRF);
        *v *= (from / a).min(1.0) * (left / z).min(1.0) / peak;
    }
    x
}

/// Adds `y` times `g` into `x` from `at` seconds on (what does not fit is left out).
fn add(x: &mut [f64], y: &[f64], at: f64, g: f64) {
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

/// `secs` of noise between `lo` and `hi` Hz, as loud as `loud` says at each second.
fn air(secs: f64, lo: f64, hi: f64, seed: u64, loud: impl Fn(f64) -> f64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, count(secs)), lo, hi, 2);
    let y = x.iter().enumerate().map(|(i, v)| v * loud(i as f64 / SRF)).collect();
    trimmed(y, 0.0006, 0.008)
}

/// Something struck: its partials (Hz, weight, seconds to fall to a third), ringing for `secs`.
fn rung(secs: f64, partials: &[(f64, f64, f64)]) -> Vec<f64> {
    let mut x = vec![0.0; count(secs)];
    for &(f, g, fall) in partials.iter().filter(|p| p.0 < 0.42 * SRF) {
        for (i, v) in x.iter_mut().enumerate() {
            let t = i as f64 / SRF;
            *v += g * dmath::sin(TAU * f * t) * dmath::exp(-t / fall);
        }
    }
    trimmed(x, 0.0006, 0.15 * secs)
}

/// `x` pushed `k` times over a soft limit, so that what is low in it is heard on a phone too.
fn driven(mut x: Vec<f64>, k: f64) -> Vec<f64> {
    let peak = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    x.iter_mut()
        .for_each(|v| *v = k * *v / peak / (1.0 + k * v.abs() / peak));
    x
}

/// THUMP: a heavy roll of carpet falls on the floor. Felt and dust, and no pitch. `heft` 1 is the usual one.
pub(super) fn thump(heft: f64, seed: u64) -> Vec<f64> {
    let secs = 0.42 * heft;
    let mut x = driven(synth::thud(secs + 0.06, 118.0 / heft, 44.0 / heft, seed), 3.5);
    // the cloth: a flat, dull blow in two layers, the second a hair later
    for (at, g, lo, hi, fall) in [(0.0, 0.75, 130.0, 620.0, 0.045), (0.022, 0.45, 220.0, 1100.0, 0.03)] {
        let cloth = air(0.3 * heft, lo, hi, seed + 1 + (at * 1000.0) as u64, |t| {
            dmath::exp(-t / (fall * heft))
        });
        add(&mut x, &cloth, at, g);
    }
    // the dust it blows out
    let dust = air(secs, 900.0, 3600.0, seed + 5, |t| {
        (t / 0.02).min(1.0) * dmath::exp(-t / (0.09 * heft))
    });
    add(&mut x, &dust, 0.012, 0.16);
    trimmed(x, 0.0008, 0.04)
}

/// A glove slaps something heavy.
pub(super) fn slap(seed: u64) -> Vec<f64> {
    let mut x = air(0.2, 480.0, 3400.0, seed, |t| {
        dmath::exp(-t / 0.011) + 0.22 * dmath::exp(-t / 0.045)
    });
    add(&mut x, &synth::thud(0.16, 230.0, 96.0, seed + 1), 0.0, 0.8);
    trimmed(x, 0.0005, 0.02)
}

/// Something heavy and round rolls for `secs`, turning `turns` times a second, its loudness going from `a` to `b`.
pub(super) fn rumble(secs: f64, turns: f64, (a, b): (f64, f64), seed: u64) -> Vec<f64> {
    let n = count(secs);
    let low = synth::bp(&synth::noise(seed, n), 48.0, 210.0, 2);
    let mid = synth::bp(&synth::noise(seed + 1, n), 210.0, 760.0, 2);
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let u = t / secs.max(0.01);
            // (it is no perfect roll: its loose end slaps the floor once a turn)
            let turn = (turns * t).fract();
            let bump = dmath::exp(-turn / 0.14);
            (low[i] * (0.62 + 0.6 * bump) + mid[i] * (0.18 + 0.7 * bump)) * (a + (b - a) * u)
        })
        .collect();
    let fade = 0.05_f64.min(0.25 * secs);
    trimmed(driven(x, 1.6), fade, fade)
}

/// The roll bowls somebody over: fat and dull, and a flop of cloth on top of it.
pub(super) fn bowl(seed: u64) -> Vec<f64> {
    let mut x = driven(synth::thud(0.46, 185.0, 58.0, seed), 3.0);
    add(&mut x, &slap(seed + 1), 0.0, 0.55);
    add(&mut x, &flap(1.2, seed + 3), 0.035, 0.5);
    trimmed(x, 0.0008, 0.05)
}

/// Heavy cloth falls flat: two puffs.
pub(super) fn flap(size: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.3 * size)];
    for (j, (at, g)) in [(0.0, 0.7), (0.07, 1.0)].into_iter().enumerate() {
        let puff = air(0.2 * size, 150.0 / size, 1500.0 / size, seed + j as u64, |t| {
            (t / 0.008).min(1.0) * dmath::exp(-t / (0.03 * size))
        });
        add(&mut x, &puff, at * size, g);
    }
    trimmed(x, 0.002, 0.03)
}

/// The ropes of the ring give, and throw it back.
pub(super) fn twang(seed: u64) -> Vec<f64> {
    let n = count(0.55);
    let mut turn = 0.0;
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            turn += 104.0 * (1.0 + 0.16 * dmath::exp(-t / 0.05) + 0.035 * dmath::sin(TAU * 13.0 * t)) / SRF;
            let s = dmath::sin(TAU * turn);
            (s + 0.6 * dmath::sin(2.0 * TAU * turn) + 0.4 * dmath::sin(3.0 * TAU * turn)) * dmath::exp(-t / 0.13)
        })
        .collect();
    add(&mut x, &slap(seed), 0.0, 0.45);
    trimmed(x, 0.0008, 0.05)
}

/// A foot on a log that turns under it: hollow, wrapped in cloth. `high` from 0 to 1.
pub(super) fn patter(high: f64, seed: u64) -> Vec<f64> {
    let f = 300.0 + 190.0 * high;
    let mut x = rung(0.11, &[(f, 1.0, 0.02), (2.3 * f, 0.4, 0.011), (0.5 * f, 0.6, 0.026)]);
    add(
        &mut x,
        &air(0.06, 300.0, 1800.0, seed, |t| dmath::exp(-t / 0.007)),
        0.0,
        0.5,
    );
    trimmed(x, 0.0006, 0.02)
}

/// Cloth pulled taut for `secs`: thread after thread lets go, faster and faster.
pub(super) fn creak(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let mut raw = vec![0.0; n];
    let (mut at, mut j) = (0.0, 0usize);
    let dice = spread(seed, 4096);
    while at < secs {
        let u = at / secs;
        if let Some(v) = raw.get_mut((at * SRF) as usize) {
            *v = (0.4 + 0.6 * u) * (0.6 + 0.8 * dice[j % 4096]);
        }
        at += (0.017 - 0.0085 * u) * (0.7 + 0.6 * dice[(j + 1) % 4096]);
        j += 2;
    }
    let x = synth::bp(&raw, 420.0, 2300.0, 2);
    trimmed(x, 0.02, 0.015)
}

/// A whip of cloth: it is there before it cracks (`lead` seconds in).
pub(super) fn whip(lead: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(lead + 0.3)];
    add(
        &mut x,
        &synth::whoosh(lead.max(0.02), 500.0, 3800.0, true, seed),
        0.0,
        0.25,
    );
    let crack = air(0.24, 900.0, 7800.0, seed + 1, |t| {
        dmath::exp(-t / 0.0045) + 0.12 * dmath::exp(-t / 0.05)
    });
    add(&mut x, &crack, lead, 1.0);
    add(&mut x, &synth::thud(0.14, 260.0, 110.0, seed + 2), lead, 0.45);
    trimmed(x, 0.002, 0.03)
}

/// WHAP: a carpet beater on a dusty rug with somebody in it.
pub(super) fn whap(seed: u64) -> Vec<f64> {
    let mut x = air(0.34, 260.0, 2100.0, seed, |t| {
        dmath::exp(-t / 0.017) + 0.16 * dmath::exp(-t / 0.08)
    });
    add(&mut x, &synth::thud(0.24, 205.0, 82.0, seed + 1), 0.0, 0.85);
    let dust = air(0.3, 1600.0, 5200.0, seed + 2, |t| {
        (t / 0.03).min(1.0) * dmath::exp(-t / 0.07)
    });
    add(&mut x, &dust, 0.015, 0.2);
    trimmed(x, 0.0005, 0.05)
}

/// "Pfff": the breath goes past the lips and no note comes of it, `secs` long.
pub(super) fn pfff(secs: f64, seed: u64) -> Vec<f64> {
    let x = air(secs, 480.0, 5200.0, seed, |t| {
        let lips = 0.62 + 0.38 * dmath::sin(TAU * (31.0 - 16.0 * t / secs) * t);
        (t / 0.012).min(1.0) * dmath::exp(-t / (0.42 * secs)) * lips
    });
    trimmed(x, 0.004, 0.04)
}

/// A breath drawn in, `secs` long.
pub(super) fn breath(secs: f64, seed: u64) -> Vec<f64> {
    let x = air(secs, 900.0, 3800.0, seed, |t| {
        let u = (t / secs).min(1.0);
        dmath::sin(PI * dmath::pow(u, 1.4)).max(0.0)
    });
    trimmed(x, 0.01, 0.01)
}

/// A feather, or silk, brushes over something for `secs`.
pub(super) fn swish(secs: f64, seed: u64) -> Vec<f64> {
    let hairs = synth::lp(&synth::noise(seed + 1, count(secs)), 24.0, 2);
    let most = hairs.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let x = air(secs, 1800.0, 6800.0, seed, |t| {
        let i = ((t * SRF) as usize).min(hairs.len() - 1);
        let hump = dmath::sin(PI * (t / secs).min(1.0));
        hump * hump * (0.7 + 0.3 * hairs[i] / most)
    });
    trimmed(x, 0.01, 0.02)
}

/// *Ting*: a blade touches glass at `f` Hz, politely.
pub(super) fn ting(f: f64) -> Vec<f64> {
    let mut x = rung(
        1.1,
        &[
            (f, 1.0, 0.34),
            (1.003 * f, 0.35, 0.4),
            (2.71 * f, 0.38, 0.12),
            (5.15 * f, 0.2, 0.05),
        ],
    );
    // the blade itself sings on a little
    let blade = air(0.5, 5200.0, 9800.0, 77, |t| dmath::exp(-t / 0.05));
    add(&mut x, &blade, 0.0, 0.12);
    trimmed(x, 0.0005, 0.2)
}

/// A medal is pinned on: a small coin of a sound at `f` Hz.
pub(super) fn medal(f: f64) -> Vec<f64> {
    rung(0.4, &[(f, 1.0, 0.09), (1.51 * f, 0.6, 0.06), (2.94 * f, 0.3, 0.03)])
}

/// A sword that is too heavy groans for `secs`, one groan each `each` seconds.
pub(super) fn groan(secs: f64, each: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let rub = synth::noise(seed, n);
    let mut turn = 0.0;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let sway = dmath::sin(PI * t / each.max(0.05));
            turn += (58.0 + 26.0 * sway) * (1.0 + 0.02 * rub[i]) / SRF;
            (2.0 * turn.fract() - 1.0) * (0.25 + 0.75 * sway * sway)
        })
        .collect();
    // (iron: it rings where it is rubbed)
    let mut x = vec![0.0; n];
    for (lo, hi, g) in [(310.0, 380.0, 1.0), (720.0, 850.0, 0.8), (1480.0, 1750.0, 0.5)] {
        for (a, b) in x.iter_mut().zip(synth::bp(&raw, lo, hi, 2)) {
            *a += g * b;
        }
    }
    trimmed(x, 0.06, 0.02)
}

/// BONK, with the flat of the blade: a pan on a glass head, and the floor under both.
pub(super) fn bonk(seed: u64) -> Vec<f64> {
    let f = 356.0;
    let mut x = vec![0.0; count(1.0)];
    let pan = rung(
        1.0,
        &[
            (f, 1.0, 0.16),
            (1.52 * f, 0.8, 0.2),
            (2.08 * f, 0.7, 0.13),
            (2.77 * f, 0.55, 0.17),
            (3.91 * f, 0.4, 0.09),
            (5.6 * f, 0.3, 0.06),
        ],
    );
    add(&mut x, &pan, 0.0, 0.85);
    add(
        &mut x,
        &air(0.1, 1400.0, 7000.0, seed, |t| dmath::exp(-t / 0.004)),
        0.0,
        0.55,
    );
    add(&mut x, &driven(synth::thud(0.6, 170.0, 46.0, seed + 1), 3.0), 0.0, 0.95);
    trimmed(x, 0.0005, 0.2)
}

/// Boing: something flat is round again.
pub(super) fn boing(f: f64) -> Vec<f64> {
    let n = count(0.62);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let wobble = 0.34 * dmath::sin(TAU * (9.0 + 16.0 * t) * t) * dmath::exp(-t / 0.22);
            turn += f * (0.72 + 0.5 * (t / 0.1).min(1.0) + wobble) / SRF;
            let s = dmath::sin(TAU * turn);
            (s + 0.45 * dmath::sin(2.0 * TAU * turn) + 0.2 * dmath::sin(5.0 * TAU * turn)) * dmath::exp(-t / 0.17)
        })
        .collect();
    trimmed(x, 0.002, 0.05)
}

/// Clack: a visor falls shut.
pub(super) fn clack(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.26)];
    for (j, (at, g, f)) in [(0.0, 0.6, 1180.0), (0.05, 1.0, 830.0)].into_iter().enumerate() {
        let iron = rung(0.18, &[(f, 1.0, 0.028), (1.71 * f, 0.7, 0.02), (2.9 * f, 0.5, 0.012)]);
        add(&mut x, &iron, at, g);
        let click = air(0.05, 1500.0, 7000.0, seed + j as u64, |t| dmath::exp(-t / 0.003));
        add(&mut x, &click, at, 0.7 * g);
    }
    trimmed(x, 0.0005, 0.02)
}

/// Two guards stamp in: boots, and the snare they march to.
pub(super) fn stamp(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.4)];
    for (j, at) in [0.0, 0.013].into_iter().enumerate() {
        add(
            &mut x,
            &driven(synth::thud(0.2, 190.0, 74.0, seed + j as u64), 2.2),
            at,
            0.8,
        );
        let sole = air(0.06, 700.0, 3200.0, seed + 3 + j as u64, |t| dmath::exp(-t / 0.006));
        add(&mut x, &sole, at, 0.6);
    }
    let wires = air(0.3, 1700.0, 7600.0, seed + 7, |t| {
        dmath::exp(-t / 0.045) * (0.7 + 0.3 * dmath::sin(TAU * 92.0 * t))
    });
    add(&mut x, &wires, 0.004, 0.6);
    trimmed(x, 0.0005, 0.04)
}

/// Two pairs of heels click: attention.
pub(super) fn heels(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.16)];
    for (j, (at, f)) in [(0.0, 1240.0), (0.017, 1090.0)].into_iter().enumerate() {
        add(&mut x, &rung(0.09, &[(f, 1.0, 0.012), (2.2 * f, 0.6, 0.007)]), at, 0.9);
        add(
            &mut x,
            &air(0.03, 1500.0, 6000.0, seed + j as u64, |t| dmath::exp(-t / 0.002)),
            at,
            0.5,
        );
    }
    trimmed(x, 0.0004, 0.02)
}

/// One pair of gloves claps, too late.
pub(super) fn clap(seed: u64) -> Vec<f64> {
    let mut x = air(0.16, 620.0, 2900.0, seed, |t| {
        dmath::exp(-t / 0.009) + 0.2 * dmath::exp(-t / 0.035)
    });
    add(&mut x, &synth::thud(0.08, 310.0, 170.0, seed + 1), 0.0, 0.3);
    trimmed(x, 0.0005, 0.02)
}

/// Carpet slides over the floor for `secs`, pulled in by hand in `pulls` pulls.
pub(super) fn drag(secs: f64, pulls: f64, seed: u64) -> Vec<f64> {
    let x = air(secs, 210.0, 1500.0, seed, |t| {
        let u = (pulls * t / secs).fract();
        dmath::sin(PI * dmath::pow(u, 0.6)).max(0.0)
    });
    trimmed(x, 0.02, 0.03)
}

/// The great roll comes: the floor of the whole ring rumbles for `secs`, and drums with it, faster and louder.
pub(super) fn great_roll(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(secs)];
    let floor = rumble(secs, 4.2, (0.25, 1.0), seed);
    add(&mut x, &floor, 0.0, 1.0);
    let (mut at, mut j) = (0.0, 0u64);
    while at < secs - 0.03 {
        let u = at / secs;
        let stroke = synth::thud(0.16, 150.0 + 60.0 * u, 80.0, seed + 11 + j % 5);
        add(&mut x, &stroke, at, 0.14 + 0.62 * u * u);
        let wires = air(0.07, 1500.0, 6200.0, seed + 31 + j % 7, |t| dmath::exp(-t / 0.018));
        add(&mut x, &wires, at, 0.04 + 0.26 * u * u);
        at += 0.074 - 0.022 * u;
        j += 1;
    }
    trimmed(x, 0.05, 0.012)
}

/// Somebody between a great roll and the ropes: the floor, and what is left of the air.
pub(super) fn crush(seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(0.8)];
    add(&mut x, &driven(synth::thud(0.75, 130.0, 36.0, seed), 4.0), 0.0, 1.0);
    let crunch = air(0.3, 340.0, 2600.0, seed + 1, |t| {
        dmath::exp(-t / 0.05) * (0.6 + 0.4 * dmath::sin(TAU * 46.0 * t))
    });
    add(&mut x, &crunch, 0.0, 0.7);
    trimmed(x, 0.0008, 0.1)
}

/// CLANG: a bell of `heft` hundredweight whose note is `f` Hz, for `secs`.
pub(super) fn bell(f: f64, secs: f64, seed: u64) -> Vec<f64> {
    let long = 0.42 * secs;
    let mut x = rung(
        secs,
        &[
            // (hum, prime, tierce, quint, nominal: cast so that its tierce is a major one, or it would rub)
            (0.5 * f, 0.7, 1.5 * long),
            (f, 0.9, long),
            (1.0035 * f, 0.4, long),
            (1.5 * f, 0.4, 0.6 * long),
            (2.0 * f, 1.0, 0.6 * long),
            (3.0 * f, 0.55, 0.34 * long),
            (4.02 * f, 0.4, 0.24 * long),
            (5.43 * f, 0.3, 0.12 * long),
            (6.8 * f, 0.25, 0.07 * long),
        ],
    );
    add(
        &mut x,
        &air(0.12, 900.0, 6800.0, seed, |t| dmath::exp(-t / 0.006)),
        0.0,
        0.7,
    );
    add(&mut x, &driven(synth::thud(0.7, 120.0, 40.0, seed + 1), 3.0), 0.0, 0.6);
    trimmed(x, 0.0005, 0.3 * secs)
}

/// A crown on its edge goes over the floor like a cogwheel for `secs`, `turns` of its points a second.
pub(super) fn wheel(secs: f64, turns: f64, seed: u64) -> Vec<f64> {
    let mut x = rumble(secs, 0.25 * turns, (0.8, 1.0), seed);
    x.iter_mut().for_each(|v| *v *= 0.5);
    let point = rung(
        0.2,
        &[
            (520.0, 1.0, 0.05),
            (873.0, 0.8, 0.04),
            (1410.0, 0.6, 0.03),
            (2240.0, 0.4, 0.02),
        ],
    );
    let dice = spread(seed + 3, 512);
    let mut j = 0usize;
    while (j as f64) / turns < secs - 0.05 {
        let g = 0.4 + 0.5 * dice[j % 512];
        add(&mut x, &point, j as f64 / turns, g);
        j += 1;
    }
    trimmed(x, 0.04, 0.03)
}

/// It falls flat and comes to rest, as a coin does: faster and faster, and still.
pub(super) fn settles(size: f64, seed: u64) -> Vec<f64> {
    let secs = 0.85 * size;
    let mut x = vec![0.0; count(secs + 0.25)];
    let (mut at, mut gap, mut g, mut j) = (0.0, 0.15 * size, 1.0, 0u64);
    while at < secs && gap > 0.012 {
        let f = (430.0 + 60.0 * (j % 2) as f64) / size;
        let iron = rung(0.24, &[(f, 1.0, 0.07), (1.68 * f, 0.8, 0.05), (2.73 * f, 0.6, 0.035)]);
        add(&mut x, &iron, at, g);
        let click = air(0.04, 1200.0, 6000.0, seed + j % 5, |t| dmath::exp(-t / 0.003));
        add(&mut x, &click, at, 0.6 * g);
        at += gap;
        gap *= 0.82;
        g *= 0.86;
        j += 1;
    }
    trimmed(x, 0.0006, 0.06)
}

/// Tick: that is where it will be.
pub(super) fn tick() -> Vec<f64> {
    rung(0.07, &[(1900.0, 1.0, 0.008), (3150.0, 0.7, 0.005), (880.0, 0.4, 0.012)])
}

/// Confetti in the light: `n` very small bells in `secs`, on the notes `f` (Hz).
pub(super) fn sparkle(secs: f64, n: usize, f: &[f64], seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(secs + 0.4)];
    let (when, which) = (spread(seed, n), spread(seed + 1, n));
    for j in 0..n {
        let Some(f) = f.get(((which[j] * f.len() as f64) as usize).min(f.len().saturating_sub(1))) else {
            break;
        };
        add(
            &mut x,
            &rung(0.35, &[(*f, 1.0, 0.07), (2.76 * f, 0.25, 0.02)]),
            secs * when[j],
            0.5,
        );
    }
    trimmed(x, 0.002, 0.05)
}

/// A step of a very small king: his slippers squeak. `left` foot or right.
pub(super) fn squeak(left: bool, seed: u64) -> Vec<f64> {
    let secs = 0.075;
    let (a, b) = if left { (1450.0, 2050.0) } else { (1620.0, 2280.0) };
    let n = count(secs);
    let mut turn = 0.0;
    let mut x: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            turn += (a + (b - a) * u * u) / SRF;
            let s = dmath::sin(TAU * turn);
            (s + 0.25 * s * s * s) * dmath::sin(PI * u).max(0.0)
        })
        .collect();
    add(
        &mut x,
        &air(0.03, 700.0, 2400.0, seed, |t| dmath::exp(-t / 0.004)),
        0.0,
        0.5,
    );
    trimmed(x, 0.003, 0.008)
}

/// A crown much too big drops over somebody: hollow.
pub(super) fn clank(size: f64, seed: u64) -> Vec<f64> {
    let f = 392.0 / size;
    let mut x = rung(
        0.7 * size,
        &[
            (f, 1.0, 0.12 * size),
            (1.46 * f, 0.7, 0.14 * size),
            (2.31 * f, 0.6, 0.08 * size),
            (3.67 * f, 0.4, 0.05 * size),
        ],
    );
    add(
        &mut x,
        &air(0.05, 1000.0, 5200.0, seed, |t| dmath::exp(-t / 0.004)),
        0.0,
        0.5,
    );
    add(&mut x, &synth::thud(0.14, 210.0, 110.0, seed + 1), 0.0, 0.5);
    trimmed(x, 0.0006, 0.06)
}

/// The step of a crown with two feet under it: the same slipper, inside a bucket.
pub(super) fn bucket(left: bool, seed: u64) -> Vec<f64> {
    let f = if left { 610.0 } else { 545.0 };
    let mut x = rung(0.16, &[(f, 1.0, 0.035), (1.63 * f, 0.6, 0.025), (2.8 * f, 0.3, 0.014)]);
    let inside = synth::lp(&squeak(left, seed), 1500.0, 2);
    add(&mut x, &inside, 0.0, 1.6);
    trimmed(x, 0.001, 0.02)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sound is there, at its level, and starts and ends without a click.
    #[test]
    fn they_sound_and_do_not_click() {
        for (name, x) in [
            ("thump", thump(1.0, 5)),
            ("small thump", thump(0.55, 5)),
            ("slap", slap(5)),
            ("rumble", rumble(0.5, 6.0, (0.4, 1.0), 5)),
            ("short rumble", rumble(0.06, 6.0, (0.4, 1.0), 5)),
            ("bowl", bowl(5)),
            ("flap", flap(1.0, 5)),
            ("twang", twang(5)),
            ("patter", patter(0.5, 5)),
            ("creak", creak(0.4, 5)),
            ("whip", whip(0.12, 5)),
            ("whap", whap(5)),
            ("pfff", pfff(0.4, 5)),
            ("breath", breath(0.25, 5)),
            ("swish", swish(0.3, 5)),
            ("ting", ting(1760.0)),
            ("medal", medal(2100.0)),
            ("groan", groan(0.8, 0.43, 5)),
            ("bonk", bonk(5)),
            ("boing", boing(220.0)),
            ("clack", clack(5)),
            ("stamp", stamp(5)),
            ("heels", heels(5)),
            ("clap", clap(5)),
            ("drag", drag(0.8, 3.0, 5)),
            ("great roll", great_roll(1.3, 5)),
            ("crush", crush(5)),
            ("bell", bell(146.8, 3.0, 5)),
            ("wheel", wheel(0.9, 9.0, 5)),
            ("settles", settles(1.0, 5)),
            ("tick", tick()),
            ("sparkle", sparkle(0.8, 14, &[2100.0, 2600.0], 5)),
            ("squeak", squeak(true, 5)),
            ("clank", clank(1.0, 5)),
            ("bucket", bucket(false, 5)),
        ] {
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(peak <= 1.0 + 1e-9 && peak > 0.5, "{name}: {peak}");
            assert!(x[0].abs() < 0.03, "{name} starts at {}", x[0]);
            let end = x[x.len() - 24..].iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(end < 0.05, "{name} ends at {end}");
        }
    }
}

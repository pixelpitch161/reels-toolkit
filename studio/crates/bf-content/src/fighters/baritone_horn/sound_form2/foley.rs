//! The bullring's things: valves for castanets, a cape and its hem, hooves, ropes and an iron post, a cow's bell, a red fence
//! and a hammer, the canvas of the ring, a music box, and a real bull. Each peaks at 1; the callers say how loud. What rings at a
//! note is asked for that note, so the ring is in tune with the tune.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

use super::tools::{
    Word, air, boom, bubble, click, dice, driven, ease, edges, full, lay, len, line, struck, sweep, throat,
};

/// A valve pressed home, for a castanet: the thock of its felt, the tick of its spring. The low one and the high one.
pub(super) fn castanet(high: bool, seed: u64) -> Vec<f64> {
    let f = if high { 1480.0 } else { 1170.0 };
    let shell = [(1.0, 0.011, 1.0), (1.62, 0.008, 0.6), (2.75, 0.004, 0.35)];
    let mut x = struck(f, 0.07, &shell);
    lay(&mut x, &struck(3150.0, 0.03, &[(1.0, 0.004, 1.0)]), 0.0, 0.22);
    lay(&mut x, &click(900.0, 4200.0, 0.0015, seed), 0.0, 0.3);
    // (two shells: they touch twice)
    lay(&mut x, &struck(f * 1.06, 0.04, &shell), 0.009, 0.3);
    full(x)
}

/// A roll of them: `n` over `secs`, the last one the loudest.
pub(super) fn castanets(n: usize, secs: f64, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    for j in 0..n {
        let u = j as f64 / (n.max(2) - 1) as f64;
        lay(
            &mut x,
            &castanet(j % 2 == 1, seed + j as u64),
            secs * u,
            0.45 + 0.55 * u * u,
        );
    }
    full(x)
}

/// Lips flapping in a tube: a raspberry of `secs`, slower and slower, with a last flap or two after it.
pub(super) fn raspberry(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs + 0.1)];
    let size = dice(seed, 64);
    let (mut t, mut j) = (0.0, 0);
    while t < secs && j < size.len() {
        let u = t / secs;
        let s = size[j];
        let mut flap = struck(
            205.0 + 60.0 * s,
            0.05,
            &[(1.0, 0.009, 1.0), (1.8, 0.007, 0.7), (3.1, 0.005, 0.5)],
        );
        lay(&mut flap, &click(260.0, 1900.0, 0.004, seed + j as u64), 0.0, 0.8);
        lay(&mut x, &flap, t, (0.7 + 0.3 * s) * ease(u / 0.08) * (1.0 - 0.45 * u));
        t += (0.85 + 0.3 * s) / line(&[(0.0, 44.0), (0.5, 38.0), (1.0, 21.0)], u);
        j += 1;
    }
    full(synth::bp(&x, 130.0, 3200.0, 2))
}

/// A little puff of air out of a bell.
pub(super) fn puff(seed: u64) -> Vec<f64> {
    air(0.17, 260.0, 1900.0, seed, |u| ease(u / 0.12) * (1.0 - u) * (1.0 - u))
}

/// A hoof drawn backward over canvas for `secs`: it catches, it drags, it throws some up behind it.
pub(super) fn scrape(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs + 0.09);
    let grit = dice(seed + 1, n / 110 + 1);
    let mut x: Vec<f64> = synth::bp(&synth::noise(seed, n), 480.0, 2600.0, 2)
        .iter()
        .enumerate()
        .map(|(j, v)| {
            let u = j as f64 / SRF / secs;
            let drag = if u < 1.0 {
                ease(u / 0.14) * (0.65 + 0.35 * u)
            } else {
                0.0
            };
            v * drag * (0.25 + 0.75 * grit[j / 110])
        })
        .collect();
    x = full(x);
    lay(&mut x, &boom(0.07, 150.0, 80.0, seed + 2), 0.0, 0.4);
    let dust = air(0.09, 1300.0, 4600.0, seed + 3, |u| (1.0 - u) * (1.0 - u));
    lay(&mut x, &dust, secs - 0.01, 0.45);
    full(x)
}

/// Two nostrils: a snort.
pub(super) fn snort(seed: u64) -> Vec<f64> {
    let one = |secs: f64, s: u64| {
        let x = air(secs, 220.0, 1500.0, s, |u| ease(u / 0.1) * (1.0 - u));
        let flap = |(j, v): (usize, &f64)| v * (0.55 + 0.45 * dmath::sin(TAU * 31.0 * j as f64 / SRF));
        full(x.iter().enumerate().map(flap).collect())
    };
    let mut x = one(0.1, seed);
    lay(&mut x, &one(0.2, seed + 1), 0.085, 1.0);
    full(x)
}

/// A hoof of the enemy's: half a coconut on boards.
pub(super) fn hoof(high: bool, seed: u64) -> Vec<f64> {
    let f = if high { 745.0 } else { 590.0 };
    let mut x = struck(f, 0.1, &[(1.0, 0.017, 1.0), (1.93, 0.008, 0.4), (3.2, 0.004, 0.2)]);
    lay(&mut x, &boom(0.06, 190.0, 110.0, seed), 0.0, 0.16);
    lay(&mut x, &click(700.0, 3000.0, 0.002, seed + 1), 0.0, 0.25);
    full(x)
}

/// A hoof of the bull's, with half a ton on it.
pub(super) fn bull_hoof(seed: u64) -> Vec<f64> {
    let mut x = boom(0.22, 105.0, 44.0, seed);
    lay(
        &mut x,
        &struck(310.0, 0.09, &[(1.0, 0.014, 1.0), (1.8, 0.008, 0.5)]),
        0.0,
        0.45,
    );
    lay(&mut x, &click(250.0, 1700.0, 0.01, seed + 1), 0.0, 0.4);
    driven(x, 2.0)
}

/// The bull lands: the first two thumps of its way in, and the third, with everything it has (`big`).
pub(super) fn landing(big: bool, seed: u64) -> Vec<f64> {
    let mut x = boom(if big { 0.45 } else { 0.28 }, 92.0, 34.0, seed);
    lay(&mut x, &boom(0.12, 240.0, 95.0, seed + 1), 0.0, 0.7);
    if big {
        // (and the ring's boards after it)
        for (at, f, g) in [(0.07, 210.0, 0.35), (0.12, 265.0, 0.25), (0.19, 190.0, 0.16)] {
            lay(&mut x, &struck(f, 0.09, &[(1.0, 0.018, 1.0), (2.3, 0.008, 0.4)]), at, g);
        }
    }
    driven(x, 2.5)
}

/// A cape shaken once.
pub(super) fn flap(seed: u64) -> Vec<f64> {
    let mut x = air(0.19, 140.0, 1050.0, seed, |u| ease(u / 0.35) * ease((1.0 - u) / 0.6));
    lay(&mut x, &click(500.0, 2200.0, 0.005, seed + 1), 0.07, 0.4);
    full(x)
}

/// Head first into a big cloth.
pub(super) fn into_cloth(seed: u64) -> Vec<f64> {
    let mut x = air(0.32, 90.0, 720.0, seed, |u| ease(u / 0.03) * dmath::exp(-u / 0.24));
    lay(&mut x, &boom(0.14, 150.0, 70.0, seed + 1), 0.0, 0.6);
    full(x)
}

/// Its hem cracks like a wet towel; what comes back from the stands is a hair late.
pub(super) fn crack(seed: u64) -> Vec<f64> {
    let mut x = click(1000.0, 5600.0, 0.004, seed);
    lay(&mut x, &click(420.0, 2600.0, 0.011, seed + 1), 0.0, 0.9);
    lay(
        &mut x,
        &struck(610.0, 0.05, &[(1.0, 0.007, 1.0), (1.7, 0.004, 0.6)]),
        0.0,
        0.4,
    );
    lay(&mut x, &click(500.0, 2400.0, 0.02, seed + 3), 0.041, 0.24);
    driven(x, 2.0)
}

/// A rope as thick as an arm, run into: it takes the note `m`, sagging and snapping back.
pub(super) fn rope(m: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    let f = synth::mtof(m);
    let mut turn = 0.0;
    let one = |j: usize| {
        let t = j as f64 / SRF;
        let sway = 0.022 * dmath::sin(TAU * 7.5 * t) * dmath::exp(-t / 0.11);
        turn += f * (1.0 + sway) / SRF;
        (1..=7)
            .map(|k| {
                let k = f64::from(k);
                let g = dmath::exp(-t * (1.0 + 0.6 * k) / (0.42 * secs)) / k;
                g * dmath::sin(TAU * turn * k * (1.0 + 0.0009 * k * k))
            })
            .sum::<f64>()
    };
    let mut x = full(edges((0..n).map(one).collect(), 0.001, 0.2 * secs));
    // (the turnbuckles)
    lay(
        &mut x,
        &struck(1240.0, 0.12, &[(1.0, 0.02, 1.0), (1.5, 0.012, 0.6)]),
        0.012,
        0.13,
    );
    full(x)
}

/// The iron post in the corner, struck by a hard head: DONG, at `m`.
pub(super) fn post(m: f64, secs: f64) -> Vec<f64> {
    let d = 0.3 * secs;
    let iron = [
        (0.5, 1.2 * d, 0.5),
        (1.0, d, 1.0),
        (1.004, 0.9 * d, 0.5),
        (2.0, 0.6 * d, 0.6),
        (2.76, 0.4 * d, 0.4),
        (4.1, 0.2 * d, 0.25),
        (5.4, 0.1 * d, 0.2),
    ];
    let mut x = struck(synth::mtof(m), secs, &iron);
    lay(&mut x, &click(500.0, 3600.0, 0.006, 77), 0.0, 0.5);
    full(x)
}

/// Two horns stuck in it, twanging like a ruler on a table's edge, round the note `m`.
pub(super) fn twang(m: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    let f = synth::mtof(m);
    let mut turn = 0.0;
    let one = |j: usize| {
        let t = j as f64 / SRF;
        // (it swings wide, then less and less, a little quicker)
        let sway = 2.6 * dmath::exp(-t / (0.35 * secs)) * dmath::sin(TAU * (11.0 + 3.0 * t / secs) * t);
        turn += f * dmath::pow(2.0, sway / 12.0) / SRF;
        let tone: f64 = (1..=8)
            .map(|k| {
                let k = f64::from(k);
                dmath::sin(TAU * turn * k) / dmath::pow(k, 1.1) * dmath::exp(-t * k / (1.4 * secs))
            })
            .sum();
        tone * dmath::exp(-t / (0.38 * secs))
    };
    full(edges((0..n).map(one).collect(), 0.002, 0.15 * secs))
}

/// The cow's bell at `m`: beaten tin, two notes that do not agree, and its clapper.
pub(super) fn cowbell(m: f64, hard: f64, seed: u64) -> Vec<f64> {
    let ring = 0.55 + 0.45 * hard;
    let tin = [
        (1.0, 0.105 * ring, 1.0),
        (1.483, 0.07 * ring, 0.62 * hard + 0.1),
        (2.37, 0.04 * ring, 0.36 * hard),
        (3.64, 0.018, 0.24 * hard),
        (5.2, 0.008, 0.2 * hard),
    ];
    let mut x = struck(synth::mtof(m), 0.42, &tin);
    lay(&mut x, &click(1200.0, 5200.0, 0.002, seed), 0.0, 0.3 * hard);
    // (the clapper falls back)
    lay(&mut x, &struck(synth::mtof(m), 0.16, &tin), 0.115, 0.16);
    full(x)
}

/// Two horns through a board: THUNK, no note at all, and the fence behind it rattles.
pub(super) fn thunk(seed: u64) -> Vec<f64> {
    let wood = [
        (1.0, 0.045, 1.0),
        (1.72, 0.03, 0.8),
        (2.9, 0.018, 0.5),
        (4.6, 0.009, 0.4),
    ];
    let mut x = struck(172.0, 0.3, &wood);
    lay(&mut x, &boom(0.26, 160.0, 52.0, seed), 0.0, 1.0);
    lay(&mut x, &click(380.0, 3000.0, 0.012, seed + 1), 0.0, 0.9);
    for (at, f, g) in [
        (0.062, 330.0, 0.28),
        (0.11, 410.0, 0.2),
        (0.152, 300.0, 0.15),
        (0.187, 380.0, 0.1),
    ] {
        lay(&mut x, &struck(f, 0.08, &[(1.0, 0.014, 1.0), (2.4, 0.007, 0.5)]), at, g);
    }
    driven(x, 3.0)
}

/// His little hammer on the tip of a horn, at `m`: tink.
pub(super) fn tink(m: f64, seed: u64) -> Vec<f64> {
    let mut x = struck(
        synth::mtof(m),
        0.3,
        &[(1.0, 0.055, 1.0), (2.76, 0.022, 0.4), (5.4, 0.008, 0.18)],
    );
    lay(&mut x, &click(1400.0, 5000.0, 0.0018, seed), 0.0, 0.35);
    lay(&mut x, &struck(240.0, 0.06, &[(1.0, 0.012, 1.0)]), 0.0, 0.25);
    full(x)
}

/// Wood that would rather not: it slips and sticks, `from` to `to` times a second.
pub(super) fn creak(secs: f64, from: f64, to: f64, f: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs + 0.05)];
    let mut t = 0.0;
    for s in dice(seed, (secs * from.max(to)) as usize + 8) {
        if t >= secs {
            break;
        }
        let u = t / secs;
        let slip = [(1.0, 0.008, 1.0), (1.83, 0.006, 0.7), (3.05, 0.004, 0.35)];
        lay(
            &mut x,
            &struck(f * (1.0 + 0.35 * u + 0.05 * s), 0.035, &slip),
            t,
            (0.45 + 0.35 * s) * (0.5 + 0.5 * u),
        );
        t += (0.85 + 0.3 * s) / (from + (to - from) * u);
    }
    full(x)
}

/// A plank goes: CRACK, and its splinters.
pub(super) fn snap(big: f64, seed: u64) -> Vec<f64> {
    let mut x = click(300.0, 4600.0, 0.006, seed);
    lay(&mut x, &click(260.0, 2600.0, 0.014, seed + 1), 0.011, 0.9);
    lay(
        &mut x,
        &struck(236.0, 0.18, &[(1.0, 0.03, 1.0), (1.9, 0.018, 0.7), (3.3, 0.01, 0.4)]),
        0.004,
        0.8 * big,
    );
    lay(&mut x, &boom(0.1, 260.0, 110.0, seed + 2), 0.0, 0.22 * big);
    let n = (9.0 * big) as usize;
    for (j, (when, tone)) in dice(seed + 3, n).into_iter().zip(dice(seed + 4, n)).enumerate() {
        let lo = 700.0 + 1500.0 * tone;
        lay(
            &mut x,
            &click(lo, 2.2 * lo, 0.003, seed + 5 + j as u64),
            0.02 + 0.13 * when,
            0.4 - 0.25 * when,
        );
    }
    driven(x, 2.5)
}

/// A plank for a propeller: its two ends go by `from` to `to` times a second.
pub(super) fn rotor(secs: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs)];
    let (mut t, mut j) = (0.0, 0);
    while t < secs && j < 200 {
        let u = t / secs;
        let rate = from + (to - from) * ease(u);
        let blade = air(0.85 / rate, 130.0 + 220.0 * u, 900.0 + 1500.0 * u, seed + j, |v| {
            ease(v / 0.4) * ease((1.0 - v) / 0.55)
        });
        lay(&mut x, &blade, t, 0.45 + 0.55 * u);
        t += 1.0 / rate;
        j += 1;
    }
    x.truncate(len(secs));
    full(edges(x, 0.02, 0.01))
}

/// A hollow thing lands on its head: BONK, at `m`.
pub(super) fn bonk(m: f64, seed: u64) -> Vec<f64> {
    let block = [
        (1.0, 0.085, 1.0),
        (1.51, 0.04, 0.45),
        (2.62, 0.02, 0.35),
        (4.2, 0.008, 0.25),
    ];
    let mut x = struck(synth::mtof(m), 0.4, &block);
    lay(&mut x, &boom(0.16, 230.0, 90.0, seed), 0.0, 0.3);
    lay(&mut x, &click(500.0, 2400.0, 0.004, seed + 1), 0.0, 0.4);
    driven(x, 1.6)
}

/// Things that fall over one after another: `n` knocks closing up over `secs` round `f` Hz, of tin or of wood.
pub(super) fn clatter(n: usize, secs: f64, f: f64, tin: bool, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    let of: &[(f64, f64, f64)] = if tin {
        &[
            (1.0, 0.045, 1.0),
            (1.51, 0.03, 0.7),
            (2.67, 0.02, 0.5),
            (4.3, 0.01, 0.3),
        ]
    } else {
        &[(1.0, 0.02, 1.0), (1.8, 0.012, 0.6), (3.1, 0.006, 0.3)]
    };
    for (j, s) in dice(seed, n).into_iter().enumerate() {
        let u = j as f64 / n.max(1) as f64;
        let one = struck(f * (0.8 + 0.5 * s), if tin { 0.2 } else { 0.1 }, of);
        lay(&mut x, &one, secs * dmath::pow(u, 0.62), 1.0 - 0.75 * u);
    }
    lay(&mut x, &boom(0.13, 170.0, 75.0, seed + 1), 0.0, 0.35);
    full(x)
}

/// Leaves and paper flowers.
pub(super) fn rustle(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let grain = dice(seed + 1, n / 260 + 1);
    let x = synth::bp(&synth::noise(seed, n), 1300.0, 4300.0, 2);
    let one = |(j, v): (usize, &f64)| {
        let u = j as f64 / n as f64;
        let g = grain[j / 260];
        v * g * g * ease(u / 0.2) * ease((1.0 - u) / 0.4)
    };
    full(x.iter().enumerate().map(one).collect())
}

/// A heart comes out of nowhere: a round little pop.
pub(super) fn heart(big: bool) -> Vec<f64> {
    if big {
        bubble(300.0, 720.0, 0.12)
    } else {
        bubble(480.0, 1150.0, 0.08)
    }
}

/// A tongue as long as an arm, from chin to brow: SLURP.
pub(super) fn slurp(secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let place = |t: f64| (t / secs).clamp(0.0, 1.0);
    // wet: the air breaks through in bubbles, quicker and quicker
    let mut turn = 0.0;
    let wind = synth::noise(seed, n);
    let src: Vec<f64> = (0..n)
        .map(|j| {
            let u = place(j as f64 / SRF);
            turn += (22.0 + 38.0 * u) / SRF;
            let gate = 0.5 - 0.5 * dmath::cos(TAU * turn);
            wind[j] * (0.12 + 0.88 * gate * gate) * ease(u / 0.12) * (0.55 + 0.45 * u)
        })
        .collect();
    let up = |t: f64| 330.0 * dmath::pow(7.2, place(t));
    let mut x = full(sweep(&src, 7.0, up));
    lay(&mut x, &full(sweep(&src, 9.0, |t| 2.3 * up(t))), 0.0, 0.45);
    for (j, s) in dice(seed + 2, 9).into_iter().enumerate() {
        let u = (j as f64 + 0.6 * s) / 9.0;
        let f = 380.0 * dmath::pow(4.6, u);
        lay(&mut x, &bubble(f, 1.7 * f, 0.03), secs * u, 0.3);
    }
    // and it lets go
    lay(&mut x, &bubble(520.0, 1500.0, 0.05), secs - 0.02, 0.9);
    full(x)
}

/// Half a ton sits down: WHUMP, and the air goes out of what is under it.
pub(super) fn whump(seed: u64) -> Vec<f64> {
    let mut x = boom(0.6, 74.0, 29.0, seed);
    lay(&mut x, &boom(0.2, 210.0, 70.0, seed + 1), 0.0, 0.9);
    lay(&mut x, &into_cloth(seed + 2), 0.0, 0.6);
    let mut x = driven(x, 3.0);
    let wind = air(0.62, 180.0, 2600.0, seed + 3, |u| {
        ease(u / 0.08) * dmath::pow(1.0 - u, 1.4)
    });
    let out = sweep(&wind, 2.0, |t| 1500.0 * dmath::exp(-t / 0.35) + 330.0);
    lay(&mut x, &full(out), 0.10, 0.34);
    full(x)
}

/// The bull says something: its mouth shut, then wide, then shut; the pitch climbs into it and sinks out of it.
pub(super) fn moo(m: f64, secs: f64, seed: u64) -> Vec<f64> {
    let f = synth::mtof(m);
    throat(
        &Word {
            secs,
            hz: &[(0.0, 0.84 * f), (0.22, f), (0.62, 1.02 * f), (1.0, 0.72 * f)],
            mouth: &[
                (0.0, [230.0, 780.0, 2100.0]),
                (0.16, [260.0, 800.0, 2100.0]),
                (0.42, [470.0, 860.0, 2250.0]),
                (0.75, [400.0, 780.0, 2200.0]),
                (1.0, [270.0, 700.0, 2100.0]),
            ],
            loud: &[
                (0.0, 0.0),
                (0.08, 0.35),
                (0.2, 0.5),
                (0.42, 1.0),
                (0.7, 0.85),
                (1.0, 0.0),
            ],
            breath: 0.5,
            rough: 0.035,
            top: 1500.0,
        },
        seed,
    )
}

/// A tine of a music box at `m`, stopped after `secs` by its damper.
pub(super) fn tine(m: f64, secs: f64) -> Vec<f64> {
    let f = synth::mtof(m);
    let comb = [
        (1.0, 0.42, 1.0),
        (1.0025, 0.36, 0.35),
        (6.27, 0.035, 0.22),
        (17.5, 0.006, 0.06),
    ];
    let mut x = struck(f, (secs + 0.02).min(2.6), &comb);
    lay(&mut x, &struck(1900.0, 0.02, &[(1.0, 0.003, 1.0)]), 0.0, 0.1);
    lay(&mut x, &struck(290.0, 0.05, &[(1.0, 0.012, 1.0)]), 0.0, 0.1);
    super::tools::upto(full(x), secs, 0.03)
}

/// Its spring wound up: `n` clicks of a pawl over `secs`.
pub(super) fn winding(n: usize, secs: f64, seed: u64) -> Vec<f64> {
    let mut x = Vec::new();
    for j in 0..n {
        let one = struck(
            1750.0 + 60.0 * (j % 3) as f64,
            0.04,
            &[(1.0, 0.005, 1.0), (1.7, 0.003, 0.5)],
        );
        lay(
            &mut x,
            &one,
            secs * j as f64 / n.max(1) as f64,
            0.8 + 0.2 * (j % 2) as f64,
        );
    }
    lay(&mut x, &click(1500.0, 4000.0, 0.002, seed), 0.0, 0.2);
    full(x)
}

/// The canvas comes off its boards: pins that jump one after another, a long tear under them, and the boards.
pub(super) fn pins(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = boom(0.2, 170.0, 60.0, seed);
    let tear = air(secs, 240.0, 1700.0, seed + 1, |u| ease(u / 0.05) * (1.0 - 0.7 * u));
    lay(&mut x, &tear, 0.0, 0.8);
    for (j, s) in dice(seed + 2, 11).into_iter().enumerate() {
        let u = j as f64 / 11.0;
        let mut pin = click(900.0, 3800.0, 0.003, seed + 3 + j as u64);
        lay(
            &mut pin,
            &struck(1300.0 + 900.0 * s, 0.09, &[(1.0, 0.016, 1.0), (2.2, 0.008, 0.4)]),
            0.0,
            0.5,
        );
        lay(&mut x, &pin, 0.95 * secs * dmath::pow(u, 0.8), 0.75 - 0.35 * u);
    }
    driven(x, 1.8)
}

/// A sheet as big as the ring in the air: it billows, slower and slower.
pub(super) fn sail(secs: f64, seed: u64) -> Vec<f64> {
    let mut turn = 0.0;
    let x = synth::bp(&synth::noise(seed, len(secs)), 70.0, 620.0, 2);
    let n = x.len() as f64;
    let one = |(j, v): (usize, &f64)| {
        let u = j as f64 / n;
        turn += (9.0 - 4.5 * u) / SRF;
        v * (0.35 + 0.65 * dmath::pow(0.5 - 0.5 * dmath::cos(TAU * turn), 1.5)) * ease(u / 0.25) * ease((1.0 - u) / 0.3)
    };
    full(x.iter().enumerate().map(one).collect())
}

/// It comes down on somebody.
pub(super) fn flump(seed: u64) -> Vec<f64> {
    let mut x = air(0.5, 60.0, 560.0, seed, |u| ease(u / 0.04) * dmath::exp(-u / 0.28));
    lay(&mut x, &boom(0.3, 100.0, 42.0, seed + 1), 0.0, 0.8);
    lay(
        &mut x,
        &air(0.35, 500.0, 2000.0, seed + 2, |u| (1.0 - u) * (1.0 - u)),
        0.02,
        0.18,
    );
    full(x)
}

/// Somebody runs under it for `secs`, quicker and quicker.
pub(super) fn under(secs: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; len(secs)];
    let (mut t, mut j) = (0.02, 0u64);
    while t < secs && j < 40 {
        let u = t / secs;
        lay(&mut x, &boom(0.09, 170.0, 80.0, seed + j), t, 0.6 + 0.4 * u);
        t += 0.135 - 0.06 * u;
        j += 1;
    }
    let rub = air(secs, 150.0, 900.0, seed + 50, |u| 0.4 + 0.6 * u);
    lay(&mut x, &rub, 0.0, 0.3);
    full(synth::lp(&x, 900.0, 2))
}

/// A cloth whirled round, `from` to `to` turns a second, rising from `lo` to `hi` Hz.
pub(super) fn whirl(secs: f64, turns: (f64, f64), hz: (f64, f64), seed: u64) -> Vec<f64> {
    let wind = synth::noise(seed, len(secs));
    let mut turn = 0.0;
    let n = wind.len() as f64;
    let src: Vec<f64> = wind
        .iter()
        .enumerate()
        .map(|(j, v)| {
            let u = j as f64 / n;
            turn += (turns.0 + (turns.1 - turns.0) * u) / SRF;
            v * (0.3 + 0.7 * dmath::pow(0.5 - 0.5 * dmath::cos(TAU * turn), 1.3)) * (0.4 + 0.6 * u)
        })
        .collect();
    let x = sweep(&src, 1.6, |t| hz.0 * dmath::pow(hz.1 / hz.0, (t / secs).min(1.0)));
    full(edges(x, 0.03, 0.02))
}

/// Something heavy goes by, or up, or down: air that slides from `f0` to `f1` Hz.
pub(super) fn fly(secs: f64, f0: f64, f1: f64, seed: u64) -> Vec<f64> {
    let wind = synth::noise(seed, len(secs));
    let x = sweep(&wind, 2.2, |t| f0 * dmath::pow(f1 / f0, (t / secs).min(1.0)));
    let n = x.len() as f64;
    let one = |(j, v): (usize, &f64)| {
        let u = j as f64 / n;
        v * ease(u / 0.5) * ease((1.0 - u) / 0.12)
    };
    full(x.iter().enumerate().map(one).collect())
}

/// Petals as big as sails shut like a fist.
pub(super) fn fist(seed: u64) -> Vec<f64> {
    let mut x = into_cloth(seed);
    lay(&mut x, &click(300.0, 2400.0, 0.012, seed + 3), 0.0, 0.8);
    lay(&mut x, &boom(0.22, 130.0, 48.0, seed + 4), 0.0, 0.9);
    driven(x, 2.0)
}

/// And spit it out: ptoo.
pub(super) fn spit(seed: u64) -> Vec<f64> {
    let mut x = bubble(260.0, 1050.0, 0.07);
    lay(&mut x, &puff(seed), 0.02, 0.6);
    full(x)
}

/// One glove on another.
pub(super) fn clap(seed: u64) -> Vec<f64> {
    let mut x = click(380.0, 1900.0, 0.011, seed);
    lay(&mut x, &boom(0.06, 240.0, 130.0, seed + 1), 0.0, 0.5);
    full(x)
}

/// Into the ropes, or onto the floor, with all it weighs.
pub(super) fn blow(big: f64, seed: u64) -> Vec<f64> {
    let mut x = boom(0.2 + 0.2 * big, 130.0, 44.0, seed);
    lay(&mut x, &click(220.0, 1500.0, 0.014, seed + 1), 0.0, 0.7);
    lay(&mut x, &boom(0.1, 330.0, 140.0, seed + 2), 0.0, 0.6);
    driven(x, 2.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything here, once.
    fn all() -> Vec<(&'static str, Vec<f64>)> {
        vec![
            ("castanet", castanet(true, 1)),
            ("castanets", castanets(7, 0.4, 1)),
            ("raspberry", raspberry(0.22, 1)),
            ("puff", puff(1)),
            ("scrape", scrape(0.2, 1)),
            ("snort", snort(1)),
            ("hoof", hoof(false, 1)),
            ("bull's hoof", bull_hoof(1)),
            ("landing", landing(true, 1)),
            ("flap", flap(1)),
            ("into cloth", into_cloth(1)),
            ("crack", crack(1)),
            ("rope", rope(52.0, 0.9)),
            ("post", post(65.0, 2.0)),
            ("twang", twang(53.0, 0.8)),
            ("cowbell", cowbell(72.0, 1.0, 1)),
            ("thunk", thunk(1)),
            ("tink", tink(84.0, 1)),
            ("creak", creak(0.2, 40.0, 90.0, 300.0, 1)),
            ("snap", snap(1.0, 1)),
            ("rotor", rotor(0.43, 8.0, 24.0, 1)),
            ("bonk", bonk(65.0, 1)),
            ("tin", clatter(7, 0.5, 900.0, true, 1)),
            ("wood", clatter(3, 0.2, 340.0, false, 1)),
            ("rustle", rustle(0.3, 1)),
            ("heart", heart(true)),
            ("slurp", slurp(0.4, 1)),
            ("whump", whump(1)),
            ("moo", moo(48.0, 0.9, 1)),
            ("tine", tine(84.0, 0.4)),
            ("winding", winding(6, 0.3, 1)),
            ("pins", pins(0.4, 1)),
            ("sail", sail(0.5, 1)),
            ("flump", flump(1)),
            ("under", under(0.4, 1)),
            ("whirl", whirl(0.5, (4.0, 14.0), (300.0, 1500.0), 1)),
            ("fly", fly(0.2, 300.0, 1200.0, 1)),
            ("fist", fist(1)),
            ("spit", spit(1)),
            ("clap", clap(1)),
            ("blow", blow(1.0, 1)),
        ]
    }

    /// No thing here is a click where it should begin or end, each peaks at 1, and none is a hiss (the horn's own place is the
    /// middle: nothing has most of itself over 5 kHz).
    #[test]
    fn everything_begins_and_ends_at_nothing() {
        for (what, x) in all() {
            let peak = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(
                (peak - 1.0).abs() < 1e-9 && x.iter().all(|v| v.is_finite()),
                "{what}: {peak}"
            );
            assert!(x[0].abs() < 0.12, "{what} begins at {}", x[0]);
            assert!(x[x.len() - 1].abs() < 0.03, "{what} ends at {}", x[x.len() - 1]);
            let of = |y: &[f64]| y.iter().map(|v| v * v).sum::<f64>();
            assert!(of(&synth::hp(&x, 5000.0, 2)) < 0.3 * of(&x), "{what} hisses");
        }
    }

    /// What is asked for a note rings at it.
    #[test]
    fn what_rings_rings_at_its_note() {
        for (what, x) in [
            ("post", post(65.0, 2.0)),
            ("cowbell", cowbell(65.0, 1.0, 1)),
            ("bonk", bonk(65.0, 1)),
            ("tine", tine(65.0, 0.6)),
            ("rope", rope(65.0, 0.9)),
        ] {
            let at = |f: f64| {
                let (mut a, mut b) = (0.0, 0.0);
                for (j, v) in x.iter().enumerate().skip(480).take(9600) {
                    a += v * dmath::sin(TAU * f * j as f64 / SRF);
                    b += v * dmath::cos(TAU * f * j as f64 / SRF);
                }
                a * a + b * b
            };
            let f = synth::mtof(65.0);
            assert!(at(f) > 8.0 * at(f * 1.06) && at(f) > 8.0 * at(f / 1.06), "{what}");
        }
    }
}

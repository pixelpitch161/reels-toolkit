//! What the party needs besides the bars: a wool mallet as big as a ball on glass, paper cones that buzz, a post that goes
//! BOING, sweets, slippers, a camera, a handbag, a rope over a beam, and a star as big as the ring. All made here; every
//! function gives mono samples at [`SRF`] that start and end in silence and peak at 1, and the same call gives the same
//! samples. Nothing in it is a voice.

use bf_core::dmath::{self, TAU};
use bf_sound::SRF;
use bf_sound::synth;

mod camera;
mod star;

pub(super) use self::camera::whirr;
pub(super) use self::star::{bowl, descent, swing, tik};

fn count(secs: f64) -> usize {
    ((secs.clamp(0.005, 12.0) * SRF) as usize).max(64)
}

/// `n` samples of `f`, which is given the time in seconds.
fn over(n: usize, f: impl FnMut(f64) -> f64) -> Vec<f64> {
    let mut f = f;
    (0..n).map(|i| f(i as f64 / SRF)).collect()
}

/// `x` with its highest peak at 1, its first `a` and its last `z` seconds faded.
fn trimmed(mut x: Vec<f64>, a: f64, z: f64) -> Vec<f64> {
    let n = x.len();
    for (i, v) in x.iter_mut().enumerate() {
        let (from, left) = (i as f64 / SRF, (n - 1 - i) as f64 / SRF);
        *v *= (from / a).min(1.0) * (left / z).min(1.0);
    }
    let peak = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= peak);
    x
}

/// `x` as if it had been struck harder than the air can take: its peaks give way, and what is under them comes up. A blow has to
/// be heard over a band on a phone, and a single high peak is not loud.
fn pressed(x: Vec<f64>, drive: f64) -> Vec<f64> {
    let peak = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    x.into_iter()
        .map(|v| {
            let v = v / peak * drive;
            v / (1.0 + v * v).sqrt()
        })
        .collect()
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

/// Something struck that rings in its own notes, each `(Hz, how much, how long)`; the blow pulls them all a little flat for a
/// moment (`dip` seconds of its time).
fn ring(n: usize, dip: f64, modes: &[(f64, f64, f64)]) -> Vec<f64> {
    over(n, |t| {
        let late = t + dip * dmath::exp(-t / 0.012);
        modes
            .iter()
            .map(|(f, g, d)| g * dmath::sin(TAU * f * late) * dmath::exp(-t / d))
            .sum()
    })
}

/// A burst of noise between `lo` and `hi` Hz that is gone after `d` seconds or so, as loud as a tone of 1.
fn puff(n: usize, lo: f64, hi: f64, d: f64, seed: u64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    let rms = (x.iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt().max(1e-9);
    x.iter()
        .enumerate()
        .map(|(i, v)| v / rms * 0.5 * dmath::exp(-(i as f64 / SRF) / d))
        .collect()
}

/// A tone that falls from `a` to `b` Hz: the body of anything heavy.
fn fall(n: usize, a: f64, b: f64, quick: f64, d: f64) -> Vec<f64> {
    let mut turn = 0.0;
    over(n, |t| {
        turn += (b + (a - b) * dmath::exp(-t / quick)) / SRF;
        dmath::sin(TAU * turn) * dmath::exp(-t / d)
    })
}

fn mix(n: usize, parts: &[(&[f64], f64)]) -> Vec<f64> {
    let mut x = vec![0.0; n];
    for (y, g) in parts {
        add(&mut x, y, 0.0, *g);
    }
    x
}

// ---------------------------------------------------------------- the mallet

/// THWOCK: a head of wool as big as a ball comes down on glass. The wool takes the edge off it, the glass sings a short
/// hollow note, the stick knocks. `size` 1 is the first head; more is lower and longer.
pub(super) fn whack(size: f64, seed: u64) -> Vec<f64> {
    let n = count(0.42 * size);
    let f = 440.0 / size;
    let glass = ring(
        n,
        0.0022,
        &[
            (f, 1.0, 0.075 * size),
            (2.41 * f, 0.7, 0.055 * size),
            (4.6 * f, 0.4, 0.04),
            (7.3 * f, 0.16, 0.022),
        ],
    );
    let wool = puff(n, 260.0, 2400.0, 0.016, seed);
    let edge = puff(n, 2200.0, 6500.0, 0.004, seed + 1);
    let body = fall(n, 210.0 / size, 74.0 / size, 0.03, 0.1 * size);
    let x = mix(n, &[(&glass, 0.9), (&wool, 0.95), (&edge, 0.3), (&body, 0.75)]);
    trimmed(pressed(x, 2.2), 0.0008, 0.04)
}

/// Tok: the head hits the floor and stays there. Dull, dry and over at once.
pub(super) fn tok(seed: u64) -> Vec<f64> {
    let n = count(0.16);
    let wood = ring(
        n,
        0.001,
        &[(330.0, 1.0, 0.022), (615.0, 0.8, 0.015), (1240.0, 0.4, 0.008)],
    );
    let canvas = puff(n, 120.0, 900.0, 0.018, seed);
    let low = fall(n, 170.0, 85.0, 0.02, 0.035);
    let x = mix(n, &[(&wood, 1.0), (&canvas, 0.7), (&low, 0.55)]);
    trimmed(pressed(x, 2.0), 0.0008, 0.03)
}

/// The head is pulled at, and does not come: wet wool squeaking in a hole, for `secs`.
pub(super) fn tug(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let rub = synth::bp(&synth::noise(seed, n), 500.0, 3200.0, 2);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            // (it sticks and slips, faster and faster)
            turn += (210.0 + 260.0 * u * u) / SRF;
            let saw = 2.0 * (turn - turn.floor()) - 1.0;
            let grip = 0.5 + 0.5 * dmath::sin(TAU * (9.0 + 16.0 * u) * u * secs);
            (0.6 * saw + 0.35 * rub[i]) * grip * dmath::sin(0.5 * TAU * u).max(0.0)
        })
        .collect::<Vec<f64>>();
    trimmed(synth::bp(&x, 180.0, 3800.0, 1), 0.006, 0.012)
}

/// And out it comes: a cork.
pub(super) fn pop(seed: u64) -> Vec<f64> {
    let n = count(0.11);
    let mut turn = 0.0;
    let x = over(n, |t| {
        turn += (260.0 + 900.0 * (1.0 - dmath::exp(-t / 0.018))) / SRF;
        dmath::sin(TAU * turn) * dmath::exp(-t / 0.02)
    });
    let air = puff(n, 700.0, 4000.0, 0.005, seed);
    trimmed(mix(n, &[(&x, 1.0), (&air, 0.4)]), 0.001, 0.02)
}

/// A hand's worth of wool, patting.
pub(super) fn pat(seed: u64) -> Vec<f64> {
    let n = count(0.12);
    let glass = ring(n, 0.001, &[(620.0, 1.0, 0.022), (1490.0, 0.4, 0.014)]);
    let wool = puff(n, 260.0, 1700.0, 0.009, seed);
    trimmed(mix(n, &[(&glass, 0.7), (&wool, 0.8)]), 0.001, 0.02)
}

// ---------------------------------------------------------------- paper

/// A cone pops out: a paper point pushed through from inside, and the *bzzp* of the skin over the hole of a charleo
/// marimba's gourd, on the note `midi`.
pub(super) fn cone(midi: f64, seed: u64) -> Vec<f64> {
    let n = count(0.4);
    let f = synth::mtof(midi);
    let mut x = vec![0.0; n];
    // (pushed through: a very short crackle that leaps up)
    let mut turn = 0.0;
    let push = over(count(0.05), |t| {
        turn += (420.0 + 2600.0 * t / 0.05) / SRF;
        dmath::sin(TAU * turn) * dmath::sin(0.5 * TAU * t / 0.05).max(0.0)
    });
    add(&mut x, &push, 0.0, 0.7);
    add(&mut x, &puff(count(0.06), 1500.0, 7000.0, 0.008, seed), 0.0, 0.5);
    // the skin: it follows the bar's note, but rattles against the gourd at every swing of it
    let skin = synth::bp(&synth::noise(seed + 1, n), 1800.0, 5200.0, 2);
    let mut turn = 0.0;
    let buzz = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            turn += f * (1.0 + 0.012 * dmath::exp(-t / 0.03)) / SRF;
            let s = dmath::sin(TAU * turn);
            let hits = (s - 0.35).max(0.0);
            let flap = hits * hits * hits * 3.6;
            let env = (t / 0.006).min(1.0) * dmath::exp(-t / 0.13);
            (0.4 * s + 1.3 * flap * (0.75 + 1.2 * skin[i]) + 0.3 * dmath::sin(TAU * 2.0 * turn)) * env
        })
        .collect::<Vec<f64>>();
    add(&mut x, &synth::hp(&buzz, 170.0, 1), 0.02, 1.0);
    trimmed(x, 0.001, 0.05)
}

/// Paper torn across: a hundred small rips, falling.
fn rip(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let paper = synth::bp(&synth::noise(seed, n), 900.0, 7500.0, 2);
    let grains = 46;
    let (when, hard) = (spread(seed + 1, grains), spread(seed + 2, grains));
    let mut env = vec![0.12; n];
    for (w, h) in when.iter().zip(&hard) {
        let at = (w * w * n as f64) as usize;
        for (i, e) in env.iter_mut().enumerate().skip(at).take(900) {
            *e += (0.4 + h) * dmath::exp(-((i - at) as f64) / 190.0);
        }
    }
    (0..n)
        .map(|i| paper[i] * env[i] * dmath::exp(-1.6 * i as f64 / n as f64))
        .collect()
}

/// BURST: the cardboard gives, and everything that is inside comes out at once. `size` 1 is an enemy, 2 the star as big as the
/// ring.
pub(super) fn burst(size: f64, seed: u64) -> Vec<f64> {
    let secs = 0.55 + 0.35 * size;
    let n = count(secs);
    let mut x = vec![0.0; n];
    add(&mut x, &puff(n, 140.0 / size, 2400.0, 0.045 * size, seed), 0.0, 0.9);
    add(
        &mut x,
        &fall(n, 190.0 / size, 48.0, 0.045, 0.16 * size),
        0.0,
        1.15 / size,
    );
    add(
        &mut x,
        &ring(
            n,
            0.002,
            &[(268.0 / size, 0.7, 0.05 * size), (655.0 / size, 0.4, 0.03 * size)],
        ),
        0.0,
        0.9,
    );
    add(&mut x, &rip(0.3 + 0.12 * size, seed + 3), 0.012, 0.75);
    // (and a first handful of what was in it)
    let few = 6 + (4.0 * size) as usize;
    let (when, high) = (spread(seed + 7, few), spread(seed + 8, few));
    for j in 0..few {
        add(
            &mut x,
            &sweet(high[j], seed + 20 + j as u64),
            0.1 + 0.32 * size * when[j],
            0.16,
        );
    }
    trimmed(pressed(x, 2.4), 0.0008, 0.06)
}

/// A sweet falls on the canvas: a hard little thing in a twist of paper. `high` 0 to 1 is how small.
pub(super) fn sweet(high: f64, seed: u64) -> Vec<f64> {
    let n = count(0.07);
    let f = 2300.0 + 1500.0 * high;
    let tick = ring(
        n,
        0.0,
        &[(f, 1.0, 0.009), (1.73 * f, 0.5, 0.006), (0.31 * f, 0.35, 0.008)],
    );
    let paper = puff(n, 3500.0, 9500.0, 0.012, seed);
    trimmed(mix(n, &[(&tick, 0.9), (&paper, 0.3)]), 0.0006, 0.012)
}

/// Somebody takes one, and the paper round it crackles.
pub(super) fn wrapper(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let grains = 14;
    let (when, hard) = (spread(seed, grains), spread(seed + 1, grains));
    let mut x = vec![0.0; n];
    for j in 0..grains {
        let one = puff(count(0.02), 2600.0, 10_000.0, 0.0035, seed + 5 + j as u64);
        add(&mut x, &one, 0.9 * secs * when[j], 0.3 + 0.7 * hard[j]);
    }
    trimmed(x, 0.002, 0.01)
}

/// One of the eight loads of the mountain: a shovel of paper and sugar coming down.
pub(super) fn heap(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let mut x = vec![0.0; n];
    let rustle = synth::bp(&synth::noise(seed, n), 700.0, 6500.0, 2);
    for (i, (v, r)) in x.iter_mut().zip(&rustle).enumerate() {
        let u = i as f64 / n as f64;
        *v += 0.5 * r * (u / 0.12).min(1.0) * dmath::pow(1.0 - u, 1.6);
    }
    add(&mut x, &fall(n, 130.0, 62.0, 0.03, 0.09), 0.0, 0.8);
    add(&mut x, &puff(n, 180.0, 900.0, 0.03, seed + 1), 0.0, 0.55);
    let when = spread(seed + 2, 7);
    for (j, w) in when.iter().enumerate() {
        add(&mut x, &sweet(*w, seed + 30 + j as u64), 0.75 * secs * w, 0.22);
    }
    trimmed(x, 0.003, 0.04)
}

// ---------------------------------------------------------------- posts and ropes

/// BOING: a corner post struck, on `f` Hz: a steel spring that swings slower and slower and does not want to stop.
pub(super) fn boing(f: f64, secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let (mut turn, mut swing) = (0.0, 0.0);
    let mut x = over(n, |t| {
        let u = t / secs;
        // (its swings: fifteen a second at first, seven at the end, and as wide as a fourth when it is struck)
        swing += (15.0 - 8.0 * u) / SRF;
        let wide = 0.24 * dmath::exp(-2.0 * u);
        turn += f * (1.0 + wide * dmath::sin(TAU * swing)) / SRF;
        let a = TAU * turn;
        let steel = dmath::sin(a) + 0.8 * dmath::sin(2.0 * a) + 0.7 * dmath::sin(3.02 * a) + 0.5 * dmath::sin(5.07 * a);
        steel * (0.62 + 0.38 * dmath::sin(TAU * swing + 1.1)) * dmath::exp(-2.6 * u)
    });
    let knock = ring(count(0.1), 0.001, &[(560.0, 1.0, 0.018), (1330.0, 0.5, 0.01)]);
    add(&mut x, &knock, 0.0, 1.3);
    add(&mut x, &puff(count(0.05), 400.0, 3000.0, 0.008, seed), 0.0, 0.7);
    trimmed(pressed(x, 1.8), 0.0008, 0.08)
}

/// The twang that runs away along a rope: a slack string, plucked hard.
pub(super) fn twang(f: f64, seed: u64) -> Vec<f64> {
    let secs = 0.5;
    let n = count(secs);
    let mut turn = 0.0;
    let mut x = over(n, |t| {
        turn += f * (1.0 + 0.09 * dmath::exp(-t / 0.05)) / SRF;
        (1..=11)
            .map(|h| {
                let h = f64::from(h);
                dmath::sin(TAU * h * turn) / h.sqrt() * dmath::exp(-t * (4.0 + 1.5 * h))
            })
            .sum::<f64>()
            * (1.0 + 0.4 * dmath::sin(TAU * 23.0 * t))
    });
    add(&mut x, &puff(count(0.04), 900.0, 5000.0, 0.005, seed), 0.0, 0.4);
    trimmed(x, 0.001, 0.05)
}

/// A rope under load: it creaks for `secs`, and higher as it is pulled tighter (`tight` octaves).
pub(super) fn creak(secs: f64, tight: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let mut x = vec![0.0; n];
    let mut t = 0.0;
    let mut j = 0u64;
    // (fibre after fibre lets go)
    while t < 0.96 * secs {
        let u = t / secs;
        let f = 520.0 * dmath::pow(2.0, tight * u);
        let g = 0.35 + 0.65 * dmath::sin(0.5 * TAU * u).max(0.0);
        let fibre = ring(count(0.02), 0.0, &[(f, 1.0, 0.004), (2.7 * f, 0.6, 0.0025)]);
        add(&mut x, &fibre, t, g);
        let jitter = synth::noise(seed + j, 1)[0].clamp(-1.5, 1.5);
        t += (0.017 - 0.008 * u) * (1.0 + 0.22 * jitter);
        j += 1;
    }
    trimmed(x, 0.004, 0.02)
}

/// The rope runs over the beam: up (or down) with somebody on it.
pub(super) fn zip(secs: f64, up: bool, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let hemp = synth::bp(&synth::noise(seed, n), 700.0, 4200.0, 2);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let v = if up { u } else { 1.0 - u };
            turn += (150.0 + 620.0 * v) / SRF;
            let saw = 2.0 * (turn - turn.floor()) - 1.0;
            (0.4 * saw + 0.55 * hemp[i] * (0.6 + 0.4 * dmath::sin(TAU * turn))) * (u / 0.1).min(1.0)
        })
        .collect::<Vec<f64>>();
    trimmed(synth::bp(&x, 260.0, 5000.0, 1), 0.004, 0.03)
}

/// The rope snaps.
pub(super) fn snap(seed: u64) -> Vec<f64> {
    let n = count(0.2);
    let crack = puff(n, 1100.0, 8500.0, 0.007, seed);
    let whip = fall(n, 1900.0, 300.0, 0.02, 0.03);
    let body = fall(n, 260.0, 110.0, 0.02, 0.05);
    trimmed(
        pressed(mix(n, &[(&crack, 1.0), (&whip, 0.5), (&body, 0.5)]), 2.2),
        0.0005,
        0.03,
    )
}

/// A ball goes into the corner: post, ropes, glass.
pub(super) fn crash(size: f64, seed: u64) -> Vec<f64> {
    let n = count(0.75 * size);
    let mut x = fall(n, 150.0 / size, 44.0, 0.05, 0.16 * size);
    add(&mut x, &puff(n, 180.0, 3000.0, 0.05 * size, seed), 0.0, 1.1);
    let glass = ring(
        n,
        0.002,
        &[(410.0, 0.8, 0.06), (1030.0, 0.5, 0.05), (2270.0, 0.25, 0.04)],
    );
    add(&mut x, &glass, 0.0, 0.8);
    add(&mut x, &twang(82.0, seed + 1), 0.03, 0.45);
    trimmed(pressed(x, 2.4), 0.0008, 0.08)
}

// ---------------------------------------------------------------- the family

/// *Shff*: one step in slippers.
pub(super) fn shuffle(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let felt = synth::bp(&synth::noise(seed, n), 650.0, 4600.0, 2);
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            felt[i] * (u / 0.3).min(1.0) * dmath::pow(1.0 - u, 1.3)
        })
        .collect();
    trimmed(x, 0.004, 0.015)
}

/// *Tk*: the Dad's camera.
pub(super) fn click(seed: u64) -> Vec<f64> {
    let n = count(0.06);
    let mut x = ring(
        n,
        0.0,
        &[(2650.0, 1.0, 0.0035), (4300.0, 0.6, 0.0025), (1150.0, 0.5, 0.005)],
    );
    let back = ring(count(0.02), 0.0, &[(1900.0, 1.0, 0.003), (3500.0, 0.5, 0.002)]);
    add(&mut x, &back, 0.026, 0.55);
    add(&mut x, &puff(count(0.02), 2000.0, 9000.0, 0.002, seed), 0.0, 0.25);
    trimmed(x, 0.0004, 0.01)
}

/// The Dad is hit: a camera, a paper hat and a man's belt buckle, all at once. (He himself does not make a sound.)
pub(super) fn clack(seed: u64) -> Vec<f64> {
    let n = count(0.3);
    let mut x = mix(
        n,
        &[
            (
                &ring(
                    n,
                    0.001,
                    &[(780.0, 1.0, 0.016), (1720.0, 0.7, 0.01), (3100.0, 0.4, 0.007)],
                ),
                1.0,
            ),
            (&puff(n, 300.0, 1500.0, 0.02, seed), 0.6),
            (&fall(n, 190.0, 95.0, 0.02, 0.045), 0.7),
        ],
    );
    let when = spread(seed + 1, 3);
    for (j, w) in when.iter().enumerate() {
        add(
            &mut x,
            &click(seed + 2 + j as u64),
            0.05 + 0.06 * j as f64 + 0.03 * w,
            0.6 - 0.13 * j as f64,
        );
    }
    trimmed(pressed(x, 1.6), 0.0006, 0.03)
}

/// The photograph: a shutter, and the film winds on.
pub(super) fn shutter(seed: u64) -> Vec<f64> {
    let n = count(0.42);
    let mut x = vec![0.0; n];
    add(&mut x, &click(seed), 0.0, 1.0);
    add(&mut x, &click(seed + 1), 0.05, 0.8);
    for j in 0..12 {
        let t = 0.12 + 0.021 * f64::from(j);
        let tooth = ring(count(0.012), 0.0, &[(1500.0 + 45.0 * f64::from(j), 1.0, 0.0025)]);
        add(&mut x, &tooth, t, 0.32);
    }
    trimmed(x, 0.0004, 0.02)
}

/// *Clip*: the clasp of a handbag.
pub(super) fn clasp(seed: u64) -> Vec<f64> {
    let n = count(0.14);
    let mut x = ring(
        n,
        0.0,
        &[(2280.0, 1.0, 0.016), (3710.0, 0.7, 0.012), (5480.0, 0.4, 0.007)],
    );
    add(&mut x, &puff(count(0.02), 1500.0, 8000.0, 0.002, seed), 0.0, 0.5);
    add(&mut x, &fall(count(0.05), 420.0, 300.0, 0.01, 0.012), 0.0, 0.5);
    trimmed(x, 0.0004, 0.02)
}

/// The BONK, as only a grandmother does it: no size, no effort, and it goes right through. A hollow note as round as a
/// wooden bowl, and everything under it.
pub(super) fn bonk(seed: u64) -> Vec<f64> {
    let n = count(1.1);
    let mut x = ring(
        n,
        0.003,
        &[
            (311.0, 1.0, 0.13),
            (622.0 * 1.19, 0.6, 0.09),
            (1454.0, 0.4, 0.06),
            (2610.0, 0.2, 0.035),
        ],
    );
    add(&mut x, &fall(n, 220.0, 49.0, 0.05, 0.3), 0.0, 0.9);
    add(&mut x, &puff(n, 260.0, 3200.0, 0.014, seed), 0.0, 1.0);
    trimmed(pressed(x, 2.6), 0.0006, 0.15)
}

/// *Tink*: a cone, or a ball, touches the beam on its way round.
pub(super) fn tink(high: f64) -> Vec<f64> {
    let f = 1500.0 + 900.0 * high;
    let x = ring(
        count(0.3),
        0.0,
        &[(f, 1.0, 0.06), (2.76 * f, 0.5, 0.035), (0.5 * f, 0.3, 0.03)],
    );
    trimmed(x, 0.0006, 0.04)
}

/// The slipper in the air: a rubber sole that squeaks from `a` to `b` Hz.
pub(super) fn squeak(secs: f64, a: f64, b: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let rub = synth::bp(&synth::noise(seed, n), 1500.0, 6000.0, 2);
    let mut turn = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            turn += (a + (b - a) * dmath::sin(0.25 * TAU * u)) / SRF;
            let s = dmath::sin(TAU * turn);
            (s + 0.45 * dmath::sin(2.0 * TAU * turn) + 0.25 * s * s * s + 0.18 * rub[i])
                * dmath::sin(0.5 * TAU * u).max(0.0)
        })
        .collect();
    trimmed(x, 0.004, 0.008)
}

/// SLAP: a slipper's sole.
pub(super) fn slap(seed: u64) -> Vec<f64> {
    let n = count(0.42);
    let sole = puff(n, 700.0, 6500.0, 0.026, seed);
    let hollow = ring(
        n,
        0.0015,
        &[(510.0, 1.0, 0.07), (1180.0, 0.8, 0.045), (2050.0, 0.4, 0.03)],
    );
    let body = fall(n, 240.0, 82.0, 0.025, 0.09);
    let mut x = mix(n, &[(&sole, 1.1), (&hollow, 0.8), (&body, 0.6)]);
    // (the walls of the gym answer)
    let again = puff(count(0.1), 900.0, 4000.0, 0.02, seed + 1);
    add(&mut x, &again, 0.075, 0.13);
    trimmed(pressed(x, 2.8), 0.0005, 0.05)
}

/// A cloth in the air for `secs`.
pub(super) fn cloth(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let air = synth::bp(&synth::noise(seed, n), 350.0, 2600.0, 2);
    let x = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            let flap = dmath::pow((0.5 + 0.5 * dmath::sin(TAU * 17.0 * t)).max(0.0), 2.0);
            air[i] * (0.25 + 0.75 * flap) * dmath::sin(0.5 * TAU * u).max(0.0)
        })
        .collect();
    trimmed(x, 0.005, 0.02)
}

/// The cloth wraps round a head: *flup*, and twice round.
pub(super) fn wrap(seed: u64) -> Vec<f64> {
    let n = count(0.34);
    let mut x = vec![0.0; n];
    for (j, g) in [1.0, 0.55, 0.32].into_iter().enumerate() {
        let one = mix(
            count(0.1),
            &[
                (&puff(count(0.1), 380.0, 3400.0, 0.012, seed + j as u64), 0.9),
                (&fall(count(0.1), 330.0, 150.0, 0.015, 0.025), 0.7),
            ],
        );
        add(&mut x, &one, 0.075 * j as f64 + 0.01 * (j * j) as f64, g);
    }
    trimmed(pressed(x, 1.8), 0.001, 0.03)
}

/// A hop of its ball on the boards: a soft wooden body. `big` is the second of the two.
pub(super) fn stamp(big: bool, seed: u64) -> Vec<f64> {
    let n = count(if big { 0.24 } else { 0.13 });
    let f = if big { 196.0 } else { 294.0 };
    let long = if big { 0.05 } else { 0.026 };
    let wood = ring(
        n,
        0.0015,
        &[(f, 1.0, long), (2.3 * f, 0.55, 0.5 * long), (4.1 * f, 0.2, 0.25 * long)],
    );
    let felt = puff(n, 180.0, 1400.0, 0.01, seed);
    trimmed(mix(n, &[(&wood, 0.9), (&felt, 0.5)]), 0.001, 0.03)
}

/// One small foot on the canvas, `high` 0 to 1 how small.
pub(super) fn foot(high: f64, seed: u64) -> Vec<f64> {
    let n = count(0.06);
    let f = 340.0 + 260.0 * high;
    let sole = ring(n, 0.001, &[(f, 1.0, 0.009), (2.2 * f, 0.5, 0.006)]);
    let pat = puff(n, 500.0, 3500.0, 0.006, seed);
    trimmed(mix(n, &[(&sole, 0.8), (&pat, 0.7)]), 0.001, 0.012)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Every sound of the party, by name.
    pub(in super::super) fn all() -> Vec<(&'static str, Vec<f64>)> {
        vec![
            ("whack", whack(1.0, 5)),
            ("whack_big", whack(1.35, 5)),
            ("tok", tok(5)),
            ("tug", tug(0.2, 5)),
            ("pop", pop(5)),
            ("pat", pat(5)),
            ("cone", cone(60.0, 5)),
            ("cone_high", cone(72.0, 5)),
            ("burst", burst(1.0, 5)),
            ("burst_big", burst(2.0, 5)),
            ("sweet", sweet(0.5, 5)),
            ("wrapper", wrapper(0.3, 5)),
            ("heap", heap(0.4, 5)),
            ("boing", boing(110.0, 0.9, 5)),
            ("twang", twang(110.0, 5)),
            ("creak", creak(0.5, 0.7, 5)),
            ("zip", zip(0.25, true, 5)),
            ("snap", snap(5)),
            ("crash", crash(1.0, 5)),
            ("shuffle", shuffle(0.18, 5)),
            ("click", click(5)),
            ("clack", clack(5)),
            ("shutter", shutter(5)),
            ("clasp", clasp(5)),
            ("bonk", bonk(5)),
            ("tink", tink(0.5)),
            ("squeak", squeak(0.12, 700.0, 900.0, 5)),
            ("slap", slap(5)),
            ("cloth", cloth(0.4, 5)),
            ("wrap", wrap(5)),
            ("whirr", whirr(0.5, 5)),
            ("stamp_da", stamp(false, 5)),
            ("stamp_dum", stamp(true, 5)),
            ("foot", foot(0.5, 5)),
            ("tik", tik(5)),
            ("descent", descent(0.9, 5)),
            ("swing", swing(0.4, 5)),
            ("bowl", bowl(5)),
        ]
    }

    /// Every sound is there, at its level, and starts and ends without a click.
    #[test]
    fn they_sound_and_do_not_click() {
        for (name, x) in all() {
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((peak - 1.0).abs() < 1e-9, "{name}: {peak}");
            assert!(x[0].abs() < 0.03, "{name} starts at {}", x[0]);
            let end = x[x.len() - 24..].iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(end < 0.05, "{name} ends at {end}");
        }
    }

    /// A phone plays little under 300 Hz: of every sound at least a sixth of its strength is over that.
    #[test]
    fn a_phone_hears_every_one_of_them() {
        for (name, x) in all() {
            let power = |x: &[f64]| x.iter().map(|v| v * v).sum::<f64>();
            let over = power(&synth::hp(&x, 300.0, 2)) / power(&x);
            assert!(over > 0.16, "{name}: only {over:.2} of it is over 300 Hz");
        }
    }
}

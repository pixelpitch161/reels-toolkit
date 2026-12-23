//! What the VIBRAPHONE's moves need besides plain bars: bars that talk ("mm-HM", "NUH-uh", a sheep's "baa", a dog's
//! growl and its "arf"), and the wool, sand, sheet metal and breath round them.
//!
//! Nothing here is a recording. A bar that talks is one of its own bars (Vb1), bent by the speaker's tune, its ring
//! overdriven until it buzzes like a throat, and sent through a mouth: three resonances that move from one vowel to the
//! next ([`speak`]).
//!
//! Every function gives mono samples at [`SRF`] that start and end in silence and peak at [`TOP`]; the same call gives
//! the same samples.

use bf_core::dmath::{self, PI, TAU};
use bf_sound::SRF;
use bf_sound::synth;

use super::super::bars;
use super::super::draw::rnd;

/// What every sound here peaks at.
pub(super) const TOP: f64 = 0.9;

fn len(secs: f64) -> usize {
    ((secs.clamp(0.01, 12.0) * SRF) as usize).max(16)
}

/// 2 to the power `x`: `x` octaves up.
fn two_to(x: f64) -> f64 {
    dmath::pow(2.0, x)
}

/// Smoothly from 0 to 1 as `u` goes from 0 to 1.
fn ease(u: f64) -> f64 {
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

/// `x` up to `secs`, its last `fade` seconds of that faded out: a sound somebody puts a hand on.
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

/// A line through `points` (each a place 0 to 1 and a value), level before the first and after the last.
fn line(points: &[(f64, f64)], u: f64) -> f64 {
    let Some(first) = points.first() else {
        return 0.0;
    };
    let mut was = *first;
    for p in points {
        if u < p.0 {
            let part = (u - was.0) / (p.0 - was.0).max(1e-9);
            return was.1 + (p.1 - was.1) * ease(part);
        }
        was = *p;
    }
    was.1
}

/// `x` played back `cents(seconds)` higher (lower: under 0), for `secs`.
pub(super) fn glide(x: &[f64], secs: f64, cents: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut at = 0.0;
    (0..len(secs))
        .map(|i| {
            let j = at as usize;
            let u = at - j as f64;
            let s = |k: usize| x.get(k).copied().unwrap_or(0.0);
            let (a, b, c, d) = (if j > 0 { s(j - 1) } else { 0.0 }, s(j), s(j + 1), s(j + 2));
            at += two_to(cents(i as f64 / SRF) / 1200.0);
            // (a cubic through the four samples round the place)
            b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a)))
        })
        .collect()
}

/// `x` an octave lower and twice as long, as if struck on a bar the instrument does not have.
pub(super) fn deeper(x: &[f64]) -> Vec<f64> {
    trimmed(glide(x, 2.0 * x.len() as f64 / SRF, |_| -1200.0), 0.0005, 0.03)
}

/// A mouth: its three resonances, Hz.
type Mouth = [f64; 3];
/// Lips shut: a hum.
const SHUT: Mouth = [250.0, 1000.0, 2200.0];
/// "uh".
const UH: Mouth = [640.0, 1190.0, 2390.0];
/// "aa", as a sheep has it.
const AEH: Mouth = [680.0, 1500.0, 2450.0];
/// "ar", as a small dog has it.
const AR: Mouth = [780.0, 1250.0, 2300.0];
/// "oh", nearly shut.
const OH: Mouth = [430.0, 820.0, 2200.0];
/// Bared teeth.
const TEETH: Mouth = [360.0, 1050.0, 2100.0];

/// How a bar says something.
struct Words<'a> {
    /// The bar.
    midi: f64,
    secs: f64,
    /// Its tune: cents over the bar, by the place in the word (0 to 1).
    tune: &'a [(f64, f64)],
    /// Its mouth, by the place.
    mouth: &'a [(f64, Mouth)],
    /// How loud, by the place.
    loud: &'a [(f64, f64)],
    /// A shaking voice: how fast (times a second), how deep in loudness (0 to 1) and in pitch (cents).
    shake: (f64, f64, f64),
    /// How hard its ring is driven: 2 a hum, 8 a snarl.
    drive: f64,
}

/// `w`, said by a bar.
fn speak(w: &Words) -> Vec<f64> {
    let n = len(w.secs);
    let place = |t: f64| t / w.secs.max(1e-6);
    let (hz, deep, wide) = w.shake;
    // the bar, struck with the pedal down, following the tune
    let most = w.tune.iter().fold(0.0f64, |m, p| m.max(p.1)) + wide.abs();
    let bar = bars::step(w.midi, 0.7, w.secs * two_to(most / 1200.0) + 0.3);
    let x = glide(&bar, w.secs, |t| {
        line(w.tune, place(t)) + wide * dmath::sin(TAU * hz * t)
    });
    // its own dying away taken out (the voice has its own loudness), then driven, a little off centre so that the even
    // overtones come too
    let x = synth::lp(&x, 3.0 * synth::mtof(w.midi), 2);
    let mut env = 1e-3;
    let off = 0.35;
    let buzz: Vec<f64> = x
        .iter()
        .map(|v| {
            env = f64::max(env * 0.9995, v.abs());
            dmath::tanh(w.drive * (v / env + off)) - dmath::tanh(w.drive * off)
        })
        .collect();
    let buzz = synth::hp(&buzz, 60.0, 2);
    // the mouth: three resonances, each its own state
    let mut y = vec![0.0; n];
    for (k, (q, g)) in [(6.0, 1.0), (9.0, 0.5), (10.0, 0.22)].into_iter().enumerate() {
        let points: Vec<(f64, f64)> = w.mouth.iter().map(|m| (m.0, m.1[k])).collect();
        let (mut low, mut band) = (0.0, 0.0);
        for (i, v) in y.iter_mut().enumerate() {
            let f = line(&points, place(i as f64 / SRF));
            let a = dmath::tan(PI * f / SRF);
            // (a state-variable filter that keeps still while its pitch moves)
            let d = 1.0 / (1.0 + a * (a + 1.0 / q));
            let high = d * (buzz.get(i).copied().unwrap_or(0.0) - (a + 1.0 / q) * band - low);
            let b = a * high + band;
            let l = a * b + low;
            band = a * high + b;
            low = a * b + l;
            *v += g * b / q;
        }
    }
    for (i, v) in y.iter_mut().enumerate() {
        let t = i as f64 / SRF;
        // (the bar itself stays under it, or it would be a voice and no vibraphone)
        let bar = x.get(i).copied().unwrap_or(0.0);
        let wave = 1.0 - deep * (0.5 - 0.5 * dmath::cos(TAU * hz * t));
        *v = (*v + 0.35 * bar) * line(w.loud, place(t)) * wave;
    }
    trimmed(y, 0.004, 0.02)
}

/// `y` added to `x` from `at` seconds on, times `g`.
fn add(x: &mut Vec<f64>, y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    if x.len() < from + y.len() {
        x.resize(from + y.len(), 0.0);
    }
    for (o, v) in x[from..].iter_mut().zip(y) {
        *o += g * v;
    }
}

/// How far the second syllable of a verdict comes after the first: `half` (half a beat), within what still sounds like
/// one word.
fn apart(half: f64) -> f64 {
    if half.is_finite() { half.clamp(0.17, 0.32) } else { 0.22 }
}

/// "mm-HM": two bars, the second (`high`) scooped up into and louder, `half` seconds after the first; the mouth shut but
/// for the breath between them.
pub(super) fn mm_hm(low: f64, high: f64, half: f64) -> Vec<f64> {
    let half = apart(half);
    let mm = speak(&Words {
        midi: low,
        secs: half - 0.015,
        tune: &[(0.0, -40.0), (0.4, 0.0), (1.0, -60.0)],
        mouth: &[(0.0, SHUT)],
        loud: &[(0.0, 0.3), (0.25, 1.0), (0.7, 0.8), (1.0, 0.0)],
        shake: (0.0, 0.0, 0.0),
        drive: 2.4,
    });
    let hm = speak(&Words {
        midi: high,
        secs: 0.42,
        tune: &[(0.0, -260.0), (0.35, 0.0), (1.0, 0.0)],
        mouth: &[(0.0, OH), (0.2, SHUT)],
        loud: &[(0.0, 0.2), (0.2, 1.0), (0.55, 0.9), (1.0, 0.0)],
        shake: (0.0, 0.0, 0.0),
        drive: 2.6,
    });
    // the h: a breath through the nose
    let h = synth::bp(&synth::noise(911, len(0.07)), 500.0, 1800.0, 2);
    let mut x = Vec::new();
    add(&mut x, &mm, 0.0, 1.0);
    add(&mut x, &trimmed(h, 0.02, 0.03), half - 0.035, 0.12);
    add(&mut x, &hm, half, 0.78);
    trimmed(x, 0.002, 0.02)
}

/// "NUH-uh": two bars, the second (`low`) under the first and `half` seconds after it, each cut off in the throat.
pub(super) fn nuh_uh(high: f64, low: f64, half: f64) -> Vec<f64> {
    let half = apart(half);
    let nuh = speak(&Words {
        midi: high,
        secs: half - 0.045,
        tune: &[(0.0, -80.0), (0.35, 0.0), (1.0, -50.0)],
        mouth: &[(0.0, SHUT), (0.2, SHUT), (0.42, UH)],
        loud: &[(0.0, 0.35), (0.3, 0.6), (0.5, 1.0), (0.9, 0.9), (1.0, 0.0)],
        shake: (0.0, 0.0, 0.0),
        drive: 3.4,
    });
    let uh = speak(&Words {
        midi: low,
        secs: 0.34,
        tune: &[(0.0, 60.0), (0.3, 0.0), (1.0, -180.0)],
        mouth: &[(0.0, UH), (0.6, UH), (1.0, OH)],
        loud: &[(0.0, 0.9), (0.08, 1.0), (0.5, 0.75), (1.0, 0.0)],
        shake: (0.0, 0.0, 0.0),
        drive: 3.4,
    });
    let mut x = Vec::new();
    add(&mut x, &nuh, 0.0, 1.0);
    add(&mut x, &uh, half, 0.95);
    trimmed(x, 0.002, 0.02)
}

/// A shorn sheep's "baa" on the bar `midi`, sinking as it goes.
pub(super) fn baa(midi: f64) -> Vec<f64> {
    speak(&Words {
        midi,
        secs: 0.62,
        tune: &[(0.0, -120.0), (0.14, 0.0), (0.45, -20.0), (1.0, -330.0)],
        mouth: &[(0.0, SHUT), (0.06, SHUT), (0.16, AEH), (0.8, AEH), (1.0, UH)],
        loud: &[(0.0, 0.25), (0.15, 1.0), (0.5, 0.8), (1.0, 0.0)],
        shake: (8.5, 0.6, 28.0),
        drive: 4.2,
    })
}

/// A small, happy "arf" on the bar `midi`.
pub(super) fn arf(midi: f64) -> Vec<f64> {
    let mut x = speak(&Words {
        midi,
        secs: 0.17,
        tune: &[(0.0, -500.0), (0.35, 0.0), (1.0, -600.0)],
        mouth: &[(0.0, OH), (0.35, AR), (0.7, AR), (1.0, OH)],
        loud: &[(0.0, 0.2), (0.3, 1.0), (0.6, 0.8), (1.0, 0.0)],
        shake: (0.0, 0.0, 0.0),
        drive: 4.0,
    });
    let f = synth::bp(&synth::noise(417, len(0.06)), 1200.0, 3800.0, 2);
    add(&mut x, &trimmed(f, 0.015, 0.03), 0.135, 0.1);
    trimmed(x, 0.002, 0.01)
}

/// A dog's growl for `secs`, an octave under the bar `midi`: its throat flaps two dozen times a second, a little faster
/// and louder to the end.
pub(super) fn growl(midi: f64, secs: f64) -> Vec<f64> {
    let secs = secs.clamp(0.08, 6.0);
    let x = speak(&Words {
        midi,
        secs,
        tune: &[(0.0, -1300.0), (0.5, -1200.0), (1.0, -1230.0)],
        mouth: &[(0.0, OH), (0.5, TEETH), (1.0, TEETH)],
        loud: &[(0.0, 0.0), (0.12, 0.55), (1.0, 1.0)],
        shake: (0.0, 0.0, 0.0),
        drive: 7.0,
    });
    let mut ph = 0.0;
    let y: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = i as f64 / SRF;
            let flap = f64::floor(ph);
            let uneven = 0.88 + 0.24 * rnd(31, flap as u64);
            ph += (22.0 + 5.0 * t / secs) * uneven / SRF;
            let u = ph - ph.floor();
            v * (0.22 + 0.78 * dmath::exp(-3.2 * u) * ease(u / 0.12) * ease((1.0 - u) / 0.2))
        })
        .collect();
    trimmed(y, 0.02, 0.03)
}

/// [`synth::thud`] with its end faded: by itself it stops a little before it has died away, which is a tick.
pub(super) fn blow(secs: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
    upto(synth::thud(secs, from, to, seed), 0.99 * secs, 0.25 * secs)
}

/// SNAP: jaws shutting on the two lowest bars, a half step apart, dead under them, and the teeth.
pub(super) fn snap(midi: f64) -> Vec<f64> {
    let mut x = bars::dead(midi, 1.0);
    add(&mut x, &bars::dead(midi + 1.0, 0.95), 0.004, 0.9);
    add(&mut x, &blow(0.2, 190.0, 62.0, 77), 0.0, 0.75);
    for (i, (f, at)) in [(1150.0, 0.0), (1480.0, 0.007), (960.0, 0.016)].into_iter().enumerate() {
        let n = len(0.045);
        let hiss = synth::bp(&synth::noise(600 + i as u64, n), 0.7 * f, 2.6 * f, 2);
        let tooth: Vec<f64> = (0..n)
            .map(|j| {
                let t = j as f64 / SRF;
                (dmath::sin(TAU * f * t) + 0.8 * hiss[j]) * dmath::exp(-t / 0.007)
            })
            .collect();
        add(&mut x, &trimmed(tooth, 0.0004, 0.01), at, 0.42);
    }
    trimmed(x, 0.0005, 0.02)
}

/// Something of wool coming down, 0 (a cap, a small ball) to 1 (a whole fighter in it): all puff and hardly a knock.
pub(super) fn wool(size: f64, seed: u64) -> Vec<f64> {
    let size = size.clamp(0.0, 1.0);
    let n = len(0.12 + 0.14 * size);
    let puff = synth::lp(&synth::noise(seed, n), 850.0 - 380.0 * size, 2);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            ph += (74.0 - 16.0 * size + 80.0 * dmath::exp(-t / 0.02)) / SRF;
            let body = dmath::sin(TAU * ph) * dmath::exp(-t / (0.035 + 0.045 * size));
            (0.55 + 0.35 * size) * body + 1.5 * puff[i] * dmath::exp(-t / (0.03 + 0.03 * size))
        })
        .collect();
    trimmed(x, 0.006, 0.04)
}

/// A sleeper's breath: `secs` in through the nose, with the least of a snore on it, or out.
pub(super) fn breath(secs: f64, inward: bool, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let (lo, hi) = if inward { (450.0, 1500.0) } else { (280.0, 900.0) };
    let air = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    let x = (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / SRF, i as f64 / n as f64);
            let s = dmath::sin(PI * dmath::pow(u, if inward { 1.4 } else { 0.7 }));
            let snore = if inward {
                0.72 + 0.28 * dmath::sin(TAU * 27.0 * t)
            } else {
                1.0
            };
            air[i] * s * s * snore
        })
        .collect();
    trimmed(x, 0.02, 0.03)
}

/// A bubble going: a z over the sleeper's head (`f` high and tiny) or the dream's own (`f` low: a cork).
pub(super) fn bubble(f: f64, secs: f64) -> Vec<f64> {
    let n = len(secs);
    let mut ph = 0.0;
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += f * (1.0 + 0.9 * u) / SRF;
            dmath::sin(TAU * ph) * dmath::sin(PI * dmath::pow(u, 0.45)) * (1.0 - u)
        })
        .collect();
    trimmed(x, 0.001, 0.005)
}

/// Sand on a plate for `secs`: at first one hiss, then grains, then single ones, and at `settled` (0 to 1 of the way) it
/// lies still.
pub(super) fn sand(secs: f64, settled: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let end = secs * settled.clamp(0.1, 1.0);
    let air = synth::bp(&synth::noise(seed, n), 1900.0, 6200.0, 2);
    let mut env = vec![0.0; n];
    let (mut t, mut k) = (0.0, 0u64);
    while t < end && k < 20_000 {
        let u = t / end;
        // one grain
        let size = (0.35 + 0.65 * rnd(seed, 2 * k)) * (1.0 - 0.55 * u);
        let from = (t * SRF) as usize;
        for (j, v) in env.iter_mut().skip(from).take((0.012 * SRF) as usize).enumerate() {
            let s = j as f64 / SRF;
            *v += size * ease(s / 0.0004) * dmath::exp(-s / 0.0022);
        }
        // and how long to the next: from a few in a millisecond to a few in a tenth of a second
        let every = 0.0006 * dmath::exp(4.3 * u * u);
        t += every * (0.25 + 1.5 * rnd(seed, 2 * k + 1));
        k += 1;
    }
    trimmed(air.iter().zip(&env).map(|(a, e)| a * e).collect(), 0.03, 0.02)
}

/// Sand writing on the plate for `secs`: a stroke every `step` seconds, each a short scratch, no two alike.
pub(super) fn writing(secs: f64, step: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let step = step.clamp(0.03, 1.0);
    let air = synth::bp(&synth::noise(seed, n), 1500.0, 5200.0, 2);
    let x = (0..n)
        .map(|i| {
            let at = i as f64 / SRF / step;
            let (k, u) = (at.floor(), at - at.floor());
            let long = 0.45 + 0.5 * rnd(seed, k as u64);
            let g = 0.45 + 0.55 * rnd(seed + 1, k as u64);
            let s = if u < long { dmath::sin(PI * u / long) } else { 0.0 };
            air[i] * g * s
        })
        .collect();
    trimmed(x, 0.02, 0.03)
}

/// A big low sheet of metal thrown up from under, sounding `f`: a boom, and what a square plate rings in after it, which is
/// no chord at all. (Its overtones reach to 500 Hz: a telephone has it too.)
pub(super) fn sheet(f: f64, size: f64, seed: u64) -> Vec<f64> {
    let size = size.clamp(0.0, 1.0);
    let secs = 0.9 + 0.5 * size;
    let n = len(secs);
    let mut x = blow(0.5, 2.4 * f, 0.8 * f, seed);
    x.resize(n, 0.0);
    // the modes of a square plate with free edges, against its lowest
    let modes = [
        (1.0, 0.62, 0.9),
        (1.45, 0.5, 0.55),
        (1.8, 0.55, 0.8),
        (2.58, 0.4, 0.8),
        (4.55, 0.3, 0.62),
        (4.94, 0.26, 0.55),
        (5.87, 0.2, 0.42),
        (7.8, 0.13, 0.2),
    ];
    for (k, (up, ring, g)) in modes.into_iter().enumerate() {
        let ph = rnd(seed, k as u64);
        for (i, v) in x.iter_mut().enumerate() {
            let t = i as f64 / SRF;
            // (thrown up, the sheet is bent, and its tones sink a half step as it comes to rest)
            let turn = up * f * (t + 0.06 * 0.12 * (1.0 - dmath::exp(-t / 0.12)));
            *v += g * dmath::sin(TAU * (turn + ph)) * dmath::exp(-t / (ring * (0.42 + 0.3 * size))) * ease(t / 0.004);
        }
    }
    trimmed(synth::lp(&x, 1400.0, 2), 0.002, 0.15)
}

/// SCREECH: the bow off its bar: `secs` of a tone that sticks and slips, sliding a fourth down from the bar `midi`. Its
/// highs are cut, for it must make them laugh, not hold their ears.
pub(super) fn screech(midi: f64, secs: f64, seed: u64) -> Vec<f64> {
    let n = len(secs);
    let f = synth::mtof(midi);
    let air = synth::noise(seed, n);
    // a slow wobble of the hand
    let hand = synth::lp(&synth::noise(seed + 1, n), 45.0, 2);
    let most = hand.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let mut ph = 0.0;
    let x: Vec<f64> = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let bent = -500.0 * ease((u - 0.12) / 0.88) + 70.0 * hand[i] / most;
            ph += f * two_to(bent / 1200.0) * (1.0 + 0.02 * air[i]) / SRF;
            let saw = 2.0 * (ph - ph.floor()) - 1.0;
            let grip = 0.6 + 0.4 * (hand[i] / most);
            (saw * grip + 0.22 * air[i]) * ease(u / 0.06) * dmath::pow(1.0 - u, 0.6)
        })
        .collect();
    let x = synth::lp(&synth::hp(&x, 0.8 * f, 2), 2900.0, 4);
    trimmed(x, 0.004, 0.03)
}

/// The enemy's own head on a bar: a hollow knock.
pub(super) fn knock(size: f64, seed: u64) -> Vec<f64> {
    let n = len(0.13);
    let puff = synth::bp(&synth::noise(seed, n), 250.0, 1100.0, 2);
    let f = 330.0 - 90.0 * size.clamp(0.0, 1.0);
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let wood = dmath::sin(TAU * f * t) + 0.45 * dmath::sin(TAU * 2.6 * f * t) * dmath::exp(-t / 0.008);
            (wood + 0.9 * puff[i]) * dmath::exp(-t / 0.022)
        })
        .collect();
    trimmed(x, 0.0015, 0.03)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(x: &[f64], a: f64, b: f64) -> f64 {
        let s = &x[((a * SRF) as usize).min(x.len())..((b * SRF) as usize).min(x.len())];
        10.0 * dmath::log10((s.iter().map(|v| v * v).sum::<f64>() / s.len().max(1) as f64).max(1e-30))
    }

    /// How strong `f` is over `a..b` seconds, dB.
    fn at(x: &[f64], f: f64, a: f64, b: f64) -> f64 {
        let s = &x[((a * SRF) as usize).min(x.len())..((b * SRF) as usize).min(x.len())];
        let n = s.len().max(1) as f64;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in s.iter().enumerate() {
            let w = 0.5 - 0.5 * dmath::cos(TAU * i as f64 / n);
            let ph = TAU * f * i as f64 / SRF;
            re += v * w * dmath::cos(ph);
            im += v * w * dmath::sin(ph);
        }
        10.0 * dmath::log10(((re * re + im * im) / (n * n)).max(1e-30))
    }

    /// The pitch near `midi` that is strongest over `a..b`, cents from it.
    fn cents(x: &[f64], midi: f64, a: f64, b: f64) -> f64 {
        (-70..=70)
            .map(|c| f64::from(c) * 5.0)
            .map(|c| (c, at(x, synth::mtof(midi + c / 100.0), a, b)))
            .fold((0.0, f64::MIN), |m, v| if v.1 > m.1 { v } else { m })
            .0
    }

    fn all() -> Vec<(&'static str, Vec<f64>)> {
        vec![
            ("mm-HM", mm_hm(55.0, 60.0, 0.215)),
            ("NUH-uh", nuh_uh(60.0, 55.0, 0.225)),
            ("baa", baa(60.0)),
            ("arf", arf(62.0)),
            ("growl", growl(53.0, 0.8)),
            ("snap", snap(53.0)),
            ("a blow", trimmed(blow(0.26, 150.0, 52.0, 2), 1e-5, 1e-5)),
            ("a cap", wool(0.0, 3)),
            ("a ball", wool(1.0, 4)),
            ("in", breath(0.6, true, 5)),
            ("out", breath(0.6, false, 6)),
            ("z", bubble(700.0, 0.05)),
            ("cork", bubble(260.0, 0.09)),
            ("sand", sand(0.6, 0.9, 7)),
            ("writing", writing(1.0, 0.11, 8)),
            ("sheet", sheet(65.0, 1.0, 9)),
            ("screech", screech(79.0, 0.26, 10)),
            ("knock", knock(0.5, 11)),
            ("deeper", deeper(&bars::step(60.0, 0.8, 0.5))),
        ]
    }

    /// Finite, under 1, from silence to silence, and nothing in it off centre.
    #[test]
    fn every_noise_is_whole() {
        for (what, x) in all() {
            assert!(x.iter().all(|v| v.is_finite()), "{what}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((0.5..=TOP + 1e-9).contains(&peak), "{what}: peaks at {peak}");
            assert!(x[0].abs() < 0.01 && x[x.len() - 1].abs() < 0.01, "{what}: has an edge");
            let mean = x.iter().sum::<f64>() / x.len() as f64;
            assert!(mean.abs() < 0.012, "{what}: off centre by {mean}");
        }
    }

    #[test]
    fn odd_asks_stay_whole() {
        for x in [
            growl(53.0, 0.0),
            growl(53.0, 1e9),
            sand(0.0, 0.0, 1),
            writing(0.0, 0.0, 1),
            breath(-1.0, true, 1),
            bubble(500.0, 0.0),
            sheet(60.0, 9.0, 1),
            screech(80.0, 0.0, 1),
            upto(vec![1.0; 100], -3.0, 0.1),
            glide(&[], 0.1, |_| 0.0),
        ] {
            assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        }
    }

    /// Yes goes up and no goes down, each on the bars it is given.
    #[test]
    fn it_says_yes_upwards_and_no_downwards() {
        let yes = mm_hm(55.0, 60.0, 0.215);
        assert!(cents(&yes, 55.0, 0.05, 0.16).abs() <= 40.0);
        assert!(cents(&yes, 60.0, 0.4, 0.58).abs() <= 10.0);
        let no = nuh_uh(60.0, 55.0, 0.225);
        assert!(cents(&no, 60.0, 0.05, 0.16).abs() <= 60.0);
        assert!(cents(&no, 55.0, 0.3, 0.42).abs() <= 60.0);
        // two syllables with the throat shut between them
        assert!(level(&no, 0.18, 0.215) < level(&no, 0.05, 0.16) - 20.0);
    }

    #[test]
    fn a_baa_shakes_and_sinks() {
        let x = baa(60.0);
        assert!(cents(&x, 60.0, 0.1, 0.25) > cents(&x, 60.0, 0.42, 0.56) + 120.0);
        // the shake: as loud and as soft as its eight and a half waves a second say
        let (top, low) = (level(&x, 0.225, 0.245), level(&x, 0.284, 0.304));
        assert!(top > low + 4.0, "{top} {low}");
    }

    /// The sand hisses, thins out and lies still before the sheet goes up.
    #[test]
    fn the_sand_settles() {
        let x = sand(1.0, 0.85, 3);
        assert!(level(&x, 0.05, 0.25) > level(&x, 0.55, 0.75) + 6.0);
        assert!(level(&x, 0.9, 1.0) < level(&x, 0.05, 0.25) - 50.0);
    }

    /// Every sheet a telephone can play: something of it over 250 Hz; and nothing in it that hisses.
    #[test]
    fn the_sheet_is_low_but_not_only_low() {
        let x = sheet(58.0, 1.0, 5);
        let over = level(&synth::hp(&x, 250.0, 4), 0.0, 0.4) - level(&x, 0.0, 0.4);
        assert!((-20.0..-5.0).contains(&over), "{over}");
        assert!(level(&synth::hp(&x, 2500.0, 4), 0.0, 0.4) < level(&x, 0.0, 0.4) - 40.0);
    }

    /// Funny, not painful: most of it lies under 3 kHz.
    #[test]
    fn the_screech_has_no_edge() {
        let x = screech(79.0, 0.26, 4);
        let over = level(&synth::hp(&x, 3500.0, 4), 0.0, 0.26) - level(&x, 0.0, 0.26);
        assert!(over < -14.0, "{over}");
    }
}

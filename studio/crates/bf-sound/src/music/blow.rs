//! The drums, glass and bells of Bar Fight's blows (design `r09-sound.md` 3.3 and 3.4 of the better version). A blow's
//! kit is chosen by how heavy its instrument is ([`Weight`]), never by its damage: a harp's light tap and a tuba's
//! whole kit are told apart with the eyes shut. Every low sound here also carries overtones at 90 to 400 Hz and a
//! click of a few milliseconds, so a phone that plays nothing under 150 Hz still gives the blow.
//!
//! Every sound is a pure function of its arguments: the noise has fixed seeds.

use bf_core::dmath::{self, PI};

use crate::dsp::{self, FilterKind, butter_sos};
use crate::polish::blows::SPEAKS;
use crate::{SRF, synth};

/// How heavy an instrument's blow is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weight {
    /// A kick and a cross-stick: a flute, a harp.
    Light,
    /// A big kick and a snare: most.
    #[default]
    Middle,
    /// The same with a boom under it: a tuba, a timpani.
    Heavy,
}

/// What a blow's kit is made of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kit {
    pub weight: Weight,
    /// A snare (a light instrument's cross-stick) on it.
    pub snare: bool,
    /// The low boom under it.
    pub boom: bool,
    /// How long its cymbal rings, seconds (0: none).
    pub crash: f64,
    /// A low drum rolling on under it and dying away, seconds (0: none).
    pub roll: f64,
    /// A dry block of wood: only cover was hit.
    pub wood: bool,
    /// Low tom in place of the snare: a ring that rolls over the balls.
    pub tom: bool,
    /// Buried: nothing of it over a thousand hertz.
    pub dull: bool,
    /// The band's own kick and snare, where it has a drummer: what makes a blow this theme's.
    pub drummer: Vec<Vec<f64>>,
}

/// The levels of a blow's parts beside each other (the sketch the design was tuned on).
const KICK: f64 = 0.60;
const SNARE: f64 = 0.30;
const STICK: f64 = 0.50;
const BOOM: f64 = 0.50;
const CRASH: f64 = 0.24;
const TOM: f64 = 0.40;
const WOOD: f64 = 0.40;
/// How much of the kit is the theme's own drummer.
const DRUMMER: f64 = 0.45;
/// The seeds of the cymbal's two sides, of the click and of the stick.
const CYMBAL: [u64; 2] = [51, 52];
const CLICK: u64 = 53;
const TAP: u64 = 54;

fn frames(seconds: f64) -> usize {
    (seconds.max(0.0) * SRF) as usize
}

/// `x` at its peak, 1; silence stays silence.
fn at_peak(x: &[f64]) -> Vec<f64> {
    let top = x.iter().fold(0.0, |m: f64, v| m.max(v.abs()));
    x.iter().map(|v| if top > 0.0 { v / top } else { 0.0 }).collect()
}

/// A struck low drum: a sine falling from `f0` to `f1` Hz in about `fall` seconds and dying in about `decay`, with the
/// overtones and the click a phone gives in its place.
fn drum(seconds: f64, f0: f64, f1: f64, fall: f64, decay: f64) -> Vec<f64> {
    let n = frames(seconds);
    let noise = synth::noise(CLICK, n);
    let mut phase = 0.0;
    let low: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            phase += 2.0 * PI * (f1 + (f0 - f1) * dmath::exp(-t / fall)) / SRF;
            dmath::sin(phase) * dmath::exp(-t / decay)
        })
        .collect();
    let bent: Vec<f64> = low.iter().map(|v| dmath::tanh(4.0 * v)).collect();
    let bent = dsp::sosfilt(&butter_sos(FilterKind::Bp, &[90.0, 420.0], 2, SRF), &bent);
    let end = frames(0.01).min(n);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let out = ((n - i) as f64 / end.max(1) as f64).min(1.0);
            (low[i] + 0.45 * bent[i] + 0.3 * noise[i] * dmath::exp(-t / 0.004)) * out
        })
        .collect()
}

/// The big kick of every blow.
fn kick() -> Vec<f64> {
    drum(0.5, 140.0, 38.0, 0.04, 0.22)
}

/// The boom under a heavy one.
fn boom() -> Vec<f64> {
    drum(0.9, 150.0, 45.0, 0.03, 0.32)
}

/// A low tom.
fn tom() -> Vec<f64> {
    drum(0.35, 170.0, 88.0, 0.05, 0.12)
}

/// A stick laid across the snare: a short knock.
fn stick() -> Vec<f64> {
    let n = frames(0.12);
    let noise = dsp::sosfilt(
        &butter_sos(FilterKind::Bp, &[1200.0, 6000.0], 2, SRF),
        &synth::noise(TAP, n),
    );
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            dmath::sin(2.0 * PI * 1650.0 * t) * dmath::exp(-t / 0.012) * 0.6
                + dmath::sin(2.0 * PI * 415.0 * t) * dmath::exp(-t / 0.03) * 0.6
                + noise[i] * dmath::exp(-t / 0.008) * 0.5
        })
        .collect()
}

/// A dry block of wood.
pub fn wood() -> Vec<f64> {
    let n = frames(0.14);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let body = dmath::sin(2.0 * PI * 940.0 * t) + 0.5 * dmath::sin(2.0 * PI * 1510.0 * t);
            body * dmath::exp(-t / 0.022) * (t / 0.0005).min(1.0) / 1.5
        })
        .collect()
}

/// A cymbal, wide, `seconds` long.
fn cymbal(seconds: f64) -> Vec<[f64; 2]> {
    let n = frames(seconds);
    let high = butter_sos(FilterKind::Hp, &[4000.0], 2, SRF);
    let [l, r] = CYMBAL.map(|seed| dsp::sosfilt(&high, &synth::noise(seed, n)));
    let end = frames(0.02).min(n);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let g = dmath::exp(-t / (seconds * 0.35)) * 0.5 * ((n - i) as f64 / end.max(1) as f64).min(1.0);
            [l[i] * g, r[i] * g]
        })
        .collect()
}

/// `x` onto `to` from `t` seconds, at `gain`, `pan` from -1 (left) to 1; `to` grows as it has to.
fn lay(to: &mut Vec<[f64; 2]>, x: &[f64], t: f64, gain: f64, pan: f64) {
    let at = (t.max(0.0) * SRF).round() as usize;
    if to.len() < at + x.len() {
        to.resize(at + x.len(), [0.0; 2]);
    }
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
    let (l, r) = (gain * dmath::cos(a), gain * dmath::sin(a));
    for (o, v) in to[at..].iter_mut().zip(x) {
        o[0] += v * l;
        o[1] += v * r;
    }
}

/// `x` pressed together `by` so much: what is soft in it comes up to what is loud, its peak stays.
pub fn press(x: &mut [[f64; 2]], by: f64) {
    let top = x.iter().flatten().fold(0.0, |m: f64, v| m.max(v.abs()));
    if top <= 0.0 {
        return;
    }
    let whole = dmath::tanh(by);
    for v in x.iter_mut().flatten() {
        *v = top * dmath::tanh(by * *v / top) / whole;
    }
}

/// How much of a kit's middle goes where an instrument strikes with it ([`part`]): half, 6 dB.
const PARTED: f64 = 0.5;

/// The kit `x` with its middle parted, where the ear tells one instrument from another ([`SPEAKS`]): it keeps its
/// thump and its crack, and the strike speaks between them.
pub fn part(x: &[[f64; 2]]) -> Vec<[f64; 2]> {
    if x.is_empty() {
        return Vec::new();
    }
    let middle = dsp::sosfilt_stereo(&butter_sos(FilterKind::Bp, &[SPEAKS.0, SPEAKS.1], 1, SRF), x);
    let less = |v: &f64, m: &f64| v - PARTED * m;
    x.iter()
        .zip(&middle)
        .map(|(f, m)| [less(&f[0], &m[0]), less(&f[1], &m[1])])
        .collect()
}

/// A blow's kit as one sound.
pub fn kit(k: &Kit) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    lay(&mut out, &kick(), 0.0, KICK, 0.0);
    if k.boom {
        lay(&mut out, &boom(), 0.0, BOOM, 0.0);
    }
    if k.snare && !k.tom {
        if k.weight == Weight::Light {
            lay(&mut out, &stick(), 0.0, STICK, 0.0);
        } else {
            lay(&mut out, &synth::snare(0.11), 0.0, SNARE, 0.0);
        }
    }
    if k.tom {
        lay(&mut out, &tom(), 0.0, TOM, 0.0);
    }
    if k.wood {
        lay(&mut out, &wood(), 0.0, WOOD, 0.0);
    }
    for (i, x) in k.drummer.iter().enumerate() {
        // the snare only where the blow has one, and never on a light instrument's
        if i == 0 || (k.snare && !k.tom && k.weight != Weight::Light) {
            lay(
                &mut out,
                &at_peak(x),
                0.0,
                DRUMMER * if i == 0 { KICK } else { SNARE },
                0.0,
            );
        }
    }
    if k.crash > 0.0 {
        let c = cymbal(k.crash);
        if out.len() < c.len() {
            out.resize(c.len(), [0.0; 2]);
        }
        for (o, v) in out.iter_mut().zip(&c) {
            o[0] += CRASH * v[0];
            o[1] += CRASH * v[1];
        }
    }
    if k.roll > 0.0 {
        // a drum roll: sixteen strokes a second, dying away
        let strokes = (k.roll * 16.0).round().max(1.0) as usize;
        let x = tom();
        for i in 1..=strokes {
            let left = 1.0 - i as f64 / (strokes + 1) as f64;
            let pan = if i % 2 == 0 { 0.15 } else { -0.15 };
            lay(&mut out, &x, i as f64 / 16.0, 0.32 * left * left, pan);
        }
    }
    if k.dull {
        out = dsp::sosfilt_stereo(&butter_sos(FilterKind::Lp, &[900.0], 4, SRF), &out);
    }
    out
}

/// A struck glass on the MIDI note `midi`: three partials of a bar that is free at both ends.
fn glass_note(midi: f64, seconds: f64) -> Vec<f64> {
    let n = frames(seconds);
    let f = synth::mtof(midi);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let part = |k: f64, g: f64, d: f64| {
                if f * k < 18_000.0 {
                    g * dmath::sin(2.0 * PI * f * k * t) * dmath::exp(-t / (seconds * d))
                } else {
                    0.0
                }
            };
            (part(1.0, 1.0, 0.33) + part(2.76, 0.5, 0.18) + part(5.4, 0.25, 0.08)) * (t / 0.001).min(1.0)
        })
        .collect()
}

/// How long the glass of a pop rings, and how far apart its pieces fall, seconds.
const GLASS: f64 = 0.9;
const PIECES: f64 = 0.035;

/// A ball's glass falling: the notes `midis` one after another, from the left to the right.
pub fn glass(midis: &[i32]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for (i, &m) in midis.iter().enumerate() {
        lay(
            &mut out,
            &glass_note(f64::from(m), GLASS),
            i as f64 * PIECES,
            1.0,
            -0.7 + 0.35 * i as f64,
        );
    }
    out
}

/// When a shell of glass gives way, seconds: it cracks, and cracks through.
const CRACKS: [f64; 3] = [0.0, 0.026, 0.061];

/// A shell of glass that breaks off a ball: it cracks, dry, and three pieces of it fall, the notes `midis`: shorter and
/// fewer than a whole ball's ([`glass`]), which has the ring.
pub fn shell(midis: [i32; 3]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    let n = frames(0.05);
    for (i, &t) in CRACKS.iter().enumerate() {
        let hiss = synth::bp(&synth::noise(71 + i as u64, n), 2400.0, 9000.0, synth::FILTER_O);
        let snap: Vec<f64> = (0..n)
            .map(|k| hiss[k] * dmath::exp(-(k as f64 / SRF) / 0.006))
            .collect();
        lay(&mut out, &snap, t, 1.6, -0.3 + 0.3 * i as f64);
    }
    for (i, &m) in midis.iter().enumerate() {
        let at = CRACKS[2] + 0.045 * (i + 1) as f64;
        lay(&mut out, &glass_note(f64::from(m), 0.3), at, 0.8, 0.4 - 0.4 * i as f64);
    }
    out
}

/// The same glass in slow motion, on the notes `midis`: a piece every `apart` seconds, and each rings longer.
pub fn glass_slowly(midis: &[i32], apart: f64) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    let last = midis.len().saturating_sub(1).max(1) as f64;
    for (i, &m) in midis.iter().enumerate() {
        let pan = -0.8 + 1.6 * i as f64 / last;
        lay(
            &mut out,
            &glass_note(f64::from(m), 1.6 * GLASS),
            i as f64 * apart,
            1.0,
            pan,
        );
    }
    out
}

/// `x` played `by` times as slowly: so much longer and so much lower, and nothing in it brighter than a slowed record.
pub fn slowed(x: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    if x.len() < 2 || by <= 0.0 {
        return Vec::new();
    }
    let at = |i: isize| x[i.clamp(0, x.len() as isize - 1) as usize];
    let n = (x.len() as f64 * by) as usize;
    let long: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let u = k as f64 / by;
            let (i, f) = (u.floor() as isize, u - u.floor());
            let p = [at(i - 1), at(i), at(i + 1), at(i + 2)];
            // (a cubic through the four samples around it: a straight line between two would hiss)
            [0, 1].map(|c| {
                let [a, b, d, e] = p.map(|f| f[c]);
                b + 0.5 * f * (d - a + f * (2.0 * a - 5.0 * b + 4.0 * d - e + f * (3.0 * (b - d) + e - a)))
            })
        })
        .collect();
    let top = (0.45 * SRF / by.max(1.0)).min(0.45 * SRF);
    dsp::sosfilt_stereo(&butter_sos(FilterKind::Lp, &[top], 4, SRF), &long)
}

/// `x` cut off after `seconds`, the last `fade` of them dying away.
pub fn cut(x: &mut Vec<[f64; 2]>, seconds: f64, fade: f64) {
    let (n, out) = (frames(seconds).min(x.len()), frames(fade).max(1));
    if n < x.len() {
        x.truncate(n);
        for (i, f) in x.iter_mut().rev().take(out).enumerate() {
            let g = i as f64 / out as f64;
            *f = [f[0] * g, f[1] * g];
        }
    }
}

/// The seeds of a board's air and of its weight.
const BOARD: [u64; 2] = [81, 82];

/// A big wooden board that sweeps by from the left to the right in `seconds`: the air it moves, brightest as it is in
/// the middle, and its weight under it.
pub fn board(seconds: f64) -> Vec<[f64; 2]> {
    let n = frames(seconds);
    let [air, weight] = BOARD.map(|seed| synth::noise(seed, n));
    let weight = dsp::sosfilt(&butter_sos(FilterKind::Bp, &[70.0, 260.0], 2, SRF), &weight);
    // (a band that moves with it: one step of a state filter a sample)
    let (mut low, mut band) = (0.0, 0.0);
    (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let near = dmath::sin(PI * u);
            let f = 2.0 * dmath::sin(PI * (350.0 + 2600.0 * near * near) / SRF);
            low += f * band;
            band += f * (air[i] - low - 0.9 * band);
            let x = (0.5 * band + 1.6 * weight[i]) * near * near;
            let a = u * PI / 2.0;
            [x * dmath::cos(a), x * dmath::sin(a)]
        })
        .collect()
}

/// A heart as one hears one's own: two dull thuds, the second softer.
pub fn heart() -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    lay(&mut out, &drum(0.3, 92.0, 48.0, 0.03, 0.10), 0.0, 1.0, 0.0);
    lay(&mut out, &drum(0.25, 78.0, 44.0, 0.03, 0.08), 0.17, 0.6, 0.0);
    dsp::sosfilt_stereo(&butter_sos(FilterKind::Lp, &[520.0], 2, SRF), &out)
}

/// How a drone throbs where time runs as it does, a beat; how far down it slides as time slows, and how long that takes.
const THROBS: f64 = 6.0;
const DROPS: (f64, f64) = (12.0, 1.1);

/// The drone of a room in which time slows down: `beats` beats of `beat` seconds on the MIDI note `midi`. It slides
/// down an octave into it and up again at the end, as a record does under a hand, and its throb is as slow as `pace` (how
/// fast time runs, 1 its own speed, so many beats after the start) says.
pub fn drone(midi: i32, beats: f64, beat: f64, pace: &dyn Fn(f64) -> f64) -> Vec<[f64; 2]> {
    let n = frames(beats * beat);
    let ease = |u: f64| {
        let u = u.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let (mut phase, mut throb) = ([0.0; 2], 0.0);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF / beat;
            let (into, out) = (ease(t / DROPS.1), ease((beats - t) / (DROPS.1 / 2.0)));
            let up = DROPS.0 * (1.0 - into.min(out));
            let hz = synth::mtof(f64::from(midi) + up);
            throb += 2.0 * PI * THROBS * pace(t) / (beat * SRF);
            let g =
                (0.68 + 0.32 * dmath::cos(throb)) * (t * beat / 0.04).min(1.0) * ((beats - t) * beat / 0.06).min(1.0);
            [0, 1].map(|c| {
                // (the two sides a hair apart: it is wide, and it beats)
                phase[c] += 2.0 * PI * hz * [0.9985, 1.0015][c] / SRF;
                let tone: f64 = (1..=9)
                    .map(|k| dmath::sin(f64::from(k) * phase[c]) / f64::from(k))
                    .sum();
                0.4 * g * tone
            })
        })
        .collect()
}

/// Two glasses that meet, on the notes `midis`: hard on the rim, and both ring.
pub fn clink(midis: [i32; 2]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for (i, &m) in midis.iter().enumerate() {
        // (never quite at once)
        lay(
            &mut out,
            &glass_note(f64::from(m), 0.7),
            0.009 * i as f64,
            1.0,
            [-0.35, 0.35][i],
        );
    }
    out
}

/// Bells one after another: `midis`, `apart` seconds from one to the next.
pub fn bells(midis: &[i32], apart: f64) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for (i, &m) in midis.iter().enumerate() {
        lay(&mut out, &glass_note(f64::from(m), 1.1), i as f64 * apart, 1.0, 0.0);
    }
    out
}

/// One stroke of a timpani on the MIDI note `midi`.
pub fn timpani(midi: i32) -> Vec<[f64; 2]> {
    let n = frames(1.1);
    let f = synth::mtof(f64::from(midi));
    let x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let modes = [
                (1.0, 1.0, 0.42),
                (1.5, 0.6, 0.30),
                (1.98, 0.42, 0.22),
                (2.44, 0.28, 0.16),
            ];
            let body: f64 = modes
                .iter()
                .map(|&(k, g, d)| g * dmath::sin(2.0 * PI * f * k * t) * dmath::exp(-t / d))
                .sum();
            body * (t / 0.002).min(1.0) * ((n - i) as f64 / 480.0).min(1.0)
        })
        .collect();
    let mut out = Vec::new();
    lay(&mut out, &x, 0.0, 0.5, 0.0);
    out
}

/// One dull stroke of a big bass drum, far away.
pub fn bass_drum() -> Vec<[f64; 2]> {
    let x = drum(1.0, 88.0, 44.0, 0.05, 0.28);
    let mut out = Vec::new();
    lay(&mut out, &x, 0.0, 0.8, 0.0);
    dsp::sosfilt_stereo(&butter_sos(FilterKind::Lp, &[420.0], 2, SRF), &out)
}

/// One stroke of a snare: a pick-up into what follows.
pub fn snare() -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    lay(&mut out, &synth::snare(0.07), 0.0, 0.6, 0.0);
    out
}

/// The dry tick of stop time: the rim of a drum, hardly there.
pub fn tick() -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    lay(&mut out, &stick(), 0.0, 0.5, 0.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heard;

    /// A blow is heard on a phone, whatever its weight: what a phone plays of its first instant is no more than 14 dB
    /// under the whole, as the ear weighs both.
    #[test]
    fn a_blow_reaches_a_phone() {
        for weight in [Weight::Light, Weight::Middle, Weight::Heavy] {
            let x = kit(&Kit {
                weight,
                snare: true,
                boom: weight == Weight::Heavy,
                ..Kit::default()
            });
            let first = heard::span(&x, 0.0, 0.18);
            let power = |x: &[[f64; 2]]| -> f64 { heard::k_weight(x).iter().flatten().map(|v| v * v).sum() };
            let loss = 10.0 * dmath::log10(power(first) / power(&heard::phone(first)));
            assert!(loss < 14.0, "{weight:?}: {loss:.1} dB");
        }
    }

    /// A slowed blow is an octave lower and as long again.
    #[test]
    fn a_slowed_blow_is_an_octave_lower() {
        let x: Vec<[f64; 2]> = (0..frames(0.5))
            .map(|i| [dmath::sin(2.0 * PI * 880.0 * i as f64 / SRF); 2])
            .collect();
        let slow = slowed(&x, 2.0);
        assert_eq!(slow.len(), 2 * x.len());
        assert!(heard::share(&slow, (400.0, 480.0)) > 0.95);
    }

    /// A board goes by from the left to the right, loudest in the middle of its way.
    #[test]
    fn a_board_goes_by_from_left_to_right() {
        let x = board(0.45);
        let of = |from: f64, to: f64| -> [f64; 2] {
            let part = heard::span(&x, from, to);
            [0, 1].map(|c| part.iter().map(|f| f[c] * f[c]).sum())
        };
        let (first, middle, last) = (of(0.0, 0.15), of(0.15, 0.3), of(0.3, 0.45));
        assert!(first[0] > 2.0 * first[1] && last[1] > 2.0 * last[0]);
        assert!(middle[0] + middle[1] > first[0] + first[1] + last[0] + last[1]);
    }

    /// The drone reaches a phone: what a phone plays of it is no more than 14 dB under the whole.
    #[test]
    fn a_drone_reaches_a_phone() {
        let x = drone(36, 4.0, 0.48, &|_| 0.5);
        let power = |x: &[[f64; 2]]| -> f64 { heard::k_weight(x).iter().flatten().map(|v| v * v).sum() };
        let loss = 10.0 * dmath::log10(power(&x) / power(&heard::phone(&x)));
        assert!(loss < 14.0, "{loss:.1} dB");
    }

    /// A buried blow has nothing bright.
    #[test]
    fn a_dull_blow_is_dull() {
        let made = |dull| {
            kit(&Kit {
                snare: true,
                dull,
                ..Kit::default()
            })
        };
        let bright = |x: &[[f64; 2]]| heard::share(x, (1500.0, 20_000.0));
        assert!(bright(&made(true)) < 0.1 * bright(&made(false)));
    }
}

//! The BASS TROMBONE's voice: a Studio voice (no Python kit reference), built from how the instrument works.
//!
//! A bass trombone is the trombone's own nine feet of tube (2.7 m, in B flat) with a wider bore (14.3 mm against
//! 13.9), a much bigger bell and mouthpiece, and two valves beside the slide (F and G flat, D together) that fill the
//! gap between the tenor's low E and its pedals. So its note stands on a stronger fundamental than the trombone's, with
//! a low ring (the deep cup and the wide bell: about 330 Hz) in place of the tenor's bright one, and it is slower to
//! speak, because there is more lip and more air to move. Blown hard, the long cylinder steepens the wave and the note
//! turns to brass all at once: soft is dark, loud blares. A phone plays nothing much under 100 Hz, so the low notes
//! carry their weight in the second to the eighth harmonic, as the real bell does (it hardly radiates a pedal's
//! fundamental either).
//!
//! The voice draws no noise: the shared stream is left where it was.

use bf_core::dmath::{self, PI};
use bf_sound::dsp;
use bf_sound::voice::engine2::brass::BrassParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::pp::{self, SRF};
use bf_sound::voice::real::Rework;
use bf_sound::voice::{PpNoise, Voice};

/// Its register: B flat 1, the first pedal, to F 4 (the roster's; the instrument itself goes on down to the pedal F or
/// so and up past B flat 4).
pub const REGISTER: (i32, i32) = (34, 65);

/// The Composed arrangement's BASS TROMBONE: its own note (its overtones are built from the instrument's parts, not
/// corrected toward a recording), with a real horn's slower start and quicker stop, its repeats a little different
/// each time.
pub const REWORK: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.04,
    stop: 0.045,
    keep_shape: false,
    tail: &[],
};

/// The Composed arrangement's BASS TROMBONE (Voice Engine 2): built from how it works, on the brass engine, Bn1, the
/// bass trombone in B flat with its two valves: the tenor's length of tube, a wider bore, bell and mouthpiece, so
/// darker, broader and slower to speak, and a blare when it is pushed, with every technique it has (the slide's
/// glides, smears, falls and doits; growl and flutter; the straight, cup, harmon, plunger and practice mutes; a stopped
/// note is an open one), in a light room of its own that lets the pedals through. Classic keeps the note below.
pub static ENGINE2: Instrument = Instrument::built(
    "BASS TROMBONE",
    Parts::Brass(BrassParts::BN1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 3.0,
            under: 14.0,
            hp: 90.0,
        }),
        amp: None,
    },
);

/// The BASS TROMBONE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct BassTromboneVoice;

impl Voice for BassTromboneVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&btb(pp::midi_hz(midi), dur, vel))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn rework(&self) -> Option<&'static Rework> {
        Some(&REWORK)
    }

    fn name(&self) -> &str {
        "BASS TROMBONE"
    }

    /// Down to -0.14 s: the tone is `int((dur + .14) * SR)` samples.
    fn can_hold(&self, dur: f64) -> bool {
        pp::has_len(dur + 0.14)
    }
}

/// `x` clipped to 0..1 (a NaN stays NaN).
fn clip01(x: f64) -> f64 {
    if x.is_nan() { x } else { x.clamp(0.0, 1.0) }
}

/// `int((dur + .14) * SR)` samples at 44,100 Hz of a note at `f` Hz held for `dur` seconds at velocity `v`: up to 56
/// harmonics (those up to 8 kHz) summed with a dark and a bright set of weights, both lifted round the big cup and
/// bell's low ring, and blended by the note's own level to a power, so it stays dark until it is pushed and then blares;
/// a scoop up into the pitch, a slow, slight vibrato from 0.35 s, a broad tongue and a 50 ms release after the held
/// length.
///
/// # Panics
/// When `dur` is not a number, or so far below -0.14 s that the note has a negative number of samples.
pub fn btb(f: f64, dur: f64, v: f64) -> Vec<f64> {
    let (att, vib, vrate, scoop, scoop_t) = (0.032, 0.002, 5.0, 0.018, 0.03);
    let n = pp::len(dur + 0.14);
    let t = pp::tt(n);
    let env: Vec<f64> = t
        .iter()
        .map(|&t| {
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.05) };
            let tongue = dmath::pow(clip01(t / att), 1.4);
            tongue * hold * (0.9 + 0.1 * dmath::exp(-t * 5.0))
        })
        .collect();
    let wobble = 2.0 * PI * vrate;
    let fr: Vec<f64> = t
        .iter()
        .map(|&t| {
            let up = 1.0 - scoop * dmath::exp(-t / scoop_t);
            f * up * (1.0 + vib * dmath::sin(wobble * t) * clip01((t - 0.35) / 0.3))
        })
        .collect();
    let ph: Vec<f64> = dsp::cumsum(&fr).iter().map(|&c| 2.0 * PI * c / SRF).collect();
    let (mut dark, mut brt) = (vec![0.0; n], vec![0.0; n]);
    let (mut sd, mut sb) = (0.0, 0.0);
    // a ring: `g` more at `c` Hz, falling away over `w` octaves on both sides
    let ring = |fk: f64, c: f64, w: f64, g: f64| 1.0 + g * dmath::exp(-dmath::pow(dmath::log2(fk / c) / w, 2.0));
    for k in 1..57 {
        let kf = f64::from(k);
        let fk = f * kf;
        if fk > 8000.0 {
            break;
        }
        // the deep cup and the wide bell ring low; the brass of the blare rings a good deal higher
        let low = ring(fk, 330.0, 1.0, 1.0);
        let a1 = low * dmath::exp(-kf / 1.8) / dmath::pow(kf, 0.9);
        let a2 = low * ring(fk, 1400.0, 0.9, 1.6) * dmath::exp(-kf / 11.0) / dmath::pow(kf, 0.8);
        let shift = 0.2 * kf;
        for i in 0..n {
            let s = dmath::sin(kf * ph[i] + shift);
            dark[i] += a1 * s;
            brt[i] += a2 * s;
        }
        sd += a1;
        sb += a2;
    }
    (0..n)
        .map(|i| {
            let mb = dmath::pow(clip01(env[i] * v), 2.8);
            let x = dark[i] / sd * (1.0 - mb) + brt[i] / sb * mb;
            x * env[i] * v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_is_its_note_at_48k_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let note = BassTromboneVoice.note(&mut noise, 53.0, 0.8, 0.25);
        let raw = btb(pp::midi_hz(53.0), 0.25, 0.8);
        assert_eq!(note, pp::to_48k(&raw));
        // int((dur + .14) * 44100) samples
        assert_eq!(raw.len(), 17199);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!(
            (BassTromboneVoice.register(), BassTromboneVoice.name()),
            (REGISTER, "BASS TROMBONE")
        );
        assert!(BassTromboneVoice.can_hold(0.0) && !BassTromboneVoice.can_hold(-0.2));
        assert!(BassTromboneVoice.reworked());
        let (a, b) = (
            BassTromboneVoice.note_real(&mut noise, 53.0, 0.8, 0.25, 0),
            BassTromboneVoice.note_real(&mut noise, 53.0, 0.8, 0.25, 1),
        );
        assert_eq!(a.len(), b.len());
        assert!(a != b && b.iter().all(|x| x.is_finite()));
        assert_eq!(raw[0], 0.0);
        let peak = raw.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!((0.2..1.2).contains(&peak), "{peak}");
    }

    /// Louder is brassier: the upper half of the note's energy grows against the whole when it is played harder.
    #[test]
    fn louder_is_brassier() {
        let share = |v: f64| {
            let x = btb(pp::midi_hz(50.0), 0.4, v);
            let d: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
            let e = |y: &[f64]| y.iter().map(|s| s * s).sum::<f64>();
            e(&d) / e(&x)
        };
        assert!(share(1.0) > share(0.3) * 1.5, "{} {}", share(0.3), share(1.0));
    }

    /// It is not a big tenor: on the tenor's own notes, played alike, its energy sits lower, and it speaks later.
    #[test]
    fn the_classic_note_is_darker_and_slower_than_the_trombones() {
        let mut noise = PpNoise::start();
        let tenor = crate::fighters::trombone::voice().expect("the trombone's voice");
        let ours = BassTromboneVoice;
        // energy of the difference against the energy: the mean square frequency
        let edge = |x: &[f64]| {
            let e = |y: &[f64]| y.iter().map(|s| s * s).sum::<f64>();
            e(&x.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()) / e(x)
        };
        for m in [53.0, 57.0, 62.0] {
            let a = ours.note(&mut noise, m, 0.6, 0.4);
            let b = tenor.note(&mut noise, m, 0.6, 0.4);
            assert!(edge(&a) < 0.8 * edge(&b), "{m}: {} against {}", edge(&a), edge(&b));
            // the level of the first 25 ms against the held note's
            let starts = |x: &[f64]| {
                let level = |y: &[f64]| (y.iter().map(|s| s * s).sum::<f64>() / y.len() as f64).sqrt();
                level(&x[..1200]) / level(&x[7200..14400])
            };
            assert!(starts(&a) < starts(&b), "{m}: {} against {}", starts(&a), starts(&b));
        }
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = BassTromboneVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Brass(BrassParts::BN1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

//! OPHICLEIDE's voice, built from how the instrument works (a Studio voice: no recording is matched).
//!
//! - **The lips** buzz into a cup mouthpiece: a full harmonic series whose upper partials grow with how hard it is
//!   blown, and a pitch that is never quite still (a slow wander, a small scoop up into the note).
//! - **The bore** is a wide brass cone, so the fundamental is strong and the tone is round and vocal: two soft
//!   peaks, near 430 Hz and 1,100 Hz, like a sung "aw".
//! - **The keys.** Only a few notes sound through the whole tube and out of the bell (the harmonics of its bottom
//!   notes, B and C); every other note speaks through an open tone hole part-way up. Those keyed notes are a little
//!   veiled: the holes let less of the upper partials out, and some air hisses at the hole. So the instrument is
//!   uneven from note to note, which is its character ([`veil`]).
//! - **The start** is soft, the middle woolly, and pushed hard it barks: the tone folds over and the upper peak
//!   jumps out.
//!
//! Its techniques ([`Art`]) are all here for its part to play: a held note, a tongued one, the bark, flutter-tongue,
//! a lip bend into the note, and the key clap (the big pads slapped shut on the tube, which rings at the note
//! fingered). Made at 48,000 Hz directly; it draws no noise from the shared stream (its breath is seeded by the
//! note).

use bf_core::dmath::{self, PI};
use bf_sound::synth;
use bf_sound::voice::engine2::brass::BrassParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::{PpNoise, Voice};

/// The bass ophicleide in C: B1 to C5.
pub const REGISTER: (i32, i32) = (35, 72);

/// Samples a second.
const SR: f64 = 48_000.0;
/// The release after the held length, in seconds.
const RELEASE: f64 = 0.08;
/// The notes that sound through the whole tube: the harmonics of its bottom C (the B a semitone under each is the
/// same tube with the bell key shut).
const OPEN_TUBE: [i32; 9] = [36, 48, 55, 60, 64, 67, 70, 72, 74];

/// How a note is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Art {
    /// A held note with a soft start.
    Sustain,
    /// A tongued note: a quick, clear start and a little decay.
    Tongued,
    /// Blown as hard as it goes: the bark.
    Bark,
    /// Flutter-tongue: a rolled, growling note.
    Flutter,
    /// A lip bend: the note starts this many semitones off (negative is below) and is pulled into pitch while it
    /// swells.
    Bend(f64),
}

/// How veiled the note `m` is, 0 (it sounds through the whole tube and the bell) to 1 (it speaks through a tone
/// hole a long way up the tube).
pub fn veil(m: f64) -> f64 {
    let m = m.round() as i32;
    let base = OPEN_TUBE.iter().rev().find(|&&b| b <= m + 1).copied().unwrap_or(36);
    // the B under an open-tube note is that tube with the bell key shut: as clear as it
    let steps = (m - base).max(0);
    if steps == 0 {
        0.0
    } else {
        (0.3 + 0.12 * f64::from(steps)).min(1.0)
    }
}

/// What the bore and the open holes let through at `hz`, for a note veiled by `veil`.
fn bore(hz: f64, veil: f64) -> f64 {
    let peak = |c: f64, w: f64| dmath::exp(-dmath::pow((hz - c) / w, 2.0));
    let cut = 1900.0 - 800.0 * veil;
    let roll = 1.0 / (1.0 + dmath::pow(hz / cut, 4.0));
    (1.0 + 0.9 * peak(430.0, 260.0) + (0.55 - 0.3 * veil) * peak(1100.0, 340.0)) * roll
}

/// One note of MIDI note `m` at velocity `vel`, held `dur` seconds and then released, played as `art`.
pub fn tone(m: f64, vel: f64, dur: f64, art: Art) -> Vec<f64> {
    let dur = dur.max(0.0);
    let n = ((dur + RELEASE + 0.06) * SR) as usize;
    if n == 0 {
        return Vec::new();
    }
    let f = synth::mtof(m);
    let v = vel.clamp(0.0, 1.2);
    let veil = veil(m);
    let seed = (m.round() as i64).rem_euclid(128) as u64 * 31 + 7;
    let raw = synth::noise(seed, n);
    // the lips' slow wander and the air at the holes
    let wander = synth::lp(&raw, 9.0, 2);
    let hiss = synth::bp(&raw, 500.0, 3200.0, 2);
    let (attack, push) = match art {
        Art::Tongued => (0.012, v),
        Art::Bark => (0.016, (v * 1.35).min(1.3)),
        _ => (0.05 - 0.02 * v.min(1.0), v),
    };
    // the level: the start, the hold (a tongued note sinks a little, a bend swells), the release
    let env: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SR;
            let rise = dmath::pow((t / attack).min(1.0), 1.3);
            let shape = match art {
                Art::Tongued => 0.72 + 0.28 * dmath::exp(-t / 0.09),
                Art::Bark => 0.85 + 0.15 * dmath::exp(-t / 0.12),
                Art::Bend(_) => 0.45 + 0.55 * (t / dur.max(1e-6)).min(1.0),
                Art::Flutter => 0.75 + 0.25 * dmath::sin(2.0 * PI * 23.0 * t),
                Art::Sustain => 0.92 + 0.08 * dmath::exp(-t * 4.0),
            };
            let hold = if t < dur {
                1.0
            } else {
                dmath::exp(-(t - dur) / (RELEASE * 0.4))
            };
            rise * shape * hold
        })
        .collect();
    // the pitch: a scoop up into the note, the lips' wander, a late slow vibrato, and the bend
    let mut ph = 0.0;
    let phase: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / SR;
            let scoop = 1.0 - 0.012 * dmath::exp(-t / 0.035);
            let vib = 1.0 + 0.0035 * dmath::sin(2.0 * PI * 4.8 * t) * ((t - 0.35) / 0.4).clamp(0.0, 1.0);
            let drift = 1.0 + 0.0009 * wander[i] * 40.0;
            let bend = match art {
                Art::Bend(st) => {
                    let u = (t / (0.6 * dur).max(1e-6)).min(1.0);
                    dmath::pow(2.0, st * (1.0 - u) * (1.0 - u) / 12.0)
                }
                Art::Flutter => 1.0 + 0.004 * dmath::sin(2.0 * PI * 23.0 * t),
                _ => 1.0,
            };
            ph += 2.0 * PI * f * scoop * vib * drift * bend / SR;
            ph
        })
        .collect();
    // the partials: a dark set and a bright set of weights through the bore, blended by how hard it is blown
    let (mut dark, mut bright) = (vec![0.0; n], vec![0.0; n]);
    let (mut sd, mut sb) = (0.0, 0.0);
    for k in 1..=36u32 {
        let kf = f64::from(k);
        let hz = f * kf;
        if hz > 6000.0 {
            break;
        }
        let through = bore(hz, veil);
        let a1 = through * dmath::exp(-kf / 2.2) / dmath::pow(kf, 0.8) * if k == 1 { 1.3 } else { 1.0 };
        let a2 = through / dmath::pow(kf, 1.05 + 0.35 * veil);
        let shift = 0.37 * kf * kf;
        for i in 0..n {
            let s = dmath::sin(kf * phase[i] + shift);
            dark[i] += a1 * s;
            bright[i] += a2 * s;
        }
        sd += a1;
        sb += a2;
    }
    let (sd, sb) = (sd.max(1e-9), sb.max(1e-9));
    let fold = if art == Art::Bark { 3.2 } else { 0.7 + 1.1 * v.min(1.0) };
    (0..n)
        .map(|i| {
            let t = i as f64 / SR;
            let blow = (env[i] * push).clamp(0.0, 1.3);
            let mix = dmath::pow(blow.min(1.0), 1.5) * (0.85 - 0.25 * veil);
            let x = dark[i] / sd * (1.0 - mix) + bright[i] / sb * mix;
            // pushed, the tone folds over: the bark
            let x = dmath::tanh(x * fold) / dmath::tanh(fold) * 0.8;
            // air: a puff on the start, and a steady hiss at the open hole of a keyed note
            let air = hiss[i] * (0.05 * dmath::exp(-t / 0.03) + 0.006 + 0.022 * veil);
            (x + air) * env[i] * v * (1.0 - 0.12 * veil)
        })
        .collect()
}

/// A key clap: the big padded keys slapped shut, with the tube ringing at the note `m` fingered. About 0.2 s.
pub fn key_clap(m: f64, vel: f64) -> Vec<f64> {
    let n = (0.2 * SR) as usize;
    let f = synth::mtof(m);
    let seed = (m.round() as i64).rem_euclid(128) as u64 * 13 + 5;
    let slap = synth::lp(&synth::noise(seed, n), 2600.0, 2);
    let v = vel.clamp(0.0, 1.2);
    (0..n)
        .map(|i| {
            let t = i as f64 / SR;
            let pad = slap[i] * dmath::exp(-t / 0.011) * 0.9;
            let ring = (dmath::sin(2.0 * PI * f * t) + 0.45 * dmath::sin(2.0 * PI * 2.0 * f * t + 0.6))
                * dmath::exp(-t / 0.05)
                * 0.5;
            let knock = dmath::sin(2.0 * PI * 190.0 * t) * dmath::exp(-t / 0.018) * 0.35;
            (pad + ring + knock) * (t / 0.001).min(1.0) * v
        })
        .collect()
}

/// The Composed arrangement's OPHICLEIDE (Voice Engine 2, stage 6f): built from how it works, on the brass engine (the
/// lips a mass on a spring, the horn its resonances, the blare of the bore), Op1, the bass ophicleide in C: a wide
/// cone on a deep cup, its notes set by keys over big side holes (the fewest keys open), veiled and vocal, a note
/// through an open key brighter than one through the whole tube, each hole a little different, with every technique
/// it has (a half-opened key its half valve, the pads' clicks; it takes no mute), in a light room of its own
/// (`docs/studio/voice-engine-2-instruments.md`, "The new fighters"). Classic keeps the note below.
pub static ENGINE2: Instrument = Instrument::built(
    "OPHICLEIDE",
    Parts::Brass(BrassParts::OP1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 2.6,
            under: 14.0,
            hp: 120.0,
        }),
        amp: None,
    },
);

/// OPHICLEIDE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct OphicleideVoice;

impl Voice for OphicleideVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        tone(midi, vel, dur, Art::Sustain)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn name(&self) -> &str {
        "OPHICLEIDE"
    }

    /// Down to -0.05 s: the release alone is a note.
    fn can_hold(&self, dur: f64) -> bool {
        dur.is_finite() && dur > -0.05
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(x: &[f64]) -> f64 {
        x.iter().fold(0.0f64, |a, v| a.max(v.abs()))
    }

    /// The share of a note's energy above 1.2 kHz, by a plain high-pass.
    fn bright(x: &[f64]) -> f64 {
        let hi = synth::hp(x, 1200.0, 2);
        let e = |y: &[f64]| y.iter().map(|v| v * v).sum::<f64>();
        e(&hi) / e(x).max(1e-12)
    }

    #[test]
    fn a_note_sounds_and_ends() {
        let mut noise = PpNoise::start();
        let x = OphicleideVoice.note(&mut noise, 48.0, 0.9, 0.4);
        assert!(x.len() >= (0.45 * SR) as usize);
        assert!(x.iter().all(|v| v.is_finite()));
        assert!((0.2..1.3).contains(&peak(&x)), "{}", peak(&x));
        assert!(x.last().unwrap().abs() < 0.02);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!(
            (OphicleideVoice.name(), OphicleideVoice.register()),
            ("OPHICLEIDE", REGISTER)
        );
        assert!(OphicleideVoice.can_hold(0.0) && !OphicleideVoice.can_hold(f64::NAN));
    }

    #[test]
    fn keyed_notes_are_veiled_and_the_bark_is_bright() {
        // C3 and G3 sound through the whole tube; B2 and F#3 are the same tubes with the bell key shut; F3 is five
        // keys up from C3
        assert_eq!((veil(48.0), veil(55.0), veil(47.0), veil(54.0)), (0.0, 0.0, 0.0, 0.0));
        assert!(veil(53.0) > veil(50.0) && veil(50.0) > 0.0);
        assert!((0.0..=1.0).contains(&veil(46.0)) && (0.0..=1.0).contains(&veil(20.0)));
        let open = tone(55.0, 0.8, 0.4, Art::Sustain);
        let keyed = tone(53.0, 0.8, 0.4, Art::Sustain);
        assert!(bright(&keyed) < bright(&open), "{} {}", bright(&keyed), bright(&open));
        let bark = tone(55.0, 0.8, 0.4, Art::Bark);
        assert!(bright(&bark) > bright(&open));
    }

    #[test]
    fn every_technique_sounds() {
        for art in [Art::Sustain, Art::Tongued, Art::Bark, Art::Flutter, Art::Bend(-2.0)] {
            let x = tone(43.0, 0.9, 0.3, art);
            assert!(x.iter().all(|v| v.is_finite()) && peak(&x) > 0.1, "{art:?}");
        }
        let clap = key_clap(43.0, 0.9);
        assert_eq!(clap.len(), (0.2 * SR) as usize);
        assert!(peak(&clap) > 0.1 && clap.last().unwrap().abs() < 0.02);
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = OphicleideVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Brass(BrassParts::OP1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

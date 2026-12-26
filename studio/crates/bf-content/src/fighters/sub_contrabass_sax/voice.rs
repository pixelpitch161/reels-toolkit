//! SUB-CONTRABASS SAX's voice: the lowest saxophone there is, a brass cone twice the bass sax's length whose lowest
//! note is the A flat near 26 Hz. Its low notes are nearly all overtone (the fundamental is felt, not heard), it
//! speaks slowly, a great deal of breath goes through it, and its vibrato is slow and narrow. Under Composed it is
//! the built instrument ([`ENGINE2`], Sx1 on the reed engine, with every saxophone technique); Classic keeps the
//! shared reed block (`bf_sound::voice::pp::alto`) with the tone of the giant horn, made at 44,100 Hz and resampled
//! to 48,000 Hz like the other Pixel Pitch voices.
//!
//! Its part makes the instrument's other sounds from the same block ([`slap`], [`honk`]): the slap-tongue pop and the
//! growled honk that bends.

use bf_core::rng::Generator;
use bf_sound::voice::pp::alto::{AltoTone, alto_tone, alto_tone_real};
use bf_sound::voice::pp::{self};
use bf_sound::voice::real::{self, Shape};
use bf_sound::voice::{PpNoise, Voice};

use crate::fighters::bari_sax::voice::PROFILE as BARI;
use bf_sound::voice::engine2::reed::ReedParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};

/// SUB-CONTRABASS SAX's register (B-flat sub-contrabass: its low A flat 0, about 26 Hz, to the B flat two octaves
/// up).
pub const REGISTER: (i32, i32) = (20, 46);

/// A sub-contrabass sax's tone: darker and breathier than BASS SAX's, slower to speak, with a slower vibrato.
pub const TONE: AltoTone = AltoTone {
    bright: 0.34,
    vib: 0.0035,
    vrate: 3.9,
    odd: 0.08,
    scoop: 0.045,
    att: 0.05,
    formant: 300.0,
    fboost: 1.2,
    breath: 0.09,
    growl: 0.08,
    slap: 0.0,
    gl: None,
};

/// Seconds of tail after the held length (the reed block's own).
pub const TAIL: f64 = 0.16;

/// How far the nearest real reference sits above it: FluidR3 has no sub-contrabass saxophone, so each note takes the
/// overtones of the bari sax an octave and a fourth higher (the same fingering two horns up).
const UP: f64 = 17.0;

/// The real-tone note's shape: the overtones of its nearest relative at the same fingering, a slower start than the
/// bass sax's (it is twice the tube) and more reed buzz.
pub fn shape(f: f64) -> Shape {
    Shape {
        levels: real::levels(BARI, real::midi_of(f) + UP),
        speak: 0.06,
        release: 0.035,
        buzz: 0.09,
    }
}

/// The Composed arrangement's note of MIDI `midi` at 44,100 Hz: [`alto_tone_real`] with `tone` and [`shape`], the
/// `variant`th repeat a few cents and a little level off the first.
pub fn tone_real(rn: &mut Generator, midi: f64, dur: f64, vel: f64, tone: &AltoTone, variant: u64) -> Vec<f64> {
    let f = pp::midi_hz(midi);
    let (pitch, level) = if variant == 0 {
        (1.0, 1.0)
    } else {
        real::wobble(real::pitch_seed(f) ^ (variant << 32), 4.0, 0.04)
    };
    alto_tone_real(rn, f * pitch, dur, vel * level, tone, &shape(f))
}

/// A slap-tongue pop at MIDI `midi`, at 48,000 Hz: the tongue seals the reed and snaps off it, so the note starts
/// with a loud knock and dies at once. `seed` picks its breath.
pub fn slap(midi: f64, vel: f64, seed: u64) -> Vec<f64> {
    let tone = AltoTone {
        att: 0.004,
        scoop: 0.0,
        vib: 0.0,
        breath: 0.03,
        growl: 0.0,
        slap: 1.3,
        ..TONE
    };
    pp::to_48k(&alto_tone(
        &mut Generator::new(seed),
        pp::midi_hz(midi),
        0.07,
        vel,
        &tone,
    ))
}

/// A honk at MIDI `midi` held `dur` seconds, at 48,000 Hz: overblown and growled (the player hums into the horn),
/// starting `bend` semitones off and sliding onto the note over `over` seconds (0 for none).
pub fn honk(midi: f64, dur: f64, vel: f64, bend: f64, over: f64, seed: u64) -> Vec<f64> {
    let tone = AltoTone {
        bright: 0.7,
        att: 0.015,
        growl: 0.38,
        breath: 0.09,
        gl: (over > 0.0 && bend != 0.0).then_some((bend, over)),
        ..TONE
    };
    pp::to_48k(&alto_tone(
        &mut Generator::new(seed),
        pp::midi_hz(midi),
        dur,
        vel,
        &tone,
    ))
}

/// The Composed arrangement's SUB-CONTRABASS SAX (Voice Engine 2): built from how it works, on the reed engine (the
/// reed a valve the breath pushes shut, the cone its resonances), Sx1, the sub-contrabass saxophone: an octave under
/// the bass sax, a mouthpiece the size of a fist resonating near 230 Hz (the bass's at 330), pads as big as saucers:
/// a slow dark rattle with the breath in it, a slow vibrato, with every saxophone technique, in a light room of its
/// own that stays out of its low end (`docs/studio/voice-engine-2-instruments.md`, "The new fighters"). Classic
/// keeps the note below.
pub static ENGINE2: Instrument = Instrument::built(
    "SUB-CONTRABASS SAX",
    Parts::Reed(ReedParts::SX1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 2.8,
            under: 15.0,
            hp: 110.0,
        }),
        amp: None,
    },
);

/// SUB-CONTRABASS SAX's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct SubContrabassSaxVoice;

impl Voice for SubContrabassSaxVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&alto_tone(&mut noise.1.alto, pp::midi_hz(midi), dur, vel, &TONE))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn reworked(&self) -> bool {
        true
    }

    fn note_real(&self, noise: &mut PpNoise, midi: f64, vel: f64, dur: f64, variant: u64) -> Vec<f64> {
        pp::to_48k(&tone_real(&mut noise.1.alto, midi, dur, vel, &TONE, variant))
    }

    fn name(&self) -> &str {
        "SUB-CONTRABASS SAX"
    }

    fn can_hold(&self, dur: f64) -> bool {
        pp::has_len(dur + TAIL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::assertions_on_constants)] // the two TONE tables checked against each other
    fn a_note_is_finite_and_darker_than_the_bass_saxs() {
        let mut noise = PpNoise::start();
        let x = SubContrabassSaxVoice.note(&mut noise, 22.0, 0.8, 0.5);
        assert!(!x.is_empty() && x.iter().all(|v| v.is_finite()) && x.iter().any(|v| v.abs() > 0.01));
        assert!(TONE.bright < crate::fighters::bass_sax::voice::TONE.bright);
        assert!(TONE.formant < crate::fighters::bass_sax::voice::TONE.formant);
        assert_eq!(
            (SubContrabassSaxVoice.register(), SubContrabassSaxVoice.name()),
            (REGISTER, "SUB-CONTRABASS SAX")
        );
        // every note of its register has a reference a fourth up in the bari's table
        let (lo, hi) = (BARI.first().expect("a table").0, BARI.last().expect("a table").0);
        assert!(lo <= REGISTER.0 + UP as i32 && REGISTER.1 + UP as i32 <= hi);
    }

    #[test]
    fn the_real_tone_is_its_own_and_its_repeats_differ() {
        let rn = || Generator::new(23);
        let today = alto_tone(&mut rn(), pp::midi_hz(28.0), 0.5, 0.8, &TONE);
        let real0 = tone_real(&mut rn(), 28.0, 0.5, 0.8, &TONE, 0);
        assert_eq!(real0.len(), today.len());
        assert_ne!(real0, today);
        assert!(real0.iter().all(|v| v.is_finite()));
        assert_eq!(real0, tone_real(&mut rn(), 28.0, 0.5, 0.8, &TONE, 0));
        assert_ne!(real0, tone_real(&mut rn(), 28.0, 0.5, 0.8, &TONE, 1));
        assert!(SubContrabassSaxVoice.reworked());
    }

    #[test]
    fn a_slap_is_short_and_a_honk_bends() {
        let s = slap(22.0, 0.9, 1);
        assert!(s.iter().all(|v| v.is_finite()) && s.len() < 12_000);
        let peak = |x: &[f64]| x.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        // the knock is at the front
        assert!(peak(&s[..1500]) > peak(&s[6000..]));
        let straight = honk(22.0, 0.4, 1.0, 0.0, 0.0, 2);
        let bent = honk(22.0, 0.4, 1.0, 5.0, 0.4, 2);
        assert_eq!(straight.len(), bent.len());
        assert_ne!(straight, bent);
        assert!(bent.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = SubContrabassSaxVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Reed(ReedParts::SX1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

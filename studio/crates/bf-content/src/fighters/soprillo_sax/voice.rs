//! SOPRILLO SAX's voice: the smallest saxophone there is, the soprano's cone at half its length (33 centimetres with
//! the mouthpiece), so it sounds an octave over the soprano from the A flat above middle C. Its tube is so short
//! that the top octave vent sits in the mouthpiece, its reed is a centimetre wide, and it takes a hard lip and a
//! lot of pressure: a thin, piercing, reedy tone that speaks at once. Under Composed it is the built instrument
//! ([`ENGINE2`], So1 on the reed engine, with every saxophone technique); Classic keeps the shared reed block
//! (`bf_sound::voice::pp::alto`) with the tone of the tiny horn, made at 44,100 Hz and resampled to 48,000 Hz like
//! the other Pixel Pitch voices.
//!
//! Its part makes one more sound from the same block ([`chirp`]): the short squeak with a flick up that its small
//! moves play.

use bf_core::rng::Generator;
use bf_sound::voice::engine2::reed::ReedParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::pp::alto::{AltoTone, alto_tone, alto_tone_real};
use bf_sound::voice::pp::{self};
use bf_sound::voice::real::{self, Shape};
use bf_sound::voice::{PpNoise, Voice};

use crate::fighters::soprano_sax::voice::PROFILE as SOPRANO;

/// SOPRILLO SAX's register (B-flat soprillo: its low A flat 4, about 415 Hz, to the B flat two octaves up; the
/// horn goes a little higher still, for players who can hold it).
pub const REGISTER: (i32, i32) = (68, 94);

/// A soprillo's tone: thinner, brighter and more nasal than SOPRANO SAX's, quicker to speak, with a faster,
/// narrower vibrato and hardly any scoop (there is no room on so short a tube to bend into a note).
pub const TONE: AltoTone = AltoTone {
    bright: 1.0,
    vib: 0.0045,
    vrate: 6.4,
    odd: 0.26,
    scoop: 0.012,
    att: 0.012,
    formant: 2500.0,
    fboost: 1.3,
    breath: 0.04,
    growl: 0.0,
    slap: 0.0,
    gl: None,
};

/// Seconds of tail after the held length (the reed block's own).
pub const TAIL: f64 = 0.14;

/// How far the nearest real reference sits under it: FluidR3 has no soprillo, so each note takes the overtones of
/// the soprano sax an octave lower (the same fingering on the horn twice its size).
const DOWN: f64 = 12.0;

/// The real-tone note's shape: the overtones of its nearest relative at the same fingering, a quicker start and
/// stop than the soprano's (it is half the tube) and a little more reed buzz.
pub fn shape(f: f64) -> Shape {
    Shape {
        levels: real::levels(SOPRANO, real::midi_of(f) - DOWN),
        speak: 0.018,
        release: 0.02,
        buzz: 0.06,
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

/// A chirp at MIDI `midi`, at 48,000 Hz: a hard-tongued squeak `dur` seconds long that starts `from` semitones off
/// the note and flicks onto it (the octave key in the mouthpiece makes the leap of an octave instant). `seed`
/// picks its breath.
pub fn chirp(midi: f64, dur: f64, vel: f64, from: f64, seed: u64) -> Vec<f64> {
    let tone = AltoTone {
        att: 0.004,
        scoop: 0.0,
        vib: 0.0,
        breath: 0.06,
        gl: (from != 0.0).then_some((from, (dur * 0.5).min(0.05))),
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

/// The Composed arrangement's SOPRILLO SAX (Voice Engine 2): built from how it works, on the reed engine (the reed
/// a valve the breath pushes shut, the cone its resonances), So1, the soprillo: an octave over the soprano sax, a
/// mouthpiece the size of a thimble resonating near 2.4 kHz (the soprano's at 1.3), a stiff, quick reed and keys
/// that hardly knock: thin, piercing and quick, a fast narrow vibrato, with every saxophone technique, in a light
/// room of its own (`docs/studio/voice-engine-2-instruments.md`, "The new fighters"). Classic keeps the note
/// below.
pub static ENGINE2: Instrument = Instrument::built(
    "SOPRILLO SAX",
    Parts::Reed(ReedParts::SO1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 2.4,
            under: 14.0,
            hp: 200.0,
        }),
        amp: None,
    },
);

/// SOPRILLO SAX's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct SoprilloSaxVoice;

impl Voice for SoprilloSaxVoice {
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
        "SOPRILLO SAX"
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
    fn a_note_is_finite_and_brighter_than_the_sopranos() {
        let mut noise = PpNoise::start();
        for m in [68.0, 82.0, 94.0] {
            let x = SoprilloSaxVoice.note(&mut noise, m, 0.8, 0.3);
            assert!(!x.is_empty() && x.iter().all(|v| v.is_finite()) && x.iter().any(|v| v.abs() > 0.01));
        }
        assert!(TONE.bright > crate::fighters::soprano_sax::voice::TONE.bright);
        assert!(TONE.formant > crate::fighters::soprano_sax::voice::TONE.formant);
        assert_eq!(
            (SoprilloSaxVoice.register(), SoprilloSaxVoice.name()),
            (REGISTER, "SOPRILLO SAX")
        );
        // its register is the soprano's an octave up, so nearly every note has a reference an octave down
        let (lo, hi) = (SOPRANO.first().expect("a table").0, SOPRANO.last().expect("a table").0);
        assert!(lo <= REGISTER.0 - DOWN as i32 + 2 && REGISTER.1 - DOWN as i32 <= hi);
    }

    #[test]
    fn the_real_tone_is_its_own_and_its_repeats_differ() {
        let rn = || Generator::new(23);
        let today = alto_tone(&mut rn(), pp::midi_hz(80.0), 0.5, 0.8, &TONE);
        let real0 = tone_real(&mut rn(), 80.0, 0.5, 0.8, &TONE, 0);
        assert_eq!(real0.len(), today.len());
        assert_ne!(real0, today);
        assert!(real0.iter().all(|v| v.is_finite()));
        assert_eq!(real0, tone_real(&mut rn(), 80.0, 0.5, 0.8, &TONE, 0));
        assert_ne!(real0, tone_real(&mut rn(), 80.0, 0.5, 0.8, &TONE, 1));
        assert!(SoprilloSaxVoice.reworked());
    }

    #[test]
    fn a_chirp_is_short_and_its_flick_changes_it() {
        let straight = chirp(82.0, 0.08, 0.9, 0.0, 1);
        let flicked = chirp(82.0, 0.08, 0.9, -12.0, 1);
        assert!(straight.iter().all(|v| v.is_finite()) && straight.len() < 14_000);
        assert_eq!(straight.len(), flicked.len());
        assert_ne!(straight, flicked);
        assert!(flicked.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = SoprilloSaxVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Reed(ReedParts::SO1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

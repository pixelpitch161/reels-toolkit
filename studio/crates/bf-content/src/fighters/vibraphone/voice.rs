//! VIBRAPHONE's instrument: a concert vibraphone, built from how it works (Voice Engine 2's struck-body engine, Vb1).
//!
//! Aluminium bars struck by cord-wound mallets ring for many seconds over closed tubes; a motor turns a disc in the
//! mouth of every tube, so the note comes and goes in slow waves; a pedal lifts a felt bar off the bars or lets it
//! stop them ([`bf_sound::voice::engine2::struck`]). Its plain note is struck with the pedal up: the felt stops it as
//! it ends. Everything else a vibraphonist does (the pedal, the motor's speed or none, soft and hard mallets, dead
//! strokes, a mallet stopping the bar, the dragged bend, the bow, rolls, the harmonic) is there for its part and its
//! moves. Its Classic note is the same instrument's plain note, and each repeat under Composed is its own stroke.
//!
//! The voice draws no noise: the shared stream is left where it was.

use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::struck::StruckParts;
use bf_sound::voice::engine2::{self, Instrument, Parts};
use bf_sound::voice::{PpNoise, Voice};

/// The vibraphone's register: a three-octave concert vibraphone, F3 to F6 (the roster's).
pub const REGISTER: (i32, i32) = (53, 89);

/// The Composed arrangement's VIBRAPHONE (Voice Engine 2): the struck-body engine's Vb1, its low bars a little left
/// and its high ones a little right, in a warm room of its own, a little longer than the marimba's (a jazz club's
/// plate: the bars ring on by themselves, so the room stays well under them).
pub static ENGINE2: Instrument = Instrument::built(
    "VIBRAPHONE",
    Parts::Struck(StruckParts::VB1),
    Space {
        width: 0.25,
        tilt: 0.25,
        home: Some(Home {
            length: 2.8,
            under: 14.0,
            hp: 150.0,
        }),
        amp: None,
    },
);

/// VIBRAPHONE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct VibraphoneVoice;

impl Voice for VibraphoneVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    /// The vibraphone's plain stroke, as long as it rings.
    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, 0)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    /// A vibraphone is its own real instrument: each repeat a stroke of its own.
    fn reworked(&self) -> bool {
        true
    }

    fn note_real(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64, variant: u64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, variant)
    }

    fn name(&self) -> &str {
        "VIBRAPHONE"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_strikes_its_plain_note_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let x = VibraphoneVoice.note(&mut noise, 72.0, 0.8, 0.4);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert!(x.iter().all(|v| v.is_finite()));
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!((0.15..1.0).contains(&peak), "{peak}");
        // the pedal is up: the felt stops the bar as the note ends
        let late = x.iter().skip((0.75 * bf_sound::SRF) as usize);
        assert!(late.fold(0.0f64, |p, v| p.max(v.abs())) < 0.002 * peak);
        assert_eq!(
            (VibraphoneVoice.register(), VibraphoneVoice.name()),
            (REGISTER, "VIBRAPHONE")
        );
        assert!(VibraphoneVoice.reworked());
        let (a, b) = (
            VibraphoneVoice.note_real(&mut noise, 72.0, 0.8, 0.4, 0),
            VibraphoneVoice.note_real(&mut noise, 72.0, 0.8, 0.4, 1),
        );
        assert_eq!(a, x);
        assert_eq!(a.len(), b.len());
        assert!(a != b && b.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn any_length_has_a_note() {
        for dur in [-3.0, 0.0, f64::NAN, 30.0] {
            assert!(VibraphoneVoice.can_hold(dur));
            let x = VibraphoneVoice.note(&mut PpNoise::start(), 60.0, 0.8, dur);
            assert!(!x.is_empty() && x.iter().all(|v| v.is_finite()), "{dur}");
        }
    }

    #[test]
    fn under_composed_the_voice_is_the_built_vibraphone() {
        let inst = VibraphoneVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Struck(StruckParts::VB1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

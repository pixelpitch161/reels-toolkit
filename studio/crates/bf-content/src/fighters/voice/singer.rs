//! The VOICE's instrument: a singer, built from how a voice works (Voice Engine 2's sung engine, Vo1).
//!
//! The folds buzz, the throat and mouth shape the buzz into a vowel ([`bf_sound::voice::engine2::sung`]): a pop
//! singer's voice between a tenor's and a mezzo's, a little air in it, a moderate ring for carrying over the band, a
//! vibrato that blooms on held notes. Its plain note sings "ah"; every way a singer has of starting, colouring,
//! bending and ending a note is there for its part and its moves. Its Classic note is the same singer's plain note,
//! and each repeat under Composed breathes its own way.
//!
//! The voice draws no noise: the shared stream is left where it was.

use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::sung::SungParts;
use bf_sound::voice::engine2::{self, Instrument, Parts};
use bf_sound::voice::{PpNoise, Voice};

/// Its register: G3 to G5 (a pop singer's working range across the break; the roster's).
pub const REGISTER: (i32, i32) = (55, 79);

/// The Composed arrangement's VOICE (Voice Engine 2): the sung engine's Vo1, in a small, warm room of its own (a
/// karaoke bar's: a little longer than the winds' rooms, as a vocal's reverb is).
pub static ENGINE2: Instrument = Instrument::built(
    "VOICE",
    Parts::Sung(SungParts::VO1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 2.2,
            under: 12.0,
            hp: 150.0,
        }),
        amp: None,
    },
);

/// The VOICE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoiceVoice;

impl Voice for VoiceVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    /// The singer's plain note, as long as it rings.
    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, 0)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    /// A voice is its own real instrument: each repeat sung afresh.
    fn reworked(&self) -> bool {
        true
    }

    fn note_real(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64, variant: u64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, variant)
    }

    fn name(&self) -> &str {
        "VOICE"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_sings_its_plain_note_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let x = VoiceVoice.note(&mut noise, 67.0, 0.8, 0.4);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert!(x.iter().all(|v| v.is_finite()));
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!((0.2..1.0).contains(&peak), "{peak}");
        assert_eq!((VoiceVoice.register(), VoiceVoice.name()), (REGISTER, "VOICE"));
        assert!(VoiceVoice.reworked());
        let (a, b) = (
            VoiceVoice.note_real(&mut noise, 67.0, 0.8, 0.4, 0),
            VoiceVoice.note_real(&mut noise, 67.0, 0.8, 0.4, 1),
        );
        assert_eq!(a, x);
        assert_eq!(a.len(), b.len());
        assert!(a != b && b.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn under_composed_the_voice_is_the_built_singer() {
        let inst = VoiceVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Sung(SungParts::VO1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

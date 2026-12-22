//! The SARRUSOPHONE's voice (a stand-in until its own is built).

use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::{self, Instrument};
use bf_sound::voice::{PpNoise, Voice};

/// Its register: D flat 1 to B flat 3 (the E flat contrabass, as it sounds).
pub const REGISTER: (i32, i32) = (25, 58);

/// The SARRUSOPHONE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct SarrusophoneVoice;

impl Voice for SarrusophoneVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&crate::fighters::contrabassoon::voice::ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        let inst = &crate::fighters::contrabassoon::voice::ENGINE2;
        engine2::play(inst, &Play::plain(midi, dur.max(0.0), vel), 0.0, 0)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn name(&self) -> &str {
        "SARRUSOPHONE"
    }
}

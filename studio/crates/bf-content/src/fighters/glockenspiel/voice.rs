//! GLOCKENSPIEL's voice (stand-in until Gk1).

use bf_sound::voice::engine2::Instrument;
use bf_sound::voice::{PpNoise, Voice};

/// Its register, as it sounds: F5 to C8.
pub const REGISTER: (i32, i32) = (77, 108);

/// GLOCKENSPIEL's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlockenspielVoice;

impl Voice for GlockenspielVoice {
    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        crate::fighters::marimba::voice::bar(midi, vel, dur)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&crate::fighters::marimba::voice::ENGINE2)
    }

    fn name(&self) -> &str {
        "GLOCKENSPIEL"
    }

    fn can_hold(&self, dur: f64) -> bool {
        dur.is_finite() && dur > -0.3
    }
}

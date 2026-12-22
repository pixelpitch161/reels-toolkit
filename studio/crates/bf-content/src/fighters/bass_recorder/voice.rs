//! BASS RECORDER's voice (TEMPORARY: the flute's engine preset until the recorder's own).

use bf_sound::voice::engine2::flute::FluteParts;
use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{self, Instrument, Parts};
use bf_sound::voice::{PpNoise, Voice};

/// Its register: F3 to F5.
pub const REGISTER: (i32, i32) = (53, 77);

/// The instrument.
pub static ENGINE2: Instrument = Instrument::built(
    "BASS RECORDER",
    Parts::Flute(FluteParts::FL1),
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

/// BASS RECORDER's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct BassRecorderVoice;

impl Voice for BassRecorderVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, 0)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn reworked(&self) -> bool {
        true
    }

    fn note_real(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64, variant: u64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, variant)
    }

    fn name(&self) -> &str {
        "BASS RECORDER"
    }
}

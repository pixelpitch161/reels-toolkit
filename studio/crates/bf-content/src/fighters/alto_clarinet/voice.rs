//! The ALTO CLARINET's instrument, built from how it works (Voice Engine 2's reed engine, Acl1): a cylinder of dark wood
//! half as long again as the clarinet's, a curved metal neck, an upturned metal bell and a wider, softer reed. A fifth
//! under the clarinet, so its registers change a fifth lower; darker and breathier than the clarinet, a veil where the
//! clarinet gleams, and quicker to speak than the bass clarinet, without its boom.
//!
//! Its Classic note is the same instrument's plain note, and each repeat under Composed breathes its own way. The voice
//! draws no noise: the shared stream is left where it was.

use bf_sound::voice::engine2::play::Play;
use bf_sound::voice::engine2::reed::ReedParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{self, Instrument, Parts};
use bf_sound::voice::{PpNoise, Voice};

/// Its register: G2 to C5 (it sounds from G flat 2 to B flat 5; the roster's).
pub const REGISTER: (i32, i32) = (43, 72);

/// The Composed arrangement's ALTO CLARINET (Voice Engine 2), with every technique the reed engine gives a clarinet, in
/// a light room of its own.
pub static ENGINE2: Instrument = Instrument::built(
    "ALTO CLARINET",
    Parts::Reed(ReedParts::ACL1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 2.4,
            under: 13.0,
            hp: 130.0,
        }),
        amp: None,
    },
);

/// The ALTO CLARINET's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct AltoClarinetVoice;

impl Voice for AltoClarinetVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, 0)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    /// Built from its own parts: each repeat blown afresh.
    fn reworked(&self) -> bool {
        true
    }

    fn note_real(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64, variant: u64) -> Vec<f64> {
        engine2::play(&ENGINE2, &Play::plain(midi, dur.max(0.0), vel), 0.0, variant)
    }

    fn name(&self) -> &str {
        "ALTO CLARINET"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_plays_its_plain_note_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let x = AltoClarinetVoice.note(&mut noise, 55.0, 0.8, 0.4);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!(x.iter().all(|v| v.is_finite()) && (0.1..1.0).contains(&peak), "{peak}");
        assert_eq!(
            (AltoClarinetVoice.register(), AltoClarinetVoice.name()),
            (REGISTER, "ALTO CLARINET")
        );
        let b = AltoClarinetVoice.note_real(&mut noise, 55.0, 0.8, 0.4, 1);
        assert!(b != x && b.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn it_is_the_built_alto_clarinet() {
        let inst = AltoClarinetVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Reed(ReedParts::ACL1));
    }
}

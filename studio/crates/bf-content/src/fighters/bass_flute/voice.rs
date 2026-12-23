//! BASS FLUTE's voice: an octave below the flute. Under Composed it is Voice Engine 2's flute engine with a bass
//! flute's own make-up (Bf1, [`ENGINE2`]). Classic plays the simple note below ([`tone`]): a dark fundamental, strong second
//! and third harmonics, and the breath that hangs on every note, a slow start and a slow loudness vibrato.

use bf_core::dmath::{self, PI};
use bf_sound::synth;
use bf_sound::voice::engine2::flute::FluteParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::{PpNoise, Voice};

/// Its register: C3 to G5 (it can go higher, but nobody asks it to).
pub const REGISTER: (i32, i32) = (48, 79);

/// Samples a second.
const SR: f64 = 48_000.0;

/// The Composed arrangement's BASS FLUTE (Voice Engine 2): built from how it works, on the flute engine (an air jet
/// across the mouth hole driving a tube twice as long as a flute's), close to the microphone in a small dark room, so its
/// breath and its keys are heard (`docs/studio/voice-engine-2-instruments.md`, "The bass flute").
pub static ENGINE2: Instrument = Instrument::built(
    "BASS FLUTE",
    Parts::Flute(FluteParts::BF1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 1.9,
            under: 15.0,
            hp: 70.0,
        }),
        amp: None,
    },
);

/// BASS FLUTE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct BassFluteVoice;

impl Voice for BassFluteVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        tone(midi, vel, dur)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn name(&self) -> &str {
        "BASS FLUTE"
    }

    /// Down to -0.05 s: the release alone is a note.
    fn can_hold(&self, dur: f64) -> bool {
        dur.is_finite() && dur > -0.05
    }
}

/// One bass flute note of MIDI note `m` at velocity `vel`, held `dur` seconds, then an 80 ms release.
pub fn tone(m: f64, vel: f64, dur: f64) -> Vec<f64> {
    let f = synth::mtof(m);
    let dur = dur.max(0.0);
    let n = ((dur + 0.12) * SR) as usize;
    let t = synth::tt(n);
    let seed = (m.round() as i64).rem_euclid(128) as u64 * 13 + 7;
    let breath = synth::bp(&synth::noise(seed, n), f * 1.5, (f * 9.0).min(9000.0), 2);
    let v = vel.clamp(0.0, 1.0);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let t = t[i];
            let vib = dmath::sin(2.0 * PI * 4.8 * t) * ((t - 0.3) / 0.3).clamp(0.0, 1.0);
            ph += 2.0 * PI * f / SR;
            let x = dmath::sin(ph)
                + (0.45 + 0.25 * v) * dmath::sin(2.0 * ph)
                + (0.2 + 0.25 * v) * dmath::sin(3.0 * ph)
                + 0.12 * v * dmath::sin(4.0 * ph);
            // the breath: a puff at the start, then a hiss that pulses with the note
            let air = breath[i] * (0.5 * dmath::exp(-t / 0.05) + 0.1 * (1.0 + 0.6 * dmath::sin(ph)));
            let rise = 1.0 - dmath::exp(-t / 0.018);
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.03) };
            (0.7 * x * (1.0 + 0.14 * vib) + air) * rise * hold * vel
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_sounds_and_ends() {
        let x = tone(55.0, 0.9, 0.25);
        assert!(x.len() >= (0.3 * SR) as usize);
        assert!(x.iter().all(|v| v.is_finite()));
        let peak = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        assert!(peak > 0.3 && peak < 2.0, "{peak}");
        assert!(x.last().unwrap().abs() < 0.1);
        assert_eq!(BassFluteVoice.name(), "BASS FLUTE");
    }
}

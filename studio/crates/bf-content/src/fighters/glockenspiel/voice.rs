//! GLOCKENSPIEL's voice: a steel bar struck by a hard ball. The bar is not tuned beyond its note, so its overtones (2.76 and
//! 5.4 times the note) are no part of a scale: they ring for a moment, the "ting", and leave a pure tone that rings for
//! seconds. Louder is brighter. Made at 48,000 Hz directly; it draws no noise from the shared stream. Under the Composed
//! arrangement it plays its built instrument instead ([`ENGINE2`]).

use bf_core::dmath::{self, PI};
use bf_sound::synth;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::struck::StruckParts;
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::{PpNoise, Voice};

/// Its register, as it sounds: F5 to C8.
pub const REGISTER: (i32, i32) = (77, 108);

/// Samples a second.
const SR: f64 = 48_000.0;

/// The Composed arrangement's GLOCKENSPIEL (Voice Engine 2): built from its parts on the struck-body engine, Gk1: thick
/// steel bars on a shallow wooden case, no tubes, hard plastic balls (brass and rubber when asked), with every technique a
/// glockenspiel has (`docs/studio/voice-engine-2-playing.md`), in a light room of its own that leaves the low end alone.
pub static ENGINE2: Instrument = Instrument::built(
    "GLOCKENSPIEL",
    Parts::Struck(StruckParts::GK1),
    Space {
        width: 0.25,
        tilt: 0.0,
        home: Some(Home {
            length: 2.2,
            under: 13.0,
            hp: 500.0,
        }),
        amp: None,
    },
);

/// GLOCKENSPIEL's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlockenspielVoice;

impl Voice for GlockenspielVoice {
    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        bar(midi, vel, dur)
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn name(&self) -> &str {
        "GLOCKENSPIEL"
    }

    /// A bar rings on its own: any `dur` down to -0.3 s has a note.
    fn can_hold(&self, dur: f64) -> bool {
        dur.is_finite() && dur > -0.3
    }
}

/// One struck steel bar of MIDI note `m` at velocity `vel`, let ring for `dur` seconds and a little, with a 30 ms damp at the
/// end.
pub fn bar(m: f64, vel: f64, dur: f64) -> Vec<f64> {
    let f = synth::mtof(m);
    // low bars ring longer: to 1/e in 0.95 s at F5, 0.25 s at C8
    let ring = (0.95 - (m - 77.0) * 0.0225).clamp(0.2, 1.2);
    let len = (dur.max(0.0) + 0.45).min(ring * 5.0);
    let n = (len * SR) as usize;
    let t = synth::tt(n);
    let v = vel.clamp(0.0, 1.0);
    // the overtones, each as loud as a hard ball reaches it: none so high that it hisses
    let over = [
        (2.756, 0.10 + 0.22 * v, 0.16),
        (5.404, 0.04 + 0.12 * v, 0.06),
        (8.933, 0.05 * v, 0.03),
    ]
    .map(|(r, a, share): (f64, f64, f64)| (f * r, a * (6000.0 / (f * r)).min(1.0), ring * share));
    let fd = (0.03 * SR) as usize;
    (0..n)
        .map(|i| {
            let t = t[i];
            let mut x = dmath::sin(2.0 * PI * f * t) * dmath::exp(-t / ring);
            for (f, a, r) in over {
                if f < 15_000.0 {
                    x += a * dmath::sin(2.0 * PI * f * t) * dmath::exp(-t / r);
                }
            }
            // the case under the bars, knocked
            x += 0.25 * dmath::sin(2.0 * PI * 430.0 * t) * dmath::exp(-t / 0.015);
            let att = (t / 0.0008).min(1.0);
            let damp = if i + fd >= n { (n - i) as f64 / fd as f64 } else { 1.0 };
            0.8 * x * att * damp * vel
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_steel_bar_rings_on_and_goes_out() {
        let x = bar(84.0, 0.9, 1.0);
        assert!(x.iter().all(|v| v.is_finite()));
        let peak = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        assert!(peak > 0.5 && peak < 1.3, "{peak}");
        let loud = |a: f64, b: f64| {
            let s = &x[(a * SR) as usize..(b * SR) as usize];
            (s.iter().map(|v| v * v).sum::<f64>() / s.len() as f64).sqrt()
        };
        assert!(loud(0.8, 1.0) > 0.25 * loud(0.05, 0.25), "it rings on");
        assert!(x.last().unwrap().abs() < 1e-2);
        assert_eq!(GlockenspielVoice.name(), "GLOCKENSPIEL");
        assert_eq!(GlockenspielVoice.engine2().unwrap().name, "GLOCKENSPIEL");
    }
}

//! The CONTRA-ALTO CLARINET's voice: a Studio voice (no Python kit reference), built from how the instrument works.
//!
//! The contra-alto is the bass clarinet's bigger sister in E flat, a fifth under it: about 2.4 m of cylindrical bore,
//! closed by the reed at one end, so it sounds the odd harmonics of its tube (1, 3, 5, 7...) and hardly the even ones.
//! In its folded metal form (Leblanc's "paperclip") the note is a little leaner and brighter than the wooden one's:
//! more reed, less wood. Its low notes are so deep that the ear (and a phone's speaker) hears them by their third and
//! fifth harmonics and by the pop at their start, so its notes start with a slap of the tongue.
//!
//! The voice draws no noise from the shared stream.

use bf_core::dmath::{self, PI};
use bf_sound::dsp;
use bf_sound::voice::engine2::reed::ReedParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::pp::{self, SRF};
use bf_sound::voice::real::Rework;
use bf_sound::voice::{PpNoise, Voice};

/// Its register: from its lowest key (its written E flat, G flat 1) up to E4, two octaves and a sixth on.
pub const REGISTER: (i32, i32) = (30, 64);

/// The Composed arrangement's CONTRA-ALTO CLARINET under Voice Engine 1's rework: its own note (its harmonics are built
/// from the instrument's parts; there is no recording to correct it toward), with a big reed's slower start and quick
/// stop, its repeats a little different each time.
pub const REWORK: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.04,
    stop: 0.045,
    keep_shape: false,
    tail: &[],
};

/// The Composed arrangement's CONTRA-ALTO CLARINET (Voice Engine 2): built from how it works, on the reed engine, Ca1,
/// the folded metal contra-alto between the bass clarinet (Bc1) and the contrabass clarinet (Cc1), with every technique
/// it has, in a light room of its own. Classic keeps the note below.
pub static ENGINE2: Instrument = Instrument::built(
    "CONTRA-ALTO CLARINET",
    Parts::Reed(ReedParts::CA1),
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

/// The CONTRA-ALTO CLARINET's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContraAltoVoice;

impl Voice for ContraAltoVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&cane(pp::midi_hz(midi), dur, vel, 0.0, 0.0))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn rework(&self) -> Option<&'static Rework> {
        Some(&REWORK)
    }

    fn name(&self) -> &str {
        "CONTRA-ALTO CLARINET"
    }

    /// Down to -0.14 s: the tone is `int((dur + .14) * SR)` samples.
    fn can_hold(&self, dur: f64) -> bool {
        pp::has_len(dur + 0.14)
    }
}

/// `x` clipped to 0..1 (a NaN stays NaN).
fn clip01(x: f64) -> f64 {
    if x.is_nan() { x } else { x.clamp(0.0, 1.0) }
}

/// `int((dur + .14) * SR)` samples at 44,100 Hz of a note at `f` Hz held for `dur` seconds at velocity `v`: a closed
/// tube's harmonics up to 6 kHz, the odd ones strong and the even ones a tenth of them, more of the high ones the harder
/// it is blown; the reed popping onto the mouthpiece at the start; the pitch starting `cents` off and sliding onto the
/// note over `over` seconds; a 50 ms release after the held length.
///
/// # Panics
/// When `dur` is not a number, or so far below -0.14 s that the note has a negative number of samples.
pub fn cane(f: f64, dur: f64, v: f64, cents: f64, over: f64) -> Vec<f64> {
    let n = pp::len(dur + 0.14);
    let t = pp::tt(n);
    let fr: Vec<f64> = t
        .iter()
        .map(|&t| {
            let off = if over > 0.0 {
                cents * (1.0 - clip01(t / over))
            } else {
                0.0
            };
            f * dmath::pow(2.0, off / 1200.0)
        })
        .collect();
    let ph: Vec<f64> = dsp::cumsum(&fr).iter().map(|&c| 2.0 * PI * c / SRF).collect();
    let env: Vec<f64> = t
        .iter()
        .map(|&t| {
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.05) };
            clip01(t / 0.018) * hold * (0.86 + 0.14 * dmath::exp(-t * 5.0))
        })
        .collect();
    let mut out = vec![0.0; n];
    let mut sum = 0.0;
    // the bore passes its harmonics up to the tone holes' cutoff; harder blowing pushes more of them through
    let corner = 520.0 + 900.0 * clip01(v);
    for k in 1..80 {
        let kf = f64::from(k);
        let fk = f * kf;
        if fk > 6000.0 {
            break;
        }
        let even = if k % 2 == 0 { 0.1 } else { 1.0 };
        let a = even / dmath::pow(kf, 0.35) / (1.0 + dmath::pow(fk / corner, 2.0));
        for (o, p) in out.iter_mut().zip(&ph) {
            *o += a * dmath::sin(kf * p + 0.3 * kf);
        }
        sum += a;
    }
    // the pop: the reed let go onto the mouthpiece, a short knock of the whole tube
    let pop = 0.55 * clip01(v);
    out.iter()
        .zip(&env)
        .zip(&t)
        .map(|((x, e), &t)| {
            let knock = dmath::sin(2.0 * PI * f * 7.0 * t) * dmath::exp(-t * 130.0)
                + 0.6 * dmath::sin(2.0 * PI * f * 11.0 * t) * dmath::exp(-t * 190.0);
            (1.5 * x / sum * e + pop * knock) * v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_is_its_note_at_48k_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let note = ContraAltoVoice.note(&mut noise, 36.0, 0.8, 0.25);
        let raw = cane(pp::midi_hz(36.0), 0.25, 0.8, 0.0, 0.0);
        assert_eq!(note, pp::to_48k(&raw));
        // int((dur + .14) * 44100) samples
        assert_eq!(raw.len(), 17199);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!(
            (ContraAltoVoice.register(), ContraAltoVoice.name()),
            (REGISTER, "CONTRA-ALTO CLARINET")
        );
        assert!(ContraAltoVoice.can_hold(0.0) && !ContraAltoVoice.can_hold(-0.2));
        assert!(ContraAltoVoice.reworked());
        let peak = raw.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!((0.2..1.4).contains(&peak), "{peak}");
    }

    /// A closed tube: its third harmonic stands far over its second.
    #[test]
    fn it_sounds_the_odd_harmonics() {
        let f = pp::midi_hz(36.0);
        let x = cane(f, 0.8, 0.8, 0.0, 0.0);
        let at = |hz: f64| {
            let (mut c, mut s) = (0.0, 0.0);
            for (i, v) in x[8820..30870].iter().enumerate() {
                let p = 2.0 * PI * hz * i as f64 / SRF;
                c += v * dmath::cos(p);
                s += v * dmath::sin(p);
            }
            dmath::hypot(c, s)
        };
        assert!(at(3.0 * f) > 5.0 * at(2.0 * f), "{} {}", at(3.0 * f), at(2.0 * f));
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = ContraAltoVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Reed(ReedParts::CA1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

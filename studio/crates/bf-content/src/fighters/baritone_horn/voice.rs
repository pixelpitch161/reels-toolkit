//! The BARITONE HORN's voice: a Studio voice (no Python kit reference), built from how the instrument works.
//!
//! A British baritone is the narrow-bore tenor of the brass band: the same length of tube as a euphonium but a
//! narrower, less conical bore and a smaller bell. So its note is lighter and clearer than the euphonium's
//! ([`crate::fighters::euphonium::voice::euph`], whose shape this follows): less weight on the fundamental, more of
//! the middle partials, a quicker tongue, a ring a little higher up (the smaller bell) and a lighter vibrato.
//!
//! Its part plays the synth directly for its articulations ([`Art`]): a plain tongued note, a short staccato, an
//! accent, a legato note, a flutter-tongued one, a rip up into the note, a fall off it, and a muted one. The voice
//! the band and the composer ask for is the plain note.
//!
//! The voice draws no noise: the shared stream is left where it was.

use bf_core::dmath::{self, PI};
use bf_sound::dsp;
use bf_sound::voice::engine2::brass::BrassParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::pp::{self, SRF};
use bf_sound::voice::real::Rework;
use bf_sound::voice::{PpNoise, Voice};

/// Its register: E2 to C5 (the three-valve horn's range, with a few notes over).
pub const REGISTER: (i32, i32) = (40, 72);

/// How a note is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Art {
    /// Seconds the tongue takes to open the note.
    pub att: f64,
    /// How bright the note is when pushed (0 to 1).
    pub bright: f64,
    /// The vibrato's depth (a share of the pitch).
    pub vib: f64,
    /// How far under the pitch the note starts (a share of the pitch), and the seconds it takes to arrive.
    pub scoop: f64,
    pub scoop_t: f64,
    /// Flutter-tongue: how deep the 26-a-second roll cuts into the note (0 to 1).
    pub flutter: f64,
    /// Semitones the pitch falls away over the note's last 0.18 s (a fall).
    pub fall: f64,
    /// A mute in the bell (0 open, 1 fully muted): the low partials are held back and the ring moves up.
    pub mute: f64,
}

impl Art {
    /// A plain tongued note.
    pub const PLAIN: Art = Art {
        att: 0.03,
        bright: 0.55,
        vib: 0.0035,
        scoop: 0.012,
        scoop_t: 0.025,
        flutter: 0.0,
        fall: 0.0,
        mute: 0.0,
    };
    /// A short, dry tongued note: no vibrato, no scoop.
    pub const STACCATO: Art = Art {
        att: 0.012,
        vib: 0.0,
        scoop: 0.004,
        ..Art::PLAIN
    };
    /// An accent: a hard tongue and a bright note.
    pub const ACCENT: Art = Art {
        att: 0.008,
        bright: 0.85,
        scoop: 0.02,
        ..Art::PLAIN
    };
    /// A slurred note: it swells in.
    pub const LEGATO: Art = Art {
        att: 0.07,
        scoop: 0.0,
        ..Art::PLAIN
    };
    /// Flutter-tongue: a rolled, growling note.
    pub const FLUTTER: Art = Art {
        bright: 0.8,
        vib: 0.0,
        flutter: 0.55,
        ..Art::PLAIN
    };
    /// A rip: it slides up into the note from a fourth below.
    pub const RIP: Art = Art {
        att: 0.02,
        bright: 0.85,
        scoop: 0.25,
        scoop_t: 0.07,
        ..Art::PLAIN
    };
    /// A fall: the note drops away at its end.
    pub const FALL: Art = Art {
        bright: 0.75,
        fall: 7.0,
        ..Art::PLAIN
    };
    /// A straight mute in the bell.
    pub const MUTED: Art = Art {
        vib: 0.002,
        mute: 1.0,
        ..Art::PLAIN
    };
}

/// The Composed arrangement's BARITONE HORN: its own note (its overtones are built from the instrument's parts, not
/// corrected toward a recording: FluidR3 has no baritone, and its tuba is far darker), with a real horn's slower
/// start and quicker stop, its repeats a little different each time.
pub const REWORK: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.035,
    stop: 0.045,
    keep_shape: false,
    tail: &[],
};

/// The Composed arrangement's BARITONE HORN (Voice Engine 2, stage 6f): built from how it works, on the brass engine,
/// Bh1, the British three-valve baritone in B flat: a narrower, mostly cylindrical bore and a smaller bell than the
/// euphonium's, so brighter and lighter, between the trombone and the euphonium, with every technique it has (the
/// straight, cup, practice, harmon and plunger mutes; a stopped note is an open one), in a light room of its own
/// (`docs/studio/voice-engine-2-instruments.md`, "The new fighters"). Classic keeps the note below.
pub static ENGINE2: Instrument = Instrument::built(
    "BARITONE HORN",
    Parts::Brass(BrassParts::BH1),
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

/// The BARITONE HORN's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct BaritoneHornVoice;

impl Voice for BaritoneHornVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&bari(pp::midi_hz(midi), dur, vel, &Art::PLAIN))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn rework(&self) -> Option<&'static Rework> {
        Some(&REWORK)
    }

    fn name(&self) -> &str {
        "BARITONE HORN"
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

/// One note of the baritone at 48,000 Hz, played as `art` says (the part's own notes).
pub fn note_48k(midi: f64, dur: f64, vel: f64, art: &Art) -> Vec<f64> {
    pp::to_48k(&bari(pp::midi_hz(midi), dur, vel, art))
}

/// `int((dur + .14) * SR)` samples at 44,100 Hz of a note at `f` Hz held for `dur` seconds at velocity `v`, played
/// as `art` says: up to 40 harmonics (those up to 8 kHz) summed with a dark and a bright set of weights, blended by
/// the note's own level, so louder is brighter; a scoop up into the pitch, a vibrato from 0.2 s, the tongue's attack
/// and a 50 ms release after the held length.
///
/// # Panics
/// When `dur` is not a number, or so far below -0.14 s that the note has a negative number of samples.
pub fn bari(f: f64, dur: f64, v: f64, art: &Art) -> Vec<f64> {
    let vrate = 5.4;
    let n = pp::len(dur + 0.14);
    let t = pp::tt(n);
    let att = art.att.max(1e-4);
    let env: Vec<f64> = t
        .iter()
        .map(|&t| {
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.05) };
            let tongue = dmath::pow(clip01(t / att), 1.3);
            // flutter-tongue: the tongue rolls against the note
            let roll = 1.0 - art.flutter * (0.5 + 0.5 * dmath::sin(2.0 * PI * 26.0 * t));
            tongue * hold * (0.9 + 0.1 * dmath::exp(-t * 4.0)) * roll
        })
        .collect();
    let wobble = 2.0 * PI * vrate;
    let fr: Vec<f64> = t
        .iter()
        .map(|&t| {
            let scoop = 1.0 - art.scoop * dmath::exp(-t / art.scoop_t.max(1e-4));
            let vib = 1.0 + art.vib * dmath::sin(wobble * t) * clip01((t - 0.2) / 0.3);
            // a fall: the pitch drops away over the note's last 0.18 s and through its release
            let drop = art.fall * clip01((t - (dur - 0.18)) / 0.3);
            f * scoop * vib * dmath::pow(2.0, -drop / 12.0)
        })
        .collect();
    let ph: Vec<f64> = dsp::cumsum(&fr).iter().map(|&c| 2.0 * PI * c / SRF).collect();
    let (mut dark, mut brt) = (vec![0.0; n], vec![0.0; n]);
    let (mut sd, mut sb) = (0.0, 0.0);
    // the ring of the small bell, moved up and sharpened by a mute
    let (ring_f, ring_w, ring_k) = (1500.0 + 900.0 * art.mute, 600.0, 0.5 + 0.9 * art.mute);
    for k in 1..41 {
        let kf = f64::from(k);
        let fk = f * kf;
        if fk > 8000.0 {
            break;
        }
        // a mute holds the low partials back
        let muted = 1.0 - art.mute * 0.75 * dmath::exp(-fk / 700.0);
        let a1 = dmath::exp(-kf / 2.3) / dmath::pow(kf, 0.85) * if k == 1 { 1.1 } else { 1.0 } * muted;
        let mut a2 = dmath::exp(-kf / (3.6 + 5.5 * art.bright)) / dmath::pow(kf, 0.75) * muted;
        a2 *= 1.0 + ring_k * dmath::exp(-dmath::pow((fk - ring_f) / ring_w, 2.0));
        let shift = 0.2 * kf;
        for i in 0..n {
            let s = dmath::sin(kf * ph[i] + shift);
            dark[i] += a1 * s;
            brt[i] += a2 * s;
        }
        sd += a1;
        sb += a2;
    }
    (0..n)
        .map(|i| {
            let mb = dmath::pow(clip01(env[i] * v), 1.2);
            let x = dark[i] / sd * (1.0 - mb) + brt[i] / sb * mb;
            x * env[i] * v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_is_the_plain_note_at_48k_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let note = BaritoneHornVoice.note(&mut noise, 58.0, 0.8, 0.25);
        let raw = bari(pp::midi_hz(58.0), 0.25, 0.8, &Art::PLAIN);
        assert_eq!(note, pp::to_48k(&raw));
        // int((dur + .14) * 44100) samples
        assert_eq!(raw.len(), 17199);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!(
            (BaritoneHornVoice.register(), BaritoneHornVoice.name()),
            (REGISTER, "BARITONE HORN")
        );
        assert!(BaritoneHornVoice.can_hold(0.0) && !BaritoneHornVoice.can_hold(-0.2));
        assert!(BaritoneHornVoice.reworked());
        let (a, b) = (
            BaritoneHornVoice.note_real(&mut noise, 58.0, 0.8, 0.25, 0),
            BaritoneHornVoice.note_real(&mut noise, 58.0, 0.8, 0.25, 1),
        );
        assert_eq!(a.len(), b.len());
        assert!(a != b && b.iter().all(|x| x.is_finite()));
        assert_eq!(raw[0], 0.0);
        let peak = raw.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!((0.2..1.2).contains(&peak), "{peak}");
    }

    #[test]
    fn every_articulation_sounds_and_differs_from_the_plain_note() {
        let plain = bari(pp::midi_hz(55.0), 0.4, 0.9, &Art::PLAIN);
        for art in [
            Art::STACCATO,
            Art::ACCENT,
            Art::LEGATO,
            Art::FLUTTER,
            Art::RIP,
            Art::FALL,
            Art::MUTED,
        ] {
            let x = bari(pp::midi_hz(55.0), 0.4, 0.9, &art);
            assert_eq!(x.len(), plain.len());
            assert!(
                x.iter().all(|v| v.is_finite()) && x.iter().any(|v| v.abs() > 0.05),
                "{art:?}"
            );
            assert!(x != plain, "{art:?} is the plain note");
        }
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = BaritoneHornVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Brass(BrassParts::BH1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

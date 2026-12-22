//! The BASS TROMBONE's voice: a Studio voice (no Python kit reference), built from how the instrument works.
//!
//! A bass trumpet is a trumpet an octave down: the trombone's length of tube (about 2.7 m in B flat) folded into a
//! trumpet's shape, with valves instead of a slide, a mostly cylindrical bore a little narrower than the
//! trombone's and a smaller bell, played with a trombone's mouthpiece. So its note has the trombone's depth with a
//! trumpet's edge: less weight on the fundamental than the baritone horn's ([`crate::fighters::baritone_horn::voice`],
//! whose shape this follows), more of the upper partials, a harder, quicker tongue, a ring higher up (the small bell)
//! and almost no vibrato (Wagner's bass trumpet calls are played straight).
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

/// Its register: E2 to B flat 4 (the four-valve horn's working range; the roster's).
pub const REGISTER: (i32, i32) = (34, 65);

/// The Composed arrangement's BASS TROMBONE: its own note (its overtones are built from the instrument's parts, not
/// corrected toward a recording: FluidR3 has no bass trumpet), with a real horn's slower start and quicker stop,
/// its repeats a little different each time.
pub const REWORK: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.03,
    stop: 0.04,
    keep_shape: false,
    tail: &[],
};

/// The Composed arrangement's BASS TROMBONE (Voice Engine 2): built from how it works, on the brass engine, Bt1, the
/// bass trumpet in B flat: the trombone's length of tube on four rotary valves, a trumpet's narrower bore and small
/// bell, so brighter and more focused than the trombone, with every technique it has (the straight, cup, harmon,
/// plunger and practice mutes; a stopped note is an open one), in a light room of its own. Classic keeps the note
/// below.
pub static ENGINE2: Instrument = Instrument::built(
    "BASS TROMBONE",
    Parts::Brass(BrassParts::BT1),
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

/// The BASS TROMBONE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct BassTromboneVoice;

impl Voice for BassTromboneVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&btb(pp::midi_hz(midi), dur, vel))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn rework(&self) -> Option<&'static Rework> {
        Some(&REWORK)
    }

    fn name(&self) -> &str {
        "BASS TROMBONE"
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

/// `int((dur + .14) * SR)` samples at 44,100 Hz of a note at `f` Hz held for `dur` seconds at velocity `v`: up to
/// 40 harmonics (those up to 9 kHz) summed with a dark and a bright set of weights, blended by the note's own level,
/// so louder is brassier; a small scoop up into the pitch, a slight vibrato from 0.3 s, a hard tongue and a 45 ms
/// release after the held length.
///
/// # Panics
/// When `dur` is not a number, or so far below -0.14 s that the note has a negative number of samples.
pub fn btb(f: f64, dur: f64, v: f64) -> Vec<f64> {
    let (att, vib, vrate, scoop, scoop_t) = (0.015, 0.0015, 5.4, 0.008, 0.02);
    let n = pp::len(dur + 0.14);
    let t = pp::tt(n);
    let env: Vec<f64> = t
        .iter()
        .map(|&t| {
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.045) };
            let tongue = dmath::pow(clip01(t / att), 1.3);
            // the hard tongue's bite: a little over the held level at the front of the note
            tongue * hold * (0.88 + 0.12 * dmath::exp(-t * 6.0))
        })
        .collect();
    let wobble = 2.0 * PI * vrate;
    let fr: Vec<f64> = t
        .iter()
        .map(|&t| {
            let up = 1.0 - scoop * dmath::exp(-t / scoop_t);
            f * up * (1.0 + vib * dmath::sin(wobble * t) * clip01((t - 0.3) / 0.3))
        })
        .collect();
    let ph: Vec<f64> = dsp::cumsum(&fr).iter().map(|&c| 2.0 * PI * c / SRF).collect();
    let (mut dark, mut brt) = (vec![0.0; n], vec![0.0; n]);
    let (mut sd, mut sb) = (0.0, 0.0);
    // the ring of the small trumpet bell
    let (ring_f, ring_w, ring_k) = (1800.0, 700.0, 0.8);
    for k in 1..41 {
        let kf = f64::from(k);
        let fk = f * kf;
        if fk > 9000.0 {
            break;
        }
        let a1 = dmath::exp(-kf / 2.8) / dmath::pow(kf, 0.8);
        let mut a2 = dmath::exp(-kf / 11.0) / dmath::pow(kf, 0.6);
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
            let mb = dmath::pow(clip01(env[i] * v), 1.1);
            let x = dark[i] / sd * (1.0 - mb) + brt[i] / sb * mb;
            x * env[i] * v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_is_its_note_at_48k_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let note = BassTromboneVoice.note(&mut noise, 53.0, 0.8, 0.25);
        let raw = btb(pp::midi_hz(53.0), 0.25, 0.8);
        assert_eq!(note, pp::to_48k(&raw));
        // int((dur + .14) * 44100) samples
        assert_eq!(raw.len(), 17199);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!(
            (BassTromboneVoice.register(), BassTromboneVoice.name()),
            (REGISTER, "BASS TROMBONE")
        );
        assert!(BassTromboneVoice.can_hold(0.0) && !BassTromboneVoice.can_hold(-0.2));
        assert!(BassTromboneVoice.reworked());
        let (a, b) = (
            BassTromboneVoice.note_real(&mut noise, 53.0, 0.8, 0.25, 0),
            BassTromboneVoice.note_real(&mut noise, 53.0, 0.8, 0.25, 1),
        );
        assert_eq!(a.len(), b.len());
        assert!(a != b && b.iter().all(|x| x.is_finite()));
        assert_eq!(raw[0], 0.0);
        let peak = raw.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        assert!((0.2..1.2).contains(&peak), "{peak}");
    }

    /// Louder is brassier: the upper half of the note's energy grows against the whole when it is played harder.
    #[test]
    fn louder_is_brassier() {
        let share = |v: f64| {
            let x = btb(pp::midi_hz(50.0), 0.4, v);
            let d: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
            let e = |y: &[f64]| y.iter().map(|s| s * s).sum::<f64>();
            e(&d) / e(&x)
        };
        assert!(share(1.0) > share(0.3) * 1.5, "{} {}", share(0.3), share(1.0));
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = BassTromboneVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Brass(BrassParts::BT1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

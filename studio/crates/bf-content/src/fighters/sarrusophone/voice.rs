//! The SARRUSOPHONE's voice: a Studio voice (no Python kit reference), built from how the instrument works.
//!
//! The E flat contrabass sarrusophone is Gautrot's brass answer to the bassoons, made in Paris in 1856 for bands that
//! play outdoors: a double reed as wide as a thumb on a wide metal cone, about 4.7 m of tube with its crook, folded
//! three times, with big holes under saxophone-like pads. So its note is a bassoon's and yet no bassoon's: the double
//! reed's narrow pulse, rich in overtones, comes out of a wide, open cone with little to round it off, so it is
//! rougher, louder and brassier than the contrabassoon ([`crate::fighters::contrabassoon::voice`]), with a strong low
//! middle, a reedy buzz over 1 kHz and, at the bottom, strokes slow enough to be heard one at a time. A note opens as
//! a half-holed bassoon's does: hollow for an instant, the octave first, then the whole tone.
//!
//! The voice draws no noise: the shared stream is left where it was.

use bf_core::dmath::{self, PI};
use bf_core::rng::Generator;
use bf_sound::voice::engine2::reed::ReedParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::pp::{self, SRF};
use bf_sound::voice::real::Rework;
use bf_sound::voice::{PpNoise, Voice};

/// Its register: D flat 1 to B flat 3 (the E flat contrabass, as it sounds).
pub const REGISTER: (i32, i32) = (25, 58);

/// The Composed arrangement's SARRUSOPHONE: its own note (its overtones are built from the instrument's parts, not
/// corrected toward a recording: FluidR3 has no sarrusophone), with a real horn's start and stop, its repeats a
/// little different each time.
pub const REWORK: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.02,
    stop: 0.04,
    keep_shape: false,
    tail: &[],
};

/// The Composed arrangement's SARRUSOPHONE (Voice Engine 2): built from how it works, on the reed engine (the reed a
/// valve the breath pushes shut, the cone its resonances), Sr1, the E flat contrabass sarrusophone: a wide double reed
/// on a wide brass cone with a saxophone's big holes, its lip giving as it is blown harder, its two blades knocking
/// each time they shut, the wave leaning over on its way down the metal; with every technique a reed has, the slap
/// tongue and the smears too (it is also played with a single-reed mouthpiece, and Bechet slapped and smeared on it).
/// Its room is a little longer and darker than the bassoons', a bandstand's shell, kept out of its low end. Classic
/// keeps the note below.
pub static ENGINE2: Instrument = Instrument::built(
    "SARRUSOPHONE",
    Parts::Reed(ReedParts::SR1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 2.7,
            under: 14.5,
            hp: 125.0,
        }),
        amp: None,
    },
);

/// SARRUSOPHONE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct SarrusophoneVoice;

impl Voice for SarrusophoneVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&sar(pp::midi_hz(midi), dur, vel))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn rework(&self) -> Option<&'static Rework> {
        Some(&REWORK)
    }

    fn name(&self) -> &str {
        "SARRUSOPHONE"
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

/// The most overtones a note sums, and how high they go, Hz.
const MOST: usize = 100;
const TOP: f64 = 5200.0;

/// `int((dur + .14) * SR)` samples at 44,100 Hz of a note at `f` Hz held for `dur` seconds at velocity `v`: the
/// double reed's pulse as up to 100 harmonics (those up to 5.2 kHz), summed with a dark and a bright set of weights
/// blended by the note's own level, so louder is brassier; the harmonics near in step, so each period is one stroke,
/// and no two strokes quite as loud over the middle; the even harmonics first (the half-holed start), a small scoop
/// up into the pitch, a slight vibrato from 0.35 s and a 30 ms release after the held length.
///
/// # Panics
/// When `dur` is not a number, or so far below -0.14 s that the note has a negative number of samples.
pub fn sar(f: f64, dur: f64, v: f64) -> Vec<f64> {
    let (att, vib, vrate, scoop, scoop_t) = (0.012, 0.002, 5.0, 0.007, 0.018);
    let n = pp::len(dur + 0.14);
    let t = pp::tt(n);
    // each harmonic's weight as a part of its whole set, dark and bright, the higher the later by a hair (the
    // crook)
    let bump = |fk: f64, at: f64, wide: f64| dmath::exp(-dmath::pow((fk - at) / wide, 2.0));
    let count = ((TOP / f.max(1.0)) as usize).clamp(1, MOST);
    let mut parts: Vec<[f64; 4]> = Vec::with_capacity(count);
    let (mut sd, mut sb) = (0.0, 0.0);
    for k in 1..=count {
        let fk = f * k as f64;
        let body = fk / (fk + 90.0) * (1.0 + 0.7 * bump(fk, 230.0, 150.0));
        let dark = body * dmath::exp(-fk / 420.0);
        let buzz = 1.0 + 0.9 * bump(fk, 1150.0, 420.0) + 0.6 * bump(fk, 2500.0, 700.0);
        let bright = body * buzz * dmath::exp(-fk / 1050.0);
        sd += dark;
        sb += bright;
        let late = 2.5e-6 * fk * fk;
        let (s, c) = (dmath::sin(late), dmath::cos(late));
        parts.push([dark * c, dark * s, bright * c, bright * s]);
    }
    // (the strokes' own small luck, from a stream of its own)
    let mut luck = Generator::new(0x5A44 ^ f.to_bits());
    let (mut stroke, mut was, mut turn) = (1.0, 0.0, 0.0);
    let wobble = 2.0 * PI * vrate;
    t.iter()
        .map(|&t| {
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.03) };
            let env = dmath::pow(clip01(t / att), 1.2) * hold * (0.9 + 0.1 * dmath::exp(-t * 7.0));
            let sway = 1.0 + vib * dmath::sin(wobble * t) * clip01((t - 0.35) / 0.3);
            turn += f * (1.0 - scoop * dmath::exp(-t / scoop_t)) * sway / SRF;
            let phase = turn - turn.floor();
            if phase < was {
                stroke = luck.uniform(0.8, 1.15);
            }
            was = phase;
            let (s1, c1) = (dmath::sin(2.0 * PI * phase), dmath::cos(2.0 * PI * phase));
            let (mut c, mut s) = (1.0, 0.0);
            let (mut dark, mut brt) = ([0.0; 2], [0.0; 2]);
            for (i, w) in parts.iter().enumerate() {
                (c, s) = (c * c1 - s * s1, s * c1 + c * s1);
                dark[i % 2] += w[0] * c + w[1] * s;
                brt[i % 2] += w[2] * c + w[3] * s;
            }
            // (index 0 the odd harmonics, the fundamental among them)
            let open = 1.0 - 0.55 * dmath::exp(-t / 0.045);
            let mb = dmath::pow(clip01(env * v), 1.1);
            let low = (dark[0] * open + dark[1]) / sd;
            let high = (brt[0] * open + brt[1]) / sb * stroke;
            1.4 * (low * (1.0 - mb) + high * mb) * env * v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_is_its_note_at_48k_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let note = SarrusophoneVoice.note(&mut noise, 37.0, 0.8, 0.25);
        let raw = sar(pp::midi_hz(37.0), 0.25, 0.8);
        assert_eq!(note, pp::to_48k(&raw));
        // int((dur + .14) * 44100) samples
        assert_eq!(raw.len(), 17199);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!(
            (SarrusophoneVoice.register(), SarrusophoneVoice.name()),
            (REGISTER, "SARRUSOPHONE")
        );
        assert!(SarrusophoneVoice.can_hold(0.0) && !SarrusophoneVoice.can_hold(-0.2));
        assert!(SarrusophoneVoice.reworked());
        let (a, b) = (
            SarrusophoneVoice.note_real(&mut noise, 37.0, 0.8, 0.25, 0),
            SarrusophoneVoice.note_real(&mut noise, 37.0, 0.8, 0.25, 1),
        );
        assert_eq!(a.len(), b.len());
        assert!(a != b && b.iter().all(|x| x.is_finite()));
        assert_eq!(raw[0], 0.0);
        for m in [REGISTER.0, 37, 46, REGISTER.1] {
            let x = sar(pp::midi_hz(f64::from(m)), 0.4, 0.8);
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((0.2..1.2).contains(&peak), "{m}: {peak}");
            // no step at the start or the end
            assert!(x[1].abs() < 0.01 && x[x.len() - 1].abs() < 0.03 * peak, "{m}");
        }
    }

    /// Louder is brassier: the upper half of the note's energy grows against the whole when it is played harder.
    #[test]
    fn louder_is_brassier() {
        let share = |v: f64| {
            let x = sar(pp::midi_hz(33.0), 0.4, v);
            let d: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
            let e = |y: &[f64]| y.iter().map(|s| s * s).sum::<f64>();
            e(&d) / e(&x)
        };
        assert!(share(1.0) > share(0.3) * 1.5, "{} {}", share(0.3), share(1.0));
    }

    /// Its lowest note is a row of strokes: the loudest tenth of each period stands well over its quietest.
    #[test]
    fn the_lowest_note_is_a_row_of_strokes() {
        let f = pp::midi_hz(f64::from(REGISTER.0));
        let x = sar(f, 0.8, 0.9);
        let per = (SRF / f) as usize;
        for cycle in x[(0.3 * SRF) as usize..(0.7 * SRF) as usize].chunks_exact(per) {
            let e: Vec<f64> = cycle
                .chunks_exact(per / 10)
                .map(|c| c.iter().map(|s| s * s).sum())
                .collect();
            let (top, low) = e.iter().fold((0.0f64, f64::MAX), |(a, b), &v| (a.max(v), b.min(v)));
            assert!(top > 50.0 * low, "{top:.2e} over {low:.2e}");
        }
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = SarrusophoneVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Reed(ReedParts::SR1));
        assert_ne!(inst.parts, crate::fighters::contrabassoon::voice::ENGINE2.parts);
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

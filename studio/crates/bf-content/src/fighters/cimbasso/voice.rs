//! The CIMBASSO's voice: a Studio voice (no Python kit reference), built from how the instrument works.
//!
//! A modern cimbasso is a contrabass trombone on valves: about 3.7 m of tube in F, most of it a wide cylinder (18.5
//! mm), five rotary valves, a trombone's bell pointing straight at the listener and a mouthpiece the size of a
//! tuba's, blown with a cool, fast air stream. So its note has the tuba's depth without the tuba's fog: a dark, hard
//! core of low partials, a ring in the middle where the small bell lets go, and a metal edge that comes in early as
//! it is played louder, a little dirty on the loudest low notes (the lips no longer close alike twice running). It
//! follows the bass trumpet's shape ([`crate::fighters::bass_trumpet::voice`]), an octave lower and heavier.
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

/// Its register: F1, the open horn's own fundamental, to F4: its whole working range. The notes under A1 are below the
/// tuba's register here and level with the sousaphone's; a small speaker carries them by their overtones, which this
/// horn has and the tuba has not.
pub const REGISTER: (i32, i32) = (29, 65);

/// The Composed arrangement's CIMBASSO: its own note (its overtones are built from the instrument's parts, not
/// corrected toward a recording: FluidR3 has no cimbasso), with a real horn's slower start and quicker stop, its
/// repeats a little different each time.
pub const REWORK: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.035,
    stop: 0.045,
    keep_shape: false,
    tail: &[],
};

/// The Composed arrangement's CIMBASSO (Voice Engine 2): built from how it works, on the brass engine, Ci1, the modern
/// cimbasso in F: a trombone's long cylinder and small bell, wider and longer, on a tuba's mouthpiece, so darker and
/// heavier than the trombone and far more focused than the tuba, with every technique it has (the straight, cup,
/// harmon, plunger and practice mutes; a stopped note is an open one), in a light room of its own. Classic keeps the
/// note below.
pub static ENGINE2: Instrument = Instrument::built(
    "CIMBASSO",
    Parts::Brass(BrassParts::CI1),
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

/// The CIMBASSO's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct CimbassoVoice;

impl Voice for CimbassoVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&cim(pp::midi_hz(midi), dur, vel))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn rework(&self) -> Option<&'static Rework> {
        Some(&REWORK)
    }

    fn name(&self) -> &str {
        "CIMBASSO"
    }

    /// Down to -0.16 s: the tone is `int((dur + .16) * SR)` samples.
    fn can_hold(&self, dur: f64) -> bool {
        pp::has_len(dur + 0.16)
    }
}

/// `x` clipped to 0..1 (a NaN stays NaN).
fn clip01(x: f64) -> f64 {
    if x.is_nan() { x } else { x.clamp(0.0, 1.0) }
}

/// `int((dur + .16) * SR)` samples at 44,100 Hz of a note at `f` Hz held for `dur` seconds at velocity `v`: up to
/// 90 harmonics (those up to 7 kHz) summed with a dark and a bright set of weights, blended by the note's own
/// level, so louder is brassier; a small scoop up into the pitch, hardly any vibrato, a firm tongue and a 50 ms
/// release after the held length. Played hard, every other period is a little smaller than the one before: the low
/// note's dirty edge.
///
/// # Panics
/// When `dur` is not a number, or so far below -0.16 s that the note has a negative number of samples.
pub fn cim(f: f64, dur: f64, v: f64) -> Vec<f64> {
    let (att, vib, vrate, scoop, scoop_t) = (0.018, 0.001, 5.0, 0.01, 0.025);
    let n = pp::len(dur + 0.16);
    let t = pp::tt(n);
    let env: Vec<f64> = t
        .iter()
        .map(|&t| {
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.05) };
            let tongue = dmath::pow(clip01(t / att), 1.3);
            // the firm tongue's bite: a little over the held level at the front of the note
            tongue * hold * (0.86 + 0.14 * dmath::exp(-t * 7.0))
        })
        .collect();
    let wobble = 2.0 * PI * vrate;
    let fr: Vec<f64> = t
        .iter()
        .map(|&t| {
            let up = 1.0 - scoop * dmath::exp(-t / scoop_t);
            f * up * (1.0 + vib * dmath::sin(wobble * t) * clip01((t - 0.35) / 0.35))
        })
        .collect();
    let ph: Vec<f64> = dsp::cumsum(&fr).iter().map(|&c| 2.0 * PI * c / SRF).collect();
    // each harmonic's dark and bright weight: the ring of the bell in the middle, the metal over it
    let (ring_f, ring_w, ring_k) = (900.0, 450.0, 0.7);
    let weights: Vec<(f64, f64)> = (1..=90)
        .map(f64::from)
        .take_while(|k| f * k <= 7000.0)
        .map(|k| {
            let fk = f * k;
            let dark = dmath::exp(-fk / 200.0) / dmath::pow(k, 0.5);
            let ring = 1.0 + ring_k * dmath::exp(-dmath::pow((fk - ring_f) / ring_w, 2.0));
            let bright = dmath::exp(-fk / 850.0) / dmath::pow(k, 0.5) * ring;
            // the small bell keeps some of the lowest partials' weight back
            let bell = fk / (fk + 45.0);
            (dark * bell, bright * bell)
        })
        .collect();
    // a low note has many more harmonics than a high one: each set is brought to one level by its energy, so the
    // whole register is as loud
    let energy = |w: fn(&(f64, f64)) -> f64| weights.iter().map(|x| w(x) * w(x)).sum::<f64>().sqrt();
    let (gd, gb) = (0.42 / energy(|w| w.0), 0.37 / energy(|w| w.1));
    (0..n)
        .map(|i| {
            // harmonic k is sin(k x), each from the two before it
            let x = ph[i] + 0.2;
            let (s, c2) = (dmath::sin(x), 2.0 * dmath::cos(x));
            let (mut now, mut last) = (s, 0.0);
            let (mut dark, mut bright) = (0.0, 0.0);
            for (d, b) in &weights {
                dark += d * now;
                bright += b * now;
                (now, last) = (c2 * now - last, now);
            }
            let loud = clip01(env[i] * v);
            let mb = dmath::pow(loud, 1.2);
            let dirt = 1.0 + 0.09 * loud * loud * dmath::cos(0.5 * ph[i]);
            let y = dark * gd * (1.0 - mb) + bright * gb * mb;
            y * dirt * env[i] * v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_is_its_note_at_48k_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let note = CimbassoVoice.note(&mut noise, 41.0, 0.8, 0.25);
        let raw = cim(pp::midi_hz(41.0), 0.25, 0.8);
        assert_eq!(note, pp::to_48k(&raw));
        // int((dur + .16) * 44100) samples
        assert_eq!(raw.len(), 18081);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!((CimbassoVoice.register(), CimbassoVoice.name()), (REGISTER, "CIMBASSO"));
        assert!(CimbassoVoice.can_hold(0.0) && !CimbassoVoice.can_hold(-0.2));
        assert!(CimbassoVoice.reworked());
        let (a, b) = (
            CimbassoVoice.note_real(&mut noise, 41.0, 0.8, 0.25, 0),
            CimbassoVoice.note_real(&mut noise, 41.0, 0.8, 0.25, 1),
        );
        assert_eq!(a.len(), b.len());
        assert!(a != b && b.iter().all(|x| x.is_finite()));
        for m in [REGISTER.0, 41, 53, REGISTER.1] {
            let raw = cim(pp::midi_hz(f64::from(m)), 0.4, 0.9);
            assert_eq!(raw[0], 0.0, "{m}");
            assert!(raw.iter().all(|x| x.is_finite()), "{m}");
            let peak = raw.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((0.2..1.2).contains(&peak), "{m}: {peak}");
        }
    }

    /// The share of a note's energy in its steps from sample to sample: how bright it is.
    fn edge(x: &[f64]) -> f64 {
        let d: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
        let e = |y: &[f64]| y.iter().map(|s| s * s).sum::<f64>();
        e(&d) / e(x)
    }

    /// Louder is brassier: the upper half of the note's energy grows against the whole when it is played harder.
    #[test]
    fn louder_is_brassier() {
        let at = |v: f64| edge(&cim(pp::midi_hz(36.0), 0.4, v));
        assert!(at(1.0) > at(0.3) * 1.5, "{} {}", at(0.3), at(1.0));
    }

    /// Its Classic note sits between the tuba's and the bass trumpet's on the same pitch. (Against the bass trumpet
    /// from D3 up, where both horns have their tunes: that voice's overtones are weighed by their number, so its lowest
    /// notes go dull, and this one keeps its edge down there.)
    #[test]
    fn it_sits_between_the_tuba_and_the_bass_trumpet() {
        use crate::fighters::{bass_trumpet::voice::btr, tuba};
        for m in [50.0, 55.0, 62.0] {
            let f = pp::midi_hz(m);
            let (ci, bt) = (edge(&cim(f, 0.4, 0.8)), edge(&btr(f, 0.4, 0.8)));
            assert!(ci < bt, "{m}: cimbasso {ci}, bass trumpet {bt}");
        }
        for m in [36.0, 41.0, 50.0, 58.0] {
            let ci = edge(&pp::to_48k(&cim(pp::midi_hz(m), 0.4, 0.8)));
            let tu = edge(&tuba::voice::synth(m, 0.8, 0.4));
            assert!(ci > tu, "{m}: cimbasso {ci}, tuba {tu}");
        }
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = CimbassoVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Brass(BrassParts::CI1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

//! The BASS OBOE's voice: a Studio voice (no Python kit reference), built from how the instrument works.
//!
//! The bass oboe (the baritone oboe) is an oboe twice as long, so an octave down: the same narrow conical bore and
//! double reed, a silver crook bent like a question mark, and a bulb-shaped bell. The longer cone puts its formants
//! lower than the English horn's ([`crate::fighters::english_horn::voice`], whose shape this follows): a strong band
//! near 800 Hz and a second near 1.9 kHz, so it is rounder and darker; the closed bulb of the bell holds back the upper
//! partials and keeps the lowest notes hollow. It speaks slower than the English horn and its vibrato is slower, and
//! comes in late.
//!
//! Its part plays the synth directly for its articulations ([`Art`]): a plain tongued note, a short staccato, an
//! accent, a legato note, a flutter-tongued one, a squawk (overblown, scooped up from below, buzzing: the reed
//! honking like a goose) and a fall. The voice the band and the composer ask for is the plain note.
//!
//! The reed noise is the note's own: a generator seeded from the pitch, so the voice draws nothing from the shared
//! noise stream.

use bf_core::dmath::{self, PI};
use bf_core::rng::Generator;
use bf_sound::dsp::{self, FilterKind};
use bf_sound::voice::engine2::reed::ReedParts;
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::pp::{self, SRF};
use bf_sound::voice::real::Rework;
use bf_sound::voice::{PpNoise, Voice};

/// Its register: B2 (the low B flat's neighbour) to F5 (it sounds an octave under its written notes; its top is left out,
/// where it thins).
pub const REGISTER: (i32, i32) = (47, 77);

/// Its formants: `(centre Hz, width Hz, gain)`, each lower than the English horn's.
const FORMANTS: [(f64, f64, f64); 3] = [(780.0, 330.0, 2.0), (1900.0, 520.0, 0.75), (3100.0, 700.0, 0.14)];
/// The vibrato's rate, in Hz, and when it starts to come in, in seconds.
const VRATE: f64 = 4.7;
const VWAIT: f64 = 0.34;
/// The reed noise under the whole note.
const BREATH: f64 = 0.014;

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
    /// Flutter-tongue: how deep the 24-a-second roll cuts into the note (0 to 1).
    pub flutter: f64,
    /// The reed's buzz on the attack.
    pub buzz: f64,
    /// Semitones the pitch falls away over the note's last 0.2 s (a fall).
    pub fall: f64,
}

impl Art {
    /// A plain tongued note.
    pub const PLAIN: Art = Art {
        att: 0.04,
        bright: 0.5,
        vib: 0.0085,
        scoop: 0.008,
        scoop_t: 0.03,
        flutter: 0.0,
        buzz: 0.05,
        fall: 0.0,
    };
    /// A short, dry tongued note: no vibrato.
    pub const STACCATO: Art = Art {
        att: 0.012,
        vib: 0.0,
        scoop: 0.003,
        ..Art::PLAIN
    };
    /// An accent: a hard tongue and a bright note.
    pub const ACCENT: Art = Art {
        att: 0.01,
        bright: 0.85,
        buzz: 0.1,
        ..Art::PLAIN
    };
    /// A slurred note: it swells in, with the vibrato coming in.
    pub const LEGATO: Art = Art {
        att: 0.08,
        scoop: 0.0,
        vib: 0.01,
        buzz: 0.02,
        ..Art::PLAIN
    };
    /// Flutter-tongue: a rolled, buzzing note.
    pub const FLUTTER: Art = Art {
        bright: 0.75,
        vib: 0.0,
        flutter: 0.5,
        ..Art::PLAIN
    };
    /// A squawk: the reed overblown, scooped up from a third under and buzzing (the crook honking).
    pub const SQUAWK: Art = Art {
        att: 0.008,
        bright: 1.0,
        vib: 0.0,
        scoop: 0.16,
        scoop_t: 0.06,
        flutter: 0.15,
        buzz: 0.3,
        fall: 0.0,
    };
    /// A fall: the note drops away at its end.
    pub const FALL: Art = Art {
        bright: 0.7,
        fall: 5.0,
        ..Art::PLAIN
    };
}

/// The Composed arrangement's BASS OBOE: its own note (its overtones built from the instrument's parts), with a long
/// tube's slower start, its repeats a little different each time.
pub const REWORK: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.055,
    stop: 0.032,
    keep_shape: false,
    tail: &[],
};

/// The Composed arrangement's BASS OBOE (Voice Engine 2): built from how it works, on the reed engine, Hb1: the oboe's
/// double reed on a cone twice as long, a silver crook and the closed bulb bell, so its formants sit an octave under the
/// oboe's and its top is veiled; a slow vibrato that comes in late; every technique a double reed has, in a light room of
/// its own. Classic keeps the note below.
pub static ENGINE2: Instrument = Instrument::built(
    "BASS OBOE",
    Parts::Reed(ReedParts::HB1),
    Space {
        width: 0.0,
        tilt: 0.0,
        home: Some(Home {
            length: 2.6,
            under: 14.0,
            hp: 90.0,
        }),
        amp: None,
    },
);

/// The BASS OBOE's voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct BassOboeVoice;

impl Voice for BassOboeVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&hautbois(pp::midi_hz(midi), dur, vel, &Art::PLAIN))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn rework(&self) -> Option<&'static Rework> {
        Some(&REWORK)
    }

    fn name(&self) -> &str {
        "BASS OBOE"
    }

    /// Down to -0.13 s: the tone is `int((dur + .13) * SR)` samples.
    fn can_hold(&self, dur: f64) -> bool {
        pp::has_len(dur + 0.13)
    }
}

/// `x` clipped to 0..1 (a NaN stays NaN).
fn clip01(x: f64) -> f64 {
    if x.is_nan() { x } else { x.clamp(0.0, 1.0) }
}

/// One note of the bass oboe at 48,000 Hz, played as `art` says (the part's own notes).
pub fn note_48k(midi: f64, dur: f64, vel: f64, art: &Art) -> Vec<f64> {
    pp::to_48k(&hautbois(pp::midi_hz(midi), dur, vel, art))
}

/// `int((dur + .13) * SR)` samples at 44,100 Hz of a note at `f` Hz held for `dur` seconds at velocity `v`, played
/// as `art` says: the harmonics up to 9 kHz weighted by the bass oboe's formants, darker the softer it is played
/// and held back over 2 kHz by the bulb bell; a weak, hollow fundamental in the low notes; every note about as loud; a
/// scoop up into the pitch, a slow vibrato blooming from 0.34 s, the reed's buzz on the tongue, its noise under the
/// note, and a 40 ms release.
///
/// # Panics
/// When `dur` is not a number, or so far below -0.13 s that the note has a negative number of samples.
pub fn hautbois(f: f64, dur: f64, v: f64, art: &Art) -> Vec<f64> {
    let n = pp::len(dur + 0.13);
    let t = pp::tt(n);
    let att = art.att.max(1e-4);
    let w = 2.0 * PI * VRATE;
    let fr: Vec<f64> = t
        .iter()
        .map(|&t| {
            let scoop = 1.0 - art.scoop * dmath::exp(-t / art.scoop_t.max(1e-4));
            let vib = 1.0 + art.vib * dmath::sin(w * t) * clip01((t - VWAIT) / 0.3);
            let drop = art.fall * clip01((t - (dur - 0.2)) / 0.3);
            f * scoop * vib * dmath::pow(2.0, -drop / 12.0)
        })
        .collect();
    let ph: Vec<f64> = dsp::cumsum(&fr).iter().map(|&c| 2.0 * PI * c / SRF).collect();
    let mut x = vec![0.0; n];
    let (mut tot, mut power) = (0.0, 0.0);
    for k in 1..48 {
        let kf = f64::from(k);
        let fk = f * kf;
        if fk > 9000.0 {
            break;
        }
        let mut formants = 0.0;
        for (c, wd, g) in FORMANTS {
            formants += g * dmath::exp(-dmath::pow((fk - c) / wd, 2.0));
        }
        let mut a = dmath::pow(kf, -0.5) * (0.24 + formants);
        // louder is brighter; the closed bulb of the bell veils the top
        a *= dmath::exp(-fk / (1700.0 + 3000.0 * art.bright * v));
        a /= 1.0 + dmath::pow(fk / 2000.0, 2.0) * 0.6;
        if k == 1 {
            // a weak, hollow fundamental down low
            a *= ((f - 100.0) / 220.0).clamp(0.35, 0.85);
        }
        let shift = 0.6 * kf;
        for (o, &p) in x.iter_mut().zip(&ph) {
            *o += a * dmath::sin(kf * p + shift);
        }
        tot += a;
        power += a * a;
    }
    // mostly by the power, so its many-voiced low notes sound as loud as the high ones (within 3 dB)
    let level = dmath::pow(tot, 0.35) * dmath::pow(1.9 * power.sqrt(), 0.65) + 1e-9;
    let seed = f * 10.0;
    assert!(seed.is_finite(), "cannot convert float {seed} to integer");
    let mut rng = Generator::new((seed as i64).rem_euclid(100_019) as u64);
    let nz: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
    let nb = dsp::sosfilt(&dsp::butter_sos(FilterKind::Bp, &[1100.0, 3000.0], 2, SRF), &nz);
    (0..n)
        .map(|i| {
            let t = t[i];
            let rise = dmath::pow(clip01(t / att), 1.2);
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / 0.04) };
            let roll = 1.0 - art.flutter * (0.5 + 0.5 * dmath::sin(2.0 * PI * 24.0 * t));
            let env = rise * hold * (1.0 + 0.1 * dmath::exp(-t / 0.05)) * roll;
            let tone = x[i] / level + nb[i] * (art.buzz * dmath::exp(-t / 0.035) + BREATH) * 0.6;
            tone * env * v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_voice_is_the_plain_note_at_48k_and_draws_no_noise() {
        let mut noise = PpNoise::start();
        let note = BassOboeVoice.note(&mut noise, 57.0, 0.8, 0.25);
        let raw = hautbois(pp::midi_hz(57.0), 0.25, 0.8, &Art::PLAIN);
        assert_eq!(note, pp::to_48k(&raw));
        // int((dur + .13) * 44100) samples
        assert_eq!(raw.len(), 16758);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        assert_eq!(
            (BassOboeVoice.register(), BassOboeVoice.name()),
            (REGISTER, "BASS OBOE")
        );
        assert!(BassOboeVoice.can_hold(-0.13) && !BassOboeVoice.can_hold(-0.14));
    }

    #[test]
    fn every_way_of_playing_is_a_finite_note_that_dies_away() {
        for art in [
            Art::PLAIN,
            Art::STACCATO,
            Art::ACCENT,
            Art::LEGATO,
            Art::FLUTTER,
            Art::SQUAWK,
            Art::FALL,
        ] {
            let x = hautbois(pp::midi_hz(55.0), 0.4, 0.9, &art);
            assert!(x.iter().all(|v| v.is_finite()), "{art:?}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((0.1..1.5).contains(&peak), "{art:?} {peak}");
            let end = x[x.len() - 441..].iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(end < 0.1 * peak, "{art:?} {end}");
        }
    }

    #[test]
    fn its_notes_are_as_loud_from_the_bottom_to_the_top() {
        let level = |m: i32| {
            let x = hautbois(pp::midi_hz(f64::from(m)), 0.4, 0.7, &Art::PLAIN);
            10.0 * dmath::log10(x[4410..15435].iter().map(|v| v * v).sum::<f64>() / 11025.0)
        };
        let all: Vec<f64> = (REGISTER.0..=REGISTER.1).map(level).collect();
        let (lo, hi) = all
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(hi - lo < 3.5, "{lo:.1} to {hi:.1} dB");
    }

    #[test]
    fn it_is_darker_than_the_english_horn() {
        // the share of the level over 1.6 kHz, its own against the English horn's on the same note
        let high = |x: &[f64]| {
            let hp = dsp::sosfilt(&dsp::butter_sos(FilterKind::Hp, &[1600.0], 4, SRF), x);
            let e = |y: &[f64]| y[4410..13230].iter().map(|v| v * v).sum::<f64>();
            e(&hp) / e(x)
        };
        let f = pp::midi_hz(60.0);
        let bo = hautbois(f, 0.4, 0.8, &Art::PLAIN);
        let eh =
            crate::fighters::english_horn::voice::cor(f, 0.4, 0.8, &crate::fighters::english_horn::voice::Art::PLAIN);
        assert!(high(&bo) < high(&eh) * 0.8, "{} {}", high(&bo), high(&eh));
    }

    #[test]
    fn under_composed_the_voice_is_the_built_instrument() {
        let inst = BassOboeVoice.engine2().expect("a Voice Engine 2 instrument");
        assert!(std::ptr::eq(inst, &ENGINE2));
        assert_eq!(inst.parts, Parts::Reed(ReedParts::HB1));
        assert_eq!(inst.space.amp, None);
        assert!(inst.space.home.is_some());
    }
}

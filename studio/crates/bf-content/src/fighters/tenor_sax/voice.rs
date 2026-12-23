//! TENOR SAX's instrument voice: `pp_bridge.voice('TENOR SAX', midi, vel, dur)`, and the tone its part plays.
//!
//! `pp_bridge` plays one note through `series/instrument-history/tenorsax_lowpoly.py`'s `synth`, which is
//! `tenor_tone(_midi_hz(m), dur, v, honk=.35)`: the tenor's husky honk. Up to 69 harmonics (those up to 9 kHz)
//! rolled off by frequency through the tenor's own colour (a broad low formant near 620 Hz, a bump near 1.5 kHz),
//! on a pitch that scoops up into the note with a lazy vibrato on long notes, a growl, and a breathy, airy noise
//! band that never quite goes away. `honk` (0 to 1) is the rock 'n' roll honk: a bigger scoop, more growl and bark
//! and the reed's slap on the attack. `sub` (0 to 1) is the subtone: fewer harmonics, the breath up, a slower
//! attack. The note is made at 44,100 Hz and resampled to 48,000 Hz.
//!
//! The breath draws from a generator of its own, seeded from the pitch and the length
//! (`default_rng(int(f * 10 + dur * 1000) % 100003)`), so the shared noise stream is left where it was.
//!
//! The part (`sound.rs`) calls [`tenor_tone`] itself with its own `honk` and `sub`, as the Python part does.

use bf_core::dmath::{self, PI};
use bf_core::py::{self, py_max};
use bf_core::rng::Generator;
use bf_sound::dsp::{self, FilterKind};
use bf_sound::voice::engine2::reed::{self, LineNote, Reed, ReedParts, Start};
use bf_sound::voice::engine2::space::{Home, Space};
use bf_sound::voice::engine2::{Instrument, Parts};
use bf_sound::voice::pp::{self, SRF};
use bf_sound::voice::real::{self, Profile, Shape};
use bf_sound::voice::{PpNoise, Voice};

/// TENOR SAX's register in `pp_bridge`'s roster (`('TENOR SAX', 'tenorsax_lowpoly', 'ball', (44, 76), 0, 1.06)`).
pub const REGISTER: (i32, i32) = (44, 76);

/// `synth`'s `honk`: the honk of the note `pp_bridge.voice` plays.
pub const VOICE_HONK: f64 = 0.35;

/// `FORMANTS`: `(centre Hz, width Hz, gain)`.
const FORMANTS: [(f64, f64, f64); 3] = [(620.0, 340.0, 1.6), (1500.0, 560.0, 0.85), (2800.0, 850.0, 0.25)];

/// `tenor_tone`'s default `bright`.
const BRIGHT: f64 = 0.42;

/// A real tenor sax's first eight overtones, dB under the strongest (FluidR3, `bf-harness/tests/reference/fluidr3.json`,
/// written by `cargo run --release -p bf-harness --example references -- profile "tenor sax" 44 76`).
#[rustfmt::skip]
pub const PROFILE: &Profile = &[
    (44, [-5.6, -0.4, -14.1, -8.6, -12.6, 0.0, -9.2, -25.3]),
    (45, [-5.6, -0.5, -14.1, -8.6, -12.8, 0.0, -9.0, -24.8]),
    (46, [-5.6, -0.5, -14.0, -8.6, -13.1, 0.0, -8.8, -24.2]),
    (47, [-5.6, -0.5, -14.0, -8.5, -13.5, 0.0, -8.6, -23.4]),
    (48, [-2.3, -8.6, -2.2, 0.0, -7.5, -12.9, -25.9, -13.0]),
    (49, [-2.3, -8.5, -2.2, 0.0, -7.7, -12.9, -26.3, -12.9]),
    (50, [-11.6, -11.5, -0.0, 0.0, -15.2, -5.9, -15.1, -9.3]),
    (51, [-11.6, -11.7, -0.0, 0.0, -15.3, -5.9, -15.0, -9.2]),
    (52, [-15.3, -1.0, -21.4, 0.0, -14.1, -21.7, -17.1, -19.7]),
    (53, [-15.4, -1.1, -21.6, 0.0, -14.1, -21.2, -17.4, -19.5]),
    (54, [-7.2, 0.0, -13.0, -11.3, -12.2, -8.2, -5.2, -17.9]),
    (55, [-7.2, 0.0, -12.9, -11.4, -12.1, -8.2, -5.3, -18.1]),
    (56, [-3.4, 0.0, -11.4, -17.0, -17.8, -8.8, -16.9, -21.4]),
    (57, [-3.4, 0.0, -11.6, -17.0, -17.7, -9.1, -17.1, -21.3]),
    (58, [-1.5, 0.0, -3.5, -10.6, -4.4, -3.5, -3.6, -18.4]),
    (59, [-1.6, 0.0, -3.5, -10.6, -4.5, -3.7, -3.8, -18.3]),
    (60, [0.0, -1.3, -24.3, -21.1, -18.2, -17.0, -12.2, -13.1]),
    (61, [0.0, -1.2, -24.3, -20.9, -18.1, -17.0, -12.2, -12.8]),
    (62, [-1.1, 0.0, -6.9, -20.4, -25.2, -8.3, -8.8, -13.3]),
    (63, [-1.1, 0.0, -7.0, -21.0, -24.9, -8.2, -8.7, -12.9]),
    (64, [-5.7, 0.0, -4.5, -1.7, -5.9, -10.6, -4.0, -17.9]),
    (65, [-5.6, 0.0, -4.3, -1.8, -6.7, -11.3, -4.1, -17.9]),
    (66, [0.0, -11.2, -19.4, -15.1, -0.7, -14.7, -32.0, -15.5]),
    (67, [0.0, -10.9, -19.4, -15.8, -0.7, -15.9, -32.3, -15.5]),
    (68, [-9.8, -5.5, 0.0, -6.9, -8.0, -17.4, -26.2, -36.1]),
    (69, [-9.9, -5.8, 0.0, -7.7, -8.0, -17.8, -26.5, -36.9]),
    (70, [-3.8, -10.2, -12.7, 0.0, -6.9, -20.4, -14.0, -31.1]),
    (71, [-3.2, -9.3, -12.3, 0.0, -6.2, -20.2, -13.7, -31.4]),
    (72, [0.0, -4.0, -3.6, -10.8, -16.7, -13.2, -22.8, -25.5]),
    (73, [0.0, -3.8, -3.7, -10.3, -17.3, -13.4, -22.8, -26.2]),
    (74, [-4.6, -7.5, -0.9, 0.0, -16.0, -27.1, -17.4, -17.8]),
    (75, [-4.6, -7.4, -1.1, 0.0, -16.6, -26.9, -17.4, -18.2]),
    (76, [-4.6, -7.1, -1.1, 0.0, -17.4, -26.3, -17.4, -18.6]),
];

/// The most the Composed tenor scoops up into a note, a share of its pitch (a fifth of a semitone): the tone's own
/// scoop starts a honk over a semitone flat, which slides.
pub const STEADY_SCOOP: f64 = 0.012;

/// The Composed arrangement's tenor (sound upgrade, stage 3, S1): the real one's overtones at the note's pitch, its
/// time to speak and to stop (FluidR3: 31 ms to speak, 63 ms to a tenth after the release), and a reed buzz.
pub fn shape(f: f64) -> Shape {
    Shape {
        levels: real::levels(PROFILE, real::midi_of(f)),
        speak: 0.032,
        release: 0.027,
        buzz: 0.05,
    }
}

/// TENOR SAX's Pixel Pitch voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct TenorSaxVoice;

/// The Composed arrangement's TENOR SAX (Voice Engine 2): built from how it works, on the reed engine (Aedan's pick
/// Ts2, the jazz tenor: an open mouthpiece, darker than the alto's, with a wide, slow vibrato), with every technique it
/// has, in a light room of its own (`docs/studio/voice-engine-2-instruments.md`, "The reeds"). Classic keeps the note
/// below.
pub static ENGINE2: Instrument = Instrument::built(
    "TENOR SAX",
    Parts::Reed(ReedParts::TS2),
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

impl Voice for TenorSaxVoice {
    fn engine2(&self) -> Option<&'static Instrument> {
        Some(&ENGINE2)
    }

    fn note(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64) -> Vec<f64> {
        pp::to_48k(&synth(midi, vel, dur))
    }

    fn register(&self) -> (i32, i32) {
        REGISTER
    }

    fn reworked(&self) -> bool {
        true
    }

    fn note_real(&self, _noise: &mut PpNoise, midi: f64, vel: f64, dur: f64, variant: u64) -> Vec<f64> {
        pp::to_48k(&tenor_tone_real(midi_hz(midi), dur, vel, VOICE_HONK, 0.0, variant))
    }

    fn name(&self) -> &str {
        "TENOR SAX"
    }

    /// Down to -0.18 s: the tone is `int((dur + .18) * SR)` samples, and numpy refuses a negative count.
    fn can_hold(&self, dur: f64) -> bool {
        pp::has_len(dur + 0.18)
    }
}

/// `_midi_hz(m)`: the module's own, `440.0 * 2 ** ((m - 69) / 12.0)`.
pub fn midi_hz(m: f64) -> f64 {
    440.0 * dmath::pow(2.0, (m - 69.0) / 12.0)
}

/// `tenorsax_lowpoly.synth` for the one note `pp_bridge.voice` asks: `tenor_tone(_midi_hz(m), dur, v, honk=.35)`,
/// at 44,100 Hz, before it is resampled.
///
/// # Panics
/// As [`tenor_tone`].
pub fn synth(midi: f64, vel: f64, dur: f64) -> Vec<f64> {
    tenor_tone(midi_hz(midi), dur, vel, VOICE_HONK, 0.0)
}

/// `tenor_tone(f, dur, v, honk=honk, sub=sub, bright=.42)`: the tone at `f` Hz held for `dur` seconds at velocity
/// `v`, `int((dur + .18) * SR)` samples at 44,100 Hz.
///
/// # Panics
/// Where Python raises: `dur` is not a number, or so far below -0.18 s that the note has a negative number of
/// samples; a pitch and length whose seed `int(f * 10 + dur * 1000)` is not a whole number an integer holds.
pub fn tenor_tone(f: f64, dur: f64, v: f64, honk: f64, sub: f64) -> Vec<f64> {
    tone(f, dur, v, honk, sub, None)
}

/// The tenor under the Composed arrangement (sound upgrade, stage 3, S1): [`tenor_tone`] with its scoop held to
/// [`STEADY_SCOOP`], its first eight overtones moved to a real tenor sax's at that pitch, a real tenor's speed to
/// speak and to stop, a reed buzz, and the small differences of the `variant`th repeat of the note (a few cents, a
/// little level).
///
/// # Panics
/// As [`tenor_tone`].
pub fn tenor_tone_real(f: f64, dur: f64, v: f64, honk: f64, sub: f64, variant: u64) -> Vec<f64> {
    let (pitch, level) = if variant == 0 {
        (1.0, 1.0)
    } else {
        real::wobble(real::pitch_seed(f) ^ (variant << 32), 4.0, 0.04)
    };
    tone(f * pitch, dur, v * level, honk, sub, Some(&shape(f)))
}

/// [`tenor_tone`], and [`tenor_tone_real`] where `real` shapes it.
fn tone(f: f64, dur: f64, v: f64, honk: f64, sub: f64, real: Option<&Shape>) -> Vec<f64> {
    let n = pp::len(dur + 0.18);
    let t = pp::tt(n);
    let att = 0.014 + 0.05 * sub;
    let rel: f64 = if dur < 0.15 { 0.04 } else { 0.07 };
    let (att, rel) = match real {
        Some(r) => (r.speak + 0.05 * sub, rel.min(r.release)),
        None => (att, rel),
    };
    // fr = f * (1 - (.03 + .06 * honk) * np.exp(-t / (.05 + .03 * honk))): the scoop up into the note
    // fr = fr * (1 + .0045 * np.sin(2 * np.pi * 5.1 * t) * np.clip((t - .22) / .3, 0, 1)): a lazy vibrato
    let (depth, fall) = (0.03 + 0.06 * honk, 0.05 + 0.03 * honk);
    let depth = if real.is_some() { depth.min(STEADY_SCOOP) } else { depth };
    let vib = 2.0 * PI * 5.1;
    let fr: Vec<f64> = t
        .iter()
        .map(|&t| {
            let fr = f * (1.0 - depth * dmath::exp(-t / fall));
            fr * (1.0 + 0.0045 * dmath::sin(vib * t) * ((t - 0.22) / 0.3).clamp(0.0, 1.0))
        })
        .collect();
    // ph = 2 * np.pi * np.cumsum(fr) / SR
    let ph: Vec<f64> = dsp::cumsum(&fr).iter().map(|&c| 2.0 * PI * c / SRF).collect();
    let mut x = vec![0.0; n];
    let mut tot = 0.0;
    let br = BRIGHT + 0.3 * honk - 0.35 * sub;
    let mut amps = Vec::new();
    for k in 1..70 {
        let k = f64::from(k);
        let fk = f * k;
        if fk > 9000.0 {
            break;
        }
        // a = k ** -.75 * (.3 + sum(g * math.exp(-((fk - c) / w) ** 2) for c, w, g in FORMANTS))
        let mut formants = 0.0;
        for (c, w, g) in FORMANTS {
            formants += g * dmath::exp(-dmath::pow((fk - c) / w, 2.0));
        }
        let mut a = dmath::pow(k, -0.75) * (0.3 + formants);
        // a *= math.exp(-fk / max(500.0, 1100 + 3600 * br * v))
        a *= dmath::exp(-fk / py_max(500.0, 1100.0 + 3600.0 * br * v));
        amps.push(a);
    }
    if let Some(r) = real {
        real::reshape(&mut amps, &r.levels);
    }
    for (k, &a) in amps.iter().enumerate() {
        let k = (k + 1) as f64;
        let shift = 0.37 * k;
        for (x, &ph) in x.iter_mut().zip(&ph) {
            *x += a * dmath::sin(k * ph + shift);
        }
        tot += a;
    }
    let tot = tot + 1e-9;
    if let Some(r) = real {
        real::buzz(&mut x, real::pitch_seed(f) ^ 0x5EED, r.buzz);
    }
    // x *= 1 + gr * np.sin(2 * np.pi * 31 * t + 2.6 * np.sin(2 * np.pi * 6.5 * t)): the growl
    let gr = 0.04 + 0.26 * honk;
    let (growl, wobble) = (2.0 * PI * 31.0, 2.0 * PI * 6.5);
    for (x, &t) in x.iter_mut().zip(&t) {
        *x /= tot;
        *x *= 1.0 + gr * dmath::sin(growl * t + 2.6 * dmath::sin(wobble * t));
    }
    let seed = py::imod_py(whole(f * 10.0 + dur * 1000.0), 100_003) as u64;
    let mut rng = Generator::new(seed);
    // rng.standard_normal(n), twice: the first for the husk, the second for the air
    let first: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
    let second: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
    let nz = dsp::sosfilt(&dsp::butter_sos(FilterKind::Bp, &[380.0, 2600.0], 2, SRF), &first);
    let air = dsp::sosfilt(&dsp::butter_sos(FilterKind::Bp, &[2200.0, 7000.0], 2, SRF), &second);
    let husk = 0.05 + 0.06 * sub + 0.03 * (1.0 - v);
    let air_k = 0.012 + 0.012 * sub;
    // x += nz * husk * (.65 + 1.4 * np.exp(-t * 16)) + air * (.012 + .012 * sub)
    for i in 0..n {
        x[i] += nz[i] * husk * (0.65 + 1.4 * dmath::exp(-t[i] * 16.0)) + air[i] * air_k;
    }
    if honk != 0.0 {
        // the reed's slap on a hard attack
        let k = pp::len(0.028).min(n);
        let slap = 2.0 * PI * 190.0;
        for i in 0..k {
            let tt = t[i];
            x[i] +=
                0.45 * honk * (dmath::sin(slap * tt) * dmath::exp(-tt * 110.0) + nz[i] * dmath::exp(-tt * 240.0) * 2.0);
        }
    }
    let bump = 0.18 + 0.2 * honk;
    (0..n)
        .map(|i| {
            let t = t[i];
            // env = np.minimum(1, t / att) ** 1.3 * np.where(t < dur, 1, np.exp(-(t - dur) / rel))
            //       * (1 + (.18 + .2 * honk) * np.exp(-t / .05))
            let rise = if t / att < 1.0 { t / att } else { 1.0 };
            let hold = if t < dur { 1.0 } else { dmath::exp(-(t - dur) / rel) };
            let env = dmath::pow(rise, 1.3) * hold * (1.0 + bump * dmath::exp(-t / 0.05));
            x[i] * env * v
        })
        .collect()
}

/// `int(x)` for the generator's seed.
///
/// # Panics
/// When `x` is not a number an `i64` holds (Python raises for NaN and infinity; a seed that large never comes from
/// a pitch and a length).
fn whole(x: f64) -> i64 {
    assert!(
        x.is_finite() && x.abs() < 9.0e18,
        "cannot convert float {x} to an integer seed"
    );
    x as i64
}

// ---------------------------------------------------------------------------------------------------------------------
// the goose: the tenor's second form (`sound_form2.rs`)

/// How long before the blow a honk's first syllable starts, seconds: "a-HONK".
pub const GRUNT: f64 = 0.06;
/// How often the goose's throat rolls in a honk, times a second (the ear hears 30 a second as rough, not as a note).
pub const ROLL: f64 = 30.0;
/// How deep it rolls: a honk drops to this at the bottom of each roll.
const ROLLED: f64 = 0.44;
/// How loud the grunt is beside the honk, and the low note that rumbles on under it.
const GRUNT_LEVEL: f64 = 0.36;
const RUMBLE: f64 = 0.35;
/// A honk is cut dead: over this many seconds.
const CUT: f64 = 0.018;
/// The breath builds behind the tongue this long before a line's first note, seconds (it is cut off again).
const LEAD: f64 = 0.04;

/// The goose's reed: the tenor's own with the chamber's hum at 650 Hz nearly gone (it drowned the low grunt) and the
/// nose's bands in its place, near 1 and 2.6 kHz.
const GOOSE: Reed = Reed {
    mp_h: 0.4,
    breath: 0.022,
    air: 0.008,
    form: &[(1020.0, 4.0, 1.4), (2600.0, 9.0, 1.1), (3900.0, 4.0, 1.2)],
    ..*ReedParts::TS2.reed
};

/// The shapes its beak makes, so no two honks in a row are the same word: how open it is at the grunt, at the honk and
/// at its end (the band it lifts, Hz), and how much it lifts.
pub const VOWELS: [(f64, f64, f64, f64); 5] = [
    (560.0, 1080.0, 640.0, 1.5),
    (480.0, 940.0, 520.0, 1.7),
    (640.0, 1240.0, 900.0, 1.4),
    (520.0, 1010.0, 1010.0, 1.6),
    (600.0, 860.0, 480.0, 1.8),
];

/// One honk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Honk {
    /// The low note it grunts on and rumbles on; it breaks to the octave over it.
    pub midi: f64,
    /// How long it is held after the blow, seconds.
    pub secs: f64,
    /// Which of [`VOWELS`].
    pub vowel: usize,
    /// How far off its note the bird is, cents.
    pub cents: f64,
    /// How hard it honks, 0 to 1.
    pub force: f64,
    /// Its overtones fight: the octave, the twelfth and a sour octave at once.
    pub split: bool,
    /// How far it sags at its end, semitones.
    pub fall: f64,
}

/// A smooth step from 0 to 1 over `0..1`.
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// How loud `x` is (RMS) from `a` to `b` seconds.
fn loud(x: &[f64], a: f64, b: f64) -> f64 {
    let at = |t: f64| ((t.max(0.0) * bf_sound::SRF) as usize).min(x.len());
    let s = &x[at(a)..at(b).max(at(a))];
    (s.iter().map(|v| v * v).sum::<f64>() / s.len().max(1) as f64).sqrt() + 1e-9
}

/// The beak: lifts one band of `x` by `amount`, its centre moving as `at` says (Hz at a time in seconds).
fn beak(x: &mut [f64], amount: f64, at: impl Fn(f64) -> f64) {
    const R: f64 = 0.5 / 2.6;
    let (mut s1, mut s2, mut g) = (0.0, 0.0, 0.0);
    for (i, v) in x.iter_mut().enumerate() {
        if i % 16 == 0 {
            g = dmath::tan(PI * at(i as f64 / bf_sound::SRF) / bf_sound::SRF);
        }
        let hp = (*v - (2.0 * R + g) * s1 - s2) / (1.0 + 2.0 * R * g + g * g);
        let bp = g * hp + s1;
        let lp = g * bp + s2;
        s1 = g * hp + bp;
        s2 = g * bp + lp;
        *v += amount * 2.0 * R * bp;
    }
}

/// `notes` on `reed`, from time 0 on, `secs` long, at 48,000 Hz (their level the reed's own).
fn blown(reed: &Reed, notes: &[LineNote], seed: u64, secs: f64) -> Vec<f64> {
    let late: Vec<LineNote> = notes.iter().map(|n| LineNote { t: n.t + LEAD, ..*n }).collect();
    let mut x = reed::line(reed, &late, seed, LEAD + secs, bf_sound::SRF);
    x.drain(..((LEAD * bf_sound::SRF) as usize).min(x.len()));
    x
}

/// A honk at 48,000 Hz: "a-HONK". It starts with a slapped grunt on the low note, scooped up into it, [`GRUNT`]
/// seconds long, and breaks over the octave key on the blow, the low note rumbling on under it; the beak opens as it
/// breaks and closes at the end, the throat rolls [`ROLL`] times a second, and it is cut dead. The honk proper is
/// 1 loud (RMS).
pub fn honk(h: &Honk, seed: u64) -> Vec<f64> {
    let secs = h.secs.max(0.05);
    let (low, end) = (h.midi + h.cents / 100.0, GRUNT + secs);
    let len = end + 0.04;
    let vel = 0.55 + 0.45 * h.force.clamp(0.0, 1.0);
    let rolled = |n: LineNote| LineNote {
        growl: 1.0,
        growl_hz: Some(ROLL),
        ..n
    };
    let grunt = rolled(LineNote {
        slap: 1.0,
        scoop: Some((150.0, 0.0, 0.8 * GRUNT)),
        ..LineNote::plain(0.0, low, GRUNT, 0.75 * vel)
    });
    let sag = Some((-100.0 * h.fall, 0.55 * secs, 0.45 * secs));
    let body = |midi: f64, reg: f64| {
        rolled(LineNote {
            reg: Some(reg),
            accent: 0.8,
            stop_tongue: true,
            bend: sag,
            ..LineNote::plain(GRUNT, midi, secs, vel)
        })
    };
    let broken = LineNote {
        start: Start::Slur,
        scoop: Some((90.0, 0.0, 0.03)),
        ..body(low + 12.0, 2.0)
    };
    let mut x = blown(&GOOSE, &[grunt, broken], seed, len);
    if h.split {
        for (midi, reg, much) in [(low + 18.55, 3.0, 0.8), (low + 12.6, 2.0, 0.6)] {
            let y = blown(&GOOSE, &[body(midi, reg)], seed + reg as u64, len);
            x.iter_mut().zip(&y).for_each(|(o, v)| *o += much * v);
        }
    }
    // the low note under it all, only its bottom
    let under = LineNote {
        t: 0.0,
        dur: end,
        bend: sag.map(|(c, at, over)| (c, GRUNT + at, over)),
        ..body(low, 1.0)
    };
    let under = bf_sound::synth::lp(&blown(&GOOSE, &[under], seed + 5, len), 260.0, 2);
    let k = RUMBLE * loud(&x, GRUNT, end) / loud(&under, GRUNT, end);
    x.iter_mut().zip(&under).for_each(|(o, u)| *o += k * u);
    let (shut, open, close, amount) = VOWELS[h.vowel % VOWELS.len()];
    beak(&mut x, amount, |t| {
        if t < GRUNT + 0.03 {
            shut + (open - shut) * ease((t - GRUNT + 0.01) / 0.04)
        } else {
            open + (close - open) * ease((t - GRUNT - 0.5 * secs) / (0.5 * secs))
        }
    });
    // each syllable to its level, the honk pushed into its own grit, and then the roll
    let (a, b) = (loud(&x, 0.01, GRUNT), loud(&x, GRUNT, end));
    for (i, v) in x.iter_mut().enumerate() {
        let on = i as f64 / bf_sound::SRF - GRUNT;
        let up = ease(0.5 + on / 0.008);
        *v = dmath::tanh(*v * (GRUNT_LEVEL / a * (1.0 - up) + 1.1 / b * up));
        if on > 0.0 {
            *v *= 1.0 - 0.5 * (1.0 - ROLLED) * ease(on / 0.03) * (1.0 - dmath::cos(2.0 * PI * ROLL * on));
        }
        *v *= 1.0 - ease((on - secs) / CUT);
    }
    let b = loud(&x, GRUNT, end);
    x.iter_mut().for_each(|v| *v /= b);
    x
}

/// `notes` sung on the tenor as it is, from the first one's start, at 48,000 Hz, as loud as 1 (RMS) while they are
/// held: the goose's own tune, its pulling and its falling.
pub fn sung(notes: &[LineNote], seed: u64) -> Vec<f64> {
    let end = notes.iter().map(|n| n.t + n.dur).fold(0.0, f64::max);
    let over = notes.iter().filter_map(|n| n.fall).map(|f| f.1).fold(0.0, f64::max);
    let mut x = blown(ReedParts::TS2.reed, notes, seed, end + over + 0.15);
    // (its low notes are all spikes: pushed a little, they are as loud without them)
    let k = 0.45 / loud(&x, 0.0, end);
    x.iter_mut().for_each(|v| *v = dmath::tanh(k * *v));
    let k = 1.0 / loud(&x, 0.0, end);
    x.iter_mut().for_each(|v| *v *= k);
    x
}

/// A gosling at 48,000 Hz: a mouthpiece alone, one short note that chirps up into `midi` and falls `fall` semitones
/// (up again under 0). Its loudest sample is 1.
pub fn peep(midi: f64, fall: f64, seed: u64) -> Vec<f64> {
    let note = LineNote {
        scoop: Some((350.0, 0.0, 0.025)),
        bend: Some((-100.0 * fall, 0.04, 0.05)),
        stop_tongue: true,
        ..LineNote::plain(0.0, midi, 0.09, 0.7)
    };
    let mut x = blown(ReedParts::SO1.reed, &[note], seed, 0.15);
    let peak = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= peak);
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_tone_is_its_own_and_its_repeats_differ() {
        let f = midi_hz(56.0);
        let today = tenor_tone(f, 0.5, 0.8, VOICE_HONK, 0.0);
        let real0 = tenor_tone_real(f, 0.5, 0.8, VOICE_HONK, 0.0, 0);
        assert_eq!(real0.len(), today.len());
        assert_ne!(real0, today);
        assert!(real0.iter().all(|v| v.is_finite()));
        assert_eq!(real0, tenor_tone_real(f, 0.5, 0.8, VOICE_HONK, 0.0, 0));
        let real1 = tenor_tone_real(f, 0.5, 0.8, VOICE_HONK, 0.0, 1);
        assert_ne!(real0, real1);
        assert_ne!(real1, tenor_tone_real(f, 0.5, 0.8, VOICE_HONK, 0.0, 2));
        // Classic is the kit's tone, untouched
        assert_eq!(today, tenor_tone(f, 0.5, 0.8, VOICE_HONK, 0.0));
        let notes: Vec<i32> = PROFILE.iter().map(|(m, _)| *m).collect();
        assert_eq!(notes, (REGISTER.0..=REGISTER.1).collect::<Vec<_>>());
        let mut noise = PpNoise::start();
        assert!(TenorSaxVoice.reworked());
        assert_eq!(
            TenorSaxVoice.note_real(&mut noise, 56.0, 0.8, 0.5, 1),
            pp::to_48k(&tenor_tone_real(f, 0.5, 0.8, VOICE_HONK, 0.0, 1))
        );
    }

    fn peak(x: &[f64]) -> f64 {
        x.iter().fold(0.0f64, |p, v| p.max(v.abs()))
    }

    #[test]
    fn the_note_has_its_length_and_dies_away() {
        // int((dur + .18) * 44100) samples
        assert_eq!(synth(46.0, 0.8, 0.12).len(), 13230);
        assert_eq!(synth(46.0, 0.8, 1.0).len(), 52038);
        let x = tenor_tone(116.54, 0.5, 0.9, 0.0, 0.0);
        // .5 + .18 is just under .68 in float64: int(29987.99...) = 29,987, one short of int(.68 * 44100)
        assert_eq!(x.len(), pp::len(0.5 + 0.18));
        assert_eq!(x.len(), 29_987);
        // it starts from nothing (the attack is a power of t) and has died away by its end
        assert_eq!(x[0], 0.0);
        assert!(peak(&x[x.len() - 441..]) < 0.05, "{}", peak(&x[x.len() - 441..]));
        let level = peak(&x[4410..17640]);
        assert!((0.2..1.6).contains(&level), "{level}");
        assert!(x.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn a_honk_slaps_and_a_subtone_is_slower() {
        // the same pitch and length draw the same breath, so the difference is the honk or the subtone alone
        let plain = tenor_tone(116.54, 0.5, 0.9, 0.0, 0.0);
        let honk = tenor_tone(116.54, 0.5, 0.9, 1.0, 0.0);
        let sub = tenor_tone(116.54, 0.5, 0.9, 0.0, 1.0);
        assert_eq!((plain.len(), plain.len()), (honk.len(), sub.len()));
        // the reed's slap and the bigger bump: the first 28 ms are louder on a honk
        assert!(peak(&honk[..1234]) > peak(&plain[..1234]));
        // a subtone's attack is slower: the first 10 ms are quieter
        assert!(peak(&sub[..441]) < peak(&plain[..441]));
    }

    #[test]
    fn the_breath_is_seeded_by_pitch_and_length_and_the_shared_noise_stays() {
        let mut noise = PpNoise::start();
        let note = TenorSaxVoice.note(&mut noise, 50.0, 0.9, 0.25);
        let raw = synth(50.0, 0.9, 0.25);
        assert_eq!(note, pp::to_48k(&raw));
        assert_eq!(raw.len(), 18963);
        assert_eq!(noise.nz(4), PpNoise::start().nz(4));
        // the same note again is the same samples
        assert_eq!(raw, synth(50.0, 0.9, 0.25));
        assert_eq!(
            (TenorSaxVoice.register(), TenorSaxVoice.name()),
            (REGISTER, "TENOR SAX")
        );
        // what it can hold is what Python does not raise for
        assert!(TenorSaxVoice.can_hold(0.0) && TenorSaxVoice.can_hold(-0.18));
        assert!(!TenorSaxVoice.can_hold(-0.25) && !TenorSaxVoice.can_hold(f64::INFINITY));
    }

    #[test]
    fn the_voice_is_the_tone_with_its_honk() {
        assert_eq!(synth(46.0, 0.6, 0.12), tenor_tone(midi_hz(46.0), 0.12, 0.6, 0.35, 0.0));
    }

    // ---- the goose

    /// How loud `x` is at `f` Hz over `secs` from `t` on (Hann window).
    fn at_hz(x: &[f64], f: f64, t: f64, secs: f64) -> f64 {
        let (i, n) = ((t * bf_sound::SRF) as usize, (secs * bf_sound::SRF) as usize);
        let (mut c, mut s) = (0.0, 0.0);
        for (j, v) in x[i..i + n].iter().enumerate() {
            let w = 0.5 - 0.5 * dmath::cos(2.0 * PI * j as f64 / n as f64);
            let ph = 2.0 * PI * f * j as f64 / bf_sound::SRF;
            c += v * w * dmath::cos(ph);
            s += v * w * dmath::sin(ph);
        }
        (c * c + s * s).sqrt() / n as f64
    }

    fn a_honk(midi: f64, vowel: usize) -> Honk {
        Honk {
            midi,
            secs: 0.26,
            vowel,
            cents: 0.0,
            force: 1.0,
            split: false,
            fall: 0.0,
        }
    }

    /// Before the blow every overtone of the low note sounds; from the blow on those of its octave (the even ones) do.
    #[test]
    fn a_honk_breaks_to_its_octave_on_the_blow() {
        for (j, midi) in [44.0, 47.0, 48.0, 51.0, 52.0, 55.0].into_iter().enumerate() {
            let x = honk(&a_honk(midi, j), 3 + j as u64);
            let f = midi_hz(midi);
            // the odd ones against the even ones, over three swings of the low note (the lowest is the rumble's)
            let odd = |t: f64| {
                let power = |h: &f64| {
                    let a = at_hz(&x, h * f, t, 3.0 / f);
                    a * a
                };
                let sum = |hs: [f64; 4]| hs.iter().map(power).sum::<f64>();
                sum([3.0, 5.0, 7.0, 9.0]) / sum([2.0, 4.0, 6.0, 8.0])
            };
            let (before, after) = (odd(GRUNT - 3.0 / f - 0.004), odd(GRUNT + 0.012));
            assert!(
                before > 0.25 && after < 0.12 && before > 8.0 * after,
                "{midi}: {before:.2} {after:.3}"
            );
        }
    }

    /// The honk proper is 1 loud and never a spike, the grunt well under it; it honks through the nose near 1 kHz, rolls 30
    /// times a second, and is cut dead.
    #[test]
    fn a_honk_is_rough_and_nasal_and_cut_dead() {
        for vowel in 0..VOWELS.len() {
            for split in [false, true] {
                let h = Honk {
                    split,
                    ..a_honk(47.0, vowel)
                };
                let x = honk(&h, 9);
                assert_eq!(x, honk(&h, 9));
                assert!((loud(&x, GRUNT, GRUNT + 0.26) - 1.0).abs() < 1e-3);
                assert!(
                    (0.15..0.6).contains(&loud(&x, 0.01, GRUNT - 0.005)),
                    "{}",
                    loud(&x, 0.01, GRUNT)
                );
                assert!(peak(&x) < 2.2, "{}", peak(&x));
                assert!(loud(&x, GRUNT + 0.26 + CUT, 1.0) < 1e-6);
                let stereo: Vec<[f64; 2]> = x.iter().map(|v| [*v; 2]).collect();
                let nose = bf_sound::heard::share(&stereo, (700.0, 1500.0));
                assert!(nose > 0.35, "vowel {vowel}: {nose}");
                // its loudness from the top of a roll to the bottom
                let ms5 = |t: f64| loud(&x, GRUNT + t - 0.006, GRUNT + t + 0.006);
                let (top, bottom) = (
                    (ms5(2.0 / ROLL) + ms5(4.0 / ROLL)) / 2.0,
                    (ms5(1.5 / ROLL) + ms5(3.5 / ROLL)) / 2.0,
                );
                assert!(bottom < 0.75 * top, "vowel {vowel}: {top} {bottom}");
            }
        }
    }

    #[test]
    fn a_split_honk_has_a_twelfth_in_it() {
        let f = midi_hz(44.0 + 18.55);
        let of = |split| {
            at_hz(
                &honk(
                    &Honk {
                        split,
                        ..a_honk(44.0, 0)
                    },
                    5,
                ),
                f,
                GRUNT + 0.05,
                0.2,
            )
        };
        assert!(of(true) > 3.0 * of(false), "{} {}", of(true), of(false));
    }

    #[test]
    fn a_gosling_peeps_high_and_briefly() {
        let x = peep(88.0, 1.0, 4);
        assert!((peak(&x) - 1.0).abs() < 1e-9 && x.iter().all(|v| v.is_finite()));
        let near = |f: f64| at_hz(&x, f, 0.03, 0.05);
        assert!(near(midi_hz(87.7)) > 4.0 * near(midi_hz(76.0)));
        assert!(loud(&x, 0.12, 0.15) < 0.05 * loud(&x, 0.02, 0.09));
    }
}

//! Today's drums with every technique (stage 6d): the SNARE DRUM, the BASS DRUM, the DRUMS kit and the TIMPANI as the
//! app has played them since before Voice Engine 2 (their voices in `bf-content`, which stay as they are), written
//! here at any sample rate, and every technique on their sheets built from those same parts: a stroke's own head tones,
//! noises and envelopes changed the way a player changes them (a rimshot's crack on the hoop, a felt mallet's soft
//! touch, a hand on the head, the snares thrown off), and today's strokes put together (a flam's grace stroke, a drag's
//! two, a roll's strokes). The kit's hi-hat and ride, which today's kit lacks, are made in its own style: noise
//! filtered high and a few partials far apart from each other, set under its drums.
//!
//! A plain note here ([`Play::plain`]) is today's voice exactly: the same synthesis, the same noise, the same length
//! (the bass drum made at its own 44,100 Hz and resampled, as its voice is; the kit's noise from the start of the
//! series' stream, `PpNoise::start`). A note asked any other way takes its technique.
//!
//! How a note reaches this engine (stage 6d's route): each of the four fighters' voices names its instrument here
//! through `Voice::techniques`, never `Voice::engine2`, so its fights, its polish and every plain note keep today's
//! path (`MusicCtx::note`, the voice's own note and its repeats' wobble). `MusicCtx::note_played` sends a note that is
//! not plain here, under the Composed arrangement only, at the voice's own gain; its repeats take turns among the same
//! three takes today's notes do (a few cents and a little level, [`real::rework`]). The Classic arrangement never
//! reaches it. `docs/studio/voice-engine-2-playing.md` ("The strikers' ways") lists what each fighter takes.

use bf_core::dmath::{self, PI};
use bf_core::py;
use bf_core::rng::Generator;

use super::play::{Bend, Mallet, Mute, Play, Swell, Technique};
use crate::dsp::{self, FilterKind};
use crate::synth;
use crate::voice::PpNoise;
use crate::voice::pp;
use crate::voice::real::{self, Rework};

/// Which of today's drums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SynthDrum {
    /// SNARE DRUM: a stick on a tensioned snare (its voice's `hit` and `roll`).
    Snare,
    /// BASS DRUM: a concert bass drum and its felt mallet, made at 44,100 Hz (its voice's `bd_hit` and `bd_roll`).
    BassDrum,
    /// DRUMS: the modern kit (kick, snare, three toms, a crash), with a hi-hat and a ride in its style.
    Kit,
    /// TIMPANI: a kettle drum and its felt mallet (its voice's `stroke`).
    Timpani,
}

/// A flam's main stroke comes this long after the note's start, its grace stroke on the start: the composition system
/// starts a flam's note this much early, so the main stroke lands on the beat.
pub const FLAM_LEAD: f64 = 0.028;

/// A drag's main stroke comes this long after the note's start, its two grace strokes before it.
pub const DRAG_LEAD: f64 = 0.062;

/// The kit's drums as its voice has them: a plain note snaps to the nearest.
pub const DRUM_KEYS: [i32; 6] = [36, 38, 41, 45, 48, 49];

/// Today's repeats: the four voices' rework has nothing to rework, only the turns' wobble.
const TURNS: Rework = Rework {
    fill: &[],
    correction: &[],
    speak: 0.0,
    stop: 0.0,
    keep_shape: false,
    tail: &[],
};

/// The bass drum's own rate (`pp_framework.SR`).
const BD_SR: f64 = pp::SRF;

/// The note `play` on drum `p`: `len` samples at `fs` (cut with a 10 ms fade where it rings longer, else padded),
/// repeat `variant` (0 to 2: a few cents and a little level apart, as today's repeats are).
pub fn note(p: &SynthDrum, play: &Play, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    let mut x = render(*p, play, variant, fs);
    if variant > 0 && !x.is_empty() {
        let a = Ask::of(play);
        x = real::rework(&x, a.midi, a.dur, fs, &TURNS, variant);
    }
    fit(x, len, fs)
}

/// How long the note `play` on `p` rings with no length asked: its whole sound (today's own length for a plain
/// note), at most `longest` seconds.
pub fn rings_for(p: &SynthDrum, play: &Play, longest: f64) -> f64 {
    let n = render(*p, play, 0, crate::SRF).len();
    ((n as f64 + 0.5) / crate::SRF).min(longest)
}

/// `x` cut or padded to `len` samples, a cut faded over its last 10 ms.
fn fit(mut x: Vec<f64>, len: usize, fs: f64) -> Vec<f64> {
    if x.len() > len {
        x.truncate(len);
        let nf = ((0.01 * fs) as usize).clamp(1, len.max(1));
        for j in 0..nf.min(len) {
            x[len - 1 - j] *= (j as f64 + 0.5) / nf as f64;
        }
    } else {
        x.resize(len, 0.0);
    }
    x
}

/// A note's asks, each a number (a field that is not one is taken as unasked) and within its range.
#[derive(Clone, Copy, Debug)]
struct Ask {
    midi: f64,
    dur: f64,
    vel: f64,
    accent: f64,
    tech: Technique,
    mute: Mute,
    mallet: Option<Mallet>,
    position: Option<f64>,
    swell: Option<Swell>,
    bend: Option<Bend>,
    together: u8,
}

impl Ask {
    fn of(p: &Play) -> Ask {
        let num = |x: f64, d: f64| if x.is_finite() { x } else { d };
        Ask {
            midi: num(p.midi, 60.0).clamp(0.0, 127.0),
            dur: num(p.dur, 0.0).clamp(-1.3, 30.0),
            vel: num(p.vel, 0.0).clamp(0.0, 1.0),
            accent: num(p.accent, 0.0).clamp(0.0, 1.0),
            tech: p.technique,
            mute: p.mute,
            mallet: p.mallet,
            position: p.position.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0)),
            swell: p
                .swell
                .filter(|s| s.from.is_finite() && s.to.is_finite() && s.over.is_finite()),
            bend: p
                .bend
                .filter(|b| b.cents.is_finite() && b.at.is_finite() && b.over.is_finite()),
            together: p.together,
        }
    }

    /// A roll's or a sweep's held length, s.
    fn held(&self) -> f64 {
        self.dur.clamp(0.05, 12.0)
    }
}

/// The note `play` on `p` at `fs`, as long as it rings.
fn render(p: SynthDrum, play: &Play, variant: u64, fs: f64) -> Vec<f64> {
    if !(fs.is_finite() && fs >= 8000.0) {
        return Vec::new();
    }
    let a = Ask::of(play);
    let plain = *play == Play::plain(play.midi, play.dur, play.vel);
    match p {
        SynthDrum::Snare => snare_note(&a, fs),
        SynthDrum::BassDrum => to_rate(&bass_note(&a), fs),
        SynthDrum::Kit => kit_note(&a, plain, variant, fs),
        SynthDrum::Timpani => timpani_note(&a, fs),
    }
}

// ---------------------------------------------------------------- shared parts

/// `n` normals of a generator seeded `seed` (`synth::noise`), scaled so the noise is as loud in each band at `fs` as
/// at 48 kHz (white noise spreads the same power over a wider band at a higher rate).
fn noise(seed: u64, n: usize, fs: f64) -> Vec<f64> {
    scaled(synth::noise(seed, n), fs)
}

/// The next `n` normals of `rng` (`drums60_lowpoly.nz`), scaled as [`noise`].
fn draw(rng: &mut Generator, n: usize, fs: f64) -> Vec<f64> {
    let mut x = vec![0.0; n];
    rng.fill_normal(0.0, 1.0, &mut x);
    scaled(x, fs)
}

fn scaled(mut x: Vec<f64>, fs: f64) -> Vec<f64> {
    let g = (fs / 48_000.0).sqrt();
    if g != 1.0 {
        x.iter_mut().for_each(|v| *v *= g);
    }
    x
}

/// `x` through today's Butterworth band-pass (order 2) from `lo` to `hi` Hz, the top kept under the Nyquist
/// frequency at a low rate.
fn band(x: &[f64], lo: f64, hi: f64, fs: f64) -> Vec<f64> {
    if x.is_empty() {
        return Vec::new();
    }
    let hi = hi.min(0.45 * fs);
    let lo = lo.min(0.8 * hi);
    dsp::sosfilt(&dsp::butter_sos(FilterKind::Bp, &[lo, hi], 2, fs), x)
}

/// `x` through today's Butterworth high-pass (order 2) at `f` Hz.
fn high(x: &[f64], f: f64, fs: f64) -> Vec<f64> {
    if x.is_empty() {
        return Vec::new();
    }
    dsp::sosfilt(&dsp::butter_sos(FilterKind::Hp, &[f.min(0.4 * fs)], 2, fs), x)
}

/// `x` through a Butterworth low-pass (order 2) at `f` Hz.
fn low(x: &[f64], f: f64, fs: f64) -> Vec<f64> {
    if x.is_empty() {
        return Vec::new();
    }
    dsp::sosfilt(&dsp::butter_sos(FilterKind::Lp, &[f.min(0.45 * fs)], 2, fs), x)
}

/// A sine whose frequency follows `f` (`sin(2 pi cumsum(f) / SR)`), `n` samples at `fs`.
fn swept(f: impl Fn(f64) -> f64, n: usize, fs: f64) -> Vec<f64> {
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            ph += f(i as f64 / fs);
            dmath::sin(2.0 * PI * ph / fs)
        })
        .collect()
}

/// The strength a `swell` asks `t` s into a roll (none: 1).
fn swell_at(sw: Option<Swell>, t: f64) -> f64 {
    match sw {
        None => 1.0,
        Some(s) => {
            let u = if s.over > 0.0 {
                (t / s.over).clamp(0.0, 1.0)
            } else {
                1.0
            };
            (s.from + (s.to - s.from) * u).clamp(0.0, 1.0)
        }
    }
}

/// `x` stopped `at` s in, over `fade` s (a raised cosine), and cut there.
fn stop(mut x: Vec<f64>, at: f64, fade: f64, fs: f64) -> Vec<f64> {
    let a = (at.max(0.0) * fs) as usize;
    let nf = ((fade * fs) as usize).max(1);
    if a >= x.len() {
        return x;
    }
    let end = (a + nf).min(x.len());
    for (j, v) in x[a..end].iter_mut().enumerate() {
        *v *= 0.5 + 0.5 * dmath::cos(PI * j as f64 / nf as f64);
    }
    x.truncate(end);
    x
}

/// A choked note stopped at the end of its `dur` (at least `least` s in), a clipped one at `clip` s.
fn stopped(x: Vec<f64>, a: &Ask, least: f64, clip: f64, fade: f64, fs: f64) -> Vec<f64> {
    match a.mute {
        Mute::Choked => stop(x, a.dur.max(least), fade, fs),
        Mute::Clipped => stop(x, clip, fade, fs),
        _ => x,
    }
}

/// Strokes laid at their times (s) and added: `one(i, k)` is stroke `i` at `k` of the note's strength.
fn mix(strokes: &[(f64, f64)], fs: f64, mut one: impl FnMut(usize, f64) -> Vec<f64>) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for (i, &(t, k)) in strokes.iter().enumerate() {
        let x = one(i, k);
        let a = (t.max(0.0) * fs).round() as usize;
        if out.len() < a + x.len() {
            out.resize(a + x.len(), 0.0);
        }
        for (o, v) in out[a..].iter_mut().zip(&x) {
            *o += v;
        }
    }
    out
}

/// A technique's strokes, s from the note's start, each at a share of the note's strength: a flam's grace stroke and
/// its main stroke, a drag's two grace strokes (the second a bounce) and its main stroke, a single-stroke roll at
/// `rate` strokes a second (the hands a little uneven), an open roll's double strokes (each hand's second a bounce), or
/// one stroke. A roll's strokes follow its `swell`.
fn pattern(a: &Ask, rate: f64, rng: &mut Generator) -> Vec<(f64, f64)> {
    match a.tech {
        Technique::Flam => vec![(0.0, 0.4), (FLAM_LEAD, 1.0)],
        Technique::Drag => vec![(0.0, 0.42), (0.031, 0.34), (DRAG_LEAD, 1.0)],
        Technique::Roll => {
            let d = a.held();
            let k = ((d * rate).round() as usize).max(2);
            (0..k)
                .map(|i| {
                    let odd = i % 2 == 1;
                    let lag = if odd { 0.003 } else { 0.0 };
                    let t = (i as f64 / rate + lag + rng.uniform(-0.002, 0.002)).max(0.0);
                    (t, swell_at(a.swell, t) * if odd { 0.92 } else { 1.0 })
                })
                .collect()
        }
        Technique::OpenRoll => {
            let rate = rate * 1.2;
            let d = a.held();
            let k = (((d * rate).round() as usize) / 2 * 2).max(4);
            (0..k)
                .map(|i| {
                    let bounce = i % 2 == 1;
                    let other = (i / 2) % 2 == 1;
                    let t = (i as f64 / rate + rng.uniform(-0.0015, 0.0015)).max(0.0);
                    let k = (if bounce { 0.8 } else { 1.0 }) * (if other { 0.94 } else { 1.0 });
                    (t, swell_at(a.swell, t) * k)
                })
                .collect()
        }
        _ => vec![(0.0, 1.0)],
    }
}

/// Which of a pattern's strokes is the main one (it takes the accent).
fn main_stroke(a: &Ask) -> usize {
    match a.tech {
        Technique::Flam => 1,
        Technique::Drag => 2,
        _ => 0,
    }
}

/// The generator for a technique's timing, from the note.
fn timing(a: &Ask, variant: u64) -> Generator {
    Generator::new(1 + (a.midi.round() as u64) * 131 + ((a.dur * 1000.0).round().abs() as u64) * 7 + variant * 9973)
}

/// Where a stroke lands, as shares of the way from the instrument's usual spot `usual` to the centre and to the edge.
fn spot(p: f64, usual: f64) -> (f64, f64) {
    if p < usual {
        ((usual - p) / usual, 0.0)
    } else {
        (0.0, (p - usual) / (1.0 - usual))
    }
}

/// A factor `centre` at the centre, `edge` at the edge and 1 at the usual spot, between them as `s` (from [`spot`]).
fn at_spot(s: (f64, f64), centre: f64, edge: f64) -> f64 {
    1.0 + s.0 * (centre - 1.0) + s.1 * (edge - 1.0)
}

/// What a mallet is like to a drum: the player's stick, a hard mallet or beater, a soft one (yarn, felt, lambswool),
/// the hand, a brush.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Feel {
    Stick,
    Hard,
    Soft,
    Hand,
    Brush,
}

fn feel(m: Mallet) -> Feel {
    match m {
        Mallet::Stick | Mallet::KickWood | Mallet::TimpaniWood | Mallet::Plastic | Mallet::Brass => Feel::Stick,
        Mallet::Rubber | Mallet::HardYarn | Mallet::KickPlastic | Mallet::TimpaniHard | Mallet::MarchingBass => {
            Feel::Hard
        }
        Mallet::Hand => Feel::Hand,
        Mallet::Brush => Feel::Brush,
        Mallet::SoftYarn
        | Mallet::MediumYarn
        | Mallet::TimpaniSoft
        | Mallet::TimpaniGeneral
        | Mallet::KickFelt
        | Mallet::ConcertBass => Feel::Soft,
    }
}

// ---------------------------------------------------------------- SNARE DRUM

/// How one snare stroke is struck, as shares of today's tap ([`SnareTouch::TAP`]) or rim shot ([`SnareTouch::RIM`]).
#[derive(Clone, Copy, Debug)]
struct SnareTouch {
    /// Today's rim shot: the crack, the longer stroke and wires.
    rim: bool,
    /// The head's tone and its overtone (x 1.6).
    head: f64,
    over: f64,
    /// The head's decays, x today's.
    head_dec: f64,
    /// An edge's thin ring (a partial at x 2.3).
    ring: f64,
    /// The snares (0: thrown off), their decay x today's, their band (Hz).
    wires: f64,
    wire_dec: f64,
    band: (f64, f64),
    /// The stick's click and its decay (s).
    click: f64,
    click_dec: f64,
    /// The attack (s).
    att: f64,
    /// The rim's crack, its pitch (Hz) and decay (s).
    crack: f64,
    crack_f: f64,
    crack_dec: f64,
    /// A brush's wires.
    brush: f64,
    /// The stroke's length x today's.
    len: f64,
    /// Added to today's noise seed (another stroke's noise).
    seed: u64,
    level: f64,
}

impl SnareTouch {
    const TAP: SnareTouch = SnareTouch {
        rim: false,
        head: 1.0,
        over: 1.0,
        head_dec: 1.0,
        ring: 0.0,
        wires: 1.0,
        wire_dec: 1.0,
        band: (1800.0, 9000.0),
        click: 1.0,
        click_dec: 0.002,
        att: 0.0008,
        crack: 1.0,
        crack_f: 920.0,
        crack_dec: 0.05,
        brush: 0.0,
        len: 1.0,
        seed: 0,
        level: 1.0,
    };
    const RIM: SnareTouch = SnareTouch {
        rim: true,
        ..SnareTouch::TAP
    };

    /// A brush's tap: its wires splash over the snares, no stick's click.
    fn brushed(mut self) -> SnareTouch {
        self.click = 0.0;
        self.att = 0.003;
        self.head *= 0.35;
        self.over *= 0.3;
        self.wires *= 0.9;
        self.wire_dec *= 1.6;
        self.band = (2500.0, 12_000.0);
        self.brush = 0.5;
        self.level *= 0.5;
        self
    }
}

/// The snare's samples a fade at a stroke's end takes (today's 240 at 48 kHz).
fn fade_len(fs: f64) -> usize {
    ((240.0 * fs / 48_000.0).round() as usize).max(1)
}

/// One stroke on the head tuned near MIDI note `m` at velocity `vel`, struck as `k` says (today's `hit`).
fn snare_hit(m: f64, vel: f64, k: &SnareTouch, fs: f64) -> Vec<f64> {
    let v = vel.clamp(0.0, 1.0);
    let f0 = 190.0 * synth::mtof(m) / synth::mtof(72.0).max(1.0);
    let f0 = f0.clamp(140.0, 280.0);
    let len = (if k.rim { 0.32 } else { 0.16 + 0.08 * v }) * k.len;
    let n = (len * fs) as usize;
    let seed = (m.round() as i64).rem_euclid(128) as u64 * 17 + (if k.rim { 5 } else { 3 }) + k.seed;
    let wires = band(&noise(seed, n, fs), k.band.0, k.band.1, fs);
    let click = high(&noise(seed + 101, n, fs), 4000.0, fs);
    let brush = if k.brush > 0.0 {
        high(&noise(seed + 202, n, fs), 5000.0, fs)
    } else {
        Vec::new()
    };
    let w_dec = (0.035 + 0.04 * v + if k.rim { 0.03 } else { 0.0 }) * k.wire_dec;
    let nf = fade_len(fs);
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let mut head = k.head * dmath::sin(2.0 * PI * f0 * t) * dmath::exp(-t / (0.03 * k.head_dec))
                + 0.4 * k.over * dmath::sin(2.0 * PI * f0 * 1.6 * t) * dmath::exp(-t / (0.018 * k.head_dec));
            if k.ring > 0.0 {
                head += k.ring * dmath::sin(2.0 * PI * f0 * 2.3 * t) * dmath::exp(-t / 0.06);
            }
            let w = wires[i] * dmath::exp(-t / w_dec) * (0.6 + 0.6 * v) * k.wires;
            let c = click[i] * dmath::exp(-t / k.click_dec) * (0.3 + 0.4 * v) * k.click;
            let crack = if k.rim {
                0.6 * k.crack * dmath::sin(2.0 * PI * k.crack_f * t) * dmath::exp(-t / k.crack_dec)
                    + 0.5 * k.crack * click[i] * dmath::exp(-t / 0.006)
            } else {
                0.0
            };
            let mut y = head * 0.8 + w + c + crack;
            if k.brush > 0.0 {
                y += k.brush * brush[i] * dmath::exp(-t / 0.03) * (t / 0.004).min(1.0);
            }
            let att = (t / k.att).min(1.0);
            let fade = if i + nf >= n { (n - i) as f64 / nf as f64 } else { 1.0 };
            y * att * fade * v * (if k.rim { 0.6 } else { 0.55 }) * k.level
        })
        .collect()
}

/// A press roll near MIDI note `m` at velocity `vel` for `dur` s, `rate` bounces a second, its strength following
/// `sw` (today's `roll` at 28 bounces a second and no swell); `dark` takes the wires' band down (a muffled head).
fn snare_roll(m: f64, vel: f64, dur: f64, rate: f64, sw: Option<Swell>, dark: bool, fs: f64) -> Vec<f64> {
    let v = vel.clamp(0.0, 1.0);
    let len = dur.clamp(0.05, 8.0) + 0.08;
    let n = (len * fs) as usize;
    let seed = (m.round() as i64).rem_euclid(128) as u64 * 13 + 29;
    let (lo, hi) = if dark { (1200.0, 5000.0) } else { (1500.0, 8000.0) };
    let wires = band(&noise(seed, n, fs), lo, hi, fs);
    let f0 = 190.0;
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            // about 28 bounces a second, each a small burst
            let ph = (t * rate).fract();
            let env = dmath::exp(-ph / 0.25);
            let body = 0.3 * dmath::sin(2.0 * PI * f0 * t) * env;
            let att = (t / 0.01).min(1.0);
            let tail = if t > dur { dmath::exp(-(t - dur) / 0.03) } else { 1.0 };
            (wires[i] * (0.4 + 0.6 * env) + body) * att * tail * v * 0.7 * swell_at(sw, t)
        })
        .collect()
}

/// A brush drawn round the head for `dur` s: the wires' swish, brighter and darker as the brush circles, over the
/// snares (today's wire band).
fn brush_sweep(seed: u64, v: f64, dur: f64, sw: Option<Swell>, bands: [(f64, f64); 2], fs: f64) -> Vec<f64> {
    let d = dur.clamp(0.1, 12.0);
    let n = ((d + 0.12) * fs) as usize;
    let a = band(&noise(seed, n, fs), bands[0].0, bands[0].1, fs);
    let b = band(&noise(seed + 1, n, fs), bands[1].0, bands[1].1, fs);
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let turn = 0.5 + 0.5 * dmath::sin(2.0 * PI * 1.7 * t);
            let press = 0.8 + 0.2 * dmath::sin(2.0 * PI * 3.4 * t + 1.0);
            let rise = (t / 0.08).min(1.0);
            let tail = if t > d { dmath::exp(-(t - d) / 0.04) } else { 1.0 };
            let s = if sw.is_some() { swell_at(sw, t) } else { 1.0 };
            (a[i] * (1.0 - 0.5 * turn) + b[i] * 0.6 * turn) * press * rise * tail * s * v * 0.18
        })
        .collect()
}

/// The snare's touch for the note's mallet, spot, mute and accent (each left as today's when not asked).
fn snare_touch(mut k: SnareTouch, a: &Ask, accent: bool) -> SnareTouch {
    match a.mallet.map(feel) {
        None | Some(Feel::Stick) => {}
        Some(Feel::Brush) => k = k.brushed(),
        Some(Feel::Hand) => {
            k.click = 0.0;
            k.att = 0.004;
            k.head *= 1.1;
            k.over *= 0.5;
            k.head_dec *= 0.8;
            k.wires *= 0.45;
            k.band = (1000.0, 5000.0);
            k.level *= 1.2;
        }
        Some(Feel::Hard) => {
            k.click *= 0.4;
            k.att = 0.0015;
            k.head *= 1.2;
            k.over *= 0.8;
            k.wires *= 0.8;
            k.band = (1500.0, 7000.0);
        }
        Some(Feel::Soft) => {
            k.click = 0.0;
            k.att = 0.003;
            k.head *= 1.35;
            k.over *= 0.7;
            k.head_dec *= 1.2;
            k.wires *= 0.7;
            k.band = (1200.0, 6000.0);
        }
    }
    if let Some(p) = a.position {
        let s = spot(p, 0.35);
        k.head *= at_spot(s, 1.15, 0.55);
        k.over *= at_spot(s, 0.5, 1.6);
        k.head_dec *= at_spot(s, 0.85, 1.3);
        k.wires *= at_spot(s, 1.1, 0.75);
        k.click *= at_spot(s, 1.0, 1.2);
        k.ring += 0.45 * s.1;
    }
    if a.mute == Mute::Muted {
        k.head_dec *= 0.5;
        k.over *= 0.4;
        k.wires *= 0.6;
        k.wire_dec *= 0.55;
        k.band.1 = k.band.1.min(5500.0);
        k.level *= 1.1;
    }
    if accent && a.accent > 0.0 {
        k.click *= 1.0 + 1.5 * a.accent;
        k.head *= 1.0 + 0.2 * a.accent;
        k.wire_dec *= 1.0 + 0.3 * a.accent;
        k.level *= 1.0 + 0.35 * a.accent;
    }
    k
}

/// The SNARE DRUM's note: today's tap, or its press roll for a note held over 0.3 s, else the technique.
fn snare_note(a: &Ask, fs: f64) -> Vec<f64> {
    let (m, v, d) = (a.midi, a.vel, a.dur);
    let x = match a.tech {
        Technique::PressRoll => snare_roll(m, v, d.max(0.1), 28.0, a.swell, a.mute == Mute::Muted, fs),
        Technique::BrushSweep => {
            let seed = (m.round() as i64).rem_euclid(128) as u64 * 19 + 41;
            brush_sweep(seed, v, d, a.swell, [(1800.0, 9000.0), (3500.0, 12_000.0)], fs)
        }
        Technique::Normal if d > 0.3 => snare_roll(m, v, d, 28.0, a.swell, a.mute == Mute::Muted, fs),
        _ => {
            let base = match a.tech {
                Technique::Rimshot if a.position.is_some_and(|p| p >= 0.99) => SnareTouch {
                    head: 0.0,
                    over: 0.0,
                    wires: 0.12,
                    ..SnareTouch::RIM
                },
                Technique::Rimshot => SnareTouch::RIM,
                Technique::CrossStick => SnareTouch {
                    head: 0.35,
                    over: 0.2,
                    wires: 0.25,
                    click: 0.6,
                    click_dec: 0.003,
                    crack_f: 640.0,
                    crack_dec: 0.03,
                    len: 0.6,
                    level: 0.9,
                    ..SnareTouch::RIM
                },
                Technique::DeadStroke => SnareTouch {
                    head_dec: 0.35,
                    over: 0.5,
                    wires: 0.5,
                    wire_dec: 0.4,
                    len: 0.7,
                    level: 1.2,
                    ..SnareTouch::TAP
                },
                Technique::SnaresOff => SnareTouch {
                    wires: 0.0,
                    head: 1.25,
                    over: 1.1,
                    head_dec: 3.0,
                    len: 2.0,
                    ..SnareTouch::TAP
                },
                Technique::BrushTap => SnareTouch::TAP.brushed(),
                _ => SnareTouch::TAP,
            };
            let mut rng = timing(a, 0);
            let strokes = pattern(a, 15.0, &mut rng);
            let main = main_stroke(a);
            if strokes.len() == 1 {
                snare_hit(m, v, &snare_touch(base, a, true), fs)
            } else {
                mix(&strokes, fs, |i, k| {
                    let mut t = snare_touch(base, a, i == main);
                    t.seed = i as u64 * 7 + u64::from(i != main);
                    snare_hit(m, v * k, &t, fs)
                })
            }
        }
    };
    stopped(x, a, 0.02, 0.05, 0.012, fs)
}

// ---------------------------------------------------------------- BASS DRUM

/// `MODES`: the membrane's partials as `(ratio, amplitude, decay share)`.
const MODES: [(f64, f64, f64); 6] = [
    (1.0, 1.0, 1.0),
    (1.59, 0.55, 0.45),
    (2.14, 0.38, 0.3),
    (2.30, 0.30, 0.26),
    (2.65, 0.2, 0.2),
    (2.92, 0.14, 0.16),
];

/// The tempo of the bass drum's roll (`bassdrum_lowpoly.BPM`).
const BD_BPM: f64 = 126.0;

/// How one bass drum stroke is struck, as shares of today's felt mallet ([`BdTouch::FELT`]).
#[derive(Clone, Copy, Debug)]
struct BdTouch {
    /// The ring, x today's.
    ring: f64,
    /// The mallet's thump, x today's, and how many samples its felt smooths over (today's 48).
    felt: f64,
    taps: usize,
    /// The air, the shell's ring, the pitch drop, x today's.
    air: f64,
    shell: f64,
    drop: f64,
    /// Each partial, x today's.
    modes: [f64; 6],
    /// A stop: from `at` s, dying by `tau` s.
    damp: Option<(f64, f64)>,
    /// A hard beater's or a stick's click.
    click: f64,
    /// The hoop's crack (a rimshot, a cross-stick), its pitch (Hz) and decay (s).
    hoop: f64,
    hoop_f: f64,
    hoop_dec: f64,
    /// The head struck (0: the hoop alone).
    head: bool,
    /// A brush's wires.
    brush: f64,
    level: f64,
}

impl BdTouch {
    const FELT: BdTouch = BdTouch {
        ring: 1.0,
        felt: 1.0,
        taps: 48,
        air: 1.0,
        shell: 1.0,
        drop: 1.0,
        modes: [1.0; 6],
        damp: None,
        click: 0.0,
        hoop: 0.0,
        hoop_f: 1050.0,
        hoop_dec: 0.02,
        head: true,
        brush: 0.0,
        level: 1.0,
    };
}

/// `int(seconds * SR)` at the bass drum's rate, none for a length under zero.
fn bd_len(seconds: f64) -> usize {
    (seconds * BD_SR).max(0.0) as usize
}

/// One stroke on a bass drum tuned to `f` (today's `bd_hit`, at 44,100 Hz), struck as `k` says. `boom` is the big
/// open hit; a mallet hit with a `dur` is damped after it (a short tap).
fn bd_hit(f: f64, v: f64, boom: bool, seed: i64, dur: Option<f64>, k: &BdTouch) -> Vec<f64> {
    let ring = (if boom { 1.25 } else { 0.42 }) * k.ring;
    let n = bd_len(ring * 1.6 + 0.05);
    let t: Vec<f64> = (0..n).map(|i| i as f64 / BD_SR).collect();
    let (depth, fall) = if boom { (0.42, 0.028) } else { (0.22, 0.018) };
    let depth = depth * k.drop;
    let drop: Vec<f64> = t.iter().map(|&t| depth * dmath::exp(-t / fall)).collect();
    let mut x = vec![0.0; n];
    if k.head {
        for (j, &(ratio, amp, dk)) in MODES.iter().enumerate() {
            let fr: Vec<f64> = drop.iter().map(|&d| f * ratio * (1.0 + d)).collect();
            let tau = ring * dk;
            let amp = amp * k.modes[j];
            for ((x, c), &t) in x.iter_mut().zip(dsp::cumsum(&fr)).zip(&t) {
                let ph = 2.0 * PI * c / BD_SR;
                *x += amp * dmath::sin(ph + ratio) * dmath::exp(-t / tau);
            }
        }
        if boom {
            // the sub under it, and air
            let fr: Vec<f64> = drop.iter().map(|&d| f * 0.5 * (1.0 + d * 1.3)).collect();
            let tau = ring * 0.8;
            for ((x, c), &t) in x.iter_mut().zip(dsp::cumsum(&fr)).zip(&t) {
                let ph = 2.0 * PI * c / BD_SR;
                *x += 0.65 * dmath::sin(ph) * dmath::exp(-t / tau);
            }
        }
    }
    let key = f * 13.0 + (seed * 977) as f64 + if boom { 7.0 } else { 0.0 };
    let mut rng = Generator::new(py::imod_py(key as i64, 100_003) as u64);
    let noise: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
    let taps = k.taps.max(1);
    let felt = dsp::convolve_same(&noise, &vec![1.0 / taps as f64; taps]);
    let a6 = dsp::convolve_same(&noise, &[1.0 / 6.0; 6]);
    let a60 = dsp::convolve_same(&noise, &[1.0 / 60.0; 60]);
    let (felt_k, air_tau, air_k) = if boom { (2.2, 0.09, 0.10) } else { (1.6, 0.03, 0.05) };
    let (felt_k, air_k) = (felt_k * k.felt, air_k * k.air);
    let w_shell = 2.0 * PI * f * 1.5 * 2.1;
    let drive = if boom { 1.25 } else { 1.0 };
    let top = dmath::np_tanh(drive);
    // a click, the hoop and a brush draw after today's noise, so today's stays as it was
    let extra = (k.click > 0.0 || k.hoop > 0.0 || k.brush > 0.0).then(|| {
        let z: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
        let click = high(&z, 3000.0, BD_SR);
        let wires = band(&z, 2000.0, 10_000.0, BD_SR);
        (0..n)
            .map(|i| {
                let t = t[i];
                k.click * click[i] * dmath::exp(-t / 0.003) * 0.5
                    + k.hoop
                        * (0.5 * dmath::sin(2.0 * PI * k.hoop_f * t) * dmath::exp(-t / k.hoop_dec)
                            + 0.35 * click[i] * dmath::exp(-t / 0.004))
                    + k.brush * wires[i] * dmath::exp(-t / 0.035) * (t / 0.004).min(1.0) * 0.3
            })
            .collect::<Vec<f64>>()
    });
    (0..n)
        .map(|i| {
            let t = t[i];
            let felt = felt[i] * dmath::exp(-t / 0.006) * felt_k;
            let air = (a6[i] - a60[i]) * dmath::exp(-t / air_tau) * air_k;
            let shell = 0.12 * k.shell * dmath::sin(w_shell * t) * dmath::exp(-t / 0.05);
            let mut y = x[i] + felt + air + shell;
            if let Some(e) = &extra {
                y += e[i];
            }
            let mut y = dmath::np_tanh(y * drive) / top;
            // x *= np.minimum(1.0, t / .0015)
            let rise = t / 0.0015;
            y *= if rise < 1.0 { rise } else { 1.0 };
            if let Some(dur) = dur
                && !boom
            {
                // damped (a short tap)
                y *= if t < dur + 0.06 {
                    1.0
                } else {
                    dmath::exp(-(t - dur - 0.06) / 0.05)
                };
            }
            if let Some((at, tau)) = k.damp
                && t > at
            {
                y *= dmath::exp(-(t - at) / tau);
            }
            y * v * 0.9 * k.level
        })
        .collect()
}

/// Single strokes on 32nds at 126 BPM for `dur` s on a drum tuned to `f`, the two mallets slightly uneven (today's
/// `bd_roll`): with no `sw`, swelling to an accent, the last stroke a BOOM; with one, following it (a BOOM at the end
/// if it ends at 0.9 or over).
fn bd_roll(f: f64, dur: f64, v: f64, seed: i64, sw: Option<Swell>, k: &BdTouch) -> Vec<f64> {
    let s32 = 60.0 / BD_BPM / 8.0;
    let kk = (py::round_half_even(dur / s32) as i64).max(2);
    let mut out = vec![0.0; bd_len(dur + 1.4)];
    let key = f * 31.0 + dur * 101.0 + seed as f64;
    let mut rng = Generator::new(py::imod_py(key as i64, 100_003) as u64);
    for i in 0..kk {
        let u = i as f64 / (kk - 1).max(1) as f64;
        let last = i == kk - 1;
        let odd = i % 2 == 1;
        let lag = if odd { 0.004 } else { 0.0 };
        let ts = py::py_max(0.0, i as f64 * s32 + lag + rng.uniform(-0.002, 0.002));
        let hand = if odd { 0.9 } else { 1.0 };
        let (vel, boom) = match sw {
            None => {
                let vel = if last { v * 1.05 } else { v * ((0.38 + 0.42 * u) * hand) };
                (vel, last)
            }
            Some(_) => {
                let s = swell_at(sw, ts);
                (v * s * hand, last && s >= 0.9)
            }
        };
        let x = bd_hit(f, vel, boom, i + seed, if boom { None } else { Some(s32) }, k);
        let a = (ts * BD_SR) as usize;
        if a >= out.len() {
            continue;
        }
        let m = x.len().min(out.len() - a);
        for (o, &x) in out[a..a + m].iter_mut().zip(&x[..m]) {
            *o += x;
        }
    }
    out
}

/// The bass drum's touch for the note's mallet, spot, mute and accent.
fn bd_touch(mut k: BdTouch, a: &Ask, accent: bool) -> BdTouch {
    match a.mallet {
        None | Some(Mallet::ConcertBass | Mallet::TimpaniGeneral | Mallet::MediumYarn) => {}
        Some(Mallet::MarchingBass) => {
            k.taps = 20;
            k.felt *= 1.6;
            k.ring *= 0.6;
            k.air *= 1.5;
        }
        Some(Mallet::KickFelt) => {
            k.taps = 16;
            k.felt *= 1.8;
            k.ring *= 0.55;
        }
        Some(Mallet::KickPlastic) => {
            k.taps = 8;
            k.felt *= 2.0;
            k.ring *= 0.55;
            k.click = 0.4;
        }
        Some(Mallet::KickWood) => {
            k.taps = 4;
            k.felt *= 2.2;
            k.ring *= 0.55;
            k.click = 0.8;
        }
        Some(Mallet::TimpaniSoft | Mallet::SoftYarn) => {
            k.taps = 72;
            k.felt *= 0.7;
        }
        Some(Mallet::TimpaniHard | Mallet::HardYarn | Mallet::Rubber) => {
            k.taps = 24;
            k.felt *= 1.3;
        }
        Some(Mallet::TimpaniWood) => {
            k.taps = 6;
            k.felt *= 1.5;
            k.click = 0.5;
        }
        Some(Mallet::Stick | Mallet::Plastic | Mallet::Brass) => {
            k.taps = 4;
            k.click = 0.9;
            k.ring *= 0.8;
            k.modes[0] *= 0.8;
        }
        Some(Mallet::Hand) => {
            k.taps = 96;
            k.felt *= 0.6;
            k.ring *= 0.6;
            k.air *= 0.5;
        }
        Some(Mallet::Brush) => {
            k.felt *= 0.25;
            k.taps = 24;
            k.brush = 1.0;
            k.modes = [0.35, 0.4, 0.45, 0.45, 0.5, 0.5];
            k.level *= 0.85;
        }
    }
    if let Some(p) = a.position {
        let s = spot(p, 0.3);
        k.ring *= at_spot(s, 0.8, 1.1);
        k.felt *= at_spot(s, 1.2, 0.9);
        k.modes[0] *= at_spot(s, 1.1, 0.6);
        for m in &mut k.modes[1..] {
            *m *= at_spot(s, 0.6, 1.5);
        }
    }
    if a.mute == Mute::Muted {
        k.ring *= 0.45;
        for m in &mut k.modes[2..] {
            *m *= 0.6;
        }
        k.level *= 0.9;
    }
    if accent && a.accent > 0.0 {
        k.felt *= 1.0 + 0.8 * a.accent;
        k.click += 0.3 * a.accent;
        k.level *= 1.0 + 0.25 * a.accent;
    }
    k
}

/// The BASS DRUM's note at 44,100 Hz: today's (a roll on MIDI + 24 under MIDI 24, else a hit, the BOOM from velocity
/// 0.9), else the technique.
fn bass_note(a: &Ask) -> Vec<f64> {
    let (m, v, d) = (a.midi, a.vel, a.dur);
    let low = m < 24.0;
    let f = pp::midi_hz(if low { m + 24.0 } else { m });
    let base = bd_touch(BdTouch::FELT, a, true);
    let x = match a.tech {
        Technique::Normal if low => bd_roll(f, d, v, 0, a.swell, &base),
        Technique::Roll => bd_roll(f, a.held(), v, 0, a.swell, &base),
        Technique::PressRoll => {
            // the mallets pressed into the head: a dense, soft rumble of short strokes
            let d = a.held();
            let rate = 24.0;
            let k = ((d * rate).round() as usize).max(2);
            let mut rng = timing(a, 0);
            let strokes: Vec<(f64, f64)> = (0..k)
                .map(|i| {
                    let t = (i as f64 / rate + rng.uniform(-0.004, 0.004)).max(0.0);
                    (t, swell_at(a.swell, t) * 0.5 * if i % 2 == 1 { 0.9 } else { 1.0 })
                })
                .collect();
            let t = BdTouch {
                damp: Some((0.05, 0.03)),
                ..base
            };
            mix(&strokes, BD_SR, |i, k| {
                bd_hit(f, v * k, false, i as i64 + 1, Some(0.0), &t)
            })
        }
        Technique::DeadStroke => {
            let t = BdTouch {
                ring: base.ring * 0.25,
                felt: base.felt * 1.2,
                shell: 0.5,
                damp: Some((0.02, 0.025)),
                level: base.level * 0.9,
                ..base
            };
            bd_hit(f, v, false, 0, Some(0.0), &t)
        }
        Technique::Rimshot if a.position.is_some_and(|p| p >= 0.99) => {
            let t = BdTouch {
                head: false,
                felt: 0.0,
                air: 0.3,
                shell: 0.6,
                hoop: 1.0,
                level: base.level * 1.6,
                ..base
            };
            bd_hit(f, v, false, 0, Some(d), &t)
        }
        Technique::Rimshot => {
            let t = BdTouch {
                taps: base.taps.min(12),
                click: base.click.max(0.6),
                hoop: 0.8,
                ..base
            };
            bd_hit(f, v, v >= 0.9, 0, Some(d), &t)
        }
        Technique::CrossStick => {
            let t = BdTouch {
                ring: base.ring * 0.4,
                felt: base.felt * 0.35,
                hoop: 1.0,
                hoop_f: 620.0,
                hoop_dec: 0.025,
                damp: Some((0.05, 0.04)),
                ..base
            };
            bd_hit(f, v, false, 0, Some(0.0), &t)
        }
        Technique::BrushTap => {
            let t = bd_touch(
                BdTouch::FELT,
                &Ask {
                    mallet: Some(Mallet::Brush),
                    ..*a
                },
                true,
            );
            bd_hit(f, v, false, 0, Some(d), &t)
        }
        Technique::BrushSweep => {
            let seed = (m.round() as i64).rem_euclid(128) as u64 * 23 + 7;
            let x = brush_sweep(seed, v, d, a.swell, [(300.0, 3000.0), (1500.0, 8000.0)], BD_SR);
            x.into_iter().map(|y| y * 2.3).collect()
        }
        Technique::Flam | Technique::Drag | Technique::OpenRoll => {
            let mut rng = timing(a, 0);
            let strokes = pattern(a, 14.0, &mut rng);
            let main = main_stroke(a);
            let last = strokes.len() - 1;
            mix(&strokes, BD_SR, |i, k| {
                let t = bd_touch(BdTouch::FELT, a, i == main);
                let boom = i == main && v * k >= 0.9;
                let held = if i == last { Some(d.max(0.0)) } else { Some(0.0) };
                bd_hit(f, v * k, boom, i as i64, held, &t)
            })
        }
        _ => bd_hit(f, v, v >= 0.9, 0, Some(d), &base),
    };
    stopped(x, a, 0.03, 0.06, 0.04, BD_SR)
}

/// `x` at 44,100 Hz taken to `fs`: `resample_poly` by the two rates' whole ratio (from 44,100 to 48,000 Hz today's
/// `pp_bridge._resample`, 160 / 147), or read through linearly for a rate with no small whole ratio.
fn to_rate(x: &[f64], fs: f64) -> Vec<f64> {
    let r = fs.round();
    if (fs - r).abs() < 1e-9 && (1.0..=1.0e6).contains(&r) {
        let (up, down) = (r as usize, 44_100usize);
        let g = gcd(up, down);
        let (up, down) = (up / g, down / g);
        if up <= 1000 && down <= 1000 {
            return dsp::resample_poly(x, up, down);
        }
    }
    let n = (x.len() as f64 * fs / BD_SR).ceil() as usize;
    (0..n)
        .map(|i| {
            let p = i as f64 * BD_SR / fs;
            let j = p as usize;
            let fr = p - j as f64;
            let a = x.get(j).copied().unwrap_or(0.0);
            let b = x.get(j + 1).copied().unwrap_or(0.0);
            a + fr * (b - a)
        })
        .collect()
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a.max(1) } else { gcd(b, a % b) }
}

// ---------------------------------------------------------------- TIMPANI

/// How one timpani stroke is struck, as shares of today's general felt ([`TiTouch::FELT`]).
#[derive(Clone, Copy, Debug)]
struct TiTouch {
    /// The ring, x today's.
    ring: f64,
    /// Each partial's level and decay, x today's.
    amps: [f64; 4],
    decs: [f64; 4],
    /// The felt's band (Hz), its thump x today's and its decay x today's.
    band: (f64, f64),
    thump: f64,
    thump_dec: f64,
    /// The attack (s).
    att: f64,
    /// A wooden head's click.
    click: f64,
    /// The strike's pitch drop, x today's.
    drop: f64,
    /// Stopped at this many s (a hand stop, a dead stroke), damped over today's last 30 ms.
    stop: Option<f64>,
    /// Added to today's noise seed (another stroke's noise).
    seed: u64,
    level: f64,
}

impl TiTouch {
    const FELT: TiTouch = TiTouch {
        ring: 1.0,
        amps: [1.0; 4],
        decs: [1.0; 4],
        band: (90.0, 900.0),
        thump: 1.0,
        thump_dec: 1.0,
        att: 0.004,
        click: 0.0,
        drop: 1.0,
        stop: None,
        seed: 0,
        level: 1.0,
    };
}

/// One stroke of MIDI note `m` at velocity `vel`, let ring `dur` s (at least 0.35 s, then a 30 ms damp), its pitch
/// following `bend` (a pedal glide), struck as `k` says (today's `stroke` with no glissando).
fn ti_stroke(m: f64, vel: f64, dur: f64, bend: Option<Bend>, k: &TiTouch, fs: f64) -> Vec<f64> {
    let v = vel.clamp(0.0, 1.0);
    let gliss = 0.0;
    let ring = (1.6 - (m - 40.0) * 0.04).clamp(0.6, 1.9) * (0.7 + 0.4 * v) * k.ring;
    let len = match k.stop {
        None => (dur.max(0.0) + 0.35).min(ring * 2.2 + 0.05).max(0.35),
        Some(at) => (at.max(0.0) + 0.03).min(ring * 2.2 + 0.05).max(0.04),
    };
    let n = (len * fs) as usize;
    let seed = (m.round() as i64).rem_euclid(128) as u64 * 53 + 11 + k.seed;
    let felt = band(&noise(seed, n, fs), k.band.0, k.band.1, fs);
    let click = if k.click > 0.0 {
        high(&noise(seed + 7, n, fs), 3000.0, fs)
    } else {
        Vec::new()
    };
    let f0 = synth::mtof(m);
    let fd = (0.03 * fs) as usize;
    let partials = [
        (1.0, 1.0 * k.amps[0], 1.0 * k.decs[0]),
        (1.504, (0.45 + 0.25 * v) * k.amps[1], 0.55 * k.decs[1]),
        (1.992, (0.30 * v + 0.1) * k.amps[2], 0.35 * k.decs[2]),
        (2.44, 0.18 * v * k.amps[3], 0.2 * k.decs[3]),
    ];
    let mut ph = [0.0f64; 4];
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let ti = i as f64 / fs;
        // the strike's pitch drop (a quarter tone settling in 60 ms) and the pedal's glide
        let mut semis = 0.5 * k.drop * dmath::exp(-ti / 0.06) + gliss * (ti / len).min(1.0);
        if let Some(b) = bend {
            semis += b.cents / 100.0 * ((ti - b.at) / b.over.max(0.001)).clamp(0.0, 1.0);
        }
        let f = f0 * dmath::exp(semis * std::f64::consts::LN_2 / 12.0);
        let mut x = 0.0;
        for (j, &(r, a, d)) in partials.iter().enumerate() {
            ph[j] += 2.0 * PI * f * r / fs;
            x += a * dmath::sin(ph[j]) * dmath::exp(-ti / (ring * d));
        }
        let thump = felt[i] * dmath::exp(-ti / (0.025 * k.thump_dec)) * (0.5 + 0.6 * v) * k.thump;
        let att = (ti / k.att).min(1.0);
        let damp = if i + fd >= n { (n - i) as f64 / fd as f64 } else { 1.0 };
        let mut y = 0.55 * x + thump;
        if k.click > 0.0 {
            y += k.click * click[i] * dmath::exp(-ti / 0.002) * 0.6;
        }
        out.push(y * att * damp * vel * k.level);
    }
    out
}

/// The timpani's touch for the note's mallet, spot, mute and accent.
fn ti_touch(mut k: TiTouch, a: &Ask, accent: bool) -> TiTouch {
    let soft = |k: &mut TiTouch| {
        k.band = (60.0, 600.0);
        k.thump *= 1.15;
        k.thump_dec *= 1.4;
        k.amps[1] *= 0.75;
        k.amps[2] *= 0.6;
        k.amps[3] *= 0.45;
        k.att = 0.006;
    };
    let hard = |k: &mut TiTouch| {
        k.band = (120.0, 2000.0);
        k.thump *= 1.1;
        k.thump_dec *= 0.6;
        k.amps[1] *= 1.15;
        k.amps[2] *= 1.35;
        k.amps[3] *= 1.6;
        k.att = 0.0025;
    };
    match a.mallet {
        None | Some(Mallet::TimpaniGeneral | Mallet::MediumYarn | Mallet::KickFelt | Mallet::MarchingBass) => {}
        Some(Mallet::TimpaniSoft | Mallet::SoftYarn | Mallet::ConcertBass) => soft(&mut k),
        Some(Mallet::TimpaniHard | Mallet::HardYarn | Mallet::Rubber | Mallet::KickPlastic) => hard(&mut k),
        Some(Mallet::TimpaniWood | Mallet::Stick | Mallet::KickWood | Mallet::Plastic | Mallet::Brass) => {
            k.band = (300.0, 5000.0);
            k.thump_dec *= 0.35;
            k.amps[0] *= 0.9;
            k.amps[1] *= 1.3;
            k.amps[2] *= 1.7;
            k.amps[3] *= 2.2;
            k.att = 0.001;
            k.click = 1.0;
        }
        Some(Mallet::Hand) => {
            soft(&mut k);
            k.band = (50.0, 400.0);
            k.att = 0.008;
            k.level *= 0.9;
        }
        Some(Mallet::Brush) => {
            soft(&mut k);
            k.band = (800.0, 8000.0);
            k.thump *= 0.5;
            k.amps = [0.5, 0.5, 0.45, 0.4];
        }
    }
    if let Some(p) = a.position {
        let s = spot(p, 0.75);
        for (j, (centre, edge)) in [(0.35, 0.6), (0.3, 1.2), (0.55, 1.4), (0.35, 1.7)]
            .into_iter()
            .enumerate()
        {
            k.amps[j] *= at_spot(s, centre, edge);
        }
        for (j, (centre, edge)) in [(0.3, 0.8), (0.35, 1.0), (0.4, 1.0), (0.4, 1.0)]
            .into_iter()
            .enumerate()
        {
            k.decs[j] *= at_spot(s, centre, edge);
        }
        k.thump *= at_spot(s, 1.6, 0.7);
        k.level *= at_spot(s, 1.8, 1.0);
    }
    match a.mute {
        Mute::Muted => {
            k.ring *= 0.3;
            for m in &mut k.amps[1..] {
                *m *= 0.6;
            }
            k.thump *= 0.9;
        }
        Mute::Choked => k.stop = Some(a.dur.max(0.02)),
        Mute::Clipped => k.stop = Some(0.1),
        _ => {}
    }
    if accent && a.accent > 0.0 {
        k.thump *= 1.0 + 0.6 * a.accent;
        for m in &mut k.amps[1..] {
            *m *= 1.0 + 0.3 * a.accent;
        }
        k.level *= 1.0 + 0.25 * a.accent;
    }
    k
}

/// The timpani's touch with its technique's: a dead stroke's mallet left on the head, a harmonic's finger at the
/// centre (the fundamental damped, its octave ringing).
fn ti_tech(mut k: TiTouch, tech: Technique) -> TiTouch {
    match tech {
        Technique::DeadStroke => {
            k.decs = k.decs.map(|x| x * 0.12);
            k.thump *= 1.2;
            k.stop = Some(k.stop.map_or(0.25, |s| s.min(0.25)));
        }
        Technique::Harmonic(_) => {
            for (j, (amp, dec)) in [(0.12, 0.5), (0.4, 0.6), (2.2, 1.8), (1.0, 1.0)]
                .into_iter()
                .enumerate()
            {
                k.amps[j] *= amp;
                k.decs[j] *= dec;
            }
        }
        _ => {}
    }
    k
}

/// The TIMPANI's note: today's stroke, else the technique.
fn timpani_note(a: &Ask, fs: f64) -> Vec<f64> {
    let (m, v, d) = (a.midi, a.vel, a.dur);
    let base = ti_tech(ti_touch(TiTouch::FELT, a, true), a.tech);
    match a.tech {
        Technique::Roll | Technique::PressRoll | Technique::OpenRoll | Technique::Flam | Technique::Drag => {
            let held = a.held();
            // one hand on each drum in a rolled chord
            let rate = if a.together >= 2 { 5.0 } else { 10.0 };
            let ask = Ask {
                tech: if a.tech == Technique::PressRoll {
                    Technique::Roll
                } else {
                    a.tech
                },
                ..*a
            };
            let mut rng = timing(a, 0);
            let strokes = pattern(&ask, rate, &mut rng);
            let main = main_stroke(&ask);
            let rolled = matches!(ask.tech, Technique::Roll | Technique::OpenRoll);
            // a rolled stroke's share: the strokes ring on together, so a roll sits about at one stroke's loudness
            let share = if rolled { 0.3 * (10.0 / rate).sqrt() } else { 1.0 };
            mix(&strokes, fs, |i, k| {
                let mut t = ti_touch(TiTouch::FELT, a, i == main);
                t.seed = i as u64 * 5;
                let ts = strokes[i].0;
                // each stroke rings to the roll's end (a hand stop there); a glide is the pedal's, over the whole roll
                if rolled && a.mute == Mute::Choked {
                    t.stop = Some((held - ts).max(0.0));
                }
                let ring = if rolled { (held - ts).max(0.0) } else { d };
                let bend = a.bend.map(|b| Bend { at: b.at - ts, ..b });
                let y = ti_stroke(m, v * k, ring, bend, &t, fs);
                y.into_iter().map(|y| y * share).collect()
            })
        }
        _ => ti_stroke(m, v, d, a.bend, &base, fs),
    }
}

// ---------------------------------------------------------------- DRUMS (the kit)

/// A hi-hat's way of sounding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hat {
    Closed,
    Half,
    Open,
    Chick,
    Splash,
}

/// A piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Kick,
    Snare,
    /// A tom, by its pitch (Hz).
    Tom(f64),
    Hat(Hat),
    /// The ride: its bow, or its bell.
    Ride(bool),
    Crash,
}

/// The kit's drum nearest MIDI note `m` (today's snap).
fn snap(m: f64) -> i32 {
    DRUM_KEYS
        .iter()
        .copied()
        .min_by(|a, b| (f64::from(*a) - m).abs().total_cmp(&(f64::from(*b) - m).abs()))
        .unwrap_or(36)
}

/// Which piece a note strikes, and the technique it is struck with: a plain note snaps to the kit's drums as today; a
/// note asked any other way is read by its General MIDI number (37 a cross-stick and 40 a rimshot on the snare). A
/// hi-hat technique always strikes the hi-hat, `Bell` the ride's bell.
fn piece(a: &Ask, plain: bool) -> (Piece, Technique) {
    let hat = match a.tech {
        Technique::HatClosed => Some(Hat::Closed),
        Technique::HatHalf => Some(Hat::Half),
        Technique::HatOpen => Some(Hat::Open),
        Technique::FootChick => Some(Hat::Chick),
        Technique::FootSplash => Some(Hat::Splash),
        _ => None,
    };
    if let Some(h) = hat {
        return (Piece::Hat(h), Technique::Normal);
    }
    if a.tech == Technique::Bell {
        return (Piece::Ride(true), Technique::Normal);
    }
    let by_key = |key: i32| match key {
        36 => Piece::Kick,
        38 => Piece::Snare,
        41 => Piece::Tom(115.0),
        45 => Piece::Tom(165.0),
        48 => Piece::Tom(210.0),
        _ => Piece::Crash,
    };
    if plain {
        return (by_key(snap(a.midi)), a.tech);
    }
    let gm = a.midi.round() as i32;
    let tech = a.tech;
    match gm {
        35 | 36 => (Piece::Kick, tech),
        37 if tech == Technique::Normal => (Piece::Snare, Technique::CrossStick),
        40 if tech == Technique::Normal => (Piece::Snare, Technique::Rimshot),
        37..=40 => (Piece::Snare, tech),
        41 | 43 => (Piece::Tom(115.0), tech),
        45 | 47 => (Piece::Tom(165.0), tech),
        48 | 50 => (Piece::Tom(210.0), tech),
        42 => (Piece::Hat(Hat::Closed), tech),
        44 => (Piece::Hat(Hat::Chick), tech),
        46 => (Piece::Hat(Hat::Open), tech),
        51 | 59 => (Piece::Ride(false), tech),
        53 => (Piece::Ride(true), tech),
        49 | 52 | 55 | 57 => (Piece::Crash, tech),
        _ => (by_key(snap(a.midi)), tech),
    }
}

/// How the kick is struck, as shares of today's beater ([`KickTouch::BEATER`]).
#[derive(Clone, Copy, Debug)]
struct KickTouch {
    click: f64,
    dec: f64,
    sub: f64,
    drive: f64,
    f1: f64,
    len: f64,
    /// A wooden beater's knock.
    knock: f64,
    level: f64,
}

impl KickTouch {
    /// `kick_s(46, 140, 8, .35, .5, 1.8, .4)`: the modern kick.
    const BEATER: KickTouch = KickTouch {
        click: 0.35,
        dec: 8.0,
        sub: 0.4,
        drive: 1.8,
        f1: 140.0,
        len: 0.5,
        knock: 0.0,
        level: 1.0,
    };
}

/// The kick (today's `kick`), struck as `k` says.
fn kick(rng: &mut Generator, k: &KickTouch, fs: f64) -> Vec<f64> {
    let (f0, f1, dec, click, drive, sub) = (46.0, k.f1, k.dec, k.click, k.drive, k.sub);
    let n = (k.len * fs) as usize;
    let mut x: Vec<f64> = swept(|t| f0 + (f1 - f0) * dmath::exp(-t * 35.0), n, fs)
        .into_iter()
        .enumerate()
        .map(|(i, s)| s * dmath::exp(-(i as f64 / fs) * dec))
        .collect();
    let kn = (0.004 * fs) as usize;
    for (o, z) in x.iter_mut().zip(draw(rng, kn, fs)) {
        *o += z * click;
    }
    if k.knock > 0.0 {
        for (i, o) in x.iter_mut().enumerate() {
            let t = i as f64 / fs;
            *o += k.knock * dmath::sin(2.0 * PI * 1100.0 * t) * dmath::exp(-t / 0.006);
        }
    }
    x.iter()
        .enumerate()
        .map(|(i, &v)| {
            let t = i as f64 / fs;
            dmath::tanh(drive * (v + sub * dmath::sin(2.0 * PI * f0 * t) * dmath::exp(-t * dec * 0.6))) * k.level
        })
        .collect()
}

/// How the kit's snare is struck, as shares of today's stroke ([`KitSnareTouch::STICK`]).
#[derive(Clone, Copy, Debug)]
struct KitSnareTouch {
    /// The snares' rattle and its decay rate, x today's.
    rattle: f64,
    rattle_dec: f64,
    /// The stick's crack on the top head and its decay rate.
    crack: f64,
    crack_dec: f64,
    /// The two head tones and their decay rates.
    tone: f64,
    tone_dec: f64,
    len: f64,
    /// Extras on today's stroke: a click, the rim's crack (pitch, decay), an edge's ring, a brush.
    click: f64,
    rim: f64,
    rim_f: f64,
    rim_dec: f64,
    ring: f64,
    brush: f64,
    att: f64,
    level: f64,
}

impl KitSnareTouch {
    const STICK: KitSnareTouch = KitSnareTouch {
        rattle: 1.0,
        rattle_dec: 1.0,
        crack: 1.0,
        crack_dec: 1.0,
        tone: 1.0,
        tone_dec: 1.0,
        len: 1.0,
        click: 0.0,
        rim: 0.0,
        rim_f: 920.0,
        rim_dec: 0.05,
        ring: 0.0,
        brush: 0.0,
        att: 0.0,
        level: 1.0,
    };
}

/// The kit's snare (today's `snare(1.) * 1.1 + snare_s(240, 22, 35, 2000, 9000, .4, len) * .5`), struck as `k` says.
fn kit_snare(rng: &mut Generator, k: &KitSnareTouch, fs: f64) -> Vec<f64> {
    let n = (0.25 * k.len * fs) as usize;
    let rattle = band(&draw(rng, n, fs), 900.0, 7000.0, fs);
    let crack = band(&draw(rng, n, fs), 2000.0, 9000.0, fs);
    let more = k.click > 0.0 || k.rim > 0.0 || k.brush > 0.0;
    let extra = if more {
        high(&draw(rng, n, fs), 4000.0, fs)
    } else {
        Vec::new()
    };
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let body = rattle[i] * dmath::exp(-t * (17.0 * k.rattle_dec)) * 0.32 * k.rattle
                + dmath::sin(2.0 * PI * 186.0 * t) * dmath::exp(-t * (30.0 * k.tone_dec)) * 0.55 * k.tone;
            let top = crack[i] * dmath::exp(-t * (22.0 * k.crack_dec)) * 0.4 * k.crack
                + dmath::sin(2.0 * PI * 240.0 * t) * dmath::exp(-t * (35.0 * k.tone_dec)) * 0.6 * k.tone;
            let mut y = body * 1.1 + top * 0.5;
            if more {
                y += extra[i]
                    * (k.click * dmath::exp(-t / 0.002) * 0.25
                        + k.rim * 0.2 * dmath::exp(-t / 0.006)
                        + k.brush * dmath::exp(-t / 0.03) * (t / 0.004).min(1.0) * 0.5)
                    + k.rim * 0.45 * dmath::sin(2.0 * PI * k.rim_f * t) * dmath::exp(-t / k.rim_dec);
            }
            if k.ring > 0.0 {
                y += k.ring * 0.4 * dmath::sin(2.0 * PI * 186.0 * 2.3 * t) * dmath::exp(-t / 0.06);
            }
            if k.att > 0.0 {
                y *= (t / k.att).min(1.0);
            }
            y * k.level
        })
        .collect()
}

/// How a tom is struck, as shares of today's stroke ([`TomTouch::STICK`]).
#[derive(Clone, Copy, Debug)]
struct TomTouch {
    /// The pitch bend down from sharp at the strike, and how fast it settles.
    bend: f64,
    bend_rate: f64,
    /// The decay rate and the length (s).
    dec: f64,
    len: f64,
    /// An edge's overtone (x 1.59), a stick's click, the rim's crack (pitch, decay), a brush.
    over: f64,
    click: f64,
    rim: f64,
    rim_f: f64,
    rim_dec: f64,
    brush: f64,
    att: f64,
    level: f64,
}

impl TomTouch {
    /// `C.tom(f0, 1.)`.
    const STICK: TomTouch = TomTouch {
        bend: 0.4,
        bend_rate: 20.0,
        dec: 9.0,
        len: 0.35,
        over: 0.0,
        click: 0.0,
        rim: 0.0,
        rim_f: 920.0,
        rim_dec: 0.05,
        brush: 0.0,
        att: 0.0,
        level: 1.0,
    };
}

/// A tom of pitch `f0` bent down from 40 % sharp (today's `tom`), struck as `k` says.
fn tom(rng: &mut Generator, f0: f64, k: &TomTouch, fs: f64) -> Vec<f64> {
    let n = (k.len * fs) as usize;
    let mut x: Vec<f64> = swept(|t| f0 * (1.0 + k.bend * dmath::exp(-t * k.bend_rate)), n, fs)
        .into_iter()
        .enumerate()
        .map(|(i, s)| s * dmath::exp(-(i as f64 / fs) * k.dec))
        .collect();
    if k.over > 0.0 {
        let o = swept(|t| f0 * 1.59 * (1.0 + k.bend * dmath::exp(-t * k.bend_rate)), n, fs);
        for (i, (x, o)) in x.iter_mut().zip(o).enumerate() {
            *x += k.over * o * dmath::exp(-(i as f64 / fs) * k.dec * 1.4);
        }
    }
    if k.click > 0.0 || k.rim > 0.0 || k.brush > 0.0 {
        let z = high(&draw(rng, n, fs), 4000.0, fs);
        for (i, x) in x.iter_mut().enumerate() {
            let t = i as f64 / fs;
            *x += z[i]
                * (k.click * dmath::exp(-t / 0.002) * 0.25
                    + k.rim * 0.2 * dmath::exp(-t / 0.006)
                    + k.brush * dmath::exp(-t / 0.03) * (t / 0.004).min(1.0) * 0.5)
                + k.rim * 0.45 * dmath::sin(2.0 * PI * k.rim_f * t) * dmath::exp(-t / k.rim_dec);
        }
    }
    if k.att > 0.0 {
        for (i, x) in x.iter_mut().enumerate() {
            *x *= (i as f64 / fs / k.att).min(1.0);
        }
    }
    if k.level != 1.0 {
        x.iter_mut().for_each(|v| *v *= k.level);
    }
    x
}

/// How a cymbal is struck: the decay rate x today's crash's, its attack (s), its length x today's, a soft mallet's
/// darker top (a low-pass, Hz), its level.
#[derive(Clone, Copy, Debug)]
struct CymTouch {
    dec: f64,
    att: f64,
    len: f64,
    dark: Option<f64>,
    level: f64,
}

impl CymTouch {
    const STICK: CymTouch = CymTouch {
        dec: 1.0,
        att: 0.004,
        len: 1.0,
        dark: None,
        level: 1.0,
    };
}

/// `P.crash(1.)`: 2.4 s of differenced noise, a 4 ms attack and a slow decay (today's `crash`), struck as `k` says.
fn crash(rng: &mut Generator, k: &CymTouch, fs: f64) -> Vec<f64> {
    let n = (2.4 * k.len * fs) as usize;
    let r = fs / 48_000.0;
    let z = draw(rng, n + 1, fs);
    let x: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let d = if r != 1.0 {
                (z[i + 1] - z[i]) * r
            } else {
                z[i + 1] - z[i]
            };
            d * dmath::exp(-t * (2.0 * k.dec)) * (t / k.att).min(1.0) * 0.16 * k.level
        })
        .collect();
    match k.dark {
        Some(f) => low(&x, f, fs),
        None => x,
    }
}

/// A hi-hat's or the ride's attack: a stick's at once (0.5 ms), a soft mallet's or a brush's slower.
fn cym_rise(k: &CymTouch) -> f64 {
    if k.att > CymTouch::STICK.att { k.att } else { 0.0005 }
}

/// The ride's bow's level and its bell's: a hit about 13 dB under the hard snare's and about 10 (Aedan's balance,
/// each hit's loudness over 400 ms).
const RIDE_BOW: f64 = 0.058;
const RIDE_BELL: f64 = 0.22;

/// The kit's hi-hat in its own style: the crash's differenced noise filtered high, closed short, half open sizzling
/// (the two cymbals rattling), open ringing; the foot's chick a clap of the two, its splash clapped and let ring. Each
/// way's level puts a hit (its loudness over 400 ms) under the hard snare's: closed about 15 dB (Aedan's balance),
/// half open 12, open 9, the foot's chick 21 and its splash 14.
fn hat(rng: &mut Generator, h: Hat, k: &CymTouch, fs: f64) -> Vec<f64> {
    let (len, tau, sizzle, gain) = match h {
        Hat::Closed => (0.18, 0.022, false, 0.167),
        Hat::Half => (0.6, 0.12, true, 0.145),
        Hat::Open => (1.4, 0.32, false, 0.09),
        Hat::Chick => (0.12, 0.012, false, 0.30),
        Hat::Splash => (1.0, 0.22, false, 0.20),
    };
    let n = (len * k.len * fs) as usize;
    let r = fs / 48_000.0;
    let z = draw(rng, n + 1, fs);
    let d: Vec<f64> = (0..n).map(|i| (z[i + 1] - z[i]) * r).collect();
    let foot = matches!(h, Hat::Chick | Hat::Splash);
    let metal = if foot {
        band(&d, 3000.0, 11_000.0, fs)
    } else {
        band(&d, 6500.0, 16_000.0, fs)
    };
    let chick = if foot {
        band(&draw(rng, n, fs), 500.0, 1500.0, fs)
    } else {
        Vec::new()
    };
    let rattle = if sizzle {
        let s = low(&draw(rng, n, fs), 45.0, fs);
        let rms = (s.iter().map(|v| v * v).sum::<f64>() / n.max(1) as f64)
            .sqrt()
            .max(1e-12);
        s.into_iter().map(|v| (v / rms).clamp(-2.0, 2.0) / 2.0).collect()
    } else {
        Vec::new()
    };
    let stick = if foot {
        Vec::new()
    } else {
        high(&draw(rng, n, fs), 3000.0, fs)
    };
    let tau = tau / k.dec;
    let rise = cym_rise(k);
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let att = (t / rise).min(1.0);
            let mut y = match h {
                Hat::Splash => metal[i] * (dmath::exp(-t / 0.012) + 0.7 * dmath::exp(-t / tau) * (t / 0.005).min(1.0)),
                _ => metal[i] * dmath::exp(-t / tau),
            };
            if sizzle {
                y *= 0.75 + 0.25 * rattle[i];
            }
            if foot {
                y += 0.5 * chick[i] * dmath::exp(-t / 0.008);
                y *= 0.55;
            } else {
                y += 0.25 * stick[i] * dmath::exp(-t / 0.002);
            }
            y * att * gain * k.level
        })
        .collect()
}

/// The kit's ride in its own style: three partials far apart (the ping), the crash's noise filtered high (a short
/// wash above the middle), the stick's tick; at the bell, three lower partials, a clear ping, little wash.
fn ride(rng: &mut Generator, bell: f64, k: &CymTouch, fs: f64) -> Vec<f64> {
    const BOW: [(f64, f64, f64); 3] = [(3150.0, 1.0, 0.9), (4620.0, 0.75, 0.7), (6930.0, 0.5, 0.5)];
    const BELL: [(f64, f64, f64); 3] = [(1270.0, 1.0, 0.75), (2960.0, 0.7, 0.6), (4410.0, 0.45, 0.5)];
    let n = (2.2 * k.len * fs) as usize;
    let r = fs / 48_000.0;
    let z = draw(rng, n + 1, fs);
    let d: Vec<f64> = (0..n).map(|i| (z[i + 1] - z[i]) * r).collect();
    let wash = band(&d, 5000.0, 15_000.0, fs);
    let tick = high(&draw(rng, n, fs), 3000.0, fs);
    let bow = 1.0 - bell;
    let gain = RIDE_BOW * bow + RIDE_BELL * bell;
    let rise = cym_rise(k);
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let mut ping = 0.0;
            for (set, w) in [(BOW, bow), (BELL, bell)] {
                if w <= 0.0 {
                    continue;
                }
                for (f, a, tau) in set {
                    if f < 0.45 * fs {
                        ping += w * a * dmath::sin(2.0 * PI * f * t) * dmath::exp(-t * k.dec / tau);
                    }
                }
            }
            let w = (bow + 0.35 * bell) * wash[i] * dmath::exp(-t * k.dec / 0.45);
            let tk = tick[i] * dmath::exp(-t / 0.0025);
            let att = (t / rise).min(1.0);
            (0.12 * ping + 0.9 * w + 0.3 * tk) * att * gain * k.level
        })
        .collect()
}

/// A soft-mallet roll on a cymbal held `dur` s: the cymbal's noise from `band.0` to `band.1` Hz (kept out of the
/// middle, where a long wash sounds washed out) swelling (from 0.15 to full over the roll, or as `sw` asks) under
/// strokes at 14 a second, then ringing away.
fn cymbal_roll(rng: &mut Generator, a: &Ask, gain: f64, band: (f64, f64), fs: f64) -> Vec<f64> {
    let d = a.held();
    let n = ((d + 2.0) * fs) as usize;
    let r = fs / 48_000.0;
    let z = draw(rng, n + 1, fs);
    let dz: Vec<f64> = (0..n).map(|i| (z[i + 1] - z[i]) * r).collect();
    let x = low(&high(&dz, band.0, fs), band.1, fs);
    let sw = a.swell.or(Some(Swell {
        from: 0.15,
        to: 1.0,
        over: d,
    }));
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let pulse = 0.85 + 0.15 * dmath::exp(-((t * 14.0).fract()) / 0.3);
            let env = if t <= d {
                swell_at(sw, t) * pulse
            } else {
                swell_at(sw, d) * dmath::exp(-(t - d) * 2.0)
            };
            x[i] * env * (t / 0.02).min(1.0) * gain * a.vel
        })
        .collect()
}

/// A cymbal's touch for the note's mallet, spot, mute and accent.
fn cym_touch(a: &Ask, accent: bool) -> CymTouch {
    let mut k = CymTouch::STICK;
    match a.mallet.map(feel) {
        None | Some(Feel::Stick | Feel::Hard) => {}
        Some(Feel::Soft | Feel::Hand) => {
            k.att = 0.02;
            k.dark = Some(6000.0);
            k.level = 0.8;
        }
        Some(Feel::Brush) => {
            k.att = 0.006;
            k.dark = Some(9000.0);
            k.dec = 1.6;
            k.level = 0.6;
        }
    }
    if let Some(p) = a.position {
        let s = spot(p, 0.6);
        k.dec *= at_spot(s, 1.5, 0.9);
        k.level *= at_spot(s, 0.9, 1.1);
    }
    if a.mute == Mute::Muted {
        k.dec *= 4.5;
        k.len *= 0.35;
    }
    if accent && a.accent > 0.0 {
        k.level *= 1.0 + 0.3 * a.accent;
        k.att *= 1.0 - 0.5 * a.accent;
    }
    k
}

/// The kit's snare's touch for the note's technique, mallet, spot, mute and accent.
fn kit_snare_touch(tech: Technique, a: &Ask, accent: bool) -> KitSnareTouch {
    let mut k = KitSnareTouch::STICK;
    match tech {
        Technique::Rimshot if a.position.is_some_and(|p| p >= 0.99) => {
            k.rattle = 0.1;
            k.crack = 0.3;
            k.tone = 0.0;
            k.rim = 1.0;
            k.click = 1.0;
        }
        Technique::Rimshot => {
            k.rim = 1.0;
            k.click = 1.0;
            k.crack = 1.4;
            k.level = 1.1;
        }
        Technique::CrossStick => {
            k.rim = 1.0;
            k.rim_f = 640.0;
            k.rim_dec = 0.03;
            k.click = 0.6;
            k.rattle = 0.25;
            k.crack = 0.1;
            k.tone = 0.35;
            k.len = 0.8;
        }
        Technique::DeadStroke => {
            k.tone_dec = 2.5;
            k.rattle_dec = 2.0;
            k.crack_dec = 1.5;
            k.len = 0.7;
        }
        Technique::SnaresOff => {
            k.rattle = 0.0;
            k.tone = 1.3;
            k.tone_dec = 0.35;
            k.len = 2.0;
        }
        _ => {}
    }
    let brush = tech == Technique::BrushTap || a.mallet == Some(Mallet::Brush);
    if brush {
        k.crack = 0.2;
        k.rattle_dec = 0.6;
        k.tone *= 0.35;
        k.brush = 0.45;
        k.att = 0.003;
        k.level *= 0.57;
    } else {
        match a.mallet.map(feel) {
            None | Some(Feel::Stick | Feel::Brush) => {}
            Some(Feel::Hand) => {
                k.crack = 0.0;
                k.att = 0.004;
                k.tone *= 1.1;
                k.rattle *= 0.45;
            }
            Some(Feel::Soft) => {
                k.crack = 0.15;
                k.att = 0.003;
                k.tone *= 1.35;
                k.rattle *= 0.7;
            }
            Some(Feel::Hard) => k.crack *= 0.6,
        }
    }
    if let Some(p) = a.position
        && tech != Technique::Rimshot
    {
        let s = spot(p, 0.35);
        k.tone *= at_spot(s, 1.15, 0.6);
        k.rattle *= at_spot(s, 1.1, 0.75);
        k.crack *= at_spot(s, 0.9, 1.2);
        k.ring += 0.4 * s.1;
    }
    if a.mute == Mute::Muted {
        k.tone_dec *= 2.0;
        k.rattle_dec *= 1.8;
        k.rattle *= 0.6;
        k.crack *= 0.7;
    }
    if accent && a.accent > 0.0 {
        k.crack *= 1.0 + 0.8 * a.accent;
        k.click += 0.6 * a.accent;
        k.level *= 1.0 + 0.35 * a.accent;
    }
    k
}

/// A tom's touch for the note's technique, mallet, spot, mute and accent.
fn tom_touch(tech: Technique, a: &Ask, accent: bool) -> TomTouch {
    let mut k = TomTouch::STICK;
    match tech {
        Technique::Rimshot if a.position.is_some_and(|p| p >= 0.99) => {
            k.level = 0.15;
            k.rim = 1.0 / 0.15;
            k.click = 1.0 / 0.15;
        }
        Technique::Rimshot => {
            k.rim = 1.0;
            k.click = 1.0;
            k.bend *= 1.2;
            k.level = 1.1;
        }
        Technique::CrossStick => {
            k.level = 0.35;
            k.rim = 1.0 / 0.35;
            k.rim_f = 640.0;
            k.rim_dec = 0.03;
            k.click = 0.6 / 0.35;
        }
        Technique::DeadStroke => {
            k.dec *= 3.0;
            k.len = 0.2;
        }
        _ => {}
    }
    let brush = tech == Technique::BrushTap || a.mallet == Some(Mallet::Brush);
    if brush {
        k.level *= 0.5;
        k.brush = 0.4 / 0.5;
        k.att = 0.003;
    } else {
        match a.mallet.map(feel) {
            None | Some(Feel::Stick | Feel::Brush) => {}
            Some(Feel::Hand) => {
                k.bend *= 0.5;
                k.att = 0.005;
                k.dec *= 1.3;
            }
            Some(Feel::Soft) => {
                k.bend *= 0.7;
                k.att = 0.003;
                k.level *= 1.05;
            }
            Some(Feel::Hard) => k.click += 0.3,
        }
    }
    if let Some(p) = a.position
        && tech != Technique::Rimshot
    {
        let s = spot(p, 0.35);
        k.bend *= at_spot(s, 1.1, 0.8);
        k.dec *= at_spot(s, 1.15, 0.85);
        k.over += 0.35 * s.1;
    }
    if a.mute == Mute::Muted {
        k.dec *= 2.0;
        k.bend *= 0.7;
    }
    if accent && a.accent > 0.0 {
        k.bend *= 1.0 + 0.25 * a.accent;
        k.click += 0.5 * a.accent;
        k.level *= 1.0 + 0.3 * a.accent;
    }
    k
}

/// The kick's touch for the note's technique, beater, spot, mute and accent.
fn kick_touch(tech: Technique, a: &Ask, accent: bool) -> KickTouch {
    let mut k = KickTouch::BEATER;
    match a.mallet {
        None | Some(Mallet::Stick) => {}
        Some(Mallet::KickPlastic | Mallet::Rubber | Mallet::HardYarn) => k.click *= 1.5,
        Some(Mallet::KickWood | Mallet::TimpaniWood | Mallet::Plastic | Mallet::Brass) => {
            k.click *= 2.2;
            k.knock = 0.5;
        }
        Some(Mallet::Hand) => {
            k.click = 0.0;
            k.f1 = 100.0;
            k.dec *= 1.3;
        }
        Some(Mallet::Brush) => {
            k.click *= 0.3;
            k.f1 = 110.0;
            k.level = 0.7;
        }
        Some(_) => {
            k.click *= 0.6;
            k.f1 = 120.0;
        }
    }
    if tech == Technique::DeadStroke {
        // the beater buried in the head
        k.dec *= 2.2;
        k.sub *= 0.6;
        k.len = 0.3;
        k.click *= 1.1;
    }
    if let Some(p) = a.position {
        let s = spot(p, 0.3);
        k.dec *= at_spot(s, 1.1, 0.75);
        k.sub *= at_spot(s, 0.9, 1.2);
    }
    if a.mute == Mute::Muted {
        k.dec *= 1.6;
        k.sub *= 0.7;
    }
    if accent && a.accent > 0.0 {
        k.click *= 1.0 + a.accent;
        k.level *= 1.0 + 0.25 * a.accent;
    }
    k
}

/// A press roll on the kit's snare: today's snare drum's buzz (bounces 28 a second) on the kit snare's own rattle
/// and tone.
fn kit_buzz(rng: &mut Generator, a: &Ask, fs: f64) -> Vec<f64> {
    let d = a.held().max(0.1);
    let n = ((d + 0.08) * fs) as usize;
    let rattle = band(&draw(rng, n, fs), 900.0, 7000.0, fs);
    (0..n)
        .map(|i| {
            let t = i as f64 / fs;
            let ph = (t * 28.0).fract();
            let env = dmath::exp(-ph / 0.25);
            let body = 0.3 * dmath::sin(2.0 * PI * 186.0 * t) * env;
            let att = (t / 0.01).min(1.0);
            let tail = if t > d { dmath::exp(-(t - d) / 0.03) } else { 1.0 };
            (rattle[i] * (0.4 + 0.6 * env) + body) * att * tail * swell_at(a.swell, t) * 0.55
        })
        .collect()
}

/// The DRUMS's note: today's stroke of the drum a plain note snaps to, else the piece its number names, struck with
/// its technique.
fn kit_note(a: &Ask, plain: bool, variant: u64, fs: f64) -> Vec<f64> {
    // the series' stream as a build starts it (today's notes draw on from wherever it is)
    let mut rng = Generator::new(PpNoise::SEED + variant * 1_000_003);
    let (pc, tech) = piece(a, plain);
    let v = a.vel;
    if plain {
        let x = match pc {
            Piece::Kick => kick(&mut rng, &KickTouch::BEATER, fs),
            Piece::Snare => kit_snare(&mut rng, &KitSnareTouch::STICK, fs),
            Piece::Tom(f0) => tom(&mut rng, f0, &TomTouch::STICK, fs),
            _ => crash(&mut rng, &CymTouch::STICK, fs),
        };
        return x.into_iter().map(|y| y * v).collect();
    }
    let ask = Ask { tech, ..*a };
    let a = &ask;
    let main = main_stroke(a);
    let x = match pc {
        Piece::Crash | Piece::Ride(_) if tech == Technique::Roll => {
            let (gain, band) = if pc == Piece::Crash {
                (0.207, (1200.0, 10_000.0))
            } else {
                (0.084, (2500.0, 9000.0))
            };
            cymbal_roll(&mut rng, a, gain, band, fs)
        }
        Piece::Snare if tech == Technique::PressRoll => kit_buzz(&mut rng, a, fs).into_iter().map(|y| y * v).collect(),
        Piece::Snare | Piece::Tom(_) if tech == Technique::BrushSweep => {
            let seed = (a.midi.round() as i64).rem_euclid(128) as u64 * 29 + 3 + variant;
            let bands = if pc == Piece::Snare {
                [(900.0, 7000.0), (3500.0, 12_000.0)]
            } else {
                [(500.0, 5000.0), (3000.0, 10_000.0)]
            };
            brush_sweep(seed, v, a.dur, a.swell, bands, fs)
        }
        _ => {
            let mut timer = timing(a, variant);
            let strokes = match (pc, tech) {
                (Piece::Tom(_) | Piece::Kick, Technique::PressRoll) => {
                    // a pressed buzz on a tom: short damped strokes, 24 a second
                    let d = a.held();
                    let k = ((d * 24.0).round() as usize).max(2);
                    (0..k)
                        .map(|i| {
                            let t = (i as f64 / 24.0 + timer.uniform(-0.002, 0.002)).max(0.0);
                            (t, swell_at(a.swell, t) * 0.55)
                        })
                        .collect()
                }
                (_, Technique::PressRoll) => pattern(
                    &Ask {
                        tech: Technique::Roll,
                        ..*a
                    },
                    15.0,
                    &mut timer,
                ),
                (Piece::Kick, _) => pattern(a, 10.0, &mut timer),
                _ => pattern(a, 15.0, &mut timer),
            };
            let buzz = tech == Technique::PressRoll;
            mix(&strokes, fs, |i, k| {
                let y = match pc {
                    Piece::Kick => kick(&mut rng, &kick_touch(tech, a, i == main), fs),
                    Piece::Snare => kit_snare(&mut rng, &kit_snare_touch(tech, a, i == main), fs),
                    Piece::Tom(f0) => {
                        let mut t = tom_touch(tech, a, i == main);
                        if buzz {
                            t.dec *= 2.5;
                        }
                        tom(&mut rng, f0, &t, fs)
                    }
                    Piece::Hat(h) => hat(&mut rng, h, &cym_touch(a, i == main), fs),
                    Piece::Ride(bell) => {
                        let bell = if bell {
                            1.0
                        } else {
                            a.position.map_or(0.0, |p| ((0.3 - p) / 0.3).clamp(0.0, 1.0))
                        };
                        ride(&mut rng, bell, &cym_touch(a, i == main), fs)
                    }
                    Piece::Crash => crash(&mut rng, &cym_touch(a, i == main), fs),
                };
                y.into_iter().map(|y| y * v * k).collect()
            })
        }
    };
    match pc {
        Piece::Hat(Hat::Open | Hat::Half | Hat::Splash) if a.mute == Mute::Choked => {
            // the bark: the foot closes the hat at the end of `dur`, a soft chick as it shuts
            let at = a.dur.max(0.03);
            let mut y = stop(x, at, 0.015, fs);
            let c = hat(&mut rng, Hat::Chick, &CymTouch::STICK, fs);
            let s = (at * fs) as usize;
            if y.len() < s + c.len() {
                y.resize(s + c.len(), 0.0);
            }
            for (o, c) in y[s..].iter_mut().zip(c) {
                *o += 0.35 * v * c;
            }
            y
        }
        Piece::Hat(_) | Piece::Ride(_) | Piece::Crash => stopped(x, a, 0.03, 0.08, 0.03, fs),
        _ => stopped(x, a, 0.02, 0.05, 0.012, fs),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f64 = 48_000.0;

    fn with(tech: Technique, midi: f64, dur: f64, vel: f64) -> Play {
        Play {
            technique: tech,
            ..Play::plain(midi, dur, vel)
        }
    }

    fn peak(x: &[f64]) -> f64 {
        x.iter().fold(0.0f64, |a, v| a.max(v.abs()))
    }

    fn energy(x: &[f64]) -> f64 {
        x.iter().map(|v| v * v).sum()
    }

    const ALL: [SynthDrum; 4] = [
        SynthDrum::Snare,
        SynthDrum::BassDrum,
        SynthDrum::Kit,
        SynthDrum::Timpani,
    ];

    /// Every technique a striker has, on each drum, at a strength and a length.
    fn techniques() -> Vec<Technique> {
        vec![
            Technique::Normal,
            Technique::Roll,
            Technique::DeadStroke,
            Technique::Rimshot,
            Technique::CrossStick,
            Technique::PressRoll,
            Technique::OpenRoll,
            Technique::Flam,
            Technique::Drag,
            Technique::SnaresOff,
            Technique::BrushTap,
            Technique::BrushSweep,
            Technique::HatClosed,
            Technique::HatHalf,
            Technique::HatOpen,
            Technique::FootChick,
            Technique::FootSplash,
            Technique::Bell,
            Technique::Harmonic(2),
        ]
    }

    #[test]
    fn every_technique_sounds_and_is_finite() {
        for d in ALL {
            let midi = match d {
                SynthDrum::Snare => 72.0,
                SynthDrum::BassDrum => 36.0,
                SynthDrum::Kit => 38.0,
                SynthDrum::Timpani => 45.0,
            };
            for tech in techniques() {
                let x = note(&d, &with(tech, midi, 0.6, 0.8), (2.0 * FS) as usize, 0, FS);
                assert!(x.iter().all(|v| v.is_finite()), "{d:?} {tech:?}");
                let p = peak(&x);
                assert!(p > 0.01 && p < 4.0, "{d:?} {tech:?}: peak {p}");
            }
        }
    }

    #[test]
    fn a_plain_note_is_todays_length() {
        // a snare tap 0.16 + 0.08 v s, its press roll dur + 0.08 s; a kit tom 0.35 s; a timpani stroke dur + 0.35 s
        let snare = rings_for(&SynthDrum::Snare, &Play::plain(72.0, 0.2, 0.5), 12.0);
        assert_eq!((snare * FS) as usize, ((0.16 + 0.08 * 0.5) * FS) as usize);
        let roll = rings_for(&SynthDrum::Snare, &Play::plain(72.0, 1.0, 0.5), 12.0);
        assert_eq!((roll * FS) as usize, (1.08 * FS) as usize);
        let tom = rings_for(&SynthDrum::Kit, &Play::plain(48.0, 0.2, 0.9), 12.0);
        assert_eq!((tom * FS) as usize, (0.35 * FS) as usize);
        let ti = rings_for(&SynthDrum::Timpani, &Play::plain(45.0, 0.5, 0.9), 12.0);
        assert_eq!((ti * FS) as usize, (0.85 * FS) as usize);
        // the bass drum's tap: int((.42 * 1.6 + .05) * 44100) samples, resampled to 48 kHz
        let bd = rings_for(&SynthDrum::BassDrum, &Play::plain(38.0, 0.2, 0.7), 12.0);
        let n44 = ((0.42 * 1.6 + 0.05) * 44_100.0) as usize;
        assert_eq!((bd * FS) as usize, (n44 * 160).div_ceil(147));
    }

    #[test]
    fn a_plain_kit_note_snaps_and_a_technique_names_its_piece() {
        let len = (2.5 * FS) as usize;
        // 42 plain snaps to the floor tom, as today; asked as a closed hat it is the hi-hat: short and high
        let tom41 = note(&SynthDrum::Kit, &Play::plain(41.0, 0.2, 0.9), len, 0, FS);
        let as42 = note(&SynthDrum::Kit, &Play::plain(42.0, 0.2, 0.9), len, 0, FS);
        assert_eq!(tom41, as42);
        let hat = note(&SynthDrum::Kit, &with(Technique::HatClosed, 42.0, 0.2, 0.9), len, 0, FS);
        let tail = (0.2 * FS) as usize;
        assert!(energy(&hat[tail..]) < 1e-6 * energy(&hat));
        // the usual stick names the piece by its number with nothing else changed: 51 the ride
        let ride = Play {
            mallet: Some(Mallet::Stick),
            ..Play::plain(51.0, 0.2, 0.9)
        };
        let r = note(&SynthDrum::Kit, &ride, len, 0, FS);
        assert!(energy(&r[(1.0 * FS) as usize..]) > 0.0);
        assert_ne!(r, note(&SynthDrum::Kit, &Play::plain(51.0, 0.2, 0.9), len, 0, FS));
    }

    /// A hit's loudness as Aedan's balance was set: K-weighted (ITU-R BS.1770, its 48 kHz filters), over the 400 ms
    /// from the hit, in dB.
    fn hit_loudness(x: &[f64]) -> f64 {
        let biquad = |x: &[f64], b: [f64; 3], a: [f64; 2]| {
            let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
            x.iter()
                .map(|&x0| {
                    let y0 = b[0] * x0 + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2;
                    (x2, x1, y2, y1) = (x1, x0, y1, y0);
                    y0
                })
                .collect::<Vec<f64>>()
        };
        let mut w = x[..x.len().min((0.4 * FS) as usize)].to_vec();
        w.resize((0.4 * FS) as usize, 0.0);
        let shelf = biquad(
            &w,
            [1.535_124_859_586_97, -2.691_696_189_406_38, 1.198_392_810_852_85],
            [-1.690_659_293_182_41, 0.732_480_774_215_85],
        );
        let y = biquad(&shelf, [1.0, -2.0, 1.0], [-1.990_047_454_833_98, 0.990_072_250_366_21]);
        10.0 * dmath::log10(energy(&y) / y.len() as f64 + 1e-30)
    }

    #[test]
    fn the_cymbals_sit_under_the_hard_snare() {
        let len = (2.5 * FS) as usize;
        let at = |tech: Technique, midi: f64, vel: f64, accent: f64| {
            let p = Play {
                mallet: Some(Mallet::Stick),
                technique: tech,
                accent,
                ..Play::plain(midi, 0.3, vel)
            };
            hit_loudness(&note(&SynthDrum::Kit, &p, len, 0, FS))
        };
        // Aedan's balance (each hit against the hard snare): the closed hat about 15 dB under, the ride's bow 13;
        // the crash is today's, over the snare as it is today
        let snare = at(Technique::Normal, 38.0, 0.95, 0.5);
        for (tech, midi, want) in [
            (Technique::HatClosed, 42.0, -15.0),
            (Technique::HatHalf, 46.0, -12.0),
            (Technique::HatOpen, 46.0, -9.0),
            (Technique::FootChick, 44.0, -21.0),
            (Technique::FootSplash, 44.0, -14.0),
            (Technique::Normal, 51.0, -13.0),
            (Technique::Bell, 53.0, -10.0),
        ] {
            let db = at(tech, midi, 0.7, 0.0) - snare;
            assert!((db - want).abs() < 1.5, "{tech:?} {midi}: {db} dB, want {want}");
        }
        let crash = at(Technique::Normal, 49.0, 0.9, 0.0) - snare;
        assert!(crash > 0.0 && crash < 6.0, "crash {crash} dB");
    }

    #[test]
    fn a_flam_lands_its_main_stroke_after_its_grace() {
        let x = note(
            &SynthDrum::Snare,
            &with(Technique::Flam, 72.0, 0.2, 0.9),
            (0.5 * FS) as usize,
            0,
            FS,
        );
        let w = (0.01 * FS) as usize;
        let grace = energy(&x[..w]);
        let main = energy(&x[(FLAM_LEAD * FS) as usize..(FLAM_LEAD * FS) as usize + w]);
        assert!(main > 2.0 * grace, "{main} {grace}");
    }

    #[test]
    fn odd_asks_give_finite_bounded_notes() {
        let odd = [
            Play::plain(f64::NAN, 0.2, 0.8),
            Play::plain(60.0, f64::NAN, 0.8),
            Play::plain(60.0, 0.2, f64::NAN),
            Play::plain(60.0, 0.2, 0.0),
            Play::plain(60.0, 0.2, 2.0),
            Play::plain(60.0, -1.0, 0.8),
            Play::plain(60.0, 30.0, 0.8),
            Play::plain(0.0, 0.2, 0.8),
            Play::plain(127.0, 0.2, 0.8),
            Play {
                position: Some(7.0),
                ..Play::plain(60.0, 0.2, 0.8)
            },
            Play {
                accent: f64::INFINITY,
                ..Play::plain(60.0, 0.2, 0.8)
            },
        ];
        for d in ALL {
            for p in &odd {
                let x = note(&d, p, (1.0 * FS) as usize, 1, FS);
                assert!(x.iter().all(|v| v.is_finite()) && peak(&x) < 4.0, "{d:?} {p:?}");
            }
        }
    }

    #[test]
    fn other_rates_give_the_same_note_in_seconds() {
        for d in ALL {
            for tech in [Technique::Normal, Technique::Flam, Technique::Rimshot, Technique::Roll] {
                let p = Play {
                    mallet: Some(Mallet::Stick),
                    ..with(tech, if d == SynthDrum::BassDrum { 36.0 } else { 45.0 }, 0.5, 0.8)
                };
                let base = render(d, &p, 0, FS);
                let e48 = energy(&base) / FS;
                for fs in [22_050.0, 44_100.0, 96_000.0] {
                    let x = render(d, &p, 0, fs);
                    let secs = (x.len() as f64 / fs - base.len() as f64 / FS).abs();
                    assert!(secs < 0.002, "{d:?} {tech:?} at {fs}: {secs} s off");
                    let db = 10.0 * dmath::log10(energy(&x) / fs / e48);
                    assert!(db.abs() < 1.5, "{d:?} {tech:?} at {fs}: {db} dB");
                }
            }
        }
    }

    #[test]
    fn the_repeats_take_turns() {
        let p = with(Technique::Rimshot, 72.0, 0.2, 0.8);
        let len = (0.5 * FS) as usize;
        let a = note(&SynthDrum::Snare, &p, len, 0, FS);
        let b = note(&SynthDrum::Snare, &p, len, 1, FS);
        assert_ne!(a, b);
        assert_eq!(a, note(&SynthDrum::Snare, &p, len, 0, FS));
    }
}

//! The struck-body engine: the marimba's bars, built from their parts (Aedan's pick Ma1 of the bars and drums round,
//! 2026-11-27, the sketch `bd.rs`, `bars1/sketches/`; then his pick Mc of the marimba round 2, 2026-12-02: the real
//! bar's longer ring and its overtones, the wood's knock, and every stroke its own).
//!
//! A struck body is a set of its own ways of vibrating (modes), each a damped resonator with its pitch, how long it
//! rings, how much it moves where it is struck and how well it sends sound out: a tuned bar's four bending ways
//! (1 : 4 : 10 : about 18 of its note) and two twisting ways. The mallet is a mass on a nonlinear spring (Hunt and
//! Crossley): it hits the body at a speed, presses into it while the body moves under it, and leaves (eight steps a
//! sample while it touches). How soft it is and how hard it is played set how long it touches, so which modes it
//! reaches; where it lands sets which modes ring (a bar's centre leaves out its second mode). Then the marimba's tube
//! under its bar, a quarter wave long, driven by the bar and taking its energy (the bloom).
//!
//! The strike also knocks: the bar's dense high modes and the mallet's contact, as noise in a band a few times the
//! note (strongest on the low bars, none from about E4 up), shaped by the contact's force.
//!
//! One note at a time, at any sample rate, mono: the sketch's left and right over two (its per-mode stereo spread is
//! left to the voice's [`super::space::Space`]). A bar is the same bar every time it is played (its tuning a few
//! cents off, drawn from its note); each stroke (`variant`, the note's repeat) lands its own way: its strength, its
//! spot, its hand and the knock's noise drawn from the stroke's number, its note and its strength.

use bf_core::dmath::{self, PI};

use super::play::{Mallet, Mute, Play, Technique};

/// Which struck body, with its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StruckParts {
    /// A marimba (a bar with its tube for each note), or a glockenspiel (a steel bar on a shallow case).
    Bar(BarParts),
}

impl StruckParts {
    /// MARIMBA, Mc: concert rosewood ringing as long as a real bar, medium yarn mallets, softer on the low bars and
    /// harder on the high, the wood's knock, every stroke its own.
    pub const MC: StruckParts = StruckParts::Bar(BarParts::MC);
    /// GLOCKENSPIEL, Gk1: thick steel bars that ring for seconds, hard plastic balls, no tubes, a shallow wooden case.
    pub const GK1: StruckParts = StruckParts::Bar(BarParts::GK1);
}

/// A marimba's bars: the sketch's settings and the marimba round 2's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarParts {
    pub name: &'static str,
    /// The ring time (to -60 dB) of a mode at 262 Hz, s, scaling as (262 / f)^`t60_exp`, at most `t60_max`.
    pub t60: f64,
    pub t60_exp: f64,
    pub t60_max: f64,
    /// A low bar's mass in each mode (C2), kg; it halves every 30 semitones up.
    pub mass: f64,
    /// The tube: its Q, how hard the bar drives it, how much faster the bar's fundamental dies with it.
    pub tube_q: f64,
    pub tube_gain: f64,
    pub tube_drain: f64,
    /// How far the second and third modes' tuning errs, cents (one sigma), and the note from which the third is no
    /// longer tuned.
    pub tune_err2: f64,
    pub tune_err3: f64,
    pub tune3_top: f64,
    /// How well each bending mode sends sound out, and the twisting modes.
    pub out: [f64; 4],
    pub tors: f64,
    /// Graduated mallets: contact time times (262 Hz / f)^`grade`.
    pub grade: f64,
    pub tilt: f64,
    /// The mallets: the leading hand's and the other's.
    pub mallet: Mallet,
    pub mallet_hi: Mallet,
    /// Where along the bar it is struck (0 an end, 0.5 the middle), how far off its centre line (the twist).
    pub pos: f64,
    pub yoff: f64,
    pub edge_pos: f64,
    /// The mallet's speed at full strength, m/s.
    pub vmax: f64,
    /// A roll's strokes a second at the bottom (C2) and the top (C7).
    pub roll_lo: f64,
    pub roll_hi: f64,
    /// A dead stroke's ring time, s.
    pub dead_t60: f64,
    pub gain: f64,
    pub mallet_t: f64,
    /// A high bar's second and fourth modes rolled off above `roll_hz` as (`roll_hz` / f)^`roll` (a real high bar
    /// sounds almost none of its overtone), a low bar's third lifted below `lift_hz` as (`lift_hz` / f)^`lift`.
    pub roll_hz: f64,
    pub roll: f64,
    pub lift_hz: f64,
    pub lift: f64,
    /// The wood's losses rising with pitch: each higher mode's ring time times (its ratio to the note)^-`losses`.
    pub losses: f64,
    /// The knock: its level (times [`KNOCK_CURVE`]), its band's centre as a multiple of the note, at least
    /// `knock_lo` Hz (at most [`KNOCK_TOP`]), and its top's low-pass, Hz.
    pub knock: f64,
    pub knock_x: f64,
    pub knock_lo: f64,
    pub knock_lp: f64,
    /// Each stroke its own: how much its strength varies (a fraction, either way), how far its spot (of the bar's
    /// length), and the two hands' mallets' contact times (one a touch harder), taking turns.
    pub vel_jit: f64,
    pub pos_jit: f64,
    pub hands: [f64; 2],
    /// A steel bar on a case (a glockenspiel) instead of a wooden one over its tube.
    pub steel: Option<Steel>,
}

/// A glockenspiel's bars and case, where they are not a marimba's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steel {
    /// The bending modes of a slim, untuned steel bar, as multiples of the note, and how much a bar as thick as F5's
    /// lowers each (twice as much an octave up: the high bars are short for their thickness).
    pub ratios: [f64; 4],
    pub thick: [f64; 4],
    /// The first twisting mode on F5's bar, as a multiple of the note (it falls towards the note on shorter bars).
    pub tors: f64,
    /// How long bending modes 2, 3 and 4 ring, as shares of the note's own ring.
    pub upper: [f64; 3],
    /// The case's knock: how well it sends sound out, its lower mode (Hz), that mode's ring (s) and mass (kg).
    pub case_out: f64,
    pub case_f: f64,
    pub case_t60: f64,
    pub case_m: f64,
    /// The ring time under a hand that stops the bar, s.
    pub damp: f64,
}

impl BarParts {
    /// Mc: the sketch's Ma1 (its defaults) as the marimba round 2 changed it, as a real marimba measures: the
    /// ring 4.4 s at 262 Hz scaling as (262 / f)^0.9 (at most 7 s; Ma1's 1.3 s, 0.8, 5 s), the tube draining the
    /// fundamental less (0.9; Ma1's 0.75), the high bars' overtones rolled off, the low bars' third lifted, the
    /// higher modes dying faster, the knock, and each stroke its own.
    pub const MC: BarParts = BarParts {
        name: "Mc",
        t60: 4.4,
        t60_exp: 0.9,
        t60_max: 7.0,
        mass: 1.2,
        tube_q: 12.0,
        tube_gain: 2.0,
        tube_drain: 0.9,
        tune_err2: 4.0,
        tune_err3: 12.0,
        tune3_top: 80.0,
        out: [0.6, 2.5, 2.5, 1.5],
        tors: 0.8,
        grade: 0.4,
        tilt: 0.0,
        mallet: Mallet::MediumYarn,
        mallet_hi: Mallet::MediumYarn,
        pos: 0.42,
        yoff: 0.12,
        edge_pos: 0.07,
        vmax: 3.0,
        roll_lo: 7.0,
        roll_hi: 12.0,
        dead_t60: 0.07,
        gain: 1.0,
        mallet_t: 1.0,
        roll_hz: 523.0,
        roll: 5.0,
        lift_hz: 260.0,
        lift: 2.0,
        losses: 0.55,
        knock: 1.5,
        knock_x: 6.0,
        knock_lo: 1500.0,
        knock_lp: 3000.0,
        vel_jit: 0.08,
        pos_jit: 0.045,
        hands: [0.94, 1.06],
        steel: None,
    };

    /// Gk1: a concert glockenspiel's steel bars, 30 by 9 mm, F5 26 cm and 0.55 kg to C8 10.5 cm and 0.22 kg (the
    /// marimba's mass law, a little heavier). The note rings 6.5 s on F5, 5 on C6, 1.8 on C8; the higher modes, not
    /// tuned to it, die in a fraction of that: a "ting", then a pure tone. Struck just off the middle, where the
    /// second mode hardly moves, so its sparkle differs from stroke to stroke.
    pub const GK1: BarParts = BarParts {
        name: "Gk1",
        t60: 14.0,
        t60_exp: 0.75,
        t60_max: 6.5,
        mass: 1.37,
        tube_gain: 0.0,
        tube_drain: 1.0,
        tune_err2: 6.0,
        tune_err3: 6.0,
        tune3_top: 0.0,
        out: [1.0, 0.5, 0.35, 0.2],
        tors: 0.25,
        grade: 0.0,
        mallet: Mallet::Plastic,
        mallet_hi: Mallet::Plastic,
        pos: 0.46,
        yoff: 0.10,
        vmax: 2.6,
        roll_lo: 9.0,
        roll_hi: 13.0,
        dead_t60: 0.09,
        roll_hz: 6000.0,
        roll: 1.0,
        lift_hz: 1.0,
        lift: 0.0,
        losses: 0.0,
        knock: 0.0,
        knock_x: 1.0,
        knock_lo: 900.0,
        knock_lp: 2500.0,
        pos_jit: 0.03,
        steel: Some(Steel {
            ratios: [1.0, 2.756, 5.404, 8.933],
            thick: [0.0, 0.007, 0.0175, 0.030],
            tors: 4.4,
            upper: [0.18, 0.07, 0.03],
            case_out: 5.0,
            case_f: 430.0,
            case_t60: 0.10,
            case_m: 3.0,
            damp: 0.12,
        }),
        ..BarParts::MC
    };
}

/// The knock's level by the bar's note, as log2 of its frequency: strongest on the low bars, as a real marimba's
/// strike measures, none from about E4 (330 Hz) up; straight lines between the points.
const KNOCK_CURVE: [(f64, f64); 5] = [(6.44, 2.6), (7.03, 1.5), (7.61, 1.3), (8.03, 0.6), (8.37, 0.0)];
/// The knock's band: its highest centre (Hz), its Q, and how fast its envelope lets go after the contact (s).
const KNOCK_TOP: f64 = 5000.0;
const KNOCK_Q: f64 = 0.9;
const KNOCK_RELEASE: f64 = 0.004;
/// The knock is let go (no longer worked out) once it has fallen this far under its strongest with no stroke to come
/// (800 dB: far under the last bit of any sample, so the note comes out the same to the bit, only sooner).
const KNOCK_GONE: f64 = 1e-40;
/// The low bars' lift stops growing under this (Hz): below the marimba's lowest bar (C2, 65.4 Hz) it would grow
/// without end for a note the instrument does not have.
const LIFT_FLOOR: f64 = 60.0;

// ------------------------------------------------------------------------------------------------ the sketch's maths

/// Contact steps a sample.
const OSC: usize = 8;

/// The sketch's random numbers (xorshift64*), for each note's draw of its parts.
#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn uni(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn sym(&mut self) -> f64 {
        2.0 * self.uni() - 1.0
    }
    fn gauss(&mut self) -> f64 {
        let u1 = self.uni().max(1e-12);
        let u2 = self.uni();
        (-2.0 * dmath::ln(u1)).sqrt() * dmath::cos(2.0 * PI * u2)
    }
}

/// The seed of repeat `variant` (the sketch's note `variant` of a riff, its `seed` 1).
fn seed(variant: u64) -> u64 {
    7919u64.wrapping_add(variant.wrapping_mul(104_729)).wrapping_add(17)
}

fn hz(m: f64) -> f64 {
    440.0 * dmath::pow(2.0, (m - 69.0) / 12.0)
}

fn cents(c: f64) -> f64 {
    dmath::pow(2.0, c / 1200.0)
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[derive(Clone, Copy, Default, Debug)]
struct C {
    re: f64,
    im: f64,
}

impl C {
    fn new(re: f64, im: f64) -> C {
        C { re, im }
    }
    fn mul(self, o: C) -> C {
        C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    fn add(self, o: C) -> C {
        C::new(self.re + o.re, self.im + o.im)
    }
    fn scale(self, k: f64) -> C {
        C::new(self.re * k, self.im * k)
    }
    /// e^(self h).
    fn exp_of(self, h: f64) -> C {
        let e = dmath::exp(self.re * h);
        C::new(e * dmath::cos(self.im * h), e * dmath::sin(self.im * h))
    }
    fn div(self, o: C) -> C {
        let d = o.re * o.re + o.im * o.im;
        C::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
}

/// A free-free beam's n-th bending shape at x (0..1 along the bar), with int phi^2 dx = 1.
fn beam(n: usize, x: f64) -> f64 {
    let b: f64 = [4.73004, 7.85320, 10.99561, 14.13717, 17.27876][n - 1];
    let cosh = |v: f64| 0.5 * (dmath::exp(v) + dmath::exp(-v));
    let s = (cosh(b) - dmath::cos(b)) / (dmath::sinh(b) - dmath::sin(b));
    let bx = b * x;
    cosh(bx) + dmath::cos(bx) - s * (dmath::sinh(bx) + dmath::sin(bx))
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Beam(usize),
    Torsion(usize),
    /// The case under a glockenspiel's bars: it moves the same wherever a bar is struck.
    Case,
}

#[derive(Clone, Debug)]
struct Mode {
    f: f64,
    t60: f64,
    shape: Shape,
    out: f64,
    spread: f64,
    mass: f64,
}

#[derive(Clone, Debug)]
struct Tube {
    f: f64,
    t60: f64,
    gain: f64,
    from_all: bool,
    out: f64,
}

#[derive(Clone, Debug)]
struct Body {
    modes: Vec<Mode>,
    tubes: Vec<Tube>,
    pan: f64,
    width: f64,
    max_len: f64,
    gain: f64,
    floor: f64,
    /// The strike's knock (the bar's dense high modes and the mallet's contact, as force-driven noise): its level
    /// (0: none), its band's centre and its top's low-pass, Hz.
    knock: f64,
    knock_f: f64,
    knock_lp: f64,
}

/// What strikes, as the sketch's table has it.
#[derive(Clone, Copy, Debug)]
struct Hit {
    m: f64,
    k: f64,
    a: f64,
    lam: f64,
    click: f64,
    /// A yarn mallet's yarn: pressed through it, its rubber core meets the bar (0: none).
    dcore: f64,
    kcore: f64,
    /// A felt's unevenness: a little rough noise on the force (0: smooth).
    rough: f64,
}

/// The sketch's mallet table: (mass kg, contact ms at 2 m/s on a rigid surface, exponent, damping s/m, click).
/// 0-16 as the sketch's; 17 the wooden kick beater, 18 the hand and 19 a mallet's shaft are new (never in a round),
/// 20 and 21 the glockenspiel's.
/// The sticks' shoulder and butt (9, 15) and the hi-hat's foot (16) were the drums'; they keep their numbers.
const MALLETS: [(f64, f64, f64, f64, f64); 22] = [
    (0.030, 3.0, 2.8, 0.25, 0.00),  // 0 soft yarn
    (0.028, 1.1, 2.6, 0.20, 0.02),  // 1 medium yarn
    (0.026, 0.8, 2.4, 0.15, 0.04),  // 2 hard yarn
    (0.024, 0.4, 2.0, 0.10, 0.08),  // 3 rubber / plastic
    (0.050, 5.0, 2.8, 0.30, 0.00),  // 4 timpani soft (cartwheel)
    (0.045, 2.2, 2.6, 0.25, 0.01),  // 5 timpani general felt
    (0.040, 1.4, 2.3, 0.15, 0.03),  // 6 timpani hard felt
    (0.035, 0.45, 1.8, 0.08, 0.06), // 7 timpani wood
    (0.018, 0.20, 1.5, 0.05, 0.04), // 8 stick tip
    (0.030, 0.30, 1.5, 0.05, 0.04), // 9 stick shoulder
    (0.0008, 0.15, 1.5, 0.05, 0.0), // 10 one brush wire
    (0.100, 2.0, 2.5, 0.20, 0.04),  // 11 kick beater, felt
    (0.100, 0.5, 2.0, 0.10, 0.06),  // 12 kick beater, plastic
    (0.200, 7.0, 2.8, 0.30, 0.00),  // 13 concert bass drum mallet (lambswool)
    (0.120, 2.0, 2.4, 0.20, 0.03),  // 14 marching bass drum mallet (hard felt)
    (0.022, 0.25, 1.6, 0.05, 0.03), // 15 stick butt on the rim (cross-stick)
    (0.060, 0.3, 1.5, 0.05, 0.0),   // 16 the hi-hat's lower cymbal (foot)
    (0.100, 0.3, 1.8, 0.08, 0.08),  // 17 kick beater, wood
    (0.250, 8.0, 2.6, 0.30, 0.00),  // 18 a hand
    (0.012, 0.25, 1.6, 0.05, 0.50), // 19 a mallet's shaft (rattan)
    (0.018, 0.17, 1.5, 0.05, 0.05), // 20 a hard plastic ball
    (0.022, 0.06, 1.5, 0.02, 0.03), // 21 a brass ball
];
const BRUSH_WIRE: usize = 10;
const SHAFT: usize = 19;
/// Where a shaft click lands: the bar's first mode's node (0.224 of its length).
const SHAFT_AT: f64 = 0.224;

/// The sketch's number for what strikes.
fn kind(m: Mallet) -> usize {
    match m {
        Mallet::SoftYarn => 0,
        Mallet::MediumYarn => 1,
        Mallet::HardYarn => 2,
        Mallet::Rubber => 3,
        Mallet::TimpaniSoft => 4,
        Mallet::TimpaniGeneral => 5,
        Mallet::TimpaniHard => 6,
        Mallet::TimpaniWood => 7,
        Mallet::Stick => 8,
        Mallet::Brush => BRUSH_WIRE,
        Mallet::KickFelt => 11,
        Mallet::KickPlastic => 12,
        Mallet::ConcertBass => 13,
        Mallet::MarchingBass => 14,
        Mallet::KickWood => 17,
        Mallet::Hand => 18,
        Mallet::Plastic => 20,
        Mallet::Brass => 21,
    }
}

fn hit(kind: usize, tmul: f64) -> Hit {
    let (m, tc, a, lam, click) = MALLETS[kind];
    let v = 2.0;
    let dm = tc * tmul * 1e-3 * v / 3.0;
    let k = (a + 1.0) * m * v * v / (2.0 * dmath::pow(dm, a + 1.0));
    // the yarn mallets' rubber core (0.2 ms on its own), under yarn that a 2.6 m/s stroke presses through
    let (dcore, kcore) = if kind <= 2 {
        let dc = tc * tmul * 1e-3 * 2.6 / 3.0;
        let d2 = 0.2e-3 * v / 3.0;
        (dc, 2.5 * m * v * v / (2.0 * dmath::pow(d2, 2.5)))
    } else {
        (0.0, 0.0)
    };
    // felt presses in unevenly (a harder felt is rougher for its short contact)
    let rough = match kind {
        4..=6 => 0.35,
        11 | 13 | 14 => 0.25,
        _ => 0.0,
    } / (tc * tmul).max(0.3);
    Hit {
        m,
        k,
        a,
        lam,
        click,
        dcore,
        kcore,
        rough,
    }
}

#[derive(Clone, Debug)]
struct Stroke {
    t: f64,
    v: f64,
    pos: f64,
    ang: f64,
    mal: Hit,
}

#[derive(Clone, Debug)]
struct Damp {
    t: f64,
    ramp: f64,
    t60: f64,
}

/// A bow drawn on the body at `pos` from `t0` to `t1`: its speed (m/s) and its weight (N).
#[derive(Clone, Debug)]
struct Bow {
    t0: f64,
    t1: f64,
    pos: f64,
    speed: f64,
    weight: f64,
}

/// How mode `md` moves at `pos` along the bar (`ang` how far off its centre line, for the twist): how a force there
/// drives it, and how far it moves there.
fn shape_of(md: &Mode, pos: f64, ang: f64) -> (f64, f64) {
    match md.shape {
        Shape::Beam(n) => {
            let v = beam(n, pos);
            (v, v)
        }
        Shape::Torsion(n) => {
            let v = ang * dmath::cos(n as f64 * PI * pos) * 2f64.sqrt() * 1.5;
            (v, v)
        }
        Shape::Case => (1.0, 1.0),
    }
}

struct Active {
    y: f64,
    v: f64,
    mal: Hit,
    drive: Vec<f64>,
    disp: Vec<f64>,
    prev_d: f64,
    started: bool,
    out_steps: usize,
    f: f64,
    elapsed: usize,
}

/// What a note's render is asked: its strokes, damps, a bow.
#[derive(Default)]
struct Asks {
    strokes: Vec<Stroke>,
    damps: Vec<Damp>,
    bow: Option<Bow>,
}

/// One note: the body's modes from rest, struck by the strokes, damped by the damps, for `len` seconds or until it
/// has died away, at `fs`, worked out only as far as a note kept to `keep` samples needs. Returns the left and right
/// as the sketch has them.
#[allow(clippy::too_many_lines)]
fn render(body: &Body, asks: &Asks, len: f64, keep: usize, rng: &mut Rng, fs: f64) -> (Vec<f64>, Vec<f64>) {
    let strokes = &asks.strokes;
    let damps = &asks.damps;
    let h = 1.0 / fs;
    let hs = h / OSC as f64;
    // the note is kept to `keep` samples (cut there if it rings on): past the cut and the longest fade its end can
    // have, nothing reaches what is kept, so it is not worked out (TARGET DUMMY's knock keeps 0.3 s of a bar that
    // rings for seconds)
    let n_all = (len * fs) as usize;
    let n = n_all.min(keep.saturating_add((0.6 * fs) as usize + 1));
    let modes = &body.modes;
    let nm = modes.len();
    let w0: Vec<f64> = modes.iter().map(|m| 2.0 * PI * m.f).collect();
    let sig0: Vec<f64> = modes.iter().map(|m| 6.91 / m.t60.max(1e-4)).collect();
    let mut z = vec![C::default(); nm];
    let mut p = vec![C::default(); nm];
    let mut c = vec![C::default(); nm];
    let mut ps = vec![C::default(); nm];
    let mut cs = vec![C::default(); nm];
    let mut force = vec![0.0; nm];
    let (gl, gr) = {
        let a = (body.pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
        (dmath::cos(a), dmath::sin(a))
    };
    let ol: Vec<f64> = modes
        .iter()
        .map(|m| m.out * gl * (1.0 + body.width * m.spread).max(0.0))
        .collect();
    let or: Vec<f64> = modes
        .iter()
        .map(|m| m.out * gr * (1.0 - body.width * m.spread).max(0.0))
        .collect();
    let inv_mass: Vec<f64> = modes.iter().map(|m| 1.0 / m.mass).collect();
    let mode_out: Vec<f64> = modes.iter().map(|m| m.out).collect();
    // the tubes (the marimba's resonators), driven by the bar
    let nt = body.tubes.len();
    let mut zt = vec![C::default(); nt];
    let mut pt = vec![C::default(); nt];
    let mut ct = vec![C::default(); nt];
    for (i, tb) in body.tubes.iter().enumerate() {
        let s = C::new(-6.91 / tb.t60, 2.0 * PI * tb.f);
        pt[i] = s.exp_of(h);
        ct[i] = C::new(pt[i].re - 1.0, pt[i].im).div(s);
    }
    // how hard the bar drives each tube and how loud each comes out on either side (worked out once)
    let tube_in: Vec<f64> = body.tubes.iter().map(|tb| tb.gain * 6.91 / tb.t60).collect();
    let tube_l: Vec<f64> = body.tubes.iter().map(|tb| tb.out * gl).collect();
    let tube_r: Vec<f64> = body.tubes.iter().map(|tb| tb.out * gr).collect();
    // a bow: how each mode moves at its point, and how much the bow's own force moves it there in a step
    let bow_shape: Vec<f64> = asks
        .bow
        .as_ref()
        .map_or_else(Vec::new, |b| modes.iter().map(|m| shape_of(m, b.pos, 0.0).0).collect());
    let mut out_l = vec![0.0; n];
    let mut out_r = vec![0.0; n];
    let mut active: Vec<Active> = vec![];
    let mut si = 0;
    let blk = 32;
    let mut click_lp = 0.0;
    let click_a = (2.0 * PI * 800.0 * h).min(1.0);
    let mut felt_lp = 0.0;
    // the knock's band-pass (a state-variable filter), its envelope, and a gentle top (two one-pole low-passes), so
    // the knock is wood, not hiss
    let (mut kn_lo, mut kn_bp, mut kn_env) = (0.0f64, 0.0f64, 0.0f64);
    let kn_g = if body.knock_f > 0.0 {
        2.0 * dmath::sin(PI * (body.knock_f / fs).min(0.2))
    } else {
        0.0
    };
    let kn_q = 1.0 / KNOCK_Q;
    let kn_rel = dmath::exp(-1.0 / (KNOCK_RELEASE * fs));
    let kn_lp = 1.0 - dmath::exp(-2.0 * PI * body.knock_lp / fs);
    let (mut kn_a, mut kn_b) = (0.0f64, 0.0f64);
    // the knock's strongest so far
    let mut kn_top = 0.0f64;
    let mut peak_out = 0.0f64;
    let mut quiet = 0usize;
    let last_event = strokes.iter().map(|s| s.t).fold(0.0, f64::max);
    let bow_end = asks.bow.iter().map(|b| b.t1 + 0.1).fold(0.0, f64::max);
    let mut extra_t = vec![0.0; nm];
    // the losses the coefficients were last worked out for (none yet)
    let mut steps_for = vec![f64::NAN; nm];
    let mut bow_y = 0.0;
    let mut end = n;
    let mut died = false;
    for i in 0..n {
        let t = i as f64 * h;
        if i % blk == 0 {
            // the block's losses (dampers)
            extra_t.fill(0.0);
            for d in damps {
                if t >= d.t {
                    let r = smooth((t - d.t) / d.ramp.max(1e-3));
                    if r <= 0.0 {
                        continue;
                    }
                    let target = 6.91 / d.t60;
                    for k in 0..nm {
                        let ex = (target - sig0[k]).max(0.0) * r;
                        if ex > extra_t[k] {
                            extra_t[k] = ex;
                        }
                    }
                }
            }
            // the steps' coefficients, worked out again only when the losses changed (the same numbers give the
            // same coefficients: a long ring with no damper takes them once)
            if extra_t != steps_for {
                for k in 0..nm {
                    let sg = sig0[k] + extra_t[k];
                    let s = C::new(-sg, w0[k]);
                    p[k] = s.exp_of(h);
                    c[k] = C::new(p[k].re - 1.0, p[k].im).div(s);
                    ps[k] = s.exp_of(hs);
                    cs[k] = C::new(ps[k].re - 1.0, ps[k].im).div(s);
                }
                steps_for.clone_from(&extra_t);
            }
        }
        // strokes due
        while si < strokes.len() && strokes[si].t <= t {
            let s = &strokes[si];
            let mut drive = vec![0.0; nm];
            let mut disp = vec![0.0; nm];
            for k in 0..nm {
                let (dv, dp) = shape_of(&modes[k], s.pos, s.ang);
                drive[k] = dv;
                disp[k] = dp;
            }
            let mut u = 0.0;
            for k in 0..nm {
                u += disp[k] * z[k].im / w0[k];
            }
            active.push(Active {
                y: u,
                v: s.v,
                mal: s.mal,
                drive,
                disp,
                prev_d: 0.0,
                started: false,
                out_steps: 0,
                f: 0.0,
                elapsed: 0,
            });
            si += 1;
        }
        // a force that is not a contact: the bow (with no bow it stays none)
        // the bow: its hair sticks to the body or slips over it (a friction curve), its force where it lies
        if let Some(b) = &asks.bow {
            force.fill(0.0);
            let on = smooth((t - b.t0) / 0.08) * (1.0 - smooth((t - b.t1) / 0.06));
            if on > 0.0 {
                // the body's speed under the bow after a free step, and how much a newton moves it there
                let (mut v_free, mut y) = (0.0, 0.0);
                for k in 0..nm {
                    let s = bow_shape[k];
                    if s != 0.0 {
                        v_free += s * p[k].mul(z[k]).re;
                        y += s * s * c[k].re * inv_mass[k];
                    }
                }
                let weight = b.weight * on;
                let f = bow_force(b.speed * on.sqrt(), v_free, y, weight, &mut bow_y, rng);
                for k in 0..nm {
                    force[k] += bow_shape[k] * f;
                }
            }
        }
        // step the modes: with contacts, in sub-steps
        let mut fclick = 0.0;
        let mut fsum = 0.0;
        // the sound: the modes as heard on either side, and what they give the tubes
        let (mut l, mut r, mut src_all) = (0.0, 0.0, 0.0);
        let free = active.is_empty() && asks.bow.is_none();
        if free {
            // a free ring: each mode stepped and heard in one go
            let heard = ol.iter().zip(&or).zip(&mode_out);
            for (k, ((zk, pk), ((olk, ork), mo))) in z.iter_mut().zip(&p).zip(heard).enumerate() {
                *zk = pk.mul(*zk);
                l += olk * zk.re;
                r += ork * zk.re;
                if k < 6 {
                    src_all += zk.re * mo;
                }
            }
        } else if active.is_empty() {
            for k in 0..nm {
                if force[k] != 0.0 {
                    z[k] = p[k].mul(z[k]).add(c[k].scale(force[k] * inv_mass[k]));
                } else {
                    z[k] = p[k].mul(z[k]);
                }
            }
        } else {
            let mut felt = 0.0;
            if active.iter().any(|a| a.mal.rough > 0.0) {
                felt_lp += (2.0 * PI * 4000.0 * h).min(1.0) * (rng.gauss() - felt_lp);
                felt = felt_lp / 0.6;
            }
            for _ in 0..OSC {
                for a in &mut active {
                    let mut u = 0.0;
                    for k in 0..nm {
                        if a.disp[k] != 0.0 {
                            u += a.disp[k] * z[k].im / w0[k];
                        }
                    }
                    let d = a.y - u;
                    let mut f = 0.0;
                    if d > 0.0 {
                        let dd = (d - a.prev_d) / hs;
                        f = (a.mal.k * dmath::pow(d, a.mal.a) * (1.0 + a.mal.lam * dd)).max(0.0);
                        if a.mal.dcore > 0.0 && d > a.mal.dcore {
                            f += a.mal.kcore * dmath::pow(d - a.mal.dcore, 1.5);
                        }
                        if a.mal.rough > 0.0 {
                            f *= (1.0 + a.mal.rough * felt).max(0.0);
                        }
                        a.started = true;
                    }
                    a.prev_d = d.max(0.0);
                    a.f = f;
                }
                for k in 0..nm {
                    let mut fk = force[k];
                    for a in &active {
                        fk += a.drive[k] * a.f;
                    }
                    z[k] = ps[k].mul(z[k]).add(cs[k].scale(fk * inv_mass[k]));
                }
                for a in &mut active {
                    a.v -= a.f / a.mal.m * hs;
                    a.y += a.v * hs;
                    a.elapsed += 1;
                    if a.started && a.f == 0.0 {
                        a.out_steps += 1;
                    } else if a.f > 0.0 {
                        a.out_steps = 0;
                    }
                    fclick += a.f * a.mal.click / OSC as f64;
                    fsum += a.f / OSC as f64;
                }
            }
            // a stroke is over once its mallet has left the surface and is on its way back; a heavy beater still
            // moving in after a first, short touch (a light head gives way under it) meets the head again
            let most = (0.03 * fs) as usize * OSC;
            active.retain(|a| (a.out_steps < 40 * OSC || a.v > 0.0) && a.elapsed < most);
        }
        if !free {
            for k in 0..nm {
                l += ol[k] * z[k].re;
                r += or[k] * z[k].re;
                if k < 6 {
                    src_all += z[k].re * mode_out[k];
                }
            }
        }
        if nt > 0 {
            let src0 = z[0].re;
            for (ti, tb) in body.tubes.iter().enumerate() {
                let src = if tb.from_all { src_all } else { src0 };
                zt[ti] = pt[ti].mul(zt[ti]).add(ct[ti].scale(tube_in[ti] * src));
                l += tube_l[ti] * zt[ti].re;
                r += tube_r[ti] * zt[ti].re;
            }
        }
        // the mallet's own knock (its push, high-passed)
        click_lp += click_a * (fclick - click_lp);
        let ck = (fclick - click_lp) * 1e-3;
        l += ck * gl;
        r += ck * gr;
        // the knock is let go once it has fallen KNOCK_GONE under its strongest with no stroke touching or to come
        // (and no bow drawing on the noise): from then on it adds nothing a sample can hold
        if body.knock > 0.0
            && !(fsum == 0.0
                && si >= strokes.len()
                && active.is_empty()
                && asks.bow.is_none()
                && kn_env <= kn_top * KNOCK_GONE)
        {
            // the knock: the contact force's envelope (a few ms of ring past the contact) times band-passed noise
            kn_env = if fsum > kn_env { fsum } else { kn_env * kn_rel };
            if kn_env > kn_top {
                kn_top = kn_env;
            }
            let wn = rng.gauss();
            let hp = wn - kn_lo - kn_q * kn_bp;
            kn_bp += kn_g * hp;
            kn_lo += kn_g * kn_bp;
            kn_a += kn_lp * (kn_bp - kn_a);
            kn_b += kn_lp * (kn_a - kn_b);
            let k = body.knock * kn_env * kn_b * 1e-3;
            l += k * gl;
            r += k * gr;
        }
        out_l[i] = l * body.gain;
        out_r[i] = r * body.gain;
        let a = l.abs() + r.abs();
        if a > peak_out {
            peak_out = a;
        }
        if t > last_event + 0.05 && t > bow_end {
            if a < peak_out * body.floor {
                quiet += 1;
            } else {
                quiet = 0;
            }
            if quiet > (0.25 * fs) as usize {
                end = i + 1;
                died = true;
                break;
            }
        }
    }
    out_l.truncate(end);
    out_r.truncate(end);
    if !died && n < n_all {
        // stopped short of its end: the cut that follows fades it
        return (out_l, out_r);
    }
    let nl = out_l.len();
    let nf = ((nl as f64 * 0.12) as usize)
        .clamp((0.05 * fs) as usize, (0.6 * fs) as usize)
        .min(nl);
    for j in 0..nf {
        let g = 0.5 - 0.5 * dmath::cos(PI * j as f64 / nf as f64);
        out_l[nl - 1 - j] *= g;
        out_r[nl - 1 - j] *= g;
    }
    (out_l, out_r)
}

/// The bow's friction on the body: stuck (the hair carries the body at its own speed) while the force that takes is
/// under the static friction, else slipping on the friction curve (falling from 0.8 at rest to 0.35 at speed, over
/// 0.1 m/s). `v_free` is the body's speed under the bow after a free step, `y` how far a newton moves it. A hair of
/// rosin noise on the weight.
fn bow_force(speed: f64, v_free: f64, y: f64, weight: f64, rosin: &mut f64, rng: &mut Rng) -> f64 {
    if y <= 0.0 || weight <= 0.0 {
        return 0.0;
    }
    *rosin += 0.05 * (rng.gauss() - *rosin);
    let fn_ = weight * (1.0 + 0.1 * *rosin).max(0.0);
    let d = speed - v_free;
    let stick = d / y;
    if stick.abs() <= MU_S * fn_ {
        return stick;
    }
    // slipping: dv = d - y F, F = sign(dv) fn (mu_d + (mu_s - mu_d) v0 / (v0 + |dv|)), dv the same sign as d
    let sg = d.signum();
    let a = d.abs() - y * fn_ * MU_D;
    let b = y * fn_ * (MU_S - MU_D);
    let q = (V0 - a) * (V0 - a) + 4.0 * V0 * (a - b);
    let dv = if q >= 0.0 {
        (0.5 * (a - V0 + q.sqrt())).max(0.0)
    } else {
        0.0
    };
    sg * fn_ * (MU_D + (MU_S - MU_D) * V0 / (V0 + dv))
}

// ------------------------------------------------------------------------------------------------ the bodies

/// A marimba bar of note `midi` with its tube.
fn marimba(p: &BarParts, midi: f64, rng: &mut Rng) -> Body {
    let f1 = hz(midi) * cents(rng.gauss() * 0.7);
    // a high bar's second (and fourth) mode quieter, a low bar's third louder, as a real marimba measures
    let roll = if f1 > p.roll_hz {
        dmath::pow(p.roll_hz / f1, p.roll)
    } else {
        1.0
    };
    let lift = if f1 < p.lift_hz {
        dmath::pow(p.lift_hz / f1.max(LIFT_FLOOR), p.lift)
    } else {
        1.0
    };
    let t60 = |f: f64| (p.t60 * dmath::pow(262.0 / f, p.t60_exp)).min(p.t60_max);
    let mass = p.mass * dmath::pow(2.0, -(midi - 36.0) / 30.0);
    let tuned3 = midi < p.tune3_top;
    let r2 = 4.0 * cents(rng.gauss() * p.tune_err2) * if midi > 84.0 { 0.99 - 0.002 * (midi - 84.0) } else { 1.0 };
    let r3 = if tuned3 {
        10.0 * cents(rng.gauss() * p.tune_err3)
    } else {
        9.2 + rng.uni() * 0.5
    };
    let r4 = 17.0 + rng.uni() * 2.5;
    let mut modes = vec![];
    for (n, r, o) in [
        (1, 1.0, p.out[0]),
        (2, r2, p.out[1] * roll),
        (3, r3, p.out[2] * lift),
        (4, r4, p.out[3] * roll),
    ] {
        let f = f1 * r;
        if f > 15000.0 {
            continue;
        }
        let mut tt = t60(f);
        if n == 1 {
            tt *= p.tube_drain;
        } else {
            // the wood's losses: each higher mode dies faster than the fundamental's rule gives
            tt *= dmath::pow(r, -p.losses);
        }
        modes.push(Mode {
            f,
            t60: tt,
            shape: Shape::Beam(n),
            out: o * dmath::pow(f / 1000.0, p.tilt),
            spread: 0.0,
            mass,
        });
    }
    let rt = 2.55 + rng.uni() * 0.9;
    for (n, r) in [(1usize, rt), (2usize, rt * (2.0 + 0.1 * rng.uni()))] {
        let f = f1 * r;
        if f > 15000.0 {
            continue;
        }
        modes.push(Mode {
            f,
            t60: t60(f) * 0.7 * dmath::pow(f / f1, -p.losses),
            shape: Shape::Torsion(n),
            out: p.tors * dmath::pow(f / 1000.0, p.tilt),
            spread: 0.0,
            mass,
        });
    }
    let q = p.tube_q;
    let ft = f1 * (1.0 + 0.006 * rng.sym());
    let mut tubes = vec![Tube {
        f: ft,
        t60: 6.91 * q / (PI * ft),
        gain: p.tube_gain,
        from_all: false,
        out: 1.0,
    }];
    let f3 = ft * 2.97;
    if f3 < 15000.0 {
        tubes.push(Tube {
            f: f3,
            t60: 6.91 * q * 1.3 / (PI * f3),
            gain: p.tube_gain * 0.25,
            from_all: true,
            out: 1.0,
        });
    }
    Body {
        modes,
        tubes,
        // the sketch's pan by pitch is the voice's tilt here: centred
        pan: 0.0,
        width: 0.0,
        max_len: (t60(f1) * 1.6 + 0.3).min(8.0),
        gain: p.gain,
        floor: 3e-5,
        knock: p.knock * knock_of(f1),
        knock_f: (f1 * p.knock_x).clamp(p.knock_lo, KNOCK_TOP),
        knock_lp: p.knock_lp,
    }
}

/// A glockenspiel's steel bar of note `midi` (its parts `s`) on its case: four bending ways, two twisting ways (none
/// of them tuned to the note), and the case's two, knocked through the bar.
fn steel(p: &BarParts, s: &Steel, midi: f64, rng: &mut Rng) -> Body {
    let f1 = hz(midi) * cents(rng.gauss() * 0.7);
    let ring = (p.t60 * dmath::pow(262.0 / f1, p.t60_exp)).min(p.t60_max);
    let mass = p.mass * dmath::pow(2.0, -(midi - 36.0) / 30.0);
    // how thick the bar is for its length, against F5's
    let stout = dmath::pow(2.0, (midi - 77.0) / 24.0);
    let mode = |f: f64, t60: f64, shape: Shape, out: f64, mass: f64| Mode {
        f,
        t60,
        shape,
        out,
        spread: 0.0,
        mass,
    };
    let mut modes = vec![];
    for n in 1..=4usize {
        let tuned = s.ratios[n - 1] * (1.0 - s.thick[n - 1] * stout * stout).max(0.7);
        let f = f1 * tuned * if n > 1 { cents(rng.gauss() * p.tune_err2) } else { 1.0 };
        let (share, soft) = if n == 1 {
            (1.0, 1.0)
        } else {
            (s.upper[n - 2], dmath::pow((p.roll_hz / f).min(1.0), p.roll))
        };
        modes.push(mode(f, ring * share, Shape::Beam(n), p.out[n - 1] * soft, mass));
    }
    for n in 1..=2usize {
        let f = f1 * s.tors / stout * n as f64 * cents(rng.gauss() * 20.0);
        modes.push(mode(f, ring * s.upper[1], Shape::Torsion(n), p.tors, mass));
    }
    for (up, share) in [(1.0, 1.0), (1.9, 0.6)] {
        let out = s.case_out * share;
        modes.push(mode(s.case_f * up, s.case_t60 * share, Shape::Case, out, s.case_m));
    }
    modes.retain(|m| m.f <= 15000.0);
    Body {
        modes,
        tubes: vec![],
        pan: 0.0,
        width: 0.0,
        max_len: (ring * 1.6 + 0.3).min(8.0),
        gain: p.gain,
        floor: 3e-5,
        knock: 0.0,
        knock_f: p.knock_lo,
        knock_lp: p.knock_lp,
    }
}

/// The knock's level on a bar sounding `f1` ([`KNOCK_CURVE`]).
fn knock_of(f1: f64) -> f64 {
    let l = dmath::ln(f1) / dmath::ln(2.0);
    let pts = KNOCK_CURVE;
    let mut k = if l <= pts[0].0 { pts[0].1 } else { 0.0 };
    for w in pts.windows(2) {
        if l > w[0].0 && l <= w[1].0 {
            k = w[0].1 + (w[1].1 - w[0].1) * (l - w[0].0) / (w[1].0 - w[0].0);
        }
    }
    k
}

// ------------------------------------------------------------------------------------------------ the players

/// A swell over the note's strokes, from its `from` to its `to` over its `over` seconds.
fn swell_at(play: &Play, t: f64) -> f64 {
    match play.swell {
        Some(s) => s.from + (s.to - s.from) * smooth(t / s.over.max(1e-3)),
        None => 1.0,
    }
}

/// The strokes of a roll held for `dur`: alternating hands at `rate` a second, a hair uneven.
#[allow(clippy::too_many_arguments)]
fn roll_strokes(
    play: &Play,
    rate: f64,
    v0: f64,
    pos: f64,
    mal: Hit,
    mal2: Hit,
    rng: &mut Rng,
    spot: f64,
) -> Vec<Stroke> {
    let k = ((play.dur * rate).round() as usize).max(2);
    let mut out = Vec::with_capacity(k);
    for i in 0..k {
        let hand = i % 2;
        let t = i as f64 / rate + if hand == 1 { 0.006 } else { 0.0 } + 0.004 * rng.sym();
        let sw = swell_at(play, t);
        let v = v0 * sw * (if hand == 1 { 0.92 } else { 1.0 }) * (1.0 + 0.06 * rng.sym());
        out.push(Stroke {
            t: t.max(0.0),
            v,
            pos: (pos + if hand == 1 { spot } else { 0.0 } + 0.015 * rng.sym()).clamp(0.02, 0.98),
            ang: if hand == 1 { 0.35 } else { -0.1 },
            mal: if hand == 1 { mal2 } else { mal },
        });
    }
    out
}

/// A note's strength: a number, else nothing.
fn strength(x: f64) -> f64 {
    if x.is_finite() { x } else { 0.0 }
}

/// The marimba's stroke: the sketch's `play_marimba`, and the new shaft click and bowed bar (worked out as far as a
/// note kept to `keep` samples needs).
fn bar_note(p: &BarParts, play: &Play, variant: u64, keep: usize, fs: f64) -> Vec<f64> {
    let midi = play.midi;
    // the bar is the same bar every time (its tuning drawn from its note); the stroke differs every time (its
    // strength, spot, hand and knock drawn from the stroke's number, its note and its strength)
    let sixteenths = (midi * 16.0).round() as u64;
    let stroke = variant.wrapping_mul(7919)
        ^ sixteenths.wrapping_mul(131)
        ^ ((strength(play.vel) * 1000.0).round() as u64).wrapping_mul(17);
    let mut rng = Rng::new(seed(stroke));
    let rng = &mut rng;
    let mut own = Rng::new(seed(sixteenths.wrapping_add(10_000)));
    let body = match &p.steel {
        Some(s) => steel(p, s, midi, &mut own),
        None => marimba(p, midi, &mut own),
    };
    let vel = strength(play.vel);
    let acc = strength(play.accent);
    let v0 = p.vmax * vel * (1.0 + 0.4 * acc) * (1.0 + p.vel_jit * rng.sym());
    // graduated mallets, as marimbists choose them: the yarn meets a lower bar for longer, a higher one shorter
    let reg = dmath::pow(262.0 / hz(midi), p.grade).clamp(0.45, 1.6);
    let asked = play.mallet.map(kind);
    // the two hands' mallets a little unlike (one a touch harder), taking turns
    let hand = p.hands[(variant.wrapping_add(midi.round() as u64) % 2) as usize];
    let mal = hit(asked.unwrap_or_else(|| kind(p.mallet)), p.mallet_t * reg * hand);
    let mal2 = match asked {
        Some(_) => mal,
        None => hit(kind(p.mallet_hi), p.mallet_t * reg),
    };
    let mut pos = p.pos + p.pos_jit * rng.sym();
    let mut yoff = p.yoff * (0.5 + rng.uni()) * if rng.uni() < 0.5 { -1.0 } else { 1.0 };
    let tech = play.technique;
    if let Some(at) = play.position.filter(|x| x.is_finite()) {
        // 0 the bar's middle (the sketch's "centre"), 1 near its end (its "edge"), the usual spot between
        let at = at.clamp(0.0, 1.0);
        let usual = (0.5 - p.pos) / (0.5 - p.edge_pos);
        pos = if at <= 0.0 {
            0.5
        } else if at >= 1.0 {
            p.edge_pos
        } else {
            0.5 + (p.edge_pos - 0.5) * at
        } + 0.01 * rng.sym();
        yoff *= if at <= usual {
            0.3 + 0.7 * at / usual
        } else {
            1.0 + 0.5 * (at - usual) / (1.0 - usual)
        };
    }
    let mut asks = Asks::default();
    match tech {
        Technique::Roll => {
            let rate = p.roll_lo + (p.roll_hi - p.roll_lo) * ((midi - 36.0) / 60.0).clamp(0.0, 1.0);
            asks.strokes = roll_strokes(play, rate, v0, pos, mal, mal2, rng, 0.04);
            for s in &mut asks.strokes {
                s.ang = yoff * if s.ang > 0.0 { -1.0 } else { 1.0 };
            }
        }
        Technique::Bowed => {
            // a bass bow drawn on the bar's end, pressed as hard as the bar needs to speak (a few times the weight at
            // which the hair's grip feeds the fundamental more than it loses), drawn faster for a louder note
            let speed = BOW_SPEED * (0.3 + 0.7 * vel);
            let weight = body.modes.first().map_or(0.0, |m1| {
                let at = beam(1, BOW_AT);
                let meff = m1.mass / (at * at);
                let need =
                    2.0 * 6.91 / m1.t60.min(BOW_RING) * meff * (V0 + speed) * (V0 + speed) / ((MU_S - MU_D) * V0);
                BOW_PRESS * need * (1.0 + 0.4 * acc)
            });
            asks.bow = Some(Bow {
                t0: 0.0,
                t1: play.dur.max(0.1),
                pos: BOW_AT,
                speed,
                weight,
            });
        }
        Technique::Shaft => {
            // the mallet's rattan shaft on the bar's edge, where the fundamental does not move (its node): a light,
            // hard, dry click with the bar's higher modes in it
            asks.strokes.push(Stroke {
                t: 0.0,
                v: v0 * 0.6,
                pos: SHAFT_AT,
                ang: yoff * 1.5,
                mal: hit(SHAFT, 1.0),
            });
        }
        _ => {
            asks.strokes.push(Stroke {
                t: 0.0,
                v: v0,
                pos,
                ang: yoff,
                mal,
            });
            if tech == Technique::DeadStroke {
                // the mallet stays pressed on the bar
                asks.damps.push(Damp {
                    t: 0.004,
                    ramp: 0.01,
                    t60: p.dead_t60,
                });
            }
        }
    }
    match &p.steel {
        // a cloth laid on a glockenspiel's bars, from the stroke on
        Some(_) if play.mute == Mute::Muted => asks.damps.push(Damp {
            t: 0.0,
            ramp: 0.01,
            t60: CLOTH_T60,
        }),
        steel => {
            if let Some(at) = stop_at(play) {
                asks.damps.push(Damp {
                    t: at,
                    ramp: 0.02,
                    t60: steel.map_or(0.08, |s| s.damp),
                });
            }
        }
    }
    // a glockenspiel's damper pedal, coming up under the ringing bar
    if let (Some(_), Some(at)) = (&p.steel, play.pedals.lift.filter(|x| x.is_finite())) {
        asks.damps.push(Damp {
            t: at.max(0.0),
            ramp: 0.05,
            t60: PEDAL_T60,
        });
    }
    let last = asks
        .strokes
        .iter()
        .map(|s| s.t)
        .fold(0.0, f64::max)
        .max(asks.bow.as_ref().map_or(0.0, |b| b.t1));
    let (l, r) = render(&body, &asks, last + body.max_len, keep, rng, fs);
    let mut x: Vec<f64> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
    if p.steel.is_some() {
        wave(&mut x, play, fs);
    }
    x
}

/// The ring time under a cloth on a glockenspiel's bars, and under its damper pedal's felt, s.
const CLOTH_T60: f64 = 0.3;
const PEDAL_T60: f64 = 0.25;

/// A hand waved over a glockenspiel's ringing bar, the vibrato it has: the loudness comes and goes, the pitch stays
/// (a vibrato of `cents` dips it by a fortieth of that, by half at most).
fn wave(x: &mut [f64], play: &Play, fs: f64) {
    let Some(v) = play.vibrato.filter(|v| v.cents > 0.0 && v.hz > 0.0 && v.hz.is_finite()) else {
        return;
    };
    let deep = (v.cents / 40.0).min(0.5);
    let wait = if v.wait.is_finite() { v.wait.max(0.0) } else { 0.0 };
    for (i, s) in x.iter_mut().enumerate().skip((wait * fs) as usize) {
        let t = i as f64 / fs - wait;
        *s *= 1.0 - deep * smooth(t / 0.3) * (0.5 - 0.5 * dmath::cos(2.0 * PI * v.hz * t));
    }
}

/// The bowed bar: where the bow lies (the bar's end), its speed at full strength (m/s), and how many times the
/// weight at which the bar starts to sing the player presses (new, never in a round).
const BOW_AT: f64 = 0.02;
const BOW_SPEED: f64 = 0.15;
const BOW_PRESS: f64 = 3.0;
/// The player presses at least as hard as a bar ringing this long (s) would need: at a long-ringing bar's own
/// threshold it would take seconds to speak.
const BOW_RING: f64 = 1.0;
/// The hair's friction on the bar: static, sliding, and the speed over which it falls from one to the other (m/s).
const MU_S: f64 = 0.8;
const MU_D: f64 = 0.35;
const V0: f64 = 0.1;

/// When a hand (or the mallet) stops the note: at the end of `dur` damped or choked, at once clipped.
fn stop_at(play: &Play) -> Option<f64> {
    let dur = if play.dur.is_finite() { play.dur } else { 0.0 };
    match play.mute {
        Mute::Muted | Mute::Choked => Some(dur.max(0.02)),
        Mute::Clipped => Some(0.02),
        _ => None,
    }
}

/// The note `play` on the struck instrument `p`: `len` samples at sample rate `fs`, as repeat `variant` (each the
/// sketch's note of that number in a riff), mono.
pub fn note(p: &StruckParts, play: &Play, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    if !(play.midi.is_finite() && play.dur.is_finite()) || len == 0 {
        return vec![0.0; len];
    }
    let mut x = match p {
        StruckParts::Bar(b) => bar_note(b, play, variant, len, fs),
    };
    if x.len() > len {
        // cut before it has died away: a short fade, so the cut does not click
        let nf = ((0.01 * fs) as usize).min(len);
        for j in 0..nf {
            x[len - 1 - j] *= 0.5 - 0.5 * dmath::cos(PI * (j as f64 + 0.5) / nf as f64);
        }
    }
    x.resize(len, 0.0);
    x
}

/// How long the note `play` on `p` rings, s, at most `longest`: its strokes, then its slowest mode's fall to the
/// sketch's end (90 dB under its peak) and a quarter second of quiet.
pub fn rings_for(p: &StruckParts, play: &Play, longest: f64) -> f64 {
    let dur = if play.dur.is_finite() { play.dur.max(0.0) } else { 0.0 };
    let held = match play.technique {
        Technique::Roll | Technique::PressRoll | Technique::OpenRoll | Technique::BrushSweep | Technique::Bowed => {
            dur + 0.1
        }
        Technique::Flam | Technique::Drag => 0.08,
        _ => 0.0,
    };
    let secs = match p {
        StruckParts::Bar(b) => {
            let f = if play.midi.is_finite() {
                hz(play.midi) * cents(-3.0)
            } else {
                1.0
            };
            let t60 = (b.t60 * dmath::pow(262.0 / f, b.t60_exp)).min(b.t60_max);
            held + (t60 * 1.6 + 0.3).min(8.0)
        }
    };
    secs.min(longest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::engine2::play::{Pedals, Swell, Vibrato};

    const FS: f64 = 48_000.0;

    /// The note as long as it rings.
    fn ring(p: &StruckParts, play: &Play, variant: u64, fs: f64) -> Vec<f64> {
        let n = (rings_for(p, play, 12.0) * fs) as usize;
        note(p, play, n, variant, fs)
    }

    fn seg(x: &[f64], a: f64, b: f64, fs: f64) -> &[f64] {
        let j = ((b * fs) as usize).min(x.len());
        &x[((a * fs) as usize).min(j)..j]
    }

    /// The level over `a..b` seconds, dB.
    fn db(x: &[f64], a: f64, b: f64, fs: f64) -> f64 {
        let s = seg(x, a, b, fs);
        let e = s.iter().map(|v| v * v).sum::<f64>() / s.len().max(1) as f64;
        10.0 * dmath::log10(e.max(1e-30))
    }

    /// How strong `f` is over `a..b` seconds (a Hann window's sum), dB.
    fn at(x: &[f64], f: f64, a: f64, b: f64, fs: f64) -> f64 {
        let s = seg(x, a, b, fs);
        let n = s.len() as f64;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in s.iter().enumerate() {
            let w = 0.5 - 0.5 * dmath::cos(2.0 * PI * i as f64 / n);
            let ph = 2.0 * PI * f * i as f64 / fs;
            re += v * w * dmath::cos(ph);
            im += v * w * dmath::sin(ph);
        }
        10.0 * dmath::log10(((re * re + im * im) / (n * n)).max(1e-30))
    }

    /// The strongest pitch within a quarter of `f` over `a..b` seconds, in cents from `f`.
    fn off(x: &[f64], f: f64, a: f64, b: f64, fs: f64) -> f64 {
        let mut best = (f64::MIN, 0.0);
        let mut c = -500.0;
        while c <= 390.0 {
            let e = at(x, f * cents(c), a, b, fs);
            if e > best.0 {
                best = (e, c);
            }
            c += 1.0;
        }
        best.1
    }

    fn natural(x: &[f64]) -> usize {
        x.iter().rposition(|v| *v != 0.0).map_or(0, |i| i + 1)
    }

    const STRIKERS: [Technique; 20] = [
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
        Technique::Shaft,
        Technique::Bowed,
    ];

    const MALLETS_ALL: [Mallet; 18] = [
        Mallet::SoftYarn,
        Mallet::MediumYarn,
        Mallet::HardYarn,
        Mallet::Rubber,
        Mallet::TimpaniSoft,
        Mallet::TimpaniGeneral,
        Mallet::TimpaniHard,
        Mallet::TimpaniWood,
        Mallet::Stick,
        Mallet::Brush,
        Mallet::KickFelt,
        Mallet::KickPlastic,
        Mallet::KickWood,
        Mallet::ConcertBass,
        Mallet::MarchingBass,
        Mallet::Hand,
        Mallet::Plastic,
        Mallet::Brass,
    ];

    #[test]
    fn a_bar_rings_in_tune_and_a_low_one_longer() {
        for m in [48.0, 72.0] {
            let x = ring(&StruckParts::MC, &Play::plain(m, 0.5, 0.7), 0, FS);
            let c = off(&x, hz(m), 0.05, 0.4, FS);
            assert!(c.abs() <= 3.0, "MIDI {m}: {c} cents");
        }
        let low = ring(&StruckParts::MC, &Play::plain(48.0, 0.5, 0.7), 0, FS);
        let high = ring(&StruckParts::MC, &Play::plain(72.0, 0.5, 0.7), 0, FS);
        let fall = |x: &[f64]| db(x, 0.05, 0.15, FS) - db(x, 0.55, 0.65, FS);
        assert!(
            fall(&low) + 6.0 < fall(&high),
            "low {} dB, high {} dB",
            fall(&low),
            fall(&high)
        );
    }

    #[test]
    fn the_bars_middle_leaves_out_the_second_mode_and_its_node_the_first() {
        let p = |at: f64| Play {
            position: Some(at),
            ..Play::plain(60.0, 0.5, 0.7)
        };
        let f = hz(60.0);
        let second = |x: &[f64]| top(x, f * 3.6, f * 4.4, 0.02, 0.3) - at(x, f, 0.02, 0.3, FS);
        let usual = ring(&StruckParts::MC, &Play::plain(60.0, 0.5, 0.7), 0, FS);
        let middle = ring(&StruckParts::MC, &p(0.0), 0, FS);
        assert!(
            second(&middle) + 15.0 < second(&usual),
            "{} vs {}",
            second(&middle),
            second(&usual)
        );
        let node = ring(&StruckParts::MC, &p(0.64), 0, FS);
        assert!(at(&node, f, 0.02, 0.3, FS) + 15.0 < at(&usual, f, 0.02, 0.3, FS));
    }

    /// The strongest of the pitches from `lo` to `hi` Hz (in steps of 5 cents) over `a..b` seconds, dB.
    fn top(x: &[f64], lo: f64, hi: f64, a: f64, b: f64) -> f64 {
        let mut f = lo;
        let mut best = f64::MIN;
        while f < hi {
            best = best.max(at(x, f, a, b, FS));
            f *= cents(5.0);
        }
        best
    }

    #[test]
    fn a_roll_holds_the_note_and_swells() {
        let roll = Play {
            technique: Technique::Roll,
            swell: Some(Swell {
                from: 0.5,
                to: 1.0,
                over: 1.5,
            }),
            ..Play::plain(72.0, 2.0, 0.6)
        };
        let x = ring(&StruckParts::MC, &roll, 0, FS);
        let one = ring(&StruckParts::MC, &Play::plain(72.0, 2.0, 0.6), 0, FS);
        assert!(db(&x, 1.6, 1.9, FS) > db(&one, 1.6, 1.9, FS) + 20.0);
        assert!(db(&x, 1.6, 1.9, FS) > db(&x, 0.1, 0.4, FS) + 2.0);
        // ten strokes a second up here, each heard: the bar rings on under them (Mc's ring), so a stroke now and then
        // meets the bar moving its way and barely lifts it, but most lift the level
        let mal = hit(1, 1.0);
        let strokes = roll_strokes(&roll, 10.0, 1.0, 0.42, mal, mal, &mut Rng::new(1), 0.04);
        let first = strokes.iter().filter(|s| s.t < 0.95).count();
        assert_eq!(first, 10, "{first} strokes in the first second");
        let e: Vec<f64> = (0..40)
            .map(|k| db(&x, 0.5 + k as f64 * 0.025, 0.5 + (k + 1) as f64 * 0.025, FS))
            .collect();
        let rises = e.windows(2).filter(|w| w[1] > w[0] + 1.0).count();
        assert!((5..=13).contains(&rises), "{rises} strokes heard in a second");
    }

    #[test]
    fn a_dead_stroke_a_choke_and_a_clip_stop_the_bar() {
        let usual = ring(&StruckParts::MC, &Play::plain(62.0, 0.4, 0.7), 0, FS);
        for (tech, mute, by) in [
            (Technique::DeadStroke, Mute::Open, 0.1),
            (Technique::Normal, Mute::Choked, 0.5),
            (Technique::Normal, Mute::Clipped, 0.1),
        ] {
            let p = Play {
                technique: tech,
                mute,
                ..Play::plain(62.0, 0.4, 0.7)
            };
            let x = ring(&StruckParts::MC, &p, 0, FS);
            assert!(
                db(&x, by, by + 0.1, FS) + 25.0 < db(&usual, by, by + 0.1, FS),
                "{tech:?} {mute:?}"
            );
            assert!(
                db(&x, 0.0, 0.01, FS) > db(&usual, 0.0, 0.01, FS) - 3.0,
                "{tech:?} {mute:?} is struck"
            );
        }
    }

    #[test]
    fn a_bowed_bar_sings_its_fundamental_and_a_shaft_click_leaves_it_out() {
        let bowed = Play {
            technique: Technique::Bowed,
            ..Play::plain(62.0, 2.0, 0.7)
        };
        let x = ring(&StruckParts::MC, &bowed, 0, FS);
        let f = hz(62.0);
        assert!((db(&x, 1.0, 1.2, FS) - db(&x, 1.7, 1.9, FS)).abs() < 1.0, "held");
        assert!(at(&x, f, 1.0, 1.9, FS) > top(&x, 3.6 * f, 4.4 * f, 1.0, 1.9) + 10.0);
        let struck = ring(&StruckParts::MC, &Play::plain(62.0, 0.5, 0.7), 0, FS);
        let level = db(&x, 1.0, 1.9, FS) - db(&struck, 0.0, 0.1, FS);
        assert!((-12.0..0.0).contains(&level), "bowed {level} dB under a stroke");
        let shaft = Play {
            technique: Technique::Shaft,
            ..Play::plain(62.0, 0.5, 0.7)
        };
        let y = ring(&StruckParts::MC, &shaft, 0, FS);
        assert!(at(&y, f, 0.02, 0.3, FS) + 25.0 < at(&struck, f, 0.02, 0.3, FS));
        assert!(db(&y, 0.0, 0.05, FS) > db(&struck, 0.0, 0.05, FS) - 20.0, "heard");
    }

    #[test]
    fn every_technique_and_mallet_is_finite_and_heard() {
        every_way_is_heard(StruckParts::MC, 62.0);
        every_way_is_heard(StruckParts::GK1, 84.0);
    }

    fn every_way_is_heard(parts: StruckParts, m: f64) {
        let usual = db(&ring(&parts, &Play::plain(m, 0.5, 0.7), 0, FS), 0.0, 0.5, FS);
        let mut asks: Vec<Play> = STRIKERS
            .iter()
            .map(|&t| Play {
                technique: t,
                ..Play::plain(m, 0.5, 0.7)
            })
            .collect();
        asks.extend(MALLETS_ALL.iter().map(|&k| Play {
            mallet: Some(k),
            ..Play::plain(m, 0.5, 0.7)
        }));
        for p in &asks {
            let x = ring(&parts, p, 0, FS);
            assert!(x.iter().all(|v| v.is_finite()), "{parts:?} {p:?}");
            let d = db(&x, 0.0, 0.5, FS);
            assert!(
                d > usual - 40.0 && d < usual + 15.0,
                "{:?} {:?} {:?}: {d} dB, usual {usual}",
                parts,
                p.technique,
                p.mallet
            );
        }
    }

    #[test]
    fn odd_asks_stay_finite_and_end() {
        odd_asks_end(StruckParts::MC);
        odd_asks_end(StruckParts::GK1);
    }

    fn odd_asks_end(parts: StruckParts) {
        for p in [
            Play {
                accent: 1.0,
                ..Play::plain(60.0, 0.5, 1.0)
            },
            Play {
                technique: Technique::Roll,
                accent: 1.0,
                ..Play::plain(60.0, 4.0, 1.0)
            },
            Play::plain(0.0, 0.5, 1.0),
            Play::plain(127.0, 0.5, 1.0),
            Play::plain(60.0, 0.0, 0.0),
            Play::plain(60.0, -1.0, 2.0),
            Play::plain(f64::NAN, 0.5, 0.5),
            Play::plain(60.0, 0.5, f64::NAN),
            Play {
                position: Some(f64::NAN),
                ..Play::plain(60.0, 0.5, 0.5)
            },
            Play {
                position: Some(7.0),
                ..Play::plain(60.0, 0.5, 0.5)
            },
            Play {
                vibrato: Some(Vibrato {
                    cents: f64::INFINITY,
                    hz: 5.0,
                    wait: f64::NAN,
                }),
                pedals: Pedals {
                    lift: Some(-1.0),
                    ..Pedals::SUSTAIN
                },
                ..Play::plain(60.0, 0.5, 0.5)
            },
        ] {
            let x = ring(&parts, &p, 0, FS);
            assert!(x.iter().all(|v| v.is_finite()), "{parts:?} {p:?}");
            assert!(x.iter().all(|v| v.abs() < 20.0), "{parts:?} {p:?}");
            let n = natural(&note(&parts, &p, (13.0 * FS) as usize, 0, FS));
            assert!(
                n as f64 <= rings_for(&parts, &p, 12.0) * FS + 1.0,
                "{parts:?} {p:?}: rings past its length"
            );
        }
    }

    #[test]
    fn a_note_rings_no_longer_than_its_length_says() {
        for m in [36.0, 48.0, 60.0, 84.0] {
            let parts = if m < 84.0 { StruckParts::MC } else { StruckParts::GK1 };
            for (tech, mute) in [
                (Technique::Normal, Mute::Open),
                (Technique::Roll, Mute::Open),
                (Technique::Normal, Mute::Muted),
                (Technique::Bowed, Mute::Open),
            ] {
                let p = Play {
                    technique: tech,
                    mute,
                    ..Play::plain(m, 1.0, 0.8)
                };
                let n = natural(&note(&parts, &p, (13.0 * FS) as usize, 0, FS));
                assert!(
                    n as f64 <= rings_for(&parts, &p, 12.0) * FS + 1.0,
                    "{parts:?} {m} {tech:?} {mute:?}"
                );
                assert!(n > 0);
            }
        }
    }

    #[test]
    fn the_same_note_twice_is_the_same_and_its_repeats_differ() {
        let parts = StruckParts::MC;
        let p = Play::plain(45.0, 0.5, 0.7);
        let a = note(&parts, &p, 24_000, 1, FS);
        assert_eq!(a, note(&parts, &p, 24_000, 1, FS));
        assert_ne!(a, note(&parts, &p, 24_000, 2, FS));
    }

    /// The power of `lo..hi` Hz over `a..b` seconds (no window, padded to at least 8192 points), dB.
    fn band(x: &[f64], lo: f64, hi: f64, a: f64, b: f64, fs: f64) -> f64 {
        let s = seg(x, a, b, fs);
        let n = s.len().max(8192).next_power_of_two();
        let mut re = s.to_vec();
        re.resize(n, 0.0);
        let mut im = vec![0.0; n];
        crate::dsp::fft::Fft::new(n).forward(&mut re, &mut im);
        let p: f64 = (0..=n / 2)
            .filter(|&k| (lo..hi).contains(&(k as f64 * fs / n as f64)))
            .map(|k| re[k] * re[k] + im[k] * im[k])
            .sum();
        10.0 * dmath::log10(p.max(1e-30))
    }

    /// The pitch near `f` (within `span` cents, in `step` cent steps) that is strongest over `a..b` seconds, in cents.
    fn fine(x: &[f64], f: f64, span: f64, step: f64, a: f64, b: f64) -> f64 {
        let mut best = (f64::MIN, 0.0);
        let mut c = -span;
        while c <= span {
            let e = at(x, f * cents(c), a, b, FS);
            if e > best.0 {
                best = (e, c);
            }
            c += step;
        }
        best.1
    }

    #[test]
    fn mc_rings_as_long_as_a_rosewood_bar() {
        // marimba round 2: a real F4 rings 3.3 s; Ma1's fell 23.5 dB by 0.4 s and was gone in 1.4 s
        let x = ring(&StruckParts::MC, &Play::plain(65.0, 0.5, 0.7), 0, FS);
        let fall = db(&x, 0.05, 0.15, FS) - db(&x, 0.35, 0.45, FS);
        assert!(fall < 10.0, "F4 falls {fall} dB by 0.4 s");
        let secs = natural(&x) as f64 / FS;
        assert!(secs > 3.0, "F4 rings {secs} s");
    }

    #[test]
    fn a_high_bar_leaves_out_its_overtone_and_a_low_bar_sounds_its_third() {
        // a real high bar's 4x partial is about 65 dB under its note (Ma1's 46); a real low bar's 10x is strong
        // at the strike (Ma1's 18 dB under its note there)
        let f = hz(84.0);
        let c6 = ring(&StruckParts::MC, &Play::plain(84.0, 0.5, 0.7), 0, FS);
        let second = top(&c6, 3.6 * f, 4.4 * f, 0.02, 0.3) - at(&c6, f, 0.02, 0.3, FS);
        assert!(second < -65.0, "C6's 4x partial {second} dB");
        let f = hz(48.0);
        let c3 = ring(&StruckParts::MC, &Play::plain(48.0, 0.5, 0.7), 0, FS);
        let third = top(&c3, 9.0 * f, 11.0 * f, 0.0, 0.1) - at(&c3, f, 0.0, 0.1, FS);
        assert!(third > -10.0, "C3's 10x partial {third} dB");
    }

    #[test]
    fn a_low_bar_knocks_as_it_is_struck() {
        // the wood's knock: 1.5 to 5 kHz in the strike's first 10 ms, against the note there (Ma1's 10 dB under)
        let f = hz(48.0);
        let x = ring(&StruckParts::MC, &Play::plain(48.0, 0.5, 0.7), 0, FS);
        let knock = band(&x, 1500.0, 5000.0, 0.0, 0.01, FS) - band(&x, 0.8 * f, 1.25 * f, 0.0, 0.01, FS);
        assert!(knock > -4.0, "C3's knock {knock} dB");
    }

    #[test]
    fn every_stroke_is_its_own_on_the_same_bar() {
        // the bar's tuning is its note's; each stroke's strength, spot and hand are its own (Ma1 drew a new bar each
        // time: over six strokes its note 2.3 cents and its second mode 7.5 cents apart)
        let f = hz(60.0);
        let strokes: Vec<Vec<f64>> = (0..6)
            .map(|v| ring(&StruckParts::MC, &Play::plain(60.0, 0.5, 0.7), v, FS))
            .collect();
        let first = |x: &[f64]| fine(x, f, 5.0, 0.1, 0.05, 1.0);
        let second = |x: &[f64]| fine(x, 4.0 * f, 30.0, 0.25, 0.02, 0.3);
        let (f0, s0) = (first(&strokes[0]), second(&strokes[0]));
        for (i, x) in strokes.iter().enumerate() {
            assert!(
                (first(x) - f0).abs() <= 0.2,
                "stroke {i}: its note {} cents, the first's {f0}",
                first(x)
            );
            assert!(
                (second(x) - s0).abs() <= 0.5,
                "stroke {i}: its second mode {} cents, the first's {s0}",
                second(x)
            );
            for (j, y) in strokes[..i].iter().enumerate() {
                assert_ne!(x, y, "strokes {j} and {i}");
            }
        }
    }

    #[test]
    fn an_accent_strikes_harder_and_brighter() {
        let f = hz(62.0);
        let plain = ring(&StruckParts::MC, &Play::plain(62.0, 0.5, 0.6), 0, FS);
        let accented = Play {
            accent: 1.0,
            ..Play::plain(62.0, 0.5, 0.6)
        };
        let acc = ring(&StruckParts::MC, &accented, 0, FS);
        let louder = db(&acc, 0.0, 0.1, FS) - db(&plain, 0.0, 0.1, FS);
        assert!(louder > 2.0, "{louder} dB");
        let bright = |x: &[f64]| top(x, 3.6 * f, 4.4 * f, 0.0, 0.1) - at(x, f, 0.0, 0.1, FS);
        assert!(
            bright(&acc) > bright(&plain) + 1.0,
            "{} vs {}",
            bright(&acc),
            bright(&plain)
        );
    }

    /// A glockenspiel's bar, struck as `with` changes a plain stroke on MIDI `m`.
    fn glock(m: f64, with: impl Fn(&mut Play)) -> Vec<f64> {
        let mut p = Play::plain(m, 0.5, 0.7);
        with(&mut p);
        ring(&StruckParts::GK1, &p, 0, FS)
    }

    #[test]
    fn a_steel_bar_tings_then_rings_pure_and_in_tune_for_seconds() {
        for m in [77.0, 84.0, 93.0, 108.0] {
            let x = glock(m, |_| {});
            let c = fine(&x, hz(m), 20.0, 0.5, 0.05, 0.6);
            assert!(c.abs() <= 3.0, "MIDI {m}: {c} cents");
        }
        // C6 falls 60 dB in about 5 s
        let x = glock(84.0, |_| {});
        let fall = db(&x, 0.5, 0.6, FS) - db(&x, 2.5, 2.6, FS);
        assert!((20.0..29.0).contains(&fall), "C6 falls {fall} dB in 2 s");
        // its second mode, untuned, is the ting: gone long before the note
        let f = hz(84.0);
        let ting = |a: f64, b: f64| top(&x, 2.6 * f, 2.8 * f, a, b) - at(&x, f, a, b, FS);
        assert!(
            ting(0.0, 0.05) > ting(0.3, 0.4) + 10.0,
            "{} then {}",
            ting(0.0, 0.05),
            ting(0.3, 0.4)
        );
    }

    #[test]
    fn a_harder_ball_makes_the_steel_glitter() {
        let glitter = |m: Mallet| {
            let x = glock(84.0, |p| p.mallet = Some(m));
            band(&x, 4000.0, 15_000.0, 0.0, 0.1, FS) - band(&x, 900.0, 1200.0, 0.0, 0.1, FS)
        };
        let (rubber, plastic, brass) = (
            glitter(Mallet::Rubber),
            glitter(Mallet::Plastic),
            glitter(Mallet::Brass),
        );
        assert!(
            rubber + 2.0 < plastic && plastic + 1.0 < brass,
            "rubber {rubber}, plastic {plastic}, brass {brass} dB"
        );
        // none asked is the hard plastic
        assert_eq!(glock(84.0, |_| {}), glock(84.0, |p| p.mallet = Some(Mallet::Plastic)));
    }

    #[test]
    fn a_cloth_a_hand_a_pedal_and_a_dead_stroke_stop_the_steel() {
        let open = glock(84.0, |_| {});
        let stopped: [(&str, f64, f64, Vec<f64>); 4] = [
            ("cloth", 0.25, 25.0, glock(84.0, |p| p.mute = Mute::Muted)),
            ("hand", 0.65, 25.0, glock(84.0, |p| p.mute = Mute::Choked)),
            ("dead", 0.15, 25.0, glock(84.0, |p| p.technique = Technique::DeadStroke)),
            (
                "pedal",
                1.4,
                25.0,
                glock(84.0, |p| {
                    p.pedals = Pedals {
                        lift: Some(1.0),
                        ..Pedals::SUSTAIN
                    }
                }),
            ),
        ];
        for (name, by, least, x) in &stopped {
            let under = db(&open, *by, by + 0.1, FS) - db(x, *by, by + 0.1, FS);
            assert!(under > *least, "{name}: {under} dB under the open bar at {by} s");
            let struck = db(x, 0.0, 0.01, FS) - db(&open, 0.0, 0.01, FS);
            assert!(struck.abs() < 3.0, "{name} is struck {struck} dB off");
        }
        // the pedal leaves the bar alone until it comes up
        assert!((db(&stopped[3].3, 0.5, 0.9, FS) - db(&open, 0.5, 0.9, FS)).abs() < 0.1);
    }

    #[test]
    fn a_hand_waved_over_the_steel_is_a_vibrato_of_loudness() {
        let waved = glock(84.0, |p| {
            p.vibrato = Some(Vibrato {
                cents: 20.0,
                hz: 5.0,
                wait: 0.3,
            });
        });
        let open = glock(84.0, |_| {});
        // over the wave from 1.3 s: its top at the start, its dip half a wave on
        let under = |t: f64| db(&open, t - 0.01, t + 0.01, FS) - db(&waved, t - 0.01, t + 0.01, FS);
        assert!(under(1.3).abs() < 0.5, "top {} dB", under(1.3));
        assert!((4.5..7.0).contains(&under(1.4)), "dip {} dB", under(1.4));
        assert!(under(0.2).abs() < 1e-6, "before its wait");
        let c = fine(&waved, hz(84.0), 20.0, 0.5, 0.5, 1.5) - fine(&open, hz(84.0), 20.0, 0.5, 0.5, 1.5);
        assert!(c.abs() <= 0.5, "{c} cents");
    }

    #[test]
    fn a_four_mallet_chord_sounds_each_bar() {
        let chord = [50.0, 57.0, 62.0, 65.0];
        let n = (3.0 * FS) as usize;
        let mut sum = vec![0.0; n];
        for (i, m) in chord.iter().enumerate() {
            let x = note(&StruckParts::MC, &Play::plain(*m, 1.5, 0.75), n, i as u64, FS);
            for (s, v) in sum.iter_mut().zip(&x) {
                *s += v;
            }
        }
        for m in chord {
            let solo = note(&StruckParts::MC, &Play::plain(m, 1.5, 0.75), n, 0, FS);
            let d = at(&sum, hz(m), 0.1, 1.0, FS) - at(&solo, hz(m), 0.1, 1.0, FS);
            assert!(d.abs() < 3.0, "MIDI {m}: {d} dB from its own");
        }
    }

    #[test]
    fn mc_at_44_1_khz_is_the_same_bar() {
        let r = 44_100.0;
        let p = Play::plain(48.0, 0.5, 0.7);
        let a = ring(&StruckParts::MC, &p, 0, FS);
        let b = ring(&StruckParts::MC, &p, 0, r);
        let f = hz(48.0);
        for (t0, t1) in [(0.0, 0.05), (0.05, 0.15), (0.35, 0.45), (1.0, 1.2)] {
            let d = db(&b, t0, t1, r) - db(&a, t0, t1, FS);
            assert!(d.abs() < 0.5, "{t0} to {t1} s: {d} dB");
        }
        let d = at(&b, f, 0.05, 0.5, r) - at(&a, f, 0.05, 0.5, FS);
        assert!(d.abs() < 0.5, "its note {d} dB");
        let knock =
            |x: &[f64], fs: f64| band(x, 1500.0, 5000.0, 0.0, 0.01, fs) - band(x, 0.8 * f, 1.25 * f, 0.0, 0.01, fs);
        let d = knock(&b, r) - knock(&a, FS);
        assert!(d.abs() < 1.5, "the knock {d} dB");
    }

    #[test]
    fn any_repeat_number_is_safe() {
        for v in [u64::MAX, u64::MAX - 1, 1 << 63] {
            for m in [-40.0, 60.0, 127.0] {
                let p = Play::plain(m, 0.5, 0.7);
                let x = ring(&StruckParts::MC, &p, v, FS);
                assert!(x.iter().all(|s| s.is_finite() && s.abs() < 20.0), "{m} {v}");
            }
        }
    }

    #[test]
    fn a_note_cut_short_is_the_whole_note_cut() {
        // a note asked shorter than it rings (TARGET DUMMY's knock keeps 0.3 s) is the whole note, cut there with
        // the cut's fade, to the bit: plain notes low and high, and a roll whose strokes go on past the cut
        let roll = Play {
            technique: Technique::Roll,
            ..Play::plain(55.0, 1.0, 0.7)
        };
        for (play, keep) in [
            (Play::plain(48.0, 0.18, 0.8), 0.05),
            (Play::plain(48.0, 0.18, 0.8), 0.3),
            (Play::plain(60.0, 0.5, 0.6), 1.0),
            (Play::plain(84.0, 0.18, 0.9), 0.3),
            (roll, 0.2),
        ] {
            let whole = note(&StruckParts::MC, &play, (12.0 * FS) as usize, 3, FS);
            let len = (keep * FS) as usize;
            let mut want = whole[..len].to_vec();
            let nf = ((0.01 * FS) as usize).min(len);
            for j in 0..nf {
                want[len - 1 - j] *= 0.5 - 0.5 * dmath::cos(PI * (j as f64 + 0.5) / nf as f64);
            }
            assert!(want.iter().any(|v| *v != 0.0));
            assert_eq!(note(&StruckParts::MC, &play, len, 3, FS), want, "{} {keep}", play.midi);
        }
    }

    #[test]
    fn a_cut_note_fades_out() {
        let x = note(&StruckParts::MC, &Play::plain(48.0, 1.0, 0.8), 4_800, 0, FS);
        assert_eq!(x.len(), 4_800);
        assert!(x[4_799].abs() < 1e-3 * x.iter().fold(0.0f64, |a, v| a.max(v.abs())));
    }
}

//! The struck-body engine: the marimba's bars and the bass drum, built from their parts (Aedan's picks Ma1 and Bd3 of
//! the bars and drums round, 2026-11-27, kept in round 2; the sketch `bd.rs`, `bars1/sketches/`).
//!
//! A struck body is a set of its own ways of vibrating (modes), each a damped resonator with its pitch, how long it
//! rings, how much it moves where it is struck and how well it sends sound out: a tuned bar's four bending ways
//! (1 : 4 : 10 : about 18 of its note) and two twisting ways; a drum's two heads' (m, n) ways, the batter's and the
//! far head's, joined by the air in the shell. The mallet (beater, stick) is a mass on a nonlinear spring
//! (Hunt and Crossley): it hits the body at a speed, presses into it while the body moves under it, and leaves (eight
//! steps a sample while it touches). How soft it is and how hard it is played set how long it touches, so which modes
//! it reaches; where it lands sets which modes ring (a bar's centre leaves out its second mode, a head's centre its
//! rippling ones). Then each instrument's own parts: the marimba's tube under its bar, a quarter wave long, driven by
//! the bar and taking its energy (the bloom); the head's tension rising with its swing after a hard stroke, so the
//! pitch drops as it settles (the kick's "doom"); the bass drum retuned for each note by a soft test stroke, so its
//! boom lands on the note.
//!
//! One note at a time, at any sample rate, mono: the sketch's left and right over two (its per-mode stereo spread is
//! left to the voice's [`super::space::Space`]). Each note's repeat (`variant`) is the sketch's note of that number in
//! a riff: the same random draw of its parts (a bar's tuning a few cents off, a hand a hair uneven).
//!
//! **The kit's kick** (for the DRUMS fighter): [`StruckParts::KICK`] is Bd3 on the rock kit's drum (a 22-inch head
//! tuned to 52.94 Hz, not retuned per note), as round 3 played it. Ask it like any instrument here:
//! `struck::note(&StruckParts::KICK, &play, len, variant, fs)` (mono, `len` samples at `fs`; its length as it rings is
//! [`rings_for`]). It takes the strikers' ways a kick has: `vel`, `accent`, `mute` (`Muted` a pillow or a hand,
//! `Choked` damped at the end of `dur`), `technique` (`DeadStroke` the buried beater, `Roll`), `position` and `mallet`
//! (`KickFelt`, `KickPlastic` (its own), `KickWood`).

use std::sync::OnceLock;

use bf_core::dmath::{self, PI};

use super::play::{Mallet, Mute, Play, Technique};

/// Which struck body, with its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StruckParts {
    /// A marimba (a bar with its tube for each note).
    Bar(BarParts),
    /// A two-headed drum (a bass drum, a kit's kick).
    Drum(DrumParts),
}

impl StruckParts {
    /// MARIMBA, Ma1: concert rosewood, medium yarn mallets, softer on the low bars and harder on the high.
    pub const MA1: StruckParts = StruckParts::Bar(BarParts::MA1);
    /// BASS DRUM, Bd3: a damped kick drum, a plastic beater, a big pitch drop on hard hits.
    pub const BD3: StruckParts = StruckParts::Drum(DrumParts::BD3);
    /// The DRUMS kit's kick: Bd3 on the rock kit's 22-inch drum, tuned to 52.94 Hz (round 3's kick).
    pub const KICK: StruckParts = StruckParts::Drum(DrumParts::KICK);
}

/// A marimba's bars: the sketch's settings.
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
}

impl BarParts {
    /// Ma1, the sketch's defaults.
    pub const MA1: BarParts = BarParts {
        name: "Ma1",
        t60: 1.3,
        t60_exp: 0.8,
        t60_max: 5.0,
        mass: 1.2,
        tube_q: 12.0,
        tube_gain: 2.0,
        tube_drain: 0.75,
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
    };
}

/// A two-headed drum: the sketch's settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrumParts {
    pub name: &'static str,
    /// The head's radius, m.
    pub radius: f64,
    /// Its (0,1) mode's pitch, Hz, when it is not tuned to each note.
    pub f: f64,
    /// Tuned to each note (a soft test stroke heard and the head retuned), else always at `f`.
    pub tuned: bool,
    /// The batter's modes up to this Bessel zero, the far head's up to `jmax_reso`.
    pub jmax: f64,
    pub jmax_reso: f64,
    /// Ring times, s: the (0,1), the rest (falling with frequency), the far head's (0,1).
    pub t60_01: f64,
    pub t60_hi: f64,
    pub reso_t60: f64,
    /// The heads' masses, kg/m²; the far head's pitch against the batter's, how hard the air drives it, its (0,n)
    /// share, how well it sends sound out.
    pub head_kgm2: f64,
    pub reso_kgm2: f64,
    pub reso_ratio: f64,
    pub reso_c: f64,
    pub reso_c0: f64,
    pub reso_out: f64,
    /// How much the air lowers the (0,n) modes, the air in the shell as a spring between the heads (N/m).
    pub air: f64,
    pub air_k: f64,
    /// 0 the plain membrane's ratios, 1 the concert drum's near-harmonic row; the ratios' scatter, cents.
    pub ratios: f64,
    pub ratio_err: f64,
    pub tilt: f64,
    /// How little a big head's rippling modes radiate (0 none).
    pub rad: f64,
    /// The pitch rise at the hardest stroke, cents (the head's tension with its swing).
    pub glide: f64,
    pub mallet: Mallet,
    /// Where it is struck, from the centre (0) to the rim (1), as the radius's share.
    pub pos: f64,
    pub vmax: f64,
    pub max_len: f64,
    pub roll_rate: f64,
    pub gain: f64,
    /// The sketch's stereo spread of the modes (its mono sum leaves it out).
    pub width: f64,
    /// The note ends once its sound is this far under its peak for a quarter second.
    pub floor: f64,
    pub mallet_t: f64,
    /// The shell's ring (a metal shell rings, a wooden one barely), the rim's, the stick's own wood.
    pub shell_ring: bool,
    pub shell_gain: f64,
    pub shell_f: f64,
    pub rim_gain: f64,
    pub rim_f: f64,
    pub rim_t60: f64,
    pub wood_gain: f64,
    /// A press roll's strokes a second and bounces, an open roll's strokes a second, a brush sweep's strength (the
    /// snare's: the sketch's bass drum has none).
    pub press_rate: f64,
    pub press_bounce: f64,
    pub open_rate: f64,
    pub sweep_amp: f64,
}

impl DrumParts {
    /// Bd3: the sketch's kick defaults with Bd3's settings.
    pub const BD3: DrumParts = DrumParts {
        name: "Bd3",
        radius: 0.279,
        f: 55.0,
        tuned: true,
        jmax: 16.0,
        jmax_reso: 12.0,
        t60_01: 0.22,
        t60_hi: 0.08,
        reso_t60: 0.2,
        head_kgm2: 0.35,
        reso_kgm2: 0.35,
        reso_ratio: 1.08,
        reso_c: 0.5,
        reso_c0: 0.2,
        reso_out: 0.7,
        air: 0.05,
        air_k: 2.0e4,
        ratios: 0.0,
        ratio_err: 8.0,
        tilt: 0.0,
        rad: 1.0,
        glide: 200.0,
        mallet: Mallet::KickPlastic,
        pos: 0.1,
        vmax: 4.0,
        max_len: 4.0,
        roll_rate: 10.0,
        gain: 1.0,
        width: 0.3,
        floor: 3e-4,
        mallet_t: 1.0,
        shell_ring: false,
        shell_gain: 0.0,
        shell_f: 900.0,
        rim_gain: 0.0,
        rim_f: 560.0,
        rim_t60: 0.25,
        wood_gain: 0.0,
        press_rate: 16.0,
        press_bounce: 4.0,
        open_rate: 13.0,
        sweep_amp: 40.0,
    };
    /// The kit's kick: Bd3 with the rock kit's drum (round 3: `ROCK` with Bd3's settings and `kick_f` 52.94).
    pub const KICK: DrumParts = DrumParts {
        name: "Kick",
        f: 52.94,
        tuned: false,
        gain: 1.2,
        ..DrumParts::BD3
    };
}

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
    fn norm2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

/// Bessel J_m(x) by its integral (1/pi) int_0^pi cos(m t - x sin t) dt.
fn bessel_j(m: i32, x: f64) -> f64 {
    let n = 96;
    let mut s = 0.0;
    for i in 0..n {
        let t = (f64::from(i) + 0.5) * PI / f64::from(n);
        s += dmath::cos(f64::from(m) * t - x * dmath::sin(t));
    }
    s / f64::from(n)
}

/// The zeros of J_m under xmax: an ideal membrane's (m, n) modes ring at j_mn.
fn bessel_zeros(m: i32, xmax: f64) -> Vec<f64> {
    let mut out = vec![];
    let mut x = f64::from(m).max(0.5);
    let step = 0.05;
    let mut a = bessel_j(m, x);
    while x < xmax {
        let b = bessel_j(m, x + step);
        if a * b < 0.0 {
            let (mut lo, mut hi) = (x, x + step);
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if bessel_j(m, lo) * bessel_j(m, mid) <= 0.0 {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            out.push(0.5 * (lo + hi));
        }
        a = b;
        x += step;
    }
    out
}

/// J_0 to J_24's zeros under 26, worked out once.
fn zeros() -> &'static [Vec<f64>] {
    static Z: OnceLock<Vec<Vec<f64>>> = OnceLock::new();
    Z.get_or_init(|| (0..=24).map(|m| bessel_zeros(m, 26.0)).collect())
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
    /// m, j, norm.
    Mem(i32, f64, f64),
    /// m, j, norm, the air's coupling from the batter head.
    Reso(i32, f64, f64, f64),
    Rim(f64),
    Stick,
    Free(f64),
}

#[derive(Clone, Debug)]
struct Mode {
    f: f64,
    t60: f64,
    shape: Shape,
    out: f64,
    spread: f64,
    mass: f64,
    /// The tension's weight ((j / a)^2), 0 for none.
    tm: f64,
    /// How much air it pushes (+ the batter inward, - the far head outward).
    vol: f64,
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
    glide: f64,
    pan: f64,
    width: f64,
    max_len: f64,
    gain: f64,
    floor: f64,
    air_k: f64,
}

/// What strikes, as the sketch's table has it.
#[derive(Clone, Copy, Debug)]
struct Hit {
    m: f64,
    k: f64,
    a: f64,
    lam: f64,
    click: f64,
    wood: f64,
    /// A yarn mallet's yarn: pressed through it, its rubber core meets the bar (0: none).
    dcore: f64,
    kcore: f64,
    /// A felt's unevenness: a little rough noise on the force (0: smooth).
    rough: f64,
}

/// The sketch's mallet table: (mass kg, contact ms at 2 m/s on a rigid surface, exponent, damping s/m, click, wood).
/// 0-16 as the sketch's; 17 the wooden kick beater, 18 the hand and 19 a mallet's shaft are new (never in a round).
const MALLETS: [(f64, f64, f64, f64, f64, f64); 20] = [
    (0.030, 3.0, 2.8, 0.25, 0.00, 0.0),   // 0 soft yarn
    (0.028, 1.1, 2.6, 0.20, 0.02, 0.0),   // 1 medium yarn
    (0.026, 0.8, 2.4, 0.15, 0.04, 0.0),   // 2 hard yarn
    (0.024, 0.4, 2.0, 0.10, 0.08, 0.0),   // 3 rubber / plastic
    (0.050, 5.0, 2.8, 0.30, 0.00, 0.0),   // 4 timpani soft (cartwheel)
    (0.045, 2.2, 2.6, 0.25, 0.01, 0.0),   // 5 timpani general felt
    (0.040, 1.4, 2.3, 0.15, 0.03, 0.0),   // 6 timpani hard felt
    (0.035, 0.45, 1.8, 0.08, 0.06, 0.4),  // 7 timpani wood
    (0.018, 0.20, 1.5, 0.05, 0.04, 1.0),  // 8 stick tip
    (0.030, 0.30, 1.5, 0.05, 0.04, 1.0),  // 9 stick shoulder
    (0.0008, 0.15, 1.5, 0.05, 0.0, 0.05), // 10 one brush wire
    (0.100, 2.0, 2.5, 0.20, 0.04, 0.0),   // 11 kick beater, felt
    (0.100, 0.5, 2.0, 0.10, 0.06, 0.3),   // 12 kick beater, plastic
    (0.200, 7.0, 2.8, 0.30, 0.00, 0.0),   // 13 concert bass drum mallet (lambswool)
    (0.120, 2.0, 2.4, 0.20, 0.03, 0.0),   // 14 marching bass drum mallet (hard felt)
    (0.022, 0.25, 1.6, 0.05, 0.03, 0.6),  // 15 stick butt on the rim (cross-stick)
    (0.060, 0.3, 1.5, 0.05, 0.0, 0.0),    // 16 the hi-hat's lower cymbal (foot)
    (0.100, 0.3, 1.8, 0.08, 0.08, 0.5),   // 17 kick beater, wood
    (0.250, 8.0, 2.6, 0.30, 0.00, 0.0),   // 18 a hand
    (0.012, 0.25, 1.6, 0.05, 0.50, 0.6),  // 19 a mallet's shaft (rattan)
];
const BRUSH_WIRE: usize = 10;
const STICK_BUTT: usize = 15;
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
    }
}

fn hit(kind: usize, tmul: f64) -> Hit {
    let (m, tc, a, lam, click, wood) = MALLETS[kind];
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
        wood,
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
    /// 0 the surface, 1 the rim.
    target: u8,
    /// A part of the force also driving the head where the stick lies (a cross-stick).
    leak: f64,
}

#[derive(Clone, Debug)]
struct Damp {
    t: f64,
    ramp: f64,
    t60: f64,
    /// Damped at one point (a mallet held on the body): by the modes' shape there.
    shaped: Option<(f64, f64)>,
}

#[derive(Clone, Debug)]
struct Sweep {
    t0: f64,
    t1: f64,
    amp: f64,
    pos: f64,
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

fn shape_of(md: &Mode, pos: f64, ang: f64, target: u8) -> (f64, f64) {
    match md.shape {
        Shape::Beam(n) if target == 0 => {
            let v = beam(n, pos);
            (v, v)
        }
        Shape::Torsion(n) if target == 0 => {
            let v = ang * dmath::cos(n as f64 * PI * pos) * 2f64.sqrt() * 1.5;
            (v, v)
        }
        Shape::Mem(m, j, nrm) if target == 0 => {
            let v = bessel_j(m, j * pos.min(0.995)) * dmath::cos(f64::from(m) * ang) / nrm.sqrt();
            (v, v)
        }
        Shape::Reso(m, j, nrm, c) if target == 0 => {
            let v = bessel_j(m, j * pos.min(0.995)) * dmath::cos(f64::from(m) * ang) / nrm.sqrt();
            (c * v, 0.0)
        }
        Shape::Rim(w) if target == 1 => (w, w),
        Shape::Free(w) if target == 0 => (w, 0.0),
        _ => (0.0, 0.0),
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

/// What a note's render is asked: its strokes, damps, a brush's sweeps, a bow, a pitch bend (cents, at, over).
#[derive(Default)]
struct Asks {
    strokes: Vec<Stroke>,
    damps: Vec<Damp>,
    sweeps: Vec<Sweep>,
    bow: Option<Bow>,
    bend: Option<(f64, f64, f64)>,
}

/// One note: the body's modes from rest, struck by the strokes, damped by the damps, for `len` seconds or until it
/// has died away, at `fs`. Returns the left and right as the sketch has them, and the head's largest swing once the
/// stick has left it (a probe's reference for the tension).
#[allow(clippy::too_many_lines)]
fn render(
    body: &Body,
    asks: &Asks,
    len: f64,
    rng: &mut Rng,
    eref: f64,
    probe: bool,
    fs: f64,
) -> (Vec<f64>, Vec<f64>, f64) {
    let strokes = &asks.strokes;
    let damps = &asks.damps;
    let sweeps = &asks.sweeps;
    let bend = asks.bend;
    let h = 1.0 / fs;
    let hs = h / OSC as f64;
    let n = (len * fs) as usize;
    let modes = &body.modes;
    let nm = modes.len();
    let w0: Vec<f64> = modes.iter().map(|m| 2.0 * PI * m.f).collect();
    let sig0: Vec<f64> = modes.iter().map(|m| 6.91 / m.t60.max(1e-4)).collect();
    let mut z = vec![C::default(); nm];
    let mut p = vec![C::default(); nm];
    let mut c = vec![C::default(); nm];
    let mut ps = vec![C::default(); nm];
    let mut cs = vec![C::default(); nm];
    let mut wcur = w0.clone();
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
    let tm_idx: Vec<usize> = (0..nm).filter(|&k| modes[k].tm > 0.0).collect();
    let vol_idx: Vec<usize> = (0..nm).filter(|&k| modes[k].vol != 0.0).collect();
    let stick_idx: Vec<usize> = (0..nm).filter(|&k| matches!(modes[k].shape, Shape::Stick)).collect();
    let glide_g = if body.glide > 0.0 && !probe {
        dmath::pow(2.0, body.glide / 600.0) - 1.0
    } else {
        0.0
    };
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
    // a bow: how each mode moves at its point, and how much the bow's own force moves it there in a step
    let bow_shape: Vec<f64> = asks.bow.as_ref().map_or_else(Vec::new, |b| {
        modes.iter().map(|m| shape_of(m, b.pos, 0.0, 0).0).collect()
    });
    let mut out_l = vec![0.0; n];
    let mut out_r = vec![0.0; n];
    let mut active: Vec<Active> = vec![];
    let mut si = 0;
    let blk = 32;
    let mut e_max = 0.0f64;
    let mut tfac = 1.0;
    let mut click_lp = 0.0;
    let mut felt_lp = 0.0;
    let mut peak_out = 0.0f64;
    let mut quiet = 0usize;
    let last_event = strokes.iter().map(|s| s.t).fold(0.0, f64::max);
    let sweep_end = sweeps
        .iter()
        .map(|s| s.t1)
        .chain(asks.bow.as_ref().map(|b| b.t1 + 0.1))
        .fold(0.0, f64::max);
    let mut sweep_drive: Vec<f64> = vec![0.0; nm];
    let mut sw_lp = 0.0;
    let mut sw_lp2 = 0.0;
    let mut extra_t = vec![0.0; nm];
    let mut bow_y = 0.0;
    let mut end = n;
    for i in 0..n {
        let t = i as f64 * h;
        if i % blk == 0 {
            // the block's pitch (the tension, a bend) and losses (dampers)
            let mut e = 0.0;
            for &k in &tm_idx {
                e += modes[k].tm * z[k].norm2() / (wcur[k] * wcur[k]);
            }
            // the reference swing is the head's once the stick has left it (while it is on, the stick's own push is
            // stored there)
            if e > e_max && active.is_empty() {
                e_max = e;
            }
            // the head's tension follows its swing, smoothly (4 ms), and holds still while a stick is on it
            if glide_g > 0.0 && eref > 0.0 && active.is_empty() {
                let target = (1.0 + glide_g * (e / eref).min(4.0)).sqrt();
                tfac += (target - tfac) * (1.0 - dmath::exp(-(blk as f64) * h / 0.004));
            }
            let bf = match bend {
                Some((cts, at, over)) => cents(cts * smooth((t - at) / over.max(1e-3))),
                None => 1.0,
            };
            extra_t.fill(0.0);
            for d in damps {
                if t >= d.t {
                    let r = smooth((t - d.t) / d.ramp.max(1e-3));
                    if r <= 0.0 {
                        continue;
                    }
                    let target = 6.91 / d.t60;
                    for k in 0..nm {
                        let mut w = 1.0;
                        if let Some((pp, aa)) = d.shaped {
                            let (dv, _) = shape_of(&modes[k], pp, aa, 0);
                            w = (dv * dv).min(2.0);
                        }
                        let ex = (target - sig0[k]).max(0.0) * w * r;
                        if ex > extra_t[k] {
                            extra_t[k] = ex;
                        }
                    }
                }
            }
            for k in 0..nm {
                let sg = sig0[k] + extra_t[k];
                let w = w0[k]
                    * if modes[k].tm > 0.0 || bend.is_some() {
                        tfac * bf
                    } else {
                        1.0
                    };
                wcur[k] = w;
                let s = C::new(-sg, w);
                p[k] = s.exp_of(h);
                c[k] = C::new(p[k].re - 1.0, p[k].im).div(s);
                ps[k] = s.exp_of(hs);
                cs[k] = C::new(ps[k].re - 1.0, ps[k].im).div(s);
            }
            // the brush's sweep moves round the head: where it presses drives the modes
            if !sweeps.is_empty() {
                sweep_drive.fill(0.0);
                for sw in sweeps {
                    if t >= sw.t0 && t < sw.t1 + 0.05 {
                        let ph = (t - sw.t0) * 2.0 * PI * 0.9;
                        let pos = (sw.pos + 0.18 * dmath::sin(ph)).clamp(0.05, 0.95);
                        let ang = 0.8 * dmath::cos(ph);
                        for k in 0..nm {
                            sweep_drive[k] += shape_of(&modes[k], pos, ang, 0).0;
                        }
                    }
                }
            }
        }
        // strokes due
        while si < strokes.len() && strokes[si].t <= t {
            let s = &strokes[si];
            let mut drive = vec![0.0; nm];
            let mut disp = vec![0.0; nm];
            for k in 0..nm {
                let (dv, dp) = shape_of(&modes[k], s.pos, s.ang, s.target);
                drive[k] = dv;
                disp[k] = dp;
                if s.leak > 0.0 {
                    let (dv2, _) = shape_of(&modes[k], 0.45, s.ang, 0);
                    drive[k] += s.leak * dv2;
                }
            }
            for &k in &stick_idx {
                drive[k] = s.mal.wood;
            }
            let mut u = 0.0;
            for k in 0..nm {
                u += disp[k] * z[k].im / wcur[k];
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
        // forces that are not contacts: the air in the shell, a brush's sweep
        force.fill(0.0);
        if body.air_k > 0.0 {
            let mut vs = 0.0;
            for &k in &vol_idx {
                vs += modes[k].vol * z[k].im / wcur[k];
            }
            let pr = body.air_k * vs;
            for &k in &vol_idx {
                force[k] -= pr * modes[k].vol;
            }
        }
        if !sweeps.is_empty() && t < sweep_end + 0.05 {
            let mut env = 0.0;
            for sw in sweeps {
                if t >= sw.t0 && t < sw.t1 + 0.05 {
                    let a = smooth((t - sw.t0) / 0.08) * (1.0 - smooth((t - sw.t1) / 0.05));
                    env += sw.amp * a * (0.75 + 0.25 * dmath::sin(2.0 * PI * 7.0 * (t - sw.t0)));
                }
            }
            let nz = rng.gauss();
            sw_lp += 0.35 * (nz - sw_lp);
            sw_lp2 += 0.02 * (nz - sw_lp2);
            let f = env * (sw_lp - sw_lp2);
            for k in 0..nm {
                force[k] += sweep_drive[k] * f;
            }
        }
        // the bow: its hair sticks to the body or slips over it (a friction curve), its force where it lies
        if let Some(b) = &asks.bow {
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
        if active.is_empty() {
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
                            u += a.disp[k] * z[k].im / wcur[k];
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
                }
            }
            // a stroke is over once its mallet has left the surface and is on its way back; a heavy beater still
            // moving in after a first, short touch (a light head gives way under it) meets the head again
            let most = (0.03 * fs) as usize * OSC;
            active.retain(|a| (a.out_steps < 40 * OSC || a.v > 0.0) && a.elapsed < most);
        }
        // the sound
        let mut l = 0.0;
        let mut r = 0.0;
        for k in 0..nm {
            l += ol[k] * z[k].re;
            r += or[k] * z[k].re;
        }
        if nt > 0 {
            let src0 = z[0].re;
            let mut src_all = 0.0;
            for k in 0..nm.min(6) {
                src_all += z[k].re * modes[k].out;
            }
            for (ti, tb) in body.tubes.iter().enumerate() {
                let src = if tb.from_all { src_all } else { src0 };
                zt[ti] = pt[ti].mul(zt[ti]).add(ct[ti].scale(tb.gain * 6.91 / tb.t60 * src));
                l += tb.out * gl * zt[ti].re;
                r += tb.out * gr * zt[ti].re;
            }
        }
        // the mallet's own knock (its push, high-passed)
        click_lp += (2.0 * PI * 800.0 * h).min(1.0) * (fclick - click_lp);
        let ck = (fclick - click_lp) * 1e-3;
        l += ck * gl;
        r += ck * gr;
        out_l[i] = l * body.gain;
        out_r[i] = r * body.gain;
        let a = l.abs() + r.abs();
        if a > peak_out {
            peak_out = a;
        }
        if t > last_event + 0.05 && t > sweep_end {
            if a < peak_out * body.floor {
                quiet += 1;
            } else {
                quiet = 0;
            }
            if quiet > (0.25 * fs) as usize {
                end = i + 1;
                break;
            }
        }
    }
    out_l.truncate(end);
    out_r.truncate(end);
    let nl = out_l.len();
    let nf = ((nl as f64 * 0.12) as usize)
        .clamp((0.05 * fs) as usize, (0.6 * fs) as usize)
        .min(nl);
    for j in 0..nf {
        let g = 0.5 - 0.5 * dmath::cos(PI * j as f64 / nf as f64);
        out_l[nl - 1 - j] *= g;
        out_r[nl - 1 - j] *= g;
    }
    (out_l, out_r, e_max)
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
        (2, r2, p.out[1]),
        (3, r3, p.out[2]),
        (4, r4, p.out[3]),
    ] {
        let f = f1 * r;
        if f > 15000.0 {
            continue;
        }
        let mut tt = t60(f);
        if n == 1 {
            tt *= p.tube_drain;
        }
        modes.push(Mode {
            f,
            t60: tt,
            shape: Shape::Beam(n),
            out: o * dmath::pow(f / 1000.0, p.tilt),
            spread: 0.0,
            mass,
            tm: 0.0,
            vol: 0.0,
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
            t60: t60(f) * 0.7,
            shape: Shape::Torsion(n),
            out: p.tors * dmath::pow(f / 1000.0, p.tilt),
            spread: 0.0,
            mass,
            tm: 0.0,
            vol: 0.0,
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
        glide: 0.0,
        // the sketch's pan by pitch is the voice's tilt here: centred
        pan: 0.0,
        width: 0.0,
        max_len: (t60(f1) * 1.6 + 0.3).min(8.0),
        gain: p.gain,
        floor: 3e-5,
        air_k: 0.0,
    }
}

/// The ideal membrane's (m, n) modes with j_mn under jmax.
fn mem_modes(jmax: f64) -> Vec<(i32, usize, f64)> {
    let mut v = vec![];
    for (m, zs) in zeros().iter().enumerate() {
        for (ni, &j) in zs.iter().enumerate() {
            if j <= jmax {
                v.push((m as i32, ni + 1, j));
            }
        }
    }
    v.sort_by(|a, b| a.2.total_cmp(&b.2));
    v
}

fn norm_mn(m: i32, j: f64) -> f64 {
    let jn = bessel_j(m + 1, j);
    jn * jn * if m == 0 { 1.0 } else { 0.5 }
}

/// A two-headed drum tuned so its (0,1) mode sounds `f0`: the batter's modes, the far head's (driven through the air in
/// the shell), the shell's own ring, the rim, the stick's wood.
#[allow(clippy::too_many_lines)]
fn drum(p: &DrumParts, f0: f64, rng: &mut Rng) -> Body {
    let a = p.radius;
    let list = mem_modes(p.jmax);
    let (t01, thi, tilt, air, ratios) = (p.t60_01, p.t60_hi, p.tilt, p.air, p.ratios);
    let mass_b = p.head_kgm2 * PI * a * a * 1.6;
    let mass_r = p.reso_kgm2 * PI * a * a * 1.6;
    let jitter = p.ratio_err;
    let mut modes = vec![];
    let near = [1.0, 2.04, 3.08, 4.12, 5.18, 6.25, 7.3, 8.4, 9.5, 10.6];
    for &(m, n, j) in &list {
        let ideal = j / 2.405;
        let mut r = if ratios > 0.0 && n == 1 && (m as usize) < near.len() {
            ideal * (1.0 - ratios) + near[m as usize] * ratios
        } else {
            ideal
        };
        if m == 0 && n == 1 {
            r = 1.0;
        } else if m == 0 {
            r *= 1.0 + air * 0.25;
        } else {
            r *= 1.0 + air;
        }
        r *= cents(rng.gauss() * jitter);
        let f = f0 * r;
        if f > 14000.0 {
            continue;
        }
        let tt = if m == 0 && n == 1 {
            t01
        } else {
            (thi * dmath::pow(f0 / f, 0.5) * if n > 1 { 0.6 } else { 1.0 }).max(0.02)
        };
        let mut o = (if m == 0 {
            1.0
        } else if m == 1 {
            0.75
        } else {
            0.55 / (1.0 + 0.1 * f64::from(m))
        }) * if n > 1 { 0.7 } else { 1.0 };
        // a big head's rippling modes hardly reach the room while the head is small against their wavelength: the
        // halves moving opposite ways cancel, only the breathing (0,1) radiates fully
        if p.rad > 0.0 {
            let ka = 2.0 * PI * f / 343.0 * a;
            o *= dmath::pow(ka / (1.0 + ka), p.rad * (f64::from(m) + if n > 1 { 1.0 } else { 0.0 }));
        }
        modes.push(Mode {
            f,
            t60: tt,
            shape: Shape::Mem(m, j, norm_mn(m, j)),
            out: o * dmath::pow(f / 1000.0, tilt),
            spread: rng.sym(),
            mass: mass_b,
            // the stretch that raises the tension: the head's big low swings carry it
            tm: if f < 2.5 * f0 { (j / a) * (j / a) } else { 0.0 },
            vol: if m == 0 {
                2.0 * bessel_j(1, j) / j / norm_mn(0, j).sqrt()
            } else {
                0.0
            },
        });
    }
    if p.reso_c > 0.0 {
        let jr = p.jmax.min(p.jmax_reso);
        for &(m, n, j) in &list {
            if j > jr {
                continue;
            }
            let mut r = j / 2.405;
            if m == 0 && n == 1 {
                r = 1.0;
            } else if m == 0 {
                r *= 1.0 + air * 0.25;
            } else {
                r *= 1.0 + air;
            }
            let f = f0 * p.reso_ratio * r * cents(rng.gauss() * jitter);
            if f > 14000.0 {
                continue;
            }
            let cc = p.reso_c
                * if m == 0 {
                    p.reso_c0
                } else if m == 1 {
                    0.45
                } else {
                    0.2
                };
            let tt = if m == 0 && n == 1 {
                p.reso_t60
            } else {
                (p.reso_t60 * 0.5 * dmath::pow(f0 / f, 0.5)).max(0.02)
            };
            modes.push(Mode {
                f,
                t60: tt,
                shape: Shape::Reso(m, j, norm_mn(m, j), cc),
                out: p.reso_out * (if m == 0 { 1.0 } else { 0.6 }) * dmath::pow(f / 1000.0, tilt),
                spread: rng.sym(),
                mass: mass_r,
                tm: 0.0,
                vol: if m == 0 {
                    -2.0 * bessel_j(1, j) / j / norm_mn(0, j).sqrt()
                } else {
                    0.0
                },
            });
        }
    }
    // the shell
    if p.shell_gain > 0.0 {
        for (k, rr) in [1.0, 1.71, 2.55, 3.62, 4.9].iter().enumerate() {
            let f = p.shell_f * rr * cents(rng.gauss() * 20.0);
            modes.push(Mode {
                f,
                t60: if p.shell_ring {
                    0.5 / (1.0 + 0.3 * k as f64)
                } else {
                    0.06
                },
                shape: Shape::Free(0.3),
                out: p.shell_gain / (1.0 + 0.4 * k as f64),
                spread: rng.sym(),
                mass: mass_b * 4.0,
                tm: 0.0,
                vol: 0.0,
            });
        }
    }
    // the rim (struck by rimshots and cross-sticks)
    if p.rim_gain > 0.0 {
        for (k, rr) in [1.0, 2.32, 3.9, 5.7, 7.6, 9.9, 12.4].iter().enumerate() {
            let f = p.rim_f * rr * cents(rng.gauss() * 15.0);
            if f > 14000.0 {
                continue;
            }
            modes.push(Mode {
                f,
                t60: p.rim_t60 / (1.0 + 0.25 * k as f64),
                shape: Shape::Rim(1.0 / (1.0 + 0.2 * k as f64)),
                out: p.rim_gain / (1.0 + 0.15 * k as f64),
                spread: rng.sym(),
                mass: 0.5,
                tm: 0.0,
                vol: 0.0,
            });
        }
    }
    // the stick's own wood
    if p.wood_gain > 0.0 {
        for (k, f) in [2350.0, 5100.0, 8300.0].iter().enumerate() {
            modes.push(Mode {
                f: f * cents(rng.gauss() * 30.0),
                t60: 0.03 / (1.0 + 0.5 * k as f64),
                shape: Shape::Stick,
                out: p.wood_gain / (1.0 + 0.5 * k as f64),
                spread: 0.0,
                mass: 0.02,
                tm: 0.0,
                vol: 0.0,
            });
        }
    }
    Body {
        modes,
        tubes: vec![],
        glide: p.glide,
        pan: 0.0,
        width: p.width,
        max_len: p.max_len,
        gain: p.gain,
        floor: p.floor,
        air_k: p.air_k,
    }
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
            target: 0,
            leak: 0.0,
        });
    }
    out
}

/// A note's strength: a number, else nothing.
fn strength(x: f64) -> f64 {
    if x.is_finite() { x } else { 0.0 }
}

/// The marimba's stroke: the sketch's `play_marimba`, and the new shaft click and bowed bar.
fn bar_note(p: &BarParts, play: &Play, variant: u64, fs: f64) -> Vec<f64> {
    let mut rng = Rng::new(seed(variant));
    let rng = &mut rng;
    let midi = play.midi;
    let body = marimba(p, midi, rng);
    let vel = strength(play.vel);
    let acc = strength(play.accent);
    let v0 = p.vmax * vel * (1.0 + 0.4 * acc) * (1.0 + 0.03 * rng.sym());
    // graduated mallets, as marimbists choose them: the yarn meets a lower bar for longer, a higher one shorter
    let reg = dmath::pow(262.0 / hz(midi), p.grade).clamp(0.45, 1.6);
    let asked = play.mallet.map(kind);
    let mal = hit(asked.unwrap_or_else(|| kind(p.mallet)), p.mallet_t * reg);
    let mal2 = match asked {
        Some(_) => mal,
        None => hit(kind(p.mallet_hi), p.mallet_t * reg),
    };
    let mut pos = p.pos + 0.02 * rng.sym();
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
                let need = 2.0 * 6.91 / m1.t60 * meff * (V0 + speed) * (V0 + speed) / ((MU_S - MU_D) * V0);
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
                target: 0,
                leak: 0.0,
            });
        }
        _ => {
            asks.strokes.push(Stroke {
                t: 0.0,
                v: v0,
                pos,
                ang: yoff,
                mal,
                target: 0,
                leak: 0.0,
            });
            if tech == Technique::DeadStroke {
                // the mallet stays pressed on the bar
                asks.damps.push(Damp {
                    t: 0.004,
                    ramp: 0.01,
                    t60: p.dead_t60,
                    shaped: None,
                });
            }
        }
    }
    if let Some(at) = stop_at(play) {
        asks.damps.push(Damp {
            t: at,
            ramp: 0.02,
            t60: 0.08,
            shaped: None,
        });
    }
    let last = asks
        .strokes
        .iter()
        .map(|s| s.t)
        .fold(0.0, f64::max)
        .max(asks.bow.as_ref().map_or(0.0, |b| b.t1));
    let (l, r, _) = render(&body, &asks, last + body.max_len, rng, 1.0, false, fs);
    l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect()
}

/// The bowed bar: where the bow lies (the bar's end), its speed at full strength (m/s), and how many times the
/// weight at which the bar starts to sing the player presses (new, never in a round).
const BOW_AT: f64 = 0.02;
const BOW_SPEED: f64 = 0.15;
const BOW_PRESS: f64 = 3.0;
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

/// The strongest pitch within a quarter of `f`, from `t0` to `t1` seconds (a long window, finely interpolated).
fn peak_near(x: &[f64], f: f64, t0: f64, t1: f64, fs: f64) -> f64 {
    let a = (t0 * fs) as usize;
    let b = ((t1 * fs) as usize).min(x.len());
    if b <= a + 100 {
        return f;
    }
    let seg = &x[a..b];
    let nn = seg.len() as f64;
    let vw: Vec<f64> = seg
        .iter()
        .enumerate()
        .map(|(i, v)| v * (0.5 - 0.5 * dmath::cos(2.0 * PI * i as f64 / nn)))
        .collect();
    let mut best = (0.0, f);
    let mut g = f * 0.75;
    let step = cents(2.0);
    while g < f * 1.25 {
        // the window's sum at g, its phase turned on sample by sample (and set afresh every 512)
        let w = 2.0 * PI * g / fs;
        let (cw, sw) = (dmath::cos(w), dmath::sin(w));
        let (mut re, mut im) = (0.0, 0.0);
        let (mut cr, mut ci) = (1.0, 0.0);
        for (i, v) in vw.iter().enumerate() {
            if i % 512 == 0 {
                (cr, ci) = (dmath::cos(w * i as f64), dmath::sin(w * i as f64));
            }
            re += v * cr;
            im += v * ci;
            (cr, ci) = (cr * cw - ci * sw, cr * sw + ci * cw);
        }
        let e = re * re + im * im;
        if e > best.0 {
            best = (e, g);
        }
        g *= step;
    }
    best.1
}

/// A drum's stroke: the sketch's `play_drum` (no wires), and the new buried beater; its left and right.
#[allow(clippy::too_many_lines)]
fn drum_lr(d: &DrumParts, play: &Play, f0: f64, rng: &mut Rng, fs: f64) -> (Vec<f64>, Vec<f64>) {
    let tech = play.technique;
    let mut q = *d;
    let on_rim = matches!(tech, Technique::Rimshot | Technique::CrossStick);
    if on_rim && q.rim_gain <= 0.0 {
        // a drum with no metal rim (the bass drum): its wooden hoop, struck with a stick
        (q.rim_gain, q.rim_f, q.rim_t60) = HOOP;
    }
    if play.mute == Mute::Muted {
        // a muffled stroke: a hand or a cloth on the head
        q.t60_01 *= 0.3;
        q.t60_hi *= 0.35;
        q.reso_t60 *= 0.35;
    }
    let body = drum(&q, f0, rng);
    let vel = strength(play.vel);
    let acc = strength(play.accent);
    let v0 = d.vmax * vel * (1.0 + 0.4 * acc) * (1.0 + 0.04 * rng.sym());
    // on the rim or the hoop a stick, unless another is asked
    let usual = if on_rim && d.rim_gain <= 0.0 {
        Mallet::Stick
    } else {
        d.mallet
    };
    let mal = hit(kind(play.mallet.unwrap_or(usual)), d.mallet_t);
    let mut pos = d.pos + 0.03 * rng.sym();
    if let Some(at) = play.position.filter(|x| x.is_finite()) {
        // 0 the centre (the sketch's "centre", 0.05 of the radius), 1 near the rim (its "edge", 0.85)
        let at = at.clamp(0.0, 1.0);
        pos = if at <= 0.0 {
            0.05
        } else if at >= 1.0 {
            0.85
        } else {
            0.05 + 0.8 * at
        };
    }
    let eref = probe(&body, mal, d.vmax, d.pos, fs);
    let one = |t: f64, v: f64, pos: f64, mal: Hit| Stroke {
        t,
        v,
        pos,
        ang: 0.0,
        mal,
        target: 0,
        leak: 0.0,
    };
    let mut asks = Asks::default();
    let brush = tech == Technique::BrushTap || (play.mallet == Some(Mallet::Brush) && tech == Technique::Normal);
    match tech {
        _ if brush => {
            // a brush tap: its wires land one after another
            let mw = hit(BRUSH_WIRE, 1.0);
            for _ in 0..14 {
                let t = 0.004 * rng.uni();
                let v = v0 * 0.7 * (0.6 + 0.8 * rng.uni());
                let at = (pos + 0.12 * rng.sym()).clamp(0.05, 0.95);
                asks.strokes.push(one(t, v, at, mw));
            }
            asks.strokes.sort_by(|a, b| a.t.total_cmp(&b.t));
        }
        Technique::Rimshot => {
            // a rimshot: the stick on the head by the rim and on the rim at once; with position 1 the rim alone
            let mut m1 = mal;
            m1.m *= 0.6;
            let mut m2 = hit(STICK_BUTT, 1.0);
            m2.m = mal.m * 0.5;
            if play.position.is_none_or(|x| x < 1.0) {
                asks.strokes.push(one(0.0, v0 * 1.1, 0.9, m1));
            }
            asks.strokes.push(Stroke {
                target: 1,
                ..one(0.0, v0 * 1.1, 1.0, m2)
            });
        }
        Technique::CrossStick => {
            // the stick laid on the head, its butt clicking on the rim
            asks.strokes.push(Stroke {
                target: 1,
                leak: 0.35,
                ..one(0.0, v0 * 0.6, 1.0, hit(STICK_BUTT, 1.0))
            });
        }
        Technique::Flam => {
            let g = 0.022 + 0.004 * rng.sym();
            asks.strokes.push(one(0.0, v0 * 0.35, pos + 0.05, mal));
            asks.strokes.push(one(g, v0, pos, mal));
        }
        Technique::Drag => {
            let g = 0.072 + 0.004 * rng.sym();
            asks.strokes.push(one(0.0, v0 * 0.32, pos + 0.05, mal));
            asks.strokes.push(one(0.032, v0 * 0.28, pos + 0.05, mal));
            asks.strokes.push(one(g, v0, pos, mal));
        }
        Technique::PressRoll => {
            // each hand's stroke pressed into the head, bouncing several times, faster and softer
            let rate = d.press_rate;
            let k = ((play.dur * rate).round() as usize).max(2);
            let nb = d.press_bounce as usize;
            for i in 0..k {
                let hand = i % 2;
                let t0 = i as f64 / rate + if hand == 1 { 0.005 } else { 0.0 } + 0.003 * rng.sym();
                let sw = swell_at(play, t0);
                let mut tb = t0;
                let mut gap = 0.020 + 0.003 * rng.sym();
                for b in 0..nb {
                    let v = v0
                        * sw
                        * dmath::pow(0.55, b as f64)
                        * if b == 0 { 1.0 } else { 1.4 }
                        * if hand == 1 { 0.92 } else { 1.0 };
                    if tb > play.dur {
                        break;
                    }
                    asks.strokes.push(one(
                        tb.max(0.0),
                        v.min(v0 * sw),
                        pos + if hand == 1 { 0.08 } else { 0.0 },
                        mal,
                    ));
                    tb += gap;
                    gap *= 0.78;
                }
            }
            asks.strokes.sort_by(|a, b| a.t.total_cmp(&b.t));
        }
        Technique::OpenRoll => {
            // two clean strokes a hand
            let rate = d.open_rate;
            let k = ((play.dur * rate).round() as usize).max(2);
            for i in 0..k {
                let hand = i % 2;
                let t0 = i as f64 / rate + if hand == 1 { 0.005 } else { 0.0 } + 0.003 * rng.sym();
                let sw = swell_at(play, t0);
                let hh = if hand == 1 { 0.93 } else { 1.0 };
                let pz = pos + if hand == 1 { 0.08 } else { 0.0 };
                asks.strokes.push(one(t0.max(0.0), v0 * sw * hh, pz, mal));
                asks.strokes.push(one(t0 + 0.5 / rate, v0 * sw * hh * 0.8, pz, mal));
            }
            asks.strokes.sort_by(|a, b| a.t.total_cmp(&b.t));
        }
        Technique::Roll => {
            asks.strokes = roll_strokes(play, d.roll_rate, v0, pos, mal, mal, rng, 0.05);
        }
        Technique::BrushSweep => {
            asks.sweeps.push(Sweep {
                t0: 0.0,
                t1: play.dur.max(0.0),
                amp: vel * d.sweep_amp * swell_at(play, 0.0),
                pos: 0.45,
            });
        }
        _ => {
            asks.strokes.push(one(0.0, v0, pos, mal));
            if tech == Technique::DeadStroke {
                // the beater left buried in the head: the head is damped where it lies, from the end of its touch
                asks.damps.push(Damp {
                    t: 0.006,
                    ramp: 0.01,
                    t60: 0.08,
                    shaped: Some((pos, 0.0)),
                });
            }
        }
    }
    if let Some(at) = stop_at(play).filter(|_| play.mute != Mute::Muted) {
        asks.damps.push(Damp {
            t: at,
            ramp: 0.03,
            t60: 0.1,
            shaped: None,
        });
    }
    let last = asks
        .strokes
        .iter()
        .map(|s| s.t)
        .fold(0.0, f64::max)
        .max(if tech == Technique::BrushSweep {
            play.dur.max(0.0)
        } else {
            0.0
        });
    let (l, r, _) = render(&body, &asks, last + body.max_len, rng, eref, false, fs);
    (l, r)
}

/// A wooden hoop's ring (how loud, its lowest pitch in Hz, how long it rings in s): the bass drum's, which has no
/// metal rim of its own. New, never in a round.
const HOOP: (f64, f64, f64) = (0.35, 330.0, 0.08);

/// The head's largest swing for the strongest stroke, the tension's reference (the sketch's probe).
fn probe(body: &Body, mal: Hit, v: f64, pos: f64, fs: f64) -> f64 {
    let asks = Asks {
        strokes: vec![Stroke {
            t: 0.0,
            v,
            pos,
            ang: 0.0,
            mal,
            target: 0,
            leak: 0.0,
        }],
        ..Asks::default()
    };
    let (_, _, e) = render(body, &asks, 0.03, &mut Rng::new(9), 0.0, true, fs);
    e.max(1e-30)
}

/// The drum's note: tuned to the note's pitch by a soft test stroke on the same drum (the same draw of its parts),
/// or at its own pitch.
fn drum_note(d: &DrumParts, play: &Play, variant: u64, fs: f64) -> Vec<f64> {
    let mut rng = Rng::new(seed(variant));
    let mut f = if d.tuned { hz(play.midi) } else { d.f };
    if d.tuned {
        let test = Play::plain(play.midi, 0.3, 0.3);
        let (l, _) = drum_lr(d, &test, f, &mut rng.clone(), fs);
        let heard = peak_near(&l, f, 0.25, 0.8, fs);
        f *= f / heard;
    }
    let (l, r) = drum_lr(d, play, f, &mut rng, fs);
    l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect()
}

/// The note `play` on the struck instrument `p`: `len` samples at sample rate `fs`, as repeat `variant` (each the
/// sketch's note of that number in a riff), mono.
pub fn note(p: &StruckParts, play: &Play, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    if !(play.midi.is_finite() && play.dur.is_finite()) || len == 0 {
        return vec![0.0; len];
    }
    let mut x = match p {
        StruckParts::Bar(b) => bar_note(b, play, variant, fs),
        StruckParts::Drum(d) => drum_note(d, play, variant, fs),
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
/// sketch's end (70 dB under its peak on a drum, 90 on a bar) and a quarter second of quiet.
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
        StruckParts::Drum(d) => {
            let mut slow = d.t60_01.max(d.t60_hi).max(d.reso_t60);
            if d.rim_gain > 0.0 {
                slow = slow.max(d.rim_t60);
            }
            if d.shell_gain > 0.0 && d.shell_ring {
                slow = slow.max(0.5);
            }
            if play.mute == Mute::Muted {
                slow *= 0.35;
            }
            held + (1.4 * slow + 0.6).min(d.max_len)
        }
    };
    secs.min(longest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::engine2::play::Swell;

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

    const MALLETS_ALL: [Mallet; 16] = [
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
    ];

    #[test]
    fn a_bar_rings_in_tune_and_a_low_one_longer() {
        for m in [48.0, 72.0] {
            let x = ring(&StruckParts::MA1, &Play::plain(m, 0.5, 0.7), 0, FS);
            let c = off(&x, hz(m), 0.05, 0.4, FS);
            assert!(c.abs() <= 3.0, "MIDI {m}: {c} cents");
        }
        let low = ring(&StruckParts::MA1, &Play::plain(48.0, 0.5, 0.7), 0, FS);
        let high = ring(&StruckParts::MA1, &Play::plain(72.0, 0.5, 0.7), 0, FS);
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
        let usual = ring(&StruckParts::MA1, &Play::plain(60.0, 0.5, 0.7), 0, FS);
        let middle = ring(&StruckParts::MA1, &p(0.0), 0, FS);
        assert!(
            second(&middle) + 15.0 < second(&usual),
            "{} vs {}",
            second(&middle),
            second(&usual)
        );
        let node = ring(&StruckParts::MA1, &p(0.64), 0, FS);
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
        let x = ring(&StruckParts::MA1, &roll, 0, FS);
        let one = ring(&StruckParts::MA1, &Play::plain(72.0, 2.0, 0.6), 0, FS);
        assert!(db(&x, 1.6, 1.9, FS) > db(&one, 1.6, 1.9, FS) + 20.0);
        assert!(db(&x, 1.6, 1.9, FS) > db(&x, 0.1, 0.4, FS) + 2.0);
        // ten strokes a second up here: the level dips between them
        let e: Vec<f64> = (0..40)
            .map(|k| db(&x, 0.5 + k as f64 * 0.025, 0.5 + (k + 1) as f64 * 0.025, FS))
            .collect();
        let rises = e.windows(2).filter(|w| w[1] > w[0] + 1.0).count();
        assert!((8..=13).contains(&rises), "{rises} strokes in a second");
    }

    #[test]
    fn a_dead_stroke_a_choke_and_a_clip_stop_the_bar() {
        let usual = ring(&StruckParts::MA1, &Play::plain(62.0, 0.4, 0.7), 0, FS);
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
            let x = ring(&StruckParts::MA1, &p, 0, FS);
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
        let x = ring(&StruckParts::MA1, &bowed, 0, FS);
        let f = hz(62.0);
        assert!((db(&x, 1.0, 1.2, FS) - db(&x, 1.7, 1.9, FS)).abs() < 1.0, "held");
        assert!(at(&x, f, 1.0, 1.9, FS) > top(&x, 3.6 * f, 4.4 * f, 1.0, 1.9) + 10.0);
        let struck = ring(&StruckParts::MA1, &Play::plain(62.0, 0.5, 0.7), 0, FS);
        let level = db(&x, 1.0, 1.9, FS) - db(&struck, 0.0, 0.1, FS);
        assert!((-12.0..0.0).contains(&level), "bowed {level} dB under a stroke");
        let shaft = Play {
            technique: Technique::Shaft,
            ..Play::plain(62.0, 0.5, 0.7)
        };
        let y = ring(&StruckParts::MA1, &shaft, 0, FS);
        assert!(at(&y, f, 0.02, 0.3, FS) + 25.0 < at(&struck, f, 0.02, 0.3, FS));
        assert!(db(&y, 0.0, 0.05, FS) > db(&struck, 0.0, 0.05, FS) - 20.0, "heard");
    }

    #[test]
    fn the_bass_drum_is_tuned_to_its_note_at_any_rate() {
        for fs in [48_000.0, 44_100.0] {
            for m in [33.0, 40.0] {
                let x = ring(&StruckParts::BD3, &Play::plain(m, 0.3, 0.3), 0, fs);
                let c = off(&x, hz(m), 0.25, 0.8, fs);
                assert!(c.abs() <= 10.0, "MIDI {m} at {fs}: {c} cents");
            }
        }
    }

    /// The pitch of the `k`-th half cycle of the drum's low ring (under 150 Hz), Hz.
    fn half_cycle(x: &[f64], k: usize, fs: f64) -> f64 {
        let a = 1.0 - dmath::exp(-2.0 * PI * 150.0 / fs);
        let mut z = x.to_vec();
        for _ in 0..4 {
            let mut s = 0.0;
            for v in &mut z {
                s += a * (*v - s);
                *v = s;
            }
        }
        let flips: Vec<usize> = (0..z.len() - 1).filter(|&i| (z[i] < 0.0) != (z[i + 1] < 0.0)).collect();
        0.5 * fs / (flips[k + 1] - flips[k]) as f64
    }

    #[test]
    fn a_hard_kick_starts_higher_than_a_soft_one() {
        let hard = Play {
            accent: 1.0,
            ..Play::plain(33.0, 0.5, 1.0)
        };
        let x = ring(&StruckParts::BD3, &hard, 0, FS);
        let y = ring(&StruckParts::BD3, &Play::plain(33.0, 0.3, 0.3), 0, FS);
        // the head's tension rises with its swing: the first full swing after the beater is the highest
        let (a, b) = (half_cycle(&x, 1, FS), half_cycle(&y, 1, FS));
        assert!(a > b * cents(50.0), "hard {a} Hz, soft {b} Hz");
        // and it settles on the note
        assert!((half_cycle(&x, 8, FS) / hz(33.0) - 1.0).abs() < 0.03);
    }

    #[test]
    fn the_kits_kick_is_its_own_drum_whatever_the_note() {
        let a = ring(&StruckParts::KICK, &Play::plain(36.0, 0.3, 0.8), 3, FS);
        let b = ring(&StruckParts::KICK, &Play::plain(35.0, 0.3, 0.8), 3, FS);
        assert_eq!(a, b);
        // its head set at 52.94 Hz sounds an A (55 Hz) with the far head and the air
        let c = off(
            &ring(&StruckParts::KICK, &Play::plain(36.0, 0.3, 0.3), 0, FS),
            55.0,
            0.1,
            0.4,
            FS,
        );
        assert!(c.abs() <= 10.0, "{c} cents");
    }

    #[test]
    fn muffled_buried_and_choked_kicks_are_shorter() {
        let usual = ring(&StruckParts::BD3, &Play::plain(33.0, 0.3, 0.8), 0, FS);
        for (tech, mute) in [
            (Technique::Normal, Mute::Muted),
            (Technique::DeadStroke, Mute::Open),
            (Technique::Normal, Mute::Choked),
        ] {
            let p = Play {
                technique: tech,
                mute,
                ..Play::plain(33.0, 0.1, 0.8)
            };
            let x = ring(&StruckParts::BD3, &p, 0, FS);
            assert!(
                db(&x, 0.15, 0.3, FS) + 10.0 < db(&usual, 0.15, 0.3, FS),
                "{tech:?} {mute:?}"
            );
        }
    }

    #[test]
    fn every_technique_and_mallet_is_finite_and_heard() {
        for parts in [StruckParts::MA1, StruckParts::BD3, StruckParts::KICK] {
            let m = if parts == StruckParts::MA1 { 62.0 } else { 36.0 };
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
    }

    #[test]
    fn odd_asks_stay_finite_and_end() {
        for parts in [StruckParts::MA1, StruckParts::BD3] {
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
    }

    #[test]
    fn a_note_rings_no_longer_than_its_length_says() {
        for parts in [StruckParts::MA1, StruckParts::BD3, StruckParts::KICK] {
            for m in [36.0, 48.0, 60.0, 84.0] {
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
    }

    #[test]
    fn the_same_note_twice_is_the_same_and_its_repeats_differ() {
        for parts in [StruckParts::MA1, StruckParts::BD3] {
            let p = Play::plain(45.0, 0.5, 0.7);
            let a = note(&parts, &p, 24_000, 1, FS);
            assert_eq!(a, note(&parts, &p, 24_000, 1, FS));
            assert_ne!(a, note(&parts, &p, 24_000, 2, FS));
        }
    }

    #[test]
    fn a_cut_note_fades_out() {
        let x = note(&StruckParts::MA1, &Play::plain(48.0, 1.0, 0.8), 4_800, 0, FS);
        assert_eq!(x.len(), 4_800);
        assert!(x[4_799].abs() < 1e-3 * x.iter().fold(0.0f64, |a, v| a.max(v.abs())));
    }
}

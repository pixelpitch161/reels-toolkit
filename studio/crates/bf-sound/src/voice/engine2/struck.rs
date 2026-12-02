//! The struck-body engine: the marimba's bars, built from their parts (Aedan's pick Ma1 of the bars and drums round,
//! 2026-11-27, kept in round 2; the sketch `bd.rs`, `bars1/sketches/`).
//!
//! A struck body is a set of its own ways of vibrating (modes), each a damped resonator with its pitch, how long it
//! rings, how much it moves where it is struck and how well it sends sound out: a tuned bar's four bending ways
//! (1 : 4 : 10 : about 18 of its note) and two twisting ways. The mallet is a mass on a nonlinear spring (Hunt and
//! Crossley): it hits the body at a speed, presses into it while the body moves under it, and leaves (eight steps a
//! sample while it touches). How soft it is and how hard it is played set how long it touches, so which modes it
//! reaches; where it lands sets which modes ring (a bar's centre leaves out its second mode). Then the marimba's tube
//! under its bar, a quarter wave long, driven by the bar and taking its energy (the bloom).
//!
//! One note at a time, at any sample rate, mono: the sketch's left and right over two (its per-mode stereo spread is
//! left to the voice's [`super::space::Space`]). Each note's repeat (`variant`) is the sketch's note of that number in
//! a riff: the same random draw of its parts (a bar's tuning a few cents off, a hand a hair uneven).

use bf_core::dmath::{self, PI};

use super::play::{Mallet, Mute, Play, Technique};

/// Which struck body, with its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StruckParts {
    /// A marimba (a bar with its tube for each note).
    Bar(BarParts),
}

impl StruckParts {
    /// MARIMBA, Ma1: concert rosewood, medium yarn mallets, softer on the low bars and harder on the high.
    pub const MA1: StruckParts = StruckParts::Bar(BarParts::MA1);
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
/// 0-16 as the sketch's; 17 the wooden kick beater, 18 the hand and 19 a mallet's shaft are new (never in a round).
/// The sticks' shoulder and butt (9, 15) and the hi-hat's foot (16) were the drums'; they keep their numbers.
const MALLETS: [(f64, f64, f64, f64, f64); 20] = [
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
/// has died away, at `fs`. Returns the left and right as the sketch has them.
#[allow(clippy::too_many_lines)]
fn render(body: &Body, asks: &Asks, len: f64, rng: &mut Rng, fs: f64) -> (Vec<f64>, Vec<f64>) {
    let strokes = &asks.strokes;
    let damps = &asks.damps;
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
    let mut felt_lp = 0.0;
    let mut peak_out = 0.0f64;
    let mut quiet = 0usize;
    let last_event = strokes.iter().map(|s| s.t).fold(0.0, f64::max);
    let bow_end = asks.bow.iter().map(|b| b.t1 + 0.1).fold(0.0, f64::max);
    let mut extra_t = vec![0.0; nm];
    let mut bow_y = 0.0;
    let mut end = n;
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
            for k in 0..nm {
                let sg = sig0[k] + extra_t[k];
                let s = C::new(-sg, w0[k]);
                p[k] = s.exp_of(h);
                c[k] = C::new(p[k].re - 1.0, p[k].im).div(s);
                ps[k] = s.exp_of(hs);
                cs[k] = C::new(ps[k].re - 1.0, ps[k].im).div(s);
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
        // a force that is not a contact: the bow
        force.fill(0.0);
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
        if t > last_event + 0.05 && t > bow_end {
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
    if let Some(at) = stop_at(play) {
        asks.damps.push(Damp {
            t: at,
            ramp: 0.02,
            t60: 0.08,
        });
    }
    let last = asks
        .strokes
        .iter()
        .map(|s| s.t)
        .fold(0.0, f64::max)
        .max(asks.bow.as_ref().map_or(0.0, |b| b.t1));
    let (l, r) = render(&body, &asks, last + body.max_len, rng, fs);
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

/// The note `play` on the struck instrument `p`: `len` samples at sample rate `fs`, as repeat `variant` (each the
/// sketch's note of that number in a riff), mono.
pub fn note(p: &StruckParts, play: &Play, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    if !(play.midi.is_finite() && play.dur.is_finite()) || len == 0 {
        return vec![0.0; len];
    }
    let mut x = match p {
        StruckParts::Bar(b) => bar_note(b, play, variant, fs),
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
    fn every_technique_and_mallet_is_finite_and_heard() {
        let parts = StruckParts::MA1;
        let m = 62.0;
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
        let parts = StruckParts::MA1;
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

    #[test]
    fn a_note_rings_no_longer_than_its_length_says() {
        let parts = StruckParts::MA1;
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

    #[test]
    fn the_same_note_twice_is_the_same_and_its_repeats_differ() {
        let parts = StruckParts::MA1;
        let p = Play::plain(45.0, 0.5, 0.7);
        let a = note(&parts, &p, 24_000, 1, FS);
        assert_eq!(a, note(&parts, &p, 24_000, 1, FS));
        assert_ne!(a, note(&parts, &p, 24_000, 2, FS));
    }

    #[test]
    fn a_cut_note_fades_out() {
        let x = note(&StruckParts::MA1, &Play::plain(48.0, 1.0, 0.8), 4_800, 0, FS);
        assert_eq!(x.len(), 4_800);
        assert!(x[4_799].abs() < 1e-3 * x.iter().fold(0.0f64, |a, v| a.max(v.abs())));
    }
}

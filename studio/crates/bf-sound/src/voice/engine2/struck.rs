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
//!
//! The vibraphone (Vb1, 2026-12-22) is the same engine with aluminium bars and what a vibraphone has besides
//! ([`VibesParts`]): the motor's discs turning in the tube mouths ([`Motor`]), the damper bar's felt under the pedal,
//! a bar bent by a hard mallet dragged on it, the bar's two-octave harmonic, and a mallet, a hand or the felt each
//! stopping it its own way. A marimba has none of these and comes out as it did, to the bit.

use bf_core::dmath::{self, PI};

use super::play::{Bend, Mallet, Mute, Play, Swell, Technique, Vibrato};
use super::synth_drums::{DRAG_LEAD, FLAM_LEAD};

/// Which struck body, with its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StruckParts {
    /// A marimba or a vibraphone (a bar with its tube for each note), or a glockenspiel (a steel bar on a shallow
    /// case).
    Bar(BarParts),
}

impl StruckParts {
    /// MARIMBA, Mc: concert rosewood ringing as long as a real bar, medium yarn mallets, softer on the low bars and
    /// harder on the high, the wood's knock, every stroke its own.
    pub const MC: StruckParts = StruckParts::Bar(BarParts::MC);
    /// GLOCKENSPIEL, Gk1: thick steel bars that ring for seconds, hard plastic balls, no tubes, a shallow wooden case.
    pub const GK1: StruckParts = StruckParts::Bar(BarParts::GK1);
    /// VIBRAPHONE, Vb1: a concert vibraphone, F3 to F6: aluminium bars ringing for many seconds over closed tubes,
    /// medium cord mallets, a slow motor, the pedal.
    pub const VB1: StruckParts = StruckParts::Bar(BarParts::VB1);
}

/// A marimba's bars: the sketch's settings and the marimba round 2's; a vibraphone's with [`BarParts::vibes`].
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
    /// What a vibraphone has besides (none: a marimba).
    pub vibes: Option<VibesParts>,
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

/// What a vibraphone has that a marimba has not: discs turning in the tube mouths, a damper bar under a pedal, and
/// thin metal bars that a pressed mallet can bend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibesParts {
    /// The motor as it runs with none asked: its waves a second (two a turn of the discs) and how deep they go (0
    /// the discs standing open, 1 the tubes shut at every wave).
    pub motor_hz: f64,
    pub motor_depth: f64,
    /// The cents of an asked [`Vibrato`] that shut the tubes all the way.
    pub motor_full: f64,
    /// How much of the tube is left with its disc flat across it.
    pub shut: f64,
    /// How far the open tube pulls the bar's note, cents.
    pub pull: f64,
    /// How much longer than at 262 Hz a bar may ring, s, on a note let ring (its longest, end to end).
    pub longest: f64,
    /// The damper bar's felt: the ring it leaves the lowest bar (F3) and the highest (F6), s.
    pub felt: [f64; 2],
    /// A mallet or a finger pressed on a ringing bar (a choke): the ring it leaves, s.
    pub press: f64,
    /// The hand lying on the bar as it is struck: the ring it leaves, s.
    pub hand: f64,
    /// How much faster the felt, the mallet and the hand stop a higher mode: its ratio to the note to this power.
    pub soft: f64,
    /// The dragged mallet's bend: the ring it leaves the note at the full half step, and the higher modes, s.
    pub drag: f64,
    pub drag_high: f64,
    /// The soft mallet's touch as a part of the marimba's softest (a vibraphonist's soft cord is firmer: on thin metal
    /// that ringed yarn would hardly speak up high).
    pub cord: f64,
    /// What a mallet landing on a bar that still rings leaves of its ring.
    pub lands: f64,
    /// The level by pitch: the whole note times (its frequency / 523 Hz) to this power.
    pub even: f64,
    /// A harmonic's level over the plain stroke's (the finger takes the note itself away).
    pub harmonic: f64,
    /// The bow: pressed as a bar ringing this long would need, s, and its speed at full strength, m/s.
    pub bow_ring: f64,
    pub bow_speed: f64,
}

impl BarParts {
    /// Vb1: a concert vibraphone's aluminium bar. It rings about twice as long as rosewood at C4 and falls off more
    /// slowly up the keyboard (measured bars lose a thousandth of their energy a turn: 15 s to -60 dB at F3), its
    /// first three ways of bending tuned 1 : 4 : 10, the fourth and the twist weak; no wood in the strike, so no
    /// knock; a narrower tube, closed at its foot; medium cord mallets, nearly alike all the way up.
    pub const VB1: BarParts = BarParts {
        name: "Vb1",
        t60: 11.0,
        t60_exp: 0.65,
        t60_max: 16.0,
        mass: 0.9,
        tube_q: 14.0,
        tube_gain: 2.0,
        tube_drain: 0.85,
        tune_err2: 2.0,
        tune_err3: 5.0,
        tune3_top: 90.0,
        out: [0.6, 0.85, 0.9, 0.35],
        tors: 0.2,
        grade: 0.45,
        tilt: 0.0,
        mallet: Mallet::MediumYarn,
        mallet_hi: Mallet::MediumYarn,
        pos: 0.42,
        yoff: 0.1,
        edge_pos: 0.06,
        vmax: 2.6,
        roll_lo: 8.0,
        roll_hi: 11.0,
        dead_t60: 0.11,
        gain: 1.0,
        mallet_t: 1.0,
        roll_hz: 700.0,
        roll: 0.8,
        lift_hz: 100.0,
        lift: 0.0,
        losses: 0.45,
        knock: 0.0,
        knock_x: 6.0,
        knock_lo: 1500.0,
        knock_lp: 3000.0,
        vel_jit: 0.06,
        pos_jit: 0.03,
        hands: [0.96, 1.04],
        vibes: Some(VibesParts {
            motor_hz: 4.6,
            motor_depth: 0.4,
            motor_full: 25.0,
            shut: 0.1,
            pull: 1.5,
            longest: 12.0,
            felt: [0.2, 0.12],
            press: 0.08,
            hand: 0.28,
            soft: 0.35,
            drag: 5.0,
            drag_high: 0.12,
            cord: 0.6,
            lands: 0.35,
            even: -0.25,
            harmonic: 2.0,
            bow_ring: 1.3,
            bow_speed: 0.2,
        }),
        steel: None,
    };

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
        vibes: None,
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

/// The motor as a note hears it: the discs in the tube mouths, from the note's start on. A disc turned flat shuts its
/// tube and turned on edge opens it, twice a turn, so the bar's note comes and goes in waves while its higher modes,
/// which the tube hardly feeds, stay as they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motor {
    /// Where in a wave the discs are at the note's start: 0 open, 0.5 shut, 1 open again.
    pub at: f64,
    /// How far they shut the tubes, 0 (standing open) to 1.
    pub depth: f64,
    /// Waves a second: `from` until `wait` seconds in, then in a straight line to `to` over the next `over` seconds.
    pub from: f64,
    pub to: f64,
    pub wait: f64,
    pub over: f64,
}

/// The fastest a motor turns, waves a second.
const MOTOR_TOP: f64 = 12.0;
/// How long a motor switched on takes to come up to speed, s.
const MOTOR_SPIN: f64 = 0.5;
/// Where a stroke finds the discs with no motor given: a hair before they stand open, so that every note starts at its
/// full tone and the notes of a chord wave together.
const MOTOR_START: f64 = 0.94;

impl Motor {
    /// Switched off, its discs standing open: a straight, steady tone.
    pub const OFF: Motor = Motor {
        at: 0.0,
        depth: 0.0,
        from: 0.0,
        to: 0.0,
        wait: 0.0,
        over: 0.0,
    };

    /// Turning at `hz` waves a second, `depth` deep.
    pub fn steady(hz: f64, depth: f64) -> Motor {
        Motor {
            at: MOTOR_START,
            depth,
            from: hz,
            to: hz,
            wait: 0.0,
            over: 0.0,
        }
    }

    /// The motor a note asks for: none asked, the instrument's own; 0 cents (or 0 waves a second) switched off. With a
    /// `wait` the discs stand open until then and come up to speed in half a second.
    fn asked(v: &VibesParts, vibrato: Option<Vibrato>) -> Motor {
        let Some(ask) = vibrato else {
            return Motor::steady(v.motor_hz, v.motor_depth);
        };
        let hz = strength(ask.hz).clamp(0.0, MOTOR_TOP);
        let depth = (strength(ask.cents).abs() / v.motor_full).min(1.0);
        if hz <= 0.0 || depth <= 0.0 {
            return Motor::OFF;
        }
        let wait = strength(ask.wait).max(0.0);
        if wait > 0.0 {
            Motor {
                at: 0.0,
                depth,
                from: 0.0,
                to: hz,
                wait,
                over: MOTOR_SPIN,
            }
        } else {
            Motor::steady(hz, depth)
        }
    }

    /// How many waves have passed `t` seconds in, from the discs' place at the start.
    pub fn waves(&self, t: f64) -> f64 {
        let held = t.min(self.wait);
        let rising = (t - self.wait).clamp(0.0, self.over);
        let rest = (t - self.wait - self.over).max(0.0);
        let climb = if self.over > 0.0 {
            self.from * rising + (self.to - self.from) * rising * rising / (2.0 * self.over)
        } else {
            0.0
        };
        self.at + self.from * held + climb + self.to * rest
    }

    /// How open the tubes are at `t` seconds, 1 (open) to 0 (shut), whatever the depth.
    pub fn open(&self, t: f64) -> f64 {
        let c = dmath::cos(PI * self.waves(t));
        c * c
    }

    /// The same motor `t` seconds on, for a note struck then: one motor turns under every bar.
    pub fn later(&self, t: f64) -> Motor {
        let done = if self.over > 0.0 {
            ((t - self.wait) / self.over).clamp(0.0, 1.0)
        } else if t < self.wait {
            0.0
        } else {
            1.0
        };
        Motor {
            at: self.waves(t).rem_euclid(1.0),
            depth: self.depth,
            from: self.from + (self.to - self.from) * done,
            to: self.to,
            wait: (self.wait - t).max(0.0),
            over: self.over * (1.0 - done),
        }
    }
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
    /// How much faster a higher mode goes: its ratio to the first to this power (0: all alike).
    soft: f64,
}

/// A bow drawn on the body at `pos` from `t0` to `t1`: its speed (m/s) and its weight (N), and a swell of its speed.
#[derive(Clone, Debug)]
struct Bow {
    t0: f64,
    t1: f64,
    pos: f64,
    speed: f64,
    weight: f64,
    swell: Option<Swell>,
    /// The bow is lifted off the bar still moving, and the bar rings on (else it stops on the bar, which stops too).
    lifted: bool,
}

/// What moves under a ringing vibraphone bar: the motor, and a mallet dragged on the bar.
#[derive(Clone, Debug)]
struct Live {
    parts: VibesParts,
    /// The bar's own ring over the ring it has with its tube open ([`BarParts::tube_drain`]).
    drain: f64,
    motor: Motor,
    /// The pitch the note asks for over time, and how far over its written pitch its bar is.
    slide: Slide,
    /// When a mallet lands on the bar again while it rings.
    again: Vec<f64>,
}

/// How long a mallet landing on a ringing bar takes to hush it, s, just before it strikes.
const LANDS_OVER: f64 = 0.008;

/// The pitch of a note that is bent, as its [`Play`] asks: a scoop into it and a bend of it.
#[derive(Clone, Copy, Debug)]
struct Slide {
    scoop: Option<Bend>,
    bend: Option<Bend>,
    /// How many cents over the written note its bar sounds: a pressed mallet can only make a bar sink, so a note that
    /// ends up over the written one is the bar up there, held down and let go.
    bar: f64,
}

/// The most a dragged mallet makes a bar sink, cents.
const DRAG_MOST: f64 = 100.0;

impl Slide {
    fn of(play: &Play) -> Slide {
        let real = |b: &Bend| b.cents.is_finite() && b.at.is_finite() && b.over.is_finite() && b.cents != 0.0;
        let (scoop, bend) = (play.scoop.filter(real), play.bend.filter(real));
        let top = |b: Option<Bend>| b.map_or(0.0, |b| b.cents.clamp(0.0, DRAG_MOST));
        Slide {
            scoop,
            bend,
            bar: top(scoop).max(top(bend)),
        }
    }

    fn still(&self) -> bool {
        self.scoop.is_none() && self.bend.is_none()
    }

    /// How far the bar is made to sink at `t` seconds, cents (0 to [`DRAG_MOST`]).
    fn sinks(&self, t: f64) -> f64 {
        let done = |b: Bend| smooth((t - b.at) / b.over.max(0.01));
        let asked =
            self.scoop.map_or(0.0, |b| b.cents * (1.0 - done(b))) + self.bend.map_or(0.0, |b| b.cents * done(b));
        (self.bar - asked).clamp(0.0, DRAG_MOST)
    }
}

impl Live {
    /// How much of the tubes sounds at `t` seconds: all of it with the discs on edge, [`VibesParts::shut`] of it with
    /// them flat (the narrowest gap already lets much past, so the tube comes and goes as smoothly as a sine), as far
    /// between as the motor is deep.
    fn gate(&self, t: f64) -> f64 {
        if self.motor.depth <= 0.0 {
            return 1.0;
        }
        1.0 - self.motor.depth * (1.0 - self.parts.shut) * (1.0 - self.motor.open(t))
    }

    /// What the tubes and a dragged mallet do to the bar at `t` seconds: the first mode loses less with its tube shut
    /// and sits a hair lower; the mallet makes the bar sink and takes its higher modes first (they are gone in a tenth
    /// of a second: the tone darkens), then the note, the more the further it is dragged.
    fn under(&self, t: f64, sig0: &[f64], w0: &[f64], extra: &mut [f64], w: &mut [f64]) {
        let sinks = if self.slide.still() { 0.0 } else { self.slide.sinks(t) };
        let down = cents(-sinks);
        for (wk, w0k) in w.iter_mut().zip(w0) {
            *wk = w0k * down;
        }
        let shut = 1.0 - self.gate(t);
        if shut > 0.0 {
            w[0] *= cents(-self.parts.pull * shut);
            // the shut tube takes nothing from the bar
            extra[0] -= sig0[0] * (1.0 - self.drain) * shut;
        }
        if self.again.iter().any(|s| (s - LANDS_OVER..*s).contains(&t)) {
            let loss = -dmath::ln(self.parts.lands) / LANDS_OVER;
            for ex in extra.iter_mut() {
                *ex = ex.max(loss);
            }
        }
        if sinks > 0.0 {
            let on = smooth(sinks / 20.0);
            let deep = sinks / DRAG_MOST;
            for (k, (ex, s0)) in extra.iter_mut().zip(sig0).enumerate() {
                let press = if k == 0 {
                    6.91 / self.parts.drag * deep
                } else {
                    6.91 / self.parts.drag_high * on
                };
                *ex = ex.max((press - s0).max(0.0));
            }
        }
    }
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
    /// A vibraphone's motor and bend (none: a marimba).
    live: Option<Live>,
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
    // each mode's pitch as it is now (a dragged mallet makes it sink, the open tube pulls it a hair)
    let mut w = w0.clone();
    let mut pitch_for = w0.clone();
    // how much faster each damper stops each mode (1: alike)
    let faster: Vec<Vec<f64>> = damps
        .iter()
        .map(|d| {
            w0.iter()
                .map(|wk| {
                    if d.soft == 0.0 {
                        1.0
                    } else {
                        dmath::pow(wk / w0[0], d.soft)
                    }
                })
                .collect()
        })
        .collect();
    // how open the discs leave the tubes, now and a step a sample toward the next block's
    let (mut gate, mut gate_step) = (1.0f64, 0.0f64);
    let mut bow_y = 0.0;
    let mut end = n;
    let mut died = false;
    for i in 0..n {
        let t = i as f64 * h;
        if i % blk == 0 {
            // the block's losses (dampers)
            extra_t.fill(0.0);
            for (d, fast) in damps.iter().zip(&faster) {
                if t >= d.t {
                    let r = smooth((t - d.t) / d.ramp.max(1e-3));
                    if r <= 0.0 {
                        continue;
                    }
                    let target = 6.91 / d.t60;
                    for k in 0..nm {
                        let ex = (target * fast[k] - sig0[k]).max(0.0) * r;
                        if ex > extra_t[k] {
                            extra_t[k] = ex;
                        }
                    }
                }
            }
            if let Some(v) = &asks.live {
                v.under(t, &sig0, &w0, &mut extra_t, &mut w);
                gate = v.gate(t);
                gate_step = (v.gate(t + blk as f64 * h) - gate) / blk as f64;
            }
            // the steps' coefficients, worked out again only when the losses (or the pitch) changed (the same numbers
            // give the same coefficients: a long ring with no damper takes them once)
            if extra_t != steps_for || w != pitch_for {
                for k in 0..nm {
                    let sg = sig0[k] + extra_t[k];
                    let s = C::new(-sg, w[k]);
                    p[k] = s.exp_of(h);
                    c[k] = C::new(p[k].re - 1.0, p[k].im).div(s);
                    ps[k] = s.exp_of(hs);
                    cs[k] = C::new(ps[k].re - 1.0, ps[k].im).div(s);
                }
                steps_for.clone_from(&extra_t);
                pitch_for.clone_from(&w);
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
                let drawn = b.speed * b.swell.map_or(1.0, |s| swell_now(s, t));
                let going = if b.lifted { smooth((t - b.t0) / 0.08) } else { on };
                let f = bow_force(drawn * going.sqrt(), v_free, y, weight, &mut bow_y, rng);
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
                // (a disc across the mouth shuts the tube off from the bar and from the room)
                zt[ti] = pt[ti].mul(zt[ti]).add(ct[ti].scale(tube_in[ti] * src * gate));
                l += tube_l[ti] * zt[ti].re * gate;
                r += tube_r[ti] * zt[ti].re * gate;
            }
            gate += gate_step;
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

/// A marimba's (or a vibraphone's) bar of note `midi` with its tube.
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
        max_len: (t60(f1) * 1.6 + 0.3).min(p.vibes.map_or(8.0, |v| v.longest)),
        gain: p.gain * p.vibes.map_or(1.0, |v| dmath::pow(f1 / 523.0, v.even)),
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
        Some(s) => swell_now(s, t),
        None => 1.0,
    }
}

/// Where the swell `s` is at `t` seconds.
fn swell_now(s: Swell, t: f64) -> f64 {
    s.from + (s.to - s.from) * smooth(t / s.over.max(1e-3))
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

/// What a caller can give a note beside its [`Play`]: a motor already turning, and more strokes on the same bar.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct More<'a> {
    /// The vibraphone's motor as it is when the note starts (none: the one the note's vibrato asks for). Notes that
    /// share one motor ([`Motor::later`]) wave together.
    pub motor: Option<Motor>,
    /// The bar's strokes, each its time (seconds from the note's start) and its strength (none: one, on the start). A
    /// bar struck again while it rings goes on from where it is, as a real one does.
    pub strokes: &'a [(f64, f64)],
}

/// The felt of a vibraphone's damper bar on a bar sounding `f` (its ring to -60 dB, s): longer on the big low bars.
fn felt_of(v: &VibesParts, f: f64) -> f64 {
    let (low, high) = (hz(53.0), hz(89.0));
    let up = (dmath::ln(f / low) / dmath::ln(high / low)).clamp(0.0, 1.0);
    v.felt[0] * dmath::pow(v.felt[1] / v.felt[0], up)
}

/// How a vibraphone's bar (of ring `free` left alone, sounding `f`) is stopped: the pedal's damper bar, a mallet, a
/// finger or a hand, as its [`Play`] asks.
fn vibes_damps(v: &VibesParts, play: &Play, f: f64, free: f64) -> Vec<Damp> {
    let dur = strength(play.dur).max(0.0);
    let felt = felt_of(v, f);
    let mut out = Vec::new();
    let mut stop = |t: f64, ramp: f64, t60: f64| {
        out.push(Damp {
            t,
            ramp,
            t60,
            soft: v.soft,
        });
    };
    // the pedal: up, the felt meets the bar as the note ends; down, it stays off until the pedal comes up; part way it
    // brushes the bar from the note's end on
    let down = strength(play.pedals.sustain).clamp(0.0, 1.0);
    if down < PEDAL_DOWN {
        let part = down / PEDAL_DOWN;
        stop(dur, FELT_LANDS, felt * dmath::pow((free / felt).max(1.0), part));
    }
    if let Some(up) = play.pedals.lift.filter(|u| u.is_finite()) {
        stop(up.max(dur), FELT_LANDS, felt);
    }
    match play.mute {
        Mute::Open => {}
        Mute::Choked => stop(dur, 0.02, v.press),
        Mute::Clipped => stop(0.02, 0.02, v.press),
        // (every other mute is a hand on the bar as it is struck)
        _ => {
            stop(0.0, 0.004, v.hand);
            stop(dur, 0.02, v.press);
        }
    }
    out
}

/// From this far down the pedal holds the felt clear of the bars (as the piano's).
const PEDAL_DOWN: f64 = 0.9;
/// How long the damper bar takes to press its felt home, s.
const FELT_LANDS: f64 = 0.04;

/// The bar's stroke: the sketch's `play_marimba`, and the new shaft click and bowed bar (worked out as far as a note
/// kept to `keep` samples needs), and a vibraphone's motor, pedal, bend and harmonic.
fn bar_note(p: &BarParts, play: &Play, more: &More, variant: u64, keep: usize, fs: f64) -> Vec<f64> {
    let slide = Slide::of(play);
    // (a vibraphone's note that is let up to a higher pitch is played on the bar up there)
    let midi = play.midi + if p.vibes.is_some() { slide.bar / 100.0 } else { 0.0 };
    // the bar is the same bar every time (its tuning drawn from its note); the stroke differs every time (its
    // strength, spot, hand and knock drawn from the stroke's number, its note and its strength)
    let sixteenths = (midi * 16.0).round() as u64;
    let stroke = variant.wrapping_mul(7919)
        ^ sixteenths.wrapping_mul(131)
        ^ ((strength(play.vel) * 1000.0).round() as u64).wrapping_mul(17);
    let mut rng = Rng::new(seed(stroke));
    let rng = &mut rng;
    let mut own = Rng::new(seed(sixteenths.wrapping_add(10_000)));
    let mut body = match &p.steel {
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
    let struck_with = asked.unwrap_or_else(|| kind(p.mallet));
    let cord = p
        .vibes
        .filter(|_| struck_with == kind(Mallet::SoftYarn))
        .map_or(1.0, |v| v.cord);
    let mal = hit(struck_with, p.mallet_t * reg * hand * cord);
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
    if let Some(v) = &p.vibes {
        if let Technique::Harmonic(_) = tech {
            // a finger on the bar's middle and the mallet at its end: the ways of bending that move the middle (the
            // note's own first) are stopped, and the second, still there, rings on two octaves up
            pos = p.edge_pos + 0.01 * rng.sym();
            for md in &mut body.modes {
                if shape_of(md, 0.5, 0.3).0.abs() > 0.1 {
                    md.t60 = md.t60.min(0.05);
                }
            }
            body.gain *= v.harmonic;
        }
        let motor = more.motor.unwrap_or_else(|| Motor::asked(v, play.vibrato));
        asks.live = Some(Live {
            parts: *v,
            drain: p.tube_drain,
            motor,
            slide,
            again: Vec::new(),
        });
    }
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
            let (full, ring) = p.vibes.map_or((BOW_SPEED, BOW_RING), |v| (v.bow_speed, v.bow_ring));
            let speed = full * (0.3 + 0.7 * vel);
            let weight = body.modes.first().map_or(0.0, |m1| {
                let at = beam(1, BOW_AT);
                let meff = m1.mass / (at * at);
                let need = 2.0 * 6.91 / m1.t60.min(ring) * meff * (V0 + speed) * (V0 + speed) / ((MU_S - MU_D) * V0);
                BOW_PRESS * need * (1.0 + 0.4 * acc)
            });
            asks.bow = Some(Bow {
                t0: 0.0,
                t1: play.dur.max(0.1),
                pos: BOW_AT,
                speed,
                weight,
                swell: play.swell.filter(|_| p.vibes.is_some()),
                lifted: p.vibes.is_some(),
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
                    soft: p.vibes.map_or(0.0, |v| v.soft),
                });
            }
        }
    }
    // the caller's own strokes on the bar; or a vibraphonist's grace strokes before the main one, timed as a drum's
    let several: Vec<(f64, f64)> = match tech {
        _ if !more.strokes.is_empty() => more.strokes.to_vec(),
        Technique::Flam if p.vibes.is_some() => vec![(0.0, 0.4 * vel), (FLAM_LEAD, vel)],
        Technique::Drag if p.vibes.is_some() => {
            vec![(0.0, 0.42 * vel), (0.5 * DRAG_LEAD, 0.34 * vel), (DRAG_LEAD, vel)]
        }
        _ => Vec::new(),
    };
    if let Some(first) = asks.strokes.first().cloned().filter(|_| !several.is_empty()) {
        // (each stroke a little its own way)
        asks.strokes = several
            .iter()
            .filter(|(t, v)| t.is_finite() && v.is_finite())
            .map(|(t, v)| Stroke {
                t: t.max(0.0),
                v: first.v / vel.max(1e-3) * v * (1.0 + p.vel_jit * rng.sym()),
                pos: (first.pos + p.pos_jit * rng.sym()).clamp(0.02, 0.98),
                ..first.clone()
            })
            .collect();
        asks.strokes.sort_by(|a, b| a.t.total_cmp(&b.t));
    }
    if let Some(live) = &mut asks.live {
        live.again = asks.strokes.iter().skip(1).map(|s| s.t).collect();
    }
    match &p.vibes {
        Some(v) => {
            let (f, free) = body.modes.first().map_or((hz(midi), p.t60), |m| (m.f, m.t60));
            asks.damps.extend(vibes_damps(v, play, f, free));
        }
        // a cloth laid on a glockenspiel's bars, from the stroke on
        None if p.steel.is_some() && play.mute == Mute::Muted => asks.damps.push(Damp {
            t: 0.0,
            ramp: 0.01,
            t60: CLOTH_T60,
            soft: 0.0,
        }),
        None => {
            if let Some(at) = stop_at(play) {
                asks.damps.push(Damp {
                    t: at,
                    ramp: 0.02,
                    t60: p.steel.map_or(0.08, |s| s.damp),
                    soft: 0.0,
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
            soft: 0.0,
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
    note_with(p, play, &More::default(), len, variant, fs)
}

/// As [`note`], with `more`: a motor that is already turning, strokes that follow one another on the same bar.
pub fn note_with(p: &StruckParts, play: &Play, more: &More, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    if !(play.midi.is_finite() && play.dur.is_finite()) || len == 0 {
        return vec![0.0; len];
    }
    let (mut x, fade) = match p {
        // (a vibraphone's bar rings on at nearly its full level: it takes a longer fade)
        StruckParts::Bar(b) => (
            bar_note(b, play, more, variant, len, fs),
            if b.vibes.is_some() { 0.04 } else { 0.01 },
        ),
    };
    if x.len() > len {
        // cut before it has died away: a short fade, so the cut does not click
        let nf = ((fade * fs) as usize).min(len);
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
            match &b.vibes {
                Some(v) => vibes_ring(b, v, play, f, t60, held),
                None => held + (t60 * 1.6 + 0.3).min(8.0),
            }
        }
    };
    secs.min(longest)
}

/// How long a vibraphone's note rings, s: until whatever stops it first has (the felt, a mallet, a hand) or, let
/// ring, as long as its bar does; its last stroke `held` seconds in. (Far under its lowest bar the tube's own ring is
/// the longer one.)
fn vibes_ring(b: &BarParts, v: &VibesParts, play: &Play, f: f64, t60: f64, held: f64) -> f64 {
    let free = held + (t60 * 1.6 + 0.3).min(v.longest);
    let dead = (play.technique == Technique::DeadStroke).then_some((0.014, b.dead_t60));
    let tube = 2.2 * b.tube_q / f;
    vibes_damps(v, play, f, t60)
        .iter()
        .map(|d| (d.t + d.ramp, d.t60))
        .chain(dead)
        .map(|(t, t60)| t.max(held) + t60.max(tube) * 1.6 + 0.35)
        .fold(free, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth;
    use crate::voice::engine2::play::Pedals;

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
        every_way_is_heard(StruckParts::VB1, 62.0);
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
        odd_asks_end(StruckParts::VB1);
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
        let (mc, gk1, vb1) = (StruckParts::MC, StruckParts::GK1, StruckParts::VB1);
        let all = [36.0, 48.0, 60.0, 84.0];
        let (wood, thin) = (all.map(|m| (mc, m)), all.map(|m| (vb1, m)));
        for (parts, m) in wood.into_iter().chain(thin).chain([(gk1, 84.0)]) {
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
        for parts in [StruckParts::MC, StruckParts::VB1] {
            let p = Play::plain(45.0, 0.5, 0.7);
            let a = note(&parts, &p, 24_000, 1, FS);
            assert_eq!(a, note(&parts, &p, 24_000, 1, FS));
            assert_ne!(a, note(&parts, &p, 24_000, 2, FS));
        }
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
                for parts in [StruckParts::MC, StruckParts::VB1] {
                    let p = Play::plain(m, 0.5, 0.7);
                    let x = ring(&parts, &p, v, FS);
                    assert!(x.iter().all(|s| s.is_finite() && s.abs() < 20.0), "{m} {v}");
                }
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

    // -------------------------------------------------------------------------------------------- the vibraphone

    const VB: StruckParts = StruckParts::VB1;

    /// The motor switched off.
    const STILL: Option<Vibrato> = Some(Vibrato {
        cents: 0.0,
        hz: 0.0,
        wait: 0.0,
    });

    /// A bar let ring (the pedal down), the motor off.
    fn rung(m: f64) -> Play {
        Play {
            pedals: Pedals::SUSTAIN,
            vibrato: STILL,
            ..Play::plain(m, 0.5, 0.7)
        }
    }

    /// How long the partial at `f` takes to fall 60 dB, from its fall from `a` to `b` seconds.
    fn t60_of(x: &[f64], f: f64, a: f64, b: f64) -> f64 {
        let w = 0.2 * (b - a);
        60.0 * (b - a) / (at(x, f, a, a + w, FS) - at(x, f, b, b + w, FS))
    }

    #[test]
    fn a_vibraphone_bar_is_in_tune_and_rings_for_seconds() {
        for m in [53.0, 60.0, 67.0, 72.0, 79.0, 84.0, 89.0] {
            let x = ring(&VB, &rung(m), 0, FS);
            let c = fine(&x, hz(m), 12.0, 0.5, 0.3, 1.3);
            assert!(c.abs() <= 2.5, "MIDI {m}: {c} cents");
            // its first three ways of bending 1 : 4 : 10
            let near = |r: f64, a: f64, b: f64| fine(&x, r * hz(m), 60.0, 1.0, a, b);
            assert!(m > 84.0 || near(4.0, 0.02, 0.3).abs() < 14.0, "MIDI {m}: its second");
            assert!(m > 65.0 || near(10.0, 0.01, 0.15).abs() < 25.0, "MIDI {m}: its third");
        }
        // the ring to -60 dB: twelve seconds and more on the lowest bar, about three on the highest, the marimba's far
        // shorter; the overtones gone sooner
        let t = |p: &StruckParts, m: f64| t60_of(&ring(p, &rung(m), 0, FS), hz(m), 0.5, 2.0);
        let (low, mid, high) = (t(&VB, 53.0), t(&VB, 72.0), t(&VB, 89.0));
        assert!((11.0..16.0).contains(&low), "F3 {low} s");
        assert!((5.0..8.0).contains(&mid), "C5 {mid} s");
        assert!((2.5..5.0).contains(&high), "F6 {high} s");
        assert!(mid > 2.0 * t(&StruckParts::MC, 72.0));
        let x = ring(&VB, &rung(60.0), 0, FS);
        let second = t60_of(&x, 4.0 * hz(60.0), 0.1, 0.6);
        assert!((1.5..4.0).contains(&second), "C4's second {second} s");
    }

    #[test]
    fn the_vibraphones_bars_are_as_loud_as_one_another() {
        let l: Vec<f64> = (53..=89)
            .step_by(4)
            .map(|m| db(&ring(&VB, &rung(f64::from(m)), 0, FS), 0.0, 0.3, FS))
            .collect();
        let (lo, hi) = l.iter().fold((f64::MAX, f64::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
        assert!(hi - lo < 4.0, "{l:?}");
        // and no wood knocks: over 6 kHz a soft stroke has next to nothing
        let x = ring(&VB, &Play { vel: 0.4, ..rung(53.0) }, 0, FS);
        let high = peak(&synth::hp(&x, 6000.0, 4), 0.0, 1.0) - peak(&x, 0.0, 1.0);
        assert!(high < -45.0, "{high} dB");
    }

    /// The greatest sample over `a..b` seconds, dB.
    fn peak(x: &[f64], a: f64, b: f64) -> f64 {
        let p = seg(x, a, b, FS).iter().fold(0.0f64, |p, v| p.max(v.abs()));
        20.0 * dmath::log10(p.max(1e-30))
    }

    /// How strong the note at `f` is every 10 ms from `a` to `b` seconds, dB.
    fn wave(x: &[f64], f: f64, a: f64, b: f64) -> Vec<f64> {
        let w = (6.0 / f).max(0.03);
        (0..((b - a) / 0.01) as usize)
            .map(|i| a + 0.01 * i as f64)
            .map(|t| at(x, f, t - w, t + w, FS))
            .collect()
    }

    #[test]
    fn the_motor_waves_the_note_and_leaves_its_overtone_and_its_pitch() {
        let f = hz(65.0);
        let asked = |cents: f64, hz: f64| Some(Vibrato { cents, hz, wait: 0.0 });
        let note = |vibrato| ring(&VB, &Play { vibrato, ..rung(65.0) }, 0, FS);
        let still = note(STILL);
        // each against the still bar: how deep the note waves, and how often a second
        let against = |x: &[f64], f: f64, a: f64, b: f64| -> Vec<f64> {
            wave(x, f, a, b)
                .iter()
                .zip(wave(&still, f, a, b))
                .map(|(p, q)| p - q)
                .collect()
        };
        let deep = |d: &[f64]| d.iter().fold(f64::MIN, |m, v| m.max(*v)) - d.iter().fold(f64::MAX, |m, v| m.min(*v));
        let rate = |d: &[f64]| {
            let mid = d.iter().sum::<f64>() / d.len() as f64;
            let ups: Vec<usize> = (1..d.len()).filter(|&i| d[i - 1] < mid && d[i] >= mid).collect();
            (ups.len() - 1) as f64 / (0.01 * (ups[ups.len() - 1] - ups[0]) as f64)
        };
        for (ask, waves, least, most) in [
            // its own: slow and gentle; asked deep; asked shallow and fast; far too fast
            (None, 4.6, 2.5, 5.0),
            (asked(25.0, 5.0), 5.0, 6.0, 11.0),
            (asked(8.0, 7.0), 7.0, 1.2, 4.0),
            (asked(500.0, 99.0), MOTOR_TOP, 2.0, 11.0),
        ] {
            let x = note(ask);
            let d = against(&x, f, 0.5, 3.0);
            assert!((least..most).contains(&deep(&d)), "{ask:?}: {} dB deep", deep(&d));
            assert!((rate(&d) - waves).abs() < 0.15, "{ask:?}: {} a second", rate(&d));
            // the bar's own overtone hardly changes, nor does the pitch
            assert!(deep(&against(&x, 4.0 * f, 0.1, 0.6)) < 0.4, "{ask:?}");
            assert!(fine(&x, f, 12.0, 0.5, 0.5, 2.5).abs() < 3.0, "{ask:?}");
        }
        // none asked for is none: 0 cents, or a motor that stands still
        assert_eq!(note(asked(0.0, 5.0)), still);
        assert_eq!(note(asked(20.0, 0.0)), still);
        // switched on after a second: straight until then
        let late = note(Some(Vibrato {
            cents: 25.0,
            hz: 5.0,
            wait: 1.0,
        }));
        assert_eq!(late[..(0.99 * FS) as usize], still[..(0.99 * FS) as usize]);
        assert!(deep(&against(&late, f, 1.6, 3.0)) > 6.0);
    }

    #[test]
    fn one_motor_turns_under_every_bar() {
        // the same motor later on: its waves go on where they were, spinning up or not
        for m in [
            Motor::steady(4.6, 0.4),
            Motor {
                at: 0.2,
                depth: 1.0,
                from: 0.0,
                to: 5.0,
                wait: 0.5,
                over: 1.5,
            },
        ] {
            for t in [0.0, 0.3, 0.9, 1.7, 4.0] {
                for dt in [0.0, 0.2, 1.0, 3.0] {
                    let (a, b) = (m.open(t + dt), m.later(t).open(dt));
                    assert!((a - b).abs() < 1e-9, "{t} + {dt}: {a} {b}");
                }
            }
        }
        assert_eq!(Motor::OFF.open(3.0), 1.0);
        // a note given a motor plays it, whatever its own vibrato
        let more = More {
            motor: Some(Motor::OFF),
            ..More::default()
        };
        let p = Play {
            vibrato: None,
            ..rung(60.0)
        };
        assert_eq!(
            note_with(&VB, &p, &more, 48_000, 0, FS),
            note(&VB, &rung(60.0), 48_000, 0, FS)
        );
    }

    #[test]
    fn the_pedal_holds_the_note_and_its_felt_stops_it() {
        for m in [53.0, 70.0, 89.0] {
            let held = ring(&VB, &rung(m), 0, FS);
            let ped = |sustain: f64, lift: Option<f64>| {
                let pedals = Pedals {
                    sustain,
                    lift,
                    ..Pedals::UP
                };
                ring(&VB, &Play { pedals, ..rung(m) }, 0, FS)
            };
            // up: the note until its end, then the felt: a fifth of a second and it is gone
            let up = ped(0.0, None);
            assert!((db(&up, 0.2, 0.45, FS) - db(&held, 0.2, 0.45, FS)).abs() < 0.1, "{m}");
            assert!(
                db(&up, 0.53, 0.56, FS) > db(&held, 0.4, 0.5, FS) - 20.0,
                "{m}: not a cut"
            );
            assert!(db(&up, 0.72, 0.8, FS) < db(&held, 0.72, 0.8, FS) - 35.0, "{m}");
            // down, and up again at 1.2 s
            let lifted = ped(1.0, Some(1.2));
            assert!(
                (db(&lifted, 0.9, 1.15, FS) - db(&held, 0.9, 1.15, FS)).abs() < 0.1,
                "{m}"
            );
            assert!(db(&lifted, 1.42, 1.5, FS) < db(&held, 1.42, 1.5, FS) - 35.0, "{m}");
            // half way: between the two
            let half = ped(0.45, None);
            let l = |x: &[f64]| db(x, 0.7, 0.9, FS);
            assert!(l(&up) + 15.0 < l(&half) && l(&half) + 3.0 < l(&held), "{m}");
        }
    }

    #[test]
    fn a_mallet_a_hand_and_a_dead_stroke_stop_the_bar_under_the_pedal() {
        let usual = ring(&VB, &rung(62.0), 0, FS);
        for (technique, mute, by) in [
            (Technique::DeadStroke, Mute::Open, 0.15),
            (Technique::Normal, Mute::Choked, 0.65),
            (Technique::Normal, Mute::Clipped, 0.15),
            (Technique::Normal, Mute::Muted, 0.3),
        ] {
            let x = ring(
                &VB,
                &Play {
                    technique,
                    mute,
                    ..rung(62.0)
                },
                0,
                FS,
            );
            let gone = db(&usual, by, by + 0.1, FS) - db(&x, by, by + 0.1, FS);
            assert!(gone > 25.0, "{technique:?} {mute:?}: {gone} dB");
            assert!(
                db(&x, 0.0, 0.01, FS) > db(&usual, 0.0, 0.01, FS) - 3.0,
                "{technique:?} {mute:?}"
            );
        }
    }

    #[test]
    fn a_dragged_mallet_bends_the_bar_down_a_half_step_and_never_up() {
        let f = hz(60.0);
        let to = |cents: f64| {
            let bend = Some(Bend {
                cents,
                at: 0.5,
                over: 0.4,
            });
            ring(&VB, &Play { bend, ..rung(60.0) }, 0, FS)
        };
        let c = |x: &[f64], a: f64, b: f64| fine(x, f, 260.0, 2.0, a, b);
        // down a half step, and no further however far it is asked; darker, the overtone gone first
        for (ask, low) in [(-50.0, -50.0), (-100.0, -100.0), (-700.0, -100.0)] {
            let x = to(ask);
            assert!(c(&x, 0.1, 0.45).abs() <= 2.0, "{ask}: starts true");
            assert!((c(&x, 1.0, 1.5) - low).abs() <= 4.0, "{ask}: {}", c(&x, 1.0, 1.5));
            let second = |x: &[f64], a: f64| top(x, 3.6 * f, 4.2 * f, a, a + 0.2) - db(x, a, a + 0.2, FS);
            assert!(
                second(&x, 1.0) < second(&ring(&VB, &rung(60.0), 0, FS), 1.0) - 30.0,
                "{ask}: dark"
            );
        }
        // up: the bar a half step over, struck bent down and let go
        for ask in [100.0, 300.0] {
            let x = to(ask);
            assert!(
                c(&x, 0.1, 0.45).abs() <= 4.0,
                "{ask}: starts on its note, {}",
                c(&x, 0.1, 0.45)
            );
            assert!((c(&x, 1.0, 1.5) - 100.0).abs() <= 3.0, "{ask}: {}", c(&x, 1.0, 1.5));
        }
        // a scoop is the note itself, struck bent and let up
        let scoop = Some(Bend {
            cents: -200.0,
            at: 0.2,
            over: 0.2,
        });
        let x = ring(&VB, &Play { scoop, ..rung(60.0) }, 0, FS);
        assert!((c(&x, 0.02, 0.2) + 100.0).abs() <= 6.0 && c(&x, 0.6, 1.2).abs() <= 3.0);
        // the marimba's rosewood does not bend
        let bent = Play {
            bend: scoop,
            ..rung(60.0)
        };
        assert_eq!(
            ring(&StruckParts::MC, &bent, 0, FS),
            ring(&StruckParts::MC, &rung(60.0), 0, FS)
        );
    }

    #[test]
    fn a_bowed_vibraphone_bar_speaks_swells_and_rings_on() {
        for m in [53.0, 62.0, 72.0, 84.0] {
            let bow = Play {
                technique: Technique::Bowed,
                dur: 1.5,
                ..rung(m)
            };
            let x = ring(&VB, &bow, 0, FS);
            let full = db(&x, 1.1, 1.4, FS);
            // it speaks in 0.2 to 0.45 s
            let speaks = (0..200)
                .map(|i| 0.01 * f64::from(i))
                .find(|t| db(&x, *t, t + 0.03, FS) > full - 6.0)
                .unwrap();
            assert!((0.15..0.45).contains(&speaks), "{m}: speaks after {speaks} s");
            let f = hz(m);
            assert!(
                at(&x, f, 0.9, 1.4, FS) > top(&x, 3.6 * f, 4.4 * f, 0.9, 1.4) + 10.0,
                "{m}: pure"
            );
            assert!(fine(&x, f, 15.0, 0.5, 0.8, 1.4).abs() < 8.0, "{m}: in tune");
            // the bow lifted, the bar rings on by itself
            let fell = db(&x, 1.4, 1.5, FS) - db(&x, 1.9, 2.0, FS);
            assert!(
                (0.5..12.0).contains(&fell),
                "{m}: falls {fell} dB in the half second after the bow"
            );
            // a swell is the bow's speed
            let swell = Some(Swell {
                from: 0.2,
                to: 1.0,
                over: 1.5,
            });
            let y = ring(&VB, &Play { swell, ..bow }, 0, FS);
            assert!(db(&y, 1.3, 1.5, FS) > db(&y, 0.5, 0.7, FS) + 5.0, "{m}: swells");
        }
    }

    #[test]
    fn the_harmonic_sounds_two_octaves_up_and_a_roll_stays_even() {
        let f = hz(60.0);
        let x = ring(
            &VB,
            &Play {
                technique: Technique::Harmonic(4),
                ..rung(60.0)
            },
            0,
            FS,
        );
        assert!(top(&x, 3.9 * f, 4.1 * f, 0.2, 0.5) > at(&x, f, 0.2, 0.5, FS) + 30.0);
        for m in [53.0, 72.0, 84.0] {
            let roll = Play {
                technique: Technique::Roll,
                dur: 3.0,
                ..rung(m)
            };
            let x = ring(&VB, &roll, 0, FS);
            let l: Vec<f64> = (1..10)
                .map(|i| db(&x, 0.3 * f64::from(i), 0.3 * f64::from(i + 1), FS))
                .collect();
            let (lo, hi) = l.iter().fold((f64::MAX, f64::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
            assert!(hi - lo < 7.0, "{m}: {l:?}");
        }
    }

    #[test]
    fn soft_and_hard_mallets_and_the_spot_colour_the_bar() {
        let f = hz(65.0);
        let bright = |p: Play| {
            let x = ring(&VB, &p, 0, FS);
            top(&x, 3.8 * f, 4.2 * f, 0.01, 0.2) - at(&x, f, 0.01, 0.2, FS)
        };
        let with = |k: Mallet| {
            bright(Play {
                mallet: Some(k),
                ..rung(65.0)
            })
        };
        let (soft, usual, hard) = (with(Mallet::SoftYarn), bright(rung(65.0)), with(Mallet::HardYarn));
        assert!(soft + 5.0 < usual && usual + 1.5 < hard, "{soft} {usual} {hard}");
        let spot = |at: f64| {
            bright(Play {
                position: Some(at),
                ..rung(65.0)
            })
        };
        assert!(spot(0.0) + 10.0 < usual, "the middle leaves the overtone out");
        assert!(spot(1.0) > spot(0.0) + 10.0);
    }

    #[test]
    fn nothing_on_the_vibraphone_clicks_or_folds_over() {
        // over the highest bar's fourth way there is nothing but the strike itself: neither as the felt, a mallet, a
        // bend or a wave comes in, nor at a cut
        let quiet = |what: &str, p: &Play, secs: f64, from: f64| {
            let n = ((secs * FS) as usize).min((rings_for(&VB, p, 12.0) * FS) as usize);
            let mut x = note(&VB, p, n, 0, FS);
            x.extend([0.0; 4800]);
            let end = x.len() as f64 / FS;
            let high = peak(&synth::hp(&x, 15_000.0, 4), from, end) - peak(&x, 0.0, end);
            assert!(high < -85.0, "{what}: {high} dB");
        };
        for m in [53.0, 72.0, 89.0] {
            let up = Play {
                pedals: Pedals::UP,
                ..rung(m)
            };
            quiet("the felt", &up, 3.0, 0.2);
            quiet(
                "a choke",
                &Play {
                    mute: Mute::Choked,
                    ..rung(m)
                },
                3.0,
                0.2,
            );
            quiet(
                "the motor",
                &Play {
                    vibrato: Some(Vibrato {
                        cents: 25.0,
                        hz: 7.0,
                        wait: 0.0,
                    }),
                    ..rung(m)
                },
                3.0,
                0.2,
            );
            quiet(
                "a bend",
                &Play {
                    bend: Some(Bend {
                        cents: -100.0,
                        at: 0.4,
                        over: 0.2,
                    }),
                    ..rung(m)
                },
                3.0,
                0.2,
            );
            quiet("a cut", &rung(m), 1.0, 0.2);
        }
    }

    #[test]
    fn strokes_on_one_bar_follow_one_another() {
        let more = More {
            strokes: &[(0.0, 0.5), (0.4, 0.8)],
            ..More::default()
        };
        let x = note_with(&VB, &rung(65.0), &more, 96_000, 0, FS);
        assert!(db(&x, 0.4, 0.5, FS) > db(&x, 0.25, 0.35, FS) + 2.0);
        assert!(db(&x, 0.3, 0.38, FS) < db(&x, 0.0, 0.1, FS));
        // a flam and a drag: soft strokes on the note's start, the main one after them (the marimba has neither)
        for (technique, lead) in [(Technique::Flam, FLAM_LEAD), (Technique::Drag, DRAG_LEAD)] {
            let p = Play {
                technique,
                ..rung(72.0)
            };
            let x = ring(&VB, &p, 0, FS);
            assert!(
                db(&x, lead + 0.004, lead + 0.02, FS) > db(&x, 0.0, lead, FS) + 4.0,
                "{technique:?}"
            );
            assert!((db(&x, 0.2, 0.4, FS) - db(&ring(&VB, &rung(72.0), 0, FS), 0.2, 0.4, FS)).abs() < 3.0);
            let mc = &StruckParts::MC;
            assert_eq!(ring(mc, &p, 0, FS)[..4800], ring(mc, &rung(72.0), 0, FS)[..4800]);
        }
    }
}

//! The two-headed drums from their own grid's modes: the snare drum and the kit's snare and toms (Aedan's picks Sn8
//! and Dk8 of the bars and drums round 3, 2026-12-01; the sketch `fd.rs` and `drums3.py`, `bars3/sketches/`).
//!
//! The sketch simulated each drum point by point on a grid (both heads, the air between them, the stick on the
//! batter), far too slowly for a fight. The heads and the air are linear, so the grid's own update was taken apart
//! offline into its modes, exactly (`export_heads.py` in the stage's scratch, from the grid's matrices): each mode a
//! complex one-pole with its pitch and decay, how strongly each named spot strikes and sees it, and how much of it the
//! two microphones hear and how much it moves the far head's air. Those tables are compiled in (`.ve2h` files in
//! `bf-content/data/voices/`) and played here as a modal bank.
//!
//! What is not linear is played live, as the grid did: the stick, a mass on a stiff spring (force K times its
//! overlap^1.5), lands on the head at its speed, presses into the modes under it while they move, and leaves; the
//! modes above 6 kHz meet it as one quiet spring (their give per newton). A hard stroke stretches the head (its
//! tension rises with its swing), raising every mode a little while it rings, and pushing back on the stick. The
//! microphones' first 100 ms after each stroke get what the pruned bank leaves out (the modes it drops, and the
//! microphones' own start), as a filter on the stick's force. A hand on the head damps each mode by how much of it
//! lies under the hand. A brush is its wire tips landing on single points of the head, three every grid step, each
//! point's push heard as the grid heard it. The rim's ring and the snares' wires are synthesised as the sketch did
//! (at its grid's rate, twice the output's, then read at the output's rate as the sketch read the grid): the wires
//! as band-passed noise whose strength follows how hard the far head swings past them.
//!
//! One note at a time, at any sample rate, mono (the mean of the sketch's two microphones). A note is a stroke or a
//! technique's strokes (a flam's grace and its main stroke, a roll's strokes): they meet the head as it rings, as on
//! the grid. Each repeat (`variant`) draws its own noise and the sketch's small difference in each stroke's speed.

#![allow(clippy::needless_range_loop)]

use std::sync::{Mutex, OnceLock};

use bf_core::dmath::{self, PI};
use bf_core::rng::Generator;

use super::play::{Mallet, Mute, Play, Technique};
use crate::dsp::resample::resample_poly;
use crate::dsp::{FilterKind, Sos, butter_sos, fftconvolve, sosfilt};

/// A drum of a table file, with its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadParts {
    pub name: &'static str,
    /// The drums' tables (a `.ve2h` file) and which of its drums.
    pub tables: &'static [u8],
    pub drum: usize,
    /// Synthesised snares (wires) under the far head.
    pub wires: bool,
    /// The tom's stick knock, synthesised: its level at velocity `knock_vel` (0: none).
    pub knock: f64,
    pub knock_vel: f64,
}

impl HeadParts {
    /// The stick's fastest stroke, m/s (the sketch's `vmax`).
    const VMAX: f64 = 5.0;
}

/// The DRUMS kit: its snare and toms from one table file, the kick (`struck`) and the cymbals (`cymbal`), each
/// piece at its own level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KitParts {
    pub snare: HeadParts,
    /// The high, low and floor toms (48, 45, 41).
    pub toms: [HeadParts; 3],
    /// Each piece's level, dB.
    pub gains: KitGains,
}

/// The kit's balance (the sketch's `gains_db.json`): each piece's gain, dB, on its own sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KitGains {
    pub snare: f64,
    pub kick: f64,
    pub tom48: f64,
    pub tom45: f64,
    pub tom41: f64,
    pub hh: f64,
    pub ride: f64,
    pub crash: f64,
}

impl KitGains {
    /// Dk8e: the first of the two balances Aedan was offered.
    pub const E: KitGains = KitGains {
        snare: -29.78,
        kick: 2.7,
        tom48: -23.06,
        tom45: -26.43,
        tom41: -33.98,
        hh: -14.45,
        ride: -15.85,
        crash: -14.69,
    };
    /// Dk8f: the kick 2 dB up, the toms 2 dB down (Aedan's pick, 2026-12-01).
    pub const F: KitGains = KitGains {
        kick: 4.7,
        tom48: -25.06,
        tom45: -28.43,
        tom41: -35.98,
        ..KitGains::E
    };
}

// ------------------------------------------------------------------------------------------------ the tables

/// Samples per block: the head's stretch and the hand are read once a block.
const BLOCK: usize = 32;
/// Poles at once in the bank's loops (each group of poles is padded to it).
const LANES: usize = 4;
/// The tables' early correction is at this rate.
const RM_FS: f64 = 48_000.0;

/// A complex vector as its two parts.
#[derive(Clone, Debug, Default)]
struct Cv {
    r: Vec<f64>,
    i: Vec<f64>,
}

impl Cv {
    fn zeros(n: usize) -> Cv {
        Cv {
            r: vec![0.0; n],
            i: vec![0.0; n],
        }
    }
    fn at(&self, j: usize) -> [f64; 2] {
        [self.r[j], self.i[j]]
    }
    fn set(&mut self, j: usize, v: [f64; 2]) {
        self.r[j] = v[0];
        self.i[j] = v[1];
    }
}

/// [`LANES`] numbers at once, in single precision: the bank's loops work on its poles four at a time.
type L4 = [f32; LANES];

/// Four complex numbers as their two parts.
#[derive(Clone, Copy, Debug, Default)]
struct Lanes {
    r: L4,
    i: L4,
}

impl Lanes {
    /// `self * o`, lane by lane.
    #[inline(always)]
    fn mul(&self, o: &Lanes) -> Lanes {
        let mut v = Lanes::default();
        for l in 0..LANES {
            v.r[l] = self.r[l] * o.r[l] - self.i[l] * o.i[l];
            v.i[l] = self.r[l] * o.i[l] + self.i[l] * o.r[l];
        }
        v
    }
    /// `exp(self)` for a small `self` (under 0.05 each), by its series to the fifth power.
    #[inline(always)]
    fn exp_small(&self) -> Lanes {
        let mut p = Lanes {
            r: [1.0; LANES],
            i: [0.0; LANES],
        };
        for c in [0.2f32, 0.25, 1.0 / 3.0, 0.5, 1.0] {
            let q = p.mul(self);
            for l in 0..LANES {
                p.r[l] = 1.0 + c * q.r[l];
                p.i[l] = c * q.i[l];
            }
        }
        p
    }
}

/// Four poles' constants: both outputs, each head's strain from their swing (`sa u² + sb |u|²`), the stretch's turn
/// of their steps (`kappa`), and its push on them (`tp u + tq ū`).
#[derive(Clone, Copy, Debug, Default)]
struct Chunk {
    g: Lanes,
    gw: Lanes,
    sat: Lanes,
    sab: Lanes,
    sbt: L4,
    sbb: L4,
    kt: Lanes,
    kb: Lanes,
    tpt: Lanes,
    tqt: Lanes,
    tpb: Lanes,
    tqb: Lanes,
}

/// Lane by lane: `a + b`, `a - b`, `a * b`, `a * s`.
#[inline(always)]
fn add4(a: L4, b: L4) -> L4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
#[inline(always)]
fn sub4(a: L4, b: L4) -> L4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
#[inline(always)]
fn mul4(a: L4, b: L4) -> L4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
#[inline(always)]
fn scale4(a: L4, s: f32) -> L4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}

/// Each head's strain from four poles' swing `(ur, ui)`: `Re(sa u²) + sb |u|²`.
#[inline(always)]
fn strain4(h: &Chunk, ur: L4, ui: L4) -> (L4, L4) {
    let re2 = sub4(mul4(ur, ur), mul4(ui, ui));
    let im2 = scale4(mul4(ur, ui), 2.0);
    let en = add4(mul4(ur, ur), mul4(ui, ui));
    let t = add4(sub4(mul4(h.sat.r, re2), mul4(h.sat.i, im2)), mul4(h.sbt, en));
    let b = add4(sub4(mul4(h.sab.r, re2), mul4(h.sab.i, im2)), mul4(h.sbb, en));
    (t, b)
}

/// `x` in single precision, nothing when it is too small to change any pole's swing (and would slow the processor).
#[inline(always)]
fn tiny0(x: f64) -> f32 {
    if x.abs() < 1e-25 { 0.0 } else { x as f32 }
}

/// The lanes' sum, in double precision.
#[inline(always)]
fn sum4(a: &L4) -> f64 {
    a.iter().map(|v| f64::from(*v)).sum()
}

/// Complex vector `v` as lanes.
fn lanes_of(v: &Cv) -> Vec<Lanes> {
    let mut out = vec![Lanes::default(); v.r.len() / LANES];
    for (j, (r, i)) in v.r.iter().zip(&v.i).enumerate() {
        out[j / LANES].r[j % LANES] = *r as f32;
        out[j / LANES].i[j % LANES] = *i as f32;
    }
    out
}

/// A named spot: how strongly it strikes and sees each pole (seen: only the stick's live modes, under 6 kHz), the
/// stick's rest on the modes over them, and what the pruned bank misses at the microphones after a newton there.
#[derive(Debug)]
struct Spot {
    ein: Cv,
    ein4: Vec<Lanes>,
    eout4: Vec<Lanes>,
    r_res: f64,
    gam: f64,
    rm: Vec<f64>,
}

/// A point brush tips land on.
#[derive(Debug)]
struct Node {
    x: f64,
    y: f64,
    /// Its own push at the microphones: (grid steps after, per newton).
    taps: Vec<(usize, f64)>,
}

/// A drum's modal bank, read from its tables. Its poles are in two groups, each padded to [`LANES`]: the heard ones
/// (`..ga`) and the stick's live ones nobody hears (`ga..`), which only the far head's air carries out.
#[derive(Debug)]
struct Bank {
    fs_grid: f64,
    a: f64,
    tm: f64,
    n: usize,
    ga: usize,
    s: Cv,
    g: Cv,
    kt: Cv,
    kb: Cv,
    dm: Cv,
    /// The poles' constants, four at a time.
    ch: Vec<Chunk>,
    /// The largest stretch's turn of a step on any pole, by each head.
    ktmax: f64,
    kbmax: f64,
    spots: Vec<Spot>,
    nodes: Vec<Node>,
    /// The first `ntap` nodes are the tap's patch, the rest the sweep's ring.
    ntap: usize,
    /// How each pole is struck at each node: 8 bits a part (nodes x poles x 2), each pole's own scale.
    bq: Vec<i8>,
    bs: Vec<Lanes>,
    /// How long a plain stroke rings to 60 dB down, s.
    t60: f64,
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> &[u8] {
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        s
    }
    fn u32(&mut self) -> usize {
        u32::from_le_bytes(self.take(4).try_into().unwrap_or([0; 4])) as usize
    }
    fn u16(&mut self) -> usize {
        usize::from(u16::from_le_bytes(self.take(2).try_into().unwrap_or([0; 2])))
    }
    fn f32(&mut self) -> f64 {
        f64::from(f32::from_le_bytes(self.take(4).try_into().unwrap_or([0; 4])))
    }
    fn f32s(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.f32()).collect()
    }
}

/// The poles' columns in the tables, in order.
const COLS: usize = 29;

impl Bank {
    fn parse(bytes: &[u8], which: usize) -> Bank {
        assert!(bytes.len() > 12 && &bytes[..4] == b"VE2H", "not a drum table");
        let mut r = Reader { b: bytes, at: 4 };
        let _version = r.u32();
        let count = r.u32();
        assert!(which < count, "the table has {count} drums");
        let mut bank = None;
        for d in 0..=which {
            let b = Bank::read(&mut r);
            if d == which {
                bank = Some(b);
            }
        }
        bank.unwrap_or_else(|| unreachable!())
    }

    fn read(r: &mut Reader) -> Bank {
        let (p, ns, lr, nb, ntap, taps) = (r.u32(), r.u32(), r.u32(), r.u32(), r.u32(), r.u32());
        let (fs_grid, a, tm) = (r.f32(), r.f32(), r.f32());
        let rows = r.f32s(p * COLS);
        let cell = |j: usize, c: usize| [rows[j * COLS + 2 * c], rows[j * COLS + 2 * c + 1]];
        let live = |j: usize| rows[j * COLS + COLS - 1] > 0.5;
        // the two groups, each padded: `order[k]` is the table's pole at place k (none: padding)
        let heard = |j: usize| cell(j, 1) != [0.0, 0.0];
        let mut order: Vec<Option<usize>> = Vec::new();
        let mut cuts = Vec::new();
        for grp in [true, false] {
            order.extend((0..p).filter(|&j| heard(j) == grp).map(Some));
            while !order.len().is_multiple_of(LANES) {
                order.push(None);
            }
            cuts.push(order.len());
        }
        let n = order.len();
        let col = |c: usize| -> Cv {
            let mut v = Cv::zeros(n);
            for (k, o) in order.iter().enumerate() {
                if let Some(j) = *o {
                    v.set(k, cell(j, c));
                }
            }
            v
        };
        let mut s = col(0);
        // the padding: poles that do nothing and die at once
        for (k, o) in order.iter().enumerate() {
            if o.is_none() {
                s.set(k, [-1e9, 0.0]);
            }
        }
        let mut spots = Vec::with_capacity(ns);
        for _ in 0..ns {
            let e = r.f32s(p * 4);
            let (mut ein, mut eout) = (Cv::zeros(n), Cv::zeros(n));
            for (k, o) in order.iter().enumerate() {
                if let Some(j) = *o {
                    ein.set(k, [e[4 * j], e[4 * j + 1]]);
                    if live(j) {
                        eout.set(k, [e[4 * j + 2], e[4 * j + 3]]);
                    }
                }
            }
            let (r_res, gam) = (r.f32(), r.f32());
            let rm = r.f32s(lr);
            spots.push(Spot {
                ein4: lanes_of(&ein),
                eout4: lanes_of(&eout),
                ein,
                r_res,
                gam,
                rm,
            });
        }
        let mut nodes = Vec::with_capacity(nb);
        for _ in 0..nb {
            let (x, y) = (r.f32(), r.f32());
            let o: Vec<usize> = (0..taps).map(|_| r.u16()).collect();
            let v = r.f32s(taps);
            nodes.push(Node {
                x,
                y,
                taps: o.into_iter().zip(v).collect(),
            });
        }
        let mut bs = Cv::zeros(n);
        let mut bq = Vec::new();
        if nb > 0 {
            let sc = r.f32s(2 * p);
            let raw = r.take(nb * p * 2);
            bq = vec![0i8; nb * n * 2];
            for (k, o) in order.iter().enumerate() {
                if let Some(j) = *o {
                    bs.set(k, [sc[2 * j], sc[2 * j + 1]]);
                    for i in 0..nb {
                        bq[(i * n + k) * 2] = raw[(i * p + j) * 2] as i8;
                        bq[(i * n + k) * 2 + 1] = raw[(i * p + j) * 2 + 1] as i8;
                    }
                }
            }
        }
        let (kt, kb) = (col(7), col(8));
        let mag = |v: &Cv| (0..n).map(|j| dmath::hypot(v.r[j], v.i[j])).fold(0.0, f64::max);
        let (ktmax, kbmax) = (mag(&kt), mag(&kb));
        let four = |c: usize| lanes_of(&col(c));
        let (g4, gw4, sat, sab, sbt, sbb) = (four(1), four(2), four(3), four(5), four(4), four(6));
        let (kt4, kb4, tpt, tqt, tpb, tqb) = (lanes_of(&kt), lanes_of(&kb), four(9), four(10), four(11), four(12));
        let ch = (0..n / LANES)
            .map(|c| Chunk {
                g: g4[c],
                gw: gw4[c],
                sat: sat[c],
                sab: sab[c],
                sbt: sbt[c].r,
                sbb: sbb[c].r,
                kt: kt4[c],
                kb: kb4[c],
                tpt: tpt[c],
                tqt: tqt[c],
                tpb: tpb[c],
                tqb: tqb[c],
            })
            .collect();
        let mut b = Bank {
            fs_grid,
            a,
            tm,
            n,
            ga: cuts[0],
            s,
            g: col(1),
            kt,
            kb,
            dm: col(13),
            ch,
            ktmax,
            kbmax,
            spots,
            nodes,
            ntap,
            bq,
            bs: lanes_of(&bs),
            t60: 0.0,
        };
        b.t60 = b.ring_time();
        b
    }

    /// How long a plain stroke's sound takes to fall 60 dB: each heard pole's energy from the usual spot, dying at
    /// its own rate.
    fn ring_time(&self) -> f64 {
        let sp = &self.spots[Spot::NORMAL];
        let e: Vec<(f64, f64)> = (0..self.n)
            .filter(|&j| self.s.r[j] < 0.0 && self.s.r[j] > -1e8)
            .map(|j| {
                let gi = cmul(self.g.at(j), sp.ein.at(j));
                let sig = -self.s.r[j];
                ((gi[0] * gi[0] + gi[1] * gi[1]) / (2.0 * sig), sig)
            })
            .collect();
        let total: f64 = e.iter().map(|v| v.0).sum();
        let left = |t: f64| e.iter().map(|&(en, sig)| en * dmath::exp(-2.0 * sig * t)).sum::<f64>();
        let (mut lo, mut hi) = (0.0, 30.0);
        for _ in 0..50 {
            let mid = 0.5 * (lo + hi);
            if left(mid) > 1e-6 * total {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        hi
    }

    /// The grid steps a sample (the grid's rate over the tables').
    fn ratio(&self) -> usize {
        ((self.fs_grid / RM_FS).round() as usize).max(1)
    }
}

impl Spot {
    const NORMAL: usize = 0;
    const OTHER: usize = 1;
    const CENTRE: usize = 2;
    const EDGE: usize = 3;
    const MID: usize = 4;
    const RIM: usize = 5;
    const CROSS: usize = 6;
    /// Where the named spots are, as the radius's share and an angle (the order of the tables, whose columns are each
    /// the grid point whose level and colour are the sketch's strokes' round it: `calib_spots.py`, `calib_take.py`).
    const AT: [(f64, f64); 7] = [
        (0.30, 0.40),
        (0.38, 1.30),
        (0.03, 0.40),
        (0.80, 0.40),
        (0.55, 0.40),
        (0.45, 0.30),
        (0.55, 2.00),
    ];

    /// The spot nearest `r` and `ang` among the plain ones (the sketch's own measure).
    fn nearest(r: f64, ang: f64) -> usize {
        let mut best = (f64::INFINITY, Spot::NORMAL);
        for i in [Spot::NORMAL, Spot::OTHER, Spot::CENTRE, Spot::EDGE, Spot::MID] {
            let (rr, aa) = Spot::AT[i];
            let da = dmath::atan2(dmath::sin(ang - aa), dmath::cos(ang - aa));
            let d = (r - rr) * (r - rr) + (0.15 * da) * (0.15 * da);
            if d < best.0 {
                best = (d, i);
            }
        }
        best.1
    }
}

/// The banks read so far (each table's drum once, kept for the run).
fn bank(p: &HeadParts) -> &'static Bank {
    type Kept = Vec<(usize, usize, &'static Bank)>;
    static BANKS: OnceLock<Mutex<Kept>> = OnceLock::new();
    let key = (p.tables.as_ptr() as usize, p.drum);
    let banks = BANKS.get_or_init(|| Mutex::new(Vec::new()));
    let mut kept = banks.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(b) = kept.iter().find(|b| (b.0, b.1) == key) {
        return b.2;
    }
    let b: &'static Bank = Box::leak(Box::new(Bank::parse(p.tables, p.drum)));
    kept.push((key.0, key.1, b));
    b
}

// ------------------------------------------------------------------------------------------------ small maths

fn cmul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn cexp(a: [f64; 2]) -> [f64; 2] {
    let m = dmath::exp(a[0]);
    [m * dmath::cos(a[1]), m * dmath::sin(a[1])]
}

/// The sketch's random numbers (fd.rs's xorshift64*), drawn in its order each grid step.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn u(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn sym(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The sketch's stroke speed for a strength `v`: from `lo` to the fastest, as `v`^1.5.
fn speed(v: f64, lo: f64) -> f64 {
    lo + (HeadParts::VMAX - lo) * dmath::pow(v.max(0.0), 1.5)
}

// ------------------------------------------------------------------------------------------------ the score

/// A stroke of the stick (or another mallet) on a named spot.
#[derive(Clone, Copy, Debug)]
struct Strike {
    t: f64,
    /// How hard it is played (0 to 1), and the stick's speed for it, m/s.
    vel: f64,
    v: f64,
    spot: usize,
    m: f64,
    k: f64,
    al: f64,
    /// A hand pressing the stick into the head (N) for `hold` s (a pressed stroke).
    hand: f64,
    hold: f64,
}

/// A hand on the head: extra damping ramped in from `t` (it stays, as on the grid).
#[derive(Clone, Copy, Debug)]
struct Hand {
    t: f64,
    sig: f64,
    ramp: f64,
}

/// A brush's wires on the head from `t` for `dur` s.
#[derive(Clone, Copy, Debug)]
struct Brush {
    t: f64,
    dur: f64,
    v: f64,
    r: f64,
    ang: f64,
    sweep: bool,
}

/// What a note does to the drum.
#[derive(Debug, Default)]
struct Score {
    strikes: Vec<Strike>,
    rims: Vec<(f64, f64)>,
    hands: Vec<Hand>,
    brushes: Vec<Brush>,
    wires_on: bool,
}

/// The stick's mass, stiffness and exponent, and the sketch's.
const STICK: (f64, f64, f64) = (0.03, 3e9, 1.5);
/// The cross-stick's hand: the stick laid on the head (the sketch's), and the hand of a muffled note, a dead stroke
/// and a choke, as strong as each needs.
const CROSS_HAND: Hand = Hand {
    t: 0.0,
    sig: 25.0,
    ramp: 0.004,
};
const MUFFLE_SIG: f64 = 250.0;
const DEAD_SIG: f64 = 400.0;
const CHOKE_SIG: f64 = 1500.0;
/// A press roll's strokes a second, an open roll's double strokes a second, a single-stroke roll's strokes.
const PRESS_RATE: f64 = 13.0;
const OPEN_RATE: f64 = 7.5;
const SINGLE_RATE: f64 = 15.0;
const PRESS_HAND: f64 = 1.2;

/// A swell over the note's strokes.
fn swell_at(play: &Play, t: f64) -> f64 {
    match play.swell {
        Some(s) => s.from + (s.to - s.from) * smooth(t / s.over.max(1e-3)),
        None => 1.0,
    }
}

/// The mallet's mass, stiffness and exponent: the stick, a hand, or a felt (any other mallet, as a timpani's).
fn mallet_of(m: Option<Mallet>) -> (f64, f64, f64) {
    match m {
        None | Some(Mallet::Stick) | Some(Mallet::Brush) => STICK,
        Some(Mallet::Hand) => (0.25, 3e6, 1.5),
        Some(_) => (0.03, 1e9, 2.5),
    }
}

/// The sketch's `snare_events` for one note (`kit_gm` is the kit's General MIDI number on its snare: 37 a
/// cross-stick, 40 a rimshot).
fn score(play: &Play, wires: bool, kit_gm: Option<i32>, rng: &mut Generator) -> Score {
    let vel = (play.vel + 0.15 * play.accent).min(1.0);
    let vel = if vel.is_finite() { vel.max(0.0) } else { 0.0 };
    let d = if play.dur.is_finite() { play.dur.max(0.0) } else { 0.0 };
    let mut tech = play.technique;
    match kit_gm {
        Some(37) => tech = Technique::CrossStick,
        Some(40) => tech = Technique::Rimshot,
        _ => {}
    }
    if play.mallet == Some(Mallet::Brush) && tech != Technique::BrushSweep {
        tech = Technique::BrushTap;
    }
    let (m, k, al) = mallet_of(play.mallet);
    let r = play
        .position
        .filter(|v| v.is_finite())
        .map_or(0.30, |v| v.clamp(0.0, 0.95));
    let ang = if r < 0.4 { 0.4 } else { 1.2 };
    let plain_spot = Spot::nearest(r, ang);
    let mut sc = Score {
        wires_on: wires && tech != Technique::SnaresOff,
        ..Score::default()
    };
    // each stroke a hair varied as a player's are (the sketch's: its speed only, the spots are named)
    let mut stroke = |sc: &mut Score, t: f64, vel: f64, lo: f64, spot: usize, extra: Option<(f64, f64, f64, f64)>| {
        let jit = 1.0 + 0.04 * rng.standard_normal();
        let (m, k, hand, hold) = extra.unwrap_or((m, k, 0.0, 0.0));
        sc.strikes.push(Strike {
            t,
            vel,
            v: speed(vel, lo) * jit,
            spot,
            m,
            k,
            al,
            hand,
            hold,
        });
    };
    match tech {
        Technique::Flam => {
            stroke(&mut sc, 0.0, vel * 0.35, 0.3, Spot::OTHER, None);
            stroke(&mut sc, 0.028, vel, 0.3, Spot::NORMAL, None);
        }
        Technique::Drag => {
            stroke(&mut sc, 0.0, vel * 0.4, 0.3, Spot::OTHER, None);
            stroke(&mut sc, 0.028, vel * 0.33, 0.3, Spot::OTHER, None);
            stroke(&mut sc, 0.062, vel, 0.3, Spot::NORMAL, None);
        }
        Technique::Rimshot => {
            // the stick on the head and the rim together; at the rim (position 1) the rim alone
            if play.position.is_some_and(|p| p >= 0.99) {
                sc.rims.push((0.0, vel));
            } else {
                stroke(&mut sc, 0.0, (vel * 1.1).min(1.0), 0.3, Spot::RIM, None);
                sc.rims.push((0.0, vel));
            }
        }
        Technique::CrossStick => {
            // the stick laid across the head, its butt clicked on the rim: the rim rings, the head is pressed lightly
            sc.rims.push((0.0, vel * 1.4));
            stroke(&mut sc, 0.0, vel * 0.45, 0.2, Spot::CROSS, Some((0.06, k, 0.0, 0.0)));
            sc.hands.push(CROSS_HAND);
        }
        Technique::BrushTap => sc.brushes.push(Brush {
            t: 0.0,
            dur: 0.03,
            v: vel * 0.4,
            r: 0.35,
            ang: 0.5,
            sweep: false,
        }),
        Technique::BrushSweep => sc.brushes.push(Brush {
            t: 0.0,
            dur: d.max(0.05),
            v: vel * 0.06,
            r: 0.55,
            ang: 0.0,
            sweep: true,
        }),
        Technique::PressRoll => {
            let n = ((d * PRESS_RATE).round() as usize).max(2);
            for i in 0..n {
                let ts = i as f64 / PRESS_RATE;
                let vv = vel * swell_at(play, ts);
                let spot = if i % 2 == 0 { Spot::NORMAL } else { Spot::OTHER };
                stroke(
                    &mut sc,
                    ts,
                    vv * 0.8,
                    0.3,
                    spot,
                    Some((m, k, PRESS_HAND, 0.7 / PRESS_RATE)),
                );
            }
        }
        Technique::OpenRoll => {
            let n = ((d * OPEN_RATE).round() as usize).max(2);
            for i in 0..n {
                let ts = i as f64 / OPEN_RATE;
                let vv = vel * swell_at(play, ts);
                let spot = if i % 2 == 0 { Spot::NORMAL } else { Spot::OTHER };
                for (dt, f) in [(0.0, 1.0), (0.5 / OPEN_RATE, 0.8)] {
                    stroke(&mut sc, ts + dt * 0.5, vv * f, 0.3, spot, None);
                }
            }
        }
        Technique::Roll => {
            // single strokes, the hands alternating (not in the sketch: its open roll's spots, one stroke each)
            let n = ((d * SINGLE_RATE).round() as usize).max(2);
            for i in 0..n {
                let ts = i as f64 / SINGLE_RATE;
                let vv = vel * swell_at(play, ts) * if i % 2 == 1 { 0.92 } else { 1.0 };
                let spot = if i % 2 == 0 { plain_spot } else { Spot::OTHER };
                stroke(&mut sc, ts, vv, 0.3, spot, None);
            }
        }
        Technique::DeadStroke => {
            // the stick pressed into the head and left there, the hand on it damping the head
            let hold = d.max(0.05);
            stroke(&mut sc, 0.0, vel, 0.3, plain_spot, Some((m, k, PRESS_HAND, hold)));
            sc.hands.push(Hand {
                t: 0.006,
                sig: DEAD_SIG,
                ramp: 0.004,
            });
        }
        _ => {
            let spot = match tech {
                _ if play.position.is_none() => Spot::NORMAL,
                _ => plain_spot,
            };
            stroke(&mut sc, 0.0, vel, 0.3, spot, None);
        }
    }
    match play.mute {
        Mute::Muted => sc.hands.push(Hand {
            t: 0.0,
            sig: MUFFLE_SIG,
            ramp: 0.004,
        }),
        Mute::Choked => sc.hands.push(Hand {
            t: d,
            sig: CHOKE_SIG,
            ramp: 0.004,
        }),
        Mute::Clipped => sc.hands.push(Hand {
            t: 0.02,
            sig: CHOKE_SIG,
            ramp: 0.004,
        }),
        _ => {}
    }
    sc
}

// ------------------------------------------------------------------------------------------------ the grid's noise

/// A brush tip landing: its grid step, its point and its push (N, down negative).
#[derive(Clone, Copy, Debug)]
struct Tip {
    step: usize,
    node: usize,
    push: f64,
}

/// The grid's random draws for a note, in fd.rs's order each step: the brushes' tips, the rim's rattle, the wires'
/// hiss.
struct Draws {
    tips: Vec<Tip>,
    rim: Vec<f64>,
    wire: Vec<f64>,
    wire_on: bool,
}

fn draws(b: &Bank, sc: &Score, steps: usize, seed: u64) -> Draws {
    let kg = 1.0 / b.fs_grid;
    let mut rng = Rng::new(seed + 7);
    let mut tips = Vec::new();
    let mut rim = vec![0.0; steps];
    let mut wire = if sc.wires_on { vec![0.0; steps] } else { Vec::new() };
    let a = b.a;
    for s in 0..steps {
        let t = s as f64 * kg;
        for br in &sc.brushes {
            if t < br.t || t > br.t + br.dur {
                continue;
            }
            let x = (t - br.t) / br.dur;
            let r = br.r * a;
            let ang = br.ang + if br.sweep { 2.5 * PI * x } else { 0.0 };
            let env = if br.sweep {
                dmath::pow(dmath::sin(PI * x), 0.7)
            } else {
                (1.0 - x) * (1.0 - x) * (x * 40.0).min(1.0)
            };
            let amp = br.v * env * 30.0;
            let set = if br.sweep { b.ntap..b.nodes.len() } else { 0..b.ntap };
            for _ in 0..3 {
                let rr = r + 0.02 * rng.sym();
                let aa = ang + 0.12 * rng.sym();
                let n = if br.sweep { rng.sym() } else { -rng.u() };
                let (x0, y0) = (rr * dmath::cos(aa), rr * dmath::sin(aa));
                let mut best = (f64::INFINITY, set.start);
                for i in set.clone() {
                    let nd = &b.nodes[i];
                    let dd = (nd.x - x0) * (nd.x - x0) + (nd.y - y0) * (nd.y - y0);
                    if dd < best.0 {
                        best = (dd, i);
                    }
                }
                if !set.is_empty() {
                    tips.push(Tip {
                        step: s,
                        node: best.1,
                        push: n * amp,
                    });
                }
            }
        }
        rim[s] = rng.sym();
        if sc.wires_on {
            wire[s] = rng.sym();
        }
    }
    Draws {
        tips,
        rim,
        wire,
        wire_on: sc.wires_on,
    }
}

// ------------------------------------------------------------------------------------------------ the bank, live

/// The bank as it rings through a note: its poles' swing in single precision, four at a time.
struct Sim<'b> {
    b: &'b Bank,
    k: f64,
    u: Vec<Lanes>,
    /// The poles' step over a sample with the hand as it is (and its half step), and the hand's level they are for.
    zb: Vec<Lanes>,
    zbh: Vec<Lanes>,
    level: f64,
    /// The steps with the head stretched as it is now (the block's).
    z: Vec<Lanes>,
    zh: Vec<Lanes>,
    hands: Vec<Hand>,
    tmt: f64,
    tmb: f64,
    /// The far head's air is wanted (the wires), else the poles nobody hears are left to ring unseen; the half steps
    /// are wanted (brushes).
    air: bool,
    half: bool,
    y: Vec<f64>,
    y2: Vec<f64>,
}

impl Sim<'_> {
    fn new(b: &Bank, hands: Vec<Hand>, len: usize, fs: f64, air: bool, half: bool) -> Sim<'_> {
        let nc = b.n / LANES;
        let mut sim = Sim {
            b,
            k: 1.0 / fs,
            u: vec![Lanes::default(); nc],
            zb: vec![Lanes::default(); nc],
            zbh: vec![Lanes::default(); nc],
            level: f64::NAN,
            z: vec![Lanes::default(); nc],
            zh: vec![Lanes::default(); nc],
            hands,
            tmt: b.tm,
            tmb: 0.5 * b.tm,
            air,
            half,
            y: vec![0.0; len],
            y2: vec![0.0; len],
        };
        sim.hand_at(0);
        sim
    }

    /// The hand's level at sample `n` (the strongest of those on), and the poles' steps for it.
    fn hand_at(&mut self, n: usize) {
        let t = n as f64 * self.k;
        let mut a: f64 = 0.0;
        for h in &self.hands {
            if t >= h.t {
                a = a.max(h.sig * ((t - h.t) / h.ramp).min(1.0));
            }
        }
        if a == self.level {
            return;
        }
        self.level = a;
        let k = self.k;
        let b = self.b;
        for j in 0..b.n {
            let s = [b.s.r[j] - a * b.dm.r[j], b.s.i[j] - a * b.dm.i[j]];
            let (c, l) = (j / LANES, j % LANES);
            let z = cexp([s[0] * k, s[1] * k]);
            self.zb[c].r[l] = z[0] as f32;
            self.zb[c].i[l] = z[1] as f32;
            if self.half {
                let z = cexp([0.5 * s[0] * k, 0.5 * s[1] * k]);
                self.zbh[c].r[l] = z[0] as f32;
                self.zbh[c].i[l] = z[1] as f32;
            }
        }
    }

    /// Poles that have died away (some 200 dB under a stroke's swing) set to nothing, before their swing (or its
    /// square, in the strain) is too small for the processor to work with at speed.
    fn flush(&mut self) {
        for u in &mut self.u {
            for l in 0..LANES {
                if u.r[l].abs() < 1e-15 && u.i[l].abs() < 1e-15 {
                    u.r[l] = 0.0;
                    u.i[l] = 0.0;
                }
            }
        }
    }

    /// The poles' steps over a sample (and half a sample) with the head stretched as it is now: each head's strain
    /// from the poles' energy (the block's, no fast part).
    fn stretch(&mut self, half: bool) {
        let b = self.b;
        let (mut st, mut sb) = ([0.0f32; LANES], [0.0f32; LANES]);
        for (u, h) in self.u.iter().zip(&b.ch) {
            for l in 0..LANES {
                let e = u.r[l] * u.r[l] + u.i[l] * u.i[l];
                st[l] += h.sbt[l] * e;
                sb[l] += h.sbb[l] * e;
            }
        }
        let (at, ab) = (self.tmt * sum4(&st) * self.k, self.tmb * sum4(&sb) * self.k);
        if at.abs() * b.ktmax + ab.abs() * b.kbmax > 0.05 {
            // a stretch too great for the series (not met in practice): each pole's step in full
            for j in 0..b.n {
                let d = [b.kt.r[j] * at + b.kb.r[j] * ab, b.kt.i[j] * at + b.kb.i[j] * ab];
                let (c, l) = (j / LANES, j % LANES);
                let e = cexp(d);
                let (zr, zi) = (f64::from(self.zb[c].r[l]), f64::from(self.zb[c].i[l]));
                self.z[c].r[l] = (zr * e[0] - zi * e[1]) as f32;
                self.z[c].i[l] = (zr * e[1] + zi * e[0]) as f32;
                if half {
                    let e = cexp([0.5 * d[0], 0.5 * d[1]]);
                    let (zr, zi) = (f64::from(self.zbh[c].r[l]), f64::from(self.zbh[c].i[l]));
                    self.zh[c].r[l] = (zr * e[0] - zi * e[1]) as f32;
                    self.zh[c].i[l] = (zr * e[1] + zi * e[0]) as f32;
                }
            }
            return;
        }
        let (at, ab) = (at as f32, ab as f32);
        for (c, h) in b.ch.iter().enumerate() {
            let mut d = Lanes::default();
            for l in 0..LANES {
                d.r[l] = h.kt.r[l] * at + h.kb.r[l] * ab;
                d.i[l] = h.kt.i[l] * at + h.kb.i[l] * ab;
            }
            self.z[c] = self.zb[c].mul(&d.exp_small());
            if half {
                for l in 0..LANES {
                    d.r[l] *= 0.5;
                    d.i[l] *= 0.5;
                }
                self.zh[c] = self.zbh[c].mul(&d.exp_small());
            }
        }
    }

    /// The bank ringing free for samples `n0..n0 + m` (within one block).
    fn ring(&mut self, n0: usize, m: usize) {
        let b = self.b;
        self.flush();
        let mut y = [0.0f64; BLOCK];
        let mut y2 = [0.0f64; BLOCK];
        let ca = b.ga / LANES;
        let (u, z, ch) = (&mut self.u, &self.z, &b.ch);
        if self.air {
            // the heard poles to both outputs, the rest to the far head's air alone
            ring_both(&mut u[..ca], &z[..ca], &ch[..ca], m, &mut y, &mut y2);
            ring_air(&mut u[ca..], &z[ca..], &ch[ca..], m, &mut y2);
        } else {
            ring_heard(&mut u[..ca], &z[..ca], &ch[..ca], m, &mut y);
            ring_quiet(&mut u[ca..], &z[ca..], m);
        }
        for i in 0..m {
            self.y[n0 + i] = -2.0 * y[i];
            self.y2[n0 + i] = -2.0 * y2[i];
        }
    }

    /// Each head's strain from the poles' swing now, the fast part and all.
    fn strain_now(&self) -> (f64, f64) {
        let (mut s4, mut b4) = ([0.0f32; LANES], [0.0f32; LANES]);
        for (u, h) in self.u.iter().zip(&self.b.ch) {
            let (top, bottom) = strain4(h, u.r, u.i);
            s4 = add4(s4, top);
            b4 = add4(b4, bottom);
        }
        (sum4(&s4), sum4(&b4))
    }

    /// The stick's stroke `e` from sample `n` until it has left the head (or the next stroke lands, at `next`):
    /// returns its force each sample.
    fn strike(&mut self, n: usize, e: &Strike, next: Option<usize>) -> Vec<f64> {
        let b = self.b;
        let k = self.k;
        let len = self.y.len();
        let sp = &b.spots[e.spot];
        let mut f = Vec::new();
        let mut yy: Option<f64> = None;
        let mut vv = -e.v;
        let mut fz_prev = 0.0;
        let mut kz = vec![Lanes::default(); b.n / LANES];
        let mut q_dyn = 0.0;
        let mut j = 0;
        // the head's strain now (each pole's own swing, fast part and all)
        let (mut st, mut sb) = self.strain_now();
        while n + j < len {
            if j == 0 || (n + j).is_multiple_of(BLOCK) {
                self.flush();
                self.hand_at(n + j);
                let mut q = [0.0f32; LANES];
                let kk = k as f32;
                for ((kzc, zb), (ei, eo)) in kz.iter_mut().zip(&self.zb).zip(sp.ein4.iter().zip(&sp.eout4)) {
                    let v = zb.mul(ei);
                    for l in 0..LANES {
                        kzc.r[l] = kk * v.r[l];
                        kzc.i[l] = kk * v.i[l];
                        q[l] += eo.r[l] * kzc.r[l] - eo.i[l] * kzc.i[l];
                    }
                }
                q_dyn = -2.0 * sum4(&q);
            }
            let st_now = st + sp.gam * fz_prev * fz_prev;
            // the stretch's push on the modes over the sample, the step, and the head under the stick
            let (kat, kab) = (tiny0(k * self.tmt * st_now), tiny0(k * self.tmb * sb));
            let mut wf4 = [0.0f32; LANES];
            for ((u, h), (zb, eo)) in self.u.iter_mut().zip(&b.ch).zip(self.zb.iter().zip(&sp.eout4)) {
                let (ur, ui) = (u.r, u.i);
                let pr = add4(scale4(h.tpt.r, kat), scale4(h.tpb.r, kab));
                let pi = add4(scale4(h.tpt.i, kat), scale4(h.tpb.i, kab));
                let qr = add4(scale4(h.tqt.r, kat), scale4(h.tqb.r, kab));
                let qi = add4(scale4(h.tqt.i, kat), scale4(h.tqb.i, kab));
                // u less the push p u + q conj(u), stepped
                let vr = sub4(
                    ur,
                    add4(sub4(mul4(pr, ur), mul4(pi, ui)), add4(mul4(qr, ur), mul4(qi, ui))),
                );
                let vi = sub4(
                    ui,
                    add4(add4(mul4(pr, ui), mul4(pi, ur)), sub4(mul4(qi, ur), mul4(qr, ui))),
                );
                let wr = sub4(mul4(zb.r, vr), mul4(zb.i, vi));
                let wi = add4(mul4(zb.r, vi), mul4(zb.i, vr));
                u.r = wr;
                u.i = wi;
                wf4 = add4(wf4, sub4(mul4(eo.r, wr), mul4(eo.i, wi)));
            }
            let wf = -2.0 * sum4(&wf4);
            let q = q_dyn + sp.r_res / (1.0 + self.tmt * st_now);
            let y0 = *yy.get_or_insert(wf + 1e-5);
            let tt = j as f64 * k;
            let hand = if tt < e.hold {
                e.hand
            } else if e.hand > 0.0 {
                -0.5 * e.hand
            } else {
                0.0
            };
            let yf = y0 + k * vv - k * k * hand / e.m;
            let df = wf - yf;
            let rr = -q + k * k / e.m;
            let fz = contact(df, rr, e.k, e.al);
            // the stick's push, both outputs, and the strain for the next sample
            let fz32 = tiny0(fz);
            let (mut a, mut a2, mut s4, mut b4) = ([0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES]);
            for ((u, h), kzc) in self.u.iter_mut().zip(&b.ch).zip(&kz) {
                let ur = add4(u.r, scale4(kzc.r, fz32));
                let ui = add4(u.i, scale4(kzc.i, fz32));
                u.r = ur;
                u.i = ui;
                a = add4(a, sub4(mul4(h.g.r, ur), mul4(h.g.i, ui)));
                a2 = add4(a2, sub4(mul4(h.gw.r, ur), mul4(h.gw.i, ui)));
                let (top, bottom) = strain4(h, ur, ui);
                s4 = add4(s4, top);
                b4 = add4(b4, bottom);
            }
            self.y[n + j] = -2.0 * sum4(&a);
            self.y2[n + j] = -2.0 * sum4(&a2);
            st = sum4(&s4);
            sb = sum4(&b4);
            yy = Some(yf + k * k * fz / e.m);
            vv += k * (fz - hand) / e.m;
            let gap = yf + k * k * fz / e.m - (wf + q * fz);
            f.push(fz);
            fz_prev = fz;
            j += 1;
            if gap > 3e-3 && vv > 0.0 && tt > e.hold {
                break;
            }
            if tt > e.hold + 0.5 {
                break;
            }
            if next.is_some_and(|nx| n + j >= nx) {
                break;
            }
        }
        f
    }

    /// Brush tips landing over samples `n0..n0 + m`, as (sample, node, push per sample, on the sample's second grid
    /// step: half a sample late).
    fn brush(&mut self, n0: usize, m: usize, tips: &[(usize, usize, f64, bool)]) {
        let b = self.b;
        let len = self.y.len();
        let nc = b.n / LANES;
        let mut ee = vec![Lanes::default(); nc];
        let mut eo = vec![Lanes::default(); nc];
        let mut at = 0;
        for j in 0..m {
            let n = n0 + j;
            if n >= len {
                break;
            }
            if n.is_multiple_of(BLOCK) || j == 0 {
                self.flush();
                self.hand_at(n);
                self.stretch(true);
            }
            let (mut any_e, mut any_o) = (false, false);
            while at < tips.len() && tips[at].0 == n {
                let (_, node, push, odd) = tips[at];
                let row = &b.bq[node * b.n * 2..(node + 1) * b.n * 2];
                let (acc, any) = if odd {
                    (&mut eo, &mut any_o)
                } else {
                    (&mut ee, &mut any_e)
                };
                if !*any {
                    acc.fill(Lanes::default());
                    *any = true;
                }
                let p = (push * self.k) as f32;
                for (c, (a, s)) in acc.iter_mut().zip(&b.bs).enumerate() {
                    for l in 0..LANES {
                        let q = 2 * (c * LANES + l);
                        a.r[l] += f32::from(row[q]) * s.r[l] * p;
                        a.i[l] += f32::from(row[q + 1]) * s.i[l] * p;
                    }
                }
                at += 1;
            }
            let (mut a, mut a2) = ([0.0f32; LANES], [0.0f32; LANES]);
            for (c, (u, h)) in self.u.iter_mut().zip(&b.ch).enumerate() {
                let mut v = self.z[c].mul(u);
                if any_e {
                    let w = self.z[c].mul(&ee[c]);
                    for l in 0..LANES {
                        v.r[l] += w.r[l];
                        v.i[l] += w.i[l];
                    }
                }
                if any_o {
                    let w = self.zh[c].mul(&eo[c]);
                    for l in 0..LANES {
                        v.r[l] += w.r[l];
                        v.i[l] += w.i[l];
                    }
                }
                *u = v;
                for l in 0..LANES {
                    a[l] += h.g.r[l] * v.r[l] - h.g.i[l] * v.i[l];
                    a2[l] += h.gw.r[l] * v.r[l] - h.gw.i[l] * v.i[l];
                }
            }
            self.y[n] = -2.0 * sum4(&a);
            self.y2[n] = -2.0 * sum4(&a2);
        }
    }
}

/// How many chunks of poles share a lane's sums in the free ring before they are added up in double precision.
const GROUP: usize = 32;

/// `m` samples of free poles, their heard sum added into `y`.
fn ring_heard(u: &mut [Lanes], z: &[Lanes], ch: &[Chunk], m: usize, y: &mut [f64; BLOCK]) {
    for ((u, z), ch) in u.chunks_mut(GROUP).zip(z.chunks(GROUP)).zip(ch.chunks(GROUP)) {
        let mut acc = [[0.0f32; LANES]; BLOCK];
        for ((u, z), h) in u.iter_mut().zip(z).zip(ch) {
            let (mut a, mut q) = (u.r, u.i);
            for row in acc.iter_mut().take(m) {
                for l in 0..LANES {
                    let r = z.r[l] * a[l] - z.i[l] * q[l];
                    let s = z.r[l] * q[l] + z.i[l] * a[l];
                    a[l] = r;
                    q[l] = s;
                    row[l] += h.g.r[l] * r - h.g.i[l] * s;
                }
            }
            u.r = a;
            u.i = q;
        }
        for (o, row) in y.iter_mut().zip(&acc).take(m) {
            *o += sum4(row);
        }
    }
}

/// `m` samples of free poles nobody hears, their sum at the far head's air added into `y2`.
fn ring_air(u: &mut [Lanes], z: &[Lanes], ch: &[Chunk], m: usize, y2: &mut [f64; BLOCK]) {
    for ((u, z), ch) in u.chunks_mut(GROUP).zip(z.chunks(GROUP)).zip(ch.chunks(GROUP)) {
        let mut acc = [[0.0f32; LANES]; BLOCK];
        for ((u, z), h) in u.iter_mut().zip(z).zip(ch) {
            let (mut a, mut q) = (u.r, u.i);
            for row in acc.iter_mut().take(m) {
                for l in 0..LANES {
                    let r = z.r[l] * a[l] - z.i[l] * q[l];
                    let s = z.r[l] * q[l] + z.i[l] * a[l];
                    a[l] = r;
                    q[l] = s;
                    row[l] += h.gw.r[l] * r - h.gw.i[l] * s;
                }
            }
            u.r = a;
            u.i = q;
        }
        for (o, row) in y2.iter_mut().zip(&acc).take(m) {
            *o += sum4(row);
        }
    }
}

/// `m` samples of free heard poles, to both outputs.
fn ring_both(u: &mut [Lanes], z: &[Lanes], ch: &[Chunk], m: usize, y: &mut [f64; BLOCK], y2: &mut [f64; BLOCK]) {
    for ((u, z), ch) in u.chunks_mut(GROUP).zip(z.chunks(GROUP)).zip(ch.chunks(GROUP)) {
        let mut acc = [[0.0f32; LANES]; BLOCK];
        let mut acc2 = [[0.0f32; LANES]; BLOCK];
        for ((u, z), h) in u.iter_mut().zip(z).zip(ch) {
            let (mut a, mut q) = (u.r, u.i);
            for (row, row2) in acc.iter_mut().zip(acc2.iter_mut()).take(m) {
                for l in 0..LANES {
                    let r = z.r[l] * a[l] - z.i[l] * q[l];
                    let s = z.r[l] * q[l] + z.i[l] * a[l];
                    a[l] = r;
                    q[l] = s;
                    row[l] += h.g.r[l] * r - h.g.i[l] * s;
                    row2[l] += h.gw.r[l] * r - h.gw.i[l] * s;
                }
            }
            u.r = a;
            u.i = q;
        }
        for i in 0..m {
            y[i] += sum4(&acc[i]);
            y2[i] += sum4(&acc2[i]);
        }
    }
}

/// `m` samples of free poles nobody hears or sees: their swing only (`u z^m`).
fn ring_quiet(u: &mut [Lanes], z: &[Lanes], m: usize) {
    for (u, z) in u.iter_mut().zip(z) {
        // z^m by squaring
        let mut p = Lanes {
            r: [1.0; LANES],
            i: [0.0; LANES],
        };
        let mut w = *z;
        let mut e = m;
        while e > 0 {
            if e & 1 == 1 {
                p = p.mul(&w);
            }
            w = w.mul(&w);
            e >>= 1;
        }
        *u = p.mul(u);
    }
}

/// The stick's force for the overlap `df` it would have, against the head's give `r` per newton: the sketch's
/// bisection.
fn contact(df: f64, r: f64, kk: f64, al: f64) -> f64 {
    if df <= 0.0 {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0, df);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if mid - df + r * kk * dmath::pow(mid, al) > 0.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    kk * dmath::pow(0.5 * (lo + hi), al)
}

// ----------------------------------------------------------------------------------------------- the synthesised parts

/// fd.rs's biquad.
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn bp(f: f64, q: f64, fs: f64) -> Biquad {
        let w = 2.0 * PI * f / fs;
        let al = dmath::sin(w) / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b0: al / a0,
            b1: 0.0,
            b2: -al / a0,
            a1: -2.0 * dmath::cos(w) / a0,
            a2: (1.0 - al) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }
    fn hp(f: f64, q: f64, fs: f64) -> Biquad {
        let w = 2.0 * PI * f / fs;
        let al = dmath::sin(w) / (2.0 * q);
        let a0 = 1.0 + al;
        let c = dmath::cos(w);
        Biquad {
            b0: (1.0 + c) / 2.0 / a0,
            b1: -(1.0 + c) / a0,
            b2: (1.0 + c) / 2.0 / a0,
            a1: -2.0 * c / a0,
            a2: (1.0 - al) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }
    fn tick(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// The rim's ring (five two-pole resonators struck by a 1.5 ms push) and its rattle, at the grid's rate.
fn rim(rims: &[(f64, f64)], noise: &[f64], fsg: f64) -> Vec<f64> {
    let n = noise.len();
    let kg = 1.0 / fsg;
    let modes = [
        (1620.0, 0.06, 1.0),
        (2710.0, 0.05, 0.8),
        (4130.0, 0.04, 0.6),
        (5520.0, 0.03, 0.4),
        (980.0, 0.05, 0.5),
    ];
    let mut res: Vec<(f64, f64, f64, f64, f64)> = modes
        .iter()
        .map(|&(f, t60, gn)| {
            let r = dmath::exp(-6.91 / (t60 * fsg));
            (2.0 * r * dmath::cos(2.0 * PI * f / fsg), -r * r, gn, 0.0, 0.0)
        })
        .collect();
    let dec = dmath::exp(-1.0 / (0.004 * fsg));
    let mut env: f64 = 0.0;
    let mut out = vec![0.0; n];
    for (s, o) in out.iter_mut().enumerate() {
        let t = s as f64 * kg;
        let mut rx = 0.0;
        for &(tr, v) in rims {
            if t >= tr && t < tr + 0.0015 {
                let x = (t - tr) / 0.0015;
                let sn = dmath::sin(PI * x);
                rx += v * sn * sn;
                env = env.max(v);
            }
        }
        env *= dec;
        let mut ring = 0.0;
        for b in res.iter_mut() {
            let y = b.0 * b.3 + b.1 * b.4 + rx * 0.02 * b.2;
            b.4 = b.3;
            b.3 = y;
            ring += y;
        }
        *o = ring + env * 0.004 * noise[s];
    }
    out
}

/// The wires' hiss from the far head's volume after each grid step (`vol`), as fd.rs synthesises it.
fn wires(vol: &[f64], noise: &[f64], a: f64, fsg: f64) -> Vec<f64> {
    let kg = 1.0 / fsg;
    let (thr, ws_t, gain) = (60.0, 0.06, 60.0);
    let att = 1.0 - dmath::exp(-1.0 / (0.0008 * fsg));
    let rel = 1.0 - dmath::exp(-1.0 / (ws_t * fsg));
    let mut bp = Biquad::bp(2200.0, 0.35, fsg);
    let mut hp = Biquad::hp(450.0, 0.7, fsg);
    let (mut env, mut vb_prev, mut prev) = (0.0, 0.0, 0.0);
    let area = PI * a * a;
    let mut out = vec![0.0; vol.len()];
    for (s, o) in out.iter_mut().enumerate() {
        let vb = (vol[s] - prev) / kg / area;
        prev = vol[s];
        let ab = ((vb - vb_prev) / kg).abs();
        vb_prev = vb;
        let drive = ((ab - thr) / thr).clamp(0.0, 60.0);
        let target = dmath::pow(drive, 0.75);
        env += (target - env) * if target > env { att } else { rel };
        let nz = hp.tick(bp.tick(noise[s])) * env * gain * 0.02;
        *o = nz * 0.95;
    }
    out
}

/// `x` low-passed forward and back (no delay; the note starts and ends at rest).
fn filtfilt(sos: &Sos, x: &[f64]) -> Vec<f64> {
    if x.is_empty() {
        return Vec::new();
    }
    let mut y = sosfilt(sos, x);
    y.reverse();
    let mut y = sosfilt(sos, &y);
    y.reverse();
    y
}

/// The tom's knock: a 1.5 ms burst of noise in the band the simulated contact leaves out (the sketch's `knock`), for
/// each stroke of the stick, as strong as the stroke against the riff's hardest (`vref`).
fn knock(strikes: &[Strike], level: f64, vref: f64, len: usize, seed: u64, fs: f64) -> Vec<f64> {
    let mut z = vec![0.0; len];
    let m = (0.008 * fs) as usize;
    let mut rng = Generator::new(seed);
    for s in strikes.iter().filter(|s| (s.k, s.al) == (STICK.1, STICK.2)) {
        let g = dmath::pow((s.vel / vref).max(0.0), 1.5);
        let i = (s.t * fs) as usize + 10;
        if i + m > len {
            continue;
        }
        for q in 0..m {
            let t = q as f64 / fs;
            let e = (t / 0.0002).min(1.0) * dmath::exp(-t / 0.0015);
            z[i + q] += rng.standard_normal() * e * g;
        }
    }
    let sos = butter_sos(FilterKind::Bp, &[1200.0, 6000.0], 2, fs);
    sosfilt(&sos, &z).iter().map(|v| v * level).collect()
}

// ------------------------------------------------------------------------------------------------ a note

/// The seed of repeat `variant` (the sketch's grid seed is 1).
fn seed(variant: u64) -> u64 {
    1 + variant
}

/// A note of drum `p` played `play`, `len` samples at `fs` (`kit_gm`: the kit's number for its snare).
fn drum_note(p: &HeadParts, play: &Play, len: usize, variant: u64, fs: f64, kit_gm: Option<i32>) -> Vec<f64> {
    if len == 0 {
        return Vec::new();
    }
    let b = bank(p);
    let mut jit = Generator::new(1000 + variant);
    let sc = score(play, p.wires, kit_gm, &mut jit);
    let ratio = b.ratio();
    let fsg = fs * ratio as f64;
    let steps = len * ratio + 1;
    let dr = draws(b, &sc, steps, seed(variant));
    let mut sim = Sim::new(b, sc.hands.clone(), len, fs, dr.wire_on, !dr.tips.is_empty());
    // the brush tips per sample: the grid's even step on it, its odd step half a sample later
    let fsr = fs / RM_FS;
    let tips: Vec<(usize, usize, f64, bool)> = dr
        .tips
        .iter()
        .map(|t| (t.step / ratio, t.node, -t.push / fsg * fs, t.step % ratio == 1))
        .collect();
    // runs of brush tips (a gap over 5 ms ends one)
    let mut runs: Vec<(usize, usize, usize, usize)> = Vec::new();
    let gap = (0.005 * fs) as usize;
    let mut i0 = 0;
    for i in 1..=tips.len() {
        if i == tips.len() || tips[i].0 - tips[i - 1].0 > gap {
            if i > i0 {
                runs.push((tips[i0].0, tips[i - 1].0 - tips[i0].0 + 1, i0, i));
            }
            i0 = i;
        }
    }
    let mut st: Vec<(usize, Strike)> = sc.strikes.iter().map(|e| (((e.t * fs).round()) as usize, *e)).collect();
    st.sort_by_key(|e| e.0);
    let mut applied: Vec<(usize, Vec<f64>, usize)> = Vec::new();
    let (mut n, mut si, mut ri) = (0usize, 0usize, 0usize);
    while n < len {
        let nxt = st.get(si).map_or(len, |e| e.0);
        let rnext = runs.get(ri).map_or(len, |r| r.0);
        if n < nxt && n < rnext {
            let m = (BLOCK - n % BLOCK).min(nxt - n).min(rnext - n).min(len - n);
            sim.hand_at(n);
            sim.stretch(false);
            sim.ring(n, m);
            n += m;
            continue;
        }
        if n >= rnext && (n < nxt || rnext <= nxt) {
            let (n0, m, a, c) = runs[ri];
            ri += 1;
            sim.brush(n0, m, &tips[a..c]);
            n = n0 + m;
            continue;
        }
        let (_, e) = st[si];
        si += 1;
        let next = st.get(si).map(|e| e.0);
        let f = sim.strike(n, &e, next);
        let used = f.len();
        applied.push((n, f, e.spot));
        n += used.max(1);
    }
    let mut y = std::mem::take(&mut sim.y);
    let y2 = std::mem::take(&mut sim.y2);
    // what the pruned bank misses at the microphones after each stroke (read at this rate)
    for (n0, f, spot) in &applied {
        let rm = &b.spots[*spot].rm;
        let lr = ((rm.len() as f64) * fsr) as usize;
        let at = |q: usize| -> f64 {
            if fsr == 1.0 {
                return rm[q];
            }
            let x = q as f64 / fsr;
            let i = x as usize;
            let fr = x - i as f64;
            let a = rm.get(i).copied().unwrap_or(0.0);
            let c = rm.get(i + 1).copied().unwrap_or(0.0);
            (a + (c - a) * fr) / fsr
        };
        let r: Vec<f64> = (0..lr).map(at).collect();
        let pushes = f.iter().filter(|v| **v != 0.0).count();
        if pushes > 400 {
            // a long press: by its spectrum
            for (o, v) in y.iter_mut().skip(*n0).zip(fftconvolve(f, &r)) {
                *o += v;
            }
            continue;
        }
        for (i, &fi) in f.iter().enumerate() {
            if fi == 0.0 {
                continue;
            }
            for (q, &rq) in r.iter().enumerate() {
                let o = n0 + i + q;
                if o >= len {
                    break;
                }
                y[o] += fi * rq;
            }
        }
    }
    // the parts made at the grid's rate: the brush tips' own push, the rim, the wires
    let mut xg = vec![0.0; steps];
    for t in &dr.tips {
        for &(o, v) in &b.nodes[t.node].taps {
            if t.step + o < steps {
                xg[t.step + o] += -t.push * v;
            }
        }
    }
    if !sc.rims.is_empty() {
        for (o, v) in xg.iter_mut().zip(rim(&sc.rims, &dr.rim, fsg)) {
            *o += v;
        }
    }
    if dr.wire_on {
        let up = resample_poly(&y2, ratio, 1);
        let lp = butter_sos(FilterKind::Lp, &[0.15625 * fsg], 8, fsg);
        let up = filtfilt(&lp, &up);
        let mut vol = vec![0.0; steps];
        for (v, u) in vol.iter_mut().skip(1).zip(&up) {
            *v = *u;
        }
        for (o, v) in xg.iter_mut().zip(wires(&vol, &dr.wire, b.a, fsg)) {
            *o += v;
        }
    }
    let read = if ratio == 1 {
        xg[1..].to_vec()
    } else {
        resample_poly(&xg[1..], 1, ratio)
    };
    for (o, v) in y.iter_mut().zip(&read) {
        *o += v;
    }
    if p.knock > 0.0 && !sc.strikes.is_empty() {
        let kn = knock(&sc.strikes, p.knock, p.knock_vel, len, 2000 + variant, fs);
        for (o, v) in y.iter_mut().zip(&kn) {
            *o += v;
        }
    }
    y
}

/// The note `play` on the drum `p`: `len` samples at `fs`, as repeat `variant`; cut before it has died away with a
/// short fade.
pub fn note(p: &HeadParts, play: &Play, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    if !(play.midi.is_finite() && play.dur.is_finite()) || len == 0 {
        return vec![0.0; len];
    }
    let mut x = drum_note(p, play, len, variant, fs, None);
    fade_end(&mut x, fs);
    x
}

fn fade_end(x: &mut [f64], fs: f64) {
    let nf = ((0.01 * fs) as usize).min(x.len());
    let len = x.len();
    for j in 0..nf {
        x[len - 1 - j] *= 0.5 - 0.5 * dmath::cos(PI * (j as f64 + 0.5) / nf as f64);
    }
}

/// How long the note `play` on `p` rings, s, at most `longest`: its strokes (a held roll or sweep), then the
/// drum's ring to 60 dB down (a third of it muffled), and a little quiet.
pub fn rings_for(p: &HeadParts, play: &Play, longest: f64) -> f64 {
    let dur = if play.dur.is_finite() { play.dur.max(0.0) } else { 0.0 };
    let held = match play.technique {
        Technique::Roll | Technique::PressRoll | Technique::OpenRoll | Technique::BrushSweep => dur + 0.1,
        Technique::Flam | Technique::Drag => 0.07,
        _ => 0.0,
    };
    let mut ring = bank(p).t60;
    match play.mute {
        Mute::Muted => ring *= 0.35,
        Mute::Choked => ring = ring.min(dur + 0.1),
        Mute::Clipped => ring = ring.min(0.1),
        _ => {}
    }
    if play.technique == Technique::DeadStroke {
        ring = ring.min(dur.max(0.05) + 0.15);
    }
    (held + ring + 0.05).min(longest)
}

// ------------------------------------------------------------------------------------------------ the kit

/// A piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Kick,
    Snare(i32),
    Tom(usize),
    Cymbal(super::cymbal::Cymbal),
}

/// The kit's drums as the DRUMS voice has them today: a plain note snaps to the nearest.
pub const DRUM_KEYS: [i32; 6] = [36, 38, 41, 45, 48, 49];

/// Which piece `play` strikes: a plain note snaps to the kit's drums ([`DRUM_KEYS`], as today's DRUMS voice does);
/// a note asked any other way (a technique, a mallet, a spot, a mute) is read by its General MIDI number.
fn piece(play: &Play) -> Piece {
    use super::cymbal::Cymbal;
    let plain = play.technique == Technique::Normal
        && play.mallet.is_none()
        && play.position.is_none()
        && play.mute == Mute::Open;
    let m = if play.midi.is_finite() { play.midi } else { 38.0 };
    let snap = || {
        DRUM_KEYS
            .iter()
            .copied()
            .min_by(|a, b| (f64::from(*a) - m).abs().total_cmp(&(f64::from(*b) - m).abs()))
            .unwrap_or(38)
    };
    let gm = if plain { snap() } else { m.round() as i32 };
    if let Some(c) = Cymbal::of_play(gm, play) {
        return Piece::Cymbal(c);
    }
    match gm {
        35 | 36 => Piece::Kick,
        37..=40 => Piece::Snare(gm),
        41 | 43 => Piece::Tom(2),
        45 | 47 => Piece::Tom(1),
        48 | 50 => Piece::Tom(0),
        _ => match snap() {
            36 => Piece::Kick,
            38 => Piece::Snare(38),
            41 => Piece::Tom(2),
            45 => Piece::Tom(1),
            48 => Piece::Tom(0),
            _ => Piece::Cymbal(Cymbal::Crash),
        },
    }
}

fn db(x: f64) -> f64 {
    dmath::pow(10.0, x / 20.0)
}

/// The note `play` on the kit `k`: its piece's (by number, see [`piece`]), at the piece's level, `len` samples at
/// `fs`, mono (the cymbal's two sides taken back to one before the part places it).
pub fn kit_note(k: &KitParts, play: &Play, len: usize, variant: u64, fs: f64) -> Vec<f64> {
    use super::cymbal;
    if !(play.midi.is_finite() && play.dur.is_finite()) || len == 0 {
        return vec![0.0; len];
    }
    let g = &k.gains;
    let mut x: Vec<f64> = match piece(play) {
        Piece::Kick => {
            let x = super::struck::note(&super::struck::StruckParts::KICK, play, len, variant, fs);
            x.iter().map(|v| v * db(g.kick)).collect()
        }
        Piece::Snare(gm) => {
            let x = drum_note(&k.snare, play, len, variant, fs, Some(gm));
            x.iter().map(|v| v * db(g.snare)).collect()
        }
        Piece::Tom(i) => {
            let x = drum_note(&k.toms[i], play, len, variant, fs, None);
            let gi = [g.tom48, g.tom45, g.tom41][i];
            x.iter().map(|v| v * db(gi)).collect()
        }
        Piece::Cymbal(c) => {
            let gc = match c {
                cymbal::Cymbal::RideBow | cymbal::Cymbal::RideBell => g.ride,
                cymbal::Cymbal::Crash => g.crash,
                _ => g.hh,
            };
            let st = cymbal::hit(
                c,
                cymbal::strength(play),
                cymbal::choke_of(c, play, None),
                6 + variant,
                fs,
            );
            let pan = c.pan();
            let (gl, gr) = ((0.5 * (1.0 - pan)).sqrt(), (0.5 * (1.0 + pan)).sqrt());
            st.iter().map(|s| 0.5 * (s[0] / gl + s[1] / gr) * db(gc)).collect()
        }
    };
    x.resize(len, 0.0);
    fade_end(&mut x, fs);
    x
}

/// How long the kit's note `play` rings, s, at most `longest`.
pub fn kit_rings_for(k: &KitParts, play: &Play, longest: f64) -> f64 {
    use super::cymbal;
    match piece(play) {
        Piece::Kick => super::struck::rings_for(&super::struck::StruckParts::KICK, play, longest),
        Piece::Snare(_) => rings_for(&k.snare, play, longest),
        Piece::Tom(i) => rings_for(&k.toms[i], play, longest),
        Piece::Cymbal(c) => {
            let t = cymbal::choke_of(c, play, None).map_or(c.secs(), |t| (t + 0.03).min(c.secs()));
            t.min(longest)
        }
    }
}

/// The kit's piece for a note, for its part to place (its pan): 0 the kick, 1 the snare, 2 to 4 the toms high to
/// floor, 5 the hi-hat, 6 the ride, 7 the crash.
pub fn kit_piece(play: &Play) -> usize {
    use super::cymbal::Cymbal;
    match piece(play) {
        Piece::Kick => 0,
        Piece::Snare(_) => 1,
        Piece::Tom(i) => 2 + i,
        Piece::Cymbal(Cymbal::RideBow | Cymbal::RideBell) => 6,
        Piece::Cymbal(Cymbal::Crash) => 7,
        Piece::Cymbal(_) => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::engine2::play::Swell;

    const FS: f64 = 48_000.0;

    const SN8: HeadParts = HeadParts {
        name: "Sn8",
        tables: include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../bf-content/data/voices/SNARE_DRUM.ve2h"
        )),
        drum: 0,
        wires: true,
        knock: 0.0,
        knock_vel: 1.0,
    };
    const KIT_TABLES: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../bf-content/data/voices/DRUMS.ve2h"
    ));
    /// The kit's high tom with its stick knock, as DRUMS has it.
    const TOM48: HeadParts = HeadParts {
        name: "Dk8 tom 48",
        tables: KIT_TABLES,
        drum: 1,
        wires: false,
        knock: 9.922,
        knock_vel: 0.8,
    };
    const KIT: KitParts = KitParts {
        snare: HeadParts {
            name: "Dk8 snare",
            drum: 0,
            wires: true,
            knock: 0.0,
            knock_vel: 1.0,
            ..TOM48
        },
        toms: [
            TOM48,
            HeadParts {
                drum: 2,
                knock: 8.623,
                knock_vel: 0.81,
                ..TOM48
            },
            HeadParts {
                drum: 3,
                knock: 38.126,
                knock_vel: 0.84,
                ..TOM48
            },
        ],
        gains: KitGains::F,
    };

    /// The note as long as it rings.
    fn ring(p: &HeadParts, play: &Play, variant: u64, fs: f64) -> Vec<f64> {
        let n = (rings_for(p, play, 12.0) * fs) as usize;
        note(p, play, n, variant, fs)
    }

    fn seg(x: &[f64], a: f64, b: f64, fs: f64) -> &[f64] {
        let j = ((b * fs) as usize).min(x.len());
        &x[((a * fs) as usize).min(j)..j]
    }

    /// The level over `a..b` seconds, dB.
    fn level(x: &[f64], a: f64, b: f64, fs: f64) -> f64 {
        let s = seg(x, a, b, fs);
        let e = s.iter().map(|v| v * v).sum::<f64>() / s.len().max(1) as f64;
        10.0 * dmath::log10(e.max(1e-30))
    }

    /// The level from `lo` to `hi` Hz over `a..b` seconds, dB (a 4th-order band-pass).
    fn band(x: &[f64], lo: f64, hi: f64, a: f64, b: f64, fs: f64) -> f64 {
        let sos = butter_sos(FilterKind::Bp, &[lo, hi], 2, fs);
        level(&sosfilt(&sos, x), a, b, fs)
    }

    /// How far `b` is from `a`: the rms of their difference over `a`'s (the shorter one padded with silence).
    fn differs(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().max(b.len());
        let at = |x: &[f64], i: usize| x.get(i).copied().unwrap_or(0.0);
        let d: f64 = (0..n)
            .map(|i| {
                let e = at(a, i) - at(b, i);
                e * e
            })
            .sum();
        let e: f64 = a.iter().map(|v| v * v).sum();
        (d / e.max(1e-30)).sqrt()
    }

    fn peak(x: &[f64]) -> f64 {
        x.iter().fold(0.0, |m: f64, v| m.max(v.abs()))
    }

    fn with(technique: Technique, dur: f64) -> Play {
        Play {
            technique,
            ..Play::plain(72.0, dur, 0.7)
        }
    }

    #[test]
    fn every_technique_sounds_and_changes_the_stroke() {
        let plain = ring(&SN8, &Play::plain(72.0, 0.25, 0.7), 0, FS);
        let loudest = peak(&ring(
            &SN8,
            &Play {
                accent: 1.0,
                ..Play::plain(72.0, 0.25, 1.0)
            },
            0,
            FS,
        ));
        let brush = |t: Technique, d: f64| Play {
            mallet: Some(Mallet::Brush),
            ..with(t, d)
        };
        let asks: Vec<(&str, Play)> = vec![
            ("flam", with(Technique::Flam, 0.25)),
            ("drag", with(Technique::Drag, 0.25)),
            ("rimshot", with(Technique::Rimshot, 0.25)),
            (
                "rim alone",
                Play {
                    position: Some(1.0),
                    ..with(Technique::Rimshot, 0.25)
                },
            ),
            ("cross-stick", with(Technique::CrossStick, 0.25)),
            ("brush tap", brush(Technique::Normal, 0.25)),
            ("brush sweep", brush(Technique::BrushSweep, 1.0)),
            ("press roll", with(Technique::PressRoll, 1.0)),
            ("open roll", with(Technique::OpenRoll, 1.0)),
            ("single-stroke roll", with(Technique::Roll, 1.0)),
            ("dead stroke", with(Technique::DeadStroke, 0.25)),
            ("snares off", with(Technique::SnaresOff, 0.25)),
            (
                "centre",
                Play {
                    position: Some(0.0),
                    ..Play::plain(72.0, 0.25, 0.7)
                },
            ),
            (
                "edge",
                Play {
                    position: Some(0.85),
                    ..Play::plain(72.0, 0.25, 0.7)
                },
            ),
            (
                "muffled",
                Play {
                    mute: Mute::Muted,
                    ..Play::plain(72.0, 0.25, 0.7)
                },
            ),
            (
                "choked",
                Play {
                    mute: Mute::Choked,
                    ..Play::plain(72.0, 0.1, 0.7)
                },
            ),
            (
                "clipped",
                Play {
                    mute: Mute::Clipped,
                    ..Play::plain(72.0, 0.25, 0.7)
                },
            ),
            (
                "hand",
                Play {
                    mallet: Some(Mallet::Hand),
                    ..Play::plain(72.0, 0.25, 0.7)
                },
            ),
            (
                "felt",
                Play {
                    mallet: Some(Mallet::TimpaniGeneral),
                    ..Play::plain(72.0, 0.25, 0.7)
                },
            ),
            (
                "accent",
                Play {
                    accent: 1.0,
                    ..Play::plain(72.0, 0.25, 0.7)
                },
            ),
        ];
        for (what, play) in asks {
            let x = ring(&SN8, &play, 0, FS);
            assert!(x.iter().all(|v| v.is_finite()), "{what}");
            assert!(
                peak(&x) < 2.0 * loudest,
                "{what}: peak {} (the loudest stroke {loudest})",
                peak(&x)
            );
            assert!(
                differs(&plain, &x) > 0.05,
                "{what}: {:.3} from the plain stroke",
                differs(&plain, &x)
            );
        }
    }

    #[test]
    fn louder_is_louder_and_brighter() {
        // the snare's head (its snares off: the wires' hiss follows the far head, not the stick) and a tom
        for (p, t, lo, hi, more) in [
            (SN8, Technique::SnaresOff, 1000.0, 4000.0, 0.2),
            (TOM48, Technique::Normal, 2000.0, 8000.0, 1.0),
        ] {
            let at = |vel: f64| ring(&p, &Play { vel, ..with(t, 0.25) }, 0, FS);
            let (soft, hard) = (at(0.3), at(0.9));
            let louder = level(&hard, 0.0, 0.1, FS) - level(&soft, 0.0, 0.1, FS);
            assert!(louder > 6.0, "{}: {louder:.2} dB", p.name);
            let bright = |x: &[f64]| band(x, lo, hi, 0.0, 0.05, FS) - level(x, 0.0, 0.05, FS);
            assert!(
                bright(&hard) > bright(&soft) + more,
                "{}: {:.2} vs {:.2} dB",
                p.name,
                bright(&hard),
                bright(&soft)
            );
        }
    }

    #[test]
    fn the_snares_buzz_only_when_on() {
        let on = ring(&SN8, &Play::plain(72.0, 0.25, 0.7), 0, FS);
        let off = ring(&SN8, &with(Technique::SnaresOff, 0.25), 0, FS);
        let buzz = band(&on, 4000.0, 12_000.0, 0.03, 0.25, FS) - band(&off, 4000.0, 12_000.0, 0.03, 0.25, FS);
        assert!(buzz > 6.0, "the wires add {buzz:.2} dB over 4 kHz");
        let low = band(&on, 100.0, 400.0, 0.0, 0.1, FS) - band(&off, 100.0, 400.0, 0.0, 0.1, FS);
        assert!(low.abs() < 2.0, "the head itself moves {low:.2} dB");
    }

    #[test]
    fn another_rate_is_the_same_drum() {
        for p in [SN8, TOM48] {
            let play = Play::plain(72.0, 0.25, 0.7);
            let a = ring(&p, &play, 0, FS);
            let b = ring(&p, &play, 0, 44_100.0);
            assert!(b.iter().all(|v| v.is_finite()), "{}", p.name);
            let d = level(&b, 0.0, 0.3, 44_100.0) - level(&a, 0.0, 0.3, FS);
            assert!(d.abs() < 0.5, "{}: {d:.2} dB", p.name);
            for (lo, hi) in [(100.0, 400.0), (400.0, 1600.0), (1600.0, 6400.0)] {
                let d = band(&b, lo, hi, 0.0, 0.3, 44_100.0) - band(&a, lo, hi, 0.0, 0.3, FS);
                assert!(d.abs() < 1.0, "{}: {lo}-{hi} Hz {d:.2} dB", p.name);
            }
        }
    }

    #[test]
    fn repeats_differ_and_the_same_note_is_the_same() {
        for (p, play) in [
            (SN8, Play::plain(72.0, 0.25, 0.7)),
            (SN8, with(Technique::Flam, 0.25)),
            (TOM48, Play::plain(72.0, 0.25, 0.7)),
        ] {
            let a = ring(&p, &play, 0, FS);
            assert_eq!(a, ring(&p, &play, 0, FS), "{}", p.name);
            assert_ne!(a, ring(&p, &play, 1, FS), "{}", p.name);
        }
    }

    #[test]
    fn odd_asks_stay_finite() {
        let n = (0.5 * FS) as usize;
        let odd = [
            Play::plain(72.0, 0.25, 0.0),
            Play {
                accent: 1.0,
                ..Play::plain(72.0, 0.25, 2.0)
            },
            Play {
                position: Some(f64::NAN),
                ..Play::plain(72.0, 0.25, 0.7)
            },
            Play {
                position: Some(9.0),
                ..Play::plain(72.0, 0.25, 0.7)
            },
            with(Technique::Roll, 0.0),
            Play {
                swell: Some(Swell {
                    from: 0.2,
                    to: 1.5,
                    over: 0.0,
                }),
                ..with(Technique::PressRoll, 0.4)
            },
            Play {
                mute: Mute::Choked,
                ..Play::plain(72.0, -1.0, 0.7)
            },
        ];
        for play in odd {
            let x = note(&SN8, &play, n, 0, FS);
            assert_eq!(x.len(), n);
            assert!(x.iter().all(|v| v.is_finite()), "{play:?}");
        }
        assert!(
            note(&SN8, &Play::plain(72.0, f64::NAN, 0.7), n, 0, FS)
                .iter()
                .all(|v| *v == 0.0)
        );
        assert!(
            note(&SN8, &Play::plain(f64::NAN, 0.25, 0.7), n, 0, FS)
                .iter()
                .all(|v| *v == 0.0)
        );
        assert!(note(&SN8, &Play::plain(72.0, 0.25, 0.7), 0, 0, FS).is_empty());
    }

    #[test]
    fn a_hand_on_the_head_stops_it() {
        // the batter stopped (the snare's own head, its snares off: the far head the hand does not touch keeps the
        // wires hissing a while, as on the grid)
        for (p, t, choke, muffle) in [
            (SN8, Technique::SnaresOff, 20.0, 10.0),
            (TOM48, Technique::Normal, 30.0, 10.0),
        ] {
            let plain = ring(&p, &with(t, 0.1), 0, FS);
            let under = |mute: Mute| {
                let x = note(&p, &Play { mute, ..with(t, 0.1) }, plain.len(), 0, FS);
                (level(&plain, 0.15, 0.3, FS) - level(&x, 0.15, 0.3, FS), x)
            };
            let (choked, _) = under(Mute::Choked);
            assert!(
                choked > choke,
                "{}: choked at 0.1 s, {choked:.2} dB under at 0.15-0.3 s",
                p.name
            );
            let (clipped, x) = under(Mute::Clipped);
            assert!(clipped > 30.0, "{}: clipped {clipped:.2} dB under", p.name);
            let early = level(&plain, 0.0, 0.01, FS) - level(&x, 0.0, 0.01, FS);
            assert!(
                early.abs() < 1.0,
                "{}: clipped keeps its stroke ({early:.2} dB)",
                p.name
            );
            let (muffled, _) = under(Mute::Muted);
            assert!(muffled > muffle, "{}: muffled {muffled:.2} dB under", p.name);
        }
    }

    #[test]
    fn rolls_hold_their_length_and_swell() {
        let rolled = ring(
            &SN8,
            &Play {
                swell: Some(Swell {
                    from: 0.35,
                    to: 1.0,
                    over: 1.5,
                }),
                ..with(Technique::PressRoll, 1.5)
            },
            0,
            FS,
        );
        let grew = level(&rolled, 1.2, 1.4, FS) - level(&rolled, 0.1, 0.3, FS);
        assert!(grew > 3.0, "the press roll's swell: {grew:.2} dB");
        let open = ring(&SN8, &with(Technique::OpenRoll, 1.5), 0, FS);
        let held = level(&open, 1.2, 1.4, FS) - level(&open, 0.1, 0.3, FS);
        assert!(held.abs() < 4.0, "the open roll holds: {held:.2} dB");
        let plain = ring(&SN8, &Play::plain(72.0, 0.25, 0.7), 0, FS);
        let over = level(&open, 1.2, 1.4, FS) - level(&plain, 1.2, 1.4, FS);
        assert!(
            over > 20.0,
            "the roll still plays at 1.3 s: {over:.2} dB over a single stroke's ring"
        );
    }

    #[test]
    fn the_edge_is_thinner_and_quieter_than_the_centre() {
        let at = |pos: f64| {
            ring(
                &SN8,
                &Play {
                    position: Some(pos),
                    ..with(Technique::SnaresOff, 0.25)
                },
                0,
                FS,
            )
        };
        let (centre, edge) = (at(0.0), at(0.85));
        let high = |x: &[f64]| band(x, 1000.0, 4000.0, 0.0, 0.2, FS) - level(x, 0.0, 0.2, FS);
        assert!(
            high(&edge) > high(&centre) + 3.0,
            "over 1 kHz: edge {:.2} dB, centre {:.2} dB",
            high(&edge),
            high(&centre)
        );
        let quieter = level(&centre, 0.0, 0.2, FS) - level(&edge, 0.0, 0.2, FS);
        assert!(quieter > 6.0, "the edge {quieter:.2} dB under the centre");
    }

    #[test]
    fn the_toms_knock_with_the_stick() {
        let play = Play::plain(72.0, 0.25, 0.8);
        let x = ring(&TOM48, &play, 0, FS);
        let bare = ring(&HeadParts { knock: 0.0, ..TOM48 }, &play, 0, FS);
        let click = band(&x, 2000.0, 8000.0, 0.0, 0.015, FS) - band(&bare, 2000.0, 8000.0, 0.0, 0.015, FS);
        assert!(
            click > 1.0,
            "the knock adds {click:.2} dB over 2 kHz in the first 15 ms"
        );
        let later = level(&x, 0.2, 0.4, FS) - level(&bare, 0.2, 0.4, FS);
        assert!(later.abs() < 0.5, "and leaves the ring: {later:.2} dB");
    }

    #[test]
    fn the_kit_snaps_plain_notes_and_reads_asked_ones() {
        let plain = |m: f64| kit_piece(&Play::plain(m, 0.25, 0.7));
        assert_eq!(plain(36.0), 0);
        assert_eq!(plain(39.0), 1);
        assert_eq!(plain(37.0), 0);
        assert_eq!(plain(47.0), 2);
        assert_eq!(plain(43.0), 4);
        assert_eq!(plain(60.0), 7);
        let asked = |m: f64, t: Technique| {
            kit_piece(&Play {
                technique: t,
                ..Play::plain(m, 0.25, 0.7)
            })
        };
        assert_eq!(asked(37.0, Technique::CrossStick), 1);
        assert_eq!(asked(42.0, Technique::HatClosed), 5);
        assert_eq!(asked(53.0, Technique::Bell), 6);
        let placed = |m: f64| {
            kit_piece(&Play {
                position: Some(0.3),
                ..Play::plain(m, 0.25, 0.7)
            })
        };
        assert_eq!(placed(47.0), 3);
        assert_eq!(placed(43.0), 4);
        // the kit's snare at its level: the drum's note times its gain
        let play = Play::plain(38.0, 0.25, 0.7);
        let n = (0.5 * FS) as usize;
        let k = kit_note(&KIT, &play, n, 0, FS);
        let mut s = drum_note(&KIT.snare, &play, n, 0, FS, Some(38));
        fade_end(&mut s, FS);
        for (a, b) in k.iter().zip(&s) {
            assert!((a - b * db(KitGains::F.snare)).abs() <= 1e-12 * b.abs().max(1.0));
        }
    }
}

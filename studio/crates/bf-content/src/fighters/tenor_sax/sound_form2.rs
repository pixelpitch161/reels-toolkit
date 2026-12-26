//! TENOR SAX's second form, THE GOOSE (`docs/studio/2026-12-23-tenor-sax-rework-design.md`), heard.
//!
//! **The honk** ([`honk`]) is the fighter: "a-HONK", a grunt 60 ms before the blow that breaks to its octave on the very
//! frame of the blow. The heavier the thing it hits with, the lower the honk: a thing under 20 is only air, then the
//! chord's fifth, its third, its root. It never honks for a miss (the beak claps on nothing), and its overtones only
//! fight in the three great ones: "!", the flock's and the last SNAP. While it makes a sound of its own its written tune
//! rests (one bird, one horn), and the enemy gives way a little under every honk.
//!
//! **Its walk** is the shuffle: two dry slaps, long and short, the low root and the fifth. The beak shuts with a TOK.
//! While it stares it makes no sound at all.
//!
//! **Its song** is "Go Tell Aunt Rhody" (1752; the old grey goose is dead) in the fight's own key. Every letter it steals
//! is one line of it: a group of notes as it bites, one as the letter POPs out, one as it starts to stare, and the
//! last note is the honk of the blow. It sings the first three lines and then the first again, never the fourth: when it
//! goes for the health bar it starts that one and the bar creaks where its last note belongs; when it wins it sings it
//! to the end; when it loses the enemy does.
//!
//! **Its children** peep on a mouthpiece alone, after the enemy's last note, one, two and three eighths late.

use std::collections::BTreeMap;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::{Event, Value};
use bf_core::grid::Grid;
use bf_core::harmony::Harmony;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Played, Sound};
use bf_sound::voice::engine2::play::{Play, Technique};
use bf_sound::voice::engine2::reed::LineNote;

use super::super::voice::{GRUNT, Honk, VOWELS, honk, peep, sung};
use super::{TenorSaxSound, bad};

/// The form this file plays.
const FORM: i64 = 2;
/// The lowest root of its part: its lowest note, A flat 2.
const LOW: i32 = 44;
/// An event this many seconds after the K.O. is still the K.O.'s own blow.
const SAME: f64 = 0.01;

/// "Go Tell Aunt Rhody" in steps of the scale: four lines, each in four groups of notes, a group a beat.
const RHODY: [[&[usize]; 4]; 4] = [
    [&[3], &[3, 2], &[1], &[1]],
    [&[2], &[2], &[3, 2], &[1]],
    [&[5], &[5, 4], &[3], &[3]],
    [&[2, 1], &[2, 3], &[1], &[1]],
];
/// The line it never finishes.
const DEAD: usize = 3;

/// The silences in which everything stops, at most so many in a fight.
const LOOKS: usize = 3;
/// The tug's flutter, times a second, at its start and as the letter comes out; for the health bar half as quick.
const TUG: (f64, f64) = (10.0, 25.0);
/// Nothing at all, before the POP, seconds.
const HELD_BREATH: f64 = 0.04;
/// How far the enemy gives way under a honk, and for how long, seconds.
const WAY: f64 = 0.7;
const WAY_SECS: f64 = 0.12;

/// The level of its own horn (RMS on its bus): a full honk, and a note of its song.
const HONK: f64 = 0.24;
const SONG: f64 = 0.13;
/// The HONK of its win, seconds.
const WON: f64 = 0.5;

/// A number of an event, or `or` where it has none.
fn num(e: &Event, i: usize, or: f64) -> f64 {
    match e.fields.get(i.wrapping_sub(2)) {
        Some(Value::Float(x)) if x.is_finite() => *x,
        Some(Value::Int(n)) => *n as f64,
        _ => or,
    }
}

/// A word of an event, or nothing.
fn word(e: &Event, i: usize) -> &str {
    match e.fields.get(i.wrapping_sub(2)) {
        Some(Value::Str(s)) => s,
        _ => "",
    }
}

/// A time an event tells of, not before the event and not more than `most` seconds after it (else `or` after it).
fn later(e: &Event, i: usize, or: f64, most: f64) -> f64 {
    let t = num(e, i, e.t + or);
    if t >= e.t && t <= e.t + most { t } else { e.t + or }
}

/// Where a thing at `x` (ring units) is heard.
fn place(x: f64) -> f64 {
    (x / 5.0).clamp(-0.6, 0.6)
}

/// A number between 0 and 1 out of a seed, the same every time.
fn chance(seed: u64) -> f64 {
    let x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5851_F42D_4C95_7F2D;
    let x = (x ^ (x >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (x >> 40) as f64 / (1u64 << 24) as f64
}

fn seed_at(t: f64) -> u64 {
    (t.max(0.0) * 1000.0) as u64 % 99_991
}

// ---------------------------------------------------------------------------------------------------------------------
// the things: each peaks at 1

fn samples(secs: f64) -> usize {
    (secs.clamp(0.0, 12.0) * SRF) as usize
}

/// `x` with its loudest sample at 1.
fn full(mut x: Vec<f64>) -> Vec<f64> {
    let peak = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= peak);
    x
}

/// `secs` of a sound worked out from the time (s).
fn drawn(secs: f64, f: impl Fn(f64) -> f64) -> Vec<f64> {
    full((0..samples(secs)).map(|i| f(i as f64 / SRF)).collect())
}

/// Noise between `lo` and `hi` Hz under `env` (of the time, s).
fn hush(secs: f64, lo: f64, hi: f64, seed: u64, env: impl Fn(f64) -> f64) -> Vec<f64> {
    let x = synth::bp(&synth::noise(seed, samples(secs).max(64)), lo, hi, 2);
    full(x.iter().enumerate().map(|(i, v)| v * env(i as f64 / SRF)).collect())
}

/// Several things in one, each `(seconds in, how loud, what)`.
fn together(parts: Vec<(f64, f64, Vec<f64>)>) -> Vec<f64> {
    let n = parts.iter().map(|(t, _, x)| samples(*t) + x.len()).max().unwrap_or(0);
    let mut out = vec![0.0; n];
    for (t, g, x) in &parts {
        for (o, v) in out[samples(*t)..].iter_mut().zip(x) {
            *o += g * v;
        }
    }
    full(out)
}

/// A key's click: two hard little pads.
fn click(f: f64, seed: u64) -> Vec<f64> {
    let ring = drawn(0.03, |t| {
        dmath::sin(TAU * f * t) * dmath::exp(-t / 0.004) + 0.6 * dmath::sin(TAU * 0.21 * f * t) * dmath::exp(-t / 0.007)
    });
    together(vec![
        (0.0, 1.0, ring),
        (0.0, 0.5, hush(0.01, 1800.0, 7000.0, seed, |t| dmath::exp(-t / 0.0016))),
    ])
}

/// TOK: a slap with the keys shut. A short hollow knock at `f` Hz (the closed tube), the tongue's smack on it.
fn tok(f: f64, seed: u64) -> Vec<f64> {
    let tube = drawn(0.12, |t| {
        (dmath::sin(TAU * f * t)
            + 0.55 * dmath::sin(TAU * 2.98 * f * t) * dmath::exp(-t / 0.012)
            + 0.3 * dmath::sin(TAU * 5.1 * f * t) * dmath::exp(-t / 0.006))
            * dmath::exp(-t / 0.021)
    });
    together(vec![
        (0.0, 1.0, tube),
        (0.0, 0.8, hush(0.02, 900.0, 5200.0, seed, |t| dmath::exp(-t / 0.0028))),
        (0.006, 0.45, click(1500.0, seed + 1)),
    ])
}

/// The beak shuts on nothing: a clap with no tube behind it.
fn clap(seed: u64) -> Vec<f64> {
    together(vec![
        (0.0, 1.0, hush(0.03, 1200.0, 4200.0, seed, |t| dmath::exp(-t / 0.004))),
        (
            0.0,
            0.5,
            drawn(0.04, |t| dmath::sin(TAU * 1150.0 * t) * dmath::exp(-t / 0.005)),
        ),
        (
            0.014,
            0.35,
            hush(0.02, 1500.0, 5000.0, seed + 1, |t| dmath::exp(-t / 0.003)),
        ),
    ])
}

/// POP: a cork, the driest thing it has. It is over in three hundredths of a second.
fn pop(seed: u64) -> Vec<f64> {
    let cork = drawn(0.034, |t| {
        let u = t / 0.034;
        dmath::sin(TAU * (430.0 * t + 0.5 * 26_000.0 * t * t)) * dmath::exp(-t / 0.009) * (1.0 - u)
    });
    together(vec![
        (0.0, 1.0, cork),
        (0.0, 0.7, hush(0.008, 1500.0, 9000.0, seed, |t| dmath::exp(-t / 0.0012))),
    ])
}

/// "Pif": the honk of a thing that weighs nothing, only the air.
fn pif(seed: u64) -> Vec<f64> {
    together(vec![
        (
            0.0,
            0.5,
            hush(0.05, 500.0, 1100.0, seed, |t| dmath::sin(PI * (t / 0.05).min(1.0))),
        ),
        (
            GRUNT,
            1.0,
            hush(0.13, 900.0, 3600.0, seed + 1, |t| {
                (t / 0.004).min(1.0) * dmath::exp(-t / 0.035)
            }),
        ),
    ])
}

/// One flat webbed foot.
fn slap(f: f64, seed: u64) -> Vec<f64> {
    together(vec![
        (0.0, 1.0, hush(0.05, 500.0, 2600.0, seed, |t| dmath::exp(-t / 0.007))),
        (
            0.0,
            0.8,
            drawn(0.06, |t| dmath::sin(TAU * f * t) * dmath::exp(-t / 0.014)),
        ),
    ])
}

/// Something hard and light lands: a digit, a letter.
fn clack(f: f64, seed: u64) -> Vec<f64> {
    let hit = |f: f64| {
        drawn(0.07, move |t| {
            dmath::sin(TAU * f * t) * dmath::exp(-t / 0.011)
                + 0.5 * dmath::sin(TAU * 2.4 * f * t) * dmath::exp(-t / 0.005)
        })
    };
    together(vec![
        (0.0, 1.0, hit(f)),
        (0.0, 0.4, hush(0.012, 1500.0, 6000.0, seed, |t| dmath::exp(-t / 0.002))),
        (0.075, 0.4, hit(1.07 * f)),
        (0.12, 0.18, hit(1.11 * f)),
    ])
}

/// It breaks: a crack and its crumbs.
fn crack(secs: f64, seed: u64) -> Vec<f64> {
    let mut parts = vec![(0.0, 1.0, hush(0.05, 700.0, 6500.0, seed, |t| dmath::exp(-t / 0.008)))];
    for j in 0..9u64 {
        let u = chance(seed + j);
        let at = secs * u * u;
        parts.push((
            at,
            0.4 * (1.0 - 0.8 * u),
            clack(1300.0 + 1500.0 * chance(seed + 31 * j), seed + j)[..1400].to_vec(),
        ));
    }
    together(parts)
}

/// A blow's weight, `heavy` 0 to 1.
fn thwack(heavy: f64, seed: u64) -> Vec<f64> {
    together(vec![
        (
            0.0,
            1.0,
            full(synth::thud(
                0.12 + 0.2 * heavy,
                190.0 - 50.0 * heavy,
                60.0 - 18.0 * heavy,
                seed,
            )),
        ),
        (
            0.0,
            0.45,
            hush(0.04, 700.0, 3200.0, seed + 1, |t| dmath::exp(-t / 0.006)),
        ),
    ])
}

/// Metal under strain: stick and slip, `from` to `to` jerks a second, round `f` Hz.
fn creak(secs: f64, (from, to): (f64, f64), f: f64, seed: u64) -> Vec<f64> {
    let (mut ph, mut since) = (0.0, 0.0);
    let mut n = seed;
    let mut jerk = 1.0;
    let raw: Vec<f64> = (0..samples(secs))
        .map(|i| {
            let u = i as f64 / SRF / secs;
            ph += (from + (to - from) * u) * (0.8 + 0.4 * chance(n)) / SRF;
            if ph >= 1.0 {
                ph -= 1.0;
                since = 0.0;
                n += 1;
                jerk = 0.6 + 0.4 * chance(n + 77);
            }
            since += 1.0 / SRF;
            let f = f * (1.0 + 0.25 * u);
            let ring = dmath::sin(TAU * f * since) + 0.6 * dmath::sin(TAU * 2.31 * f * since);
            ring * jerk * dmath::exp(-since / 0.009) * dmath::sin(PI * u.sqrt())
        })
        .collect();
    full(raw)
}

/// SPROING: a spring let go, wobbling two semitones either way, slower and slower.
fn sproing(secs: f64, f: f64) -> Vec<f64> {
    let (mut ph, mut wob) = (0.0, 0.0);
    let raw: Vec<f64> = (0..samples(secs))
        .map(|i| {
            let t = i as f64 / SRF;
            let u = t / secs;
            wob += (15.0 - 11.0 * u) / SRF;
            let bent = f * dmath::pow(2.0, 2.0 / 12.0 * dmath::sin(TAU * wob));
            ph += bent / SRF;
            let tone = dmath::sin(TAU * ph) + 0.5 * dmath::sin(TAU * 2.0 * ph) + 0.35 * dmath::sin(TAU * 3.01 * ph);
            tone * dmath::exp(-3.2 * u) * (1.0 - u) * (t / 0.002).min(1.0)
        })
        .collect();
    full(raw)
}

/// BONK: a long thing against the ropes, hollow.
fn bonk(f: f64, seed: u64) -> Vec<f64> {
    together(vec![
        (
            0.0,
            1.0,
            drawn(0.3, |t| {
                (dmath::sin(TAU * f * t) + 0.5 * dmath::sin(TAU * 2.71 * f * t) * dmath::exp(-t / 0.03))
                    * dmath::exp(-t / 0.055)
            }),
        ),
        (0.0, 0.5, hush(0.03, 500.0, 2400.0, seed, |t| dmath::exp(-t / 0.004))),
    ])
}

/// A screw turned out: a little ratchet, and it drops.
fn screw(secs: f64, plink: f64, seed: u64) -> Vec<f64> {
    let mut parts: Vec<_> = (0..5u32)
        .map(|j| {
            (
                secs * f64::from(j) / 5.0,
                0.5,
                click(1700.0 - 40.0 * f64::from(j), seed + u64::from(j)),
            )
        })
        .collect();
    parts.push((secs, 1.0, full(synth::pluck(plink, 0.12))));
    parts.push((secs + 0.1, 0.35, click(2100.0, seed + 9)));
    together(parts)
}

/// Its crooked bar, a loose key: four quick ticks that die.
fn rattle(seed: u64) -> Vec<f64> {
    let mut at = 0.0;
    let parts = (0..5u32)
        .map(|j| {
            let one = (
                at,
                dmath::pow(0.66, f64::from(j)),
                click(2300.0 - 160.0 * f64::from(j % 2), seed + u64::from(j)),
            );
            at += 0.026 + 0.012 * chance(seed + u64::from(j));
            one
        })
        .collect();
    together(parts)
}

/// Wings: soft beats of air, `rate` a second.
fn wings(secs: f64, rate: f64, seed: u64) -> Vec<f64> {
    hush(secs, 180.0, 1500.0, seed, |t| {
        let beat = dmath::sin(PI * rate * t);
        beat * beat * (t / 0.03).min(1.0) * ((secs - t) / 0.05).clamp(0.0, 1.0)
    })
}

/// A rush of air that swells until its end (`rise`) or dies away.
fn air(secs: f64, lo: f64, hi: f64, rise: bool, seed: u64) -> Vec<f64> {
    hush(secs, lo, hi, seed, |t| {
        let u = (t / secs).min(1.0);
        if rise {
            u * u * (1.0 - u).min(0.1) * 10.0
        } else {
            (1.0 - u) * (1.0 - u) * (u * 20.0).min(1.0)
        }
    })
}

/// It swallows.
fn gulp() -> Vec<f64> {
    let (mut ph, secs) = (0.0, 0.17);
    let raw: Vec<f64> = (0..samples(secs))
        .map(|i| {
            let u = i as f64 / SRF / secs;
            ph += (150.0 + 260.0 * (u - 0.45) * (u - 0.45) * 4.0) / SRF;
            (dmath::sin(TAU * ph) + 0.4 * dmath::sin(TAU * 2.0 * ph)) * dmath::sin(PI * u)
        })
        .collect();
    full(raw)
}

// ---------------------------------------------------------------------------------------------------------------------
// the plan: what sounds when

/// Where a sound goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Out {
    /// The goose's own horn: its bus; its written tune rests meanwhile.
    Own,
    /// Everything else, the other geese too: the effects' bus.
    Fx,
    /// The effects' bus, once the silence round it is made.
    Alone,
}

/// What makes a sound.
#[derive(Clone, Debug)]
enum Make {
    /// A honk, as loud as the cue says (RMS); the cue's time is the blow, its grunt comes before it.
    Honk(Honk),
    /// Notes on its horn, as loud as the cue says (RMS), and a flutter that goes from one speed to another.
    Reed(Vec<LineNote>, Option<(f64, f64)>),
    /// A gosling: its note, and how far it falls (semitones).
    Peep(f64, f64),
    /// A thing, its loudest sample as loud as the cue says.
    Thing(Vec<f64>),
}

/// One sound.
#[derive(Clone, Debug)]
struct Cue {
    /// What it is (only the tests ask).
    #[allow(dead_code)]
    what: &'static str,
    t: f64,
    make: Make,
    out: Out,
    gain: f64,
    /// Where it is heard as it starts and as it ends.
    pan: (f64, f64),
    /// Where it is cut if it still sounds.
    stop: f64,
}

impl Cue {
    /// From when to when it sounds.
    fn span(&self) -> (f64, f64) {
        let (a, z) = match &self.make {
            Make::Honk(h) => (self.t - GRUNT, self.t + h.secs),
            Make::Reed(n, _) => (self.t, self.t + n.iter().map(|n| n.t + n.dur).fold(0.0, f64::max)),
            Make::Peep(..) => (self.t, self.t + 0.1),
            Make::Thing(x) => (self.t, self.t + x.len() as f64 / SRF),
        };
        (a, z.min(self.stop))
    }
}

/// Who gives way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// Its own written tune.
    Tune,
    Enemy,
    Everybody,
}

/// From `a` to `z` somebody plays `to` times as loud.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    who: Who,
    a: f64,
    z: f64,
    to: f64,
}

impl Dip {
    /// How loud it leaves them at `t`: down within 15 ms, up again within 30.
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / 0.015).clamp(0.0, 1.0);
        let up = ((t - self.z) / 0.03).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// The part as a list of sounds, from the fight's events.
struct Plan<'a> {
    harmony: &'a Harmony,
    grid: &'a Grid,
    t_ko: f64,
    pan: f64,
    /// The enemy's notes: when, and which (its children sing after them).
    enemy: &'a [(f64, i32)],
    cues: Vec<Cue>,
    dips: Vec<Dip>,
    /// The honks so far.
    honks: usize,
    /// The line of its song that comes next; and the line it is in, with the group that comes next.
    line: usize,
    singing: Option<(usize, usize)>,
    /// The blows with the bar so far; when the bar broke; the last rattle; the great silences so far.
    bars: usize,
    half: bool,
    rattled: f64,
    looks: usize,
}

impl<'a> Plan<'a> {
    fn new(harmony: &'a Harmony, grid: &'a Grid, t_ko: f64, pan: f64, enemy: &'a [(f64, i32)]) -> Plan<'a> {
        Plan {
            harmony,
            grid,
            t_ko,
            pan,
            enemy,
            cues: Vec::new(),
            dips: Vec::new(),
            honks: 0,
            line: 0,
            singing: None,
            bars: 0,
            half: false,
            rattled: f64::NEG_INFINITY,
            looks: 0,
        }
    }

    // ---- the notes

    /// The chord's root, third and fifth at `t`, from its lowest root up.
    fn triad(&self, t: f64) -> Result<[i32; 3], MusicError> {
        let ch = self.harmony.chord_at(t);
        let r = self.harmony.root_above(ch, LOW).map_err(bad)?;
        let pcs = self.harmony.chord_pcs(ch).map_err(bad)?;
        let up = |i: usize, or: i32| pcs.get(i).map_or(or, |p| (p - r).rem_euclid(12));
        Ok([r, r + up(1, 4), r + up(2, 7)])
    }

    /// The low note of a honk with something of this value: the heavier the lower; nothing under 20.
    fn weigh(&self, t: f64, value: f64) -> Result<Option<i32>, MusicError> {
        let [root, third, fifth] = self.triad(t)?;
        Ok(match value {
            v if v < 20.0 => None,
            v if v < 40.0 => Some(fifth),
            v if v < 60.0 => Some(third),
            _ => Some(root),
        })
    }

    /// The `n`th step (1 to 5) of the fight's own scale, from its lowest home note up.
    fn step(&self, n: usize) -> Result<i32, MusicError> {
        let home = LOW + (self.harmony.key_pc - LOW).rem_euclid(12);
        let near = home + [0, 2, 4, 5, 7][n.clamp(1, 5) - 1];
        // (a scale with seven notes gives its own step; one with fewer the note nearest to it)
        let up = self.harmony.scale_notes(home, home + 11, None).map_err(bad)?;
        Ok(if up.len() == 7 {
            up[n.clamp(1, 5) - 1]
        } else {
            up.into_iter().min_by_key(|m| ((m - near).abs(), *m)).unwrap_or(near)
        })
    }

    // ---- putting things down

    fn put(&mut self, what: &'static str, t: f64, make: Make, out: Out, gain: f64) -> Option<&mut Cue> {
        if t > self.t_ko + SAME {
            return None;
        }
        let pan = (self.pan, self.pan);
        self.cues.push(Cue {
            what,
            t,
            make,
            out,
            gain,
            pan,
            stop: f64::INFINITY,
        });
        self.cues.last_mut()
    }

    /// A thing on the effects' bus, heard at `pan`.
    fn thing(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, pan: f64) {
        if let Some(c) = self.put(what, t, Make::Thing(x), Out::Fx, gain) {
            c.pan = (pan, pan);
        }
    }

    /// A long thing that is cut at `stop`.
    fn run(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, stop: f64) {
        if let Some(c) = self.put(what, t, Make::Thing(x), Out::Fx, gain) {
            c.stop = stop;
        }
    }

    /// Notes on its own horn, cut at `stop`.
    fn sing(&mut self, what: &'static str, t: f64, notes: Vec<LineNote>, gain: f64, stop: f64) -> Option<&mut Cue> {
        let c = self.put(what, t, Make::Reed(notes, None), Out::Own, gain)?;
        c.stop = stop;
        Some(c)
    }

    /// The next honk on the low note `low`, `force` 0 to 1: no two in a row have one vowel, one length or one pitch.
    fn call(&mut self, t: f64, low: i32, force: f64) -> Honk {
        self.honks += 1;
        let seed = self.honks as u64 * 7919 + seed_at(t);
        Honk {
            midi: f64::from(low),
            secs: (0.16 + 0.12 * force) * (0.9 + 0.25 * chance(seed)),
            vowel: (3 * self.honks) % VOWELS.len(),
            cents: 50.0 * chance(seed + 1) - 25.0,
            force,
            split: false,
            fall: 1.0 + 1.5 * chance(seed + 2),
        }
    }

    /// A honk on its own bus, the blow at `t`; the enemy gives way a little under it.
    fn blow(&mut self, what: &'static str, t: f64, h: Honk, gain: f64) {
        self.put(what, t, Make::Honk(h), Out::Own, gain);
        self.dip(Who::Enemy, t, t + WAY_SECS, WAY);
    }

    fn dip(&mut self, who: Who, a: f64, z: f64, to: f64) {
        let z = z.min(self.t_ko);
        if z > a {
            self.dips.push(Dip { who, a, z, to });
        }
    }

    /// The feet from `t` to `until`: a slap on the beat and a slap two thirds of it later, left and right.
    fn feet(&mut self, t: f64, until: f64) -> Result<(), MusicError> {
        let beat = self.grid.beat;
        let mut j = 0u32;
        loop {
            let at = t + beat * (f64::from(j / 2) + if j.is_multiple_of(2) { 0.0 } else { 2.0 / 3.0 });
            if at > until - 0.1 || j > 32 {
                return Ok(());
            }
            let [root, _, fifth] = self.triad(at)?;
            let left = j.is_multiple_of(2);
            let f = synth::mtof(f64::from(if left { root } else { fifth }));
            let side = if left { -0.08 } else { 0.08 };
            self.thing(
                "foot",
                at,
                slap(f, seed_at(at)),
                if left { 0.09 } else { 0.065 },
                self.pan + side,
            );
            j += 1;
        }
    }

    /// Group `g` of line `l` of its song from `t` on, `secs` for all of it, `airy` 0 to 1.
    fn group(&mut self, l: usize, g: usize, t: f64, secs: f64, airy: f64, stop: f64) -> Result<(), MusicError> {
        let steps = RHODY[l][g];
        let each = secs / steps.len() as f64;
        let mut notes = Vec::new();
        for (j, &n) in steps.iter().enumerate() {
            let m = f64::from(self.step(n)? + 12);
            notes.push(LineNote {
                scoop: (j == 0).then_some((60.0, 0.0, 0.05)),
                growl: 0.25 * (1.0 - airy),
                sub: airy,
                kick: 1.0 - airy,
                slow: 1.0 + 3.0 * airy,
                fall: (j + 1 == steps.len() && airy == 0.0).then_some((120.0, 0.06)),
                ..LineNote::plain(each * j as f64, m, 0.86 * each, 0.75 - 0.3 * airy)
            });
        }
        self.sing("song", t, notes, SONG * (1.0 - 0.3 * airy), stop);
        Ok(())
    }

    /// A pull on something that gives: a note bent down, a flutter that speeds up, and nothing for a moment before the end.
    fn tug(&mut self, what: &'static str, t: f64, until: f64, m: f64, speed: (f64, f64), stop: f64) {
        let secs = until - HELD_BREATH - t;
        if secs < 0.08 {
            return;
        }
        let note = LineNote {
            bend: Some((-400.0, 0.12 * secs, 0.88 * secs)),
            swell: Some((0.6, 0.95, secs)),
            growl: 0.35,
            stop_tongue: true,
            ..LineNote::plain(0.0, m, secs, 0.8)
        };
        if let Some(c) = self.put(what, t, Make::Reed(vec![note], Some(speed)), Out::Own, SONG) {
            c.stop = stop;
        }
    }

    /// A gosling's peep near the note `m` (any octave), `late` seconds behind the others.
    fn peep(&mut self, t: f64, m: i32, fall: f64, gain: f64, pan: f64) {
        let high = 84 + (m - 84).rem_euclid(12);
        if let Some(c) = self.put("peep", t, Make::Peep(f64::from(high), fall), Out::Fx, gain) {
            c.pan = (pan, pan);
        }
    }

    // ---- the events

    /// The whole part up to the K.O.: `events` are its own, in order.
    fn all(mut self, events: &[&Event]) -> Result<(Vec<Cue>, Vec<Dip>), MusicError> {
        for (i, e) in events.iter().enumerate() {
            self.thieving(e, &events[i + 1..])?;
            self.family(e, &events[i + 1..])?;
            self.bar(e, &events[i + 1..])?;
        }
        // one bird, one horn: the written tune rests while the goose makes a sound of its own
        for c in self.cues.iter().filter(|c| c.out == Out::Own) {
            let (a, z) = c.span();
            self.dips.push(Dip {
                who: Who::Tune,
                a,
                z,
                to: 0.0,
            });
        }
        Ok((self.cues, self.dips))
    }

    /// When what it is doing now is broken off (else the K.O.).
    fn cut(&self, rest: &[&Event]) -> f64 {
        rest.iter()
            .find(|e| matches!(e.kind.as_str(), "tn_break" | "tn_let" | "tn_lose"))
            .map_or(self.t_ko, |e| e.t.min(self.t_ko))
    }

    /// FINDERS KEEPERS: the numbers, the letters, and hitting with them.
    fn thieving(&mut self, e: &Event, rest: &[&Event]) -> Played {
        let (t, beat, seed) = (e.t, self.grid.beat, seed_at(e.t));
        let [root, _, fifth] = self.triad(t)?;
        let long = 8.0 * beat;
        match e.kind.as_str() {
            // the F of FIGHT!
            "tn_f" => {
                let has = later(e, 3, 0.5 * beat, long);
                let back = num(e, 4, has + beat).clamp(has, has + long);
                self.thing("tok", has, tok(300.0, seed), 0.45, 0.0);
                let h = self.call(back, root, 0.7);
                self.blow("honk", back, h, 0.8 * HONK);
            }
            "tn_drop" => {
                let (lands, value) = (later(e, 9, 0.3, long), num(e, 4, 30.0));
                let f = 1150.0 - 7.0 * value.clamp(0.0, 95.0);
                let gain = if num(e, 10, 0.0) > 0.0 { 0.05 } else { 0.07 };
                self.thing("lands", lands, clack(f, seed), gain, place(num(e, 7, 0.0)));
            }
            "tn_gone" => self.thing("crumbles", t, crack(0.18, seed), 0.025, 0.0),
            "tn_reach" => {
                let secs = (later(e, 6, 0.5 * beat, long) - t).max(0.05);
                let stop = self.cut(rest);
                self.run("neck", t, air(secs, 300.0, 1100.0, true, seed), 0.035, stop);
            }
            "tn_snap" => {
                // the heavier the thing, the lower the knock
                let f = 330.0 - 1.4 * num(e, 4, 30.0).clamp(0.0, 95.0);
                self.thing("tok", t, tok(f, seed), 0.45, self.pan);
            }
            "tn_flip" => {
                self.thing("turned", t, click(1900.0, seed), 0.09, self.pan);
                let done = later(e, 5, 0.5 * beat, long);
                self.thing("turned", done, clack(620.0, seed), 0.1, self.pan);
            }
            "tn_gulp" => {
                self.thing("gulp", t, gulp(), 0.16, self.pan);
                let out = later(e, 4, beat, long);
                let hic = Honk {
                    secs: 0.07,
                    force: 0.25,
                    fall: 0.0,
                    ..self.call(out, fifth, 0.2)
                };
                self.blow("hic", out, hic, 0.45 * HONK);
            }
            // not a sound while it stares; and then the feet
            "tn_stare" => {
                let end = later(e, 3, beat, long);
                if let Some((l, 2)) = self.singing {
                    self.group(l, 2, t, 0.3 * beat, 0.0, self.cut(rest))?;
                    self.singing = Some((l, 3));
                }
                self.dip(Who::Tune, t, end, 0.0);
                let stops = |k: &str| {
                    matches!(
                        k,
                        "tn_wind"
                            | "tn_whack"
                            | "tn_fly"
                            | "tn_stuck"
                            | "tn_stare"
                            | "tn_break"
                            | "tn_lose"
                            | "tn_bang"
                            | "tn_mine"
                            | "tn_bread"
                    )
                };
                let until = rest
                    .iter()
                    .find(|n| n.t >= end - SAME && stops(&n.kind))
                    .map_or(end, |n| n.t);
                if !rest
                    .iter()
                    .any(|n| n.t < end - SAME && matches!(n.kind.as_str(), "tn_break" | "tn_lose"))
                {
                    self.feet(end, until.min(self.t_ko))?;
                }
            }
            "tn_wind" => {
                let blow = later(e, 4, beat, long);
                let stop = self.cut(rest);
                match num(e, 3, 0.0) as i64 {
                    // twice round with something heavy: two growled swoops, the second lower
                    1 => {
                        let half = 0.5 * (blow - GRUNT - t);
                        if half > 0.08 {
                            let [_, third, _] = self.triad(t)?;
                            let swoop = |j: f64, from: i32, to: i32| LineNote {
                                growl: 1.0,
                                bend: Some((100.0 * f64::from(to - from), 0.15 * half, 0.7 * half)),
                                swell: Some((0.5, 1.0, 0.7 * half)),
                                ..LineNote::plain(j * half, f64::from(from), 0.88 * half, 0.85)
                            };
                            let notes = vec![swoop(0.0, fifth, root), swoop(1.0, third, LOW.min(root))];
                            self.sing("swoop", t, notes, 1.15 * SONG, stop);
                            for j in 0..2 {
                                let at = t + half * f64::from(j);
                                self.run("round", at, air(half, 250.0, 1300.0, true, seed), 0.05, stop);
                            }
                        }
                    }
                    4 => {}
                    kind => {
                        let secs = (blow - t).clamp(0.05, 0.45);
                        let gain = if kind == 3 { 0.08 } else { 0.05 };
                        self.run("swings", blow - secs, air(secs, 350.0, 1700.0, true, seed), gain, stop);
                    }
                }
            }
            "tn_whack" => self.whack(e)?,
            // a throw: one falling note, as long as the flight
            "tn_fly" => {
                let secs = (later(e, 9, 0.6 * beat, long) - t).max(0.05);
                let stop = self.cut(rest);
                self.run("flies", t, air(secs, 300.0, 1500.0, false, seed), 0.06, stop);
                if secs > 0.12 {
                    let note = LineNote {
                        growl: 0.5,
                        bend: Some((-1200.0, 0.1 * secs, 0.9 * secs)),
                        swell: Some((0.95, 0.5, secs)),
                        stop_tongue: true,
                        ..LineNote::plain(0.0, f64::from(root + 12), secs, 0.9)
                    };
                    self.sing("fall", t, vec![note], SONG, stop);
                }
            }
            // stuck in the floor: a thunk, a beat of pulling, a small pop
            "tn_stuck" => {
                let x = place(num(e, 3, 0.0));
                self.thing("stuck", t, bonk(210.0, seed), 0.2, x);
                self.thing("stuck", t, sproing(0.35, 160.0), 0.05, x);
                let out = later(e, 5, beat, long);
                let (stop, m) = (self.cut(rest), f64::from(fifth));
                self.tug("stuck fast", t + 0.25 * beat, out, m, (6.0, 14.0), stop);
                if stop >= out {
                    self.thing("out", out, pop(seed), 0.2, x);
                }
            }
            "tn_lose" => {
                self.singing = None;
                let x = place(num(e, 4, 0.0));
                let note = LineNote {
                    accent: 0.6,
                    bend: Some((-700.0, 0.05, 0.16)),
                    growl: 0.6,
                    ..LineNote::plain(0.0, f64::from(root + 12), 0.2, 0.9)
                };
                self.sing("dropped", t, vec![note], SONG, self.t_ko);
                self.thing("clatter", t + 0.1, clack(700.0, seed), 0.1, x);
                self.thing("clatter", t + 0.24, clack(560.0, seed + 1), 0.06, x);
            }
            // it has something of the enemy's and pulls
            "tn_bite" => {
                let (until, letter) = (later(e, 3, beat, long), num(e, 4, 0.0) as i64 == 1);
                self.thing("tok", t, tok(270.0, seed), 0.38, self.pan);
                let m = if letter {
                    self.step(RHODY[self.line][0][0])? + 12
                } else {
                    fifth
                };
                self.tug("tug", t, until, f64::from(m), TUG, self.cut(rest));
            }
            "tn_pop" => {
                let x = place(num(e, 6, 0.0));
                self.thing("pop", t, pop(seed), 0.7, x);
                if num(e, 3, 0.0) as i64 == 1 {
                    self.group(self.line, 1, t, 0.9 * beat, 0.0, self.cut(rest))?;
                    self.singing = Some((self.line, 2));
                    // (three lines and round again: the last one it will not sing)
                    self.line = (self.line + 1) % DEAD;
                }
            }
            "tn_let" => {
                self.singing = None;
                self.thing("snaps back", t, sproing(0.3, 230.0), 0.1, self.pan);
            }
            "tn_heap" => {
                let (lands, n) = (later(e, 5, 0.6 * beat, long), num(e, 4, 1.0).clamp(0.0, 12.0));
                self.thing("heap", lands, clack(820.0 - 35.0 * n, seed), 0.07, 3.0 * self.pan);
            }
            "tn_break" => self.singing = None,
            _ => {}
        }
        Ok(())
    }

    /// A blow lands, or does not.
    fn whack(&mut self, e: &Event) -> Played {
        let (t, seed) = (e.t, seed_at(e.t));
        let (hit, what) = (num(e, 4, 1.0) as i64, num(e, 7, 0.0) as i64);
        let x = place(num(e, 5, 0.0));
        let value = num(e, 8, 30.0);
        let song = if what == 1 { self.singing.take() } else { None };
        if hit == 0 {
            // nobody there: the beak claps, and not a honk
            self.thing("clap", t, clap(seed), 0.2, self.pan);
            return Ok(());
        }
        let [root, third, fifth] = self.triad(t)?;
        let (low, force) = match what {
            // the last note of the line it is in
            1 => {
                let l = song.map_or(0, |s| s.0);
                (Some(self.step(RHODY[l][3][0])?), 0.75)
            }
            // the bar: down the chord, and round again
            2 => {
                let low = [fifth, third, root][self.bars % 3];
                self.bars += 1;
                (Some(low), 1.0)
            }
            _ => (self.weigh(t, value)?, ((value - 10.0) / 60.0).clamp(0.0, 1.0)),
        };
        // (off a shield it is half a honk)
        let k = if hit == 2 { 0.5 } else { 1.0 };
        match low {
            Some(low) => {
                let h = self.call(t, low, k * force);
                self.blow("honk", t, h, k * HONK * (0.78 + 0.22 * force));
                self.thing("thwack", t, thwack(force, seed), k * (0.16 + 0.2 * force), x);
                self.thing(
                    "breaks",
                    t,
                    crack(0.12 + 0.12 * force, seed),
                    k * (0.07 + 0.05 * force),
                    x,
                );
                if what == 2 {
                    self.thing("bar", t, bonk(320.0, seed), 0.16 * k, x);
                }
            }
            None => {
                self.thing("pif", t - GRUNT, pif(seed), 0.13 * k, self.pan);
                self.thing("breaks", t, crack(0.06, seed), 0.05 * k, x);
            }
        }
        Ok(())
    }

    /// MY KIDS! and DO NOT FEED: the other geese.
    fn family(&mut self, e: &Event, rest: &[&Event]) -> Played {
        let (t, beat, seed) = (e.t, self.grid.beat, seed_at(e.t));
        let [root, third, fifth] = self.triad(t)?;
        let long = 12.0 * beat;
        match e.kind.as_str() {
            // they follow the enemy and sing after it, one, two and three eighths late
            "tn_kids" => {
                let kids = num(e, 3, 3.0).clamp(1.0, 12.0) as usize;
                let stop = |n: &&&Event| matches!(n.kind.as_str(), "tn_bang" | "tn_peep" | "tn_home");
                let until = later(e, 4, 4.0 * beat, long);
                let until = rest.iter().find(stop).map_or(until, |n| n.t.min(t + long));
                let mut from = t;
                while from + 0.5 * beat < until - 0.1 {
                    let heard = self.enemy.iter().take_while(|n| n.0 <= from + SAME).last();
                    let m = heard.map_or(self.triad(from)?[2], |n| n.1);
                    for kid in 0..kids {
                        let (slot, row) = ((kid % 3) as f64, (kid / 3) as f64);
                        let at = from + 0.5 * beat * (slot + 1.0) + 0.022 * row;
                        if at < until - 0.05 {
                            let pan = -self.pan + 0.16 * slot - 0.16;
                            self.peep(at, m, 1.0 + slot, 0.12 / (1.0 + 0.5 * row), pan);
                        }
                    }
                    from += 2.0 * beat;
                }
            }
            // the enemy fell over one: one loud, hurt peep
            "tn_peep" => self.peep(t, fifth, 7.0, 0.24, place(num(e, 3, 0.0))),
            // "!": nothing for half a beat, and then its overtones fight
            "tn_bang" => {
                let off = later(e, 3, 2.0 * beat, long);
                let at = (t + 0.5 * beat).min(off);
                self.dip(Who::Everybody, t, at - GRUNT, 0.06);
                self.thing("!", t, tok(240.0, seed), 0.2, self.pan);
                let h = Honk {
                    split: true,
                    secs: 0.34,
                    ..self.call(at, root, 1.0)
                };
                self.blow("bang", at, h, HONK);
                let stop = self.cut(rest);
                if off - at > 0.15 {
                    let x = wings(off - at - 0.1, 11.0, seed);
                    self.run("wings", at + 0.1, x, 0.12, stop);
                }
            }
            // through the whole ring on one growl, down to its lowest root
            "tn_charge" => {
                let secs = (later(e, 7, 1.5 * beat, long) - t).max(0.1);
                let ram = rest
                    .iter()
                    .find(|n| n.kind == "tn_ram")
                    .map_or(f64::INFINITY, |n| n.t - GRUNT);
                let note = LineNote {
                    growl: 1.0,
                    accent: 0.5,
                    bend: Some((-1200.0, 0.05 * secs, 0.8 * secs)),
                    swell: Some((0.8, 1.0, secs)),
                    ..LineNote::plain(0.0, f64::from(root + 12), secs, 1.0)
                };
                let stop = self.cut(rest).min(ram);
                let pan = (place(num(e, 3, 0.0)), place(num(e, 5, 0.0)));
                if let Some(c) = self.sing("charge", t, vec![note], 0.85 * HONK, stop) {
                    c.pan = pan;
                }
                self.run("wings", t, wings(secs, 13.0, seed), 0.16, stop.max(t + 0.05));
            }
            "tn_ram" => {
                let x = place(num(e, 3, 0.0));
                let h = Honk {
                    secs: 0.32,
                    ..self.call(t, root, 1.0)
                };
                self.blow("ram", t, h, 1.05 * HONK);
                self.thing("thwack", t, thwack(1.0, seed), 0.46, x);
            }
            "tn_home" => {
                let home = later(e, 3, 2.0 * beat, long);
                for j in 0..3 {
                    let at = t + 0.5 * beat * f64::from(j);
                    if at < home + SAME {
                        self.peep(at, [fifth, third, root][j as usize], 2.0, 0.1, self.pan);
                    }
                }
                if num(e, 4, 0.0) > 0.0 {
                    // one stays, in love
                    self.peep(home, root, -2.0, 0.14, -self.pan);
                }
            }

            // ---- DO NOT FEED
            "tn_bread" => {
                let (lands, first) = (later(e, 5, beat, long), num(e, 7, t).clamp(t - beat, t + long));
                self.thing(
                    "tossed",
                    t,
                    air((lands - t).max(0.05), 400.0, 1400.0, false, seed),
                    0.04,
                    self.pan,
                );
                let flop = if num(e, 6, 0.0) > 0.0 {
                    bonk(430.0, seed)
                } else {
                    slap(170.0, seed)
                };
                self.thing("flop", lands, flop, 0.2, -self.pan);
                // one neck, three, eight, twenty: each beat the chord fills downwards, and it never gets louder
                let still = first + 5.0 * beat;
                let stop = self.cut(rest).min(still);
                for j in 0..4usize {
                    let at = first + beat * (j + 1) as f64;
                    let [r, h, f] = self.triad(at)?;
                    let chord = [f + 12, r + 12, h, r];
                    // (the tongue only lets the breath go: started on the breath alone a note this soft stays air)
                    let whisper = |m: i32| LineNote {
                        sub: 0.65,
                        kick: 0.2,
                        slow: 6.0,
                        swell: Some((0.5, 0.6, 0.3 * beat)),
                        ..LineNote::plain(0.0, f64::from(m), 0.95 * beat, 0.55)
                    };
                    for (v, &m) in chord.iter().take(j + 1).enumerate() {
                        let gain = 0.085 / ((j + 1) as f64).sqrt();
                        if let Some(c) = self.put("necks", at, Make::Reed(vec![whisper(m)], None), Out::Alone, gain) {
                            let side = 0.4 * (v as f64 - 0.5 * j as f64);
                            (c.pan, c.stop) = ((side, side), stop);
                        }
                    }
                }
                let done = rest
                    .iter()
                    .find(|n| matches!(n.kind.as_str(), "tn_scatter" | "tn_break"));
                self.dip(Who::Tune, first + beat, done.map_or(still, |n| n.t), 0.0);
                // (and the band and the enemy sink under the whispers)
                self.dip(Who::Everybody, first + 2.0 * beat, stop.min(first + 4.5 * beat), 0.6);
            }
            // nothing moves, and one crumb falls
            "tn_crumb" => {
                self.dip(Who::Everybody, t - 0.5 * beat, t + 0.5 * beat, 0.12);
                self.put("crumb", t, Make::Thing(click(2000.0, seed)), Out::Alone, 0.22);
            }
            // all of them at once, on one another's heads
            "tn_flood" => {
                let end = later(e, 3, 2.0 * beat, long);
                let stop = self.cut(rest).min(end);
                self.run("wings", t, wings((end - t).max(0.1), 17.0, seed), 0.14, stop);
                let mut at = t + 0.05;
                let mut j = 0u64;
                while at < end - 0.08 && j < 40 {
                    // (three pitches and five vowels, so the same few birds are heard again)
                    let bird = (chance(seed + 3 * j) * 15.0) as usize;
                    let h = Honk {
                        midi: f64::from([root, third, fifth][bird % 3]),
                        secs: 0.11,
                        vowel: bird / 3,
                        cents: 15.0 * (bird as f64 - 7.0) / 7.0,
                        force: 0.4,
                        split: false,
                        fall: 1.0,
                    };
                    if let Some(c) = self.put("babble", at, Make::Honk(h), Out::Fx, 0.1) {
                        let side = 1.1 * chance(seed + 5 * j) - 0.55;
                        (c.pan, c.stop) = ((side, side), stop);
                    }
                    at += 0.07 + 0.09 * chance(seed + 7 * j);
                    j += 1;
                }
            }
            "tn_peck" => {
                let nth = num(e, 3, 0.0).clamp(0.0, 40.0) as i64;
                let gain = if nth % 4 == 0 { 0.4 } else { 0.28 };
                let f = [330.0, 295.0, 262.0, 294.0][(nth % 4) as usize];
                self.thing("peck", t, tok(f, seed), gain, place(num(e, 4, 0.0)));
            }
            // one HONK out of twenty throats, and they are gone
            "tn_scatter" => {
                let h = Honk {
                    split: true,
                    secs: 0.42,
                    ..self.call(t, root, 1.0)
                };
                self.blow("flock", t, h, 1.05 * HONK);
                for (j, m) in [third, fifth, root, fifth].into_iter().enumerate() {
                    let h = Honk {
                        secs: 0.34 + 0.03 * j as f64,
                        ..self.call(t, m, 0.8)
                    };
                    let side = [-0.5, 0.5, -0.25, 0.3][j];
                    if let Some(c) = self.put("flock", t + 0.007 * (j + 1) as f64, Make::Honk(h), Out::Fx, 0.09) {
                        c.pan = (side, side);
                    }
                }
                self.run("wings", t + 0.1, wings(0.9 * beat, 15.0, seed), 0.1, self.t_ko);
            }
            // one of them comes back for the last crumb
            "tn_last" => {
                let x = place(num(e, 3, 0.0));
                self.thing("peck", t, clap(seed), 0.07, x);
                self.peep(t + 0.12, root, 1.0, 0.16, x);
            }
            _ => {}
        }
        Ok(())
    }

    /// MINE NOW: the enemy's health bar.
    fn bar(&mut self, e: &Event, rest: &[&Event]) -> Played {
        let (t, beat, seed) = (e.t, self.grid.beat, seed_at(e.t));
        let [root, ..] = self.triad(t)?;
        let long = 8.0 * beat;
        match e.kind.as_str() {
            // it runs for the bar and starts the line it never sings: "the old grey goose is..."
            "tn_mine" => {
                self.singing = None;
                let shut = later(e, 5, 2.0 * beat, long);
                let grab = rest.iter().find(|n| n.kind == "tn_grab").map_or(shut, |n| n.t);
                let stop = self.cut(rest).min(grab);
                let secs = 0.5 * (shut - t);
                self.group(DEAD, 0, t, secs, 0.6, stop)?;
                self.group(DEAD, 1, t + secs, secs, 0.6, stop)?;
                self.feet(t, stop)?;
                // its tune rests from here until the bar breaks
                let over = rest.iter().find(|n| matches!(n.kind.as_str(), "tn_half" | "tn_break"));
                self.dip(Who::Tune, t, over.map_or(shut, |n| n.t), 0.0);
            }
            // "... dead", says the bar
            "tn_grab" => {
                self.thing("tok", t, tok(230.0, seed), 0.45, -self.pan);
                self.run(
                    "creak",
                    t + 0.03,
                    creak(0.8 * beat, (26.0, 48.0), 610.0, seed),
                    0.26,
                    self.cut(rest),
                );
            }
            "tn_screw" => {
                let second = num(e, 3, 1.0) >= 2.0;
                let m = f64::from(root + if second { 19 } else { 24 });
                self.thing("screw", t, screw(0.22 * beat, m, seed), 0.3, -self.pan);
            }
            "tn_rip" => {
                self.thing(
                    "sproing",
                    t,
                    sproing(beat, synth::mtof(f64::from(root + 12))),
                    0.44,
                    -self.pan,
                );
                self.thing("sproing", t, crack(0.2, seed), 0.12, -self.pan);
            }
            "tn_bonk" => {
                let f = if num(e, 3, 1.0) >= 2.0 { 165.0 } else { 196.0 };
                self.thing("bonk", t, bonk(f, seed), 0.6, self.pan);
            }
            // every letter still to come falls off at once
            "tn_name" => {
                let n = (6usize.saturating_sub(word(e, 3).chars().count() / 2)).clamp(3, 6);
                for j in 0..n {
                    let x = clack(900.0 - 70.0 * j as f64, seed + j as u64);
                    self.thing("letters", t + 0.07 * j as f64, x, 0.09, -self.pan);
                }
            }
            "tn_piece" => {
                self.thing("piece", t, crack(0.3, seed), 0.2, place(num(e, 5, 0.0)));
            }
            // the enemy pulls too: the letter's tug, an octave lower and half as quick
            "tn_grip" => {
                let end = later(e, 3, 2.0 * beat, long);
                let next = rest.iter().find(|n| matches!(n.kind.as_str(), "tn_look" | "tn_letgo"));
                let until = next.map_or(end, |n| n.t.min(end));
                let stop = self.cut(rest).min(until);
                self.tug("long tug", t, until, f64::from(root), (0.5 * TUG.0, 0.5 * TUG.1), stop);
                let secs = (until - t).max(0.1);
                self.run("creak", t, creak(secs, (14.0, 40.0), 480.0, seed), 0.09, stop);
            }
            // it looks at YOU: nobody makes a sound
            "tn_look" => {
                self.looks += 1;
                if self.looks <= LOOKS {
                    self.dip(Who::Everybody, t, later(e, 3, beat, long), 0.0);
                }
            }
            "tn_letgo" => {
                self.put("lets go", t, Make::Thing(click(1500.0, seed)), Out::Alone, 0.22);
            }
            // SNAP: its lowest, longest, sourest
            "tn_half" => {
                self.half = true;
                let h = Honk {
                    split: true,
                    secs: 0.62,
                    fall: 9.0,
                    ..self.call(t, root, 1.0)
                };
                self.blow("snap", t, h, 1.15 * HONK);
                // (and once more round the hall: nothing in the fight is louder)
                self.put("snap", t, Make::Honk(h), Out::Fx, 0.2);
                let x = place(num(e, 3, 0.0));
                self.thing("thwack", t, thwack(1.0, seed), 0.55, x);
                self.thing("snap", t, crack(0.4, seed), 0.24, x);
                self.thing("twang", t, sproing(1.5 * beat, 92.0), 0.12, x);
            }
            // from now on the crooked bar shakes at every hit
            "hit" if self.half && t > self.rattled + 0.08 => {
                self.rattled = t;
                self.thing("rattle", t + 0.03, rattle(seed), 0.055, -2.0 * self.pan);
            }
            _ => {}
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// the plan played

/// The sounds as samples; a honk that is asked for twice (the babble) is made once.
#[derive(Default)]
struct Maker {
    honks: BTreeMap<[u64; 7], Vec<f64>>,
}

impl Maker {
    /// The cue's samples, where they start, and its gain.
    fn make(&mut self, c: &Cue) -> (Vec<f64>, f64) {
        let (mut x, from) = match &c.make {
            Make::Honk(h) => {
                let bits = [h.midi, h.secs, h.cents, h.force, h.fall].map(f64::to_bits);
                let key = [
                    bits[0],
                    bits[1],
                    bits[2],
                    bits[3],
                    bits[4],
                    h.vowel as u64,
                    u64::from(h.split),
                ];
                let made = self
                    .honks
                    .entry(key)
                    .or_insert_with(|| honk(h, bits[2] % 9973 + h.vowel as u64));
                (made.clone(), c.t - GRUNT)
            }
            Make::Reed(notes, flutter) => {
                let mut x = sung(notes, seed_at(c.t) + 1);
                if let Some((from, to)) = *flutter {
                    let (a, z) = c.span();
                    let (n, mut ph) = (samples(z - a).max(1), 0.0);
                    for (i, v) in x.iter_mut().enumerate() {
                        let u = (i as f64 / n as f64).min(1.0);
                        // (slow at first and then all at once, as something gives)
                        ph += (from + (to - from) * u * u) / SRF;
                        let s = dmath::sin(PI * ph);
                        *v *= 1.0 - 0.85 * s * s;
                    }
                }
                (x, c.t)
            }
            Make::Peep(m, fall) => (peep(*m, *fall, seed_at(c.t)), c.t),
            Make::Thing(x) => (x.clone(), c.t),
        };
        let left = samples((c.stop - from).clamp(0.0, 60.0));
        if left < x.len() && c.stop.is_finite() {
            // cut: it is gone within 30 ms
            let fade = samples(0.03);
            x.truncate(left + fade);
            for (j, v) in x.iter_mut().skip(left).enumerate() {
                *v *= 1.0 - j as f64 / fade as f64;
            }
        }
        (x, from)
    }

    /// Puts `cues` into the mix.
    fn sound<'c>(&mut self, mix: &mut Mix, own: &str, cues: impl Iterator<Item = &'c Cue>) {
        for c in cues {
            let (x, from) = self.make(c);
            let bus = if c.out == Out::Own { own } else { "fx" };
            let (a, z) = c.pan;
            if a == z {
                mix.place(bus, &Sig::Mono(x), from, c.gain, a);
            } else {
                // it crosses the ring as it sounds
                let n = x.len().max(1) as f64;
                let x = x.iter().enumerate().map(|(i, v)| {
                    let at = (a + (z - a) * i as f64 / n + 1.0) * PI / 4.0;
                    [v * dmath::cos(at), v * dmath::sin(at)]
                });
                mix.place(bus, &Sig::Stereo(x.collect()), from, c.gain, 0.0);
            }
        }
    }
}

/// The bus `b` through `dips`.
fn give(b: &mut [[f64; 2]], dips: &[Dip]) {
    for d in dips {
        let (i0, i1) = (samples_at(d.a), samples_at(d.z + 0.03).min(b.len()));
        for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
            let g = d.gain(i as f64 / SRF);
            s[0] *= g;
            s[1] *= g;
        }
    }
}

fn samples_at(t: f64) -> usize {
    (t.max(0.0) * SRF) as usize
}

impl TenorSaxSound {
    /// Whether this fight's tenor is the goose.
    pub(super) fn goose(&self, ctx: &MusicCtx) -> bool {
        ctx.rec.form(self.k) == FORM
    }

    /// What the goose does up to the K.O., as sounds and as rests.
    fn goose_plan(&self, ctx: &MusicCtx) -> Result<(Vec<Cue>, Vec<Dip>), MusicError> {
        let mine: Vec<&Event> = (ctx.rec.events.iter())
            .take_while(|e| e.t <= ctx.show.t_ko + SAME)
            .filter(|e| e.who() == Some(self.k) && (e.kind == "hit" || e.kind.starts_with("tn_")))
            .collect();
        let name = &ctx.show.names[1 - self.k];
        let enemy: Vec<(f64, i32)> = (ctx.written.as_ref())
            .and_then(|w| w.parts.get(name))
            .map_or(Vec::new(), |p| {
                p.notes.iter().map(|n| (n.t, n.play.midi.round() as i32)).collect()
            });
        Plan::new(&ctx.harmony, &ctx.show.grid, ctx.show.t_ko, self.pan(), &enemy).all(&mine)
    }

    /// The fight's things and the other geese. Its own horn waits for [`TenorSaxSound::goose_gives_way`], when the
    /// written parts are in the mix and can be told to rest.
    pub(super) fn goose_play(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let (cues, _) = self.goose_plan(ctx)?;
        Maker::default().sound(mix, "fx", cues.iter().filter(|c| c.out == Out::Fx));
        Ok(())
    }

    /// The rests, and then its own horn.
    pub(super) fn goose_gives_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let (cues, dips) = self.goose_plan(ctx)?;
        let of = |who: Who| dips.iter().filter(|d| d.who == who).copied().collect::<Vec<_>>();
        let own = self.bus(ctx);
        let enemy = ctx.bus_of(&ctx.show.names[1 - self.k]);
        let everybody = of(Who::Everybody);
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in &names {
            give(mix.gives_way(name), &everybody);
            if *name == own {
                give(mix.gives_way(name), &of(Who::Tune));
            } else if *name == enemy {
                give(mix.gives_way(name), &of(Who::Enemy));
            }
        }
        Maker::default().sound(mix, &own, cues.iter().filter(|c| c.out != Out::Fx));
        Ok(())
    }

    /// A few sounds outside the fight, by a plan that ends nowhere, on the bus `own`.
    fn goose_outside(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        own: &str,
        write: impl FnOnce(&mut Plan) -> Played,
    ) -> Played {
        let mut plan = Plan::new(&ctx.harmony, &ctx.show.grid, f64::INFINITY, self.pan(), &[]);
        write(&mut plan)?;
        Maker::default().sound(mix, own, plan.cues.iter());
        Ok(())
    }

    /// Its name slams in: HONK.
    pub(super) fn goose_title(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        self.goose_outside(ctx, mix, &self.bus(ctx), |p| {
            let [root, ..] = p.triad(t)?;
            let h = Honk {
                secs: 0.42,
                ..p.call(t, root, 1.0)
            };
            p.blow("title", t, h, 1.1 * HONK);
            Ok(())
        })
    }

    /// The count: it walks in, slap-slap, and clears its throat before FIGHT!
    pub(super) fn goose_count(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let g = &ctx.show.grid;
        self.goose_outside(ctx, mix, &self.bus(ctx), |p| {
            p.feet(g.bar, g.bar + 3.0 * g.beat)?;
            for c in &mut p.cues {
                c.gain *= 2.2;
            }
            let at = g.bar + 3.0 * g.beat;
            let [_, _, fifth] = p.triad(at)?;
            let h = p.call(at, fifth, 0.5);
            p.blow("count", at, h, 0.75 * HONK);
            Ok(())
        })
    }

    /// It lost: all its feathers at once, and a honk that sags away.
    pub(super) fn goose_falls(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let t = ctx.show.t_hs;
        self.goose_outside(ctx, mix, &self.bus(ctx), |p| {
            let [root, ..] = p.triad(t)?;
            let h = Honk {
                secs: 0.55,
                fall: 12.0,
                ..p.call(t + GRUNT, root, 0.7)
            };
            p.blow("falls", t + GRUNT, h, 0.8 * HONK);
            p.thing("feathers", t, air(1.3, 900.0, 5200.0, false, 11), 0.12, 0.0);
            p.thing("feathers", t + 0.05, wings(0.8, 9.0, 12), 0.08, 0.0);
            Ok(())
        })
    }

    /// It lost, and the letters fly home: the enemy finishes the song in its own voice.
    pub(super) fn goose_finished(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let t0 = ctx.q16(grid.t_reassemble);
        let enemy = 1 - self.k;
        let (lo, hi) = ctx.cfg[enemy].register;
        let plan = Plan::new(&ctx.harmony, grid, f64::INFINITY, 0.0, &[]);
        let each = (0.5 * grid.beat).min((grid.t_glide - t0).max(0.8) / 6.0);
        // the octave whose five notes sit nearest to the middle of its register
        let home = plan.step(1)?;
        let up = (0..8)
            .map(|o| 12 * (o - 3))
            .min_by_key(|o| (home + o + 3 - (lo + hi) / 2).abs())
            .unwrap_or(0);
        for (j, n) in [2, 1, 2, 3, 1].into_iter().enumerate() {
            let secs = if j == 4 { 2.4 * each } else { 0.92 * each };
            let play = Play {
                technique: Technique::Normal,
                ..Play::plain(f64::from(plan.step(n)? + up), secs, 0.8)
            };
            let x = ctx.note_played(&ctx.cfg[enemy].pp, &play, secs + 0.25)?;
            mix.place("solo", &Sig::Mono(x.to_vec()), t0 + each * j as f64, 0.4, 0.0);
        }
        Ok(())
    }

    /// It won: the last line of the song at last, and its last note is a HONK.
    pub(super) fn goose_wins(&self, ctx: &MusicCtx, mix: &mut Mix, tw: f64) -> Played {
        let beat = ctx.show.grid.beat;
        self.goose_outside(ctx, mix, &self.bus(ctx), |p| {
            p.group(DEAD, 0, tw, beat, 0.0, f64::INFINITY)?;
            p.group(DEAD, 1, tw + beat, beat, 0.0, f64::INFINITY)?;
            for c in &mut p.cues {
                c.gain *= 1.3;
            }
            let h = Honk {
                secs: WON,
                ..p.call(tw + 2.0 * beat, p.step(1)?, 1.0)
            };
            p.blow("dead", tw + 2.0 * beat, h, 1.1 * HONK);
            Ok(())
        })
    }

    /// One bird, one horn: when it has won, its solo starts after that HONK (asked when the solo is in the mix).
    pub(super) fn goose_solo_waits(&self, ctx: &MusicCtx, mix: &mut Mix) {
        if ctx.show.win == self.k {
            let tw = ctx.q16(ctx.show.t_ko + 1.3);
            let rest = Dip {
                who: Who::Tune,
                a: tw,
                z: tw + 2.0 * ctx.show.grid.beat + WON,
                to: 0.0,
            };
            give(mix.bus_mut("solo"), &[rest]);
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_core::fightfile::{FightFile, REWORK};
    use bf_core::harmony::{chords_for, scale};
    use bf_core::recording::Recording;
    use bf_core::show::Show;

    use super::*;
    use crate::SoundBuild;

    /// A beat of the grid at 120 (30 bars in 61 seconds).
    const B: f64 = 61.0 / 120.0;
    /// The first beat of bar 4, seconds.
    const T: f64 = 16.0 * B;
    /// The root, the third and the fifth of A flat from A flat 2 up.
    const HOME: [i32; 3] = [44, 48, 51];

    /// A fight in A flat at 120: two bars of E flat, and then A flat all the way.
    fn harmony() -> (Harmony, Grid) {
        let g = Grid::new(120.0);
        let s = |x: &[&str]| x.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let chords = chords_for(&s(&["Eb7", "Eb7"]), &s(&["Ab7"]), &[], g.n_bars);
        let h = Harmony::new(&g, "Ab", scale("mixolydian").unwrap(), chords, Some(s(&["Ab7"])), 2).unwrap();
        (h, g)
    }

    fn n(x: i64) -> Value {
        Value::Int(x)
    }
    fn x(x: f64) -> Value {
        Value::Float(x)
    }
    fn w(x: &str) -> Value {
        Value::Str(x.into())
    }

    /// One of the goose's events, `q` beats after [`T`].
    fn ev(q: f64, kind: &str, rest: Vec<Value>) -> Event {
        let mut fields = vec![n(0)];
        fields.extend(rest);
        Event {
            t: T + q * B,
            kind: kind.into(),
            fields,
        }
    }
    /// The time `q` beats after [`T`], as an event tells it.
    fn at(q: f64) -> Value {
        x(T + q * B)
    }

    fn heard_by(events: &[Event], t_ko: f64, enemy: &[(f64, i32)]) -> (Vec<Cue>, Vec<Dip>) {
        let (h, g) = harmony();
        let mine: Vec<&Event> = events.iter().collect();
        Plan::new(&h, &g, t_ko, -0.15, enemy).all(&mine).unwrap()
    }
    fn plan(events: &[Event]) -> (Vec<Cue>, Vec<Dip>) {
        heard_by(events, 1e3, &[])
    }

    fn whack(q: f64, hit: i64, what: i64, value: i64) -> Event {
        ev(
            q,
            "tn_whack",
            vec![n(0), n(hit), x(1.0), x(0.0), n(what), n(value), n(1)],
        )
    }
    /// A letter stolen and hit with, from beat `q` on.
    fn letter(q: f64) -> Vec<Event> {
        vec![
            ev(q, "tn_bite", vec![at(q + 1.0), n(1), w("T")]),
            ev(q + 1.0, "tn_pop", vec![n(1), w("T"), w("RUMPET"), x(1.0), x(0.0)]),
            ev(q + 2.0, "tn_stare", vec![at(q + 3.0), n(0)]),
            whack(q + 4.0, 1, 1, 15),
        ]
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }
    /// The cues called `what`.
    fn of<'c>(cues: &'c [Cue], what: &str) -> Vec<&'c Cue> {
        cues.iter().filter(|c| c.what == what).collect()
    }
    fn honk_of(c: &Cue) -> Honk {
        match &c.make {
            Make::Honk(h) => *h,
            m => panic!("{} is not a honk: {m:?}", c.what),
        }
    }
    /// The notes sung on the horn: when (beats after [`T`]) and which.
    fn notes(cues: &[Cue], what: &str) -> Vec<(f64, i32)> {
        (of(cues, what).into_iter())
            .flat_map(|c| match &c.make {
                Make::Reed(notes, _) => notes.iter().map(|m| ((c.t + m.t - T) / B, m.midi as i32)).collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    /// The blow is the honk's second syllable, on its very time; the heavier the thing the lower; no two are the same.
    #[test]
    fn the_heavier_the_thing_the_lower_the_honk() {
        let blows: Vec<Event> = (0..6)
            .map(|j| whack(f64::from(j), 1, 0, [85, 60, 45, 34, 20, 19][j as usize]))
            .collect();
        let (cues, dips) = plan(&blows);
        let honks = of(&cues, "honk");
        let low: Vec<f64> = honks.iter().map(|c| honk_of(c).midi).collect();
        assert_eq!(low, [HOME[0], HOME[0], HOME[1], HOME[2], HOME[2]].map(f64::from));
        for (c, e) in honks.iter().zip(&blows) {
            assert_eq!(c.t, e.t);
            assert!(near(c.span().0, e.t - 0.06), "the grunt comes 60 ms before the blow");
            assert!(
                dips.iter()
                    .any(|d| d.who == Who::Enemy && d.a == e.t && near(d.z, e.t + 0.12) && d.to == 0.7)
            );
            let h = honk_of(c);
            assert!(
                (0.13..0.33).contains(&h.secs) && h.cents.abs() <= 25.0 && !h.split,
                "{h:?}"
            );
        }
        for two in honks.windows(2) {
            let (a, b) = (honk_of(two[0]), honk_of(two[1]));
            assert!(a.vowel != b.vowel && a.secs != b.secs && a.cents != b.cents);
        }
        // the heaviest is the root of the chord under it
        assert_eq!(honk_of(of(&plan(&[whack(-12.0, 1, 0, 85)]).0, "honk")[0]).midi, 51.0);
        // under 20 it is only air
        let pif = of(&cues, "pif");
        assert!(pif.len() == 1 && near(pif[0].t, blows[5].t - GRUNT) && pif[0].out == Out::Fx);
    }

    /// A miss is a clap of the beak and no honk; off a shield it is half a honk.
    #[test]
    fn it_never_honks_for_a_miss() {
        let (cues, _) = plan(&[
            whack(0.0, 0, 0, 85),
            whack(2.0, 0, 1, 15),
            whack(4.0, 2, 0, 85),
            whack(6.0, 1, 0, 85),
        ]);
        assert_eq!(of(&cues, "clap").len(), 2);
        let honks = of(&cues, "honk");
        assert_eq!(
            honks.iter().map(|c| c.t).collect::<Vec<_>>(),
            [T + 4.0 * B, T + 6.0 * B]
        );
        assert!(near(honks[0].gain * 2.0, honks[1].gain) || honks[0].gain < 0.6 * honks[1].gain);
    }

    /// Every letter is a line of Aunt Rhody, on the beats of the bite, the POP, the stare and the blow; the fourth line is
    /// never sung, and before the health bar it stops before its last note.
    #[test]
    fn a_stolen_letter_is_a_line_and_it_never_finishes_the_song() {
        let mut events: Vec<Event> = (0..4).flat_map(|j| letter(8.0 * f64::from(j))).collect();
        events.push(ev(32.0, "tn_mine", vec![x(0.0), x(-2.9), at(34.0)]));
        events.push(ev(34.0, "tn_grab", vec![]));
        let (cues, _) = plan(&events);
        // A flat mixolydian: 1 to 5 are Ab Bb C Db Eb, an octave over the honk's low notes
        let [one, two, three, four, five] = [56, 58, 60, 61, 63];
        let bitten: Vec<_> = notes(&cues, "tug");
        assert_eq!(bitten, [(0.0, three), (8.0, two), (16.0, five), (24.0, three)]);
        let last: Vec<_> = of(&cues, "honk").iter().map(|c| honk_of(c).midi as i32 + 12).collect();
        assert_eq!(last, [one, one, three, one]);
        let sung = notes(&cues, "song");
        let want = [
            (1.0, three),
            (1.45, two),
            (2.0, one),
            (9.0, two),
            (10.0, three),
            (10.15, two),
            (17.0, five),
            (17.45, four),
            (18.0, three),
            (25.0, three),
            (25.45, two),
            (26.0, one),
            // the old grey goose is...
            (32.0, two),
            (32.5, one),
            (33.0, two),
            (33.5, three),
        ];
        assert_eq!(sung.len(), want.len(), "{sung:?}");
        for (a, b) in sung.iter().zip(want) {
            assert!(near(a.0, b.0) && a.1 == b.1, "{a:?} is not {b:?}");
        }
        // ... and the bar creaks
        assert_eq!(of(&cues, "creak").len(), 1);
    }

    /// The pull bends down, its flutter speeds up, and it stops 40 ms before the POP; broken off, it stops there.
    #[test]
    fn the_tug_lets_go_a_moment_before_the_pop() {
        let (cues, _) = plan(&letter(0.0));
        let tug = of(&cues, "tug")[0];
        let Make::Reed(note, Some((from, to))) = &tug.make else {
            panic!("no flutter: {tug:?}")
        };
        assert!(to > from && note[0].bend.unwrap().0 < 0.0);
        let pop = of(&cues, "pop")[0];
        assert!(near(tug.span().1, pop.t - HELD_BREATH), "{:?}", tug.span());
        assert_eq!(pop.t, T + B);
        let broken = [letter(0.0)[0].clone(), ev(0.5, "tn_let", vec![])];
        let (cues, _) = plan(&broken);
        assert!(near(of(&cues, "tug")[0].span().1, T + 0.5 * B));
        // the health bar: an octave under the enemy's letter, and half as quick
        let (cues, _) = plan(&[ev(0.0, "tn_grip", vec![at(3.0)]), ev(2.0, "tn_look", vec![at(3.0)])]);
        let long = of(&cues, "long tug")[0];
        let Make::Reed(note, Some(speed)) = &long.make else {
            panic!("no flutter: {long:?}")
        };
        assert_eq!((note[0].midi, *speed), (44.0, (5.0, 12.5)));
        assert!(long.span().1 <= T + 2.0 * B);
    }

    /// While it stares it makes no sound and its tune rests; then its feet, long and short, until it swings.
    #[test]
    fn a_stare_is_silent_and_then_it_runs() {
        let mut events = letter(0.0);
        events.insert(3, ev(5.0, "tn_wind", vec![n(0), at(6.0), n(1), x(0.0), x(0.0)]));
        let (cues, dips) = plan(&events);
        let (a, z) = (T + 2.3 * B, T + 3.0 * B);
        for c in &cues {
            let (from, to) = c.span();
            assert!(
                from >= z - SAME || to.min(c.stop) <= a + 0.05 || c.what == "pop",
                "{} in the stare",
                c.what
            );
        }
        assert!(
            dips.iter()
                .any(|d| d.who == Who::Tune && near(d.a, T + 2.0 * B) && near(d.z, z) && d.to == 0.0)
        );
        let feet: Vec<f64> = of(&cues, "foot").iter().map(|c| (c.t - T) / B).collect();
        assert_eq!(feet.len(), 4, "{feet:?}");
        for (f, want) in feet.iter().zip([3.0, 3.0 + 2.0 / 3.0, 4.0, 4.0 + 2.0 / 3.0]) {
            assert!(near(*f, want), "{feet:?}");
        }
    }

    /// It looks at YOU: everybody is silent, three times in a fight at the most, and nothing of its own sounds then.
    #[test]
    fn the_great_silence_is_everybodys() {
        let looks: Vec<Event> = (0..5)
            .map(|j| ev(4.0 * f64::from(j), "tn_look", vec![at(4.0 * f64::from(j) + 1.0)]))
            .collect();
        let (cues, dips) = plan(&looks);
        assert!(cues.is_empty());
        let all: Vec<_> = dips.iter().filter(|d| d.who == Who::Everybody).collect();
        assert_eq!(all.len(), LOOKS);
        assert!(all.iter().all(|d| d.to == 0.0 && near(d.z - d.a, B)));
        assert!(
            near(all[0].gain(T + 0.5 * B), 0.0) && all[0].gain(T - 0.01) == 1.0 && all[0].gain(T + B + 0.04) == 1.0
        );
        // the bar's own: the pull stops for it, and one key clicks as it lets go
        let (cues, _) = plan(&[
            ev(0.0, "tn_grip", vec![at(3.0)]),
            ev(2.0, "tn_look", vec![at(3.0)]),
            ev(3.0, "tn_letgo", vec![]),
        ]);
        assert!(
            cues.iter()
                .all(|c| c.span().1 <= T + 2.0 * B + SAME || c.what == "lets go")
        );
        assert_eq!(of(&cues, "lets go")[0].out, Out::Alone);
    }

    /// The goslings sing the enemy's last note, one, two and three eighths after the beat, until "!".
    #[test]
    fn its_children_sing_after_the_enemy() {
        let enemy = [(T - 0.3, 64), (T + 1.9 * B, 67), (T + 2.5 * B, 70)];
        let events = [
            ev(0.0, "tn_kids", vec![n(3), at(4.0), at(9.0)]),
            ev(4.0, "tn_bang", vec![at(6.0)]),
        ];
        let (cues, dips) = heard_by(&events, 1e3, &enemy);
        let peeps: Vec<(f64, i32)> = of(&cues, "peep")
            .iter()
            .map(|c| match c.make {
                Make::Peep(m, _) => ((c.t - T) / B, m as i32 % 12),
                _ => panic!("not a gosling"),
            })
            .collect();
        let want = [(0.5, 4), (1.0, 4), (1.5, 4), (2.5, 7), (3.0, 7), (3.5, 7)];
        assert!(
            peeps.len() == want.len() && peeps.iter().zip(want).all(|(p, w)| near(p.0, w.0) && p.1 == w.1),
            "{peeps:?}"
        );
        // "!": all stop for half a beat, and then its overtones fight
        let hold = dips.iter().find(|d| d.who == Who::Everybody).unwrap();
        assert!(near(hold.a, T + 4.0 * B) && near(hold.z, T + 4.5 * B - GRUNT) && hold.to < 0.1);
        let bang = of(&cues, "bang")[0];
        assert!(near(bang.t, T + 4.5 * B) && honk_of(bang).split);
    }

    /// Its overtones fight in the three great honks only.
    #[test]
    fn only_three_honks_are_split() {
        let events = [
            whack(0.0, 1, 0, 90),
            ev(1.0, "tn_ram", vec![x(0.0), x(0.0)]),
            ev(2.0, "tn_bang", vec![at(4.0)]),
            ev(6.0, "tn_scatter", vec![]),
            whack(8.0, 1, 2, 60),
            ev(10.0, "tn_half", vec![x(0.0), x(0.0)]),
        ];
        let (cues, _) = plan(&events);
        let split: Vec<&str> = (cues.iter())
            .filter(|c| c.out == Out::Own && matches!(&c.make, Make::Honk(h) if h.split))
            .map(|c| c.what)
            .collect();
        assert_eq!(split, ["bang", "flock", "snap"]);
        // the last one is the longest, the lowest and the loudest
        let snap = of(&cues, "snap")[0];
        assert!(
            cues.iter()
                .filter(|c| c.out == Out::Own)
                .all(|c| c.gain <= snap.gain && c.span().1 - c.t <= honk_of(snap).secs)
        );
        assert_eq!(honk_of(snap).midi, 44.0);
    }

    /// The blows with the bar walk down the chord; once it is broken it rattles at every hit, and not before.
    #[test]
    fn the_bar_steps_down_and_rattles_afterwards() {
        let hit = |q: f64| ev(q, "hit", vec![n(1), x(20.0), x(0.0), x(0.0), w("bar"), n(20)]);
        let events = [
            whack(0.0, 1, 2, 60),
            hit(0.0),
            whack(1.0, 1, 2, 60),
            hit(1.0),
            whack(2.0, 1, 2, 60),
            hit(2.0),
        ];
        let (cues, _) = plan(&events);
        let low: Vec<f64> = of(&cues, "honk").iter().map(|c| honk_of(c).midi).collect();
        assert_eq!(low, [HOME[2], HOME[1], HOME[0]].map(f64::from));
        assert!(of(&cues, "rattle").is_empty());
        let mut events = vec![ev(0.0, "tn_half", vec![x(0.0), x(0.0)]), hit(0.0)];
        events.extend([hit(3.0), hit(3.05), hit(4.0)]);
        // (the hit of the SNAP itself, and two at once are one)
        assert_eq!(of(&plan(&events).0, "rattle").len(), 3);
    }

    /// Every event of the design's table, as the engine writes it.
    fn table() -> Vec<Event> {
        let kinds: Vec<(&str, Vec<Value>)> = vec![
            ("tn_f", vec![at(0.5), at(1.0)]),
            (
                "tn_drop",
                vec![
                    n(1),
                    n(34),
                    x(0.0),
                    x(0.0),
                    x(1.0),
                    x(1.0),
                    at(0.5),
                    n(0),
                    at(12.0),
                    at(-2.0),
                ],
            ),
            ("tn_gone", vec![n(1)]),
            ("tn_reach", vec![n(1), x(0.0), x(0.0), at(0.5)]),
            ("tn_snap", vec![n(1), n(34)]),
            ("tn_flip", vec![n(16), n(91), at(0.5)]),
            ("tn_gulp", vec![n(8), at(1.0)]),
            ("tn_stare", vec![at(1.0), n(1)]),
            ("tn_wind", vec![n(1), at(2.0), n(1), x(0.0), x(0.0)]),
            ("tn_whack", vec![n(0), n(1), x(0.0), x(0.0), n(0), n(34), n(1)]),
            ("tn_fly", vec![n(0), n(34), x(0.0), x(0.0), x(1.0), x(1.0), at(1.0)]),
            ("tn_stuck", vec![x(0.0), x(0.0), at(1.0)]),
            ("tn_lose", vec![n(0), x(0.0), x(0.0)]),
            ("tn_bite", vec![at(1.0), n(1), w("T")]),
            ("tn_pop", vec![n(1), w("T"), w("RUMPET"), x(0.0), x(0.0)]),
            ("tn_let", vec![]),
            ("tn_heap", vec![w("T"), n(1), at(0.5)]),
            ("tn_break", vec![]),
            ("tn_kids", vec![n(3), at(4.0), at(9.0)]),
            ("tn_peep", vec![x(0.0), x(0.0)]),
            ("tn_bang", vec![at(2.0)]),
            ("tn_charge", vec![x(-2.8), x(0.0), x(2.8), x(0.0), at(1.0), n(1)]),
            ("tn_ram", vec![x(0.0), x(0.0)]),
            ("tn_home", vec![at(2.0), n(1)]),
            ("tn_bread", vec![x(0.0), x(0.0), at(1.0), n(0), at(0.0)]),
            ("tn_crumb", vec![]),
            ("tn_flood", vec![at(2.0)]),
            ("tn_peck", vec![n(0), x(0.0), x(0.0)]),
            ("tn_scatter", vec![]),
            ("tn_last", vec![x(0.0), x(0.0)]),
            ("tn_mine", vec![x(0.0), x(-2.9), at(2.0)]),
            ("tn_grab", vec![]),
            ("tn_screw", vec![n(1)]),
            ("tn_rip", vec![]),
            ("tn_bonk", vec![n(1)]),
            ("tn_name", vec![w("RUMP")]),
            ("tn_piece", vec![x(0.4), x(0.2), x(0.0), x(0.0)]),
            ("tn_grip", vec![at(2.0)]),
            ("tn_look", vec![at(1.0)]),
            ("tn_letgo", vec![]),
            ("tn_half", vec![x(0.0), x(0.0)]),
        ];
        kinds.into_iter().map(|(k, f)| ev(0.0, k, f)).collect()
    }

    /// Every event is heard (or silences somebody); with its fields gone, or full of nonsense, it harms nothing.
    #[test]
    fn every_event_is_heard_and_a_broken_one_harms_nothing() {
        for e in table() {
            let (cues, dips) = plan(std::slice::from_ref(&e));
            if e.kind != "tn_break" {
                assert!(!(cues.is_empty() && dips.is_empty()), "{} is not heard", e.kind);
            }
            for fields in [
                vec![n(0)],
                vec![n(0); 12],
                vec![Value::Null; 12],
                vec![x(f64::NAN); 12],
                vec![x(-1e9); 12],
                vec![n(i64::MAX); 12],
            ] {
                let odd = Event { fields, ..e.clone() };
                let (cues, _) = plan(&[odd]);
                for c in &cues {
                    let (a, z) = c.span();
                    assert!(
                        a.is_finite() && z.is_finite() && (T - 0.1..T + 20.0 * B).contains(&a),
                        "{}: {a} {z}",
                        e.kind
                    );
                    assert!(c.gain.is_finite() && c.pan.0.abs() <= 1.0 && c.pan.1.abs() <= 1.0);
                }
            }
        }
        // and one it does not know
        assert!(plan(&[ev(0.0, "tn_nothing", vec![])]).0.is_empty());
    }

    /// The K.O. ends it: nothing starts after it, and nothing long goes on.
    #[test]
    fn nothing_starts_after_the_ko() {
        let ko = T + 0.75 * B;
        let (cues, dips) = heard_by(&table(), ko, &[]);
        assert!(!cues.is_empty() && cues.iter().all(|c| c.t <= ko + SAME));
        assert!(dips.iter().filter(|d| d.who != Who::Tune).all(|d| d.z <= ko + SAME));
        for c in cues
            .iter()
            .filter(|c| ["tug", "long tug", "swoop", "charge", "fall", "necks", "creak"].contains(&c.what))
        {
            assert!(c.stop <= ko, "{} goes on", c.what);
        }
    }

    // ---- in a fight

    /// The example episode's fight with a TENOR SAX in the left corner, in its form `form`, doing `events`.
    fn fight(form: i64, arrangement: &str, events: &[Event]) -> (Recording, FightFile) {
        let read = |rel: &str| std::fs::read_to_string(bf_testdata::repo_root().join(rel)).unwrap();
        let mut rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).unwrap();
        let of_it = FightFile::parse(&read("studio/fights/flute_vs_trombone.toml")).unwrap();
        let mut ff = crate::starter("TENOR SAX", "TROMBONE").unwrap();
        ff.tempo_bpm = of_it.tempo_bpm;
        ff.music.arrangement = arrangement.into();
        rec.names = ff.fighters.clone();
        rec.events.retain(|e| e.who() != Some(0));
        rec.events.extend(events.iter().map(|e| Event {
            t: e.t + 8.0,
            ..e.clone()
        }));
        rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
        rec.rules.insert("rework".into(), n(REWORK));
        rec.rules.insert("forms".into(), Value::List(vec![n(form), n(1)]));
        (rec, ff)
    }

    /// What it alone puts on its own bus and on the effects' over a band of steady noise, and that band.
    fn played(rec: &Recording, ff: &FightFile) -> [Vec<[f64; 2]>; 3] {
        let show = Show::new(rec, ff).unwrap();
        let b = SoundBuild::new(&show, rec, ff).unwrap();
        let part = TenorSaxSound::new(0);
        let mut mix = Mix::new(show.grid.dur + 4.0);
        mix.place("band", &Sig::Mono(vec![0.25; samples_at(show.grid.dur)]), 0.0, 1.0, 0.0);
        part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
        part.give_way(&b.ctx, &mut mix).unwrap();
        let own = part.bus(&b.ctx);
        [own.as_str(), "fx", "band"].map(|name| mix.bus(name).map_or_else(Vec::new, <[_]>::to_vec))
    }

    fn top(x: &[[f64; 2]], a: f64, z: f64) -> f64 {
        let to = samples_at(z).min(x.len());
        x[samples_at(a).min(to)..to]
            .iter()
            .flatten()
            .fold(0.0, |m, v| m.max(v.abs()))
    }

    /// The goose plays none of the first form's crowd, and the first form none of the goose; the silence is the band's too.
    #[test]
    fn each_form_plays_its_own_sounds() {
        let crowd = vec![
            ev(0.0, "hush", vec![at(4.0), n(0)]),
            ev(4.0, "subtone", vec![n(0); 8]),
            ev(8.0, "dive", vec![n(0); 8]),
            ev(9.0, "dive_launch", vec![n(0); 8]),
            ev(10.0, "dive_land", vec![n(0); 8]),
        ];
        for arrangement in ["classic", "composed"] {
            let (rec, ff) = fight(2, arrangement, &crowd);
            let [own, fx, _] = played(&rec, &ff);
            assert_eq!((top(&own, 0.0, 1e3), top(&fx, 0.0, 1e3)), (0.0, 0.0), "{arrangement}");
            let goose = [whack(0.0, 1, 0, 85), ev(4.0, "tn_look", vec![x(T + 8.0 + 5.0 * B)])];
            let (rec, ff) = fight(2, arrangement, &goose);
            let [own, fx, band] = played(&rec, &ff);
            let blow = T + 8.0;
            assert!(
                (0.2..0.9).contains(&top(&own, blow, blow + 0.3)),
                "{arrangement}: {}",
                top(&own, blow, blow + 0.3)
            );
            assert_eq!(top(&own, 0.0, blow - 0.061), 0.0);
            assert!(top(&fx, blow, blow + 0.3) > 0.1);
            let look = blow + 4.0 * B;
            assert_eq!(top(&band, look + 0.02, look + B - 0.01), 0.0);
            assert!(top(&band, look + B + 0.05, look + 2.0 * B) > 0.1);
            // the first form sounds with its own, and hears nothing of the goose's
            let (rec, ff) = fight(1, arrangement, &crowd);
            let [own, fx, _] = played(&rec, &ff);
            assert!(top(&own, 0.0, 1e3) > 0.1 && top(&fx, 0.0, 1e3) > 0.05);
            let (rec, ff) = fight(1, arrangement, &goose);
            let [own, fx, band] = played(&rec, &ff);
            assert_eq!((top(&own, 0.0, 1e3), top(&fx, 0.0, 1e3)), (0.0, 0.0));
            assert!(top(&band, look, look + B) > 0.1);
        }
    }

    /// Everything it can do, in one fight: numbers, and never over full scale by itself.
    #[test]
    fn the_whole_table_is_played() {
        let events: Vec<Event> = (table().into_iter().enumerate())
            .map(|(j, e)| Event {
                t: e.t + 0.6 * j as f64,
                ..e
            })
            .collect();
        let (rec, ff) = fight(2, "composed", &events);
        for x in played(&rec, &ff) {
            assert!(x.iter().flatten().all(|v| v.is_finite()));
            assert!(top(&x, 0.0, 1e3) < 1.2, "{}", top(&x, 0.0, 1e3));
        }
    }
}

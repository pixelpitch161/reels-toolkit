//! BASS TROMBONE's part: the Stone Guest's moves (`bf_sim::brain::btrombone`) as music. Everything is marble or its
//! own horn (`voice.rs`), in the key of the fight.
//!
//! TOMBSTONES: the grave slides under the enemy with a soft grind of stone and locks with a dry CLACK, and the stones
//! shoot up as quick clicks. The tap is one tiny muted note, the smallest joke it knows. Then one hard-tongued low note
//! for every small stone, each a semitone under the last, faster and faster ([`walk`]), the last of them held while the
//! big one makes up its mind; and the TOCK of the big slab: the
//! chord's root, blared, on a boom with a crack and grit. A miss is the clonk of a lid and a flat, stuffed note.
//!
//! CONDOLENCES.: three of its trombones say Amen as the wreath flies; it lands with a CLONK and wobbles like a coin on
//! a table, faster and higher, a knock on every bump under a buzzing low note that climbs with it; it stops dead, the
//! whole band holds its breath, and it claps shut.
//!
//! MIND THE STEP.: a run up, a note for each drum, and polite applause for the new statue. Every shot is a rush of air,
//! a hard tok and a note one step lower, as the tower is; the drums bonk off the ropes. It leans back on a slow slide
//! down, then smears up into the blast that takes the rest away.
//!
//! LAST LAUGH!: the band falls silent (every bus but its own, as OCTOBASS's BELOW HEARING does) and four footsteps come
//! up, the statue's chord in each. The first row of stones plays six of its seven semitones down to the root and leaves
//! the last one out ([`SILENT`]). The giant creaks, the enemy laughs in its own voice, a long bare glissando crosses the
//! ring, and the second row plays it again twice as fast, with the note that was missing. A nod, a creak; and the slam.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_core::harmony::{Harmony, HarmonyError};
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{self, MusicCtx, MusicError, Samples};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique};

/// The name the part's errors carry.
const H: &str = "BASS TROMBONE";

/// The lowest root a falling row ends on: B flat 1, the horn's first pedal.
const LOW: i32 = 34;
/// The shortest note its horn can play, in seconds.
const LEAST: f64 = 0.0505;
/// The lowest root the rows of LAST LAUGH! walk down to, an octave over the slam's own.
const ROW_LOW: i32 = 41;
/// How low the band goes while the Stone Guest is up, and how fast (seconds).
const HUSH: f64 = 0.05;
const HUSH_SECS: f64 = 0.25;
/// What sounds alone in that silence is turned up by this under Composed.
const ALONE: f64 = 3.5;
/// The same for the breath the band holds before the wreath claps shut.
const HOLD: f64 = 0.1;
const HOLD_SECS: f64 = 0.05;

/// The engine's own beats (`bf_sim::brain::btrombone`), where a sound has to begin before its event or without one:
/// CONDOLENCES.' lock, landing and last bump (after the landing, by the telling),
mod wreath {
    pub const LOCK: f64 = 1.5;
    pub const LAND: f64 = 2.0;
    pub const LAST: [f64; 3] = [2.3, 1.45, 2.3];
}
/// MIND THE STEP.'s rise, its shots, the last one, the enemy's landing, and how long before its beat a shot sets off,
mod monument {
    pub const RISE: f64 = 1.0;
    pub const SHOTS: usize = 3;
    pub const LAST: f64 = 6.0;
    pub const DROP: f64 = 7.0;
    pub const RUN: f64 = 0.25;
}
/// and LAST LAUGH!'s stones up, its rows, its long way across, and the slam.
mod laugh {
    pub const RAISE: f64 = 1.0;
    pub const ROW1: f64 = 2.0;
    pub const ROW2: f64 = 5.0;
    pub const SLAM: f64 = 8.0;
    pub const GLISS: (f64, f64) = (4.1, 4.9);
}

/// The stones of a row of LAST LAUGH!, and the one of the first row that makes no sound (counted from 0).
pub const ROW: usize = 7;
pub const SILENT: usize = 6;
/// Beats between two stones of the first row, and of the second.
pub const ROW_STEP: [f64; 2] = [0.25, 0.125];

/// The beat, from the start of LAST LAUGH!, on which stone `i` of row `which` (0 or 1) falls.
pub fn row_beat(which: usize, i: usize) -> f64 {
    let from = if which == 0 { laugh::ROW1 } else { laugh::ROW2 };
    from + ROW_STEP[which.min(1)] * i as f64
}

/// The note of stone `i` of a row over the root `root`: down by semitones, the last one the root.
pub fn row_note(i: usize, root: i32) -> i32 {
    root + (ROW - 1 - i.min(ROW - 1)) as i32
}

/// The share of the time from the tap to the hit that the smaller stones have (the engine's `CHAIN`).
const CHAIN: f64 = 0.62;

/// The walk of a falling row of `n` stones: when each but the big one meets the next, how long its note is held, and the
/// note, from `n - 1` semitones over `goal` down to one; `goal` itself is the big slab's, on `t_hit`. The gaps shrink on
/// the way, as falling dominoes speed up; and the last note, right over the goal, is held for as long as the big stone
/// makes up its mind.
pub fn walk(t_tap: f64, t_hit: f64, n: usize, goal: i32) -> Vec<(f64, f64, i32)> {
    let last = n.saturating_sub(1);
    let at = |i: usize| {
        if i > last {
            t_hit
        } else {
            t_tap + (t_hit - t_tap) * CHAIN * dmath::pow(i as f64 / last.max(1) as f64, 0.9)
        }
    };
    (1..=last)
        .map(|i| {
            let gap = at(i + 1) - at(i);
            let secs = if i == last {
                0.86 * gap
            } else {
                (0.9 * gap).max(LEAST.min(gap))
            };
            (at(i), secs, goal + (n - i) as i32)
        })
        .collect()
}

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

// ---------------------------------------------------------------- stone

/// How many samples `secs` last (at least the few a filter wants).
fn count(secs: f64) -> usize {
    ((secs * SRF) as usize).max(64)
}

/// `x` with its highest peak at 1.
fn levelled(mut x: Vec<f64>) -> Vec<f64> {
    let peak = x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
    x.iter_mut().for_each(|v| *v /= peak);
    x
}

/// Adds `y` times `g` into `x` from `at` seconds on (what does not fit is left out).
fn add(x: &mut [f64], y: &[f64], at: f64, g: f64) {
    let from = (at.max(0.0) * SRF) as usize;
    for (a, b) in x.iter_mut().skip(from).zip(y) {
        *a += g * b;
    }
}

/// A number from 0 to 1 for each of `n` things.
fn spread(seed: u64, n: usize) -> Vec<f64> {
    synth::noise(seed, n)
        .iter()
        .map(|v| {
            let u = v * 7.31;
            u - u.floor()
        })
        .collect()
}

/// A knock of stone on stone: the first bending tones of a free block (they are not in tune with each other), dead in
/// about `ring` seconds because marble swallows its own ring, under the click of the two faces. `f` is the lowest, so a
/// small stone is high.
fn knock(f: f64, ring: f64, seed: u64) -> Vec<f64> {
    let n = count(5.0 * ring + 0.02);
    let click = synth::bp(&synth::noise(seed, n), 1500.0, 7500.0, 2);
    let modes = [
        (1.0, 1.0, 1.0),
        (2.76, 0.6, 0.6),
        (4.1, 0.38, 0.42),
        (5.4, 0.3, 0.3),
        (8.9, 0.16, 0.2),
    ];
    let x = (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let body: f64 = modes
                .iter()
                .filter(|(r, _, _)| f * r < 16000.0)
                .map(|(r, g, d)| g * dmath::sin(TAU * f * r * t) * dmath::exp(-t / (ring * d)))
                .sum();
            (body + 0.55 * click[i] * dmath::exp(-t / 0.0035)) * (t / 0.0005).min(1.0)
        })
        .collect();
    levelled(x)
}

/// Stone dragged over stone for `secs`: noise between `lo` and `hi` Hz in uneven little grips and slips.
fn grind(secs: f64, lo: f64, hi: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let hiss = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    // the slips: about 45 a second, each its own size
    let far = (secs * 60.0) as usize + 8;
    let (gaps, sizes) = (spread(seed + 1, far), spread(seed + 2, far));
    let mut slip = vec![0.0; n];
    let mut t = 0.0;
    for (g, s) in gaps.iter().zip(&sizes) {
        let i = (t * SRF) as usize;
        if i >= n {
            break;
        }
        slip[i] += 0.3 + 0.7 * s;
        t += 0.01 + 0.025 * g;
    }
    let (fall, rise) = (dmath::exp(-1.0 / (0.014 * SRF)), dmath::exp(-1.0 / (0.002 * SRF)));
    let (mut e, mut soft) = (0.0, 0.0);
    let edge = (0.25 * secs).min(0.06);
    let x = (0..n)
        .map(|i| {
            e = e * fall + slip[i];
            soft = e + (soft - e) * rise;
            let t = i as f64 / SRF;
            let hump = (t / edge).min((n - i) as f64 / SRF / edge).clamp(0.0, 1.0);
            hiss[i] * (0.18 + soft) * hump
        })
        .collect();
    levelled(x)
}

/// Bits of marble falling after a blow: `bits` small knocks over `secs`, thick at first.
fn debris(secs: f64, bits: usize, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(secs + 0.15)];
    let (when, high, loud) = (spread(seed, bits), spread(seed + 1, bits), spread(seed + 2, bits));
    for j in 0..bits {
        let at = secs * when[j] * when[j];
        let bit = knock(700.0 + 2600.0 * high[j], 0.012 + 0.01 * loud[j], seed + 3 + j as u64);
        add(&mut x, &bit, at, (0.25 + 0.75 * loud[j]) * (1.0 - 0.75 * at / secs));
    }
    levelled(x)
}

/// A slab of marble coming down flat: a boom, the crack of the edge and grit thrown out. `heft` 1 is a gravestone; more
/// is lower and longer. A phone cannot play the boom, so there is a second one an octave and a half up in it.
fn slab(heft: f64, seed: u64) -> Vec<f64> {
    let secs = 0.45 * heft;
    let mut x = vec![0.0; count(secs + 0.2)];
    let low = 1.0 / dmath::pow(heft, 0.4);
    add(&mut x, &synth::thud(secs, 105.0 * low, 44.0 * low, seed), 0.0, 1.0);
    add(
        &mut x,
        &synth::thud(0.5 * secs, 300.0 * low, 135.0 * low, seed + 1),
        0.0,
        0.6,
    );
    add(&mut x, &knock(340.0 * low, 0.035 * heft, seed + 2), 0.0, 0.8);
    let grit = grind(0.5 * secs, 900.0, 5200.0, seed + 3);
    let n = grit.len() as f64;
    let grit: Vec<f64> = grit
        .iter()
        .enumerate()
        .map(|(i, v)| v * dmath::exp(-4.0 * i as f64 / n))
        .collect();
    add(&mut x, &grit, 0.004, 0.32);
    levelled(x)
}

/// How many times a second it wobbles when it has got `u` (0 to 1) of the way to lying flat.
fn wobble(u: f64) -> f64 {
    4.5 * dmath::pow(1.0 / (1.0 - 0.86 * u), 0.9)
}

/// A stone ring wobbling to rest like a coin on a table: `secs` of "wowowow", from 4.5 a second to 26, its hum rising
/// as it lies down, cut dead at the end.
fn coin(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let rub = synth::bp(&synth::noise(seed, n), 500.0, 2600.0, 2);
    let (mut turn, mut hum) = (0.0, 0.0);
    let x = (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let fast = wobble(u);
            turn += fast / SRF;
            hum += 180.0 * dmath::pow(fast / wobble(0.0), 0.45) / SRF;
            let near = 0.5 - 0.5 * dmath::cos(TAU * turn);
            let tone = dmath::sin(TAU * hum) + 0.5 * dmath::sin(TAU * 2.76 * hum) + 0.25 * dmath::sin(TAU * 5.4 * hum);
            let edge = (i as f64 / (0.02 * SRF)).min((n - i) as f64 / (0.004 * SRF)).min(1.0);
            (0.6 * tone + 0.5 * rub[i]) * (0.08 + near * near) * edge * (0.6 + 0.4 * u)
        })
        .collect();
    levelled(x)
}

/// A slow creak: a big stone leaning, a few dull ticks a second and each a groan, slowing down over `secs`.
fn creak(secs: f64, f: f64, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(secs + 0.1)];
    let ticks = ((secs * 34.0) as usize).max(3);
    let size = spread(seed, ticks);
    for (j, s) in size.iter().enumerate() {
        let u = j as f64 / ticks as f64;
        let tick = knock(f * (1.0 + 0.25 * (1.0 - u) + 0.08 * s), 0.02, seed + 1 + j as u64);
        let g = (0.4 + 0.6 * s) * dmath::sin(0.5 * TAU * (0.12 + 0.86 * u)).max(0.0);
        add(&mut x, &tick, secs * dmath::pow(u, 1.3), g);
    }
    levelled(x)
}

/// The ground's rumble for `secs`, dying away, with enough over 100 Hz to be heard on a phone.
fn rumble(secs: f64, seed: u64) -> Vec<f64> {
    let n = count(secs);
    let x = synth::bp(&synth::noise(seed, n), 40.0, 260.0, 2);
    let x = x
        .iter()
        .enumerate()
        .map(|(j, v)| {
            let u = j as f64 / n as f64;
            v * (1.0 - u) * (1.0 - u) * (u * 30.0).min(1.0)
        })
        .collect();
    levelled(x)
}

/// Polite applause: `people` gloved hands for `secs`, nobody in time with anybody.
fn applause(secs: f64, people: usize, seed: u64) -> Vec<f64> {
    let mut x = vec![0.0; count(secs + 0.1)];
    let (late, pace, tone) = (spread(seed, people), spread(seed + 1, people), spread(seed + 2, people));
    for p in 0..people {
        let n = count(0.05);
        let lo = 700.0 + 700.0 * tone[p];
        let hand: Vec<f64> = synth::bp(&synth::noise(seed + 3 + p as u64, n), lo, 2.4 * lo, 2)
            .iter()
            .enumerate()
            .map(|(i, v)| v * dmath::exp(-(i as f64) / (0.009 * SRF)) * (i as f64 / 24.0).min(1.0))
            .collect();
        let mut t = 0.3 * late[p];
        while t < secs {
            let u = t / secs;
            add(&mut x, &hand, t, dmath::sin(0.5 * TAU * (0.1 + 0.9 * u)).max(0.0));
            t += 0.2 + 0.09 * pace[p];
        }
    }
    levelled(x)
}

// ---------------------------------------------------------------- the plan

/// Where a sound goes: its own bus (all that is heard while the band is hushed) or the effects'.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    Own,
    Fx,
    /// Alone in the silence of LAST LAUGH!: on the effects' bus, put in once the band is hushed. (Not on its own bus: the
    /// mix sets a fighter's level by how far its bus stands over the band, and three seconds of horn over a band that is
    /// silent turned it down by up to 5 dB for the rest of the fight.)
    Alone,
}

/// What makes a sound: a note of its horn, a note of the enemy's own voice (held for so long, so hard), or samples.
#[derive(Clone, Debug)]
enum Make {
    Horn(Box<Play>),
    Enemy(i32, f64, f64),
    Stone(Vec<f64>),
}

/// One sound of the part.
#[derive(Clone, Debug)]
struct Cue {
    what: &'static str,
    t: f64,
    out: Out,
    make: Make,
    gain: f64,
    pan: f64,
}

/// A note of its horn held for `secs`, as hard as `vel`.
fn tone(midi: i32, secs: f64, vel: f64) -> Play {
    Play::plain(f64::from(midi), round_nd(secs.max(0.05), 3), round_nd(vel, 1))
}

/// A slide by `semis` from `at` on, over `over` seconds.
fn slide(semis: f64, at: f64, over: f64) -> Option<Bend> {
    Some(Bend {
        cents: 100.0 * semis,
        at: round_nd(at, 3),
        over: round_nd(over.max(0.02), 3),
    })
}

/// The enemy's HA for a voice that sings from `lo` to `hi`: the fifth over `root` nearest to two thirds of the way up,
/// with room for the third under it.
fn laugh_note(root: i32, (lo, hi): (i32, i32)) -> i32 {
    let want = lo + 2 * (hi - lo) / 3;
    (lo + 3..=hi)
        .filter(|m| (m - root - 7).rem_euclid(12) == 0)
        .min_by_key(|m| (m - want).abs())
        .unwrap_or(want)
}

/// The part as it is worked out from the fight's events, before a note of it is played.
struct Plan<'a> {
    harmony: &'a Harmony,
    /// The enemy voice's lowest and highest note.
    foe: (i32, i32),
    beat: f64,
    t_ko: f64,
    pan: f64,
    /// The row that stands: how many stones, and when the big one lands.
    row: Option<(usize, f64)>,
    /// Whether the wreath under way has clapped shut, and which telling it is.
    clapped: bool,
    telling: usize,
    /// When it last begged a drum's pardon.
    sorry: f64,
    /// When the monument and LAST LAUGH! under way began.
    mon: f64,
    laugh: f64,
    cues: Vec<Cue>,
}

impl Plan<'_> {
    /// The part of the events `mine`, up to the K.O.
    fn all(mut self, mine: &[&Event]) -> Result<Vec<Cue>, MusicError> {
        for (i, e) in mine.iter().enumerate() {
            let later = &mine[i + 1..];
            self.tombstones(e, later)?;
            self.condolences(e)?;
            self.monument(e, later)?;
            self.last_laugh(e)?;
        }
        Ok(self.cues)
    }

    /// `t` on the sixteenth it is meant for (an event comes up to a step after its beat), or as it is.
    fn on(&self, t: f64) -> f64 {
        let s16 = 0.25 * self.beat;
        let q = (t / s16).round() * s16;
        if (q - t).abs() < 0.03 { q } else { t }
    }

    fn cue(&mut self, what: &'static str, t: f64, out: Out, make: Make, gain: f64, pan: f64) {
        if t <= self.t_ko + 0.01 {
            self.cues.push(Cue {
                what,
                t,
                out,
                make,
                gain,
                pan,
            });
        }
    }

    /// A note of its horn on its own bus.
    fn horn(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        self.cue(what, t, Out::Own, Make::Horn(Box::new(play)), gain, self.pan);
    }

    /// A stone among the effects.
    fn stone(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, Out::Fx, Make::Stone(x), gain, self.pan);
    }

    /// Bits that go on falling after a blow at `t`, also when the blow was the K.O.
    fn after(&mut self, t: f64, late: f64, x: Vec<f64>, gain: f64) {
        self.stone("debris", t, x, gain);
        if let Some(c) = self.cues.last_mut().filter(|c| c.what == "debris" && c.t == t) {
            c.t += late;
        }
    }

    /// A stone heard while the band is hushed.
    fn alone(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, pan: f64) {
        self.cue(what, t, Out::Alone, Make::Stone(x), gain, pan);
    }

    /// A note of its horn heard while the band is hushed.
    fn horn_alone(&mut self, what: &'static str, t: f64, play: Play, gain: f64, pan: f64) {
        self.cue(what, t, Out::Alone, Make::Horn(Box::new(play)), gain, pan);
    }

    /// The root of the chord at `t`, from `low` up.
    fn root(&self, t: f64, low: i32) -> Result<i32, MusicError> {
        self.harmony.root_above(self.harmony.chord_at(t), low).map_err(bad)
    }

    /// The scale over the chord at `t` from its root (from `low` up), an octave of it.
    fn scale(&self, t: f64, low: i32) -> Result<Vec<i32>, MusicError> {
        let ch = self.harmony.chord_at(t);
        let r = self.harmony.root_above(ch, low).map_err(bad)?;
        self.harmony.scale_notes(r, r + 12, Some(ch)).map_err(bad)
    }

    /// The chord at `t` as three trombones hold it: its root from `low` up, its third and its fifth.
    fn triad(&self, t: f64, low: i32) -> Result<[i32; 3], MusicError> {
        let ch = self.harmony.chord_at(t);
        let r = self.harmony.root_above(ch, low).map_err(bad)?;
        let pcs = self.harmony.chord_pcs(ch).map_err(bad)?;
        let up = |j: usize, plain: i32| match pcs.get(j) {
            Some(p) if (p - r).rem_euclid(12) != 0 => r + (p - r).rem_euclid(12),
            _ => r + plain,
        };
        Ok([r, up(1, 4), up(2, 7)])
    }

    /// TOMBSTONES.
    fn tombstones(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            // the grave slides after the enemy until it locks (or is called off)
            "gs_plot" => {
                let end = later
                    .iter()
                    .find(|n| matches!(n.kind.as_str(), "gs_lock" | "gs_off"))
                    .map_or(e.f(3), |n| n.t)
                    .min(self.t_ko);
                if end > t + 0.1 {
                    self.stone("slide", t, grind(end - t, 220.0, 1500.0, seed), 0.09);
                }
            }
            // CLACK: it locks, and the stones shoot up, the small ones first
            "gs_lock" => {
                self.row = Some((e.i(7).clamp(1, 8) as usize, e.f(12)));
                let mut clack = knock(620.0, 0.018, seed);
                add(&mut clack, &knock(410.0, 0.03, seed + 1), 0.012, 0.8);
                self.stone("clack", t, levelled(clack), 0.3);
                let n = e.i(7).clamp(1, 8) as usize;
                for j in 0..n {
                    let f = 1500.0 - 850.0 * j as f64 / n as f64;
                    let at = t + 0.05 + 0.24 * j as f64 / n as f64;
                    self.stone("up", at, knock(f, 0.012, seed + 2 + j as u64), 0.12 + 0.03 * j as f64);
                }
            }
            // the smallest tap that will do it, and the row falls: the walk down to the slab's note
            "gs_tap" => {
                let Some((n, t_hit)) = self.row else { return Ok(()) };
                let goal = self.root(t_hit, LOW)?;
                let tq = self.on(t);
                let tap = Play {
                    mute: Mute::Cup,
                    technique: Technique::SoftTongue,
                    ..tone(goal + n as i32 + 13, 0.07, 0.4)
                };
                self.horn("tap", tq, tap, 0.26);
                self.stone("tick", t, knock(1900.0, 0.008, seed), 0.15);
                let walk = walk(tq, self.on(t_hit), n, goal);
                for (j, (at, secs, m)) in walk.into_iter().enumerate() {
                    let u = (j + 1) as f64 / n as f64;
                    // (the one before the end sags a little as the big stone tips)
                    let sags = j + 2 == n;
                    let play = Play {
                        accent: 0.5,
                        bend: if sags {
                            slide(-0.6, 0.55 * secs, 0.4 * secs)
                        } else {
                            None
                        },
                        ..tone(m, secs, 0.7 + 0.2 * u)
                    };
                    self.horn("walk", at, play, 0.2 + 0.06 * u);
                    let x = knock(760.0 - 330.0 * u, 0.014 + 0.012 * u, seed + 1 + j as u64);
                    self.stone("domino", at, x, 0.11 + 0.09 * u);
                }
            }
            // TOCK: the big slab, and the note the walk was going to
            "gs_fall" => {
                self.row = None;
                let tq = self.on(t);
                let goal = self.root(tq, LOW)?;
                match e.i(9) {
                    0 => {
                        // it closes over nothing: the clonk of a lid, and a flat, stuffed note
                        let mut lid = knock(230.0, 0.03, seed);
                        add(&mut lid, &synth::thud(0.12, 150.0, 90.0, seed + 1), 0.0, 0.6);
                        self.stone("lid", t, levelled(lid), 0.32);
                        let flat = Play {
                            mute: Mute::Cup,
                            bend: slide(-0.7, 0.05, 0.2),
                            ..tone(goal, 0.3 * beat, 0.6)
                        };
                        self.horn("tock", tq, flat, 0.2);
                    }
                    how => {
                        // each stone that has landed makes the next one heavier
                        let more = (e.i(10).clamp(0, 12) as f64) / 12.0;
                        let soft = if how == 1 { 1.0 } else { 0.7 };
                        self.stone("slab", t, slab(1.0 + 0.3 * more, seed), (0.5 + 0.12 * more) * soft);
                        self.after(t, 0.03, debris(0.3, 7, seed + 9), 0.1 * soft);
                        let blare = Play {
                            accent: 1.0,
                            ..tone(goal, 0.75 * beat, 1.0)
                        };
                        self.horn("tock", tq, blare, 0.36 * soft);
                    }
                }
            }
            // called off: the stones sink
            "gs_off" if self.row.take().is_some() => {
                self.stone("sink", t, grind(0.32, 140.0, 900.0, seed), 0.1);
            }
            _ => {}
        }
        Ok(())
    }

    /// CONDOLENCES.
    fn condolences(&mut self, e: &Event) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            // Amen: the chord with its third and fifth leaning a step up, then at rest, while the wreath flies
            "gs_wreath" => {
                self.clapped = false;
                self.telling = e.i(3).clamp(0, 2) as usize;
                let tq = self.on(t);
                let rest = self.triad(tq + beat, 41)?;
                let steps = self.scale(tq + beat, 41)?;
                let over = |m: i32| steps.iter().copied().find(|s| *s > m).unwrap_or(m + 2);
                let lean = [rest[0], over(rest[1]), over(rest[2])];
                for v in 0..3 {
                    let wide = 0.35 * (v as f64 - 1.0);
                    let hymn = |m: i32, secs: f64, from: Option<i32>, tie: bool| Play {
                        technique: Technique::SoftTongue,
                        slur_from: from.map(f64::from),
                        tie,
                        ..tone(m, secs, 0.5)
                    };
                    let moves = lean[v] != rest[v];
                    if moves {
                        self.choir(tq, hymn(lean[v], beat, None, true), 0.2, wide);
                        self.choir(tq + beat, hymn(rest[v], 0.9 * beat, Some(lean[v]), false), 0.19, wide);
                    } else {
                        self.choir(tq, hymn(rest[v], 1.9 * beat, None, false), 0.22, wide);
                    }
                }
                self.stone("throw", t, synth::whoosh(0.5 * beat, 300.0, 1100.0, true, seed), 0.09);
            }
            // it is over them: it comes down
            "gs_ring" => {
                let secs = (wreath::LAND - wreath::LOCK) * beat;
                self.stone("drop", t, synth::whoosh(secs, 260.0, 1500.0, false, seed), 0.13);
            }
            "gs_clonk" => {
                let how = e.i(5);
                let (f, ring) = [(300.0, 0.03), (430.0, 0.07), (380.0, 0.045), (560.0, 0.1)][how.clamp(0, 3) as usize];
                let mut clonk = knock(f, ring, seed);
                clonk.resize(clonk.len().max(count(0.35)), 0.0);
                add(&mut clonk, &synth::thud(0.3, 130.0, 60.0, seed + 1), 0.0, 0.7);
                self.stone("clonk", t, levelled(clonk), 0.42);
                let tq = self.on(t);
                let low = self.root(tq, LOW)?;
                if how == 1 {
                    // it wobbles to rest: until its last bump, and never past the K.O.
                    let last = t + wreath::LAST[self.telling] * beat;
                    let secs = last.min(self.t_ko) - t;
                    if secs > 0.1 {
                        self.stone("wobble", t, coin(secs, seed), 0.6);
                        let buzz = Play {
                            technique: Technique::Flutter,
                            mute: Mute::Choked,
                            swell: Some(Swell {
                                from: 0.5,
                                to: 1.0,
                                over: round_nd(secs, 3),
                            }),
                            bend: slide(7.0, 0.25 * secs, 0.75 * secs),
                            ..tone(low, secs, 0.6)
                        };
                        self.horn("buzz", t, buzz, 0.2);
                    }
                } else {
                    // it lies there: a small shrug of a note that falls off
                    let shrug = Play {
                        mute: Mute::Cup,
                        bend: slide(-4.0, 0.2 * beat, 0.5 * beat),
                        ..tone(low + 12, 0.7 * beat, 0.5)
                    };
                    self.horn("shrug", tq + 0.5 * beat, shrug, 0.22);
                }
            }
            // another one on top of it
            "gs_second" => {
                let mut clonk = knock(520.0, 0.06, seed);
                clonk.resize(clonk.len().max(count(0.3)), 0.0);
                add(&mut clonk, &knock(350.0, 0.05, seed + 1), 0.05, 0.8);
                add(&mut clonk, &synth::thud(0.25, 150.0, 70.0, seed + 2), 0.0, 0.7);
                self.stone("clonk", t, levelled(clonk), 0.42);
            }
            // a knock on every bump, each a little higher
            "gs_bump" => {
                let i = e.i(3).clamp(0, 5) as f64;
                self.stone("bump", t, knock(330.0 + 45.0 * i, 0.028, seed), 0.26);
            }
            // CLAP: the ring shuts flat, all at once and dry
            "gs_clap" => {
                self.clapped = true;
                let mut clap = slab(1.35, seed);
                add(&mut clap, &knock(520.0, 0.03, seed + 21), 0.0, 0.7);
                add(&mut clap, &synth::clap(), 0.0, 0.8);
                self.stone("clap", t, levelled(clap), 0.85);
                let tq = self.on(t);
                let low = self.root(tq, LOW)?;
                for (m, vel, g) in [(low, 1.0, 0.4), (low + 12, 1.0, 0.2)] {
                    let stab = Play {
                        accent: 1.0,
                        mute: Mute::Choked,
                        ..tone(m, 0.3 * beat, vel)
                    };
                    self.horn("stab", tq, stab, g);
                }
            }
            // it bursts, or crumbles where it lies
            "gs_wdone" => {
                self.stone(
                    "burst",
                    t,
                    debris(0.45, 14, seed),
                    if self.clapped { 0.22 } else { 0.1 },
                );
                if self.clapped {
                    self.stone("burst", t, slab(0.7, seed + 40), 0.22);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// One of the choir's voices, a little to its own side.
    fn choir(&mut self, t: f64, play: Play, gain: f64, side: f64) {
        self.cue("amen", t, Out::Own, Make::Horn(Box::new(play)), gain, self.pan + side);
    }

    /// MIND THE STEP.
    fn monument(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "gs_mon" => {
                let end = later
                    .iter()
                    .find(|n| n.kind == "gs_mbreak")
                    .map_or(self.t_ko, |n| n.t.min(self.t_ko));
                self.mon = t;
                let n = e.i(4).clamp(1, 8) as usize;
                let tq = self.on(t);
                // the ground opens
                self.stone("opens", t, grind(0.9 * beat, 160.0, 1000.0, seed), 0.1);
                // a drum, a note: up the chord to the statue on top
                let up = tq + monument::RISE * beat;
                let ch = self.harmony.chord_at(up);
                let tones = self.harmony.chord_tones(41, 41 + 30, ch).map_err(bad)?;
                let r = self.root(up, 41)?;
                let from = tones.iter().position(|m| *m == r).unwrap_or(0);
                let step = 0.8 * beat / n as f64;
                let mut last: Option<i32> = None;
                for j in 0..n {
                    let m = tones[(from + j).min(tones.len() - 1)];
                    let top = j + 1 == n;
                    let at = up + step * j as f64;
                    if at < end {
                        let play = Play {
                            slur_from: last.map(f64::from),
                            tie: !top,
                            accent: if j == 0 || top { 0.5 } else { 0.0 },
                            ..tone(m, if top { 0.4 * beat } else { step }, 0.7 + 0.2 * j as f64 / n as f64)
                        };
                        self.horn("rise", at, play, 0.24);
                        let x = knock(330.0 + 60.0 * j as f64, 0.025, seed + 1 + j as u64);
                        self.stone("drum", at, x, 0.2);
                    }
                    last = Some(m);
                }
                // polite applause for the new statue
                let clap = up + 0.55 * beat;
                if clap < end {
                    self.stone("applause", clap, applause(1.5 * beat, 9, seed + 30), 0.3);
                }
            }
            // each shot: a rush across, a hard tok, and the next note down to the root the last one lands on
            "gs_shot" => {
                let i = e.i(3).clamp(0, monument::SHOTS as i64 - 1) as usize;
                let run = monument::RUN * beat;
                let way = if e.f(4) < 0.0 { -1.0 } else { 1.0 };
                self.stone(
                    "rush",
                    t - run,
                    synth::whoosh(1.8 * run, 500.0, 3200.0, true, seed),
                    0.17,
                );
                let mut tok = knock(500.0 - 45.0 * i as f64, 0.03, seed);
                tok.resize(tok.len().max(count(0.25)), 0.0);
                add(&mut tok, &synth::thud(0.2, 190.0, 80.0, seed + 1), 0.0, 0.7);
                self.cue("tok", t, Out::Fx, Make::Stone(levelled(tok)), 0.46, 0.3 * way);
                let tq = self.on(t);
                let down = self.scale(self.mon + monument::DROP * beat, LOW)?;
                let m = down.get(monument::SHOTS - i).copied().unwrap_or(down[0]);
                let play = Play {
                    accent: 0.8,
                    ..tone(m, 0.5 * beat, 0.9)
                };
                self.horn("step", tq, play, 0.3);
            }
            // a drum off a rope, off the enemy, or off the ball that shot it (PARDON.)
            "gs_drum" => {
                let what = e.i(8);
                let f = 250.0 + 40.0 * (e.i(3).rem_euclid(4)) as f64;
                let side = (e.f(4) / 3.0).clamp(-0.6, 0.6);
                let g = [0.0, 0.15, 0.25, 0.18][what.clamp(0, 3) as usize];
                if g > 0.0 {
                    self.cue("bonk", t, Out::Fx, Make::Stone(knock(f, 0.045, seed)), g, side);
                }
                if what == 3 && t > self.sorry + 1.5 * beat {
                    self.sorry = t;
                    let r = self.root(t, 41)?;
                    for (j, m) in [r + 12, r + 9].into_iter().enumerate() {
                        let sorry = Play {
                            mute: Mute::Cup,
                            technique: Technique::SoftTongue,
                            ..tone(m, 0.18 * beat, 0.4)
                        };
                        self.horn("pardon", t + (0.15 + 0.25 * j as f64) * beat, sorry, 0.13);
                    }
                }
            }
            "gs_crumble" => self.stone("crumble", t, debris(0.25, 6, seed), 0.1),
            // through everything that is left: up to the fifth, and there it hangs
            "gs_last" => {
                let tq = self.on(t);
                let low = self.root(tq + (monument::DROP - monument::LAST) * beat, LOW)?;
                // it leans back: a slow slide down, all the way out
                let lean = Play {
                    technique: Technique::SoftTongue,
                    bend: slide(-6.0, 0.1 * beat, 0.8 * beat),
                    ..tone(low + 12, 0.95 * beat, 0.6)
                };
                self.horn("lean", tq - 1.25 * beat, lean, 0.22);
                // and comes back: the smear up lands on the beat
                let run = monument::RUN * beat;
                self.stone(
                    "rush",
                    t - run,
                    synth::whoosh(1.6 * run, 300.0, 3600.0, true, seed),
                    0.26,
                );
                let smear = |m: i32, secs: f64| Play {
                    scoop: slide(-7.0, 0.0, run),
                    swell: Some(Swell {
                        from: 0.45,
                        to: 1.0,
                        over: round_nd(run, 3),
                    }),
                    ..tone(m, run + secs, 1.0)
                };
                self.horn("smear", tq - run, smear(low + 7, 0.25 * beat), 0.3);
                self.horn("smear", tq - run, smear(low + 19, 0.22 * beat), 0.16);
                self.stone("slab", t, slab(0.9, seed), 0.45);
                self.after(t, 0.05, debris(0.6, 14, seed + 9), 0.17);
            }
            // it finds the floor: a slide down after it, and the blast
            "gs_splat" => {
                let tq = self.on(t);
                let low = self.root(tq, LOW)?;
                let secs = 0.4 * beat;
                let fall = Play {
                    technique: Technique::SoftTongue,
                    mute: Mute::Cup,
                    bend: slide(-14.0, 0.0, 0.95 * secs),
                    ..tone(low + 26, secs, 0.7)
                };
                self.horn("fall", tq - secs, fall, 0.2);
                for (m, g) in [(low, 0.42), (low + 12, 0.2)] {
                    let blast = Play {
                        accent: 1.0,
                        ..tone(m, 1.4 * beat, 1.0)
                    };
                    self.horn("blast", tq, blast, g);
                }
                self.stone("splat", t, slab(1.7, seed + 3), 0.8);
            }
            "gs_mbreak" => self.stone("sink", t, grind(0.35, 140.0, 900.0, seed), 0.1),
            _ => {}
        }
        Ok(())
    }

    /// LAST LAUGH!: everything before the slam sounds [alone](Out::Alone).
    fn last_laugh(&mut self, e: &Event) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "gs_laugh" => {
                let t0 = self.on(t);
                self.laugh = t0;
                let low = self.root(t0 + laugh::SLAM * beat, ROW_LOW)? - 12;
                // TA. TA. TA. TA.: a deep step, and the statue's minor chord, stuffed and very soft
                for j in 0..4u32 {
                    let at = t0 + 0.5 * f64::from(j) * beat;
                    let g = 0.8 + 0.07 * f64::from(j);
                    let mut step = slab(1.15, seed + u64::from(j));
                    add(&mut step, &knock(170.0, 0.04, seed + 9 + u64::from(j)), 0.0, 0.5);
                    self.alone("step", at, levelled(step), 0.2 * g, 0.0);
                    for (m, wide) in [(low + 12, 0.0), (low + 19, -0.25), (low + 27, 0.25)] {
                        let stab = Play {
                            mute: Mute::Straight,
                            ..tone(m, 0.22 * beat, 0.4)
                        };
                        self.horn_alone("statue", at, stab, 0.13 * g, wide);
                    }
                }
                // the giant grinds up, and the stones still missing shoot up out of the ground
                let up = laugh::ROW1 - 0.25;
                self.alone("giant", t, grind(up * beat, 90.0, 700.0, seed + 20), 0.05, 0.0);
                let missing = (2 * ROW as i64 - e.i(5)).clamp(0, 2 * ROW as i64) as usize;
                for j in 0..missing {
                    let u = j as f64 / (2 * ROW) as f64;
                    let at = t0 + (laugh::RAISE + 0.5 * u) * beat;
                    let side = if j % 2 == 0 { -0.5 } else { 0.5 };
                    self.alone(
                        "up",
                        at,
                        knock(1500.0 - 600.0 * u, 0.01, seed + 30 + j as u64),
                        0.035,
                        side,
                    );
                }
            }
            "gs_row" => {
                let which = usize::from(e.i(3) != 1);
                let t0 = self.laugh;
                let root = self.root(t0 + laugh::SLAM * beat, ROW_LOW)?;
                let step = ROW_STEP[which] * beat;
                for i in 0..ROW {
                    if which == 0 && i == SILENT {
                        // dark and silent: not even the stone is heard
                        break;
                    }
                    let at = t0 + row_beat(which, i) * beat;
                    let u = i as f64 / (ROW - 1) as f64;
                    let side = if which == 0 { -0.45 + 0.4 * u } else { 0.45 - 0.4 * u };
                    let m = row_note(i, root);
                    let play = if which == 0 {
                        // hard, one by one; the sixth hangs a little, as if the next were coming
                        let long = if i + 1 == SILENT { 1.25 } else { 0.8 };
                        Play {
                            accent: 0.6,
                            ..tone(m, long * step, 0.8)
                        }
                    } else {
                        let end = i + 1 == ROW;
                        Play {
                            accent: if end { 0.8 } else { 0.0 },
                            slur_from: (i > 0 && !end).then(|| f64::from(m + 1)),
                            tie: i + 2 < ROW,
                            ..tone(m, if end { 4.0 * step } else { step }, if end { 1.0 } else { 0.8 })
                        }
                    };
                    let g = if which == 1 && i + 1 == ROW { 0.3 } else { 0.26 };
                    self.horn_alone("row", at, play, g, self.pan);
                    let x = knock(820.0 - 380.0 * u, 0.016, seed + i as u64);
                    self.alone("domino", at, x, 0.07, side);
                }
                if which == 1 {
                    // the arm grinds up, and then there is nothing
                    let at = t0 + (laugh::ROW2 + 1.0) * beat;
                    self.alone("arm", at, grind(0.8 * beat, 70.0, 520.0, seed + 77), 0.09, 0.0);
                }
            }
            // it leans, and holds; the enemy laughs; and across it goes on one long slide
            "gs_rock" => {
                let t0 = self.laugh;
                let secs = 0.42 * beat;
                self.alone("creak", t, creak(secs, 210.0, seed), 0.16, 0.0);
                self.alone("rumble", t, rumble(secs + 0.1, seed + 60), 0.2, 0.0);
                let root = self.root(t0 + laugh::SLAM * beat, ROW_LOW)?;
                // HA HA, a falling third in the enemy's own voice
                let ha = laugh_note(root, self.foe);
                let from = t0 + laugh::GLISS.0 * beat;
                for (j, m) in [ha, ha - 3].into_iter().enumerate() {
                    let at = from + 0.32 * j as f64 * beat;
                    self.cue("ha", at, Out::Alone, Make::Enemy(m, 0.17 * beat, 0.8), 0.2, -self.pan);
                }
                let secs = (laugh::GLISS.1 - laugh::GLISS.0) * beat;
                let bare = Play {
                    technique: Technique::SoftTongue,
                    bend: slide(19.0, 0.12 * secs, 0.8 * secs),
                    swell: Some(Swell {
                        from: 0.35,
                        to: 1.0,
                        over: round_nd(0.9 * secs, 3),
                    }),
                    ..tone(root - 7, secs, 0.8)
                };
                self.horn_alone("gliss", from, bare, 0.22, self.pan);
            }
            // it nods: one tiny creak
            "gs_nod" => self.alone(
                "nod",
                t + 0.08 * beat,
                creak(0.14 * beat + 0.03, 640.0, seed),
                0.035,
                0.0,
            ),
            "gs_slam" => {
                let tq = self.on(t);
                let low = self.root(tq, ROW_LOW)? - 12;
                let hit = e.i(5) > 0;
                self.stone("slam", t, slab(2.4, seed), 1.0);
                self.stone("crack", t, synth::thud(0.5, 620.0, 210.0, seed + 5), 0.25);
                self.stone("rumble", t, rumble(1.6, seed + 6), 0.4);
                self.after(t, 0.08, debris(1.5, 26, seed + 7), 0.22);
                // the pedal, on the effects' bus so that nothing turns it down, with its octave and its fifth over it
                let long = 2.0 * beat;
                for (m, vel, g) in [
                    (low, 1.0, 1.3),
                    (low + 12, 1.0, 0.75),
                    (low + 19, 0.9, if hit { 0.42 } else { 0.25 }),
                ] {
                    let pedal = Play {
                        accent: 1.0,
                        ..tone(m, long, vel)
                    };
                    self.cue("pedal", tq, Out::Fx, Make::Horn(Box::new(pedal)), g, 0.0);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The silences the part cuts into the band, each from when to when, how low it goes and how fast it gets there: all of
/// LAST LAUGH! up to the slam, and the breath between the wreath's dead stop and its clap.
fn silences(mine: &[&Event], beat: f64, t_ko: f64) -> Vec<(f64, f64, f64, f64)> {
    let mut out = Vec::new();
    let mut last = None;
    for e in mine {
        match e.kind.as_str() {
            "gs_laugh" => out.push((e.t, (e.t + laugh::SLAM * beat).min(t_ko), HUSH, HUSH_SECS)),
            "gs_bump" => last = Some(e.t),
            "gs_clap" => {
                if let Some(t) = last.take() {
                    out.push((t + 0.12 * beat, e.t, HOLD, HOLD_SECS));
                }
            }
            _ => {}
        }
    }
    out
}

/// The gain the band has at `t` in a silence (see [`silences`]): down over its own time, back at once at its end.
fn hush_gain(t: f64, (a, z, low, secs): (f64, f64, f64, f64)) -> f64 {
    if t < a || t >= z {
        1.0
    } else {
        1.0 - (1.0 - low) * ((t - a) / secs).min(1.0)
    }
}

/// BASS TROMBONE's part.
#[derive(Clone, Copy, Debug)]
pub struct BassTromboneSound {
    k: usize,
}

impl BassTromboneSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassTromboneSound {
        BassTromboneSound { k }
    }

    /// A little to its own side.
    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// Its events up to the K.O.
    fn mine<'a>(&self, ctx: &'a MusicCtx) -> Vec<&'a Event> {
        ctx.rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(|e| e.who() == Some(self.k))
            .collect()
    }

    /// A note of its horn, played as `play` says. Under Classic the voice has one way to play a note, so the slides are
    /// made on the note itself.
    fn horn(&self, ctx: &MusicCtx, play: &Play) -> Samples {
        let name = &ctx.cfg[self.k].pp;
        let x = ctx.note_played(name, play, round_nd(play.dur + 0.3, 2))?;
        if ctx.engine2_of(name).is_some() {
            return Ok(x.to_vec());
        }
        let x = match play.scoop {
            Some(s) => music::gliss(&x, -s.cents / 100.0, s.at + s.over)?,
            None => x.to_vec(),
        };
        match play.bend {
            Some(b) => music::bend(&x, b.cents / 100.0, b.at, b.at + b.over),
            None => Ok(x),
        }
    }

    /// Every bus but its own falls to near silence through each of its [`silences`], and what sounds alone goes in. (The
    /// enemy's goes silent: heard under the rows, it too would be set by how far under them it is.)
    fn hush(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let quiet = silences(&self.mine(ctx), ctx.show.grid.beat, ctx.show.t_ko);
        if quiet.is_empty() {
            return Ok(());
        }
        let (own, foe) = (self.bus(ctx), ctx.bus_of(&ctx.cfg[1 - self.k].name));
        let names: Vec<String> = mix.bus_names().iter().map(|s| s.to_string()).collect();
        for name in names.iter().filter(|n| **n != own) {
            let b = mix.gives_way(name);
            for &(a, z, low, secs) in &quiet {
                let q = (a, z, if *name == foe { 0.0 } else { low }, secs);
                let (from, to) = ((q.0 * SRF) as usize, ((q.1 * SRF) as usize).min(b.len()));
                for (i, s) in b.iter_mut().enumerate().take(to).skip(from) {
                    let g = hush_gain(i as f64 / SRF, q);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
        self.sounds(ctx, mix, true)
    }

    /// Its sounds in the fight, from the run's events: those that sound [alone](Out::Alone), or all the others.
    fn sounds(&self, ctx: &MusicCtx, mix: &mut Mix, alone: bool) -> Played {
        let plan = Plan {
            harmony: &ctx.harmony,
            foe: ctx.voices[1 - self.k].register(),
            beat: ctx.show.grid.beat,
            t_ko: ctx.show.t_ko,
            pan: self.pan(),
            row: None,
            clapped: false,
            telling: 0,
            sorry: f64::NEG_INFINITY,
            mon: 0.0,
            laugh: 0.0,
            cues: Vec::new(),
        };
        let own = self.bus(ctx);
        // as loud as they were on its own bus: Composed turns that one up far more than Classic does
        let lift = if ctx.written.is_some() { ALONE } else { 1.2 };
        for c in plan.all(&self.mine(ctx))? {
            if (c.out == Out::Alone) != alone {
                continue;
            }
            let x = match c.make {
                Make::Horn(play) => self.horn(ctx, &play),
                Make::Enemy(m, secs, vel) => {
                    let dur = round_nd(secs.max(0.05), 3);
                    let name = &ctx.cfg[1 - self.k].pp;
                    ctx.note(name, f64::from(m), dur, round_nd(dur + 0.2, 2), round_nd(vel, 1))
                        .map(|x| x.to_vec())
                }
                Make::Stone(x) => Ok(x),
            };
            let x = x.map_err(|e| MusicError::new(H, format!("{}: {e}", c.what)))?;
            let (bus, gain) = match c.out {
                Out::Own => (own.as_str(), c.gain),
                Out::Fx => ("fx", c.gain),
                Out::Alone => ("fx", lift * c.gain),
            };
            mix.place(bus, &Sig::Mono(x), c.t, gain, c.pan);
        }
        Ok(())
    }
}

/// Seconds after the hit-stop that its own gravestone shuts on it when it has lost (the picture's: `finale.rs`).
const LID: f64 = 0.95;

impl Sound for BassTromboneSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    fn send(&self) -> f64 {
        0.22
    }

    fn band(&self) -> (f64, f64) {
        (50.0, 1100.0)
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        self.sounds(ctx, mix, false)
    }

    /// It drops into its own grave: three notes down, each sliding into the next, and the slab that shuts it ([`LID`]). The band's
    /// silences are cut in first (every part has played by now).
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        self.hush(ctx, mix)?;
        let (bus, pan, t0) = (self.bus(ctx), self.pan(), ctx.show.t_hs);
        let ch = ctx.harmony.chord_at(t0);
        let r = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
        for (j, m) in [r + 12, r + 7, r].into_iter().enumerate() {
            let play = Play {
                bend: slide(-3.0, 0.1, 0.25),
                ..tone(m, 0.32, 0.8)
            };
            let x = self.horn(ctx, &play)?;
            mix.place(&bus, &Sig::Mono(x), t0 + 0.17 * j as f64, 0.26, pan);
        }
        mix.place("fx", &Sig::Mono(slab(1.2, 41)), t0 + LID, 0.45, pan);
        mix.place("fx", &Sig::Mono(debris(0.5, 10, 43)), t0 + LID + 0.04, 0.12, pan);
        Ok(())
    }

    /// The winner's stinger: one step, and the low root under it; the band's silences are cut in first (every part has
    /// played by now).
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        self.hush(ctx, mix)?;
        let r = ctx.harmony.root_above(ctx.harmony.chord_at(tw), LOW).map_err(bad)?;
        let play = Play {
            accent: 0.6,
            ..tone(r, 6.0 * ctx.show.grid.s16, 0.9)
        };
        mix.place("solo", &Sig::Mono(self.horn(ctx, &play)?), tw, 0.34, 0.0);
        mix.place("fx", &Sig::Mono(slab(1.1, 47)), tw, 0.3, 0.0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value;
    use bf_core::grid::Grid;
    use bf_core::harmony::{chords_for, scale};

    use super::*;

    const LOOP: [&str; 8] = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"];

    /// A fight in D minor at 140, its K.O. at 50 s.
    fn harmony() -> (Harmony, Grid) {
        let g = Grid::new(140.0);
        let s = |x: &[&str]| x.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let chords = chords_for(&s(&["Dm", "A7"]), &s(&LOOP), &s(&["Bb7", "A7"]), g.n_bars);
        let h = Harmony::new(&g, "D", scale("harmonic minor").unwrap(), chords, Some(s(&LOOP)), 2).unwrap();
        (h, g)
    }

    fn event(t: f64, kind: &str, rest: &[Value]) -> Event {
        let mut fields = vec![Value::Int(0)];
        fields.extend_from_slice(rest);
        Event {
            t,
            kind: kind.to_string(),
            fields,
        }
    }

    fn plan_to(t_ko: f64, events: &[Event]) -> Vec<Cue> {
        let (harmony, g) = harmony();
        Plan {
            harmony: &harmony,
            foe: (60, 84),
            beat: g.beat,
            t_ko,
            pan: -0.15,
            row: None,
            clapped: false,
            telling: 0,
            sorry: f64::NEG_INFINITY,
            mon: 0.0,
            laugh: 0.0,
            cues: Vec::new(),
        }
        .all(&events.iter().collect::<Vec<_>>())
        .unwrap()
    }

    fn plan(events: &[Event]) -> Vec<Cue> {
        plan_to(50.0, events)
    }

    /// The horn's notes called `what`: when each starts and what it plays.
    fn notes(cues: &[Cue], what: &str) -> Vec<(f64, i32, f64)> {
        cues.iter()
            .filter(|c| c.what == what)
            .filter_map(|c| match &c.make {
                Make::Horn(p) => Some((c.t, p.midi as i32, p.dur)),
                _ => None,
            })
            .collect()
    }

    fn f(x: f64) -> Value {
        Value::Float(x)
    }
    fn n(x: i64) -> Value {
        Value::Int(x)
    }

    /// TOMBSTONES from its tap at `t` with `n` stones, the big one landing as `how` says.
    fn row_of(t: f64, beats: f64, stones: i64, how: i64) -> Vec<Event> {
        let hit = t + beats * harmony().1.beat;
        let lock = [
            f(0.0),
            f(0.0),
            f(1.0),
            f(0.0),
            n(stones),
            f(1.6),
            f(1.6),
            f(2.0),
            f(t),
            f(hit),
        ];
        let fall = [
            f(0.0),
            f(0.0),
            f(1.0),
            f(0.0),
            f(1.6),
            f(1.6),
            n(how),
            n(3),
            f(0.0),
            f(0.0),
        ];
        vec![
            event(t - 0.2, "gs_lock", &lock),
            event(t, "gs_tap", &[f(0.0), f(0.0)]),
            event(hit, "gs_fall", &fall),
        ]
    }

    #[test]
    fn a_row_walks_down_by_semitones_faster_and_faster_onto_the_chord() {
        let (h, g) = harmony();
        for bar in 2..12 {
            for stones in [5, 6, 7] {
                let t = (f64::from(bar) + 0.5) * g.bar;
                let cues = plan(&row_of(t, 1.5, stones, 1));
                let walk = notes(&cues, "walk");
                assert_eq!(walk.len(), stones as usize - 1, "one note a small stone");
                let tock = notes(&cues, "tock");
                assert_eq!(tock.len(), 1);
                assert!((tock[0].0 - (t + 1.5 * g.beat)).abs() < 1e-9, "on the hit");
                let chord = h.chord_at(tock[0].0);
                assert!(
                    h.chord_pcs(chord).unwrap().contains(&tock[0].1.rem_euclid(12)),
                    "{chord}"
                );
                assert!((LOW..LOW + 12).contains(&tock[0].1));
                let line: Vec<_> = walk.iter().chain(&tock).copied().collect();
                assert!(line.windows(2).all(|w| w[1].1 == w[0].1 - 1), "{line:?}");
                assert!(line[0].0 > t && line.windows(2).all(|w| w[1].0 > w[0].0));
                let gaps: Vec<f64> = line.windows(2).map(|w| w[1].0 - w[0].0).collect();
                let (wait, run) = gaps.split_last().unwrap();
                assert!(run.windows(2).all(|w| w[1] < w[0]), "it speeds up: {gaps:?}");
                assert!(
                    run.iter().all(|r| wait > r),
                    "and the big one thinks about it: {gaps:?}"
                );
                // one player: no note runs into the next
                assert!(line.windows(2).all(|w| w[0].0 + w[0].2 <= w[1].0 + 1e-3));
                // and the tap before it is a soft, muted one
                let tap = cues.iter().find(|c| c.what == "tap").unwrap();
                assert!(matches!(&tap.make, Make::Horn(p) if p.vel < 0.5 && p.mute == Mute::Cup));
            }
        }
    }

    #[test]
    fn a_slab_that_hits_is_louder_than_one_that_shuts_over_nothing() {
        let loudest = |how: i64| {
            let cues = plan(&row_of(10.0, 1.0, 3, how));
            let at = |k: &str| cues.iter().filter(|c| c.what == k).map(|c| c.gain).fold(0.0, f64::max);
            (at("tock"), at("slab").max(at("lid")))
        };
        let (hit, miss, blocked) = (loudest(1), loudest(0), loudest(2));
        assert!(hit.0 > blocked.0 && blocked.0 > miss.0, "{hit:?} {blocked:?} {miss:?}");
        assert!(hit.1 > miss.1);
        // a row that is called off after it stood sinks; one that never stood makes no sound
        let mut off = row_of(10.0, 1.0, 3, 1);
        off.truncate(1);
        off.push(event(10.0, "gs_off", &[]));
        assert!(plan(&off).iter().any(|c| c.what == "sink"));
        assert!(plan(&off[1..]).is_empty());
    }

    /// LAST LAUGH! from `t`, every event on its beat.
    fn laugh_from(t: f64) -> Vec<Event> {
        let b = harmony().1.beat;
        vec![
            event(t, "gs_laugh", &[f(t), f(b), n(5), f(0.0), f(0.0)]),
            event(t + 2.0 * b, "gs_row", &[n(1)]),
            event(t + 4.0 * b, "gs_rock", &[n(1)]),
            event(t + 5.0 * b, "gs_row", &[n(2)]),
            event(t + 7.25 * b, "gs_nod", &[f(0.0), f(0.0)]),
            event(t + 8.0 * b, "gs_slam", &[f(0.0), f(0.0), n(2)]),
        ]
    }

    #[test]
    fn the_seventh_stone_is_silent_until_the_second_row_plays_it() {
        let (h, g) = harmony();
        for bar in 2..12 {
            let (t, b) = (f64::from(bar) * g.bar, g.beat);
            let cues = plan(&laugh_from(t));
            let rows = notes(&cues, "row");
            assert_eq!(rows.len(), 2 * ROW - 1);
            let (first, second) = rows.split_at(SILENT);
            for (i, r) in first.iter().enumerate() {
                assert!((r.0 - (t + row_beat(0, i) * b)).abs() < 1e-9);
            }
            for (i, r) in second.iter().enumerate() {
                assert!((r.0 - (t + row_beat(1, i) * b)).abs() < 1e-9);
            }
            // the same tune, down by semitones, and what the first row lacks is the root of the slam's chord
            assert!(first.iter().zip(second).all(|(a, b)| a.1 == b.1));
            assert!(second.windows(2).all(|w| w[1].1 == w[0].1 - 1));
            let root = second[SILENT].1;
            let ch = h.chord_at(t + 8.0 * b);
            assert_eq!(root.rem_euclid(12), h.chord_pcs(ch).unwrap()[0], "{ch}");
            let pedals = notes(&cues, "pedal");
            assert_eq!(pedals.iter().map(|p| p.1).min(), Some(root - 12));
            assert!(pedals.iter().all(|p| (p.0 - (t + 8.0 * b)).abs() < 1e-9));
            // where it is missing nothing begins, until the giant leans
            let quiet = (t + 3.3 * b, t + 3.99 * b);
            assert!(cues.iter().all(|c| c.t < quiet.0 || c.t > quiet.1), "bar {bar}");
        }
    }

    #[test]
    fn last_laugh_plays_alone_until_the_slam() {
        let (_, g) = harmony();
        let (t, b) = (8.0 * g.bar, g.beat);
        let events = laugh_from(t);
        let cues = plan(&events);
        for c in &cues {
            assert_eq!(c.out == Out::Alone, c.t < t + 7.99 * b, "{} at {}", c.what, c.t);
        }
        assert_eq!(cues.iter().filter(|c| c.what == "step").count(), 4);
        // the enemy laughs in its own voice, in its own register
        let ha: Vec<i32> = cues
            .iter()
            .filter_map(|c| match c.make {
                Make::Enemy(m, ..) => Some(m),
                _ => None,
            })
            .collect();
        assert_eq!(ha.len(), 2);
        assert!(ha.iter().all(|m| (60..=84).contains(m)), "{ha:?}");
        // the band is down for all of it and back on the slam
        let quiet = silences(&events.iter().collect::<Vec<_>>(), b, 50.0);
        assert_eq!(quiet.len(), 1);
        assert_eq!(hush_gain(t - 0.01, quiet[0]), 1.0);
        assert!((hush_gain(t + 4.0 * b, quiet[0]) - HUSH).abs() < 1e-12);
        assert_eq!(hush_gain(t + 8.0 * b, quiet[0]), 1.0);
        // the slam is the biggest stone of the part
        let slam = cues.iter().find(|c| c.what == "slam").unwrap().gain;
        assert!(cues.iter().filter(|c| c.what != "pedal").all(|c| c.gain <= slam));
    }

    #[test]
    fn the_wreath_stops_dead_before_it_claps() {
        let (h, g) = harmony();
        let (t, b) = (6.0 * g.bar, g.beat);
        let mut events = vec![
            event(
                t,
                "gs_wreath",
                &[
                    n(0),
                    f(t + 1.5 * b),
                    f(t + 2.0 * b),
                    f(t + 5.0 * b),
                    f(t + 7.5 * b),
                    f(0.0),
                    f(0.0),
                ],
            ),
            event(t + 1.5 * b, "gs_ring", &[f(0.0), f(0.0), n(0)]),
            event(t + 2.0 * b, "gs_clonk", &[f(0.0), f(0.0), n(1)]),
        ];
        for (i, at) in [0.5, 1.0, 1.4, 1.75, 2.05, 2.3].iter().enumerate() {
            events.push(event(t + (2.0 + at) * b, "gs_bump", &[n(i as i64), f(0.0), f(0.0)]));
        }
        events.push(event(t + 5.0 * b, "gs_clap", &[f(0.0), f(0.0), n(1)]));
        events.push(event(t + 7.5 * b, "gs_wdone", &[]));
        let cues = plan(&events);
        // three voices, and they come to rest on the chord
        let amen = notes(&cues, "amen");
        let rest: Vec<i32> = amen.iter().filter(|a| a.0 + a.2 > t + 1.8 * b).map(|a| a.1).collect();
        let pcs = h.chord_pcs(h.chord_at(t + b)).unwrap();
        assert_eq!(rest.len(), 3);
        assert!(rest.iter().all(|m| pcs.contains(&m.rem_euclid(12))), "{rest:?}");
        // a knock a bump; the wobble and its note end on the last one; then nothing starts until the clap
        assert_eq!(cues.iter().filter(|c| c.what == "bump").count(), 6);
        let stop = t + 4.3 * b;
        let buzz = notes(&cues, "buzz");
        assert!((buzz[0].0 + buzz[0].2 - stop).abs() < 0.01);
        assert!(cues.iter().all(|c| c.t < stop + 1e-6 || c.t > t + 4.99 * b));
        // and the band holds its breath there
        let quiet = silences(&events.iter().collect::<Vec<_>>(), b, 50.0);
        assert_eq!(quiet.len(), 1);
        assert!(quiet[0].0 > stop && (quiet[0].1 - (t + 5.0 * b)).abs() < 1e-9);
        let gain = |k: &str| cues.iter().find(|c| c.what == k).unwrap().gain;
        assert!(gain("clap") > gain("clonk") && gain("clonk") > gain("bump"));
    }

    #[test]
    fn the_tower_is_built_up_and_taken_down_note_by_note() {
        let (h, g) = harmony();
        let (t, b) = (6.0 * g.bar, g.beat);
        let mut events = vec![event(
            t,
            "gs_mon",
            &[n(0), n(5), f(t), f(b), f(0.0), f(0.0), f(0.0), f(0.0), f(1.0)],
        )];
        for (i, beat) in (0..3u32).zip([2.0, 3.0, 4.0]) {
            let at = t + beat * b;
            let dir = if i % 2 == 0 { -1.0 } else { 1.0 };
            events.push(event(
                at,
                "gs_shot",
                &[n(i.into()), f(dir), f(0.0), f(0.0), n(4 - i64::from(i))],
            ));
        }
        events.push(event(t + 6.0 * b, "gs_last", &[f(0.0), f(0.0), f(1.0), f(0.0), n(2)]));
        events.push(event(t + 7.0 * b, "gs_splat", &[f(0.0), f(0.0), f(1.0), f(0.0), n(1)]));
        let cues = plan(&events);
        let rise = notes(&cues, "rise");
        assert_eq!(rise.len(), 5, "a note for every drum");
        assert!(rise.windows(2).all(|w| w[1].1 > w[0].1 && w[1].0 > w[0].0));
        let steps = notes(&cues, "step");
        assert_eq!(steps.len(), 3);
        assert!(steps.windows(2).all(|w| w[1].1 < w[0].1), "{steps:?}");
        let blast = notes(&cues, "blast");
        assert!(blast[0].1 < steps[2].1 && (blast[0].0 - (t + 7.0 * b)).abs() < 1e-9);
        assert_eq!(
            blast[0].1.rem_euclid(12),
            h.chord_pcs(h.chord_at(blast[0].0)).unwrap()[0]
        );
        // the smear sets off before the beat and is up to its pitch on it
        for c in cues.iter().filter(|c| c.what == "smear") {
            let Make::Horn(p) = &c.make else {
                panic!("a smear is a note")
            };
            let s = p.scoop.expect("it slides up");
            assert!(s.cents < 0.0 && (c.t + s.at + s.over - (t + 6.0 * b)).abs() < 0.01);
        }
        // broken off as it rises, the run stops there
        let cut = t + 1.3 * b;
        let cues = plan(&[events[0].clone(), event(cut, "gs_mbreak", &[])]);
        assert!(notes(&cues, "rise").len() < 5 && cues.iter().all(|c| c.t <= cut + 1e-9));
        // and nothing at all starts after a K.O.
        let ko = t + 1.2 * b;
        assert!(plan_to(ko, &events[..1]).iter().all(|c| c.t <= ko + 0.01));
    }

    /// The blow that ends the fight is heard whole, its bits falling after it too.
    #[test]
    fn a_blow_that_is_the_ko_is_heard_whole() {
        let (_, g) = harmony();
        let t = 8.0 * g.bar;
        let end = t + 8.0 * g.beat;
        let cues = plan_to(end, &laugh_from(t));
        let bits = cues.iter().find(|c| c.what == "debris").expect("the slam's debris");
        assert!(bits.t > end && cues.iter().any(|c| c.what == "pedal"));
    }

    /// Whoever the enemy is, it can laugh: its voice holds so short a note, inside what it can sing.
    #[test]
    fn every_enemy_can_laugh() {
        for f in crate::roster() {
            let Some(v) = crate::fighters::voice(&f.name) else {
                continue;
            };
            assert!(v.can_hold(0.05), "{}", f.name);
            let (lo, hi) = v.register();
            for root in ROW_LOW..ROW_LOW + 12 {
                let ha = laugh_note(root, (lo, hi));
                assert!(lo <= ha && ha <= hi, "{}: {ha} in {lo} to {hi}", f.name);
            }
        }
    }

    /// Every stone's sound is there, at its level, and starts and ends without a click.
    #[test]
    fn the_stones_sound_and_do_not_click() {
        let all = [
            ("knock", knock(400.0, 0.03, 5)),
            ("grind", grind(0.6, 200.0, 1500.0, 5)),
            ("debris", debris(0.5, 9, 5)),
            ("slab", slab(1.0, 5)),
            ("big slab", slab(2.4, 5)),
            ("coin", coin(0.97, 5)),
            ("creak", creak(0.2, 210.0, 5)),
            ("rumble", rumble(0.5, 5)),
            ("applause", applause(0.7, 9, 5)),
        ];
        for (name, x) in all {
            assert!(x.iter().all(|v| v.is_finite()), "{name}");
            let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!((peak - 1.0).abs() < 1e-9, "{name}: {peak}");
            assert!(x[0].abs() < 0.03, "{name} starts at {}", x[0]);
            let end = x[x.len() - 24..].iter().fold(0.0f64, |p, v| p.max(v.abs()));
            assert!(end < 0.12, "{name} ends at {end}");
        }
    }

    /// The coin wobbles faster and faster as it lies down, and louder; and it is cut dead.
    #[test]
    fn the_wreath_wobbles_faster_and_faster() {
        let rates: Vec<f64> = (0..=10).map(|i| wobble(f64::from(i) / 10.0)).collect();
        assert!(rates.windows(2).all(|w| w[1] > w[0]));
        assert!(rates[0] < 5.0 && rates[10] > 25.0, "{rates:?}");
        let x = coin(1.0, 3);
        let power = |a: f64, b: f64| -> f64 { x[(a * SRF) as usize..(b * SRF) as usize].iter().map(|v| v * v).sum() };
        assert!(power(0.75, 1.0) > power(0.0, 0.25));
        assert_eq!(x.len(), SRF as usize);
    }
}

//! BASS RECORDER's part: Hot Cross Buns, on the one instrument everybody has been made to play it on, and the tape machine it is
//! named after (`bf_sim::brain::recorder` fights it).
//!
//! PLAYBACK (`br_*`): the tune, *mi re do* from the root of the bar's chord, each note tongued with the recorder's breathy "t"; a *do*
//! whose take lands is held, long and round, over the slam, and a *do* whose take missed cracks up into a squeak, as they do; the
//! third bar's eighths are double-tongued under the slaps. Takes whirr as they are wound and hiss off down the tape.
//!
//! STUCK ON REPEAT (`bl_*`): the reels drop, the belt twangs taut, and the tune sticks, *mi re mi re*, spat "t-k-t-k", each hit
//! rewound with a squeal of tape; then the belt snaps with a crack and the *do* that was waiting comes out.
//!
//! BAD EDIT (`be_*`): two practice snips, and the one that counts cuts a held note dead; the rest of the tune comes back in the wrong
//! order, the splicing tape is torn off the roll and slapped on, and the join jumps on every beat after.
//!
//! GREATEST HITS (`bg_*`): a squeak to end all squeaks, tape squirting out of every hole, a pencil through the hub (THOK), the tune's
//! third bar on a ratchet as it is wound, and *mi, re, do* for the chart, the last in three parts, a consort's.
//!
//! When it wins it blows the spit out (pfft) and plays the last blow back, a note a bar.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::py_max;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Technique, Vibrato};
use bf_sound::voice::engine2::{self};

use super::end::SPIT;
use super::voice::ENGINE2;

/// The name the part's errors carry.
const H: &str = "BASS RECORDER";

/// The lowest *do* of its tune.
const LOW: i32 = 60;

/// Its notes' place on its bus.
const TUNE: f64 = 0.62;

/// How long before the beat a note is tongued: the breath's "t" comes first, the tone speaks on the beat.
const EARLY: f64 = 0.022;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// A small, steady noise from a seed (xorshift), -1 to 1.
struct Noise(u64);

impl Noise {
    fn new(seed: u64) -> Noise {
        Noise(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

/// Tape run past the head too fast: a thin voice chattering, up (winding on) or down (running out), over `secs`.
fn chatter(secs: f64, up: bool, seed: u64) -> Vec<f64> {
    let n = ((secs * SRF) as usize).max(1);
    let mut r = Noise::new(seed);
    // the syllables of whatever is on it, some 24 a second
    let step = (SRF / 24.0) as usize;
    let (mut ph, mut ph2, mut f, mut to, mut loud, mut loud_to) = (0.0, 0.0, 900.0, 900.0, 0.0, 0.8);
    (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            if j % step == 0 {
                let run = if up { u } else { 1.0 - u };
                to = (700.0 + 1900.0 * run) * (1.0 + 0.28 * r.next());
                loud_to = 0.35 + 0.65 * r.next().abs();
            }
            f += (to - f) * 0.004;
            loud += (loud_to - loud) * 0.003;
            ph += f / SRF;
            ph2 += 2.51 * f / SRF;
            let x = dmath::sin(TAU * ph) + 0.45 * dmath::sin(TAU * ph2) + 0.12 * r.next();
            let ends = synth::clip(u * 14.0, 0.0, 1.0) * synth::clip((1.0 - u) * 9.0, 0.0, 1.0);
            0.5 * x * loud * ends
        })
        .collect()
}

/// Tape crumpling or being torn off its roll: a crackle, `rate` a second at first and `rate2` at the end, over `secs`.
fn crackle(secs: f64, rate: f64, rate2: f64, lo: f64, seed: u64) -> Vec<f64> {
    let n = ((secs * SRF) as usize).max(1);
    let mut r = Noise::new(seed);
    let mut env = 0.0;
    let x: Vec<f64> = (0..n)
        .map(|j| {
            let u = j as f64 / n as f64;
            if r.next().abs() < (rate + (rate2 - rate) * u) / SRF {
                env = 0.4 + 0.6 * r.next().abs();
            }
            env *= 0.9965;
            r.next() * env
        })
        .collect();
    synth::hp(&x, lo, 2)
}

/// A pencil through a plastic hub, a wooden thing hitting another: a knock with a short woody ring at `f`.
fn knock(f: f64, secs: f64, seed: u64) -> Vec<f64> {
    let n = ((secs * SRF) as usize).max(1);
    let mut r = Noise::new(seed);
    (0..n)
        .map(|j| {
            let t = j as f64 / SRF;
            let ring = dmath::sin(TAU * f * t) * dmath::exp(-t * 34.0)
                + 0.55 * dmath::sin(TAU * f * 2.42 * t) * dmath::exp(-t * 52.0)
                + 0.3 * dmath::sin(TAU * f * 4.1 * t) * dmath::exp(-t * 80.0);
            0.6 * ring + 0.5 * r.next() * dmath::exp(-t * 260.0)
        })
        .collect()
}

/// A pair of shears closing: the blades' ring sliding up as they cross, and the clack where they meet.
fn snip(big: bool, seed: u64) -> Vec<f64> {
    let (secs, shut) = if big { (0.75, 0.085) } else { (0.22, 0.05) };
    let n = (secs * SRF) as usize;
    let mut r = Noise::new(seed);
    let tones = [2310.0, 3480.0, 5270.0, 7130.0];
    let mut ph = [0.0f64; 4];
    let x: Vec<f64> = (0..n)
        .map(|j| {
            let t = j as f64 / SRF;
            let slide = 0.82 + 0.18 * (t / shut).min(1.0);
            let ring: f64 = tones
                .iter()
                .zip(&mut ph)
                .enumerate()
                .map(|(i, (f, p))| {
                    *p += f * slide / SRF;
                    let die = if big {
                        7.0 + 4.0 * i as f64
                    } else {
                        26.0 + 8.0 * i as f64
                    };
                    let on = if t < shut {
                        0.35 * t / shut
                    } else {
                        dmath::exp(-(t - shut) * die)
                    };
                    dmath::sin(TAU * *p) * on / (1.0 + 0.5 * i as f64)
                })
                .sum();
            let rub = if t < shut { 0.5 * r.next() * t / shut } else { 0.0 };
            let clack = if t >= shut {
                r.next() * dmath::exp(-(t - shut) * 170.0)
            } else {
                0.0
            };
            0.34 * ring + 0.4 * rub + 0.7 * clack
        })
        .collect();
    synth::hp(&x, 900.0, 2)
}

/// A stretched band let go or pulled tight: a plucked twang whose pitch settles from `f0` to `f1`.
fn twang(f0: f64, f1: f64, secs: f64) -> Vec<f64> {
    let n = ((secs * SRF) as usize).max(1);
    let mut ph = 0.0;
    (0..n)
        .map(|j| {
            let t = j as f64 / SRF;
            let f = f1 + (f0 - f1) * dmath::exp(-t * 16.0);
            ph += f / SRF;
            let buzz = dmath::sin(TAU * ph) + 0.5 * dmath::sin(2.0 * TAU * ph) + 0.3 * dmath::sin(3.0 * TAU * ph);
            0.5 * buzz * dmath::exp(-t * 9.0) * synth::clip(t * 900.0, 0.0, 1.0)
        })
        .collect()
}

/// BASS RECORDER's part.
#[derive(Clone, Copy, Debug)]
pub struct BassRecorderSound {
    k: usize,
}

impl BassRecorderSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassRecorderSound {
        BassRecorderSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// *Do, re, mi* over the chord at `t`.
    fn sol(&self, ctx: &MusicCtx, t: f64) -> Result<[i32; 3], MusicError> {
        let ch = ctx.harmony.chord_at(t);
        let r = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
        let up = ctx.harmony.scale_notes(r, r + 5, Some(ch)).map_err(bad)?;
        let at = |i: usize, or: i32| up.get(i).copied().unwrap_or(or);
        Ok([r, at(1, r + 2), at(2, r + 4)])
    }

    /// A note of it at `t` (on the grid), `gain` of its usual.
    fn blow(&self, ctx: &MusicCtx, mix: &mut Mix, play: &Play, t: f64, gain: f64, pan: f64) {
        let x = engine2::play(&ENGINE2, play, 0.0, seed_at(t));
        mix.place(&self.bus(ctx), &Sig::Mono(x), py_max(0.0, t - EARLY), TUNE * gain, pan);
    }

    /// The squeak a missed *do* cracks into: the low note jumps to a high one of the tube's, and slides off it.
    fn squeak(&self, ctx: &MusicCtx, mix: &mut Mix, m: i32, t: f64, gain: f64, long: f64) {
        let low = Play {
            mute: Mute::Choked,
            ..Play::plain(f64::from(m), 0.05, 0.9)
        };
        self.blow(ctx, mix, &low, t, gain, self.pan());
        let high = Play {
            technique: Technique::Harmonic(5),
            accent: 1.0,
            scoop: Some(Bend {
                cents: -500.0,
                at: 0.0,
                over: 0.035,
            }),
            bend: Some(Bend {
                cents: -260.0,
                at: 0.55 * long,
                over: 0.45 * long,
            }),
            ..Play::plain(f64::from(m + 28), long, 1.0)
        };
        self.blow(ctx, mix, &high, t + 0.045, 0.8 * gain, self.pan());
    }

    fn fx(&self, mix: &mut Mix, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        mix.place("fx", &Sig::Mono(x), py_max(0.0, t), 1.3 * gain, pan);
    }

    /// The same for a special move, which stands over the band.
    fn big(&self, mix: &mut Mix, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        self.fx(mix, x, t, 1.7 * gain, pan);
    }

    /// The tune and the takes.
    fn playback(&self, ctx: &MusicCtx, mix: &mut Mix, e: &Event) -> Played {
        let (t, pan, seed) = (e.t, self.pan(), seed_at(e.t));
        let beat = ctx.show.grid.beat;
        match e.kind.as_str() {
            "br_note" => {
                let (b, half, degree, what) = (e.i(3), e.i(4), e.i(5).clamp(0, 2) as usize, e.i(6));
                let due = e.f(7);
                let tq = ctx.q16(due);
                // (the bar's own chord holds the tune together)
                let bar = due - ((b % 4) as f64 + 0.5 * half as f64) * beat;
                let m = self.sol(ctx, bar + 0.02)?[degree];
                let third = b / 4 == 2;
                if what == 2 {
                    self.squeak(ctx, mix, m, tq, 0.62, 0.17);
                    return Ok(());
                }
                let play = if third {
                    // one a penny, two a penny: t-k-t-k
                    Play {
                        technique: if half == 1 {
                            Technique::BackTongue
                        } else {
                            Technique::Normal
                        },
                        accent: if b % 2 == 0 && half == 0 { 0.6 } else { 0.0 },
                        ..Play::plain(f64::from(m), 0.36 * beat, 0.72)
                    }
                } else if degree == 0 {
                    let last = b >= 12;
                    Play {
                        accent: 0.8,
                        vibrato: Some(Vibrato {
                            cents: if last { 9.0 } else { 6.0 },
                            hz: 4.8,
                            wait: 0.25,
                        }),
                        ..Play::plain(f64::from(m), if last { 1.9 } else { 1.6 } * beat, 0.92)
                    }
                } else {
                    Play {
                        accent: 0.45,
                        ..Play::plain(f64::from(m), 0.80 * beat, 0.8)
                    }
                };
                self.blow(ctx, mix, &play, tq, if third { 0.85 } else { 1.0 }, pan);
            }
            // the REC button, and the tape reeled in when a special takes over
            "br_tape" => {
                if e.i(3) == 0 {
                    self.fx(mix, chatter(0.22, false, seed), t, 0.028, pan);
                } else {
                    self.fx(mix, knock(620.0, 0.08, seed), t, 0.05, pan);
                }
            }
            // a take is wound: the spool whirrs up
            "br_wind" => {
                let secs = (e.f(5) - t).clamp(0.12, 0.42);
                self.fx(mix, chatter(secs, true, seed), t, 0.016 + 0.012 * e.f(4), pan);
            }
            // it sets off down the tape
            "br_go" => {
                let x = synth::whoosh(0.26, 900.0, 4200.0, true, seed);
                self.fx(mix, x, t, 0.035, pan);
            }
            // it slams into its owner
            "br_hit" => {
                let (size, job) = (e.f(8), e.i(9));
                let side = 0.25 * (e.f(4) - e.f(5));
                let side = side.clamp(-0.6, 0.6);
                if job == 4 {
                    // a slap
                    self.fx(mix, knock(420.0, 0.09, seed), t, 0.12, side);
                    self.fx(mix, crackle(0.08, 900.0, 200.0, 2600.0, seed), t, 0.05, side);
                } else {
                    let g = 0.45 + 0.65 * size;
                    let low = 170.0 - 55.0 * size;
                    self.fx(
                        mix,
                        synth::thud(0.12 + 0.24 * size, low, 0.36 * low, seed),
                        t,
                        0.20 * g,
                        side,
                    );
                    self.fx(mix, knock(300.0, 0.12, seed + 1), t, 0.10 * g, side);
                    // it bursts into curls of tape
                    self.fx(
                        mix,
                        crackle(0.30 + 0.2 * size, 700.0, 60.0, 2200.0, seed),
                        t + 0.01,
                        0.075 * g,
                        side,
                    );
                    if job == 3 || e.i(10) != 0 {
                        self.fx(mix, synth::crash(0.6), t, 0.045, side);
                    }
                }
            }
            // a take that missed flies on, and comes apart
            "br_burst" if e.i(8) == 1 => {
                self.fx(mix, crackle(0.22, 420.0, 60.0, 2600.0, seed), t, 0.035, pan);
            }
            _ => {}
        }
        Ok(())
    }

    /// STUCK ON REPEAT.
    fn stuck(&self, ctx: &MusicCtx, mix: &mut Mix, e: &Event, over: f64) -> Played {
        let (t, pan, seed) = (e.t, self.pan(), seed_at(e.t));
        let beat = ctx.show.grid.beat;
        match e.kind.as_str() {
            // the two reels drop, a heavy one and another, and start to turn
            "bl_start" => {
                for (j, side) in [(0.0, -0.5), (1.0, 0.5)] {
                    let at = t + 0.22 + 0.10 * j;
                    self.big(
                        mix,
                        synth::thud(0.26, 120.0 - 15.0 * j, 45.0, seed + j as u64),
                        at,
                        0.20,
                        side,
                    );
                    self.big(mix, knock(240.0, 0.12, seed + 3 + j as u64), at, 0.08, side);
                }
                self.big(mix, chatter(0.8 * beat, true, seed), t + 0.5, 0.022, 0.0);
            }
            // the belt pulls taut under it
            "bl_belt" => {
                self.big(mix, twang(210.0, 132.0, 0.4), t, 0.10, 0.0);
            }
            // the tune sticks: mi, re, mi, re; the tape squeals back to the start of it
            "bl_hit" => {
                let i = e.i(3);
                let tq = ctx.q16(t);
                let m = self.sol(ctx, tq)?[if i % 2 == 0 { 2 } else { 1 }];
                let play = Play {
                    technique: if i % 2 == 0 {
                        Technique::Normal
                    } else {
                        Technique::BackTongue
                    },
                    accent: 1.0,
                    // cut off by the rewind
                    mute: Mute::Choked,
                    ..Play::plain(f64::from(m), 0.40 * beat, 0.86 + 0.03 * i as f64)
                };
                self.blow(ctx, mix, &play, tq, 1.35, pan);
                let spit = Play {
                    technique: Technique::Sputato,
                    accent: 1.0,
                    ..Play::plain(f64::from(m), 0.05, 1.0)
                };
                self.blow(ctx, mix, &spit, tq + 0.004, 0.7, pan);
                let up = 1.0 + 0.10 * i as f64;
                self.big(mix, synth::thud(0.18, 150.0 * up, 58.0 * up, seed), t, 0.17, 0.1);
                self.big(mix, knock(330.0 * up, 0.1, seed), t, 0.09, 0.1);
                self.big(mix, chatter(0.30 * beat, false, seed), t + 0.46 * beat, 0.055, 0.0);
            }
            // SNAP: the belt goes, everything it held back comes out at once, and the do with it
            "bl_snap" => {
                self.big(mix, twang(520.0, 70.0, 0.5), t, 0.14, 0.2);
                self.big(mix, synth::hat(0.05, false), t, 0.14, 0.2);
                let g = if e.i(7) != 0 { 1.0 } else { 0.5 };
                self.big(mix, synth::thud(0.55, 105.0, 32.0, seed), t, 0.34 * g, 0.2);
                self.big(mix, synth::crash(0.9), t, 0.075 * g, 0.2);
                self.big(mix, crackle(0.7, 900.0, 60.0, 2000.0, seed), t, 0.10, 0.2);
                self.big(mix, chatter(0.6, false, seed), t + 0.12, 0.03, -0.3);
                let tq = ctx.q16(t);
                let m = self.sol(ctx, tq + 0.02)?[0];
                let play = Play {
                    accent: 1.0,
                    ..Play::plain(f64::from(m), over, 1.0)
                };
                self.blow(ctx, mix, &play, tq, 1.35, pan);
                let under = Play::plain(f64::from(m - 5), over, 0.8);
                self.blow(ctx, mix, &under, tq, 0.7, -pan);
            }
            "bl_break" => self.big(mix, chatter(0.3, false, seed), t, 0.04, pan),
            _ => {}
        }
        Ok(())
    }

    /// BAD EDIT.
    fn edit(&self, ctx: &MusicCtx, mix: &mut Mix, e: &Event, cut: Option<f64>) -> Played {
        let (t, pan, seed) = (e.t, self.pan(), seed_at(e.t));
        let beat = ctx.show.grid.beat;
        match e.kind.as_str() {
            // the line is dashed on, two practice snips, and a note that will never end
            "be_start" => {
                for j in 0..8u32 {
                    let at = t + (0.15 + 0.1 * f64::from(j)) * beat;
                    let x = synth::whoosh(0.05, 2600.0, 5200.0, j % 2 == 0, seed + u64::from(j));
                    self.big(mix, x, at, 0.03, 0.0);
                }
                let snips = [0.95, 1.30];
                for (j, b) in snips.into_iter().enumerate() {
                    let at = t + b * beat - 0.05;
                    if cut.is_none_or(|c| at < c) {
                        self.big(mix, snip(false, seed + j as u64), at, 0.085, 0.1);
                    }
                }
                let tq = ctx.q16(t + beat);
                let long = cut.unwrap_or(t + 2.0 * beat) - tq;
                if long > 0.08 {
                    let m = self.sol(ctx, tq)?[2];
                    let play = Play {
                        mute: Mute::Choked,
                        ..Play::plain(f64::from(m), long, 0.85)
                    };
                    self.blow(ctx, mix, &play, tq, 1.2, pan);
                }
            }
            // SNIP!
            "be_snip" => {
                self.big(mix, snip(true, seed), t - 0.085, 0.20, 0.1);
                self.big(mix, synth::thud(0.2, 190.0, 80.0, seed), t, 0.10, 0.1);
            }
            // the halves bonk: two blocks of wood, and the tune in the wrong order (do, then mi)
            "be_bonk" => {
                let i = e.i(3);
                self.big(mix, knock(if i == 0 { 410.0 } else { 350.0 }, 0.22, seed), t, 0.21, 0.1);
                self.big(mix, synth::thud(0.14, 180.0, 90.0, seed), t, 0.13, 0.1);
                let tq = ctx.q16(t);
                let m = self.sol(ctx, tq)?[if i == 0 { 0 } else { 2 }];
                let play = Play {
                    accent: 0.8,
                    bend: Some(Bend {
                        cents: -60.0,
                        at: 0.12,
                        over: 0.2,
                    }),
                    ..Play::plain(f64::from(m), 0.7 * beat, 0.85)
                };
                self.blow(ctx, mix, &play, tq, 1.35, pan);
                // (the tape is torn off its roll just before it goes on)
                if i == 1 {
                    self.big(
                        mix,
                        crackle(0.75 * beat, 260.0, 1500.0, 1500.0, seed + 5),
                        t + 0.62 * beat,
                        0.11,
                        0.0,
                    );
                }
            }
            // slapped on: FIXED IT!
            "be_tape" => {
                self.big(mix, knock(230.0, 0.14, seed), t, 0.20, 0.1);
                self.big(mix, synth::thud(0.40, 125.0, 40.0, seed), t, 0.28, 0.1);
                self.big(mix, synth::snare(0.10), t, 0.10, 0.1);
                self.big(mix, crackle(0.12, 1400.0, 300.0, 1800.0, seed), t, 0.09, 0.1);
                let tq = ctx.q16(t);
                // re, which jumps in the middle where the join is
                let sol = self.sol(ctx, tq + 0.02)?;
                let a = Play {
                    accent: 0.6,
                    mute: Mute::Choked,
                    ..Play::plain(f64::from(sol[1]), 0.36 * beat, 0.9)
                };
                self.blow(ctx, mix, &a, tq, 1.35, pan);
                let b = Play {
                    accent: 0.3,
                    ..Play::plain(f64::from(sol[0]), 0.5 * beat, 0.9)
                };
                self.blow(ctx, mix, &b, tq + 0.39 * beat, 1.35, pan);
            }
            // the join goes past the head: everything jumps
            "be_skip" => {
                self.big(mix, chatter(0.09, false, seed), t, 0.06, 0.1);
                self.big(mix, knock(700.0, 0.05, seed), t, 0.06, 0.1);
            }
            "be_break" => self.big(mix, chatter(0.3, false, seed), t, 0.04, pan),
            _ => {}
        }
        Ok(())
    }

    /// GREATEST HITS.
    fn hits(&self, ctx: &MusicCtx, mix: &mut Mix, e: &Event) -> Played {
        let (t, pan, seed) = (e.t, self.pan(), seed_at(e.t));
        let beat = ctx.show.grid.beat;
        match e.kind.as_str() {
            // the last squeak: the tube gives up all its high notes at once
            "bg_start" => {
                let tq = ctx.q16(t);
                let m = self.sol(ctx, tq)?[0];
                self.squeak(ctx, mix, m, tq, 0.85, 0.75 * beat);
                self.big(mix, twang(300.0, 900.0, 0.3), t + 0.6 * beat, 0.03, pan);
            }
            // tape squirts out of every hole
            "bg_burst" => {
                for j in 0..3u32 {
                    let x = synth::whoosh(0.38, 500.0, 3800.0, true, seed + u64::from(j));
                    self.big(
                        mix,
                        x,
                        t + 0.16 * f64::from(j) * beat,
                        0.085,
                        pan * (1.0 - f64::from(j)),
                    );
                }
                self.big(mix, crackle(1.6 * beat, 250.0, 500.0, 1700.0, seed), t, 0.05, 0.0);
            }
            // round and round it goes, faster
            "bg_wrap" => {
                for j in 0..6u32 {
                    let at = t + beat * dmath::pow(f64::from(j) / 6.0, 0.72);
                    let x = synth::whoosh(
                        0.13,
                        700.0 + 180.0 * f64::from(j),
                        2400.0,
                        j % 2 == 0,
                        seed + u64::from(j),
                    );
                    self.big(mix, x, at, 0.06, if j % 2 == 0 { -0.3 } else { 0.3 });
                }
                // the pencil on its way down
                self.big(
                    mix,
                    synth::whoosh(0.30, 2600.0, 500.0, false, seed + 9),
                    t + beat - 0.30,
                    0.07,
                    0.0,
                );
            }
            // THOK
            "bg_pencil" => {
                self.big(mix, knock(290.0, 0.32, seed), t, 0.30, 0.0);
                self.big(mix, knock(760.0, 0.12, seed + 1), t, 0.12, 0.0);
                self.big(mix, synth::thud(0.34, 125.0, 42.0, seed), t, 0.26, 0.0);
            }
            // wound up tight: one a penny, two a penny, a click of the hub on each
            "bg_turn" => {
                let i = e.i(3).clamp(0, 7);
                let tq = ctx.q16(t);
                let m = self.sol(ctx, tq - 0.5 * i as f64 * beat + 0.02)?[usize::from(i >= 4)];
                let play = Play {
                    technique: if i % 2 == 0 {
                        Technique::Normal
                    } else {
                        Technique::BackTongue
                    },
                    accent: 0.3 + 0.08 * i as f64,
                    ..Play::plain(f64::from(m), 0.34 * beat, 0.62 + 0.045 * i as f64)
                };
                self.blow(ctx, mix, &play, tq, 1.5, pan);
                for j in 0..3u32 {
                    let x = knock(900.0 + 45.0 * i as f64, 0.035, seed + u64::from(j));
                    self.big(mix, x, t + 0.055 * f64::from(j), 0.075, 0.1);
                }
                self.big(
                    mix,
                    twang(110.0 + 9.0 * i as f64, 100.0 + 9.0 * i as f64, 0.2),
                    t,
                    0.05,
                    0.0,
                );
            }
            // the chart, from the third to the first: mi, re, do
            "bg_hit" => {
                let nth = e.i(3).clamp(1, 3);
                let g = [1.0, 0.78, 0.64][nth as usize - 1];
                let hurt = if e.i(9) != 0 { 1.0 } else { 0.55 };
                self.big(
                    mix,
                    synth::thud(0.22 + 0.4 * (g - 0.5), 140.0, 38.0, seed),
                    t,
                    0.34 * g * hurt,
                    0.0,
                );
                self.big(mix, knock(280.0, 0.14, seed), t, 0.12 * g, 0.0);
                self.big(mix, crackle(0.5, 800.0, 60.0, 2000.0, seed), t, 0.09 * g, 0.0);
                if nth == 1 {
                    self.big(mix, synth::crash(1.4), t, 0.10 * hurt, 0.0);
                }
                let tq = ctx.q16(t);
                let sol = self.sol(ctx, tq + 0.02)?;
                let m = sol[nth as usize - 1];
                let play = Play {
                    accent: 1.0,
                    ..Play::plain(f64::from(m), if nth == 1 { 2.0 } else { 0.8 } * beat, 1.0)
                };
                self.blow(ctx, mix, &play, tq, 1.4, pan);
                if nth == 1 {
                    // the consort: the chord's tones above and under it, on two more recorders
                    let ch = ctx.harmony.chord_at(tq + 0.02);
                    let up = ctx.harmony.chord_tones(m + 1, m + 11, ch).map_err(bad)?;
                    for (j, n) in up.into_iter().take(2).enumerate() {
                        let play = Play {
                            accent: 0.5,
                            ..Play::plain(f64::from(n), 2.0 * beat, 0.8)
                        };
                        self.blow(ctx, mix, &play, tq + 0.012 * (j + 1) as f64, 0.8, [-0.5, 0.5][j]);
                    }
                }
            }
            // the ribbons whip off it
            "bg_yank" => {
                self.big(mix, synth::whoosh(0.35, 600.0, 5200.0, true, seed), t, 0.10, 0.0);
                self.big(mix, twang(640.0, 90.0, 0.45), t + 0.02, 0.09, 0.0);
            }
            "bg_break" => self.big(mix, chatter(0.4, false, seed), t, 0.04, pan),
            _ => {}
        }
        Ok(())
    }
}

impl Sound for BassRecorderSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    fn send(&self) -> f64 {
        0.30
    }

    fn band(&self) -> (f64, f64) {
        (170.0, 3200.0)
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let t_ko = ctx.show.t_ko;
        let mine: Vec<_> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k))
            .collect();
        for (i, e) in mine.iter().enumerate() {
            match e.kind.get(..3) {
                Some("br_") => self.playback(ctx, mix, e)?,
                Some("bl_") => {
                    // the do rings until the tune starts again
                    let beat = ctx.show.grid.beat;
                    self.stuck(ctx, mix, e, 1.8 * beat)?;
                }
                Some("be_") => {
                    let cut = mine[i..]
                        .iter()
                        .find(|n| matches!(n.kind.as_str(), "be_snip" | "be_break"))
                        .map(|n| n.t);
                    self.edit(ctx, mix, e, cut)?;
                }
                Some("bg_") => self.hits(ctx, mix, e)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// Its reel rolls away with a last flap of tape, and the tune runs down with it.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t_hs = ctx.show.t_hs;
        let sol = self.sol(ctx, t_hs)?;
        for (j, (&m, down)) in [&sol[2], &sol[1], &sol[0]]
            .into_iter()
            .zip([-40.0, -90.0, -900.0])
            .enumerate()
        {
            let secs = if j == 2 { 0.9 } else { 0.24 };
            let play = Play {
                bend: Some(Bend {
                    cents: down,
                    at: 0.05,
                    over: secs - 0.06,
                }),
                ..Play::plain(f64::from(m), secs, 0.75 - 0.08 * j as f64)
            };
            self.blow(ctx, mix, &play, t_hs + 0.1 + 0.27 * j as f64, 0.9, self.pan());
        }
        let mut t = t_hs + 0.25;
        // the reel's edge ticking round, slower and slower, till it lies down
        let mut gap = 0.07;
        while gap < 0.32 {
            self.fx(mix, knock(520.0, 0.05, seed_at(t)), t, 0.05, self.pan());
            t += gap;
            gap *= 1.17;
        }
        self.fx(mix, crackle(0.8, 300.0, 40.0, 2300.0, 77), t_hs, 0.06, self.pan());
        Ok(())
    }

    /// It won: pfft.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, _tw: f64) -> Played {
        let t = ctx.show.t_hs + SPIT;
        let x = synth::whoosh(0.20, 5200.0, 1400.0, false, 41);
        self.fx(mix, x, t, 0.12, self.pan());
        for j in 0..3u32 {
            let at = t + 0.50 + 0.07 * f64::from(j);
            self.fx(
                mix,
                knock(1500.0 + 260.0 * f64::from(j), 0.03, 5 + u64::from(j)),
                at,
                0.025,
                self.pan(),
            );
        }
        Ok(())
    }

    /// It plays the K.O. back, a bar each: the take runs, it hits (*mi*, *re*, *do*), the tape squeals back.
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        let beat = ctx.show.grid.beat;
        let end = ctx.show.grid.dur;
        let mut bar = 0u32;
        loop {
            let at = t0 + 4.0 * f64::from(bar) * beat;
            if at + 4.0 * beat > end {
                break;
            }
            let seed = seed_at(at);
            let hit = at + 2.0 * beat;
            self.fx(
                mix,
                synth::whoosh(0.3, 900.0, 4200.0, true, seed),
                hit - 0.34,
                0.03,
                0.0,
            );
            self.fx(mix, synth::thud(0.2, 130.0, 50.0, seed), hit, 0.12, 0.0);
            self.fx(mix, crackle(0.35, 700.0, 60.0, 2200.0, seed), hit, 0.045, 0.0);
            self.fx(mix, chatter(0.9 * beat, false, seed), at + 2.95 * beat, 0.03, 0.0);
            let sol = self.sol(ctx, at + 0.02)?;
            let nth = (bar % 3) as usize;
            let play = Play {
                accent: 0.7,
                ..Play::plain(f64::from(sol[2 - nth]), if nth == 2 { 1.6 } else { 0.8 } * beat, 0.85)
            };
            self.blow(ctx, mix, &play, hit, 0.8, self.pan());
            bar += 1;
        }
        Ok(())
    }
}

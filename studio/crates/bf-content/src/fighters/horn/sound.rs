//! HORN's part in the score: the `Sound` class of `projects/ballfight/kit/fighters/horn.py` (#34 v5's `audio.py`,
//! the horn's part only).
//!
//! Every call is a round, mellow horn note of its line (one a beat; thinned when it is hurt); every echo repeats the
//! call it trails, quieter and darker each time, panned toward its ghost; a landed blast is a brighter stab up the
//! chord with a soft thud; the leader gets a horn a sixth below; a new ghost is a copper chime. STOPPED HORN is the
//! buzzing stopped tone (the fight file's `HORN THEME` line if given, else its own line), HORN RIP rips up the
//! harmonic series of the bar's root, FINAL FLICK a horn fanfare over a spring "boing", a slide whistle and a
//! whoosh, then a snap (and on a hit a heavy thud and the bed's heavy hit); flung into the ropes, the heavy one
//! again. The heavy hit is the bed's `trailer_hit` when the bed has one, else its `boom`. The title blast is a
//! hunting call in fifths, the count-in two horns on the A chord; it falls apart as a falling wail over clattering
//! tubing; the stinger, the solo, the reassembly run up the tonic.
//!
//! Its voice draws no noise; the part's own noise (the snap, the slide whistle, the boing, the stopped tone's buzz)
//! comes from generators of its own seeds, as in Python.

use bf_core::dmath;
use bf_core::harmony::HarmonyError;
use bf_core::py::{imod_py, round_half_even, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{
    CLANK_DECAYS, CLANK_DUR, ColourArgs, MusicCtx, MusicError, Samples, clank, event_int, event_is_str, event_number,
    gliss, noise_seed, vibrato,
};
use bf_sound::synth::{self, FILTER_O, THUD_SEED, WHOOSH_SEED, clip};
use bf_sound::traits::{Bed, BedHook, Played, Sound};
use bf_sound::voice::engine2::play::{Mute, Play};

use crate::fighters::shared::hash::h01;

use crate::fighters::shared::keyed::on_scale;

/// The name the part's errors carry.
const H: &str = "HORN";

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A rest where the part needs a note (Python would pass `None` on and raise).
fn rest(what: &str, t: f64) -> MusicError {
    MusicError::new(H, format!("{what} at {t:.3} s is a rest: the horn needs a note there"))
}

/// `snap(A, SR, seed)`: a finger snap, the glove's flick: a dry click with a little low body.
pub fn snap(seed: u64) -> Vec<f64> {
    // n = int(0.06 * SR)
    let n = (0.06 * SRF) as usize;
    let t = synth::tt(n);
    let x = synth::bp(&synth::noise(seed, n), 900.0, 4500.0, FILTER_O);
    (0..n)
        .map(|i| {
            let click = x[i] * dmath::exp(-t[i] / 0.008);
            click + 0.5 * dmath::sin(2.0 * dmath::PI * 180.0 * t[i]) * dmath::exp(-t[i] / 0.015)
        })
        .collect()
}

/// `np.cumsum(f)`: the running sum, in order.
fn cumsum(f: &[f64]) -> Vec<f64> {
    let mut s = 0.0;
    f.iter()
        .map(|&v| {
            s += v;
            s
        })
        .collect()
}

/// `slide_whistle(A, SR, dur, f0=520.0, f1=2100.0)`: FINAL FLICK's wind-up, a slide whistle rising over the beat.
///
/// # Errors
/// Where Python raises: `dur` is not a number of samples.
pub fn slide_whistle(dur: f64) -> Samples {
    let (f0, f1) = (520.0, 2100.0);
    let n = samples("slide_whistle", dur)?;
    let t = synth::tt(n);
    // f = f0 * (f1 / f0) ** (t / dur) * (1 + 0.012 * np.sin(2 * np.pi * 6 * t))
    let f: Vec<f64> = t
        .iter()
        .map(|&t| f0 * dmath::pow(f1 / f0, t / dur) * (1.0 + 0.012 * dmath::sin(2.0 * dmath::PI * 6.0 * t)))
        .collect();
    let ph = cumsum(&f);
    let air = synth::bp(&synth::noise(5, n), 1500.0, 6000.0, FILTER_O);
    Ok((0..n)
        .map(|i| {
            let x = dmath::sin(2.0 * dmath::PI * ph[i] / SRF) + 0.15 * air[i];
            x * clip(t[i] / 0.04, 0.0, 1.0) * clip((dur - t[i]) / 0.02, 0.0, 1.0)
        })
        .collect())
}

/// `boing(A, SR, seed, f0=190.0, dur=0.45)`: a spring, the glove bursting out of the bell (a wobbling, falling
/// twang).
pub fn boing(seed: u64) -> Vec<f64> {
    let (f0, dur) = (190.0, 0.45);
    let n = (dur * SRF) as usize;
    let t = synth::tt(n);
    // f = f0 * (1 + 0.35 * np.exp(-t / 0.12) * np.sin(2 * np.pi * 18 * t)) * (1 - 0.25 * t / dur)
    let f: Vec<f64> = t
        .iter()
        .map(|&t| {
            f0 * (1.0 + 0.35 * dmath::exp(-t / 0.12) * dmath::sin(2.0 * dmath::PI * 18.0 * t)) * (1.0 - 0.25 * t / dur)
        })
        .collect();
    let f2: Vec<f64> = f.iter().map(|&v| v * 2.01).collect();
    let (ph, ph2) = (cumsum(&f), cumsum(&f2));
    let zing = synth::bp(&synth::noise(seed, n), 2000.0, 7000.0, FILTER_O);
    (0..n)
        .map(|i| {
            let x = dmath::sin(2.0 * dmath::PI * ph[i] / SRF) + 0.3 * dmath::sin(2.0 * dmath::PI * ph2[i] / SRF);
            x * dmath::exp(-t[i] / 0.16) + 0.25 * zing[i] * dmath::exp(-t[i] / 0.01)
        })
        .collect()
}

/// `stopped(A, x)`: stopped horn, the hand closes the bell: thin, buzzing, brassy (cuivre).
pub fn stopped(x: &[f64]) -> Vec<f64> {
    let y = synth::hp(x, 500.0, FILTER_O);
    // np.abs(y).max() + 1e-9
    let top = y
        .iter()
        .fold(f64::NEG_INFINITY, |m, v| if v.abs() > m { v.abs() } else { m })
        + 1e-9;
    let y: Vec<f64> = y.iter().map(|&v| dmath::np_tanh(3.5 * v / top) * 0.5).collect();
    let band = synth::bp(&y, 1800.0, 4200.0, FILTER_O);
    y.iter().zip(&band).map(|(a, b)| a + 0.6 * b).collect()
}

/// `int(dur * SR)` samples, where numpy refuses a negative count or a number that is none.
fn samples(helper: &'static str, dur: f64) -> Result<usize, MusicError> {
    let n = dur * SRF;
    if n.is_finite() && n > -1.0 {
        Ok(n as usize)
    } else {
        Err(MusicError::new(helper, format!("{dur} s is not a length")))
    }
}

/// `float(np.clip(x / 3.5, -0.6, 0.6))`: a pan toward where something is in the ring.
fn pan_of(x: f64) -> f64 {
    clip(x / 3.5, -0.6, 0.6)
}

/// HORN's part.
#[derive(Clone, Copy, Debug)]
pub struct HornSound {
    k: usize,
}

impl HornSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> HornSound {
        HornSound { k }
    }

    /// `horn(m, dur=0.3, vel=0.8, cap=None)`: one note in the HORN's Pixel Pitch voice: `M.note('HORN', m,
    /// round(dur, 3), cap or round(dur + 0.35, 2), round(vel, 1))`.
    ///
    /// # Errors
    /// As [`MusicCtx::note`].
    pub fn horn(&self, ctx: &MusicCtx, m: i32, dur: f64, vel: f64, cap: Option<f64>) -> Samples {
        let cap = match cap {
            Some(c) if c != 0.0 => c,
            _ => round_nd(dur + 0.35, 2),
        };
        Ok(ctx
            .note("HORN", f64::from(m), round_nd(dur, 3), cap, round_nd(vel, 1))?
            .to_vec())
    }

    /// STOPPED HORN's note, `stopped(horn(m, dur, 1.0))`. Under the Composed arrangement the HORN's built instrument
    /// plays it hand-stopped (Hn1's hand closing the bell: the brassy, buzzing stopped tone), at the loudness of the
    /// kit's own stopped tone; under Classic the kit's [`stopped`] over the voice's note.
    ///
    /// # Errors
    /// As [`MusicCtx::note`].
    pub fn stopped_horn(&self, ctx: &MusicCtx, m: i32, dur: f64) -> Samples {
        let own = stopped(&self.horn(ctx, m, dur, 1.0, None)?);
        if ctx.engine2_of("HORN").is_none() {
            return Ok(own);
        }
        let play = Play {
            mute: Mute::Stopped,
            ..Play::plain(f64::from(m), round_nd(dur, 3), 1.0)
        };
        let x = ctx.note_played("HORN", &play, round_nd(dur + 0.35, 2))?;
        let rms = |v: &[f64]| (v.iter().map(|a| a * a).sum::<f64>() / v.len().max(1) as f64).sqrt();
        let k = if rms(&x) > 0.0 { rms(&own) / rms(&x) } else { 0.0 };
        Ok(x.iter().map(|v| v * k).collect())
    }

    /// `tonic(lo=60)`: the key's tonic at or above MIDI `lo` (D: D4 = 62, #34's calls).
    pub fn tonic(&self, ctx: &MusicCtx) -> i32 {
        let lo = 60;
        lo + (ctx.harmony.key_pc - lo).rem_euclid(12)
    }

    /// `theme_at(t)`: STOPPED HORN's note: the fight file's `LINES['HORN THEME']` (#34's `HORN_LINE`, a note per 2
    /// beats) if it has one, else its own line.
    ///
    /// # Errors
    /// As [`MusicCtx::line_at`]; a `HORN THEME` line shorter than the loop (Python divides by zero).
    pub fn theme_at(&self, ctx: &MusicCtx, t: f64) -> Result<Option<i32>, MusicError> {
        match ctx.ff.music.lines.get("HORN THEME") {
            Some(th) if !th.is_empty() => {
                // th[T.loop_index(t, len(th) // len(T.LOOP))]
                let per_bar = th.len() / ctx.harmony.loop_.len().max(1);
                if per_bar == 0 || ctx.harmony.loop_.is_empty() {
                    return Err(MusicError::new(
                        H,
                        "the HORN THEME line has fewer notes than the chord loop has bars",
                    ));
                }
                Ok(th[ctx.harmony.loop_index(t, per_bar)])
            }
            _ => ctx.line_at(self.name(ctx), t),
        }
    }

    /// `_hit(mix, t, taiko_g, seed, braam_dur, braam_g)`: a heavy hit from the bed: the trailer's taiko (and braam),
    /// or another mood's `boom`.
    #[allow(clippy::too_many_arguments)] // the Python signature
    fn heavy(
        &self,
        ctx: &MusicCtx,
        bed: &dyn Bed,
        mix: &mut Mix,
        t: f64,
        taiko_g: f64,
        seed: i64,
        braam: Option<f64>,
        braam_g: f64,
    ) -> Played {
        if bed.has(BedHook::TrailerHit) {
            bed.trailer_hit(ctx, mix, t, taiko_g, seed, braam, braam_g)
        } else {
            bed.boom(ctx, mix, t, taiko_g)
        }
    }

    /// `self.colour(x, t, drive_k)` with its own `colour_args`.
    fn tone(&self, ctx: &MusicCtx, x: &[f64], t: f64, drive_k: f64) -> Result<(Vec<f64>, f64, f64), MusicError> {
        self.colour(ctx, x, t, drive_k, &self.colour_args())
    }
}

impl HornSound {
    /// The rework try-outs (the engine's `brain::horn`): every new move plays its own notes and noise. A fight
    /// without their events (every fight but a try-out's) plays nothing here.
    #[allow(clippy::too_many_lines)]
    /// Round 2 of the rework's try-outs: each standard attack in the Horn's own notes, with its noise.
    #[allow(clippy::too_many_lines)]
    fn lab2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let k = self.k;
        let bus = self.bus(ctx);
        let beat = ctx.show.grid.beat;
        let r = self.tonic(ctx);
        let chord = [r, on_scale(ctx, r + 4), r + 7, r + 12];
        let low = if r >= 65 { r - 12 } else { r };
        let note = |mix: &mut Mix, m: i32, dur: f64, vel: f64, at: f64, gain: f64, pan: f64| -> Played {
            let x = self.horn(ctx, m, dur, vel, None)?;
            mix.place(&bus, &Sig::Mono(x), at, gain, pan);
            Ok(())
        };
        let stab = |mix: &mut Mix, m: i32, dur: f64, at: f64, gain: f64, pan: f64| -> Played {
            let x = self.stopped_horn(ctx, m, dur)?;
            mix.place(&bus, &Sig::Mono(x), at, gain, pan);
            Ok(())
        };
        let fx =
            |mix: &mut Mix, x: Vec<f64>, at: f64, gain: f64, pan: f64| mix.place("fx", &Sig::Mono(x), at, gain, pan);
        let mut bar = 0usize;
        for e in &ctx.rec.events {
            let t = e.t;
            if t > ctx.show.t_ko + 0.01 {
                break;
            }
            if e.who() != Some(k) {
                continue;
            }
            let kind = e.kind.as_str();
            let known = matches!(
                kind,
                "flame_on"
                    | "flame_off"
                    | "burner"
                    | "burner_go"
                    | "fx_bank"
                    | "burner_off"
                    | "saw_rev"
                    | "saw_go"
                    | "fx_grind"
                    | "saw_end"
                    | "bolt_lead"
                    | "fx_bolt_lock"
                    | "bolt"
                    | "fx_rope_zap"
                    | "twister"
                    | "tw_catch"
                    | "fx_tw_hit"
                    | "tw_fling"
                    | "rocket"
                    | "boom"
                    | "fx_reload"
            );
            if !known {
                continue;
            }
            let tq = ctx.q16(t);
            let seed = noise_seed(H, t * 11.0)?;
            let line = ctx.line_at(self.name(ctx), tq)?.unwrap_or(r);
            match kind {
                // ---- the flamethrower: one long low note under the roar, a higher one on each beat of it
                "flame_on" => {
                    // a special may shut the jet early: the note stops with the fire
                    let off = ctx
                        .rec
                        .events
                        .iter()
                        .find(|x| x.t > t && x.kind == "flame_off" && x.who() == Some(k))
                        .map_or(f64::MAX, |x| x.t - t);
                    let dur = event_number(H, e, 3)?.min(off).max(0.1);
                    if event_number(H, e, 4).unwrap_or(0.0) > 0.5 {
                        // the blue flame has its own sound
                        continue;
                    }
                    bar += 1;
                    note(mix, low, dur * 0.96, 0.95, tq, 0.2, 0.0)?;
                    for (j, m) in [chord[(bar) % 3], chord[(bar + 1) % 3], chord[(bar + 2) % 3] + 12]
                        .iter()
                        .enumerate()
                    {
                        if (j as f64) * beat < dur - 0.1 {
                            note(mix, *m, 0.5 * beat, 0.8, tq + j as f64 * beat, 0.11, 0.0)?;
                        }
                    }
                    fx(mix, synth::whoosh(0.22, 500.0, 5200.0, true, seed), t, 0.16, 0.0);
                    fx(mix, synth::whoosh(dur, 160.0, 2300.0, false, seed + 1), t, 0.17, 0.0);
                    fx(mix, synth::thud(0.3, 140.0, 48.0, seed), t, 0.22, 0.0);
                }
                "flame_off" => {
                    let dur = event_number(H, e, 3)?;
                    fx(
                        mix,
                        synth::whoosh(dur * 0.85, 2600.0, 500.0, true, seed),
                        t + 0.1 * dur,
                        0.07,
                        0.0,
                    );
                    stab(mix, r + 7, 0.08, tq + 0.75 * beat, 0.1, 0.0)?;
                }
                // ---- the afterburner: two coughs, then a rip up to a held high note over the engine
                "burner" => {
                    stab(mix, low, 0.07, t, 0.15, 0.0)?;
                    stab(mix, low, 0.07, t + 0.25 * beat, 0.17, 0.0)?;
                    fx(mix, synth::thud(0.16, 200.0, 70.0, seed), t, 0.2, 0.0);
                    fx(
                        mix,
                        synth::thud(0.16, 220.0, 70.0, seed + 1),
                        t + 0.25 * beat,
                        0.24,
                        0.0,
                    );
                }
                "burner_go" => {
                    let dur = event_number(H, e, 3)?;
                    for (j, up) in [0, 4, 7, 10].iter().enumerate() {
                        note(mix, on_scale(ctx, r + up), 0.07, 0.9, t + j as f64 * 0.05, 0.14, 0.0)?;
                    }
                    note(mix, r + 12, dur - 0.2, 1.0, t + 0.2, 0.22, 0.0)?;
                    fx(mix, synth::whoosh(dur, 400.0, 6500.0, false, seed), t, 0.2, 0.0);
                    fx(mix, synth::thud(0.4, 180.0, 40.0, seed), t, 0.34, 0.0);
                }
                "fx_bank" => {
                    stab(mix, r + 19, 0.06, t, 0.12, pan_of(event_number(H, e, 3)?))?;
                    fx(mix, synth::hat(0.05, false), t, 0.12, 0.0);
                }
                "burner_off" => note(mix, r, 0.16, 0.7, t, 0.12, 0.0)?,
                // ---- the saw: stopped notes faster and higher as it revs, a blare for the lunge, metal for the teeth
                "saw_rev" => {
                    let dur = event_number(H, e, 3)?;
                    for j in 0..7 {
                        let u = j as f64 / 7.0;
                        stab(
                            mix,
                            on_scale(ctx, r + 2 * j),
                            0.05,
                            t + dur * (1.0 - (1.0 - u) * (1.0 - u)) * 0.95,
                            0.09 + 0.012 * j as f64,
                            0.0,
                        )?;
                    }
                    fx(mix, synth::whoosh(dur, 700.0, 6000.0, true, seed), t, 0.12, 0.0);
                }
                "saw_go" => {
                    note(mix, r + 12, 0.26, 1.0, t, 0.24, 0.0)?;
                    fx(mix, synth::whoosh(0.3, 6000.0, 900.0, false, seed), t, 0.18, 0.0);
                }
                "fx_grind" => {
                    let n = event_int(H, e, 5)? as i32;
                    stab(mix, line + 12 + n, 0.045, t, 0.1, pan_of(event_number(H, e, 3)?))?;
                    fx(mix, synth::hat(0.04, false), t, 0.13, 0.0);
                }
                "saw_end" => {
                    if event_int(H, e, 6)? == 1 {
                        note(mix, low, 0.3, 1.0, t, 0.26, 0.0)?;
                        fx(mix, synth::thud(0.35, 170.0, 42.0, seed), t, 0.4, 0.0);
                        fx(mix, synth::crash(0.45), t, 0.12, 0.0);
                    } else if event_int(H, e, 7)? == 1 && event_int(H, e, 3)? == 0 {
                        stab(mix, low, 0.12, t, 0.16, 0.0)?;
                        fx(mix, synth::thud(0.2, 240.0, 90.0, seed), t, 0.26, 0.0);
                    }
                }
                // ---- the coil: a trill that climbs as it charges, a click at the lock, thunder and a chord
                "bolt_lead" => {
                    let dur = event_number(H, e, 3)?;
                    for j in 0..4 {
                        stab(
                            mix,
                            r + 12 + if j % 2 == 0 { 0 } else { 2 } + j / 2,
                            0.05,
                            t + j as f64 * dur / 6.0,
                            0.07 + 0.01 * j as f64,
                            0.0,
                        )?;
                    }
                    fx(mix, synth::whoosh(dur, 1800.0, 7000.0, true, seed), t, 0.06, 0.0);
                }
                "fx_bolt_lock" => {
                    stab(mix, r + 19, 0.05, t, 0.13, 0.0)?;
                    fx(mix, synth::hat(0.03, false), t, 0.1, 0.0);
                }
                "bolt" => {
                    note(mix, low, 0.42, 1.0, t, 0.26, -0.15)?;
                    note(mix, r + 7, 0.42, 1.0, t, 0.2, 0.15)?;
                    fx(mix, synth::crash(0.7), t, 0.17, 0.0);
                    fx(mix, synth::thud(0.6, 130.0, 30.0, seed), t, 0.44, 0.0);
                    fx(mix, synth::whoosh(0.12, 7000.0, 1500.0, false, seed), t, 0.22, 0.0);
                }
                "fx_rope_zap" => {
                    stab(mix, line + 12, 0.07, t, 0.15, pan_of(event_number(H, e, 3)?))?;
                    fx(mix, synth::hat(0.05, false), t, 0.16, 0.0);
                    fx(mix, synth::whoosh(0.1, 6000.0, 2000.0, false, seed), t, 0.12, 0.0);
                }
                // ---- the twister: the chord climbing as it spins up, a trill while it has you, a low blast out
                "twister" => {
                    let dur = event_number(H, e, 6)?;
                    for (j, m) in chord.iter().enumerate() {
                        note(
                            mix,
                            *m,
                            0.1,
                            0.75,
                            tq + j as f64 * dur / 4.0,
                            0.13,
                            pan_of(event_number(H, e, 4)?),
                        )?;
                    }
                    fx(mix, synth::whoosh(dur * 2.0, 250.0, 2600.0, true, seed), t, 0.1, 0.0);
                }
                "tw_catch" => {
                    let dur = event_number(H, e, 6)?;
                    for j in 0..8 {
                        stab(
                            mix,
                            line + 12 + if j % 2 == 0 { 0 } else { 2 },
                            0.045,
                            t + j as f64 * dur / 8.0,
                            0.09,
                            0.0,
                        )?;
                    }
                    fx(mix, synth::whoosh(dur, 900.0, 4200.0, true, seed), t, 0.14, 0.0);
                }
                "fx_tw_hit" => fx(mix, synth::hat(0.05, false), t, 0.13, 0.0),
                "tw_fling" => {
                    note(mix, low, 0.3, 1.0, t, 0.25, 0.0)?;
                    fx(mix, synth::whoosh(0.3, 4500.0, 500.0, false, seed), t, 0.2, 0.0);
                    fx(mix, synth::thud(0.25, 160.0, 50.0, seed), t, 0.26, 0.0);
                }
                // ---- the valves: a note of the chord for each rocket, and a boom where it lands
                "rocket" => {
                    let ph = event_int(H, e, 7)? as usize;
                    let pan = pan_of(event_number(H, e, 4)?);
                    note(mix, chord[ph.min(2)], 0.16, 0.95, tq, 0.2, pan)?;
                    fx(mix, synth::thud(0.12, 300.0, 110.0, seed), t, 0.2, pan);
                    fx(mix, synth::whoosh(0.4, 1200.0, 6500.0, true, seed), t, 0.07, pan);
                }
                "boom" => {
                    let pan = pan_of(event_number(H, e, 4)?);
                    fx(mix, synth::thud(0.45, 150.0, 36.0, seed), t, 0.38, pan);
                    fx(mix, synth::crash(0.4), t, 0.1, pan);
                    stab(mix, low, 0.16, t, 0.14, pan)?;
                }
                "fx_reload" => {
                    for j in 0..3 {
                        fx(mix, synth::hat(0.03, false), tq + j as f64 * 0.25 * beat, 0.09, 0.0);
                    }
                    stab(mix, r + 7, 0.07, tq + 0.75 * beat, 0.11, 0.0)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Round 3 of the rework's try-outs: the specials built on the flamethrower, each in the Horn's own notes
    /// with its noise.
    #[allow(clippy::too_many_lines)]
    fn lab3(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let k = self.k;
        let bus = self.bus(ctx);
        let r = self.tonic(ctx);
        let chord = [r, on_scale(ctx, r + 4), r + 7, r + 12];
        let low = if r >= 65 { r - 12 } else { r };
        let note = |mix: &mut Mix, m: i32, dur: f64, vel: f64, at: f64, gain: f64, pan: f64| -> Played {
            let x = self.horn(ctx, m, dur, vel, None)?;
            mix.place(&bus, &Sig::Mono(x), at, gain, pan);
            Ok(())
        };
        let stab = |mix: &mut Mix, m: i32, dur: f64, at: f64, gain: f64, pan: f64| -> Played {
            let x = self.stopped_horn(ctx, m, dur)?;
            mix.place(&bus, &Sig::Mono(x), at, gain, pan);
            Ok(())
        };
        let fx =
            |mix: &mut Mix, x: Vec<f64>, at: f64, gain: f64, pan: f64| mix.place("fx", &Sig::Mono(x), at, gain, pan);
        let mut shot = 0usize;
        for e in &ctx.rec.events {
            let t = e.t;
            if t > ctx.show.t_ko + 0.01 {
                break;
            }
            if e.who() != Some(k) {
                continue;
            }
            let kind = e.kind.as_str();
            let known = matches!(
                kind,
                "backdraft"
                    | "bd_lock"
                    | "bd_go"
                    | "blue"
                    | "fwall"
                    | "fwall_up"
                    | "fwall_end"
                    | "fireball"
                    | "fb_bank"
                    | "fb_burst"
                    | "spin"
                    | "rip_lock"
                    | "rain_up"
                    | "rain_land"
                    | "flash"
                    | "flash_end"
                    | "oil_aim"
                    | "oil"
                    | "ignite"
                    | "whip_tell"
                    | "whip_go"
            );
            if !known {
                continue;
            }
            let seed = noise_seed(H, t * 13.0)?;
            match kind {
                // ---- backdraft: one stopped note that swells while the bell is shut, then the whole chord at once
                "backdraft" => {
                    let dur = event_number(H, e, 3)?;
                    stab(mix, low, dur * 0.5, t, 0.1, 0.0)?;
                    stab(mix, low + 7, dur * 0.5, t + dur * 0.5, 0.15, 0.0)?;
                    fx(mix, synth::whoosh(dur, 200.0, 3200.0, true, seed), t, 0.12, 0.0);
                    for j in 0..6 {
                        let u = j as f64 / 6.0;
                        fx(
                            mix,
                            synth::hat(0.02, false),
                            t + dur * (1.0 - (1.0 - u) * (1.0 - u)),
                            0.07,
                            0.0,
                        );
                    }
                }
                "bd_lock" => stab(mix, r + 19, 0.05, t, 0.12, 0.0)?,
                "bd_go" => {
                    for (j, m) in [low, r + 7, r + 12, on_scale(ctx, r + 16)].iter().enumerate() {
                        note(mix, *m, 0.55, 1.0, t, 0.2 - 0.02 * j as f64, 0.0)?;
                    }
                    fx(mix, synth::thud(0.7, 150.0, 30.0, seed), t, 0.5, 0.0);
                    fx(mix, synth::crash(0.8), t, 0.16, 0.0);
                    fx(mix, synth::whoosh(0.6, 6000.0, 300.0, false, seed), t, 0.26, 0.0);
                }
                // ---- the blue flame: a high held note and its fifth over a thin hard hiss
                "blue" => {
                    let dur = event_number(H, e, 3)?;
                    stab(mix, r + 7, 0.06, t, 0.14, 0.0)?;
                    note(mix, r + 12, dur * 0.97, 0.9, t + 0.04, 0.17, 0.0)?;
                    note(mix, r + 19, dur * 0.97, 0.7, t + 0.04, 0.1, 0.0)?;
                    fx(mix, synth::whoosh(0.18, 900.0, 8000.0, true, seed), t, 0.16, 0.0);
                    fx(mix, synth::whoosh(dur, 2600.0, 9000.0, false, seed + 1), t, 0.1, 0.0);
                    fx(mix, synth::whoosh(dur, 300.0, 1400.0, false, seed + 2), t, 0.08, 0.0);
                }
                // ---- the wall of fire: a fuse of stopped notes up the chord, then a low fifth held under the roar
                "fwall" => {
                    let (rise, life) = (event_number(H, e, 7)?, event_number(H, e, 8)?);
                    for (j, m) in chord.iter().enumerate() {
                        stab(mix, *m, 0.06, t + rise * j as f64 / 4.0, 0.1 + 0.015 * j as f64, 0.0)?;
                    }
                    fx(mix, synth::whoosh(rise, 500.0, 5000.0, true, seed), t, 0.1, 0.0);
                    note(mix, low, life * 0.5, 0.9, t + rise, 0.16, 0.0)?;
                    note(mix, low + 7, life * 0.5, 0.8, t + rise, 0.1, 0.0)?;
                    fx(
                        mix,
                        synth::whoosh(life, 140.0, 1900.0, false, seed + 1),
                        t + rise,
                        0.11,
                        0.0,
                    );
                }
                "fwall_up" => {
                    fx(mix, synth::thud(0.45, 150.0, 40.0, seed), t, 0.36, 0.0);
                    fx(mix, synth::whoosh(0.3, 400.0, 6000.0, true, seed), t, 0.18, 0.0);
                }
                "fwall_end" => fx(mix, synth::whoosh(0.4, 2200.0, 300.0, false, seed), t, 0.08, 0.0),
                // ---- fireballs: a note of the chord for each, a knock off a rope, a low stab where it bursts
                "fireball" => {
                    shot += 1;
                    let pan = pan_of(event_number(H, e, 4)?);
                    note(mix, chord[shot % 3] + 12, 0.16, 1.0, t, 0.17, pan)?;
                    fx(mix, synth::thud(0.14, 280.0, 100.0, seed), t, 0.24, pan);
                    fx(mix, synth::whoosh(0.3, 900.0, 4200.0, true, seed), t, 0.09, pan);
                }
                "fb_bank" => {
                    let pan = pan_of(event_number(H, e, 4)?);
                    stab(mix, r + 19, 0.05, t, 0.11, pan)?;
                    fx(mix, synth::hat(0.05, false), t, 0.12, pan);
                }
                "fb_burst" => {
                    let pan = pan_of(event_number(H, e, 4)?);
                    stab(mix, low, 0.08, t, 0.13, pan)?;
                    fx(mix, synth::thud(0.35, 170.0, 42.0, seed), t, 0.32, pan);
                    fx(mix, synth::whoosh(0.25, 4000.0, 500.0, false, seed), t, 0.14, pan);
                }
                // ---- the ring of fire: a horn rip, the scale run up through two beats, over the whirl
                "spin" => {
                    let (wind, dur) = (event_number(H, e, 3)?, event_number(H, e, 4)?);
                    stab(mix, low, 0.07, t, 0.15, 0.0)?;
                    let steps = [0, 2, 4, 5, 7, 9, 11, 12];
                    for (j, up) in steps.iter().enumerate() {
                        let at = t + wind + dur * 0.5 * j as f64 / 8.0;
                        note(mix, on_scale(ctx, r + up), 0.07, 0.95, at, 0.13 + 0.008 * j as f64, 0.0)?;
                    }
                    note(mix, r + 12, dur * 0.5, 1.0, t + wind + dur * 0.5, 0.2, 0.0)?;
                    for j in 0..2 {
                        let at = t + wind + dur * 0.5 * j as f64;
                        fx(
                            mix,
                            synth::whoosh(dur * 0.5, 300.0, 5200.0, j == 0, seed + j),
                            at,
                            0.17,
                            0.0,
                        );
                    }
                    fx(mix, synth::thud(0.3, 160.0, 46.0, seed), t + wind, 0.26, 0.0);
                }
                // ---- the rocket rip: the afterburner's own sound carries it; a tick as each line locks
                "rip_lock" => {
                    stab(mix, r + 12 + 2 * event_number(H, e, 3)? as i32, 0.05, t, 0.12, 0.0)?;
                    fx(mix, synth::hat(0.04, false), t, 0.1, 0.0);
                }
                // ---- fire rain: each shot a step higher on its way up, each landing a low thump
                "rain_up" => {
                    shot += 1;
                    let fall = event_number(H, e, 6)?;
                    note(
                        mix,
                        on_scale(ctx, r + 2 * (shot % 6) as i32) + 12,
                        0.1,
                        0.95,
                        t,
                        0.13,
                        0.0,
                    )?;
                    fx(mix, synth::thud(0.12, 320.0, 120.0, seed), t, 0.2, 0.0);
                    fx(mix, synth::whoosh(0.28, 700.0, 6500.0, true, seed), t, 0.08, 0.0);
                    let pan = pan_of(event_number(H, e, 4)?);
                    fx(
                        mix,
                        synth::whoosh(0.3, 6500.0, 700.0, false, seed + 1),
                        t + fall - 0.3,
                        0.1,
                        pan,
                    );
                }
                "rain_land" => {
                    let pan = pan_of(event_number(H, e, 4)?);
                    stab(mix, low, 0.07, t, 0.11, pan)?;
                    fx(mix, synth::thud(0.4, 160.0, 38.0, seed), t, 0.34, pan);
                    fx(mix, synth::crash(0.3), t, 0.06, pan);
                }
                // ---- flashover: the chord climbs a note a beat as the fire closes in, then holds at the top
                "flash" => {
                    let (catch, shrink, hold, fade) = (
                        event_number(H, e, 3)?,
                        event_number(H, e, 4)?,
                        event_number(H, e, 5)?,
                        event_number(H, e, 6)?,
                    );
                    fx(mix, synth::whoosh(catch, 300.0, 6000.0, true, seed), t, 0.2, 0.0);
                    fx(mix, synth::crash(0.9), t + catch, 0.14, 0.0);
                    fx(mix, synth::thud(0.6, 140.0, 32.0, seed), t + catch, 0.42, 0.0);
                    let climb = [low, low + 7, r + 12, on_scale(ctx, r + 16)];
                    for (j, m) in climb.iter().enumerate() {
                        note(
                            mix,
                            *m,
                            shrink / 4.0 * 0.95,
                            0.9,
                            t + catch + shrink * j as f64 / 4.0,
                            0.17,
                            0.0,
                        )?;
                    }
                    note(mix, r + 19, hold * 0.97, 1.0, t + catch + shrink, 0.18, 0.0)?;
                    note(mix, low, hold * 0.97, 0.9, t + catch + shrink, 0.14, 0.0)?;
                    let roar = shrink + hold + fade;
                    fx(
                        mix,
                        synth::whoosh(roar, 120.0, 2400.0, false, seed + 1),
                        t + catch,
                        0.15,
                        0.0,
                    );
                    fx(
                        mix,
                        synth::whoosh(roar, 900.0, 5000.0, false, seed + 2),
                        t + catch,
                        0.06,
                        0.0,
                    );
                }
                "flash_end" => {
                    note(mix, r, 0.2, 0.7, t, 0.12, 0.0)?;
                    fx(mix, synth::whoosh(0.5, 2400.0, 200.0, false, seed), t, 0.1, 0.0);
                }
                // ---- valve oil: three valve clicks, a wet throw down the scale, and the chord when it goes up
                "oil_aim" => {
                    let dur = event_number(H, e, 3)?;
                    for j in 0..3 {
                        fx(mix, synth::hat(0.03, false), t + dur * j as f64 / 3.0, 0.12, 0.0);
                        stab(mix, r + 12 - 2 * j, 0.04, t + dur * j as f64 / 3.0, 0.1, 0.0)?;
                    }
                }
                "oil" => {
                    for (j, up) in [7, 4, 0].iter().enumerate() {
                        note(mix, on_scale(ctx, r + up), 0.08, 0.7, t + 0.05 * j as f64, 0.12, 0.0)?;
                    }
                    fx(mix, synth::whoosh(0.35, 3200.0, 500.0, false, seed), t, 0.16, 0.0);
                    fx(mix, synth::thud(0.16, 240.0, 110.0, seed), t + 0.22, 0.14, 0.0);
                }
                "ignite" => {
                    let pan = pan_of(event_number(H, e, 3)?);
                    for (j, m) in [low, r + 7, r + 12, on_scale(ctx, r + 16)].iter().enumerate() {
                        note(mix, *m, 0.6, 1.0, t, 0.2 - 0.02 * j as f64, 0.0)?;
                    }
                    fx(mix, synth::thud(0.7, 150.0, 30.0, seed), t, 0.5, pan);
                    fx(mix, synth::crash(0.8), t, 0.16, pan);
                    fx(mix, synth::whoosh(0.5, 500.0, 7000.0, true, seed), t, 0.24, pan);
                }
                // ---- the fire whip: a breath drawn back, then a crack and a bitten high note, each one higher
                "whip_tell" => {
                    let wait = event_number(H, e, 5)?;
                    stab(mix, low, 0.06, t, 0.12, 0.0)?;
                    fx(mix, synth::whoosh(wait, 400.0, 3800.0, true, seed), t, 0.12, 0.0);
                }
                "whip_go" => {
                    let n = event_number(H, e, 3)? as usize;
                    let landed = event_number(H, e, 8)? > 0.5;
                    note(mix, chord[n.min(2) + 1] + 7, 0.14, 1.0, t, 0.2, 0.0)?;
                    fx(mix, synth::snare(0.06), t, 0.2, 0.0);
                    fx(mix, synth::hat(0.04, false), t, 0.2, 0.0);
                    fx(mix, synth::whoosh(0.16, 8000.0, 1200.0, false, seed), t, 0.22, 0.0);
                    if landed {
                        fx(mix, synth::thud(0.4, 180.0, 40.0, seed), t, 0.38, 0.0);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn lab(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let k = self.k;
        let bus = self.bus(ctx);
        let beat = ctx.show.grid.beat;
        let r = self.tonic(ctx);
        // the chord a horn section stands on, and the harmonics a rip runs up
        let chord = [r, on_scale(ctx, r + 4), r + 7, r + 12];
        let rungs = [0, 4, 7, 10, 12, 14, 16, 19];
        let low = if r >= 65 { r - 12 } else { r };
        let note = |mix: &mut Mix, m: i32, dur: f64, vel: f64, at: f64, gain: f64, pan: f64| -> Played {
            let x = self.horn(ctx, m, dur, vel, None)?;
            mix.place(&bus, &Sig::Mono(x), at, gain, pan);
            Ok(())
        };
        let stab = |mix: &mut Mix, m: i32, dur: f64, at: f64, gain: f64, pan: f64| -> Played {
            let x = self.stopped_horn(ctx, m, dur)?;
            mix.place(&bus, &Sig::Mono(x), at, gain, pan);
            Ok(())
        };
        let mut codes: std::collections::BTreeMap<i64, i64> = std::collections::BTreeMap::new();
        for e in &ctx.rec.events {
            let t = e.t;
            if t > ctx.show.t_ko + 0.01 {
                break;
            }
            if e.who() != Some(k) {
                continue;
            }
            let kind = e.kind.as_str();
            let known = matches!(
                kind,
                "hound"
                    | "hound_pounce"
                    | "shot"
                    | "fx_shot_bounce"
                    | "fx_shot_gone"
                    | "fx_punch_wind"
                    | "punch"
                    | "fx_lash_wind"
                    | "lash"
                    | "fx_lash_hit"
                    | "fx_plant"
                    | "fx_wire_warn"
                    | "wire"
                    | "puddle"
                    | "crack"
                    | "fx_chord"
                    | "chord"
                    | "fx_stop_end"
                    | "mute"
                    | "plug"
                    | "plug_out"
                    | "fx_squeeze"
                    | "rip_go"
                    | "ripdash"
                    | "wall"
                    | "fx_wall_pass"
                    | "fx_pin"
                    | "fx_sec_tell"
                    | "sec_blast"
                    | "tubing"
                    | "tube_in"
                    | "fx_valve"
                    | "tube_out"
            );
            if !known {
                continue;
            }
            let tq = ctx.q16(t);
            let seed = noise_seed(H, t * 11.0)?;
            let line = ctx.line_at(self.name(ctx), tq)?.unwrap_or(r);
            match kind {
                // ---- the hunt: the call, then a short bark of stopped horn at every pounce
                "hound" => {
                    note(mix, r, 0.12, 0.9, tq, 0.2, -0.1)?;
                    note(mix, r + 7, 0.3, 1.0, tq + 0.25 * beat, 0.24, 0.1)?;
                }
                "hound_pounce" => {
                    stab(mix, line + 12, 0.07, t, 0.13, 0.0)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.14, 700.0, 3200.0, true, seed)),
                        t,
                        0.07,
                        0.0,
                    );
                }
                // ---- everything shot: a banked note and its answer off every rope, a stopped note, the mute
                "shot" => {
                    let code = event_int(H, e, 9)?;
                    codes.insert(event_int(H, e, 3)?, code);
                    match code {
                        0 => note(mix, line, 0.22, 0.9, tq, 0.22, pan_of(event_number(H, e, 4)?))?,
                        1 => stab(mix, line + 7, 0.08, t, 0.14, 0.0)?,
                        _ => {
                            stab(mix, low, 0.3, t, 0.3, 0.0)?;
                            mix.place("fx", &Sig::Mono(synth::thud(0.3, 260.0, 60.0, seed)), t, 0.34, 0.0);
                            mix.place(
                                "fx",
                                &Sig::Mono(synth::whoosh(0.3, 400.0, 5000.0, false, seed)),
                                t,
                                0.14,
                                0.0,
                            );
                        }
                    }
                }
                "fx_shot_bounce" => {
                    if codes.get(&event_int(H, e, 3)?) == Some(&0) {
                        let n = event_int(H, e, 8)? as i32;
                        note(
                            mix,
                            line + 7 + 5 * (n - 1),
                            0.14,
                            0.7,
                            t,
                            0.13,
                            pan_of(event_number(H, e, 4)?),
                        )?;
                    }
                    mix.place("fx", &Sig::Mono(synth::thud(0.1, 420.0, 180.0, seed)), t, 0.1, 0.0);
                }
                "fx_shot_gone" => {
                    if event_int(H, e, 6)? == 2 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.22, 200.0, 70.0, seed)), t, 0.22, 0.0);
                    }
                }
                // ---- the hand in the bell: stopped jabs, an open hook
                "fx_punch_wind" => {
                    if event_int(H, e, 3)? == 1 {
                        let secs = event_number(H, e, 4)?;
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::whoosh(secs.max(0.1), 300.0, 2400.0, true, seed)),
                            t,
                            0.1,
                            0.0,
                        );
                    }
                }
                "punch" => {
                    let hook = event_int(H, e, 3)? == 1;
                    let landed = event_int(H, e, 6)? == 1;
                    if hook {
                        note(mix, line + 12, 0.3, 1.0, t, 0.3, 0.0)?;
                        note(mix, line + 7, 0.3, 0.9, t, 0.16, 0.0)?;
                    } else {
                        stab(mix, line + 7, 0.08, t, 0.16, 0.0)?;
                    }
                    if landed {
                        let x = if hook {
                            synth::thud(0.4, 170.0, 50.0, seed)
                        } else {
                            synth::thud(0.14, 260.0, 110.0, seed)
                        };
                        mix.place("fx", &Sig::Mono(x), t, if hook { 0.36 } else { 0.18 }, 0.0);
                    }
                }
                // ---- uncoiled: a rip up the harmonics while it rears back, the top note as it comes across
                "fx_lash_wind" => {
                    let secs = event_number(H, e, 3)?;
                    for (j, up) in [0, 4, 7, 12].into_iter().enumerate() {
                        let at = t + secs * (0.35 + 0.15 * j as f64);
                        note(
                            mix,
                            low + up,
                            0.07,
                            0.7 + 0.1 * j as f64,
                            at,
                            0.1 + 0.02 * j as f64,
                            0.0,
                        )?;
                    }
                }
                "lash" => {
                    note(mix, low + 16, 0.22, 1.0, t, 0.24, 0.0)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.22, 600.0, 6000.0, true, seed)),
                        t,
                        0.14,
                        0.0,
                    );
                }
                "fx_lash_hit" => {
                    let tip = event_int(H, e, 3)? == 2;
                    let x = if tip {
                        synth::thud(0.35, 180.0, 55.0, seed)
                    } else {
                        synth::thud(0.14, 260.0, 120.0, seed)
                    };
                    mix.place("fx", &Sig::Mono(x), t, if tip { 0.34 } else { 0.16 }, 0.0);
                    if tip {
                        mix.place("fx", &Sig::Mono(synth::snare(0.06)), t, 0.1, 0.0);
                    }
                }
                // ---- the off-stage horn: it answers a fifth above, from the other side
                "fx_plant" => {
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.2, 500.0, 2600.0, true, seed)),
                        t,
                        0.06,
                        0.0,
                    );
                }
                "fx_wire_warn" => note(mix, line, 0.16, 0.8, t, 0.17, -0.35)?,
                "wire" => {
                    note(mix, line + 7, 0.22, 1.0, t, 0.24, 0.35)?;
                    note(mix, line, 0.22, 0.9, t, 0.14, -0.35)?;
                    if event_int(H, e, 3)? == 1 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.3, 190.0, 60.0, seed)), t, 0.3, 0.0);
                    }
                }
                // ---- add-ons
                "puddle" => {
                    let fly = event_number(H, e, 9)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.16, 900.0, 300.0, false, seed)),
                        t,
                        0.1,
                        0.0,
                    );
                    mix.place("fx", &Sig::Mono(synth::hat(0.12, true)), t + fly, 0.09, 0.0);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.12, 500.0, 220.0, seed)),
                        t + fly,
                        0.1,
                        0.0,
                    );
                }
                "crack" => {
                    // the note splits: two partials at once, and a rasp
                    note(mix, r + 12, 0.16, 1.0, t, 0.22, -0.2)?;
                    note(mix, r + 13, 0.1, 1.0, t, 0.2, 0.2)?;
                    stab(mix, r + 19, 0.06, t + 0.04, 0.14, 0.0)?;
                    mix.place("fx", &Sig::Mono(synth::snare(0.08)), t, 0.14, 0.0);
                }
                "fx_chord" => {
                    let n = event_int(H, e, 3)?.clamp(1, 4) as usize;
                    note(mix, chord[n - 1], 0.4, 0.8, t, 0.17, (n as f64 - 2.5) * 0.25)?;
                }
                "chord" => {
                    for (j, m) in chord.into_iter().enumerate() {
                        note(mix, m, 0.7, 1.0, t, 0.2, (j as f64 - 1.5) * 0.3)?;
                    }
                    mix.place("fx", &Sig::Mono(synth::thud(0.45, 150.0, 45.0, seed)), t, 0.3, 0.0);
                }
                // ---- the three special moves
                "fx_stop_end" => {
                    note(mix, r + 7, 0.2, 1.0, t, 0.22, 0.0)?;
                    mix.place("fx", &Sig::Mono(synth::thud(0.16, 300.0, 120.0, seed)), t, 0.16, 0.0);
                }
                "mute" => {
                    // the pressure builds: a muted note that climbs
                    let secs = event_number(H, e, 3)?;
                    for j in 0..4 {
                        stab(
                            mix,
                            low + 2 * j,
                            0.12,
                            t + secs * f64::from(j) / 4.0,
                            0.12 + 0.03 * f64::from(j),
                            0.0,
                        )?;
                    }
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(secs.max(0.1), 200.0, 1800.0, true, seed)),
                        t,
                        0.1,
                        0.0,
                    );
                }
                "plug" => stab(mix, r + 12, 0.1, t, 0.16, 0.0)?,
                "plug_out" => {
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.12, 800.0, 4000.0, true, seed)),
                        t,
                        0.1,
                        0.0,
                    );
                    if event_int(H, e, 5)? == 1 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.2, 240.0, 90.0, seed)), t, 0.24, 0.0);
                        stab(mix, r + 7, 0.2, t, 0.2, 0.0)?;
                    }
                }
                "fx_squeeze" => {
                    stab(mix, r + 5, 0.1, t, 0.15, 0.0)?;
                    mix.place("fx", &Sig::Mono(synth::thud(0.1, 320.0, 160.0, seed)), t, 0.1, 0.0);
                }
                "ripdash" => {
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.3, 300.0, 2000.0, true, seed)),
                        t,
                        0.08,
                        0.0,
                    );
                }
                "rip_go" => {
                    // the rip: eight harmonics, up on the way out and down on the way back
                    let (n, dur) = (event_int(H, e, 3)?, event_number(H, e, 8)?);
                    for j in 0..8_usize {
                        let m = low + rungs[if n == 0 { j } else { 7 - j }];
                        let last = j == 7;
                        let at = t + dur * j as f64 / 8.0;
                        note(
                            mix,
                            m,
                            if last { 0.3 } else { 0.06 },
                            1.0,
                            at,
                            if last { 0.26 } else { 0.15 },
                            0.0,
                        )?;
                    }
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(dur.max(0.1) + 0.1, 500.0, 7000.0, n == 0, seed)),
                        t,
                        0.14,
                        0.0,
                    );
                }
                "wall" => {
                    // a swelling low note with a fifth over it, for as long as the wall crosses
                    let (secs, speed) = (event_number(H, e, 6)?, event_number(H, e, 7)?);
                    let cross = 6.0 / speed.max(0.1);
                    note(mix, low - 5, secs, 0.6, t, 0.14, 0.0)?;
                    for j in 0..4 {
                        let at = t + secs + cross * f64::from(j) / 4.0;
                        note(
                            mix,
                            low,
                            cross / 4.0 + 0.1,
                            0.7 + 0.1 * f64::from(j),
                            at,
                            0.15 + 0.03 * f64::from(j),
                            -0.2,
                        )?;
                        note(
                            mix,
                            low + 7,
                            cross / 4.0 + 0.1,
                            0.7 + 0.1 * f64::from(j),
                            at,
                            0.1 + 0.03 * f64::from(j),
                            0.2,
                        )?;
                    }
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(cross, 200.0, 2600.0, true, seed)),
                        t + secs,
                        0.1,
                        0.0,
                    );
                }
                "fx_wall_pass" => {
                    if event_int(H, e, 4)? == 1 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.45, 150.0, 45.0, seed)), t, 0.36, 0.0);
                        mix.place("fx", &Sig::Mono(synth::crash(0.4)), t, 0.08, 0.0);
                    } else if event_int(H, e, 3)? == 1 {
                        mix.place("fx", &Sig::Mono(synth::chime(f64::from(r + 24), 0.3)), t, 0.1, 0.0);
                    }
                }
                "fx_pin" => {
                    let n = event_int(H, e, 3)? as i32;
                    note(mix, r + 7 + 2 * n, 0.12, 1.0, t, 0.2, 0.0)?;
                    mix.place("fx", &Sig::Mono(synth::thud(0.22, 220.0, 80.0, seed)), t, 0.26, 0.0);
                }
                "fx_sec_tell" => {
                    // every player comes in on its own note of the chord and holds it until it fires
                    let (i, secs) = (event_int(H, e, 3)?, event_number(H, e, 5)?);
                    if i < 4 {
                        note(mix, chord[i as usize], secs, 0.7, t, 0.15, (i as f64 - 1.5) * 0.35)?;
                    } else if i == 4 {
                        for (j, m) in chord.into_iter().enumerate() {
                            note(mix, m, secs, 0.8, t, 0.13, (j as f64 - 1.5) * 0.35)?;
                        }
                    }
                }
                "sec_blast" => {
                    let i = event_int(H, e, 3)?;
                    if i < 4 {
                        note(mix, chord[i as usize] + 12, 0.25, 1.0, t, 0.24, (i as f64 - 1.5) * 0.35)?;
                        mix.place("fx", &Sig::Mono(synth::thud(0.3, 190.0, 60.0, seed)), t, 0.26, 0.0);
                    } else if i == 4 {
                        for (j, m) in chord.into_iter().enumerate() {
                            note(mix, m + 12, 0.6, 1.0, t, 0.2, (j as f64 - 1.5) * 0.35)?;
                        }
                        mix.place("fx", &Sig::Mono(synth::thud(0.5, 140.0, 40.0, seed)), t, 0.4, 0.0);
                        mix.place("fx", &Sig::Mono(synth::crash(0.5)), t, 0.1, 0.0);
                    }
                }
                "tubing" => {
                    let secs = event_number(H, e, 3)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(secs.max(0.1), 3000.0, 300.0, false, seed)),
                        t,
                        0.14,
                        0.0,
                    );
                }
                "tube_in" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.2, 240.0, 90.0, seed)), t, 0.22, 0.0);
                    let ride = event_number(H, e, 3)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(ride.max(0.1), 250.0, 900.0, true, seed)),
                        t,
                        0.07,
                        0.0,
                    );
                }
                "fx_valve" => {
                    // every valve it passes is a step down: a tone, a half, a tone and a half, then all three
                    let n = event_int(H, e, 3)?.clamp(1, 4) as usize;
                    note(mix, r + 12 - [2, 3, 5, 6][n - 1], 0.14, 1.0, t, 0.22, 0.0)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(clank(f64::from(r + 24), seed, CLANK_DUR, &CLANK_DECAYS)?),
                        t,
                        0.1,
                        0.0,
                    );
                }
                "tube_out" => {
                    note(mix, r + 12, 0.4, 1.0, t, 0.3, 0.0)?;
                    note(mix, r + 7, 0.4, 1.0, t, 0.18, 0.0)?;
                    mix.place("fx", &Sig::Mono(synth::thud(0.4, 160.0, 50.0, seed)), t, 0.34, 0.0);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.3, 500.0, 6000.0, true, seed)),
                        t,
                        0.14,
                        0.0,
                    );
                }
                _ => {}
            }
        }
        Ok(())
    }
}

impl Sound for HornSound {
    fn k(&self) -> usize {
        self.k
    }

    /// A heavy hit calls `M.bed.boom` without asking when the bed has no `trailer_hit` (`horn.py` 709 to 712).
    fn bed_calls(&self) -> &'static [BedHook] {
        &[BedHook::Boom]
    }

    /// STOPPED HORN plays the fight file's `HORN THEME` line when it has one.
    fn extra_lines(&self) -> &'static [&'static str] {
        &["HORN THEME"]
    }

    /// #34's horn bus.
    fn bus_gain(&self) -> f64 {
        1.25
    }

    fn send(&self) -> f64 {
        0.55
    }

    /// The calls D4 to D5 and their horn harmonics.
    fn band(&self) -> (f64, f64) {
        (250.0, 2500.0)
    }

    /// #34's `colour()`: `cut0=70, cut_span=420, drive=4.5`.
    fn colour_args(&self) -> ColourArgs {
        ColourArgs {
            cut0: 70.0,
            cut_span: 420.0,
            drive: 4.5,
            ..ColourArgs::default()
        }
    }

    /// A hunting call: two horns in fifths, a leap up a fifth (D4 to A4 in D), or the fight file's title hits.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let bus = self.bus(ctx);
        let r = self.tonic(ctx);
        let notes: Vec<(f64, i32, f64)> = match ctx.ff.music.title_hits.get(self.name(ctx)) {
            Some(hits) if !hits.is_empty() => hits
                .iter()
                .enumerate()
                .map(|(j, &m)| (0.15 * j as f64, m, if j + 1 < hits.len() { 0.14 } else { 0.42 }))
                .collect(),
            _ => vec![(0.0, r, 0.14), (0.15, r + 7, 0.42)],
        };
        for (dt, m, d) in notes {
            mix.place(&bus, &Sig::Mono(self.horn(ctx, m, d, 1.0, None)?), t + dt, 0.32, 0.0);
            let low = if m - 7 >= 55 { m - 7 } else { m - 5 };
            mix.place(&bus, &Sig::Mono(self.horn(ctx, low, d, 0.85, None)?), t + dt, 0.18, 0.0);
        }
        Ok(())
    }

    /// Two horns on each count, the root and the third of the count-in's chord (#34: A4 and C#5 over A).
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let ch = ctx
            .harmony
            .chords
            .get(1)
            .ok_or_else(|| MusicError::new(H, "the episode has no bar 1 to count in on"))?;
        let r = ctx.harmony.root_above(ch, 65).map_err(bad)?;
        let pcs = ctx.harmony.chord_pcs(ch).map_err(bad)?;
        let (Some(&p0), Some(&p1)) = (pcs.first(), pcs.get(1)) else {
            return Err(MusicError::new(H, format!("the chord {ch:?} has no third")));
        };
        let third = r + (p1 - p0).rem_euclid(12);
        for (tc, _) in ctx.show.grid.count.iter().take(3) {
            mix.place(&bus, &Sig::Mono(self.horn(ctx, r, 0.22, 1.0, None)?), *tc, 0.22, 0.0);
            mix.place(
                &bus,
                &Sig::Mono(self.horn(ctx, third, 0.22, 0.9, None)?),
                *tc,
                0.14,
                0.0,
            );
        }
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, bed: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        let (beat, s16) = (grid.beat, grid.s16);
        let name = self.name(ctx).to_string();
        let cfg = ctx.cfg[k];
        // call id -> (time, midi): the echoes repeat it
        let mut call_note: std::collections::BTreeMap<i64, (f64, i32)> = std::collections::BTreeMap::new();
        // Composer 2: where the composer wrote the horn's part, the player plays its notes; the echoes repeat the
        // written note of their call, a landed blast keeps its thump, and the special moves their sounds
        let written = ctx.writes(&name);
        for e in &ctx.rec.events {
            let t = e.t;
            if t > ctx.show.t_ko + 0.01 {
                break;
            }
            let mine = e.who() == Some(k);
            match e.kind.as_str() {
                "echo" if mine => {
                    let (j, call) = (event_int(H, e, 3)?, event_int(H, e, 4)?);
                    let tq = ctx.q16(t);
                    let pan = pan_of(event_number(H, e, 5)?);
                    if j == 0 && written {
                        if let Some(m) = ctx.written_at(&name, tq) {
                            call_note.insert(call, (tq, m));
                        }
                    } else if j == 0 {
                        // the call: a round, mellow horn note on the beat
                        let m = ctx.line_at(&name, tq)?.ok_or_else(|| rest("its line", tq))?;
                        call_note.insert(call, (tq, m));
                        let hp = ctx.hp_at(k, t) / 100.0;
                        // sparse when hurt
                        if h01(&[round_half_even(tq / s16), 3.0]) < 0.5 * dmath::pow(1.0 - hp, 1.6) {
                            continue;
                        }
                        // the note it sounds (sound upgrade: under Composed the one `play_line` hands this call, which
                        // its echoes then repeat; under Classic the line's note, as above)
                        let m = ctx.play_line(&name, tq)?.unwrap_or(m);
                        call_note.insert(call, (tq, m));
                        let one = ctx.one_voice(&name);
                        let x = self.horn(ctx, m, 0.55 * beat, 0.8, None)?;
                        let (sig, g, lead) = self.tone(ctx, &x, t, 1.0)?;
                        mix.note(&bus, &Sig::Mono(sig), tq, 0.24 * g, pan, one);
                        if lead > 0.04 {
                            // the leader: a horn a sixth below (its own harmony)
                            let under = ctx
                                .harmony
                                .chord_tones(m - 9, m - 3, ctx.harmony.chord_at(tq))
                                .map_err(bad)?;
                            if let Some(&low) = under.last() {
                                let x = self.horn(ctx, low, 0.55 * beat, 0.65, None)?;
                                let sig = self.tone(ctx, &x, t, 1.0)?.0;
                                mix.note(&bus, &Sig::Mono(sig), tq, 0.10 * g, pan, one);
                            }
                        }
                    } else if let Some(&(_, m)) = call_note.get(&call) {
                        // an echo: the same note, quieter and darker each time (its ghost's answer: it rings over
                        // the horn's own next call, so it is not one of the horn's one-voice notes)
                        let x = self.horn(ctx, m, 0.4 * beat, 0.6, None)?;
                        let x = synth::lp(&x, 2600.0 / dmath::pow(1.55, j as f64), FILTER_O);
                        let sig = self.tone(ctx, &x, t, 0.5)?.0;
                        mix.place(&bus, &Sig::Mono(sig), tq, 0.26 * dmath::pow(0.56, j as f64), pan);
                    }
                }
                "hit" if mine && event_is_str(H, e, 7, "echo")? => {
                    // a blast lands: a brighter stab up the chord
                    let tq = ctx.q16(t);
                    if written {
                        let pan = pan_of(event_number(H, e, 5)?);
                        let thump = synth::thud(0.2, 160.0, 70.0, noise_seed(H, t * 11.0)?);
                        let g = if event_int(H, e, 8)? == 0 { 0.06 } else { 0.04 };
                        mix.place("fx", &Sig::Mono(thump), tq, g, pan);
                        continue;
                    }
                    let ct = ctx.harmony.chord_tones(65, 79, ctx.harmony.chord_at(tq)).map_err(bad)?;
                    if ct.is_empty() {
                        return Err(MusicError::new(H, "the chord has no tone from F4 to G5"));
                    }
                    let sub = event_int(H, e, 8)?;
                    // ct[(int(e[8]) + int(_h01_34(t, 5) * 3)) % len(ct)]
                    let at = imod_py(sub + (h01(&[t, 5.0]) * 3.0) as i64, ct.len() as i64);
                    let mut m = ct[at as usize];
                    if ctx.composed_on()
                        && let Some(own) = ctx.play_line(&name, tq)?
                    {
                        // sound upgrade: under Composed the stab is the written line's note at the hit, in the
                        // stab's own octave (F4 to E5), not a pick from the chord
                        m = 65 + (own - 65).rem_euclid(12);
                    }
                    let pan = pan_of(event_number(H, e, 5)?);
                    let call = sub == 0;
                    // a short accent on top of the call: it does not end the horn's note
                    let sig = self.tone(ctx, &self.horn(ctx, m, 0.1, 0.9, None)?, t, 1.0)?.0;
                    mix.place(&bus, &Sig::Mono(sig), tq, if call { 0.12 } else { 0.08 }, pan);
                    let thump = synth::thud(0.2, 160.0, 70.0, noise_seed(H, t * 11.0)?);
                    mix.place("fx", &Sig::Mono(thump), tq, if call { 0.06 } else { 0.04 }, pan);
                }
                "echo_grow" if mine => {
                    // a new ghost peels off: a soft copper shimmer
                    let tq = ctx.q16(t);
                    let m = ctx.line_at(&name, tq)?.ok_or_else(|| rest("its line", tq))?;
                    mix.place("fx", &Sig::Mono(synth::chime(f64::from(m + 24), 0.6)), tq, 0.025, 0.0);
                }
                "flick_wind" if mine => {
                    // FINAL FLICK: the glove bursts out, winds up
                    let tq = ctx.q16(t);
                    let t_hit = event_number(H, e, 3)?;
                    mix.place("fx", &Sig::Mono(boing(noise_seed(H, t * 7.0)?)), tq, 0.16, 0.0);
                    mix.place("fx", &Sig::Mono(slide_whistle(t_hit - tq)?), tq, 0.035, 0.0);
                    let swish = synth::whoosh(t_hit - tq, 300.0, 4000.0, true, WHOOSH_SEED);
                    mix.place("fx", &Sig::Mono(swish), tq, 0.08, 0.0);
                }
                "flick" if mine => {
                    // ... and flicks: THWACK
                    let ts = e.t;
                    mix.place("fx", &Sig::Mono(snap(noise_seed(H, ts * 13.0)?)), ts, 0.30, 0.0);
                    let swish = synth::whoosh(0.25, 800.0, 7000.0, false, WHOOSH_SEED);
                    mix.place("fx", &Sig::Mono(swish), ts - 0.02, 0.14, 0.0);
                    if event_int(H, e, 3)? != 0 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.7, 140.0, 34.0, THUD_SEED)), ts, 0.6, 0.0);
                        self.heavy(ctx, bed, mix, ts, 0.55, 81, Some(0.9), 0.22)?;
                    }
                }
                "hit" if mine && event_is_str(H, e, 7, "flick_rope")? => {
                    // flung into the ropes: the heavy one
                    let ts = e.t;
                    let pan = pan_of(event_number(H, e, 5)?);
                    mix.place("fx", &Sig::Mono(synth::thud(0.6, 85.0, 36.0, THUD_SEED)), ts, 0.55, pan);
                    self.heavy(ctx, bed, mix, ts, 0.45, 83, None, 0.0)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(clank(70.0, 12, CLANK_DUR, &CLANK_DECAYS)?),
                        ts,
                        0.08,
                        0.0,
                    );
                }
                "ability" if mine => {
                    let tq = ctx.q16(t);
                    let is = |name: &str| event_is_str(H, e, 3, name);
                    if is(&cfg.unlock1.name)? {
                        // STOPPED HORN: the brassy, buzzing stopped tone
                        let m = self.theme_at(ctx, tq)?.ok_or_else(|| rest("its theme", tq))?;
                        let x = self.stopped_horn(ctx, m, beat * 1.5)?;
                        mix.place(&bus, &Sig::Mono(x), tq, 0.18, 0.0);
                        let beats = cfg.unlock1.get("dur_beats").ok_or_else(|| {
                            MusicError::new(H, "STOPPED HORN's ability has no dur_beats (Python raises)")
                        })?;
                        let n = samples(H, beats * beat)?;
                        let air = synth::bp(&synth::noise(4, n), 3000.0, 9000.0, FILTER_O);
                        let env = synth::adsr(n, 0.05, 0.2, 0.5, 0.4);
                        let buzz: Vec<f64> = air.iter().zip(&env).map(|(a, b)| a * b).collect();
                        mix.place("fx", &Sig::Mono(buzz), tq, 0.02, 0.0);
                    } else if is(&cfg.unlock2.name)? {
                        // HORN RIP: up the harmonic series of the bar's root (partials 4 5 6 7 8)
                        let root = ctx.harmony.root_above(ctx.harmony.chord_at(tq), 45).map_err(bad)?;
                        let mut ms: Vec<i32> = [24, 28, 31, 34, 36].iter().map(|iv| root + iv).collect();
                        while ms.iter().copied().max().is_some_and(|top| top > 77) {
                            ms.iter_mut().for_each(|m| *m -= 12);
                        }
                        let last_j = ms.len() - 1;
                        for (j, &m) in ms.iter().enumerate() {
                            let last = j == last_j;
                            let x = self.horn(ctx, m, if last { 0.6 } else { 0.07 }, 0.95, None)?;
                            let x = if last { vibrato(&x, 0.4, 5.5, 0.15)? } else { x };
                            let x = gliss(&x, 2.0, 0.03)?;
                            let sig = self.tone(ctx, &x, t, 1.0)?.0;
                            let at = tq + j as f64 * s16 / 2.0;
                            mix.place(&bus, &Sig::Mono(sig), at, if last { 0.26 } else { 0.17 }, 0.0);
                        }
                        let swish = synth::whoosh(0.35, 500.0, 6000.0, true, WHOOSH_SEED);
                        mix.place("fx", &Sig::Mono(swish), tq, 0.06, 0.0);
                    } else if is(&cfg.low.name)? {
                        // FINAL FLICK: a horn fanfare over the wind-up
                        let r = self.tonic(ctx);
                        for (bt, m, d) in [(0.0, r, 0.25), (0.25, r + 7, 0.25), (0.5, r + 12, 0.5)] {
                            let at = tq + bt * beat;
                            mix.place(&bus, &Sig::Mono(self.horn(ctx, m, d * beat, 1.0, None)?), at, 0.28, 0.0);
                            let low = if m - 5 >= 57 { m - 5 } else { m };
                            mix.place(
                                &bus,
                                &Sig::Mono(self.horn(ctx, low, d * beat, 0.8, None)?),
                                at,
                                0.13,
                                0.0,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        self.lab(ctx, mix)?;
        self.lab2(ctx, mix)?;
        self.lab3(ctx, mix)
    }

    /// A falling wail over clattering tubing.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t_hs = ctx.show.t_hs;
        let x = self.horn(ctx, on_scale(ctx, 69), 0.9, 1.0, Some(1.3))?;
        let x = gliss(&x, -12.0, 0.9)?;
        // * np.linspace(1, 0.3, len(x))
        let n = x.len();
        let step = if n > 1 { (0.3 - 1.0) / (n - 1) as f64 } else { 0.0 };
        let wail: Vec<f64> = x
            .iter()
            .enumerate()
            .map(|(i, &v)| v * if i + 1 == n { 0.3 } else { i as f64 * step + 1.0 })
            .collect();
        mix.place(&self.bus(ctx), &Sig::Mono(wail), t_hs, 0.22, 0.0);
        for (j, m) in [86, 81, 91, 77, 84, 89].into_iter().enumerate() {
            let jf = j as f64;
            let ring = clank(f64::from(m), 20 + j as u64, CLANK_DUR, &CLANK_DECAYS)?;
            let at = t_hs + 0.09 * jf + 0.04 * h01(&[jf, 4.0]);
            mix.place("fx", &Sig::Mono(ring), at, 0.08, (jf - 2.5) / 6.0);
        }
        Ok(())
    }

    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let r = self.tonic(ctx);
        for (m, g) in [(r, 0.26), (r + 7, 0.22), (r + 12, 0.2)] {
            mix.place("solo", &Sig::Mono(self.horn(ctx, m, 1.0, 1.0, Some(1.5))?), tw, g, 0.0);
        }
        Ok(())
    }

    /// Its solo (the fight file's): it stops at the reassembly.
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        // Composer 2: a written horn's solo is the player's
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        let grid = &ctx.show.grid;
        for (bt, m, d) in ctx.solo(self.name(ctx))? {
            let ts = t0 + bt * grid.beat;
            // a late K.O. leaves less room: stop at the reassembly
            if ts > grid.t_reassemble - 0.05 {
                break;
            }
            let x = self.horn(ctx, m, d * grid.beat * 0.95, 0.95, None)?;
            mix.place("solo", &Sig::Mono(x), ts, 0.44, 0.0);
        }
        Ok(())
    }

    /// Its pieces fly home as a rising call.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        let r = self.tonic(ctx);
        let run: Vec<i32> = [0, 3, 7, 8, 12, 15].iter().map(|iv| r + iv).collect();
        let n = run.len() as f64;
        for (j, &m) in run.iter().enumerate() {
            let tj = ctx.q16(grid.t_reassemble + (grid.t_glide - grid.t_reassemble) * j as f64 / n);
            mix.place(&bus, &Sig::Mono(self.horn(ctx, m, 0.12, 0.7, None)?), tj, 0.14, 0.0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The part's own sounds: their lengths at 48 kHz, seeded where they hold noise.
    #[test]
    fn the_flicks_noises_have_their_lengths() {
        assert_eq!(snap(3).len(), 2880);
        assert_eq!(snap(3), snap(3));
        assert_ne!(snap(3), snap(4));
        assert_eq!(boing(7).len(), 21_600);
        let w = slide_whistle(0.45).expect("a whistle");
        assert_eq!(w.len(), 21_600);
        assert_eq!(w[0], 0.0, "it fades in");
        assert!(slide_whistle(f64::NAN).is_err());
        let x: Vec<f64> = (0..4800).map(|i| dmath::sin(i as f64 * 0.05)).collect();
        let s = stopped(&x);
        assert_eq!(s.len(), x.len());
        assert!(s.iter().all(|v| v.abs() < 2.0));
    }

    /// `pan_of` holds the pan to 0.6 either way.
    #[test]
    fn a_pan_is_held_to_six_tenths() {
        assert_eq!(pan_of(7.0), 0.6);
        assert_eq!(pan_of(-7.0), -0.6);
        assert_eq!(pan_of(1.75), 0.5);
    }
}

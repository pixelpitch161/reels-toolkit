//! VIOLIN's part in the score, from #42's `audio.py` (its VIOLIN section, 425 to 502, and the helpers `bow_note`
//! 110, `scratch` 142, `pizz` 150, `squeal` 162, as #28 made them). A quick port (ruling M4-R16): the episode's
//! ideas on the Studio's music context, not its samples.
//!
//! The bow's turns play the line: every quarter turn of the spinning bow (`RUN['TH']`) is a bowed note on the next
//! 16th, held until the next one (1 to 8 sixteenths), thinner and dirtier as it loses, with rosin scratch when it is
//! hurt and a double stop a sixth below while it leads. A landed bow climbs the scale with an accent; a landed dart is
//! a pluck; PIZZICATO plucks a rising run on the 16ths; TREMOLO shivers in 32nds over the line; SCREECH is the
//! beginner-violin squeal with a high scraped note.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::{self, py_max, round_nd};
use bf_core::recording::Array;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples, Thinner, event_int, event_is_str, noise_seed};
use bf_sound::synth::{self, FILTER_O, clip};
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Mute, Play, Technique};

/// The name the part's errors carry.
const H: &str = "VIOLIN";

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// `int(x * SR)`.
fn samples(seconds: f64) -> usize {
    (py_max(0.0, seconds) * SRF) as usize
}

/// `scratch(dur, seed)`: bow scratch, rosin noise, band-limited, gritty.
fn scratch(dur: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let x = synth::bp(&synth::noise(seed, n), 1800.0, 7000.0, FILTER_O);
    let env = synth::expenv(n, dur * 0.4, 0.004);
    let tt = synth::tt(n);
    x.iter()
        .zip(&env)
        .zip(&tt)
        .map(|((v, e), &t)| {
            let s = dmath::sin(2.0 * PI * 37.0 * t);
            v * (1.0 + 0.8 * s.signum() * f64::from(u8::from(s != 0.0))) * e
        })
        .collect()
}

/// The built instrument `inst`'s pizzicato of `m` (voice `pp`), as long as it rings, at the level of a kit's own pluck:
/// [`MusicCtx::note_played`] (the voice's own level at `vel`, its repeats taking turns) less the series' gain. A
/// `mute` of [`Mute::Choked`] is the kit's muted pluck, damped short.
pub(crate) fn built_pluck(
    ctx: &MusicCtx,
    pp: &str,
    inst: &bf_sound::voice::engine2::Instrument,
    m: i32,
    vel: f64,
    mute: Mute,
) -> Samples {
    let play = Play {
        technique: Technique::Pizzicato,
        mute,
        ..Play::plain(
            f64::from(m),
            if mute == Mute::Choked { 0.12 } else { 0.3 },
            round_nd(vel, 2),
        )
    };
    let g = ctx.inst_gain(pp)?;
    let x = ctx.note_played(pp, &play, round_nd(inst.natural(&play), 2))?;
    Ok(x.iter().map(|v| if g > 0.0 { v / g } else { 0.0 }).collect())
}

/// `pizz(m, vel)`: a plucked string with a little wooden body.
fn pizz(m: i32, vel: f64) -> Vec<f64> {
    let n = samples(0.5);
    let f = synth::mtof(f64::from(m));
    let body = synth::bp(&synth::noise(m.unsigned_abs().into(), n), 800.0, 3000.0, FILTER_O);
    let x: Vec<f64> = synth::tt(n)
        .iter()
        .zip(&body)
        .map(|(&t, &b)| {
            let w = 2.0 * PI * f * t;
            (dmath::sin(w)
                + 0.5 * dmath::sin(2.0 * w) * dmath::exp(-t / 0.05)
                + 0.25 * dmath::sin(3.0 * w) * dmath::exp(-t / 0.03))
                * dmath::exp(-t / 0.16)
                + 0.15 * b * dmath::exp(-t / 0.01)
        })
        .collect();
    synth::lp(&x, 4500.0, FILTER_O).iter().map(|v| v * vel).collect()
}

/// `squeal(dur)`: SCREECH, a wobbling, scratchy whistle sliding up.
fn squeal(dur: f64) -> Vec<f64> {
    let n = samples(dur);
    let tt = synth::tt(n);
    let (mut p1, mut p2) = (0.0, 0.0);
    let x: Vec<f64> = tt
        .iter()
        .map(|&t| {
            let sq = dmath::sin(2.0 * PI * 3.1 * t);
            let f = 2300.0 + 500.0 * dmath::sin(2.0 * PI * 6.5 * t) + 900.0 * t + 300.0 * sq.signum();
            p1 += f;
            p2 += f * 2.02;
            let v = dmath::sin(2.0 * PI * p1 / SRF) + 0.35 * dmath::sin(2.0 * PI * p2 / SRF);
            dmath::tanh(2.8 * v) * clip(t / 0.03, 0.0, 1.0) * dmath::exp(-t / (dur * 0.55))
        })
        .collect();
    let s = scratch(dur, 13);
    synth::bp(&x, 700.0, 8000.0, FILTER_O)
        .iter()
        .zip(&s)
        .map(|(a, b)| a + 0.5 * b)
        .collect()
}

/// A rush of air: band-passed noise that swells in and dies, `dur` long, centred near `f` Hz.
fn whoosh(dur: f64, f: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let x = synth::bp(&synth::noise(seed, n), f * 0.5, f * 1.6, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&x)
        .map(|(&t, v)| {
            let u = t / dur;
            v * dmath::sin(PI * u.min(1.0)) * dmath::sin(PI * u.min(1.0))
        })
        .collect()
}

/// Glass shattering: a crack of bright noise and a shower of high pings that scatter over a quarter second.
fn glass(seed: u64) -> Vec<f64> {
    let dur = 0.9;
    let n = samples(dur);
    let crack = synth::hp(&synth::noise(seed, n), 3500.0, FILTER_O);
    let env = synth::expenv(n, 0.05, 0.001);
    let mut x: Vec<f64> = crack.iter().zip(&env).map(|(a, e)| a * e * 0.8).collect();
    let tt = synth::tt(n);
    for j in 0..16u64 {
        let r = |i: u64| (dmath::sin((seed + j * 7 + i) as f64 * 12.9898) * 43_758.545_3).rem_euclid(1.0);
        let f = 2600.0 + 5200.0 * r(1);
        let t0 = 0.22 * r(2) * r(2);
        let dec = 0.04 + 0.2 * r(3);
        let a = 0.25 + 0.3 * r(4);
        for (i, &t) in tt.iter().enumerate() {
            if t >= t0 {
                let u = t - t0;
                x[i] += a * dmath::sin(2.0 * PI * f * u) * dmath::exp(-u / dec);
            }
        }
    }
    x
}

/// A bright metal ping (a blade's clash).
fn ping(f: f64, dur: f64) -> Vec<f64> {
    let n = samples(dur);
    synth::tt(n)
        .iter()
        .map(|&t| {
            (dmath::sin(2.0 * PI * f * t) + 0.5 * dmath::sin(2.0 * PI * f * 2.71 * t) * dmath::exp(-t / 0.03))
                * dmath::exp(-t / (dur * 0.3))
        })
        .collect()
}

/// VIOLIN's part.
#[derive(Clone, Copy, Debug)]
pub struct ViolinSound {
    k: usize,
}

impl ViolinSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> ViolinSound {
        ViolinSound { k }
    }

    /// A little to its own side.
    fn pan(&self) -> f64 {
        if self.k == 0 { -0.2 } else { 0.2 }
    }

    /// A pizzicato: under the Composed arrangement the VIOLIN's built instrument's (Vn3), at the level of the kit's
    /// own pluck (the voice's level, less the series' gain); under Classic the kit's [`pizz`].
    fn pluck(&self, ctx: &MusicCtx, m: i32, vel: f64) -> Samples {
        let pp = &ctx.cfg[self.k].pp;
        match ctx.engine2_of(pp) {
            Some(inst) => built_pluck(ctx, pp, inst, m, vel, Mute::Open),
            None => Ok(pizz(m, vel)),
        }
    }

    /// `bow_note(m, n16, vel)`: a bowed note held for `n16` sixteenths.
    fn bow_note(&self, ctx: &MusicCtx, m: i32, n16: f64, vel: f64) -> Samples {
        let dur = round_nd(py_max(0.07, n16 * ctx.show.grid.s16 * 0.92), 3);
        let x = ctx.note(
            &ctx.cfg[self.k].pp,
            f64::from(m),
            dur,
            round_nd(dur + 0.25, 2),
            round_nd(vel, 1),
        )?;
        Ok(x.to_vec())
    }

    /// `m` moved by octaves into `lo..=hi`.
    fn fit(m: i32, lo: i32, hi: i32) -> i32 {
        let mut m = m;
        while m > hi {
            m -= 12;
        }
        while m < lo {
            m += 12;
        }
        m
    }

    /// The line's note at `t` in its register (the chord's tone near the middle of it on a rest).
    fn line(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        let (lo, hi) = ctx.cfg[self.k].register;
        match ctx.line_at(self.name(ctx), t)? {
            Some(m) => Ok(Self::fit(m, lo, hi - 7)),
            None => {
                let tones = ctx
                    .harmony
                    .chord_tones(lo + 7, hi - 7, ctx.harmony.chord_at(t))
                    .map_err(bad)?;
                Ok(tones.first().copied().unwrap_or(lo + 12))
            }
        }
    }

    /// The note a bowed note sounds at `t`: as [`ViolinSound::line`], read through [`MusicCtx::play_line`] (sound
    /// upgrade: under Composed the note is counted there, and in a moving style it is never the note bowed before
    /// it).
    fn sounded(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        let (lo, hi) = ctx.cfg[self.k].register;
        match ctx.play_line(self.name(ctx), t)? {
            Some(m) => Ok(Self::fit(m, lo, hi - 7)),
            None => self.line(ctx, t),
        }
    }

    /// The chord tones from A4 to A6 at `t` (the plucks' pitches).
    fn plucks(&self, ctx: &MusicCtx, t: f64) -> Result<Vec<i32>, MusicError> {
        let ms = ctx.harmony.chord_tones(69, 93, ctx.harmony.chord_at(t)).map_err(bad)?;
        if ms.is_empty() {
            return Err(MusicError::new(H, "the chord has no tones from A4 to A6"));
        }
        Ok(ms)
    }

    /// The times the bow passes each quarter turn, from `RUN['TH']` (its total turning, unwrapped).
    fn quarter_turns(&self, ctx: &MusicCtx) -> Vec<f64> {
        let Some(Array::F64 { shape, data }) = ctx.rec.arrays.get("TH") else {
            return Vec::new();
        };
        if shape.len() != 2 || shape[1] != 2 {
            return Vec::new();
        }
        let th: Vec<f64> = data.iter().skip(self.k).step_by(2).copied().collect();
        let (t0, fps) = (ctx.show.grid.t_fight, ctx.show.grid.fps);
        let mut out = Vec::new();
        let (mut phi, mut kq) = (0.0, 1.0);
        for i in 1..th.len() {
            let d = py::wrap_pi(th[i] - th[i - 1]).abs();
            let prev = phi;
            phi += d;
            while phi >= kq * PI / 2.0 {
                let u = (kq * PI / 2.0 - prev) / py_max(1e-9, phi - prev);
                out.push(t0 + (i as f64 - 1.0 + u) / f64::from(fps));
                kq += 1.0;
            }
        }
        out
    }

    /// The rework's round-1 try-outs (`bf_sim::brain::violin`), played: every move is the violin's own sound,
    /// bowed, plucked or scraped, in the fight's key.
    #[allow(clippy::too_many_lines)]
    fn lab(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let s16 = ctx.show.grid.s16;
        let climb = ctx.harmony.scale_notes(67, 96, None).map_err(bad)?;
        let step = |m: i32, n: usize| -> i32 {
            let i = climb.iter().position(|&c| c >= m).unwrap_or(0);
            climb
                .get((i + n).min(climb.len().saturating_sub(1)))
                .copied()
                .unwrap_or(m)
        };
        let any = self.mine(ctx).any(|e| e.kind.starts_with("vl_"));
        if !any {
            return Ok(());
        }
        let mut saw = 0usize;
        for e in self.mine(ctx) {
            let (t, tq) = (e.t, ctx.q16(e.t));
            let kind = e.kind.as_str();
            let is_hit = |what: &str| kind == "hit" && event_is_str(H, e, 7, what).unwrap_or(false);
            if !kind.starts_with("vl_") && !kind.starts_with("hit") {
                continue;
            }
            if kind == "vl_pose" || kind.starts_with("vl_fx") || kind == "vl_seek" {
                continue;
            }
            let seed = noise_seed(H, t * 17.0)?;
            let m = self.line(ctx, tq)?;
            let bowed = |mix: &mut Mix, m: i32, n16: f64, vel: f64, at: f64, gain: f64| -> Played {
                let x = self.bow_note(ctx, m, n16, vel)?;
                mix.place(&bus, &Sig::Mono(x), at, gain, pan);
                Ok(())
            };
            let plucked = |mix: &mut Mix, m: i32, vel: f64, at: f64, gain: f64| -> Played {
                let x = self.pluck(ctx, m, vel)?;
                mix.place(&bus, &Sig::Mono(x), at, gain, pan);
                Ok(())
            };
            match kind {
                // BA1: a long stroke on the rope, a fifth over it, rosin under it; the note swells off as the wave
                "vl_stroke" => {
                    let dur = e.f(7);
                    let n16 = (dur / s16).round().max(2.0);
                    bowed(mix, m - 12, n16, 0.8, tq, 0.26)?;
                    bowed(mix, m - 5, n16, 0.6, tq, 0.12)?;
                    mix.place(&bus, &Sig::Mono(scratch(dur, seed)), tq, 0.05, pan);
                }
                "vl_wave" => {
                    let st = if e.fields.len() > 6 { e.i(8) } else { 0 };
                    match st {
                        // a tremolo: the same note, again and again, each a sixteenth
                        1 => bowed(mix, m, 1.0, 0.75, tq, 0.1)?,
                        // the four closing: each rope its own open string, G D A E
                        2 => {
                            let (ax, side) = (e.i(3), e.f(4));
                            let i = match (ax, side > 0.0) {
                                (1, false) => 0,
                                (0, true) => 1,
                                (1, true) => 2,
                                _ => 3,
                            };
                            bowed(mix, m - 12 + 7 * i, 6.0, 1.0, tq, 0.16)?;
                            if i == 0 {
                                mix.place("fx", &Sig::Mono(whoosh(1.0, 700.0, seed)), t, 0.2, 0.0);
                            }
                        }
                        // the crushing wave: low, torn, a long scrape under it
                        3 => {
                            bowed(mix, m - 24, 8.0, 1.0, tq, 0.3)?;
                            bowed(mix, m - 17, 8.0, 0.8, tq, 0.14)?;
                            mix.place(&bus, &Sig::Mono(scratch(1.6, seed)), tq, 0.12, pan);
                            mix.place("fx", &Sig::Mono(whoosh(1.6, 500.0, seed)), t, 0.22, 0.0);
                        }
                        _ => {
                            bowed(mix, m, 3.0, 1.0, tq, 0.24)?;
                            mix.place("fx", &Sig::Mono(whoosh(0.9, 900.0, seed)), t, 0.16, 0.0);
                        }
                    }
                }
                "vl_wave_hit" => {
                    let st = if e.fields.len() > 5 { e.i(5) } else { 0 };
                    if st == 1 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.2, 160.0, 70.0, seed)), t, 0.14, 0.0);
                    } else {
                        mix.place("fx", &Sig::Mono(synth::thud(0.4, 120.0, 45.0, seed)), t, 0.30, 0.0);
                        bowed(mix, m + 12, 1.0, 1.0, tq, 0.16)?;
                    }
                }
                // ---- round 2: PIZZICATO
                "vl_sling_wind" => {
                    let wind = e.f(5);
                    bowed(mix, m - 12, (wind / s16).round().max(1.0), 0.5, tq, 0.1)?;
                    mix.place(&bus, &Sig::Mono(scratch(wind + 0.2, seed)), t, 0.05, pan);
                }
                "vl_sling" => {
                    // the rope lets go: a deep twang, and the rush of the flight
                    plucked(mix, m - 12, 1.0, t, 0.36)?;
                    plucked(mix, m - 5, 0.8, t, 0.16)?;
                    mix.place("fx", &Sig::Mono(whoosh(0.4, 2000.0, seed)), t, 0.16, pan);
                }
                "vl_sling_hit" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.5, 110.0, 40.0, seed)), t, 0.38, 0.0);
                    bowed(mix, m + 12, 2.0, 1.0, tq, 0.18)?;
                }
                "vl_sling_land" => mix.place("fx", &Sig::Mono(synth::thud(0.25, 160.0, 60.0, seed)), t, 0.18, 0.0),
                "vl_pluck" => {
                    // five plucks up the scale
                    let i = e.i(3).max(0) as usize;
                    plucked(mix, step(m, 2 * i), 1.0, t, 0.28)?;
                }
                "vl_note_hit" => {
                    mix.place("fx", &Sig::Mono(ping(2800.0, 0.25)), t, 0.06, pan);
                    mix.place("fx", &Sig::Mono(synth::thud(0.2, 170.0, 70.0, seed)), t, 0.16, 0.0);
                }
                "vl_snap_wind" => mix.place(&bus, &Sig::Mono(scratch(e.f(6) + 0.1, seed)), t, 0.06, pan),
                "vl_snap" => {
                    // a snap pizzicato: the string slaps the wood, then zips round the ropes
                    plucked(mix, m - 12, 1.0, t, 0.38)?;
                    mix.place("fx", &Sig::Mono(synth::thud(0.15, 240.0, 90.0, seed)), t, 0.26, 0.0);
                    mix.place("fx", &Sig::Mono(whoosh(0.85, 3200.0, seed)), t, 0.1, 0.0);
                }
                "vl_slap" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.35, 130.0, 50.0, seed)), t, 0.3, 0.0);
                    plucked(mix, m + 7, 1.0, t, 0.2)?;
                }
                "vl_snap_meet" => {
                    plucked(mix, m, 1.0, t, 0.22)?;
                    plucked(mix, m + 12, 0.9, t, 0.16)?;
                    mix.place("fx", &Sig::Mono(synth::thud(0.25, 180.0, 70.0, seed)), t, 0.18, 0.0);
                }
                // ---- round 2: TREMOLO
                "vl_trem_end" => bowed(mix, m + 12, 2.0, 0.8, tq, 0.14)?,
                "vl_dstop" => {
                    mix.place("fx", &Sig::Mono(ping(1900.0, 0.3)), t, 0.07, pan);
                    plucked(mix, m + 12, 0.9, t, 0.16)?;
                }
                "vl_plate" => {
                    // the floor's note: higher for a finer pattern, glassy
                    let (n, mm) = (e.i(3), e.i(4));
                    let note = step(m, (n + mm) as usize);
                    bowed(mix, note, 2.0, 0.6, tq, 0.1)?;
                    let hz = 440.0 * dmath::pow(2.0, f64::from(note + 12 - 69) / 12.0);
                    mix.place("fx", &Sig::Mono(ping(hz, 0.5)), t, 0.04, pan);
                }
                "vl_plate_jump" => {
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::hp(&scratch(0.12, seed), 3000.0, FILTER_O)),
                        t,
                        0.06,
                        0.0,
                    );
                    mix.place("fx", &Sig::Mono(synth::thud(0.18, 90.0, 40.0, seed)), t, 0.1, 0.0);
                }
                "vl_plate_hit" => mix.place("fx", &Sig::Mono(synth::thud(0.3, 140.0, 55.0, seed)), t, 0.24, 0.0),
                // ---- round 2: SCREECH
                "vl_lap" => {
                    // up the four strings as it runs the ropes
                    let leg = e.f(4) / 4.0;
                    for i in 0..4 {
                        let at = ctx.q16(t + leg * f64::from(i));
                        bowed(mix, m - 12 + 7 * i, (leg / s16).round().max(1.0), 0.9, at, 0.14)?;
                    }
                }
                "vl_meet" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.7, 90.0, 30.0, seed)), t, 0.45, 0.0);
                    mix.place("fx", &Sig::Mono(glass(seed)), t, 0.12, 0.0);
                    bowed(mix, m, 4.0, 1.0, tq, 0.2)?;
                    bowed(mix, m + 7, 4.0, 1.0, tq, 0.16)?;
                    bowed(mix, m + 12, 4.0, 1.0, tq, 0.14)?;
                }
                "vl_crush" => {
                    let dur = e.f(6);
                    bowed(mix, m - 12, (dur / s16).round().max(2.0), 1.0, tq, 0.2)?;
                    mix.place(&bus, &Sig::Mono(scratch(dur, seed)), t, 0.14, pan);
                }
                "vl_break" => {
                    // the string goes: a crack, a high twang, and the two ends whistling through the air
                    plucked(mix, m + 24, 1.0, t, 0.3)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::hp(&scratch(0.08, seed), 2500.0, FILTER_O)),
                        t,
                        0.22,
                        0.0,
                    );
                    mix.place("fx", &Sig::Mono(synth::thud(0.3, 200.0, 80.0, seed)), t, 0.2, 0.0);
                    mix.place("fx", &Sig::Mono(whoosh(0.5, 1600.0, seed)), t, 0.14, pan);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::hp(&scratch(0.05, seed + 1), 3500.0, FILTER_O)),
                        t + 0.5,
                        0.24,
                        0.0,
                    );
                    mix.place("fx", &Sig::Mono(whoosh(0.5, 1300.0, seed + 2)), t + 0.5, 0.12, pan);
                }
                "vl_whip_hit" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.35, 130.0, 50.0, seed)), t, 0.32, 0.0);
                    bowed(mix, m + 12, 1.0, 1.0, tq, 0.14)?;
                }
                "vl_restring" => {
                    plucked(mix, m - 12, 0.8, t, 0.16)?;
                    plucked(mix, m, 0.9, t + 0.08, 0.16)?;
                }
                "vl_press" => mix.place(&bus, &Sig::Mono(scratch(e.f(5), seed)), t, 0.1, pan),
                "vl_slam" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.7, 85.0, 30.0, seed)), t, 0.46, 0.0);
                    bowed(mix, m - 12, 3.0, 1.0, tq, 0.22)?;
                }
                // BA2: the string's twang as it flies, the saw on it, the snap
                "vl_shot" => {
                    plucked(mix, m + 12, 1.0, t, 0.26)?;
                    mix.place("fx", &Sig::Mono(whoosh(0.3, 2400.0, seed)), t, 0.08, pan);
                }
                "vl_tie" => {
                    plucked(mix, m, 1.0, t, 0.22)?;
                    plucked(mix, m + 7, 0.9, t + 0.03, 0.18)?;
                }
                "hit" if is_hit("saw") => {
                    // up-bow, down-bow: the string sawn in sixteenths
                    let mm = if saw.is_multiple_of(2) { m } else { m + 7 };
                    saw += 1;
                    bowed(mix, mm, 1.0, 0.7, tq, 0.12)?;
                    mix.place(&bus, &Sig::Mono(scratch(0.05, seed)), tq, 0.04, pan);
                }
                "vl_yank" => {
                    plucked(mix, m + 19, 1.0, t, 0.3)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::hp(&scratch(0.08, seed), 2500.0, FILTER_O)),
                        t,
                        0.14,
                        pan,
                    );
                    mix.place("fx", &Sig::Mono(synth::thud(0.35, 140.0, 50.0, seed)), t, 0.26, 0.0);
                }
                "vl_cut" => plucked(mix, m - 12, 0.6, t, 0.14)?,
                // BA3: the note climbs as the enemy rings with it; the glass breaks
                "vl_res" if e.i(4) == 1 => {
                    let r = e.f(3);
                    let mm = step(m, (r / 2.0) as usize);
                    bowed(mix, mm, 1.0, 0.55 + 0.03 * r, tq, 0.08 + 0.008 * r)?;
                }
                "vl_shatter" => {
                    mix.place("fx", &Sig::Mono(glass(seed)), t, 0.22, 0.0);
                    mix.place("fx", &Sig::Mono(synth::thud(0.5, 110.0, 40.0, seed)), t, 0.26, 0.0);
                    bowed(mix, m + 12, 4.0, 1.0, tq, 0.2)?;
                }
                // BA4: the bow creaks as it is drawn, twangs as it looses
                "vl_draw" => {
                    let dur = e.f(3);
                    bowed(mix, m - 12, (dur / s16).round().max(2.0), 0.45, tq, 0.12)?;
                    mix.place(&bus, &Sig::Mono(scratch(dur, seed)), tq, 0.03, pan);
                }
                "vl_loose" => {
                    plucked(mix, m - 12, 1.0, t, 0.32)?;
                    plucked(mix, m - 5, 0.8, t, 0.14)?;
                    mix.place("fx", &Sig::Mono(whoosh(0.35, 1800.0, seed)), t, 0.12, pan);
                }
                "vl_arrow_hit" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.4, 130.0, 45.0, seed)), t, 0.28, 0.0);
                    bowed(mix, m + 7, 1.0, 1.0, tq, 0.14)?;
                }
                "vl_arrow_stuck" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.2, 220.0, 120.0, seed)), t, 0.16, 0.0);
                    plucked(mix, m - 7, 0.7, t, 0.12)?;
                }
                // BA5: each touch a note up the scale
                "vl_throw" => mix.place("fx", &Sig::Mono(whoosh(0.45, 1500.0, seed)), t, 0.1, pan),
                "vl_bounce" => {
                    let i = e.i(3).max(1) as usize;
                    let landed = e.i(6) == 1;
                    plucked(
                        mix,
                        step(m, 2 * (i - 1)),
                        if landed { 1.0 } else { 0.75 },
                        t,
                        if landed { 0.28 } else { 0.18 },
                    )?;
                    if landed {
                        mix.place("fx", &Sig::Mono(synth::thud(0.25, 150.0, 60.0, seed)), t, 0.2, 0.0);
                    }
                }
                "vl_back_hit" => mix.place("fx", &Sig::Mono(synth::thud(0.3, 130.0, 50.0, seed)), t, 0.22, 0.0),
                "vl_catch" => plucked(mix, m, 0.5, t, 0.1)?,
                // BA6: the foil's whip and touch, the parry's ring
                "vl_prep" => mix.place(&bus, &Sig::Mono(scratch(0.12, seed)), t, 0.05, pan),
                "vl_lunge" => {
                    let landed = e.i(6) == 1;
                    let ripo = e.i(7) == 1;
                    mix.place("fx", &Sig::Mono(whoosh(0.18, 2600.0, seed)), t, 0.12, pan);
                    bowed(mix, if landed { m + 12 } else { m }, 1.0, 1.0, tq, 0.22)?;
                    if ripo {
                        bowed(mix, m + 19, 1.0, 1.0, tq, 0.16)?;
                    }
                    if landed {
                        mix.place("fx", &Sig::Mono(synth::thud(0.3, 150.0, 55.0, seed)), t, 0.22, 0.0);
                    }
                }
                "vl_parry" => {
                    mix.place("fx", &Sig::Mono(ping(2300.0, 0.4)), t, 0.12, pan);
                    plucked(mix, m + 12, 0.9, t, 0.16)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Its own events up to the K.O.
    fn mine<'c>(&self, ctx: &'c MusicCtx) -> impl Iterator<Item = &'c Event> + 'c {
        let (k, t_ko) = (self.k, ctx.show.t_ko);
        ctx.rec
            .events
            .iter()
            .take_while(move |e| e.t <= t_ko + 0.01)
            .filter(move |e| e.who() == Some(k))
    }
}

impl Sound for ViolinSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    /// Its written notes sit 2.5 dB over the usual place: its plucked run, its shiver and its darts stood 5 to 6 dB
    /// over the written part at the usual one, more than they stood over its notes in 1.10.0.
    fn written_gain(&self) -> f64 {
        0.48
    }

    fn send(&self) -> f64 {
        0.34
    }

    /// Its singing register, high over the band.
    fn band(&self) -> (f64, f64) {
        (300.0, 3200.0)
    }

    /// A bowed double stop swelling under the VS card (the fight file's title hits, else the root and fifth).
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let hits = match ctx.ff.music.title_hits.get(self.name(ctx)) {
            Some(h) if !h.is_empty() => h.clone(),
            _ => {
                let r = ctx.harmony.root_above(ctx.harmony.chord_at(0.0), 67).map_err(bad)?;
                vec![r, r + 7]
            }
        };
        for (j, &m) in hits.iter().take(3).enumerate() {
            let x = self.bow_note(ctx, m, 6.0, 0.9)?;
            mix.place(&bus, &Sig::Mono(x), t + 0.04 * j as f64, 0.30 - 0.06 * j as f64, pan);
        }
        Ok(())
    }

    /// The count: three pizzicato plucks climbing, then a bowed pickup into the fight.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let grid = &ctx.show.grid;
        let ms = self.plucks(ctx, grid.bar)?;
        for (j, (tc, _)) in grid.count.iter().take(3).enumerate() {
            let m = ms[(j * 2).min(ms.len() - 1)];
            mix.place(&bus, &Sig::Mono(self.pluck(ctx, m, 0.9)?), *tc, 0.2, pan);
        }
        let m = self.line(ctx, grid.t_fight)?;
        mix.place(
            &bus,
            &Sig::Mono(self.bow_note(ctx, m, 3.0, 0.9)?),
            grid.t_fight - 2.0 * grid.s16,
            0.22,
            pan,
        );
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let s16 = ctx.show.grid.s16;
        let t_ko = ctx.show.t_ko;
        // the bow's turns play the line
        let mut slots: Vec<i64> = self
            .quarter_turns(ctx)
            .into_iter()
            .filter(|&t| t < t_ko)
            .map(|t| py::round_half_even(ctx.q16(t) / s16) as i64)
            .collect();
        slots.sort_unstable();
        slots.dedup();
        let mut thin = Thinner::new(3.0);
        // sound upgrade: under Composed the bow sounds one note at a time (a double stop is one event), and its
        // notes are softer the higher they are above C6
        let name = self.name(ctx);
        let one = ctx.one_voice(name);
        // written by the composer: its part plays the bow's notes; the darts, the tremolo and the screech stay
        let written = ctx.writes(name);
        for (j, &slot) in slots.iter().enumerate() {
            if written {
                break;
            }
            let tq = slot as f64 * s16;
            let n16 = slots.get(j + 1).map_or(4, |&nx| (nx - slot).clamp(1, 8)) as f64;
            let hp = ctx.hp_at(k, tq) / 100.0;
            if !thin.keep(slot as f64, hp) {
                continue;
            }
            let m = self.sounded(ctx, tq)?;
            let vel = 0.62 + 0.25 * (2.0 / n16).min(1.0);
            let (sig, g, lead) = self.colour(ctx, &self.bow_note(ctx, m, n16, vel)?, tq, 1.0, &self.colour_args())?;
            mix.note(&bus, &Sig::Mono(sig), tq, 0.34 * g * ctx.soften(name, m), pan, one);
            if 1.0 - hp > 0.25 {
                let x = scratch((n16 * s16).min(0.25), slot.unsigned_abs());
                mix.place(&bus, &Sig::Mono(x), tq, 0.09 * dmath::pow(1.0 - hp, 1.3), pan);
            }
            if lead > 0.04 {
                // the leader: a double stop a sixth below
                let under = ctx
                    .harmony
                    .chord_tones(m - 10, m - 7, ctx.harmony.chord_at(tq))
                    .map_err(bad)?;
                if let Some(&u) = under.first() {
                    let x = self
                        .colour(ctx, &self.bow_note(ctx, u, n16, 0.6)?, tq, 1.0, &self.colour_args())?
                        .0;
                    mix.note(&bus, &Sig::Mono(x), tq, 0.14 * g, pan, one);
                }
            }
        }
        let climb = ctx.harmony.scale_notes(74, 98, None).map_err(bad)?;
        for e in self.mine(ctx) {
            let (t, tq) = (e.t, ctx.q16(e.t));
            match e.kind.as_str() {
                "hit" if event_is_str(H, e, 7, "blade")? && !climb.is_empty() => {
                    // a landed bow: accents climbing the scale
                    let p = clip(e.f(5) / 3.5, -0.6, 0.6);
                    if written {
                        mix.place(&bus, &Sig::Mono(scratch(0.05, noise_seed(H, t * 11.0)?)), tq, 0.05, p);
                        continue;
                    }
                    let sub = event_int(H, e, 8)?;
                    let mut m = climb[py::imod_py(sub, climb.len() as i64) as usize];
                    if ctx.composed_on() {
                        // the written line's note at the hit, not the next step of the climb
                        m = self.sounded(ctx, tq)?;
                    }
                    let (sig, g, _) =
                        self.colour(ctx, &self.bow_note(ctx, m, 1.0, 1.0)?, t, 1.0, &self.colour_args())?;
                    mix.note(&bus, &Sig::Mono(sig), tq, 0.30 * g * ctx.soften(name, m), p, one);
                    mix.place(&bus, &Sig::Mono(scratch(0.05, noise_seed(H, t * 11.0)?)), tq, 0.05, p);
                }
                "hit" if event_is_str(H, e, 7, "key")? => {
                    // a pizzicato dart lands
                    let ms = self.plucks(ctx, tq)?;
                    let sub = event_int(H, e, 8)?;
                    let m = ms[py::imod_py(sub * 2, ms.len() as i64) as usize];
                    let x = self
                        .colour(ctx, &self.pluck(ctx, m, 0.9)?, t, 1.0, &self.colour_args())?
                        .0;
                    mix.place(&bus, &Sig::Mono(x), tq, 0.30, clip(e.f(5) / 3.5, -0.6, 0.6));
                }
                "hit" if event_is_str(H, e, 7, "wave")? => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.45, 110.0, 40.0, 7)), tq, 0.30, 0.0);
                }
                "ability" if event_is_str(H, e, 3, "PIZZICATO")? => {
                    let n = ctx.cfg[k].unlock1.get("n").unwrap_or(5.0) as usize;
                    let ms = self.plucks(ctx, tq)?;
                    for j in 0..n {
                        let m = ms[(j * 2) % ms.len()];
                        let x = self
                            .colour(ctx, &self.pluck(ctx, m, 0.8)?, t, 1.0, &self.colour_args())?
                            .0;
                        mix.place(&bus, &Sig::Mono(x), tq + j as f64 * s16, 0.24, pan);
                    }
                }
                "ability" if event_is_str(H, e, 3, "TREMOLO")? => {
                    let dur = ctx.cfg[k].unlock2.get("dur").unwrap_or(3.0);
                    let mut j = 0.0;
                    while j * s16 / 2.0 < dur {
                        let tk = tq + j * s16 / 2.0;
                        let m = self.line(ctx, tk)? + 12;
                        let x = self
                            .colour(ctx, &self.bow_note(ctx, m, 1.0, 0.5)?, t, 1.0, &self.colour_args())?
                            .0;
                        mix.place(&bus, &Sig::Mono(x), tk, 0.07 * (0.5 + 0.5 * j * s16 / 2.0 / dur), pan);
                        j += 1.0;
                    }
                }
                "ability" if event_is_str(H, e, 3, "SCREECH")? => {
                    mix.place(&bus, &Sig::Mono(squeal(1.9)), tq, 0.14, pan);
                    let x = self
                        .colour(ctx, &self.bow_note(ctx, 96, 6.0, 1.0)?, t, 2.0, &self.colour_args())?
                        .0;
                    mix.place(&bus, &Sig::Mono(x), tq, 0.16, pan);
                }
                _ => {}
            }
        }
        self.lab(ctx, mix)
    }

    /// The bow scrapes off the strings: a falling run of short bowed notes with rosin scratch.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t0 = ctx.show.t_hs;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let m0 = self.line(ctx, t0)? + 12;
        for j in 0..6u32 {
            let m = m0 - 2 * j as i32;
            let tj = t0 + 0.1 * f64::from(j);
            mix.place(&bus, &Sig::Mono(self.bow_note(ctx, m, 1.0, 0.8)?), tj, 0.20, pan);
            mix.place(
                &bus,
                &Sig::Mono(synth::hp(&scratch(0.06, 40 + u64::from(j)), 3000.0, FILTER_O)),
                tj,
                0.08,
                pan,
            );
        }
        Ok(())
    }

    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let r = ctx.harmony.root_above(ctx.harmony.chord_at(0.0), 67).map_err(bad)?;
        for (j, m) in [r, r + 4, r + 7, r + 12].into_iter().enumerate() {
            let n16 = if j < 3 { 1.0 } else { 8.0 };
            let x = self.bow_note(ctx, m, n16, 1.0)?;
            mix.place(
                "solo",
                &Sig::Mono(x),
                tw + j as f64 * ctx.show.grid.s16 / 2.0,
                0.30,
                0.0,
            );
        }
        Ok(())
    }

    /// The fight file's solo, bowed.
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        // written by the composer: the player plays the solo
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        let grid = &ctx.show.grid;
        for (bt, m, d) in ctx.solo(self.name(ctx))? {
            let ts = t0 + bt * grid.beat;
            if ts > grid.t_reassemble - 0.05 {
                break;
            }
            let n16 = py_max(1.0, (d * 4.0).round());
            mix.place("solo", &Sig::Mono(self.bow_note(ctx, m, n16, 0.9)?), ts, 0.46, 0.0);
        }
        Ok(())
    }

    /// Its pieces fly home as rising pizzicato.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let ms = self.plucks(ctx, grid.t_reassemble)?;
        let n = ms.len().clamp(1, 6);
        for (j, &m) in ms.iter().take(n).enumerate() {
            let tj = ctx.q16(grid.t_reassemble + (grid.t_glide - grid.t_reassemble) * j as f64 / n as f64);
            mix.place("solo", &Sig::Mono(self.pluck(ctx, m, 0.7)?), tj, 0.18, 0.0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sounds_have_their_lengths_and_ring() {
        assert_eq!(pizz(76, 0.8).len(), samples(0.5));
        assert_eq!(squeal(1.9).len(), samples(1.9));
        assert_eq!(scratch(0.1, 5).len(), samples(0.1));
        assert!(pizz(76, 0.8).iter().all(|v| v.is_finite()));
        assert!(squeal(0.5).iter().any(|v| v.abs() > 0.01));
        assert_eq!(ViolinSound::fit(100, 62, 81), 76);
    }
}

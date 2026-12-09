//! The FLUTE's part in the score: the `Sound` class of `projects/ballfight/kit/fighters/flute.py` (#41).
//!
//! The high melody (role `melody`): while its cobras are up, one note of its line per 8th; FLUTTER TONGUE
//! flutter-tongues it with 16th grace notes, SNAKE DANCE slithers a semitone down after each note; a hiss-click
//! on every strike, a high accent on every bite, PICCOLO a piercing shriek; a slapped cobra hisses.
//!
//! Every note is asked for in the kit's order: each first-time FLUTE note draws from the shared noise stream.
//!
//! The part reads two things the kit keeps on the fighter's `Look` (`setup`): when its baskets were dropped and
//! when SNAKE DANCE ran. Both come straight from the run's events and are worked out here from them.

use bf_core::dmath::{self, PI};
use bf_core::event::{Event, Value};
use bf_core::py::{imod_py, py_max, py_min, round_nd};
use bf_core::rng::Generator;
use bf_core::roster::WeaponCfg;
use bf_sound::SRF;
use bf_sound::dsp;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{
    HISS_DEC, HISS_HI, HISS_LO, MusicCtx, MusicError, Samples, Thinner, event_at, event_int, event_is, event_is_str,
    event_number, hiss, noise_seed,
};
use bf_sound::synth::{self, FILTER_O, THUD_SEED, clip, noise};
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique, Vibrato};

use crate::fighters::shared::keyed::{HARMONIC_MINOR, keyed};

/// A note of the flute's own sounds (its title run, FLUTTER TONGUE, PICCOLO, its endings), which its episode wrote
/// in E minor: the same step of the fight's key under the Composed arrangement.
fn own(ctx: &MusicCtx, m: i32) -> i32 {
    keyed(ctx, 4, &HARMONIC_MINOR, false, m)
}

/// The name the part's errors carry.
const H: &str = "FLUTE";

/// `flute`'s default held length, in seconds.
pub const FLUTE_DUR: f64 = 0.1;
/// `flute`'s default velocity.
pub const FLUTE_VEL: f64 = 0.8;
/// `breath`'s default noise seed.
pub const BREATH_SEED: u64 = 5;
/// `flutter`'s default rate, in Hz.
pub const FLUTTER_RATE: f64 = 24.0;
/// `shriek`'s default length, in seconds.
pub const SHRIEK_DUR: f64 = 1.6;
/// `shriek`'s default pitch, in Hz (E7).
pub const SHRIEK_F0: f64 = 2637.0;
/// `swat_sound`'s default noise seed.
pub const SWAT_SOUND_SEED: u64 = 0;
/// `title_blast`'s notes when the fight file gives none: a shrieking flurry up to a high E.
pub const TITLE_HITS: [i32; 7] = [76, 79, 83, 84, 86, 87, 88];

/// The FLUTE's part.
#[derive(Clone, Copy, Debug)]
pub struct FluteSound {
    k: usize,
}

/// `int(seconds * SR)` as the length of a sound that goes through a filter: at least one sample.
fn samples(what: &'static str, seconds: f64) -> Result<usize, MusicError> {
    let n = seconds * SRF;
    if (1.0..600.0 * SRF).contains(&n) {
        Ok(n as usize)
    } else {
        Err(MusicError::new(what, format!("a length of {seconds} s")))
    }
}

/// `breath(dur, seed)`: flute breath: airy band noise (#32).
///
/// # Errors
/// Where Python raises: `dur` is under one sample or not a number.
pub fn breath(dur: f64, seed: u64) -> Samples {
    let n = samples("breath", dur)?;
    let air = synth::bp(&noise(seed, n), 1500.0, 7000.0, FILTER_O);
    let env = synth::expenv(n, dur * 0.5, 0.01);
    Ok(air.iter().zip(&env).map(|(a, e)| a * e).collect())
}

/// `flutter(x, rate)`: flutter-tongue: a fast growl on the tone (#32): the tone at full level and at a tenth of
/// it in turn, `rate` times a second.
pub fn flutter(x: &[f64], rate: f64) -> Vec<f64> {
    let w = 2.0 * PI * rate;
    x.iter()
        .zip(synth::tt(x.len()))
        .map(|(v, t)| {
            // np.sign: 1, -1, or 0 at a zero of the sine.
            let s = dmath::sin(w * t);
            let sign = if s > 0.0 {
                1.0
            } else if s < 0.0 {
                -1.0
            } else {
                s * 0.0
            };
            v * (0.55 + 0.45 * sign)
        })
        .collect()
}

/// `shriek(dur, f0)`: PICCOLO: a piercing, wobbling high whistle with a hard edge (#32), on E7 by default, over
/// a breath of noise (seed 21).
///
/// # Errors
/// Where Python raises: `dur` is under one sample or not a number.
pub fn shriek(dur: f64, f0: f64) -> Samples {
    let n = samples("shriek", dur)?;
    let tt = synth::tt(n);
    let f: Vec<f64> = tt
        .iter()
        .map(|&t| f0 * (1.0 + 0.012 * dmath::sin(2.0 * PI * 7.5 * t)) * (1.0 + 0.06 * clip(t / 0.08, 0.0, 1.0)))
        .collect();
    let air = breath(dur, 21)?;
    Ok(dsp::cumsum(&f)
        .iter()
        .zip(&tt)
        .zip(&air)
        .map(|((&c, &t), &air)| {
            let ph = 2.0 * PI * c / SRF;
            let x = dmath::sin(ph) + 0.3 * dmath::sin(2.0 * ph) + 0.12 * dmath::sin(3.0 * ph);
            let x = dmath::np_tanh(1.8 * x) * clip(t / 0.02, 0.0, 1.0) * dmath::exp(-t / (dur * 0.6));
            x + 0.25 * air
        })
        .collect())
}

/// `swat_sound(seed)`: a lance slaps a cobra flat: a leathery slap (a short low-mid smack) and a startled,
/// falling hiss. One generator of `seed` gives the smack's noise, then the hiss's.
pub fn swat_sound(seed: u64) -> Vec<f64> {
    let n = (0.3 * SRF) as usize;
    let tt = synth::tt(n);
    let mut rng = Generator::new(seed);
    let mut draw = vec![0.0; n];
    rng.fill_normal(0.0, 1.0, &mut draw);
    let smack = synth::bp(&draw, 600.0, 3500.0, FILTER_O);
    rng.fill_normal(0.0, 1.0, &mut draw);
    let hs = synth::bp(&draw, 2500.0, 9000.0, FILTER_O);
    let fall: Vec<f64> = tt.iter().map(|&t| 260.0 * dmath::exp(-t / 0.04) + 120.0).collect();
    dsp::cumsum(&fall)
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let t = tt[i];
            let smack = smack[i] * dmath::exp(-t / 0.012);
            let body = dmath::sin(2.0 * PI * c / SRF) * dmath::exp(-t / 0.05);
            // np.maximum(tt_ - 0.04, 0)
            let late = if t - 0.04 > 0.0 { t - 0.04 } else { 0.0 };
            let hs = hs[i] * clip((t - 0.02) / 0.02, 0.0, 1.0) * dmath::exp(-late / 0.07);
            smack * 1.2 + body * 0.6 + hs * 0.5
        })
        .collect()
}

/// What the part reads of the FLUTE's `Look.setup()`: when its first basket landed, and when SNAKE DANCE ran.
struct Charmer {
    /// `min([b['t_drop'] for b in look.BASKETS.values()] + [99.0])`.
    first_drop: f64,
    /// `look.DANCES`: `(start, end)` of each SNAKE DANCE.
    dances: Vec<(f64, f64)>,
}

impl Charmer {
    fn new(ctx: &MusicCtx, k: usize) -> Result<Charmer, MusicError> {
        // BASKETS: basket id -> its drop time; a basket dropped again under the same id replaces the first.
        let mut baskets: Vec<(&Value, f64)> = Vec::new();
        for e in &ctx.rec.events {
            if e.kind == "basket" && event_is(H, e, 2, k)? {
                let id = event_at(H, e, 3)?;
                // (the kit also reads the basket's place and the one it replaces: elements 4 to 6)
                event_at(H, e, 6)?;
                match baskets.iter_mut().find(|(seen, _)| *seen == id) {
                    Some(slot) => slot.1 = e.t,
                    None => baskets.push((id, e.t)),
                }
            }
        }
        // Python's min: the first value, unless a later one is smaller.
        let first_drop = baskets
            .iter()
            .map(|&(_, t)| t)
            .chain([99.0])
            .reduce(py_min)
            .unwrap_or(99.0);
        // DANCES: every 'ability' event of kind 'dance' of its own, for the ability's length in beats.
        let beats = ctx.cfg[k].unlock2.get("dur_beats").unwrap_or(4.0);
        let mut dances = Vec::new();
        for e in &ctx.rec.events {
            if e.kind == "ability" && event_is_str(H, e, 4, "dance")? && event_is(H, e, 2, k)? {
                dances.push((e.t, e.t + beats * ctx.show.grid.beat));
            }
        }
        Ok(Charmer { first_drop, dances })
    }
}

impl FluteSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> FluteSound {
        FluteSound { k }
    }

    /// `flute(m, dur, vel)`: one note of the flute: `M.note('FLUTE', m, round(max(0.06, dur), 3),
    /// round(max(0.06, dur) + 0.18, 2), round(vel, 1))`. Python's defaults are [`FLUTE_DUR`] and [`FLUTE_VEL`].
    ///
    /// # Errors
    /// As [`MusicCtx::note`].
    pub fn flute(&self, ctx: &MusicCtx, m: i32, dur: f64, vel: f64) -> Samples {
        let held = py_max(0.06, dur);
        let x = ctx.note(
            "FLUTE",
            f64::from(m),
            round_nd(held, 3),
            round_nd(held + 0.18, 2),
            round_nd(vel, 1),
        )?;
        Ok(x.to_vec())
    }

    /// `flutter(flute(m, dur, vel), rate)`: a flutter-tongued note. Under the Composed arrangement it is the FLUTE's
    /// built instrument's own (Fl1's tongue rolling an R in the air), at the voice's level; under Classic the kit's
    /// [`flutter`] over the voice's note.
    ///
    /// # Errors
    /// As [`MusicCtx::note`].
    pub fn fluttered(&self, ctx: &MusicCtx, m: i32, dur: f64, vel: f64, rate: f64) -> Samples {
        match ctx.engine2_of("FLUTE") {
            Some(_) => {
                let held = py_max(0.06, dur);
                let play = Play {
                    technique: Technique::Flutter,
                    ..Play::plain(f64::from(m), round_nd(held, 3), round_nd(vel, 1))
                };
                Ok(ctx.note_played("FLUTE", &play, round_nd(held + 0.18, 2))?.to_vec())
            }
            None => Ok(flutter(&self.flute(ctx, m, dur, vel)?, rate)),
        }
    }

    /// `shriek(dur, SHRIEK_F0)`: PICCOLO's piercing E7. Under the Composed arrangement the FLUTE's built instrument
    /// plays it (E7 overblown hard: an accent, scooped up a semitone over 80 ms, a fast narrow vibrato, dying away
    /// over the length as the kit's does), at the kit's shriek's loudness; under Classic the kit's [`shriek`].
    ///
    /// # Errors
    /// `dur` is not a length; as [`MusicCtx::note`].
    pub fn shrieked(&self, ctx: &MusicCtx, dur: f64) -> Samples {
        // its E7 on the same step of the fight's key, an octave down where that is over the flute's top
        let top = own(ctx, 100);
        let top = if top > 100 { top - 12 } else { top };
        let own = shriek(dur, SHRIEK_F0)?;
        if ctx.engine2_of("FLUTE").is_none() {
            return Ok(own);
        }
        let play = Play {
            accent: 1.0,
            scoop: Some(Bend {
                cents: -100.0,
                at: 0.0,
                over: 0.08,
            }),
            vibrato: Some(Vibrato {
                cents: 20.0,
                hz: 7.5,
                wait: 0.0,
            }),
            swell: Some(Swell {
                from: 1.0,
                to: 0.2,
                over: dur,
            }),
            ..Play::plain(f64::from(top), round_nd(dur, 3), 1.0)
        };
        let x = ctx.note_played("FLUTE", &play, round_nd(dur + 0.18, 2))?;
        let rms = |v: &[f64]| (v.iter().map(|a| a * a).sum::<f64>() / v.len().max(1) as f64).sqrt();
        let k = if rms(&x) > 0.0 { rms(&own) / rms(&x) } else { 0.0 };
        Ok(x.iter().map(|v| v * k).collect())
    }

    /// `self.colour(x, t, drive_k)` with the part's own colour arguments.
    fn tone(&self, ctx: &MusicCtx, x: &[f64], t: f64, drive_k: f64) -> Result<(Vec<f64>, f64, f64), MusicError> {
        self.colour(ctx, x, t, drive_k, &self.colour_args())
    }

    /// The melody of `play`: one note per 8th while the cobras are up (flute.py 586-618).
    fn melody(&self, ctx: &MusicCtx, mix: &mut Mix, look: &Charmer) -> Played {
        let k = self.k;
        let name = self.name(ctx);
        let s16 = ctx.show.grid.s16;
        let WeaponCfg::Striker(weapon) = &ctx.cfg[k].weapon else {
            return Err(MusicError::new(H, format!("{name} has no cobras to rise")));
        };
        let rise = weapon.rise * ctx.show.grid.beat;
        let t_up = look.first_drop + rise;
        let mut thin = Thinner::new(5.0);
        // k0, k1 = int(math.ceil(t_up / (2 * S16))), int(M.T_KO / (2 * S16))
        let (k0, k1) = ((t_up / (2.0 * s16)).ceil(), (ctx.show.t_ko / (2.0 * s16)).trunc());
        if !(k0.abs() < 1e9 && k1.abs() < 1e9) {
            return Err(MusicError::new(
                H,
                format!("the melody would run from 8th {k0} to {k1}"),
            ));
        }
        if ctx.composed_on() {
            // Sound upgrade: the notes that sound are asked of the line first, each only once the thinning has
            // kept it, so that a grace note can tell which note it leads into.
            let mut kept: Vec<(i64, f64, f64, Option<i32>)> = Vec::new();
            for s8 in k0 as i64..=k1 as i64 {
                let tq = (s8 * 2) as f64 * s16;
                let hp = ctx.hp_at(k, tq) / 100.0;
                if thin.keep(s8 as f64, hp) {
                    kept.push((s8, tq, hp, ctx.play_line(name, tq)?));
                }
            }
            for (j, &(s8, tq, hp, line)) in kept.iter().enumerate() {
                // the note of the next 8th, where that 8th sounds
                let next = kept.get(j + 1).filter(|n| n.0 == s8 + 1).and_then(|n| n.3);
                self.eighth(ctx, mix, look, (s8, tq, hp), line, next)?;
            }
            return Ok(());
        }
        for s8 in k0 as i64..=k1 as i64 {
            let tq = (s8 * 2) as f64 * s16;
            let line = ctx.line_at(name, tq)?;
            let hp = ctx.hp_at(k, tq) / 100.0;
            if !thin.keep(s8 as f64, hp) {
                continue;
            }
            self.eighth(ctx, mix, look, (s8, tq, hp), line, None)?;
        }
        Ok(())
    }

    /// One 8th of the melody that sounds: 8th `s8` at `tq`, the fighter at `hp` of its HP (0 to 1), `line` the note
    /// of its line there. `next` is the note the next 8th sounds, where the Composed arrangement knows it.
    fn eighth(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        look: &Charmer,
        (s8, tq, hp): (i64, f64, f64),
        line: Option<i32>,
        next: Option<i32>,
    ) -> Played {
        let k = self.k;
        let (name, bus) = (self.name(ctx), self.bus(ctx));
        let s16 = ctx.show.grid.s16;
        // sound upgrade (M5, M3): under Composed a flute sounds one note at a time, so a new note ends the one
        // before, and its top notes play softer; under Classic `one` is false and `soft` is 1
        let one = ctx.one_voice(name);
        let m = line.ok_or_else(|| rest(name, tq))?;
        let soft = ctx.soften(name, m);
        let hasted = ctx.run_at("HA", tq, k)? > 0.0;
        let dancing = look.dances.iter().any(|&(a, b)| a <= tq && tq < b);
        let dur = if hasted || dancing { 0.11 } else { 0.2 };
        let x = if hasted {
            self.fluttered(ctx, m, dur, 0.8, FLUTTER_RATE)?
        } else {
            self.flute(ctx, m, dur, 0.8)?
        };
        let (sig, g, lead) = self.tone(ctx, &x, tq, 0.9)?;
        mix.note(&bus, &Sig::Mono(sig), tq, 0.26 * g * soft, -0.2, one);
        if hasted || dancing {
            // The 16th between: a grace note. SNAKE DANCE slithers a semitone down.
            let m2 = if dancing {
                m - 1
            } else {
                let t2 = tq + 2.0 * s16;
                let to = match next {
                    Some(to) => to,
                    None => ctx.line_at(name, t2)?.ok_or_else(|| rest(name, t2))?,
                };
                if ctx.moving() && to != m {
                    // Sound upgrade: in a moving melody style the grace does not anticipate the next note (the
                    // same pitch twice in a row); it takes the scale's passing tone toward it, and where the next
                    // note is that very step, the neighbour on the far side.
                    let pass = ctx.passing_tone(m, to);
                    if pass == to {
                        ctx.passing_tone(m, m + (m - to).signum())
                    } else {
                        pass
                    }
                } else {
                    to
                }
            };
            if m2 != m || dancing {
                let x2 = if hasted {
                    self.fluttered(ctx, m2, 0.1, 0.7, FLUTTER_RATE)?
                } else {
                    self.flute(ctx, m2, 0.1, 0.7)?
                };
                let grace = self.tone(ctx, &x2, tq, 1.0)?.0;
                // (a 16th after its note, it is a note of the run: under Composed it ends the 8th before it)
                let soft2 = ctx.soften(name, m2);
                mix.note(&bus, &Sig::Mono(grace), tq + s16, 0.20 * g * soft2, -0.2, one);
            }
        }
        if (1.0 - hp) > 0.3 {
            // breath(0.1, s8): the 8th's number is the seed.
            let seed = u64::try_from(s8).map_err(|_| MusicError::new(H, format!("8th {s8} is no noise seed")))?;
            mix.place(&bus, &Sig::Mono(breath(0.1, seed)?), tq, 0.07 * (1.0 - hp), -0.2);
        }
        if lead > 0.04 {
            // The leader: a thin octave double underneath.
            let low = self.flute(ctx, m - 12, dur, 0.6)?;
            let double = self.tone(ctx, &low, tq, 1.0)?.0;
            mix.note(&bus, &Sig::Mono(double), tq, 0.08 * g, -0.25, one);
        }
        Ok(())
    }

    /// The events of `play`: strikes, bites, baskets, the wave, swats and the abilities (flute.py 619-654).
    fn events(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let k = self.k;
        let (name, bus) = (self.name(ctx), self.bus(ctx));
        let s16 = ctx.show.grid.s16;
        let cfg = ctx.cfg[k];
        let hit = |e: &Event, how: &str| -> Result<bool, MusicError> {
            Ok(e.kind == "hit" && event_is(H, e, 2, k)? && event_is_str(H, e, 7, how)?)
        };
        let side = |e: &Event| -> Result<f64, MusicError> { Ok(clip(event_number(H, e, 5)? / 3.5, -0.6, 0.6)) };
        for e in &ctx.rec.events {
            let t = e.t;
            if t > ctx.show.t_ko + 0.01 {
                break;
            }
            if e.kind == "strike" && event_is(H, e, 2, k)? {
                // A hiss-click on every strike (#32).
                let tq = ctx.q16(t);
                let n = (0.09 * SRF) as usize;
                let puff = hiss(0.09, noise_seed(H, t * 50.0)?, HISS_LO, HISS_HI, HISS_DEC)?;
                let x: Vec<f64> = synth::tt(n)
                    .iter()
                    .zip(&puff)
                    .map(|(&tt, &h)| {
                        let click = dmath::sin(2.0 * PI * 2800.0 * tt) * dmath::exp(-tt / 0.004);
                        h * 0.8 + click * 0.5
                    })
                    .collect();
                let pan = clip(dmath::cos(event_number(H, e, 4)?) * 0.4, -0.5, 0.5);
                mix.place("fx", &Sig::Mono(x), tq, 0.08, pan);
            } else if hit(e, "fang")? {
                // A bite lands: a high accent, a tone of the chord.
                if ctx.writes(name) {
                    continue;
                }
                let tq = ctx.q16(t);
                let chord = ctx.harmony.chord_at(tq + 0.01);
                let ct = ctx
                    .harmony
                    .chord_tones(84, 93, chord)
                    .map_err(|e| MusicError::new(H, e.to_string()))?;
                let m = if ct.is_empty() {
                    88
                } else {
                    ct[imod_py(event_int(H, e, 8)?, ct.len() as i64) as usize]
                };
                // Sound upgrade: under Composed the accent is the written line's own note there, in the accent's
                // high octave (82 to 93), not a pick from the chord (the pick stays on a rest of the line).
                let m = if ctx.composed_on() {
                    ctx.play_line(name, tq)?.map_or(m, |mut played| {
                        while played < 82 {
                            played += 12;
                        }
                        while played > 93 {
                            played -= 12;
                        }
                        played
                    })
                } else {
                    m
                };
                let (sig, g, _) = self.tone(ctx, &self.flute(ctx, m, 0.07, 1.0)?, t, 0.9)?;
                let (one, soft) = (ctx.one_voice(name), ctx.soften(name, m));
                mix.note(&bus, &Sig::Mono(sig), tq, 0.16 * g * soft, side(e)?, one);
            } else if e.kind == "basket" && event_is(H, e, 2, k)? {
                // A basket lands: a soft wicker thump.
                let thump = synth::thud(0.18, 220.0, 120.0, noise_seed(H, t * 9.0)?);
                mix.place("fx", &Sig::Mono(thump), t + 0.05, 0.07, 0.0);
            } else if hit(e, "wave")? {
                let thump = synth::thud(0.45, 140.0, 60.0, THUD_SEED);
                mix.place("fx", &Sig::Mono(thump), ctx.q16(t), 0.26, 0.0);
            } else if e.kind == "swat" && event_is(H, e, 3, k)? {
                // A lance slaps one of its cobras flat (#41).
                let tq = ctx.q16(t);
                let slap = swat_sound(noise_seed(H, t * 31.0)?);
                mix.place("fx", &Sig::Mono(slap), tq, 0.16, side(e)?);
                let startled = hiss(0.16, noise_seed(H, t * 17.0)?, 3000.0, 9000.0, 0.05)?;
                mix.place(&bus, &Sig::Mono(startled), tq + 0.02, 0.05, -0.2);
            } else if e.kind == "ability" && event_is(H, e, 2, k)? {
                let tq = ctx.q16(t);
                let is = |name: &str| event_is_str(H, e, 3, name);
                if is(&cfg.unlock1.name)? {
                    // FLUTTER TONGUE
                    let x = self.fluttered(ctx, own(ctx, 88), 0.5, 0.9, 26.0)?;
                    mix.place(&bus, &Sig::Mono(x), tq, 0.20, -0.2);
                } else if is(&cfg.unlock2.name)? {
                    // SNAKE DANCE: a rattle of hisses as the cobras leave.
                    for j in 0..4u64 {
                        let rattle = hiss(0.12, 70 + j, 4000.0, 11000.0, 0.05)?;
                        let pan = 0.3 * if j % 2 == 1 { 1.0 } else { -1.0 };
                        mix.place(&bus, &Sig::Mono(rattle), tq + j as f64 * s16, 0.09, pan);
                    }
                } else if is(&cfg.low.name)? {
                    // PICCOLO: the highest note, a piercing shriek on E7.
                    mix.place(&bus, &Sig::Mono(self.shrieked(ctx, 1.7)?), tq, 0.13, -0.2);
                    let top = self.tone(ctx, &self.flute(ctx, own(ctx, 93), 0.9, 1.0)?, t, 2.0)?.0;
                    mix.place(&bus, &Sig::Mono(top), tq, 0.16, 0.0);
                }
            }
        }
        Ok(())
    }
}

impl FluteSound {
    /// The rework try-outs (the engine's `brain::flute`): every new move plays its own notes and noise. A fight
    /// without their events (every fight but a try-out's) plays nothing here.
    fn lab(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let k = self.k;
        let bus = self.bus(ctx);
        let beat = ctx.show.grid.beat;
        let ev = &ctx.rec.events;
        let mine_ev = |e: &Event| -> Result<bool, MusicError> { event_is(H, e, 2, k) };
        // which things in flight are globs of venom, and whether the cobras strike the try-outs' way
        let mut spits: Vec<i64> = Vec::new();
        let mut own_bites = false;
        for e in ev {
            if e.kind == "spit" && mine_ev(e)? {
                spits.push(event_int(H, e, 3)?);
            }
            if e.kind == "fx_rear" && mine_ev(e)? {
                own_bites = true;
            }
        }
        let note = |mix: &mut Mix, m: i32, dur: f64, vel: f64, at: f64, gain: f64, pan: f64| -> Played {
            let x = self.flute(ctx, own(ctx, m), dur, vel)?;
            mix.place(&bus, &Sig::Mono(x), at, gain, pan);
            Ok(())
        };
        for e in ev {
            let t = e.t;
            if t > ctx.show.t_ko + 0.01 {
                break;
            }
            let kind = e.kind.as_str();
            if kind == "hit" {
                if !mine_ev(e)? {
                    continue;
                }
                let how = match e.fields.get(5) {
                    Some(Value::Str(s)) => s.as_str(),
                    _ => "",
                };
                let seed = noise_seed(H, t * 7.0)?;
                match how {
                    "fang" if own_bites => {
                        // a strike done right lands like a blow
                        mix.place("fx", &Sig::Mono(synth::thud(0.22, 190.0, 70.0, seed)), t, 0.2, 0.0);
                    }
                    "corner_fang" | "dance_fang" => {
                        mix.place("fx", &Sig::Mono(synth::thud(0.2, 210.0, 80.0, seed)), t, 0.16, 0.0);
                    }
                    "king" => {
                        mix.place("fx", &Sig::Mono(synth::thud(0.6, 120.0, 34.0, seed)), t, 0.42, 0.0);
                        mix.place("fx", &Sig::Mono(synth::crash(0.5)), t, 0.1, 0.0);
                    }
                    "venom" => {
                        mix.place("fx", &Sig::Mono(synth::thud(0.07, 620.0, 300.0, seed)), t, 0.06, 0.0);
                    }
                    "guard" => {
                        mix.place("fx", &Sig::Mono(synth::thud(0.25, 240.0, 80.0, seed)), t, 0.24, 0.0);
                    }
                    "conga" => {
                        mix.place("fx", &Sig::Mono(synth::thud(0.2, 200.0, 90.0, seed)), t, 0.18, 0.0);
                        mix.place("fx", &Sig::Mono(synth::hat(0.05, true)), t, 0.06, 0.0);
                    }
                    "needle" => {
                        mix.place("fx", &Sig::Mono(synth::snare(0.05)), t, 0.14, 0.0);
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::chime(f64::from(own(ctx, 100)), 0.3)),
                            t,
                            0.08,
                            0.0,
                        );
                    }
                    "hatchling" => {
                        mix.place("fx", &Sig::Mono(synth::hat(0.03, false)), t, 0.05, 0.0);
                    }
                    _ => {}
                }
                continue;
            }
            let known = matches!(
                kind,
                "fx_rear"
                    | "fx_venom"
                    | "fx_spit_tell"
                    | "spit"
                    | "dart"
                    | "glob_hit"
                    | "blowpipe"
                    | "fx_toss"
                    | "coil"
                    | "fx_guard_tell"
                    | "guard"
                    | "hatch"
                    | "corner"
                    | "corners_strike"
                    | "dance"
                    | "dance_strike"
                    | "charm"
                    | "charm_off"
                    | "conga"
                    | "daze"
                    | "king"
                    | "piccolo"
                    | "needle_tell"
                    | "needle"
                    | "serpent"
            );
            if !known || !mine_ev(e)? {
                continue;
            }
            let tq = ctx.q16(t);
            let seed = noise_seed(H, t * 11.0)?;
            match kind {
                "fx_rear" => {
                    // the rear: a hiss that swells until the strike, deeper for a bigger snake
                    let secs = event_number(H, e, 4)?;
                    let big = event_number(H, e, 5)? > 3.0;
                    let (lo, hi) = if big { (900.0, 4000.0) } else { (3000.0, 9000.0) };
                    let x = synth::whoosh(secs.max(0.1), lo, hi, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, if big { 0.2 } else { 0.07 }, 0.0);
                }
                "fx_venom" => {
                    let doses = event_int(H, e, 3)?;
                    if doses > 0 {
                        note(mix, 74 + 2 * doses as i32, 0.05, 0.7, t, 0.07, 0.3)?;
                    }
                }
                "fx_spit_tell" => {
                    let x = hiss(0.2, seed, 2500.0, 8000.0, 0.08)?;
                    mix.place("fx", &Sig::Mono(x), t, 0.05, 0.0);
                }
                "spit" => {
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.14, 1200.0, 5200.0, false, seed)),
                        t,
                        0.12,
                        0.0,
                    );
                    note(mix, 91, 0.04, 0.9, t, 0.06, -0.3)?;
                }
                "glob_hit" => {
                    if spits.contains(&event_int(H, e, 3)?) {
                        mix.place("fx", &Sig::Mono(synth::thud(0.14, 320.0, 90.0, seed)), t, 0.2, 0.0);
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::whoosh(0.12, 800.0, 3000.0, false, seed)),
                            t,
                            0.08,
                            0.0,
                        );
                    } else {
                        mix.place("fx", &Sig::Mono(synth::hat(0.03, false)), t, 0.09, 0.0);
                    }
                }
                "blowpipe" => {
                    // the breath in
                    let secs = event_number(H, e, 3)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(secs, 500.0, 3000.0, true, seed)),
                        t,
                        0.14,
                        0.0,
                    );
                }
                "dart" => {
                    // every dart is a tongued note: a run up the scale and down again, sixteen to the bar
                    let n = event_int(H, e, 9)?.rem_euclid(16) as usize;
                    let run = [76, 78, 79, 81, 83, 84, 87, 88, 90, 88, 87, 84, 83, 81, 79, 78];
                    note(mix, run[n], 0.05, 0.9, tq, 0.15, -0.2)?;
                    let puff = hiss(0.04, seed, 4000.0, 11000.0, 0.02)?;
                    mix.place("fx", &Sig::Mono(puff), t, 0.05, 0.0);
                }
                "fx_toss" => {
                    let secs = event_number(H, e, 7)?;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(secs * 0.8, 300.0, 1400.0, false, seed)),
                        t,
                        0.1,
                        0.0,
                    );
                    note(mix, 83, 0.06, 0.8, tq, 0.07, 0.0)?;
                }
                "coil" => {
                    // the squeeze: a flutter-tongued low note under two creaks
                    let secs = event_number(H, e, 4)?;
                    let x = self.fluttered(ctx, own(ctx, 76), secs * 0.9, 0.8, 22.0)?;
                    mix.place(&bus, &Sig::Mono(x), t, 0.12, 0.0);
                    for j in 0..2 {
                        let creak = synth::thud(0.12, 260.0 - 60.0 * f64::from(j), 140.0, seed + j as u64);
                        mix.place("fx", &Sig::Mono(creak), t + f64::from(j) * secs * 0.45, 0.14, 0.0);
                    }
                }
                "fx_guard_tell" => {
                    let x = hiss(0.1, seed, 4000.0, 11000.0, 0.04)?;
                    mix.place("fx", &Sig::Mono(x), t, 0.08, 0.0);
                }
                "guard" => {
                    mix.place("fx", &Sig::Mono(synth::snare(0.05)), t, 0.12, 0.0);
                    note(mix, 93, 0.06, 1.0, t, 0.12, 0.0)?;
                }
                "hatch" => {
                    // the baskets crack and the brood chirps
                    let wait = event_number(H, e, 4)?;
                    mix.place("fx", &Sig::Mono(synth::snare(0.04)), t + wait, 0.14, 0.0);
                    for j in 0..6 {
                        let at = t + wait + f64::from(j) * beat / 6.0;
                        note(
                            mix,
                            [88, 91, 90, 93, 91, 95][j as usize],
                            0.04,
                            0.8,
                            at,
                            0.08,
                            0.3 - 0.1 * f64::from(j),
                        )?;
                    }
                    let x = self.fluttered(ctx, own(ctx, 91), event_number(H, e, 5)? * 0.4, 0.6, 28.0)?;
                    mix.place(&bus, &Sig::Mono(x), t + wait + beat, 0.07, 0.0);
                }
                "corner" => {
                    // four hops, four notes up the chord
                    let n = event_int(H, e, 3)?.clamp(0, 3) as usize;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.16, 900.0, 5000.0, true, seed)),
                        t,
                        0.14,
                        0.0,
                    );
                    note(mix, [76, 79, 83, 88][n], 0.12, 1.0, tq, 0.2, 0.0)?;
                }
                "corners_strike" => {
                    let secs = event_number(H, e, 3)?;
                    for m in [76, 83, 88] {
                        note(mix, m, 0.3, 1.0, t + secs, 0.14, 0.0)?;
                    }
                    mix.place("fx", &Sig::Mono(synth::snare(0.08)), t + secs, 0.16, 0.0);
                }
                "dance" => {
                    // the charmer's tune while they take their places
                    let tune = [83, 84, 83, 81, 79, 81, 83, 87];
                    for (j, m) in tune.into_iter().enumerate() {
                        note(mix, m, 0.16, 0.9, tq + j as f64 * beat * 0.375, 0.17, -0.1)?;
                    }
                }
                "dance_strike" => {
                    let secs = event_number(H, e, 3)?;
                    note(mix, 88, 0.3, 1.0, t + secs, 0.2, 0.0)?;
                    mix.place("fx", &Sig::Mono(synth::snare(0.08)), t + secs, 0.16, 0.0);
                    mix.place("fx", &Sig::Mono(synth::crash(0.5)), t + secs, 0.07, 0.0);
                }
                "charm" => {
                    // two notes, round and round
                    let secs = event_number(H, e, 3)?;
                    let n = (secs / (beat * 0.5)).round() as usize;
                    for j in 0..n {
                        let m = if j % 2 == 0 { 83 } else { 84 };
                        note(
                            mix,
                            m,
                            beat * 0.42,
                            0.7,
                            tq + j as f64 * beat * 0.5,
                            0.15,
                            if j % 2 == 0 { -0.4 } else { 0.4 },
                        )?;
                    }
                }
                "charm_off" => {
                    mix.place("fx", &Sig::Mono(synth::snare(0.06)), t, 0.2, 0.0);
                    note(mix, 76, 0.12, 1.0, t, 0.14, 0.0)?;
                }
                "conga" => {
                    // a conga beat under a riff, for as long as the line runs
                    let secs = event_number(H, e, 3)?;
                    let n = (secs / beat).round() as usize;
                    let riff = [76, 79, 83, 79, 76, 79, 84, 83];
                    for j in 0..n {
                        let at = tq + j as f64 * beat;
                        mix.place(
                            "drums",
                            &Sig::Mono(synth::thud(0.16, 170.0, 80.0, seed + j as u64)),
                            at,
                            0.2,
                            -0.2,
                        );
                        mix.place(
                            "drums",
                            &Sig::Mono(synth::thud(0.1, 260.0, 150.0, seed + 50 + j as u64)),
                            at + beat * 0.5,
                            0.14,
                            0.2,
                        );
                        if j % 4 == 3 {
                            mix.place(
                                "drums",
                                &Sig::Mono(synth::thud(0.1, 300.0, 170.0, seed + 90)),
                                at + beat * 0.75,
                                0.14,
                                0.3,
                            );
                        }
                        note(mix, riff[j % 8], 0.1, 0.9, at, 0.15, 0.0)?;
                        note(mix, riff[(j + 1) % 8], 0.08, 0.8, at + beat * 0.5, 0.11, 0.0)?;
                    }
                }
                "daze" => {
                    for j in 0..3 {
                        let x = synth::chime(f64::from(own(ctx, 100 - 4 * j)), 0.35);
                        mix.place(
                            "fx",
                            &Sig::Mono(x),
                            t + f64::from(j) * 0.11,
                            0.08,
                            0.3 - 0.3 * f64::from(j),
                        );
                    }
                }
                "king" => {
                    // the floor breaks and a low flutter-tongued note rises with the king
                    mix.place("fx", &Sig::Mono(synth::thud(0.7, 110.0, 30.0, seed)), t, 0.4, 0.0);
                    let x = self.fluttered(ctx, own(ctx, 72), beat * 1.8, 1.0, 18.0)?;
                    mix.place(&bus, &Sig::Mono(x), tq, 0.2, 0.0);
                }
                "piccolo" => {
                    // up an octave: a quick run to the top
                    for (j, m) in [88, 91, 95, 100].into_iter().enumerate() {
                        note(mix, m, 0.05, 1.0, t + j as f64 * 0.06, 0.13, 0.0)?;
                    }
                }
                "needle_tell" => {
                    let secs = event_number(H, e, 3)?;
                    for j in 0..3 {
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::hat(0.03, false)),
                            t + f64::from(j) * secs / 3.0,
                            0.07,
                            0.0,
                        );
                    }
                }
                "needle" => {
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.2, 2500.0, 9000.0, true, seed)),
                        t,
                        0.2,
                        0.0,
                    );
                    let left = event_int(H, e, 8)?;
                    note(mix, 100 - 2 * left as i32, 0.08, 1.0, t, 0.16, 0.0)?;
                }
                "serpent" => {
                    let x = hiss(0.8, seed, 900.0, 5000.0, 0.4)?;
                    mix.place("fx", &Sig::Mono(x), t, 0.1, 0.0);
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// A rest where the flute needs a note (Python hands `None` to `int()` there).
fn rest(name: &str, t: f64) -> MusicError {
    MusicError::new(
        H,
        format!("{name}'s line has a rest at {t} s: this part plays a note on every 8th"),
    )
}

impl Sound for FluteSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.7
    }

    fn send(&self) -> f64 {
        0.45
    }

    /// The high melody and its breath.
    fn band(&self) -> (f64, f64) {
        (600.0, 3200.0)
    }

    /// A shrieking flurry (the fight file's title hits) up to a flutter-tongued top note.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let bus = self.bus(ctx);
        let s16 = ctx.show.grid.s16;
        // the fight file's hits are its own; the episode's are moved to the fight's key
        let hits: Vec<i32> = match ctx.ff.music.title_hits.get(self.name(ctx)) {
            Some(hits) => hits.clone(),
            None => TITLE_HITS.map(|m| own(ctx, m)).to_vec(),
        };
        for (j, &m) in hits.iter().enumerate() {
            let x = self.flute(ctx, m, 0.06, 1.0)?;
            mix.place(&bus, &Sig::Mono(x), t + j as f64 * s16 / 2.0, 0.30, -0.15);
        }
        let Some(&top) = hits.last() else {
            return Err(MusicError::new(H, "the title hits are an empty list"));
        };
        let x = self.fluttered(ctx, top, 0.5, 1.0, 26.0)?;
        mix.place(&bus, &Sig::Mono(x), t + 3.5 * s16, 0.32, -0.15);
        mix.place(&bus, &Sig::Mono(breath(0.4, 81)?), t, 0.10, -0.15);
        Ok(())
    }

    /// Three rising chord tones of the count chord on 3, 2, 1, the middle one again on the pickup.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        let bad = |problem: String| MusicError::new(H, problem);
        let ch = ctx
            .harmony
            .chords
            .get(1)
            .ok_or_else(|| bad("the episode has no bar 1 to count in on".into()))?;
        let (lo, hi) = ctx.cfg[self.k].register;
        let tones = ctx
            .harmony
            .chord_tones((lo + hi).div_euclid(2) + 1, hi + 12, ch)
            .map_err(|e| bad(e.to_string()))?;
        if tones.len() < 3 {
            return Err(bad(format!(
                "{ch} has fewer than three tones above the register's middle"
            )));
        }
        for (j, (tc, _)) in grid.count[..3].iter().enumerate() {
            let x = self.flute(ctx, tones[j], 0.12, 0.9)?;
            mix.place(&bus, &Sig::Mono(x), *tc, 0.26, -0.2);
        }
        let x = self.flute(ctx, tones[1], 0.25, 0.9)?;
        mix.place(&bus, &Sig::Mono(x), grid.bar + 3.0 * grid.beat, 0.20, -0.2);
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let look = Charmer::new(ctx, self.k)?;
        // Composer 2: where the composer wrote the flute's part, the player plays the charmer's melody and the
        // accent of a bite; a strike keeps its hiss, and the special moves their sounds
        if !ctx.writes(self.name(ctx)) {
            self.melody(ctx, mix, &look)?;
        }
        self.events(ctx, mix)?;
        self.lab(ctx, mix)
    }

    /// The flute falls apart: a broken run down (#32).
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let t_hs = ctx.show.t_hs;
        for (j, m) in [93, 89, 84, 80, 77, 74].into_iter().enumerate() {
            let x = self.flute(ctx, own(ctx, m), 0.08, 0.8)?;
            let at = t_hs + 0.09 * j as f64;
            mix.place(&bus, &Sig::Mono(x), at, 0.20, (j as f64 - 2.5) / 6.0);
            mix.place(&bus, &Sig::Mono(breath(0.08, 40 + j as u64)?), at, 0.06, 0.0);
        }
        Ok(())
    }

    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let s16 = ctx.show.grid.s16;
        for (j, m) in [76, 79, 83, 88].into_iter().enumerate() {
            let x = self.flute(ctx, own(ctx, m), if j < 3 { 0.12 } else { 0.8 }, 1.0)?;
            mix.place("solo", &Sig::Mono(x), tw + j as f64 * s16 / 2.0, 0.30, 0.0);
        }
        Ok(())
    }

    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        // Composer 2: a written flute's solo is the player's
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        let grid = &ctx.show.grid;
        for (bt, m, d) in ctx.solo(self.name(ctx))? {
            let ts = t0 + bt * grid.beat;
            // A late K.O. leaves less room: stop at the reassembly.
            if ts > grid.t_reassemble - 0.05 {
                break;
            }
            let x = self.flute(ctx, m, d * grid.beat * 0.9, 0.9)?;
            mix.place("solo", &Sig::Mono(x), ts, 0.50, 0.0);
        }
        Ok(())
    }

    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        for (j, m) in [76, 79, 83, 84, 88, 91].into_iter().enumerate() {
            let tj = ctx.q16(grid.t_reassemble + (grid.t_glide - grid.t_reassemble) * j as f64 / 6.0);
            let x = self.flute(ctx, own(ctx, m), 0.08, 0.7)?;
            mix.place(&bus, &Sig::Mono(x), tj, 0.16, 0.0);
        }
        Ok(())
    }
}

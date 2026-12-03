//! ENGLISH HORN's part in the score: written for the Studio (design
//! `docs/superpowers/specs/2026-12-03-english-horn-fighter-design.md`), on the same music context as every other part.
//!
//! The swan's song: it holds its line softly and sadly on every other beat, thinner as it loses. Each glide of THE SWAN
//! is a slurred note of its tune with the water hushing under it; a strike that lands is an accented note a fifth up
//! and a soft thud, one that misses a short dry one. RIVER OF TUONELA is a low note swelling over three beats as the
//! river opens, its current rushing all river long and a small cold tink for every beat the enemy is in it; STILL WATER
//! is a high note held very softly until the reflection bursts, an accent. NEITHER ENGLISH NOR A HORN is an indignant
//! squawk, a squawk and a thud for each stamp (the second higher), and a fortissimo low note that falls away as the
//! bell comes down.
//!
//! The line is the fighter's voice ([`MusicCtx::note`]); the moves play the synth directly for their articulations
//! ([`super::voice::Art`]): staccato, accent, legato, flutter-tongue, the squawk and the fall.

use bf_core::harmony::HarmonyError;
use bf_core::py::{self, py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples, Thinner};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};

use bf_sound::voice::engine2::play::{Bend, Mute, Play, Technique};

use super::state;
use super::voice::{Art, note_48k};

/// The name the part's errors carry.
const H: &str = "ENGLISH HORN";

/// The lowest and highest notes the part plays (E3 to F5).
const LO: i32 = 52;
const HI: i32 = 77;

/// The level every articulated note is brought to (the RMS of its first quarter second).
const LEVEL: f64 = 0.15;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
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

/// `x` brought to [`LEVEL`] and faded out over its last 30 ms.
fn levelled(mut x: Vec<f64>) -> Vec<f64> {
    let len = x.len();
    let fd = (len / 3).min((0.03 * SRF) as usize);
    for (j, v) in x[len - fd..].iter_mut().enumerate() {
        *v *= 1.0 - (j as f64 + 1.0) / fd as f64;
    }
    let head = len.min((0.25 * SRF) as usize).max(1);
    let rms = (x.iter().take(head).map(|v| v * v).sum::<f64>() / head as f64).sqrt() + 1e-9;
    let k = LEVEL / rms;
    for v in &mut x {
        *v *= k;
    }
    x
}

/// `x` swelling in: from `from` of its level up to all of it over its first `share`.
fn swell(mut x: Vec<f64>, from: f64, share: f64) -> Vec<f64> {
    let n = ((x.len() as f64) * share.clamp(0.0, 1.0)) as usize;
    for (j, v) in x.iter_mut().take(n).enumerate() {
        let u = j as f64 / n as f64;
        *v *= from + (1.0 - from) * u * u;
    }
    x
}

/// Water: a soft hush of `dur` seconds, rising or falling, low-passed dark.
fn water(dur: f64, rise: bool, seed: u64) -> Vec<f64> {
    synth::lp(&synth::whoosh(dur.max(0.1), 180.0, 1400.0, rise, seed), 2200.0, 2)
}

/// A small cold tink: a high, short, bright ring.
fn tink(seed: u64) -> Vec<f64> {
    let mut x = synth::hat(0.05, false);
    let knock = synth::thud(0.05, 2600.0, 1800.0, seed);
    for (v, k) in x.iter_mut().zip(&knock) {
        *v = *v * 0.5 + k * 0.4;
    }
    x
}

/// How the built English horn plays a note asked as `art`: staccato a short note stopped on the tongue, an accent,
/// legato on a soft "d" tongue, flutter-tongue, the squawk (a growl scooped up from a third under, hard), and a fall
/// of five semitones over the note's last 0.2 s.
fn played(m: f64, dur: f64, vel: f64, art: &Art) -> Play {
    let base = Play::plain(m, dur, vel);
    if *art == Art::STACCATO {
        Play {
            mute: Mute::Choked,
            accent: 0.2,
            ..base
        }
    } else if *art == Art::ACCENT {
        Play { accent: 1.0, ..base }
    } else if *art == Art::LEGATO {
        Play {
            technique: Technique::SoftTongue,
            ..base
        }
    } else if *art == Art::FLUTTER {
        Play {
            technique: Technique::Flutter,
            ..base
        }
    } else if *art == Art::SQUAWK {
        Play {
            technique: Technique::Growl,
            accent: 1.0,
            scoop: Some(Bend {
                cents: -300.0,
                at: 0.0,
                over: 0.06,
            }),
            ..base
        }
    } else if *art == Art::FALL {
        Play {
            bend: Some(Bend {
                cents: -500.0,
                at: round_nd((dur - 0.2).max(0.0), 3),
                over: 0.2,
            }),
            ..base
        }
    } else {
        base
    }
}

/// ENGLISH HORN's part.
#[derive(Clone, Copy, Debug)]
pub struct EnglishHornSound {
    k: usize,
}

impl EnglishHornSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> EnglishHornSound {
        EnglishHornSound { k }
    }

    /// A little to its own side.
    fn pan(&self) -> f64 {
        if self.k == 0 { -0.2 } else { 0.2 }
    }

    /// A plain note of its voice held for `n16` sixteenths (the line's notes).
    fn horn(&self, ctx: &MusicCtx, m: i32, n16: f64, vel: f64) -> Samples {
        let dur = round_nd(py_max(0.07, n16 * ctx.show.grid.s16 * 0.95), 3);
        let x = ctx.note(
            &ctx.cfg[self.k].pp,
            f64::from(fit(m, LO, HI)),
            dur,
            round_nd(dur + 0.2, 2),
            round_nd(vel, 1),
        )?;
        Ok(x.to_vec())
    }

    /// A note played as `art` says, held for `secs` seconds, as the Classic voice makes it, levelled.
    fn kit_secs(m: i32, secs: f64, vel: f64, art: &Art) -> Vec<f64> {
        let dur = round_nd(py_max(0.05, secs), 3);
        levelled(note_48k(f64::from(fit(m, LO, HI)), dur, vel, art))
    }

    /// A note played as `art` says, held for `secs` seconds, levelled. Under the Composed arrangement it is the
    /// built English horn's (Voice Engine 2, Eh1) played the same way ([`played`]); under Classic the Classic voice's.
    fn art_secs(ctx: &MusicCtx, m: i32, secs: f64, vel: f64, art: &Art) -> Result<Vec<f64>, MusicError> {
        let dur = round_nd(py_max(0.05, secs), 3);
        let m = fit(m, LO, HI);
        if ctx.engine2_of(H).is_none() {
            return Ok(Self::kit_secs(m, secs, vel, art));
        }
        let play = played(f64::from(m), dur, round_nd(vel.clamp(0.0, 1.2), 2), art);
        let x = ctx.note_played(H, &play, round_nd(dur + 0.13, 3))?;
        Ok(levelled(x.to_vec()))
    }

    /// A note played as `art` says, held for `n16` sixteenths.
    fn art(ctx: &MusicCtx, m: i32, n16: f64, vel: f64, art: &Art) -> Result<Vec<f64>, MusicError> {
        Self::art_secs(ctx, m, n16 * ctx.show.grid.s16 * 0.95, vel, art)
    }

    /// The chord at `t` from the English horn's middle: its root from G3 up, its third and its fifth above.
    fn triad(&self, ctx: &MusicCtx, t: f64) -> Result<[i32; 3], MusicError> {
        let chord = ctx.harmony.chord_at(t);
        let root = ctx.harmony.root_above(chord, 55).map_err(bad)?;
        let pcs = ctx.harmony.chord_pcs(chord).map_err(bad)?;
        let up = |j: usize, plain: i32| match (pcs.first(), pcs.get(j)) {
            (Some(r), Some(p)) if (p - r).rem_euclid(12) != 0 => (p - r).rem_euclid(12),
            _ => plain,
        };
        Ok([root, root + up(1, 3), root + up(2, 7)])
    }

    /// The note of the tune it sounds at `t`: the line when it has one there, else the chord's third.
    fn sounded(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        match ctx.play_line(self.name(ctx), t)? {
            Some(m) => Ok(fit(m, 55, 74)),
            None => Ok(self.triad(ctx, t)?[1]),
        }
    }
}

impl Sound for EnglishHornSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.25
    }

    fn send(&self) -> f64 {
        0.32
    }

    /// The alto middle of the band.
    fn band(&self) -> (f64, f64) {
        (150.0, 3600.0)
    }

    /// The swan's call under the VS card: up the minor third, then the fifth held and swelling.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let [r, third, fifth] = self.triad(ctx, 0.0)?;
        let s16 = ctx.show.grid.s16;
        for (j, m) in [r, third].into_iter().enumerate() {
            let x = Self::art(ctx, m, 1.5, 0.85, &Art::LEGATO)?;
            mix.place(&bus, &Sig::Mono(x), t + 1.5 * j as f64 * s16, 0.30, pan);
        }
        let x = swell(Self::art(ctx, fifth, 6.0, 1.0, &Art::ACCENT)?, 0.5, 0.5);
        mix.place(&bus, &Sig::Mono(x), t + 3.0 * s16, 0.30, pan);
        Ok(())
    }

    /// The count: three notes down the chord, then a slurred note into the fight.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let grid = &ctx.show.grid;
        let [r, third, fifth] = self.triad(ctx, grid.bar)?;
        for ((tc, _), m) in grid.count.iter().take(3).zip([fifth, third, r]) {
            mix.place(&bus, &Sig::Mono(self.horn(ctx, m, 2.0, 0.7)?), *tc, 0.24, pan);
        }
        let t = grid.t_fight - 2.0 * grid.s16;
        let x = swell(Self::art(ctx, third, 2.0, 0.8, &Art::LEGATO)?, 0.5, 0.6);
        mix.place(&bus, &Sig::Mono(x), t, 0.22, pan);
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let (s16, beat, t_ko) = (ctx.show.grid.s16, ctx.show.grid.beat, ctx.show.t_ko);
        let t0 = ctx.show.grid.t_fight;
        let jokes = state::jokes(&ctx.rec.events, k);
        let rivers = state::rivers(&ctx.rec.events, k, t_ko);
        // while it plays its joke the line rests: those notes are the horn's
        let resting = |t: f64| jokes.iter().any(|j| t >= j.t0 - 1e-6 && t < j.drop + beat);
        // the line, held softly on every other beat, thinned as it loses (Composed: one note at a time)
        let one = ctx.one_voice(self.name(ctx));
        // Composer 2: where the composer wrote the English horn's part, the player plays its line; the moves keep
        // their sounds
        let written = ctx.writes(self.name(ctx));
        let mut thin = Thinner::new(3.0);
        let mut slot: i64 = py::round_half_even(ctx.q16(t0) / s16) as i64;
        while !written && slot as f64 * s16 < t_ko {
            let tq = slot as f64 * s16;
            let hp = ctx.hp_at(k, tq) / 100.0;
            if thin.keep(slot as f64, hp) && !resting(tq) {
                let m = self.sounded(ctx, tq)?;
                let (sig, g, _) = self.colour(ctx, &self.horn(ctx, m, 7.0, 0.65)?, tq, 1.0, &self.colour_args())?;
                mix.note(&bus, &Sig::Mono(sig), tq, 0.20 * g, pan, one);
            }
            slot += 8;
        }
        let mine = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k));
        for e in mine {
            let tq = ctx.q16(e.t);
            let seed = (e.t * 1000.0) as u64 % 997;
            match e.kind.as_str() {
                // a glide: the water hushes out and the swan sings a slurred note of its tune
                "glide" => {
                    let run = py_max(0.15, e.f(5) - e.t);
                    mix.place("fx", &Sig::Mono(water(run, true, seed)), e.t, 0.05, pan);
                    if !written {
                        let m = self.sounded(ctx, tq)?;
                        let x = swell(Self::art_secs(ctx, m, run, 0.6, &Art::LEGATO)?, 0.4, 0.7);
                        mix.place(&bus, &Sig::Mono(x), tq, 0.15, pan);
                    }
                }
                // the strike: an accented note a fifth up and a soft thud when it lands, a short dry one when not
                "swan_strike" => {
                    let fifth = self.triad(ctx, tq)?[2];
                    if e.i(3) == 1 {
                        mix.place(
                            &bus,
                            &Sig::Mono(Self::art(ctx, fifth, 2.0, 0.95, &Art::ACCENT)?),
                            e.t,
                            0.22,
                            pan,
                        );
                        mix.place("fx", &Sig::Mono(synth::thud(0.18, 260.0, 120.0, 17)), e.t, 0.12, pan);
                    } else {
                        mix.place(
                            &bus,
                            &Sig::Mono(Self::art(ctx, fifth, 1.0, 0.6, &Art::STACCATO)?),
                            e.t,
                            0.14,
                            pan,
                        );
                    }
                }
                // RIVER OF TUONELA: the low root held as long as it flows, its current rushing under it
                "river" => {
                    let end = rivers
                        .iter()
                        .find(|r| (r.t0 - e.t).abs() < 1e-6)
                        .map_or(e.f(7), |r| r.t1);
                    // the current rushes all river long; the low note swells over its first three beats, so the
                    // tune comes back while the river still flows (the sheet's room for it, `river` 3 beats)
                    let flow = py_max(0.3, end.min(t_ko) - e.t);
                    let secs = flow.min(3.0 * beat);
                    let root = fit(self.triad(ctx, tq)?[0] - 12, LO, HI);
                    let x = swell(Self::art_secs(ctx, root, secs, 0.75, &Art::LEGATO)?, 0.3, 0.3);
                    mix.place(&bus, &Sig::Mono(x), tq, 0.22, pan);
                    mix.place("fx", &Sig::Mono(water(flow, false, seed)), e.t, 0.09, 0.0);
                }
                "river_tick" if e.i(3) == 1 => {
                    mix.place("fx", &Sig::Mono(tink(seed)), e.t, 0.06, -pan);
                }
                // STILL WATER: a high note held very softly until the burst
                "still" => {
                    let secs = py_max(0.2, e.f(6).min(t_ko) - e.t);
                    let m = fit(self.triad(ctx, tq)?[2] + 12, LO, HI);
                    let x = swell(Self::art_secs(ctx, m, secs, 0.4, &Art::LEGATO)?, 0.2, 0.9);
                    mix.place(&bus, &Sig::Mono(x), tq, 0.12, pan);
                }
                "still_burst" => {
                    let [r, _, fifth] = self.triad(ctx, tq)?;
                    let x = Self::art(ctx, fifth, 3.0, 1.0, &Art::ACCENT)?;
                    mix.place(&bus, &Sig::Mono(x), e.t, 0.24, pan);
                    if e.i(3) == 1 {
                        let low = Self::art(ctx, r, 3.0, 1.0, &Art::ACCENT)?;
                        mix.place(&bus, &Sig::Mono(low), e.t, 0.16, pan);
                        mix.place("fx", &Sig::Mono(synth::thud(0.35, 150.0, 50.0, 23)), e.t, 0.24, pan);
                        mix.place("fx", &Sig::Mono(water(0.4, true, seed)), e.t, 0.10, pan);
                    }
                }
                // NEITHER ENGLISH NOR A HORN: the name is got wrong, an indignant squawk
                "neither" => {
                    let third = self.triad(ctx, tq)?[1] + 12;
                    let x = Self::art_secs(ctx, third, 0.35, 1.0, &Art::SQUAWK)?;
                    mix.place(&bus, &Sig::Mono(x), e.t, 0.26, pan);
                    let wind = py_max(0.2, e.f(3) - e.t);
                    let growl = swell(
                        Self::art_secs(ctx, self.triad(ctx, tq)?[0], wind * 0.6, 0.9, &Art::FLUTTER)?,
                        0.3,
                        0.9,
                    );
                    mix.place(&bus, &Sig::Mono(growl), e.t + wind * 0.35, 0.2, pan);
                }
                // each stamp: a thud and a squawk, the second higher
                "stamp" => {
                    let which = e.i(3);
                    let [r, third, _] = self.triad(ctx, tq)?;
                    let m = if which == 0 { third } else { r + 12 };
                    let x = Self::art_secs(ctx, m, 0.25, 1.0, &Art::SQUAWK)?;
                    mix.place(&bus, &Sig::Mono(x), e.t, 0.24, pan);
                    let g = if e.i(4) == 1 { 0.26 } else { 0.12 };
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.22, 110.0, 60.0, 31 + which as u64)),
                        e.t,
                        g,
                        0.0,
                    );
                }
                // the bell drops: a fortissimo low note that falls away, and the crash of the bell
                "alto_oboe" => {
                    let r = fit(self.triad(ctx, tq)?[0] - 12, LO, HI);
                    let x = Self::art_secs(ctx, r, 1.4 * beat, 1.0, &Art::FALL)?;
                    mix.place(&bus, &Sig::Mono(x), e.t, 0.34, pan);
                    let g = if e.i(3) == 1 { 0.40 } else { 0.2 };
                    mix.place("fx", &Sig::Mono(synth::thud(0.6, 120.0, 38.0, 29)), e.t, g, 0.0);
                    mix.place("fx", &Sig::Mono(synth::hat(0.3, true)), e.t, g * 0.25, 0.0);
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The horn comes apart: down the chord, the last note falling away, its keys clicking.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t0 = ctx.show.t_hs;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let [r, third, fifth] = self.triad(ctx, t0)?;
        for (j, m) in [fifth, third, r].into_iter().enumerate() {
            let art = if j == 2 { Art::FALL } else { Art::PLAIN };
            let x = Self::art(ctx, m, if j == 2 { 4.0 } else { 2.0 }, 0.7, &art)?;
            mix.place(&bus, &Sig::Mono(x), t0 + 0.16 * j as f64, 0.22, pan);
            mix.place("fx", &Sig::Mono(tink(41 + j as u64)), t0 + 0.16 * j as f64, 0.05, pan);
        }
        Ok(())
    }

    /// The winner's stinger: the swan's call, up the minor third to the fifth held.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let [r, third, fifth] = self.triad(ctx, 0.0)?;
        let s16 = ctx.show.grid.s16;
        for (j, m) in [r, third].into_iter().enumerate() {
            let x = Self::art(ctx, m, 1.0, 0.9, &Art::LEGATO)?;
            mix.place("solo", &Sig::Mono(x), tw + j as f64 * s16, 0.32, 0.0);
        }
        let x = swell(Self::art(ctx, fifth, 10.0, 1.0, &Art::ACCENT)?, 0.6, 0.4);
        mix.place("solo", &Sig::Mono(x), tw + 2.0 * s16, 0.32, 0.0);
        Ok(())
    }

    /// The solo, slurred.
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        // Composer 2: a written English horn's solo is the player's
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
            mix.place(
                "solo",
                &Sig::Mono(self.horn(ctx, fit(m, 55, HI), n16, 0.85)?),
                ts,
                0.46,
                0.0,
            );
        }
        Ok(())
    }

    /// The swan swims home: the chord, softly, one note a sixteenth after another.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let tones = self.triad(ctx, grid.t_reassemble)?;
        let t = ctx.q16(grid.t_reassemble);
        for (j, m) in tones.into_iter().enumerate() {
            let x = Self::art(ctx, m, 3.0, 0.6, &Art::LEGATO)?;
            mix.place("solo", &Sig::Mono(x), t + j as f64 * grid.s16, 0.15, 0.0);
        }
        mix.place("fx", &Sig::Mono(water(0.6, false, 61)), t, 0.04, 0.0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_articulated_note_is_levelled_and_fades_out() {
        for art in [
            Art::STACCATO,
            Art::ACCENT,
            Art::FLUTTER,
            Art::SQUAWK,
            Art::FALL,
            Art::LEGATO,
        ] {
            let x = EnglishHornSound::kit_secs(64, 0.4, 0.9, &art);
            let head = (0.25 * SRF) as usize;
            let rms = (x.iter().take(head).map(|v| v * v).sum::<f64>() / head as f64).sqrt();
            assert!((rms - LEVEL).abs() < 1e-6, "{art:?} {rms}");
            assert!(x.iter().all(|v| v.is_finite()));
            assert_eq!(*x.last().unwrap(), 0.0);
        }
        assert_eq!(fit(90, LO, HI), 66);
        assert_eq!(fit(30, LO, HI), 54);
    }

    #[test]
    fn water_and_a_tink_are_short_finite_sounds() {
        let w = water(0.5, true, 3);
        assert!(!w.is_empty() && w.iter().all(|v| v.is_finite()));
        let c = tink(3);
        assert!(!c.is_empty() && c.len() <= (0.12 * SRF) as usize + 1);
        assert!(c.iter().all(|v| v.is_finite()));
    }
}

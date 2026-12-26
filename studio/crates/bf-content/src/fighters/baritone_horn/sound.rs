//! BARITONE HORN's part in the score: written for the Studio (design
//! `docs/superpowers/specs/2026-12-02-baritone-horn-fighter-design.md`), on the same music context as every other
//! part.
//!
//! The inner voice of the band holds its line softly on every other beat, thinner as it loses. Its three valve caps
//! are its three notes: each cap popping off is a valve click, each landing its chord tone (root, third, fifth), and
//! the triangle closing is the whole chord swelling, open when it catches the enemy and muted when it does not.
//! INVERSION plays the same chord from the third up, a quick tongued note for each cap crossing; SUSPENSION holds
//! the fourth over the root and the fifth for as long as it holds the enemy and resolves to the chord's own third;
//! NOT A EUPHONIUM is an indignant rip into a flutter-tongued growl, a climbing run of tongued notes (one for every
//! tap) and one fortissimo note that falls away.
//!
//! The line is the fighter's voice ([`MusicCtx::note`]); the moves play the synth directly for their articulations
//! ([`super::voice::Art`]): staccato, accent, legato, flutter-tongue, rip, fall and the mute.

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

/// The second form's part (THE TOREADOR); what is in this file is the first form's.
#[path = "sound_form2.rs"]
mod form2;

/// The name the part's errors carry.
const H: &str = "BARITONE HORN";

/// The lowest and highest notes the part plays (G2 to Bb4).
const LO: i32 = 43;
const HI: i32 = 70;

/// The level every articulated note is brought to (the RMS of its first quarter second).
const LEVEL: f64 = 0.16;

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

/// A valve cap popping off: a small dry metal click.
fn click(seed: u64) -> Vec<f64> {
    let mut x = synth::hat(0.025, false);
    let knock = synth::thud(0.04, 900.0, 420.0, seed);
    for (v, k) in x.iter_mut().zip(&knock) {
        *v = *v * 0.6 + k * 0.5;
    }
    x
}

/// How the built baritone plays a note asked as `art` (the kit's articulations): staccato a short note stopped on
/// the tongue, an accent, legato on a soft "d" tongue, flutter-tongue, a rip up from a fourth under, a fall of seven
/// semitones over the note's last 0.18 s, and the straight mute.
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
    } else if *art == Art::RIP {
        Play {
            accent: 0.5,
            scoop: Some(Bend {
                cents: -500.0,
                at: 0.0,
                over: 0.07,
            }),
            ..base
        }
    } else if *art == Art::FALL {
        Play {
            bend: Some(Bend {
                cents: -700.0,
                at: round_nd((dur - 0.18).max(0.0), 3),
                over: 0.18,
            }),
            ..base
        }
    } else if *art == Art::MUTED {
        Play {
            mute: Mute::Straight,
            ..base
        }
    } else {
        base
    }
}

/// BARITONE HORN's part.
#[derive(Clone, Copy, Debug)]
pub struct BaritoneHornSound {
    k: usize,
}

impl BaritoneHornSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BaritoneHornSound {
        BaritoneHornSound { k }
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

    /// A note played as `art` says, held for `secs` seconds, as the kit makes it (`note_48k`), levelled.
    fn kit_secs(m: i32, secs: f64, vel: f64, art: &Art) -> Vec<f64> {
        let dur = round_nd(py_max(0.05, secs), 3);
        levelled(note_48k(f64::from(fit(m, LO, HI)), dur, vel, art))
    }

    /// A note played as `art` says, held for `secs` seconds, levelled. Under the Composed arrangement it is the
    /// built baritone's (Voice Engine 2, Bh1) played the same way ([`played`]), as long as the kit's; under Classic
    /// the kit's, to the sample.
    fn art_secs(ctx: &MusicCtx, m: i32, secs: f64, vel: f64, art: &Art) -> Result<Vec<f64>, MusicError> {
        let dur = round_nd(py_max(0.05, secs), 3);
        let m = fit(m, LO, HI);
        if ctx.engine2_of(H).is_none() {
            return Ok(Self::kit_secs(m, secs, vel, art));
        }
        let play = played(f64::from(m), dur, round_nd(vel.clamp(0.0, 1.2), 2), art);
        let x = ctx.note_played(H, &play, round_nd(dur + 0.14, 3))?;
        Ok(levelled(x.to_vec()))
    }

    /// A note played as `art` says, held for `n16` sixteenths.
    fn art(ctx: &MusicCtx, m: i32, n16: f64, vel: f64, art: &Art) -> Result<Vec<f64>, MusicError> {
        Self::art_secs(ctx, m, n16 * ctx.show.grid.s16 * 0.95, vel, art)
    }

    /// The note of the tune it sounds at `t`: the line when it has one there (counted under the Composed
    /// arrangement), else the chord's third.
    fn sounded(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        match ctx.play_line(self.name(ctx), t)? {
            Some(m) => Ok(fit(m, 46, 67)),
            None => Ok(self.triad(ctx, t)?[1]),
        }
    }

    /// The chord at `t` as its three caps play it: the root from Bb2 up, its third and its fifth above.
    fn triad(&self, ctx: &MusicCtx, t: f64) -> Result<[i32; 3], MusicError> {
        let chord = ctx.harmony.chord_at(t);
        let root = ctx.harmony.root_above(chord, 46).map_err(bad)?;
        let pcs = ctx.harmony.chord_pcs(chord).map_err(bad)?;
        let up = |j: usize, plain: i32| match (pcs.first(), pcs.get(j)) {
            (Some(r), Some(p)) if (p - r).rem_euclid(12) != 0 => (p - r).rem_euclid(12),
            _ => plain,
        };
        Ok([root, root + up(1, 4), root + up(2, 7)])
    }

    /// The three notes a figure of `mode` plays at `t`, in the order its caps land: TRIAD root, third, fifth;
    /// INVERSION the third, the fifth and the root on top; SUSPENSION the root, the fourth and the fifth.
    fn caps(&self, ctx: &MusicCtx, t: f64, mode: i64) -> Result<[i32; 3], MusicError> {
        let [r, third, fifth] = self.triad(ctx, t)?;
        Ok(match mode {
            1 => [third, fifth, r + 12],
            2 => [r, r + 5, fifth],
            _ => [r, third, fifth],
        })
    }

    /// Three notes stacked on its bus (placed, so a one-voice horn keeps all three), the middle one a touch softer.
    #[allow(clippy::too_many_arguments)]
    fn stack(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        bus: &str,
        notes: [i32; 3],
        t: f64,
        n16: f64,
        vel: f64,
        art: &Art,
        gain: f64,
        from: f64,
    ) -> Played {
        for (j, (m, g)) in notes.into_iter().zip([1.0, 0.8, 0.9]).enumerate() {
            let x = swell(Self::art(ctx, m, n16, vel, art)?, from, 0.5);
            mix.place(bus, &Sig::Mono(x), t + 0.008 * j as f64, gain * g, self.pan());
        }
        Ok(())
    }
}

impl Sound for BaritoneHornSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.3
    }

    fn send(&self) -> f64 {
        0.28
    }

    /// The tenor middle of the band.
    fn band(&self) -> (f64, f64) {
        (110.0, 2800.0)
    }

    /// Its three notes under the VS card, then the chord.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        if self.is_form2(ctx) {
            return self.form2_title(ctx, mix, t);
        }
        let (bus, pan) = (self.bus(ctx), self.pan());
        let tones = self.triad(ctx, 0.0)?;
        let s16 = ctx.show.grid.s16;
        for (j, m) in tones.into_iter().enumerate() {
            let x = Self::art(ctx, m, 1.0, 0.9, &Art::STACCATO)?;
            mix.place(&bus, &Sig::Mono(x), t + j as f64 * s16, 0.30, pan);
        }
        self.stack(ctx, mix, &bus, tones, t + 3.0 * s16, 6.0, 1.0, &Art::ACCENT, 0.26, 0.6)?;
        Ok(())
    }

    /// The count: the root, the third and the fifth, then the whole chord into the fight.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if self.is_form2(ctx) {
            return self.form2_count(ctx, mix);
        }
        let (bus, pan) = (self.bus(ctx), self.pan());
        let grid = &ctx.show.grid;
        let tones = self.triad(ctx, grid.bar)?;
        for ((tc, _), m) in grid.count.iter().take(3).zip(tones) {
            mix.place(&bus, &Sig::Mono(self.horn(ctx, m, 2.0, 0.7)?), *tc, 0.24, pan);
        }
        let t = grid.t_fight - 2.0 * grid.s16;
        self.stack(ctx, mix, &bus, tones, t, 2.0, 0.8, &Art::PLAIN, 0.18, 0.7)?;
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if self.is_form2(ctx) {
            return self.form2_line(ctx, mix);
        }
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let (s16, beat, t_ko) = (ctx.show.grid.s16, ctx.show.grid.beat, ctx.show.t_ko);
        let t0 = ctx.show.grid.t_fight;
        let ropes = state::ropes(&ctx.rec.events, k);
        let holds = state::holds(&ctx.rec.events, k, t_ko);
        // while it holds the enemy or plays its rope the line rests: those notes are the horn's
        let resting = |t: f64| {
            ropes.iter().any(|r| t >= r.t0 - 1e-6 && t < r.last + beat)
                || holds.iter().any(|h| t >= h.t0 - 1e-6 && t < h.t1)
        };
        // the line, held softly on every other beat, thinned as it loses (Composed: one note at a time)
        let one = ctx.one_voice(self.name(ctx));
        // Composer 2: where the composer wrote the baritone horn's part, the player plays its line and the notes
        // of its caps; a closed triangle keeps its whole chord, and the special moves their sounds
        let written = ctx.writes(self.name(ctx));
        let mut thin = Thinner::new(3.0);
        let mut slot: i64 = py::round_half_even(ctx.q16(t0) / s16) as i64;
        while !written && slot as f64 * s16 < t_ko {
            let tq = slot as f64 * s16;
            let hp = ctx.hp_at(k, tq) / 100.0;
            if thin.keep(slot as f64, hp) && !resting(tq) {
                let m = self.sounded(ctx, tq)?;
                let (sig, g, _) = self.colour(ctx, &self.horn(ctx, m, 7.0, 0.7)?, tq, 1.0, &self.colour_args())?;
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
            match e.kind.as_str() {
                // a cap popping off its valve: a click
                "cap_pop" => {
                    let seed = (e.t * 1000.0) as u64 % 997;
                    mix.place("fx", &Sig::Mono(click(seed)), e.t, 0.10, pan);
                }
                // a cap landing: its note of the chord, tongued short (SUSPENSION's caps land as its held chord
                // starts, or as its muted miss sounds: `suspend` plays those)
                "cap_land" if e.i(4) != 2 && !written => {
                    let (cap, mode) = (usize::try_from(e.i(3)).unwrap_or(0).min(2), e.i(4));
                    let m = self.caps(ctx, tq, mode)?[cap];
                    mix.place(
                        &bus,
                        &Sig::Mono(Self::art(ctx, m, 1.5, 0.8, &Art::STACCATO)?),
                        tq,
                        0.22,
                        pan,
                    );
                }
                // INVERSION: a cap crossing to the next corner, a quick tongued note up the chord
                "cap_cross" => {
                    let cap = usize::try_from(e.i(3)).unwrap_or(0).min(2);
                    let m = self.caps(ctx, tq, 1)?[cap] + 12;
                    mix.place(
                        &bus,
                        &Sig::Mono(Self::art(ctx, m, 1.0, 0.9, &Art::STACCATO)?),
                        e.t,
                        0.20,
                        pan,
                    );
                }
                // the triangle closes: the whole chord, open and swelling when it catches the enemy, muted when
                // it does not
                "chord" => {
                    let (landed, mode) = (e.i(3) == 1, e.i(5));
                    let tones = self.caps(ctx, tq, mode)?;
                    if landed {
                        self.stack(ctx, mix, &bus, tones, tq, 4.0, 1.0, &Art::ACCENT, 0.24, 0.55)?;
                        mix.place("fx", &Sig::Mono(synth::thud(0.25, 150.0, 55.0, 19)), e.t, 0.20, pan);
                    } else if !written {
                        self.stack(ctx, mix, &bus, tones, tq, 2.0, 0.6, &Art::MUTED, 0.12, 0.8)?;
                    }
                }
                // SUSPENSION: the fourth held over the root and the fifth for as long as it holds the enemy; a
                // missed one is a short muted one
                "suspend" => {
                    let tones = self.caps(ctx, tq, 2)?;
                    if e.i(3) == 1 {
                        let end = holds
                            .iter()
                            .find(|h| (h.t0 - e.t).abs() < 1e-6)
                            .map_or(e.t + 2.0 * beat, |h| h.t1);
                        let n16 = py_max(2.0, (end - tq) / s16);
                        self.stack(ctx, mix, &bus, tones, tq, n16, 0.8, &Art::LEGATO, 0.20, 0.5)?;
                    } else {
                        self.stack(ctx, mix, &bus, tones, tq, 1.5, 0.6, &Art::MUTED, 0.12, 0.8)?;
                    }
                }
                // the resolve: the fourth falls to the chord's own third, the chord rings out
                "resolve" => {
                    let tones = self.caps(ctx, tq, 0)?;
                    self.stack(ctx, mix, &bus, tones, tq, 6.0, 1.0, &Art::ACCENT, 0.26, 0.7)?;
                    if e.i(3) == 1 {
                        mix.place("fx", &Sig::Mono(synth::thud(0.4, 130.0, 45.0, 23)), e.t, 0.28, pan);
                    }
                }
                _ => {}
            }
        }
        // NOT A EUPHONIUM
        for r in ropes.iter().filter(|r| r.t0 < t_ko) {
            let tq = ctx.q16(r.t0);
            let [root, _, fifth] = self.triad(ctx, tq)?;
            // the name is got wrong: an indignant rip up to the fifth, then a flutter-tongued growl winding up
            let wind = py_max(0.2, r.drill - r.t0);
            let rip = Self::art_secs(ctx, fifth + 12, wind * 0.45, 1.0, &Art::RIP)?;
            mix.place(&bus, &Sig::Mono(rip), r.t0, 0.30, pan);
            let growl = swell(Self::art_secs(ctx, root, wind * 0.5, 1.0, &Art::FLUTTER)?, 0.4, 0.9);
            mix.place(&bus, &Sig::Mono(growl), r.t0 + wind * 0.5, 0.28, pan);
            // the rope: one tongued note for every tap, climbing the scale
            let taps = usize::try_from(r.taps).unwrap_or(0);
            let gap = if taps > 1 {
                py_max(0.0, (r.last - beat - r.drill) / (taps - 1) as f64)
            } else {
                0.0
            };
            let chord = ctx.harmony.chord_at(tq);
            let scale = ctx.harmony.scale_notes(root, HI, Some(chord)).map_err(bad)?;
            let mut top = root;
            for j in 0..taps {
                let tj = r.drill + j as f64 * gap;
                if tj >= t_ko {
                    break;
                }
                let m = scale.get(j).copied().unwrap_or(top);
                top = m;
                let art = if j % 4 == 0 { Art::ACCENT } else { Art::STACCATO };
                let x = Self::art_secs(ctx, m, py_max(0.05, gap * 0.8), 0.9, &art)?;
                mix.place(&bus, &Sig::Mono(x), tj, 0.20 + 0.008 * j as f64, pan);
            }
            // the last note: fortissimo, and it falls away
            if r.last < t_ko + 0.01 {
                let landed =
                    ctx.rec.events.iter().any(|e| {
                        e.kind == "rope_end" && e.who() == Some(k) && (e.t - r.last).abs() < 0.05 && e.i(3) == 1
                    });
                let m = fit(root + 12, 55, HI);
                let x = Self::art_secs(ctx, m, 1.6 * beat, 1.0, &Art::FALL)?;
                mix.place(&bus, &Sig::Mono(x), r.last, 0.36, pan);
                let low = Self::art_secs(ctx, m - 12, 1.2 * beat, 1.0, &Art::ACCENT)?;
                mix.place(&bus, &Sig::Mono(low), r.last, 0.22, pan);
                if landed {
                    mix.place("fx", &Sig::Mono(synth::thud(0.6, 120.0, 38.0, 29)), r.last, 0.40, 0.0);
                    mix.place("fx", &Sig::Mono(synth::hat(0.3, true)), r.last, 0.10, 0.0);
                }
            }
        }
        Ok(())
    }

    /// The second form's moves, when all the fight's notes are in the mix: everything gives way to them.
    fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if self.is_form2(ctx) {
            return self.form2_fight(ctx, mix);
        }
        Ok(())
    }

    /// The horn comes apart: its three notes fall off one by one, the last falling away.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if self.is_form2(ctx) {
            return self.form2_fall(ctx, mix);
        }
        let t0 = ctx.show.t_hs;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let [r, third, fifth] = self.triad(ctx, t0)?;
        for (j, m) in [fifth, third, r].into_iter().enumerate() {
            let art = if j == 2 { Art::FALL } else { Art::PLAIN };
            let x = Self::art(ctx, m, if j == 2 { 4.0 } else { 2.0 }, 0.7, &art)?;
            mix.place(&bus, &Sig::Mono(x), t0 + 0.16 * j as f64, 0.22, pan);
            mix.place("fx", &Sig::Mono(click(41 + j as u64)), t0 + 0.16 * j as f64, 0.08, pan);
        }
        Ok(())
    }

    /// The winner's stinger: up its three notes and the chord held.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        if self.is_form2(ctx) {
            return self.form2_wins(ctx, mix, tw);
        }
        let tones = self.triad(ctx, 0.0)?;
        let s16 = ctx.show.grid.s16;
        for (j, m) in tones.into_iter().enumerate() {
            let x = Self::art(ctx, m, 1.0, 0.9, &Art::STACCATO)?;
            mix.place("solo", &Sig::Mono(x), tw + j as f64 * s16, 0.32, 0.0);
        }
        for (m, g) in [tones[0], tones[1], tones[2], tones[0] + 12]
            .into_iter()
            .zip([0.30, 0.22, 0.24, 0.26])
        {
            let x = swell(Self::art(ctx, m, 10.0, 1.0, &Art::ACCENT)?, 0.6, 0.4);
            mix.place("solo", &Sig::Mono(x), tw + 3.0 * s16, g, 0.0);
        }
        Ok(())
    }

    /// The solo, slurred.
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        // Composer 2: a written baritone horn's solo is the player's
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
                &Sig::Mono(self.horn(ctx, fit(m, 46, HI), n16, 0.85)?),
                ts,
                0.46,
                0.0,
            );
        }
        Ok(())
    }

    /// Its caps come home: the three notes, softly, one a sixteenth after another.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if self.is_form2(ctx) {
            return self.form2_whole(ctx, mix);
        }
        let grid = &ctx.show.grid;
        let tones = self.triad(ctx, grid.t_reassemble)?;
        let t = ctx.q16(grid.t_reassemble);
        for (j, m) in tones.into_iter().enumerate() {
            let x = Self::art(ctx, m + 12, 3.0, 0.6, &Art::LEGATO)?;
            mix.place("solo", &Sig::Mono(x), t + j as f64 * grid.s16, 0.15, 0.0);
            mix.place(
                "fx",
                &Sig::Mono(click(53 + j as u64)),
                t + j as f64 * grid.s16,
                0.05,
                0.0,
            );
        }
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
            Art::RIP,
            Art::FALL,
            Art::MUTED,
        ] {
            let x = BaritoneHornSound::kit_secs(58, 0.4, 0.9, &art);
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
    fn a_swell_grows_and_a_click_is_short() {
        let x = swell(vec![1.0; 100], 0.5, 0.5);
        assert_eq!((x[0], x[99]), (0.5, 1.0));
        assert!(x.windows(2).all(|w| w[1] >= w[0]));
        let c = click(3);
        assert!(!c.is_empty() && c.len() <= (0.12 * SRF) as usize + 1);
        assert!(c.iter().all(|v| v.is_finite()));
    }
}

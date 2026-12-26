//! BASS SAX's part in the score: written for the Studio (design
//! `docs/superpowers/specs/2026-12-02-bass-sax-fighter-design.md`), on the same music context as every other part.
//!
//! It honks the bass line as a 1920s dance band's bass sax did: a short, bouncing note on every beat, thinner as it
//! loses. A pad tossed out is a key clack and lands with a thunk; every bumper pop is a slap-tongue note a scale
//! step higher than the pop before it in the chain, with the bumper's bell; FLIPPERS clack on every beat and honk
//! when they bat the enemy; MULTIBALL's pearls tick off the ropes and ring off the bumpers; TILT is one long growled
//! honk that slides down a fourth until the slam cuts it off.

use bf_core::harmony::HarmonyError;
use bf_core::py::{self, py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples, Thinner, event_is_str};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Play, Technique};

use super::{state, voice};

/// The name the part's errors carry.
const H: &str = "BASS SAX";

/// The steps a chain of pops climbs, in semitones over the chord's root: a minor pentatonic scale.
const CLIMB: [i32; 7] = [0, 3, 5, 7, 10, 12, 15];

/// The lowest and highest note of its bass line.
const LINE: (i32, i32) = (32, 48);

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// The note the `n`th pop of a chain sounds over the root `root` (`n` from 1).
fn pop_note(root: i32, n: i64) -> i32 {
    let i = (n.max(1) - 1) as usize;
    root + 12 + CLIMB[i.min(CLIMB.len() - 1)]
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// BASS SAX's part.
#[derive(Clone, Copy, Debug)]
pub struct BassSaxSound {
    k: usize,
}

impl BassSaxSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassSaxSound {
        BassSaxSound { k }
    }

    /// A little to its own side.
    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// A reed note held for `n16` sixteenths.
    fn note(&self, ctx: &MusicCtx, m: i32, n16: f64, vel: f64) -> Samples {
        let dur = round_nd(py_max(0.1, n16 * ctx.show.grid.s16 * 0.92), 3);
        let x = ctx.note(
            &ctx.cfg[self.k].pp,
            f64::from(m),
            dur,
            round_nd(dur + 0.3, 2),
            round_nd(vel, 1),
        )?;
        Ok(x.to_vec())
    }

    /// A slap-tongue pop (`voice::slap`). Under the Composed arrangement the built bass sax's slap tongue (Voice
    /// Engine 2, Bx1), as long as the kit's and at its level; under Classic the kit's, to the sample.
    fn slap(&self, ctx: &MusicCtx, m: f64, vel: f64, seed: u64) -> Result<Vec<f64>, MusicError> {
        let old = voice::slap(m, vel, seed);
        let play = Play {
            technique: Technique::Slap,
            ..Play::plain(m, 0.07, round_nd(vel.clamp(0.0, 1.2), 2))
        };
        self.built(ctx, &play, old)
    }

    /// A growled honk starting `bend` semitones off and sliding onto the note over `over` seconds (`voice::honk`).
    /// Under the Composed arrangement the built bass sax's growl, accented, scooped the same way, as long as the kit's
    /// and at its level; under Classic the kit's.
    #[allow(clippy::too_many_arguments)] // the kit's call, and the context
    fn honk(
        &self,
        ctx: &MusicCtx,
        m: f64,
        dur: f64,
        vel: f64,
        bend: f64,
        over: f64,
        seed: u64,
    ) -> Result<Vec<f64>, MusicError> {
        let old = voice::honk(m, dur, vel, bend, over, seed);
        let play = Play {
            technique: Technique::Growl,
            accent: 0.6,
            scoop: (over > 0.0 && bend != 0.0).then(|| Bend {
                cents: round_nd(100.0 * bend, 1),
                at: 0.0,
                over: round_nd(over, 3),
            }),
            ..Play::plain(m, round_nd(dur.max(0.0), 3), round_nd(vel.clamp(0.0, 1.2), 2))
        };
        self.built(ctx, &play, old)
    }

    /// `play` on the built instrument under Composed, `old`'s length and its first quarter second's level; `old`
    /// itself under Classic.
    fn built(&self, ctx: &MusicCtx, play: &Play, old: Vec<f64>) -> Result<Vec<f64>, MusicError> {
        let head = old.len().min((0.25 * SRF) as usize);
        let rms = (old[..head].iter().map(|v| v * v).sum::<f64>() / head.max(1) as f64).sqrt();
        if old.len() < 8 || rms <= 0.0 || !rms.is_finite() {
            return Ok(old);
        }
        let pp = &ctx.cfg[self.k].pp;
        let cap = old.len() as f64 / SRF;
        match crate::fighters::clarinet::sound::built_reed(ctx, pp, play, cap, Some((0.25, rms)))? {
            Some(x) => Ok(x.to_vec()),
            None => Ok(old),
        }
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

    /// The chord's root at `t`, from its low A flat up.
    fn root(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        ctx.harmony.root_above(ctx.harmony.chord_at(t), LINE.0).map_err(bad)
    }

    /// The bass line's note at `t`: the line when it has one there, else the chord's root.
    fn line(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        match ctx.line_at(self.name(ctx), t)? {
            Some(m) => Ok(Self::fit(m, LINE.0, LINE.1)),
            None => self.root(ctx, t),
        }
    }

    /// The note a note of the bass line sounds at `t`: as [`BassSaxSound::line`], read through
    /// [`MusicCtx::play_line`] (under Composed the note is counted there, and in a moving style it is never the
    /// note before it).
    fn sounded(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        match ctx.play_line(self.name(ctx), t)? {
            Some(m) => Ok(Self::fit(m, LINE.0, LINE.1)),
            None => self.root(ctx, t),
        }
    }
}

impl Sound for BassSaxSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    fn send(&self) -> f64 {
        0.18
    }

    /// The low reeds: under the tenor, over the tuba's rumble.
    fn band(&self) -> (f64, f64) {
        (45.0, 420.0)
    }

    /// One huge slapped honk under the VS card, sliding up into its note.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let r = self.root(ctx, 0.0)?;
        mix.place(
            &bus,
            &Sig::Mono(self.honk(ctx, f64::from(r), 0.9, 1.0, -3.0, 0.12, 3)?),
            t,
            0.40,
            pan,
        );
        mix.place(&bus, &Sig::Mono(self.slap(ctx, f64::from(r), 1.0, 5)?), t, 0.30, pan);
        mix.place(&bus, &Sig::Mono(synth::chime(f64::from(r + 36), 0.5)), t, 0.07, pan);
        Ok(())
    }

    /// The count: three slap-tongue pops, then the fifth into the fight.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let grid = &ctx.show.grid;
        let r = self.root(ctx, grid.bar)?;
        for (j, (tc, _)) in grid.count.iter().take(3).enumerate() {
            mix.place(
                &bus,
                &Sig::Mono(self.slap(ctx, f64::from(r + 12), 0.9, 7 + j as u64)?),
                *tc,
                0.30,
                pan,
            );
        }
        let m = self.line(ctx, grid.t_fight)?;
        mix.place(
            &bus,
            &Sig::Mono(self.note(ctx, Self::fit(m + 7, LINE.0, LINE.1 + 7), 2.0, 0.9)?),
            grid.t_fight - 2.0 * grid.s16,
            0.28,
            pan,
        );
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let (s16, t_ko) = (ctx.show.grid.s16, ctx.show.t_ko);
        let t0 = ctx.show.grid.t_fight;
        let tilts = state::tilts(&ctx.rec.events, k, t_ko);
        // the bass line, a short bouncing note every beat, thinned as it loses; a TILT's long honk takes its place
        // (Composed: one note at a time, each ending as the next is tongued)
        let one = ctx.one_voice(self.name(ctx));
        let mut thin = Thinner::new(3.0);
        let mut slot: i64 = py::round_half_even(ctx.q16(t0) / s16) as i64;
        // written by the composer: its part is the bass line, the table keeps its bells, clacks and the TILT honk
        let written = ctx.writes(self.name(ctx));
        while !written && (slot as f64 * s16) < t_ko {
            let tq = slot as f64 * s16;
            let hp = ctx.hp_at(k, tq) / 100.0;
            if thin.keep(slot as f64, hp) && state::tilt_at(&tilts, tq).is_none() {
                let m = self.sounded(ctx, tq)?;
                // beats 1 and 3 are the two-beat's long notes, 2 and 4 its short answers
                let strong = slot.rem_euclid(8) == 0;
                let (n16, vel, g) = if strong { (3.0, 0.9, 0.30) } else { (1.5, 0.7, 0.22) };
                let (sig, gc, _) = self.colour(ctx, &self.note(ctx, m, n16, vel)?, tq, 1.0, &self.colour_args())?;
                mix.note(&bus, &Sig::Mono(sig), tq, g * gc, pan, one);
            }
            slot += 4;
        }
        let mine = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k));
        for e in mine {
            let tq = ctx.q16(e.t);
            let seed = seed_at(e.t);
            match e.kind.as_str() {
                // a pad flicked off the horn: a key clack
                "bumper_toss" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.05, 760.0, 420.0, seed)), e.t, 0.07, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.02, false)), e.t, 0.04, pan);
                }
                // it lands flat on the floor: a thunk
                "bumper" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.12, 170.0, 80.0, seed)), e.t, 0.13, pan);
                }
                // a pop: a slap-tongue note one step up the scale for each pop of the chain, and the bumper's bell
                "bumper_pop" => {
                    let n = e.f(4) as i64;
                    let m = pop_note(self.root(ctx, tq)?, n);
                    let g = 0.24 + 0.02 * (n.min(6) as f64);
                    if !written {
                        mix.place(&bus, &Sig::Mono(self.slap(ctx, f64::from(m), 0.9, seed)?), e.t, g, pan);
                    }
                    mix.place("fx", &Sig::Mono(synth::chime(f64::from(m + 24), 0.22)), e.t, 0.07, pan);
                }
                // a chain earned another pad: two bells up
                "bumper_grow" => {
                    let r = self.root(ctx, tq)?;
                    for (j, up) in [36, 43].into_iter().enumerate() {
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::chime(f64::from(r + up), 0.3)),
                            e.t + 0.07 * j as f64,
                            0.08,
                            pan,
                        );
                    }
                }
                // both levers flip: a clack
                "flip" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.07, 440.0, 210.0, seed)), e.t, 0.11, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.04, false)), e.t, 0.07, pan);
                }
                // a lever bats the enemy: a short hard honk
                "hit" if !written && event_is_str(H, e, 7, "flipper")? => {
                    let r = self.root(ctx, tq)?;
                    mix.place(
                        &bus,
                        &Sig::Mono(self.honk(ctx, f64::from(r + 12), 0.16, 1.0, -2.0, 0.05, seed)?),
                        e.t,
                        0.34,
                        pan,
                    );
                }
                // a pearl comes off a rope (a tick) or a bumper (a bell, higher for each pearl)
                "pearl_bounce" => match e.f(4) as i64 {
                    0 => mix.place("fx", &Sig::Mono(synth::hat(0.015, false)), e.t, 0.05, pan),
                    1 => {
                        let r = self.root(ctx, tq)?;
                        let up = CLIMB[(e.f(3) as i64).clamp(0, 2) as usize + 1];
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::chime(f64::from(r + 36 + up), 0.28)),
                            e.t,
                            0.10,
                            pan,
                        );
                    }
                    _ => {}
                },
                // a pearl stings the enemy: a small plucked pop
                "hit" if event_is_str(H, e, 7, "pearl")? => {
                    let r = self.root(ctx, tq)?;
                    mix.place("fx", &Sig::Mono(synth::pluck(f64::from(r + 36), 0.12)), e.t, 0.12, pan);
                }
                // each pearl leaves the horn with a pop of the key
                "pearl" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.05, 900.0, 500.0, seed)), e.t, 0.08, pan);
                }
                // TILT: one long growled honk, a fourth above the root, that slides down onto it until the slam
                "tilt_start" => {
                    let end = tilts
                        .iter()
                        .find(|w| (w.t0 - e.t).abs() < 1e-6)
                        .map_or(e.t + 1.0, |w| w.t_end);
                    let dur = py_max(0.3, end - e.t - 0.03);
                    let r = self.root(ctx, tq)?;
                    mix.place(
                        &bus,
                        &Sig::Mono(self.honk(ctx, f64::from(r + 12), dur, 1.0, 5.0, dur, seed)?),
                        e.t,
                        0.36,
                        pan,
                    );
                }
                // the floor tips: a heavy clunk
                "tilt_tip" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.3, 120.0, 46.0, 19)), e.t, 0.26, pan);
                }
                // the slam into the ropes cuts the honk off
                "tilt_slam" => {
                    let landed = e.f(5) != 0.0;
                    let g = if landed { 1.0 } else { 0.45 };
                    mix.place("fx", &Sig::Mono(synth::thud(0.5, 150.0, 40.0, 29)), e.t, 0.42 * g, 0.0);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::kick(1.0, 0.35, 130.0, 42.0)),
                        e.t,
                        0.30 * g,
                        0.0,
                    );
                    if landed {
                        mix.place("fx", &Sig::Mono(synth::hat(0.1, true)), e.t, 0.10, 0.0);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The pads drop off the horn: three falling slap-tongue notes and a low knock.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t0 = ctx.show.t_hs;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let m0 = self.line(ctx, t0)? + 12;
        for j in 0..3u32 {
            let m = m0 - 5 * j as i32;
            mix.place(
                &bus,
                &Sig::Mono(self.slap(ctx, f64::from(m), 0.8, 31 + u64::from(j))?),
                t0 + 0.13 * f64::from(j),
                0.26,
                pan,
            );
        }
        mix.place("fx", &Sig::Mono(synth::thud(0.5, 120.0, 40.0, 41)), t0, 0.3, pan);
        Ok(())
    }

    /// The winner's stinger: the root, then a honk on the fifth with every bumper's bell.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let r = self.root(ctx, 0.0)?;
        let s16 = ctx.show.grid.s16;
        mix.place("solo", &Sig::Mono(self.note(ctx, r, 4.0, 1.0)?), tw, 0.42, 0.0);
        mix.place(
            "solo",
            &Sig::Mono(self.honk(ctx, f64::from(r + 7), 8.0 * s16, 1.0, -2.0, 0.08, 43)?),
            tw + 4.0 * s16,
            0.36,
            0.0,
        );
        for (j, up) in [36, 43, 48].into_iter().enumerate() {
            mix.place(
                "solo",
                &Sig::Mono(synth::chime(f64::from(r + up), 0.4)),
                tw + 4.0 * s16 + 0.06 * j as f64,
                0.07,
                0.0,
            );
        }
        Ok(())
    }

    /// The solo, on its reed (an octave up where the tune would growl).
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        // Composer 2: a written bass sax's solo is the player's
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
                &Sig::Mono(self.note(ctx, Self::fit(m, 39, 58), n16, 0.9)?),
                ts,
                0.50,
                0.0,
            );
        }
        Ok(())
    }

    /// Its pads come home on two soft notes.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let r = self.root(ctx, grid.t_reassemble)?;
        let t = ctx.q16(grid.t_reassemble);
        mix.place("solo", &Sig::Mono(self.note(ctx, r + 12, 4.0, 0.7)?), t, 0.22, 0.0);
        mix.place(
            "solo",
            &Sig::Mono(self.note(ctx, r + 19, 4.0, 0.6)?),
            t + 4.0 * grid.s16,
            0.18,
            0.0,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_climbs_and_stops_at_the_top() {
        assert_eq!(pop_note(34, 1), 46);
        assert_eq!(pop_note(34, 2), 49);
        assert_eq!(pop_note(34, 6), 58);
        assert_eq!(pop_note(34, 99), pop_note(34, 7));
        assert_eq!(pop_note(34, 0), 46);
        assert_eq!(BassSaxSound::fit(70, 32, 48), 46);
        assert_eq!(seed_at(-1.0), 0);
    }
}

//! OPHICLEIDE's part in the score: written for the Studio (design
//! `docs/superpowers/specs/2026-12-02-ophicleide-fighter-design.md`), on the same music context as every other part.
//!
//! It plays the bass line where the tuba would later sit: a held note on each beat and a tongued pick-up into every
//! other one, thinner as it loses. Every key clap is a dry pad slap with the tube ringing at the bass note, and a
//! bite adds a short brass bark. SHED SKIN is a dry rustle, and the husk's claps are the same slap an octave up.
//! CONSTRICT is a creak that tightens under a low note bent up into pitch, then a note that swells a semitone higher
//! on every squeeze. THE SERPENT is announced by a flutter-tongued growl and arrives on the opening of the Dies irae
//! in bare low octaves.
//!
//! All of that is its first form. The second (the most famous snake in the world: WHIPLASH, FORBIDDEN FRUIT, SNAKE, BAD HAIR DAY,
//! and how it wins and loses) is in [`form2`].

use bf_core::dmath;
use bf_core::harmony::HarmonyError;
use bf_core::py::{self, py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples, Thinner, event_is_str};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::{Bed, Played, Sound};

use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique};

use super::sound_form2 as form2;
use super::state;
use super::voice::{self, Art};

/// The name the part's errors carry.
pub(super) const H: &str = "OPHICLEIDE";

/// The Dies irae's opening, in semitones from the home note: the first eight notes of the chant.
const CHANT: [i32; 8] = [3, 2, 3, 0, 2, -2, 0, 0];

pub(super) fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// `int(x * SR)`.
fn samples(seconds: f64) -> usize {
    (py_max(0.0, seconds) * SRF) as usize
}

/// A creak that tightens over `dur` seconds: dry knocks that come closer and closer together and rise in pitch, like
/// a rope wound taut.
fn creak(dur: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    let mut out = vec![0.0; n];
    let grain = synth::bp(&synth::noise(seed, samples(0.03).max(8)), 500.0, 2400.0, FILTER_O);
    let (mut t, mut gap, mut j) = (0.0, dur / 6.0, 0.0);
    while t < dur && gap > 0.004 {
        let i0 = samples(t);
        let hz = 180.0 + 420.0 * (t / dur.max(1e-6));
        for (i, g) in grain.iter().enumerate() {
            let Some(o) = out.get_mut(i0 + i) else { break };
            let ts = i as f64 / SRF;
            let knock = dmath::sin(dmath::TAU * hz * ts) * 0.8 + g * 0.6;
            *o += knock * dmath::exp(-ts / 0.007) * (0.5 + 0.5 * (t / dur.max(1e-6)));
        }
        t += gap;
        gap *= 0.84;
        j += 1.0;
        if j > 200.0 {
            break;
        }
    }
    out
}

/// A dry rustle: a husk of old skin left behind.
fn rustle(dur: f64, seed: u64) -> Vec<f64> {
    let n = samples(dur);
    if n == 0 {
        return Vec::new();
    }
    let x = synth::bp(&synth::noise(seed, n), 1800.0, 6500.0, FILTER_O);
    synth::tt(n)
        .iter()
        .zip(&x)
        .map(|(&t, v)| {
            let u = (t / dur).clamp(0.0, 1.0);
            // it crackles: the noise comes in short flakes
            let flake = 0.5 + 0.5 * dmath::sin(dmath::TAU * (38.0 + 30.0 * u) * t);
            v * flake * flake * dmath::sin(dmath::PI * u) * 0.6
        })
        .collect()
}

/// OPHICLEIDE's part.
#[derive(Clone, Copy, Debug)]
pub struct OphicleideSound {
    k: usize,
}

impl OphicleideSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> OphicleideSound {
        OphicleideSound { k }
    }

    /// Whether this is the most famous snake in the world.
    fn snake(&self, ctx: &MusicCtx) -> bool {
        ctx.rec.form(self.k) >= 2
    }

    /// A little to its own side.
    pub(super) fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// A note of its voice held for `n16` sixteenths.
    fn note(&self, ctx: &MusicCtx, m: i32, n16: f64, vel: f64) -> Samples {
        let dur = round_nd(py_max(0.1, n16 * ctx.show.grid.s16 * 0.92), 3);
        let x = ctx.note(
            &ctx.cfg[self.k].pp,
            f64::from(m),
            dur,
            round_nd(dur + 0.2, 2),
            round_nd(vel, 1),
        )?;
        Ok(x.to_vec())
    }

    /// A note of its voice played as `art` says (`voice::tone`). Under the Composed arrangement it is the built
    /// ophicleide's (Voice Engine 2, Op1) played the same way, as long as the kit's and at its level; under Classic
    /// the kit's, to the sample.
    fn tone(&self, ctx: &MusicCtx, m: f64, vel: f64, dur: f64, art: Art) -> Result<Vec<f64>, MusicError> {
        let old = voice::tone(m, vel, dur, art);
        let held = round_nd(dur.max(0.0), 3);
        let base = Play::plain(m, held, round_nd(vel.clamp(0.0, 1.2), 2));
        let play = match art {
            Art::Sustain => base,
            // a quick, clear tongue
            Art::Tongued => Play { accent: 0.3, ..base },
            // blown as hard as it goes: a sforzando
            Art::Bark => Play {
                accent: 1.0,
                swell: Some(Swell {
                    from: 1.3,
                    to: 0.85,
                    over: 0.15,
                }),
                ..base
            },
            Art::Flutter => Play {
                technique: Technique::Flutter,
                ..base
            },
            // the lips start the note `semis` off and pull it into pitch while it swells
            Art::Bend(semis) => {
                let over = round_nd((0.6 * held).clamp(0.08, 0.5), 3);
                Play {
                    scoop: Some(Bend {
                        cents: round_nd(100.0 * semis, 1),
                        at: 0.0,
                        over,
                    }),
                    swell: Some(Swell {
                        from: 0.6,
                        to: 1.0,
                        over,
                    }),
                    ..base
                }
            }
        };
        self.built(ctx, &play, old)
    }

    /// The keys slapped shut (`voice::key_clap`). Under the Composed arrangement the built ophicleide's key click
    /// (no breath, the tube ringing at the note fingered), as long as the kit's and at its level; under Classic the
    /// kit's.
    fn clap(&self, ctx: &MusicCtx, m: f64, vel: f64) -> Result<Vec<f64>, MusicError> {
        let old = voice::key_clap(m, vel);
        let play = Play {
            technique: Technique::KeyClick,
            ..Play::plain(m, 0.05, round_nd(vel.clamp(0.0, 1.2), 2))
        };
        self.built(ctx, &play, old)
    }

    /// `play` on the built instrument under Composed, `old`'s length and its first quarter second's level; `old`
    /// itself under Classic.
    fn built(&self, ctx: &MusicCtx, play: &Play, old: Vec<f64>) -> Result<Vec<f64>, MusicError> {
        let head = old.len().min(samples(0.25)).max(1);
        let rms = (old[..head.min(old.len())].iter().map(|v| v * v).sum::<f64>() / head as f64).sqrt();
        let cap = old.len() as f64 / SRF;
        let pp = &ctx.cfg[self.k].pp;
        if old.len() < 8 || rms <= 0.0 || !rms.is_finite() {
            return Ok(old);
        }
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

    /// The chord's root at `t` from C2 up.
    fn root(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        ctx.harmony.root_above(ctx.harmony.chord_at(t), 36).map_err(bad)
    }

    /// The bass line's note at `t`: the line when it has one there, else the chord's root.
    fn line(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        match ctx.line_at(self.name(ctx), t)? {
            Some(m) => Ok(Self::fit(m, 36, 55)),
            None => self.root(ctx, t),
        }
    }

    /// The note a held note of the bass line sounds at `t`: as [`OphicleideSound::line`], read through
    /// [`MusicCtx::play_line`] (under Composed the note is counted there).
    fn sounded(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        match ctx.play_line(self.name(ctx), t)? {
            Some(m) => Ok(Self::fit(m, 36, 55)),
            None => self.root(ctx, t),
        }
    }

    /// The bass line of the fight, but where it is `resting`: a held note on each beat and a tongued pick-up into every
    /// other one, thinned as it loses (Composed: one note at a time, each ending as the next begins). Composer 2: where the
    /// composer wrote the ophicleide's part, the player plays its bass line and the bark of a bite; the keys keep their
    /// clap, and the special moves their sounds.
    pub(super) fn rounds(&self, ctx: &MusicCtx, mix: &mut Mix, resting: &dyn Fn(f64) -> bool) -> Played {
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let (s16, t_ko) = (ctx.show.grid.s16, ctx.show.t_ko);
        let one = ctx.one_voice(self.name(ctx));
        let mut thin = Thinner::new(11.0);
        let mut slot: i64 = py::round_half_even(ctx.q16(ctx.show.grid.t_fight) / s16) as i64;
        while slot as f64 * s16 < t_ko {
            let tq = slot as f64 * s16;
            let hp = (ctx.hp_at(k, tq) / 100.0).min(1.0);
            let pickup = py::imod_py(slot, 8) == 6;
            if (py::imod_py(slot, 4) == 0 || pickup) && thin.keep(slot as f64, hp) && !resting(tq) {
                if pickup {
                    let m = self.line(ctx, tq + 2.0 * s16)? + 7;
                    let x = self.tone(ctx, f64::from(Self::fit(m, 40, 62)), 0.8, 1.5 * s16, Art::Tongued)?;
                    mix.note(&bus, &Sig::Mono(x), tq, 0.15, pan, one);
                } else {
                    let m = self.sounded(ctx, tq)?;
                    let (sig, g, _) = self.colour(ctx, &self.note(ctx, m, 3.5, 0.8)?, tq, 1.0, &self.colour_args())?;
                    mix.note(&bus, &Sig::Mono(sig), tq, 0.30 * g, pan, one);
                }
            }
            slot += 2;
        }
        Ok(())
    }

    /// Its line of the victory solo from `t0` on (the fight file's, or the theme's), without the notes before `from`.
    pub(super) fn sing(&self, ctx: &MusicCtx, mix: &mut Mix, t0: f64, from: f64) -> Played {
        let grid = &ctx.show.grid;
        for (bt, m, d) in ctx.solo(self.name(ctx))? {
            let ts = t0 + bt * grid.beat;
            if ts > grid.t_reassemble - 0.05 {
                break;
            }
            if ts < from {
                continue;
            }
            let n16 = py_max(1.0, (d * 4.0).round());
            mix.place(
                "solo",
                &Sig::Mono(self.note(ctx, Self::fit(m, 43, 67), n16, 0.9)?),
                ts,
                0.50,
                0.0,
            );
        }
        Ok(())
    }
}

impl Sound for OphicleideSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.35
    }

    fn send(&self) -> f64 {
        0.22
    }

    /// The bass and the low middle.
    fn band(&self) -> (f64, f64) {
        (55.0, 2600.0)
    }

    /// One bark under the VS card, with the keys slapped shut.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let r = self.root(ctx, 0.0)?;
        let dur = 8.0 * ctx.show.grid.s16;
        mix.place(
            &bus,
            &Sig::Mono(self.tone(ctx, f64::from(r), 1.0, dur, Art::Bark)?),
            t,
            0.34,
            pan,
        );
        mix.place(
            &bus,
            &Sig::Mono(self.tone(ctx, f64::from(r + 12), 0.9, dur, Art::Sustain)?),
            t,
            0.16,
            pan,
        );
        mix.place("fx", &Sig::Mono(self.clap(ctx, f64::from(r), 1.0)?), t, 0.22, pan);
        Ok(())
    }

    /// The count: three key claps, then a tongued fifth into the fight.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let (bus, pan) = (self.bus(ctx), self.pan());
        let grid = &ctx.show.grid;
        let r = self.root(ctx, grid.bar)?;
        for (j, (tc, _)) in grid.count.iter().take(3).enumerate() {
            let m = f64::from(r + [0, 3, 7][j]);
            mix.place("fx", &Sig::Mono(self.clap(ctx, m, 0.9)?), *tc, 0.24, pan);
        }
        let m = self.line(ctx, grid.t_fight)?;
        mix.place(
            &bus,
            &Sig::Mono(self.tone(ctx, f64::from(m + 7), 0.9, 1.6 * grid.s16, Art::Tongued)?),
            grid.t_fight - 2.0 * grid.s16,
            0.26,
            pan,
        );
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if self.snake(ctx) {
            return form2::play(self, ctx, mix);
        }
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let (s16, beat, t_ko) = (ctx.show.grid.s16, ctx.show.grid.beat, ctx.show.t_ko);
        let ev = &ctx.rec.events;
        // its line rests while it has the enemy coiled and while the chant sounds
        let coils = state::coils(ev, k, t_ko);
        let greats = state::greats(ev, k, t_ko);
        let resting = |t: f64| {
            state::coil_at(&coils, t).is_some()
                || greats
                    .iter()
                    .any(|&(_, go, gone)| go <= t && t < gone.min(go + 8.0 * beat))
        };
        self.rounds(ctx, mix, &resting)?;
        // (Composer 2: where the composer wrote the part, the bark of a bite is the player's)
        let written = ctx.writes(self.name(ctx));
        let mine = ev
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k));
        for e in mine {
            let tq = ctx.q16(e.t);
            match e.kind.as_str() {
                // the keys clap shut: a dry pad slap, the tube ringing at the bass note
                "clap" => {
                    let m = self.line(ctx, tq)?;
                    mix.place("fx", &Sig::Mono(self.clap(ctx, f64::from(m), 0.8)?), e.t, 0.11, pan);
                }
                // the husk's keys: the same slap an octave up, thinner
                "husk_clap" => {
                    let m = self.line(ctx, tq)? + 12;
                    mix.place("fx", &Sig::Mono(self.clap(ctx, f64::from(m), 0.6)?), e.t, 0.07, -pan);
                }
                // a bite: a short brass bark on top of the slap
                "hit" if event_is_str(H, e, 7, "clap")? || event_is_str(H, e, 7, "husk")? => {
                    if !written {
                        let m = Self::fit(self.line(ctx, tq)? + 12, 48, 64);
                        let x = self.tone(ctx, f64::from(m), 1.0, 0.08, Art::Bark)?;
                        mix.place(&bus, &Sig::Mono(x), e.t, 0.2, pan);
                    }
                    mix.place("fx", &Sig::Mono(synth::hat(0.05, false)), e.t, 0.1, pan);
                }
                // SHED SKIN: a dry rustle as the old body is left behind
                "shed" => {
                    mix.place("fx", &Sig::Mono(rustle(0.45, 31)), e.t, 0.2, pan);
                    let m = self.line(ctx, tq)? + 12;
                    for (j, step) in [0, -1, -3].into_iter().enumerate() {
                        let x = self.tone(ctx, f64::from(m + step), 0.7, 0.7 * s16, Art::Tongued)?;
                        mix.place(&bus, &Sig::Mono(x), e.t + j as f64 * s16, 0.14, pan);
                    }
                }
                // CONSTRICT: the strike; a caught enemy is wound in under a tightening creak and a bent low note
                "coil" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.16, 210.0, 90.0, 37)), e.t, 0.2, pan);
                    if let Some(c) = coils.iter().find(|c| (c.t0 - e.t).abs() < 1e-6 && c.caught) {
                        let dur = py_max(0.2, c.t_tight - c.t0);
                        let r = self.root(ctx, tq)?;
                        mix.place("fx", &Sig::Mono(creak(dur, 41)), e.t, 0.2, pan);
                        let x = self.tone(ctx, f64::from(r), 0.9, dur, Art::Bend(-3.0))?;
                        mix.place(&bus, &Sig::Mono(x), e.t, 0.26, pan);
                    }
                }
                // each squeeze: the low note swells again, a semitone tighter each time
                "squeeze" => {
                    let n = match e.fields.get(1) {
                        Some(bf_core::event::Value::Int(n)) => (*n).clamp(0, 6) as i32,
                        _ => 0,
                    };
                    let r = self.root(ctx, tq)?;
                    let x = self.tone(ctx, f64::from(r + n), 1.0, 0.85 * beat, Art::Bend(-1.0))?;
                    mix.place(&bus, &Sig::Mono(x), e.t, 0.28, pan);
                    mix.place("fx", &Sig::Mono(synth::thud(0.25, 130.0, 55.0, 43)), e.t, 0.24, pan);
                }
                // it lets go: a bark as the enemy is thrown off
                "uncoil" => {
                    let r = self.root(ctx, tq)?;
                    let x = self.tone(ctx, f64::from(r + 7), 1.0, 2.0 * s16, Art::Bark)?;
                    mix.place(&bus, &Sig::Mono(x), e.t, 0.24, pan);
                }
                // THE SERPENT is coming: a flutter-tongued growl that grows until it sets off
                "serpent_rise" => {
                    let go = greats
                        .iter()
                        .find(|g| (g.0 - e.t).abs() < 1e-6)
                        .map_or(e.t + 2.0 * beat, |g| g.1);
                    let dur = py_max(0.3, go - e.t);
                    let r = self.root(ctx, 0.0)?;
                    let growl = self.tone(ctx, f64::from(r), 0.9, dur, Art::Flutter)?;
                    let n = growl.len().max(1) as f64;
                    let swell: Vec<f64> = growl
                        .iter()
                        .enumerate()
                        .map(|(i, v)| v * (0.25 + 0.75 * (i as f64 / n)))
                        .collect();
                    mix.place(&bus, &Sig::Mono(swell), e.t, 0.3, pan);
                }
                // it sets off: the chant in bare low octaves, a note a beat, for as long as it is in the ring
                "serpent_go" => {
                    let gone = greats
                        .iter()
                        .find(|g| g.1 <= e.t + 1e-6 && e.t < g.2 + 1e-6)
                        .map_or(e.t + 8.0 * beat, |g| g.2);
                    let home = Self::fit(self.root(ctx, 0.0)?, 38, 49);
                    for (j, step) in CHANT.into_iter().enumerate() {
                        let ts = tq + j as f64 * beat;
                        if ts > gone + 0.5 * beat || ts > t_ko {
                            break;
                        }
                        for (oct, g) in [(0, 0.3), (12, 0.2)] {
                            let x = self.tone(ctx, f64::from(home + step + oct), 1.0, 0.9 * beat, Art::Bark)?;
                            mix.place(&bus, &Sig::Mono(x), ts, g, 0.0);
                        }
                    }
                }
                // the great head rams the enemy: a deep knock
                "hit" if event_is_str(H, e, 7, "butt")? => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.7, 110.0, 34.0, 47)), e.t, 0.5, 0.0);
                    mix.place("fx", &Sig::Mono(synth::kick(1.0, 0.4, 120.0, 40.0)), e.t, 0.3, 0.0);
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The silences of its second form.
    fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if self.snake(ctx) {
            return form2::give_way(self, ctx, mix);
        }
        Ok(())
    }

    /// The keys scatter: three falling tongued notes over a clatter of pads.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if self.snake(ctx) {
            return form2::loss(self, ctx, mix);
        }
        let t0 = ctx.show.t_hs;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let m0 = self.line(ctx, t0)? + 12;
        for j in 0..3u32 {
            let m = m0 - 4 * j as i32;
            let ts = t0 + 0.13 * f64::from(j);
            mix.place(
                &bus,
                &Sig::Mono(self.tone(ctx, f64::from(m), 0.8, 0.14, Art::Tongued)?),
                ts,
                0.24,
                pan,
            );
            mix.place(
                "fx",
                &Sig::Mono(self.clap(ctx, f64::from(m - 12), 0.8)?),
                ts + 0.06,
                0.16,
                pan,
            );
        }
        Ok(())
    }

    /// The winner's stinger: the home note barked, then its fifth held.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        if self.snake(ctx) {
            return form2::stinger(self, ctx, mix);
        }
        let r = self.root(ctx, 0.0)?;
        let s16 = ctx.show.grid.s16;
        let x = self.tone(ctx, f64::from(r), 1.0, 3.5 * s16, Art::Bark)?;
        mix.place("solo", &Sig::Mono(x), tw, 0.36, 0.0);
        mix.place(
            "solo",
            &Sig::Mono(self.note(ctx, r + 7, 8.0, 1.0)?),
            tw + 4.0 * s16,
            0.36,
            0.0,
        );
        Ok(())
    }

    /// The second form swallows the cup first, and plays what is left of its solo by itself.
    fn own_solo(&self, ctx: &MusicCtx) -> bool {
        self.snake(ctx)
    }

    /// The solo, in its singing middle.
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        if self.snake(ctx) {
            return form2::win(self, ctx, mix);
        }
        // Composer 2: a written ophicleide's solo is the player's
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        self.sing(ctx, mix, t0, f64::MIN)
    }

    /// Its pieces come home on two held notes and a last key clap.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if self.snake(ctx) {
            form2::a_little_room(self, ctx, mix);
        }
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
        mix.place(
            "fx",
            &Sig::Mono(self.clap(ctx, f64::from(r), 0.7)?),
            t + 8.0 * grid.s16,
            0.14,
            0.0,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_creak_tightens_and_the_rustle_fades() {
        let x = creak(0.8, 3);
        assert_eq!(x.len(), samples(0.8));
        assert!(x.iter().all(|v| v.is_finite()) && x.iter().any(|v| v.abs() > 0.05));
        let y = rustle(0.4, 5);
        assert_eq!(y.len(), samples(0.4));
        assert!(y.iter().all(|v| v.is_finite()) && y[0].abs() < 1e-9);
        assert!(rustle(0.0, 5).is_empty() && creak(0.0, 3).is_empty());
        assert_eq!(OphicleideSound::fit(70, 36, 55), 46);
        assert_eq!(CHANT.len(), 8);
    }
}

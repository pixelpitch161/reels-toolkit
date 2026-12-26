//! How the snake plays: the ophicleide of either arrangement, one note at a time, every way of playing brought to the level of a
//! plain note of a written tune, so that a move says how loud a note is and nothing else does ([`Desk::say`]).
//!
//! What only this horn can do is here too: a run in one breath, where the keys fall shut one after another under a note that
//! never stops ([`Desk::run`]).

use bf_core::dmath::tanh;
use bf_core::harmony::parse_chord;
use bf_core::py::round_nd;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError, bend};
use bf_sound::traits::{Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique};

use super::super::sound::{H, OphicleideSound, bad};
use super::super::voice::{self, Art, REGISTER};
use super::noises::{breath, ease};

/// The horn's lowest octave, where its home notes are.
const LOW: (i32, i32) = (35, 46);
/// How loud a note is: the loudest stretch of it this long, seconds.
const EAR: f64 = 0.15;
/// The most a note may peak at on its bus: a hard one is rounded off there, by so much at the most.
const PEAK: f64 = 0.85;
const PRESSED: f64 = 2.0;
/// A broken-off move's note dies away over this, and every note after its held length, seconds.
const CUT: f64 = 0.06;
const RELEASE: f64 = 0.14;
/// In a run each note is taken from this far into a held one, for at most so long, and glides into the next over this, s.
const SPEAKS: f64 = 0.12;
const LONGEST: f64 = 0.5;
const JOIN: f64 = 0.004;

/// How a note is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum How {
    /// Held, with a clear start.
    Held,
    /// Half breath: no tongue, dark, far away.
    Veiled,
    /// Tongued and short.
    Short,
    /// As hard as it goes.
    Bark,
    /// With a roll of the tongue.
    Flutter,
    /// A key half open: strangled.
    Choked,
    /// Breath through the horn, and no note.
    Air,
}

/// A note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Note {
    /// Its pitch, and the pitch it slides to over `over` (its start and its length, seconds).
    pub m: i32,
    pub to: i32,
    pub over: (f64, f64),
    /// How long it is held, seconds.
    pub dur: f64,
    pub how: How,
    /// How loud it is, a note of a written tune being 1, and by how much of that at its end.
    pub gain: f64,
    pub end: f64,
}

/// `m` for `dur` seconds, `gain` loud.
pub(super) fn note(m: i32, dur: f64, how: How, gain: f64) -> Note {
    Note {
        m,
        to: m,
        over: (0.0, dur),
        dur,
        how,
        gain,
        end: 1.0,
    }
}

impl Note {
    /// It slides to `to` from `at` on, for `over` seconds.
    pub(super) fn slides(self, to: i32, at: f64, over: f64) -> Note {
        Note {
            to,
            over: (at, over),
            ..self
        }
    }

    /// It dies away (or grows) to `end` times as loud.
    pub(super) fn fades(self, end: f64) -> Note {
        Note { end, ..self }
    }
}

/// Where its sounds go, and what they are made from.
pub(super) struct Desk<'a, 'c> {
    part: &'a OphicleideSound,
    pub(super) ctx: &'a MusicCtx<'c>,
    pub(super) mix: &'a mut Mix,
    bus: String,
    pub(super) pan: f64,
    pub(super) beat: f64,
    /// Nothing starts after this, and what still sounds then is let down, so many seconds later.
    pub(super) until: f64,
    pub(super) rings: f64,
    /// The RMS of a plain note of a written tune, as it is placed on the bus.
    plain: f64,
    /// Whether its notes give way to each other and to the written part's (Composed: one horn, one note).
    one: bool,
}

impl<'a, 'c> Desk<'a, 'c> {
    pub(super) fn new(
        part: &'a OphicleideSound,
        ctx: &'a MusicCtx<'c>,
        mix: &'a mut Mix,
        bus: &str,
    ) -> Result<Desk<'a, 'c>, MusicError> {
        let pp = &ctx.cfg[part.k()].pp;
        let middle = f64::from((REGISTER.0 + REGISTER.1) / 2);
        let plain = loudest(&ctx.note_played(pp, &Play::plain(middle, 0.3, 0.75), 0.6)?, 0.3);
        Ok(Desk {
            part,
            ctx,
            mix,
            bus: bus.to_string(),
            pan: part.pan(),
            beat: ctx.show.grid.beat,
            until: f64::MAX,
            rings: 0.0,
            plain: plain * part.written_gain(),
            one: bus != "solo" && ctx.one_voice(part.name(ctx)),
        })
    }

    /// `t` on the sixteenth it is as good as on, else `t` itself.
    pub(super) fn at(&self, t: f64) -> f64 {
        let q = self.ctx.q16(t);
        if (q - t).abs() < 0.03 { q } else { t }
    }

    /// Whether the composer has written it a note that sounds between `a` and `z`.
    pub(super) fn written(&self, a: f64, z: f64) -> bool {
        let score = self
            .ctx
            .written
            .as_ref()
            .and_then(|w| w.parts.get(self.part.name(self.ctx)));
        score.is_some_and(|s| s.notes.iter().any(|n| n.t < z && n.t + n.play.dur > a + 0.02))
    }

    // --------------------------------------------------------------------------------------- the key and the chords

    /// Whether the fight is in a minor key.
    pub(super) fn minor(&self) -> bool {
        let h = &self.ctx.harmony;
        h.scale.contains(&3) && !h.scale.contains(&4)
    }

    /// The key's own note, in the horn's lowest octave: T.
    pub(super) fn tonic(&self) -> i32 {
        lowest(self.ctx.harmony.key_pc)
    }

    /// The root of the chord at `t`, there too: R.
    pub(super) fn root(&self, t: f64) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        h.root_above(h.chord_at(t.max(0.0)), LOW.0).map_err(bad)
    }

    /// The key's note where the chord at `t` has it, else the chord's root: a home that fits.
    pub(super) fn home(&self, t: f64) -> Result<i32, MusicError> {
        let ch = parse_chord(self.ctx.harmony.chord_at(t.max(0.0))).map_err(|e| MusicError::new(H, e.to_string()))?;
        let key = self.ctx.harmony.key_pc.rem_euclid(12);
        if ch.pcs().iter().any(|p| p.rem_euclid(12) == key) {
            Ok(self.tonic())
        } else {
            self.root(t)
        }
    }

    // ------------------------------------------------------------------------------------------------- its notes

    /// `n` at `t`.
    pub(super) fn play(&mut self, n: Note, t: f64) -> Played {
        let x = self.sound(&n)?;
        self.say(x, t, n.gain, self.pan);
        Ok(())
    }

    /// The samples of `n`, at the level the voice gives them, its `end` in them.
    fn sound(&self, n: &Note) -> Result<Vec<f64>, MusicError> {
        let dur = round_nd(n.dur.clamp(0.05, 6.0), 3);
        let cap = round_nd(dur + RELEASE, 3);
        let slide = f64::from(n.to - n.m);
        let mut x = if n.how == How::Air && !self.ctx.composed_on() {
            breath(dur, n.m.unsigned_abs().into())
        } else if self.ctx.composed_on() {
            let play = built(n, dur, slide);
            self.ctx
                .note_played(&self.ctx.cfg[self.part.k()].pp, &play, cap)?
                .to_vec()
        } else {
            let (vel, art) = kits(n.how);
            let mut x = voice::tone(f64::from(n.m), vel, dur, art);
            if slide != 0.0 {
                x = bend(&x, slide, n.over.0, n.over.0 + n.over.1)?;
            }
            x
        };
        if n.end != 1.0 {
            for (i, v) in x.iter_mut().enumerate() {
                *v *= 1.0 + (n.end - 1.0) * ease(i as f64 / SRF / dur);
            }
        }
        Ok(x)
    }

    /// One breath over `steps` (when each begins, seconds, and its pitch) until `end`: the keys fall shut one after another and
    /// the note never stops. As loud as `gain` at the end of it, `from` times as loud at the start.
    pub(super) fn run(&mut self, steps: &[(f64, i32)], end: f64, from: f64, gain: f64, t: f64) -> Played {
        let mut out = vec![0.0; (end.max(0.0) * SRF) as usize + (JOIN * SRF) as usize + 1];
        let join = (JOIN * SRF) as usize;
        for (j, &(at, m)) in steps.iter().enumerate() {
            let to = steps.get(j + 1).map_or(end, |s| s.0);
            let (i0, i1) = ((at.max(0.0) * SRF) as usize, (to.min(end) * SRF) as usize);
            if i1 <= i0 {
                continue;
            }
            let x = self.sound(&note(m, LONGEST, How::Held, 1.0))?;
            let level = loudest(&x[..((LONGEST * SRF) as usize).min(x.len())], EAR).max(1e-9);
            // (the first is heard to begin; the others are in the middle of their breath)
            let skip = if j == 0 { 0 } else { (SPEAKS * SRF) as usize };
            let held = ((LONGEST * SRF) as usize).min(x.len()) - skip;
            let len = (i1 - i0 + join).min(held).min(out.len() - i0);
            for i in 0..len {
                let up = if j == 0 { 1.0 } else { ease(i as f64 / join as f64) };
                let down = ease((len - i) as f64 / join as f64);
                out[i0 + i] += x[skip + i] / level * up * down;
            }
        }
        let n = out.len() as f64;
        for (i, v) in out.iter_mut().enumerate() {
            *v *= from + (1.0 - from) * (i as f64 / n);
        }
        self.say(out, t, gain, self.pan);
        Ok(())
    }

    /// `x` on its own bus at `t`, `gain` times as loud as a note of a written tune.
    fn say(&mut self, mut x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        let loud = loudest(&x, EAR);
        if t > self.until + 0.005 || t < 0.0 || loud < 1e-9 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let g = (gain * self.plain / loud).min(PRESSED * PEAK / peak);
        if g * peak > PEAK {
            for v in &mut x {
                *v = PEAK / g * tanh(g * *v / PEAK);
            }
        }
        cut(&mut x, self.until + self.rings - t);
        let bus = self.bus.clone();
        self.mix.note(&bus, &Sig::Mono(x), t, g, pan, self.one);
    }

    // ------------------------------------------------------------------------------------------------ the others

    /// `x` on the shared effects at `t`.
    pub(super) fn fx(&mut self, mut x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.until + 0.005 && t >= 0.0 {
            cut(&mut x, self.until + self.rings - t);
            self.mix.place("fx", &Sig::Mono(x), t, gain, pan);
        }
    }

    /// The enemy's own instrument on the key's note plus `step`, in the octave it has it in, `gain` as [`Desk::say`]'s.
    pub(super) fn enemy(&mut self, step: i32, t: f64, dur: f64, gain: f64) -> Played {
        if t > self.until {
            return Ok(());
        }
        let foe = 1 - self.part.k();
        let (ctx, m) = (self.ctx, self.tonic() + step);
        let (lo, hi) = ctx.voices[foe].register();
        let m = (0..12)
            .map(|o| m + 12 * (o - 2))
            .find(|m| (lo + (hi - lo) / 3..=hi).contains(m));
        let Some(m) = m else { return Ok(()) };
        let dur = round_nd(dur, 2);
        let x = ctx.note(&ctx.cfg[foe].pp, f64::from(m), dur, round_nd(dur + 0.3, 2), 0.85)?;
        let loud = loudest(&x, EAR);
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        if loud > 1e-9 {
            let g = (gain * self.plain / loud).min(PEAK / peak);
            self.mix.place(
                &ctx.bus_of(&ctx.show.names[foe]),
                &Sig::Mono(x.to_vec()),
                t,
                g,
                -self.pan,
            );
        }
        Ok(())
    }
}

/// The pitch class `pc` in the horn's lowest octave.
fn lowest(pc: i32) -> i32 {
    LOW.0 + (pc - LOW.0).rem_euclid(12)
}

/// Lets `x` down when only `left` seconds of it are to be heard.
fn cut(x: &mut Vec<f64>, left: f64) {
    if left >= x.len() as f64 / SRF {
        return;
    }
    let n = (((left.max(0.0) + CUT) * SRF) as usize).min(x.len());
    x.truncate(n);
    let out = ((CUT * SRF) as usize).min(n).max(1);
    for (i, v) in x.iter_mut().rev().take(out).enumerate() {
        *v *= i as f64 / out as f64;
    }
}

/// How the built ophicleide (Voice Engine 2) plays `n`.
fn built(n: &Note, dur: f64, slide: f64) -> Play {
    let base = Play {
        bend: (slide != 0.0).then(|| Bend {
            cents: 100.0 * slide,
            at: round_nd(n.over.0, 3),
            over: round_nd(n.over.1, 3),
        }),
        ..Play::plain(f64::from(n.m), dur, 0.75)
    };
    match n.how {
        How::Held => Play { vel: 0.8, ..base },
        How::Veiled => Play {
            vel: 0.45,
            technique: Technique::Breath,
            ..base
        },
        How::Short => Play {
            vel: 0.8,
            accent: 0.35,
            ..base
        },
        How::Bark => Play {
            vel: 1.0,
            accent: 1.0,
            swell: Some(Swell {
                from: 1.3,
                to: 0.85,
                over: 0.15,
            }),
            ..base
        },
        How::Flutter => Play {
            vel: 0.9,
            technique: Technique::Flutter,
            ..base
        },
        How::Choked => Play {
            vel: 0.8,
            technique: Technique::HalfValve,
            ..base
        },
        How::Air => Play {
            vel: 0.9,
            technique: Technique::AirTone,
            ..base
        },
    }
}

/// How the kit's voice plays it (the Classic arrangement).
fn kits(how: How) -> (f64, Art) {
    match how {
        How::Held => (0.8, Art::Sustain),
        How::Veiled => (0.4, Art::Sustain),
        How::Short => (0.85, Art::Tongued),
        How::Bark => (1.0, Art::Bark),
        How::Flutter => (0.95, Art::Flutter),
        How::Choked => (0.6, Art::Bend(-0.7)),
        // (its breath is a noise of our own: [`breath`])
        How::Air => (0.1, Art::Sustain),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_in_the_lowest_octave_in_every_key() {
        for pc in 0..12 {
            let m = lowest(pc);
            assert!((LOW.0..=LOW.1).contains(&m) && m.rem_euclid(12) == pc, "{pc}: {m}");
        }
        assert_eq!((lowest(11), lowest(0), lowest(10)), (35, 36, 46));
    }

    #[test]
    fn a_sound_that_is_cut_goes_out_softly() {
        let mut x = vec![1.0; 48_000];
        cut(&mut x, 0.5);
        assert_eq!(x.len(), ((0.5 + CUT) * SRF) as usize);
        assert!(x[x.len() - 1].abs() < 1e-9 && x[(0.49 * SRF) as usize] == 1.0);
        let mut x = vec![1.0; 480];
        cut(&mut x, 1.0);
        assert_eq!(x, vec![1.0; 480]);
        cut(&mut x, -1.0);
        assert!(x[479].abs() < 1e-9);
    }

    /// The kit's part of the Classic arrangement has every way of playing too.
    #[test]
    fn a_slide_is_written_as_a_bend() {
        let n = note(47, 0.4, How::Veiled, 1.0).slides(40, 0.1, 0.2);
        let b = built(&n, 0.4, -7.0).bend.unwrap();
        assert_eq!((b.cents, b.at, b.over), (-700.0, 0.1, 0.2));
        assert!(built(&note(47, 0.4, How::Bark, 1.0), 0.4, 0.0).bend.is_none());
        for how in [
            How::Held,
            How::Veiled,
            How::Short,
            How::Bark,
            How::Flutter,
            How::Choked,
            How::Air,
        ] {
            assert!(kits(how).0 > 0.0);
        }
    }
}

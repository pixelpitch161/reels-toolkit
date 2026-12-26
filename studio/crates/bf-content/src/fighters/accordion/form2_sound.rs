//! The second form's part in the score (`bf_sim::brain::accordion`): it hugs its enemy into an accordion, and plays
//! him. The whole fight is one song, **Korobeiniki** (a Russian folk song of 1861), in the fight's own key, and it is
//! squeezed out of the fight: a line is a squeeze, a long note a pull, a short one a step.
//!
//! **The squeeze** ([`LINES`]): the first note while the arms fly open and stay open, two short ones as it runs,
//! CLAP: two boards and a squeezed chord under the tune's note. The line's last notes are the enemy's own, in his own
//! voice, as he walks off. A clap that finds nobody leaves a hole where its note was.
//!
//! **The tune on him**: the fourth line is played on the enemy, in his voice, two of him a few cents apart, with the
//! air hissing through him ([`Voice::Foe`]). One end slips one note before the last; the last note is the rope.
//!
//! **PAPER DOLLS** and **DOWNSTAIRS** and **THE BIG SQUEEZE** are in `moves.rs`, the VS card and both ends in
//! `ends.rs`, wood, card, paper and air in `foley.rs`. The times are the picture's ([`super::when`]). The band gives
//! way ([`Dip`]) where a joke is a silence and where somebody has to be heard; the drums mostly stay. Nothing goes up
//! to say that there is more of it: more is lower, wider, longer.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_core::harmony::{Harmony, HarmonyError};
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::{TUNE_GAIN, sounded};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::{Play, Register, Swell, Technique};

use super::when::{self, End};

mod ends;
mod foley;
mod moves;
#[cfg(test)]
mod tests;

/// The name the part's errors carry.
const H: &str = "ACCORDION";
/// The form this part belongs to.
const FORM: i64 = 2;
/// The shortest note its reeds are asked for, in seconds.
const LEAST: f64 = 0.0505;
/// How loud a note of its written tune stands on its own bus (`AccordionSound::written_gain`), and the same without one
/// (Classic): 1 as a gain here.
const NOTE: [f64; 2] = [0.25, 0.6];
/// What its reeds play while the band is silent goes on the effects' bus (on its own the mix would turn it down for
/// standing so far over the rest of the fight). Turned up by this there, under Composed and under Classic.
const ALONE: [f64; 2] = [6.4, 1.2];
/// How far apart the two of him are that a tune is played on, in cents, and how much of its own reeds is in him: of a
/// voice that has notes, and of one that has none (a drum's).
const APART: f64 = 15.0;
const REEDY: [f64; 2] = [0.4, 1.0];

/// Korobeiniki's notes, in semitones over the tonic.
const E: i32 = 7;
const D: i32 = 5;
const C: i32 = 3;
const B: i32 = 2;
const A: i32 = 0;

/// A line of the song as a squeeze has it.
struct Line {
    /// Its notes before the clap: how many beats before, how many long, which.
    before: &'static [(f64, f64, i32)],
    clap: i32,
    /// And after it: these are the enemy's.
    after: &'static [(f64, f64, i32)],
}

/// The first three lines: one for a round enemy (he folds), one for a folded one (he springs), one for a sprung one.
/// The fourth is [`FOURTH`].
const LINES: [Line; 3] = [
    Line {
        before: &[(2.0, 1.0, E), (1.0, 0.5, B), (0.5, 0.5, C)],
        clap: D,
        after: &[(1.0, 0.5, C), (1.5, 0.5, B)],
    },
    Line {
        before: &[(2.0, 1.0, A), (1.0, 0.5, A), (0.5, 0.5, C)],
        clap: E,
        after: &[(1.0, 0.5, D), (1.5, 0.5, C)],
    },
    Line {
        before: &[(2.0, 1.5, B), (0.5, 0.5, C)],
        clap: D,
        after: &[(1.0, 1.0, E)],
    },
];
/// What it plays on him, pull, push, pull: the end of the third line and all of the fourth but its last note.
const FOURTH: [i32; 3] = [E, C, A];

/// The song's tonic in a fight: near its own A, E to E flat. It is a minor song: in a major key it has the key's
/// relative.
fn tonic(harmony: &Harmony) -> i32 {
    let minor = harmony.scale.contains(&3) && !harmony.scale.contains(&4);
    let pc = harmony.key_pc + if minor { 0 } else { 9 };
    64 + (pc - 64).rem_euclid(12)
}

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// The band gives way from `a` to `z`, down to `to`; the enemy's own notes to `foe`, the drums to `drums`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    foe: f64,
    drums: f64,
    /// What is left of the fight's other effects.
    fx: f64,
}

/// How long the band takes to go, and to come back, seconds.
const GOES: f64 = 0.05;
const COMES: f64 = 0.03;

impl Dip {
    /// Nothing at all sounds from `a` to `z` but what is written to be alone there.
    fn silence(a: f64, z: f64) -> Dip {
        Dip {
            a,
            z,
            to: 0.0,
            foe: 0.0,
            drums: 0.0,
            fx: 0.1,
        }
    }

    /// How much of a bus is left at `t` that goes down `to`.
    fn gain(&self, t: f64, to: f64) -> f64 {
        let down = ((t - self.a) / GOES).clamp(0.0, 1.0);
        let up = ((t - self.z + COMES) / COMES).clamp(0.0, 1.0);
        1.0 - (1.0 - to) * (down - up).max(0.0)
    }

    /// Turns the bus `b` down, `to` that.
    fn on(&self, b: &mut [[f64; 2]], to: f64) {
        if to >= 1.0 {
            return;
        }
        let i0 = (self.a.max(0.0) * SRF) as usize;
        let i1 = ((self.z.max(0.0) * SRF) as usize).min(b.len());
        for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
            let g = self.gain(i as f64 / SRF, to);
            s[0] *= g;
            s[1] *= g;
        }
    }
}

/// Where a sound goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    /// Its own bus.
    Own,
    Fx,
    /// The effects' bus after the band has given way: heard in a silence ([`ALONE`]).
    Alone,
}

/// What a sounded note is bent by.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bent {
    No,
    /// A coil let go: `semis` up and down, `hz` times a second, dying away with `tau` seconds.
    Coil {
        semis: f64,
        hz: f64,
        tau: f64,
    },
    /// Everything sinks by `semis` in `over` seconds, slowly at first.
    Sinks {
        semis: f64,
        over: f64,
    },
}

/// What makes a sound.
#[derive(Clone, Debug, PartialEq)]
enum Voice {
    /// Its own reeds, all at once: each a note and its share.
    Reeds(Vec<(Play, f64)>, Bent),
    /// The enemy in its hands: a note of the song (semitones over its tonic) in his voice for so many seconds, pulled
    /// (it grows, and is cut off) or pushed, and shaken so many times a second.
    Foe {
        step: i32,
        secs: f64,
        pull: bool,
        shakes: f64,
    },
    Foley(Vec<f64>),
}

/// One sound of the part. A note's gain is in notes of a written tune: 1 is as loud as one of those.
#[derive(Clone, Debug, PartialEq)]
struct Cue {
    what: &'static str,
    t: f64,
    out: Out,
    voice: Voice,
    gain: f64,
    pan: f64,
    /// Cut off here.
    stop: f64,
}

/// A note of its reeds held for `secs`, as hard as `vel`.
fn tone(midi: i32, secs: f64, vel: f64, register: Register) -> Play {
    Play {
        register: Some(register),
        ..Play::plain(f64::from(midi), round_nd(secs.max(LEAST), 3), round_nd(vel, 1))
    }
}

/// `play` growing or dying away from `a` to `b` of its strength.
fn swelling(a: f64, b: f64, play: Play) -> Play {
    Play {
        swell: Some(Swell {
            from: a,
            to: b,
            over: play.dur,
        }),
        ..play
    }
}

/// The bellows shaken.
fn shaken(play: Play) -> Play {
    Play {
        technique: Technique::Tremolo,
        ..play
    }
}

/// The first of `kinds` that comes in `later`: when.
fn first(later: &[&Event], kinds: &[&str]) -> f64 {
    (later.iter())
        .find(|e| kinds.contains(&e.kind.as_str()))
        .map_or(f64::INFINITY, |e| e.t)
}

/// What breaks off a squeeze, whatever it was at.
const BREAKS: [&str; 4] = ["acc_off", "accb_start", "accc_start", "accd_start"];

/// The squeeze under way.
#[derive(Clone, Copy, Debug)]
struct Hug {
    /// When it claps, and how folded he was.
    clap: f64,
    fold: usize,
}

/// The part as it is worked out from the fight's events, before a note of it is played.
struct Plan<'a> {
    harmony: &'a Harmony,
    beat: f64,
    /// Nothing starts after this, and nothing sounds much longer.
    over: f64,
    pan: f64,
    /// The song's tonic, as near to its own A as the fight's key has it.
    tonic: i32,
    hug: Option<Hug>,
    /// Which tune of the fight it plays on him, and when he is at the rope that is its last note.
    tune: i64,
    slam: f64,
    /// What is being written now is cut off here.
    stop: f64,
    cues: Vec<Cue>,
    dips: Vec<Dip>,
}

impl<'a> Plan<'a> {
    fn new(harmony: &'a Harmony, beat: f64, over: f64, pan: f64) -> Plan<'a> {
        Plan {
            harmony,
            beat,
            over,
            pan,
            tonic: tonic(harmony),
            hug: None,
            tune: 0,
            slam: f64::NAN,
            stop: f64::INFINITY,
            cues: Vec::new(),
            dips: Vec::new(),
        }
    }

    /// All of the fight; `mine` are its own events in their order.
    fn all(mut self, mine: &[&Event]) -> Result<Self, MusicError> {
        for (i, e) in mine.iter().enumerate() {
            let later = &mine[i + 1..];
            self.stop = f64::INFINITY;
            match e.kind.as_bytes() {
                [b'a', b'c', b'c', b'_', ..] => self.squeeze(e, later)?,
                [b'a', b'c', b'c', b'b', ..] => self.dolls(e, later)?,
                [b'a', b'c', b'c', b'c', ..] => self.stairs(e, later)?,
                [b'a', b'c', b'c', b'd', ..] => self.big(e, later)?,
                _ => {}
            }
        }
        self.stop = f64::INFINITY;
        self.walks(mine);
        Ok(self)
    }

    /// `t` on the sixteenth it is meant for (an event comes up to a step after its beat), or as it is.
    fn on(&self, t: f64) -> f64 {
        let s16 = 0.25 * self.beat;
        let q = (t / s16).round() * s16;
        if (q - t).abs() < 0.03 { q } else { t }
    }

    fn cue(&mut self, what: &'static str, t: f64, out: Out, voice: Voice, gain: f64, pan: f64) {
        if t <= self.over + 0.01 && t < self.stop - 0.01 {
            self.cues.push(Cue {
                what,
                t,
                out,
                voice,
                gain,
                pan,
                stop: self.stop.min(self.over + 0.6),
            });
        }
    }

    /// Something that is not a note, on the effects' bus.
    fn fx(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, Out::Fx, Voice::Foley(x), gain, self.pan);
    }

    /// The same, heard while everything else is silent.
    fn alone(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, pan: f64) {
        self.cue(what, t, Out::Alone, Voice::Foley(x), gain, pan);
    }

    /// One note of its reeds.
    fn reed(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        let one = Voice::Reeds(vec![(play, 1.0)], Bent::No);
        self.cue(what, t, Out::Own, one, gain, self.pan);
    }

    /// A note of the song on the enemy.
    fn foe(&mut self, what: &'static str, t: f64, note: Voice, gain: f64) {
        self.cue(what, t, Out::Own, note, gain, -self.pan);
    }

    fn dip(&mut self, d: Dip) {
        let z = d.z.min(self.stop).min(self.over);
        if z > d.a + GOES {
            self.dips.push(Dip { z, ..d });
        }
    }

    /// A chord as it plays one: `top` and the notes `under` it, together as loud as a note.
    fn chord(&self, top: Play, under: impl IntoIterator<Item = Play>) -> Vec<(Play, f64)> {
        let mut all = vec![(top, 1.0)];
        all.extend(under.into_iter().map(|p| (p, 0.62)));
        let power: f64 = all.iter().map(|(_, g)| g * g).sum();
        // (many reeds are louder than one, but not by as much as they are many)
        let g = 1.25 / power.sqrt();
        all.iter_mut().for_each(|(_, w)| *w *= g);
        all
    }

    /// The tones of the fight's chord at `t` that lie under the note `top`, `n` of them at most, the nearest ones.
    fn under(&self, t: f64, top: i32, n: usize) -> Result<Vec<i32>, MusicError> {
        // (a beat worked out here can be a hair before its bar)
        let ch = self.harmony.chord_at(t + 1e-4);
        let mut tones = self.harmony.chord_tones(top - 17, top - 3, ch).map_err(bad)?;
        let from = tones.len().saturating_sub(n);
        Ok(tones.split_off(from))
    }

    /// The bass button of the chord at `t`.
    fn button(&self, t: f64) -> Result<i32, MusicError> {
        (self.harmony.root_above(self.harmony.chord_at(t + 1e-4), 40)).map_err(bad)
    }

    /// The note `step` semitones over the song's tonic on a bass button.
    fn low(&self, step: i32) -> i32 {
        40 + (self.tonic + step - 40).rem_euclid(12)
    }

    // ------------------------------------------------------------------------------------------------ the squeeze

    fn squeeze(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "acc_open" => {
                self.stop = first(later, &BREAKS);
                // (it claps before its time when he runs into its arms)
                let claps = first(later, &["acc_clap", "acc_miss"]).min(e.f(6));
                let hug = Hug {
                    clap: self.on(claps),
                    fold: (e.i(5).max(0) as usize).min(2),
                };
                self.hug = Some(hug);
                // (a little room for the song: it has to be known by its first notes)
                self.dip(Dip {
                    a: self.on(e.f(3)),
                    z: hug.clap + 0.4 * beat,
                    to: 0.85,
                    foe: 0.62,
                    drums: 1.0,
                    fx: 1.0,
                });
                self.opens(self.on(e.f(3)), hug, seed)?;
            }
            // on the far shoulder
            "acc_tap" => {
                for j in 0..2u64 {
                    self.fx("tap", t + 0.1 * j as f64, foley::knock(0.8, seed + j), 1.4);
                }
            }
            // one board shoots across the ring, its pleats after it
            "acc_reel" => {
                let secs = (e.f(7) - t).max(0.08);
                self.fx("reel", t, synth::whoosh(secs + 0.05, 500.0, 2600.0, true, seed), 0.7);
                self.fx("reel", t, foley::pleats(8, secs, false, seed + 1), 0.8);
            }
            "acc_catch" => {
                self.fx("catch", t, foley::knock(1.3, seed), 1.2);
                if let Some(h) = self.hug.filter(|h| h.clap > t + 0.08) {
                    self.fx("reels", t, foley::pleats(9, h.clap - t, true, seed + 1), 0.8);
                    self.fx("reels", t, foley::air(h.clap - t, true, 1.0, seed + 2), 0.6);
                }
            }
            "acc_clap" => self.claps(e, later)?,
            "acc_miss" => self.misses(e, later),
            "acc_let" => self.fx("lets", t, foley::air(0.22, true, 0.9, seed), 0.28),
            // out of its hands like a spring
            "acc_spring" => {
                self.stop = first(later, &["acc_open", "accb_start", "accc_start", "accd_start"]);
                let secs = 1.1 * beat;
                let coil = self.chord(
                    swelling(1.0, 0.3, tone(self.tonic - 12, secs, 0.8, Register::Two)),
                    [swelling(1.0, 0.3, tone(self.tonic - 17, secs, 0.8, Register::Two))],
                );
                let bent = Bent::Coil {
                    semis: 4.0,
                    hz: 8.5,
                    tau: 0.24,
                };
                self.cue("boing", t, Out::Own, Voice::Reeds(coil, bent), 0.85, self.pan);
                self.fx("ripple", t, foley::pleats(7, 0.36, false, seed), 1.1);
            }
            "acc_rope" => self.at_rope(t, e.i(5), seed),
            "acc_play" => self.plays(e, later)?,
            "acc_note" => {
                self.stop = first(later, &["acc_off", "acc_snap"]);
                let i = (e.i(3).max(0) as usize).min(2);
                let (a, z) = (self.on(t), e.f(4));
                let pull = i != 1;
                // (the third tune is shaken: four to a beat)
                let secs = (z - a) * if pull { 1.0 } else { 0.82 };
                let shakes = if self.tune % 3 == 0 && i == 2 { 4.0 / beat } else { 0.0 };
                let note = Voice::Foe {
                    step: FOURTH[i],
                    secs,
                    pull,
                    shakes,
                };
                self.foe("tune", a, note, 1.35);
                self.fx("through", a, foley::air(secs, pull, 1.0, seed), 0.42);
                self.fx("creaks", a, foley::pleats(5, 0.7 * secs, !pull, seed + 3), 0.35);
            }
            // one end slips
            "acc_snap" => {
                self.alone("slips", t, foley::pleats(5, 0.07, true, seed), 0.7, self.pan);
                self.alone("slips", t, foley::knock(0.7, seed + 1), 0.7, self.pan);
                let way = synth::whoosh(0.5 * beat, 400.0, 2400.0, true, seed);
                self.alone("flies", t, way, 0.3, self.pan);
            }
            // round again, all by himself
            "acc_round" if e.i(5) == 1 => {
                self.fx("round", t, foley::pleats(4, 0.14, false, seed), 0.8);
                self.fx("round", t, foley::air(0.25, true, 0.8, seed + 1), 0.4);
            }
            _ => {}
        }
        Ok(())
    }

    /// Both arms fly open, and it runs: the line up to the clap, from `t0` on.
    fn opens(&mut self, t0: f64, hug: Hug, seed: u64) -> Played {
        let beat = self.beat;
        let line = &LINES[hug.fold];
        // (no time for all of it: its first note and its last one before the clap)
        let short = hug.clap - t0 < 1.45 * beat;
        for (j, &(back, long, step)) in line.before.iter().enumerate() {
            let at = hug.clap - back * beat;
            // (the first one from when the arms open, whenever that was)
            let a = if j == 0 { t0 } else { at };
            let z = if j == 0 && short {
                hug.clap - 0.5 * beat
            } else {
                at + long * beat
            };
            let secs = z - a;
            if secs < LEAST || (short && back == 1.0) {
                continue;
            }
            let m = self.tonic + step;
            if j == 0 {
                self.reed(
                    "line",
                    a,
                    swelling(0.45, 1.0, tone(m, 0.97 * secs, 0.8, Register::Musette)),
                    1.05,
                );
                let b = self.button(a)?;
                self.reed("oom", a, tone(b, (0.8 * beat).min(secs), 0.8, Register::Bass), 0.75);
                self.fx(
                    "draws",
                    a,
                    foley::air((0.95 * secs).min(1.2 * beat), true, 1.1, seed),
                    0.6,
                );
            } else {
                self.reed("line", a, tone(m, 0.8 * secs, 0.8, Register::Musette), 1.0);
            }
        }
        Ok(())
    }

    /// CLAP.
    fn claps(&mut self, e: &Event, later: &[&Event]) -> Played {
        let (t, beat) = (self.on(e.t), self.beat);
        let seed = seed_at(e.t);
        let (did, kind, rocks) = (e.i(5), e.i(7), e.i(9));
        let fold = self.hug.map_or(0, |h| h.fold);
        let line = &LINES[fold];
        self.fx("boards", e.t, foley::boards(1.0, seed), 1.8);
        let long = 0.36 * beat;
        if kind == 5 {
            // he ran into its open arms, and it is just glad: two chords for one, in the song's major
            for (j, inv) in [[C + 12, E, C], [E, C, E - 12]].iter().enumerate() {
                let [top, a, b] = inv.map(|s| self.tonic + s);
                let own = self.chord(
                    tone(top, 0.8 * long, 0.9, Register::Musette),
                    [a, b].map(|m| tone(m, 0.8 * long, 0.8, Register::Musette)),
                );
                let at = t + 0.25 * j as f64 * beat;
                self.cue("glad", at, Out::Own, Voice::Reeds(own, Bent::No), 1.15, self.pan);
            }
        } else {
            let top = self.tonic + line.clap;
            // (from above and below it is an octave; everywhere else a handful)
            let register = if kind == 2 { Register::Octave } else { Register::Musette };
            let under = self.under(t, top, 3)?;
            let own = self.chord(
                tone(top, long, 1.0, register),
                under.into_iter().map(|m| tone(m, long, 0.9, Register::Two)),
            );
            self.cue("clap", t, Out::Own, Voice::Reeds(own, Bent::No), 1.3, self.pan);
        }
        let b = self.button(t)?;
        self.reed("oom", t, tone(b, 0.3 * beat, 0.9, Register::Bass), 0.7);
        match kind {
            2 => self.fx("paper", e.t + 0.015, foley::folded(seed + 5), 0.9),
            4 => {
                let f = synth::mtof(f64::from(self.low(A)));
                self.fx("rope", e.t, foley::rope(f, seed + 5), 0.7);
            }
            _ => {}
        }
        // his pleats: one, two, three, four
        self.fx("pleats", e.t + 0.03, foley::pleats(4, 0.15, true, seed + 7), 1.15);
        for j in 0..rocks.clamp(0, 4) {
            let at = t + (0.5 + 0.5 * j as f64) * beat;
            self.fx("rocks", at, foley::creak(0.3 * beat, seed + 11 + j as u64), 0.6);
        }
        if did == 2 {
            return Ok(());
        }
        // the rest of the line is his, as he goes off
        self.stop = first(
            later,
            &["acc_open", "acc_off", "accb_start", "accc_start", "accd_start"],
        );
        for &(at, long, step) in line.after {
            let note = Voice::Foe {
                step,
                secs: 0.8 * long * beat,
                pull: true,
                shakes: 0.0,
            };
            self.foe("walks", t + at * beat, note, 0.95);
        }
        self.dip(Dip {
            a: t + 0.95 * beat,
            z: t + 1.95 * beat,
            to: 0.8,
            foe: 0.3,
            drums: 1.0,
            fx: 1.0,
        });
        Ok(())
    }

    /// Nobody there. It hugs itself, and stands there for a beat.
    fn misses(&mut self, e: &Event, later: &[&Event]) {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        if e.i(5) == 1 {
            self.fx("shield", t, foley::knock(1.6, seed), 0.7);
        }
        self.fx("nobody", t, foley::pat(seed + 1), 0.9);
        self.fx("wheeze", t, foley::air(0.3 * beat, false, 0.9, seed + 2), 0.8);
        self.stop = first(later, &["acc_open", "accb_start", "accc_start", "accd_start"]);
        // (the hole where the note was)
        self.dip(Dip {
            a: t,
            z: t + 0.5 * beat,
            to: 0.45,
            foe: 0.7,
            drums: 0.6,
            fx: 1.0,
        });
        let secs = 0.9 * beat;
        let sigh = swelling(0.7, 0.1, tone(self.tonic - 12, secs, 0.4, Register::One));
        let sinks = Bent::Sinks { semis: 1.6, over: secs };
        self.cue(
            "sulks",
            t + 0.5 * beat,
            Out::Own,
            Voice::Reeds(vec![(sigh, 1.0)], sinks),
            0.5,
            self.pan,
        );
        self.fx("sulks", t + 0.5 * beat, foley::air(secs, false, 1.3, seed + 3), 0.6);
    }

    /// He is at a rope, for the `leg`th time in this flight.
    fn at_rope(&mut self, t: f64, leg: i64, seed: u64) {
        let beat = self.beat;
        let last = (t - self.slam).abs() < 0.3 * beat && leg <= 1;
        if last {
            // the last note of the song is the rope's
            let at = self.on(t);
            let top = self.tonic + A;
            let chord = self.chord(
                tone(top, 0.9 * beat, 1.0, Register::Master),
                [C - 12, E - 12, A - 12].map(|s| tone(self.tonic + s, 0.9 * beat, 0.9, Register::Two)),
            );
            self.cue("last", at, Out::Own, Voice::Reeds(chord, Bent::No), 1.5, self.pan);
            self.reed("oom", at, tone(self.low(A), 0.8 * beat, 1.0, Register::Bass), 0.9);
            let f = synth::mtof(f64::from(self.low(A)));
            self.fx("rope", t, foley::rope(f, seed), 1.3);
            self.fx("slam", t, foley::boom(0.8, seed + 1), 0.6);
            self.slam = f64::NAN;
        } else {
            // thrown from rope to rope: the fifth, and home
            let step = if leg <= 1 { E - 12 } else { A - 12 };
            let hit = tone(self.tonic + step, 0.4 * beat, 0.9, Register::Two);
            self.reed("bounce", t, swelling(1.0, 0.2, hit), if leg <= 1 { 0.8 } else { 0.65 });
            let f = synth::mtof(f64::from(self.low(step)));
            self.fx("rope", t, foley::rope(f, seed), if leg <= 1 { 0.85 } else { 0.6 });
        }
    }

    /// It plays him: what it does itself meanwhile, and the room everybody makes for it.
    fn plays(&mut self, e: &Event, later: &[&Event]) -> Played {
        let beat = self.beat;
        let t = self.on(e.f(3));
        let (snap, rope) = (self.on(e.f(6)), self.on(e.f(7)));
        self.stop = first(later, &["acc_off", "accb_start", "accc_start", "accd_start"]);
        self.tune = e.i(4);
        self.slam = if self.stop < rope { f64::NAN } else { rope };
        self.dip(Dip {
            a: t + 0.4 * beat,
            z: snap,
            to: 0.5,
            foe: 0.0,
            drums: 0.85,
            fx: 1.0,
        });
        // one end slips: the note before the last hangs in the air
        self.dip(Dip {
            a: snap,
            z: rope,
            to: 0.12,
            foe: 0.0,
            drums: 0.1,
            fx: 0.5,
        });
        // its own two hands: a button on the beat, a chord after it
        for j in 1..4 {
            let at = t + f64::from(j) * beat;
            let step = if j == 2 { E } else { A };
            let bass = tone(self.low(step), 0.4 * beat, 0.8, Register::Bass);
            self.reed("button", at, bass, 0.75);
            if j < 3 {
                let pah = [C - 12, E - 12].map(|s| tone(self.tonic + s, 0.22 * beat, 0.7, Register::Two));
                let [a, b] = pah;
                let own = self.chord(a, [b]);
                self.cue(
                    "pah",
                    at + 0.5 * beat,
                    Out::Own,
                    Voice::Reeds(own, Bent::No),
                    0.5,
                    self.pan,
                );
            }
        }
        Ok(())
    }

    /// As he walks about folded, long, short, long, short: a small breath in, a small breath out.
    fn walks(&mut self, mine: &[&Event]) {
        let half = 0.5 * self.beat;
        // (how he is, step by step of the fight)
        let foe: Vec<(f64, bool)> = (mine.iter())
            .filter(|e| e.kind == "acc_foe")
            .map(|e| (e.t, matches!(e.i(3), 1 | 2)))
            .collect();
        let Some(&(t0, _)) = foe.first() else { return };
        let mut n = (t0 / half).ceil() as i64;
        let mut i = 0;
        while (n as f64) * half < self.over {
            let t = n as f64 * half;
            while i + 1 < foe.len() && foe[i + 1].0 <= t + 1e-6 {
                i += 1;
            }
            // (all the way through the breath)
            let z = t + 0.8 * half;
            if foe[i].1 && foe[i..].iter().take_while(|f| f.0 < z).all(|f| f.1) {
                let long = n % 2 == 0;
                let x = foley::air(0.8 * half, long, 0.7, 500 + (n % 7) as u64);
                self.cue(
                    "breath",
                    t,
                    Out::Fx,
                    Voice::Foley(x),
                    if long { 0.2 } else { 0.15 },
                    -self.pan,
                );
            }
            n += 1;
        }
    }
}

/// Its part on one side of a fight.
#[derive(Clone, Copy, Debug)]
pub(super) struct Form2 {
    k: usize,
}

impl Form2 {
    /// The part, if the Accordion of this fight fights in its second form.
    pub(super) fn of(ctx: &MusicCtx, k: usize) -> Option<Form2> {
        (ctx.rec.form(k) == FORM).then_some(Form2 { k })
    }

    fn blank<'a>(&self, ctx: &'a MusicCtx, over: f64) -> Plan<'a> {
        // (a little to its own side)
        let pan = if self.k == 0 { -0.18 } else { 0.18 };
        Plan::new(&ctx.harmony, ctx.show.grid.beat, over, pan)
    }

    /// The part of the fight, up to the K.O.
    fn plan<'a>(&self, ctx: &'a MusicCtx) -> Result<Plan<'a>, MusicError> {
        let mine: Vec<&Event> = (ctx.rec.events.iter())
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(|e| e.who() == Some(self.k) && e.kind.starts_with("acc") && e.kind != "acc_pose")
            .collect();
        self.blank(ctx, ctx.show.t_ko).all(&mine)
    }

    fn end(ctx: &MusicCtx) -> End {
        End::new(&ctx.show.grid, ctx.show.t_hs)
    }

    /// A chord of its reeds as they sound, before its gain.
    fn reeds(&self, ctx: &MusicCtx, notes: &[(Play, f64)], bent: Bent) -> Result<Vec<f64>, MusicError> {
        let name = &ctx.cfg[self.k].pp;
        let mut x: Vec<f64> = Vec::new();
        for (play, share) in notes {
            let (y, level) = sounded(ctx, name, play, round_nd(play.dur + 0.3, 2))?;
            if x.len() < y.len() {
                x.resize(y.len(), 0.0);
            }
            foley::add(&mut x, &y, 0.0, level * share);
        }
        Ok(match bent {
            Bent::No => x,
            Bent::Coil { semis, hz, tau } => foley::bent(&x, |t| {
                let fade = dmath::exp(-t / tau);
                -semis * fade * dmath::cos(TAU * hz * t)
            }),
            // (read slower and slower it would not be over in time: it runs out as it sinks)
            Bent::Sinks { semis, over } => {
                let mut x = foley::bent(&x, |t| {
                    let u = (t / over).min(1.0);
                    -semis * u * (0.35 + 0.65 * u)
                });
                for (i, v) in x.iter_mut().enumerate() {
                    *v *= ((1.0 - i as f64 / SRF / over) / 0.4).clamp(0.0, 1.0);
                }
                x
            }
        })
    }

    /// The enemy as an accordion: his own voice twice, a few cents apart, a reed in it, and air.
    fn on_him(&self, ctx: &MusicCtx, step: i32, secs: f64, pull: bool, shakes: f64) -> Result<Vec<f64>, MusicError> {
        let foe = &ctx.cfg[1 - self.k];
        let tonic = tonic(&ctx.harmony);
        let midi = tonic + step;
        let secs = round_nd(secs.max(LEAST), 3);
        let cap = round_nd(secs + 0.12, 2);
        let drum = crate::composer2::idiom::sheet(&foe.name).is_some_and(|s| s.kit().is_some());
        // (the whole line in one octave, the one his instrument has it in)
        let play = Play::plain(f64::from(midi + octave(tonic, foe.register)), secs, 0.8);
        let (his, level) = if drum {
            (ctx.note_played(&foe.pp, &play, cap)?, 1.0)
        } else {
            sounded(ctx, &foe.pp, &play, cap)?
        };
        let mut x = vec![0.0; (cap * SRF) as usize];
        for (cents, late) in [(-0.5 * APART, 0.0), (0.5 * APART, 0.007)] {
            foley::add(&mut x, &foley::bent(&his, |_| 0.01 * cents), late, 0.7 * level);
        }
        let reed = tone(midi, secs, 0.7, Register::One);
        let (reed, level) = sounded(ctx, &ctx.cfg[self.k].pp, &reed, cap)?;
        foley::add(&mut x, &reed, 0.0, level * REEDY[usize::from(drum)]);
        let hiss = foley::air(secs, pull, 0.8, midi as u64);
        foley::add(&mut x, &hiss, 0.0, 0.05);
        // pulled it grows, and the push cuts it off
        for (i, v) in x.iter_mut().enumerate() {
            let t = i as f64 / SRF;
            let u = (t / secs).min(1.0);
            let swell = if pull { 0.62 + 0.38 * u } else { 1.0 - 0.45 * u };
            let shake = if shakes > 0.0 {
                1.0 - 0.35 * (1.0 - dmath::cos(TAU * shakes * t))
            } else {
                1.0
            };
            *v *= swell * shake * (1.0 - (t - secs) / 0.03).clamp(0.0, 1.0);
        }
        Ok(x)
    }

    /// Puts the cues into the mix, its reeds on `bus`.
    fn sound<'c>(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, cues: impl Iterator<Item = &'c Cue>) -> Played {
        let plain = usize::from(ctx.written.is_none());
        let foe = ctx.bus_of(&ctx.show.names[1 - self.k]);
        for c in cues {
            let wrong = |e: MusicError| MusicError::new(H, format!("{}: {e}", c.what));
            let (bus, x, gain) = match (&c.voice, c.out) {
                (Voice::Foley(x), _) => ("fx", x.clone(), 1.0),
                (Voice::Reeds(notes, bent), out) => {
                    let x = self.reeds(ctx, notes, *bent).map_err(wrong)?;
                    match out {
                        Out::Own => (bus, x, NOTE[plain]),
                        Out::Fx => ("fx", x, NOTE[plain]),
                        Out::Alone => ("fx", x, NOTE[plain] * ALONE[plain]),
                    }
                }
                (
                    &Voice::Foe {
                        step,
                        secs,
                        pull,
                        shakes,
                    },
                    _,
                ) => {
                    let x = self.on_him(ctx, step, secs, pull, shakes).map_err(wrong)?;
                    (foe.as_str(), x, TUNE_GAIN)
                }
            };
            mix.place(bus, &Sig::Mono(until(x, c.stop - c.t)), c.t, gain * c.gain, c.pan);
        }
        Ok(())
    }

    /// Its own notes and the fight's things. What sounds in a silence, and what is played on the enemy, waits for
    /// [`Form2::give_way`].
    pub(super) fn play(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let plan = self.plan(ctx)?;
        self.sound(ctx, mix, bus, plan.cues.iter().filter(|c| !c.waits()))
    }

    /// The band makes room, and then what it makes room for.
    pub(super) fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let plan = self.plan(ctx)?;
        let foe = ctx.bus_of(&ctx.show.names[1 - self.k]);
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        // (its own notes are what the band makes room for)
        for name in names.iter().filter(|n| *n != bus) {
            let drums = ["drum", "perc", "kit", "hat"].iter().any(|d| name.contains(d));
            let b = mix.gives_way(name);
            for d in &plan.dips {
                let to = if *name == foe {
                    d.foe
                } else if name == "fx" {
                    d.fx
                } else if drums {
                    d.drums
                } else {
                    d.to
                };
                d.on(b, to);
            }
        }
        self.sound(ctx, mix, bus, plan.cues.iter().filter(|c| c.waits()))
    }

    /// The end, if it has won: on the solo's bus.
    pub(super) fn won(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.pan = 0.0;
        plan.won(&Self::end(ctx))?;
        self.sound(ctx, mix, "solo", plan.cues.iter())
    }

    /// The end, if it has lost.
    pub(super) fn lost(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.lost(&Self::end(ctx));
        self.sound(ctx, mix, bus, plan.cues.iter())
    }

    /// The VS card.
    pub(super) fn card(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.card();
        self.sound(ctx, mix, bus, plan.cues.iter())
    }

    /// Its victory solo and the band under it, once they are in the mix: the video is the bellows they are played on.
    pub(super) fn squeezes_the_music(&self, ctx: &MusicCtx, mix: &mut Mix) {
        if ctx.show.win != self.k {
            return;
        }
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names.iter().filter(|n| *n != "fx") {
            ends::squeezed(mix.bus_mut(name), &Self::end(ctx), ctx.show.grid.beat);
        }
    }
}

impl Cue {
    /// Whether it is heard only after the band has given way.
    fn waits(&self) -> bool {
        self.out == Out::Alone || matches!(self.voice, Voice::Foe { .. })
    }
}

/// How many semitones, whole octaves, the song on the tonic `tonic` moves to lie in `register`, or as near to it as
/// it gets: the same for every note of it.
fn octave(tonic: i32, register: (i32, i32)) -> i32 {
    let (lo, hi) = register;
    (-4..=3)
        .map(|o| 12 * o)
        .min_by_key(|o| {
            let (low, high) = (tonic + A + o, tonic + E + o);
            // (inside first, then near its middle)
            16 * ((lo - low).max(0) + (high - hi).max(0)) + (low + high - lo - hi).abs()
        })
        .unwrap_or(0)
}

/// `x`, cut off after `secs`.
fn until(mut x: Vec<f64>, secs: f64) -> Vec<f64> {
    let n = (secs.max(0.02) * SRF).min(1e9) as usize;
    if n < x.len() {
        x.truncate(n);
        let fade = (0.015 * SRF) as usize;
        for (i, v) in x.iter_mut().rev().take(fade).enumerate() {
            *v *= i as f64 / fade as f64;
        }
    }
    x
}

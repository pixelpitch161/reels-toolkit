//! The second form's part in the score: THE ARTIST (`bf_sim::brain::trombone`). The slide does the talking: every move of
//! the brush is a glissando as long as the stroke it paints, on the chord of the song, and what it thinks of its
//! work is a note or two through a plunger.
//!
//! **The gesture**: the wrong turn is a shut "mwah" that sinks; the bristles come round on a smear that arrives with the SPLAT; the
//! look is a rest, for the whole band too, and a small "hm?"; the BONK is a growl that falls for as long as the enemy
//! flies. The full brush: three long slides, down, up and down, one a leg.
//!
//! **SAD TROMBONE**: a rip up to the SPLAT, and then what everybody knows: three notes a semitone apart and a long shaking
//! one, on the chord it ends on. The band all but stops for it.
//!
//! **LOOK DOWN**: three quick strokes, a low flutter as the hole is dragged; nothing at all while the enemy stands on
//! nothing; "wa?" when it looks; the fall, one long slide that dies away; the hole dragged aside, and a slide that grows from
//! the top of the picture: THUD, and a beat of nothing.
//!
//! **JUST PAINT**: an arch (up a third and down again), a dark flutter, two rails; a smear into the SMACK, and silence. The
//! enemy slides down the canvas on a muted note. Two steps, the beret, two more. Nothing. Then something chugs, far off, on two notes; and
//! the train's whistle is three trombones, the chord bent down a tone as it goes by. It beeps on its way back.
//!
//! The end: a frame's side on each of the four sad notes, in the picture's own time ([`When`]).

use bf_core::event::Event;
use bf_core::harmony::{Harmony, HarmonyError};
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::{TUNE_GAIN, sounded};
use bf_sound::music::{self, MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique, Vibrato};

use super::when::{FLIES, Touch, When};

mod foley;

/// The name the part's errors carry.
const H: &str = "TROMBONE";
/// The form this part belongs to.
pub(super) const FORM: i64 = 2;
/// The shortest note its horn can play, in seconds.
const LEAST: f64 = 0.0505;
/// Where its notes lie: the strokes round the F over the bass clef's middle line, the BONK on the root over its lowest B
/// flat, the sad notes round G.
const HIGH: i32 = 53;
/// A slide that goes up has to end round here: over F its horn stays on the partial it came from.
const UP: i32 = 50;
const DEEP: i32 = 41;
const SAD: i32 = 55;
/// What sounds alone while the band is silent goes on the effects' bus: on its own the mix would turn it down for the rest
/// of the fight, for standing so far over the band. Turned up by this there, under Composed and under Classic.
const ALONE: [f64; 2] = [4.4, 2.2];
/// Three waves of a WAH: shut, open, shut, seconds.
const WAH: f64 = 0.36;

/// The engine's beats, where a sound begins before its event or without one (`bf_sim::brain::trombone`: keep in sync).
mod beats {
    /// The gesture: from the BONK on, how long the enemy flies; the full brush's legs.
    pub const FLY: f64 = 1.5;
    /// SAD TROMBONE: it sticks; the mouth begins.
    pub const STICKS: f64 = 1.0;
    pub const MOUTH: f64 = 5.0;
    /// JUST PAINT: the easel stands; the SMACK, and the enemy is down; it slides, is out of the way; the dot; the train.
    pub const STANDS: f64 = 0.6;
    pub const SWAT: f64 = 4.5;
    pub const SMACK: f64 = 5.0;
    pub const STILL: f64 = 6.0;
    pub const DOWN: f64 = 6.45;
    pub const CLEAR: f64 = 7.1;
    pub const DOT: f64 = 9.5;
    pub const TRAIN: f64 = 12.0;
    /// From the fall of the canvas to the end of it.
    pub const LIES: f64 = 0.7;
}

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// The band gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    /// The same for the enemy's own notes.
    foe: f64,
    /// A full silence: until then the other effects are all but gone too.
    hush: Option<f64>,
}

/// What is left of the other effects in a full silence.
const HUSHED: f64 = 0.1;

/// How long the band takes to go, and to come back, seconds.
const GOES: f64 = 0.05;
const COMES: f64 = 0.03;

impl Dip {
    fn gain(&self, t: f64, foe: bool) -> f64 {
        self.at(t, self.z, if foe { self.foe } else { self.to })
    }

    fn at(&self, t: f64, z: f64, to: f64) -> f64 {
        let down = ((t - self.a) / GOES).clamp(0.0, 1.0);
        let up = ((t - z + COMES) / COMES).clamp(0.0, 1.0);
        1.0 - (1.0 - to) * (down - up).max(0.0)
    }
}

/// Where a sound goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    /// Its own bus.
    Own,
    Fx,
    /// Heard while the band is silent ([`ALONE`]).
    Alone,
}

/// What makes a sound.
#[derive(Clone, Debug)]
enum Make {
    Horn(Box<Play>),
    Foley(Vec<f64>),
}

/// One sound of the part. A horn's gain is in notes of its tune: 1 is as loud as one of those.
#[derive(Clone, Debug)]
struct Cue {
    what: &'static str,
    t: f64,
    out: Out,
    make: Make,
    gain: f64,
    pan: f64,
}

/// A note of its horn held for `secs`, as hard as `vel`.
fn tone(midi: i32, secs: f64, vel: f64) -> Play {
    Play::plain(f64::from(midi), round_nd(secs.max(LEAST), 3), round_nd(vel, 1))
}

/// A slide of the slide: from the note `a` to `b` over `over` seconds, held until `secs`. (Not a bend: the lips of a bent
/// note choke it, a slide sings all the way.)
fn slide(a: i32, b: i32, over: f64, secs: f64, vel: f64) -> Play {
    Play {
        slur_from: Some(f64::from(a)),
        bend: Some(Bend {
            cents: 0.0,
            at: 0.0,
            over: round_nd(over.max(0.03), 3),
        }),
        vibrato: Some(Vibrato {
            cents: 0.0,
            hz: 5.0,
            wait: 0.0,
        }),
        ..tone(b, secs, vel)
    }
}

/// `play` through the plunger, from `a` (0 shut) to `b` (1 open) over `over` seconds.
fn plunger(a: f64, b: f64, over: f64, play: Play) -> Play {
    Play {
        mute: Mute::Plunger,
        expression: Some(Swell {
            from: a,
            to: b,
            over: round_nd(over.max(0.02), 3),
        }),
        ..play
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

/// The part as it is worked out from the fight's events, before a note of it is played.
struct Plan<'a> {
    harmony: &'a Harmony,
    beat: f64,
    t_ko: f64,
    pan: f64,
    cues: Vec<Cue>,
    dips: Vec<Dip>,
}

impl Plan<'_> {
    fn all(mut self, mine: &[&Event]) -> Result<Self, MusicError> {
        for (i, e) in mine.iter().enumerate() {
            let later = &mine[i + 1..];
            match e.kind.as_bytes() {
                [b't', b'b', b'_', ..] => self.gesture(e, later)?,
                [b't', b'b', b'a', ..] => self.sad(e, later)?,
                [b't', b'b', b'b', ..] => self.look_down(e, later)?,
                [b't', b'b', b'c', ..] => self.just_paint(e)?,
                _ => {}
            }
        }
        Ok(self)
    }

    /// `t` on the sixteenth it is meant for (an event comes up to a step after its beat), or as it is.
    fn on(&self, t: f64) -> f64 {
        let s16 = 0.25 * self.beat;
        let q = (t / s16).round() * s16;
        if (q - t).abs() < 0.03 { q } else { t }
    }

    fn cue(&mut self, what: &'static str, t: f64, out: Out, make: Make, gain: f64, pan: f64) {
        if t <= self.t_ko + 0.01 {
            self.cues.push(Cue {
                what,
                t,
                out,
                make,
                gain,
                pan,
            });
        }
    }

    fn horn(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        self.cue(what, t, Out::Own, Make::Horn(Box::new(play)), gain, self.pan);
    }

    fn fx(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, Out::Fx, Make::Foley(x), gain, self.pan);
    }

    /// The same while the band is silent.
    fn horn_alone(&mut self, what: &'static str, t: f64, play: Play, gain: f64, pan: f64) {
        self.cue(what, t, Out::Alone, Make::Horn(Box::new(play)), gain, pan);
    }

    fn alone(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, Out::Alone, Make::Foley(x), gain, self.pan);
    }

    /// The chord at `t` (a beat worked out here can be a hair before its bar).
    fn chord(&self, t: f64) -> &str {
        self.harmony.chord_at(t + 1e-4)
    }

    /// The root of the chord at `t`, from `low` up.
    fn root(&self, t: f64, low: i32) -> Result<i32, MusicError> {
        self.harmony.root_above(self.chord(t), low).map_err(bad)
    }

    /// The tone of the chord at `t` nearest to `want` (the lower of two as near).
    fn near(&self, t: f64, want: i32) -> Result<i32, MusicError> {
        let ch = self.chord(t);
        // (root, third and fifth: a seventh leans, and these are where a stroke ends)
        let pcs = self.harmony.chord_pcs(ch).map_err(bad)?;
        Ok((want - 6..=want + 6)
            .filter(|m| pcs.iter().take(3).any(|p| (m - p).rem_euclid(12) == 0))
            .min_by_key(|m| (2 * (m - want).abs(), *m))
            .unwrap_or(want))
    }

    /// The chord at `t` as three trombones hold it, from `low` up.
    fn triad(&self, t: f64, low: i32) -> Result<[i32; 3], MusicError> {
        let ch = self.chord(t);
        let r = self.harmony.root_above(ch, low).map_err(bad)?;
        let pcs = self.harmony.chord_pcs(ch).map_err(bad)?;
        let up = |j: usize, plain: i32| match pcs.get(j) {
            Some(p) if (p - r).rem_euclid(12) != 0 => r + (p - r).rem_euclid(12),
            _ => r + plain,
        };
        Ok([r, up(1, 4), up(2, 7)])
    }

    /// What it thinks of its work, on the horn: a note or two, each `(note, seconds, plunger from, to)`, from `t` on.
    fn mutters(&mut self, t: f64, notes: &[(i32, f64, f64, f64)], gain: f64) {
        let mut at = t;
        for &(m, secs, a, b) in notes {
            let play = Play {
                technique: Technique::SoftTongue,
                ..plunger(a, b, 0.6 * secs, tone(m, 0.82 * secs, 0.6))
            };
            self.horn("mutters", at, play, gain);
            at += secs;
        }
    }

    /// WAH: shut, open, shut again.
    fn wah(&self, m: i32, vel: f64) -> [(f64, Play); 2] {
        let half = 0.5 * WAH;
        [
            (
                0.0,
                Play {
                    tie: true,
                    ..plunger(0.0, 1.0, 0.8 * half, tone(m, half, vel))
                },
            ),
            (
                half,
                Play {
                    slur_from: Some(f64::from(m)),
                    ..plunger(1.0, 0.0, 0.9 * half, tone(m, half, vel))
                },
            ),
        ]
    }

    /// WAAAAH, `secs` long: it opens, the slide shakes, and it shuts.
    fn waaah(&self, m: i32, secs: f64, vel: f64) -> [(f64, Play); 3] {
        let (opens, shuts) = (0.24, 0.15);
        let holds = (secs - opens - shuts).max(LEAST);
        let same = Some(f64::from(m));
        [
            (
                0.0,
                Play {
                    tie: true,
                    ..plunger(0.0, 1.0, opens, tone(m, opens, vel))
                },
            ),
            (
                opens,
                Play {
                    slur_from: same,
                    tie: true,
                    vibrato: Some(Vibrato {
                        cents: 70.0,
                        hz: 5.5,
                        wait: 0.05,
                    }),
                    ..plunger(1.0, 1.0, holds, tone(m, holds, vel))
                },
            ),
            (
                opens + holds,
                Play {
                    slur_from: same,
                    ..plunger(1.0, 0.0, shuts, tone(m, shuts, vel))
                },
            ),
        ]
    }

    // ---------------------------------------------------------------- the gesture

    fn gesture(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "tb_wind" => {
                let (t0, land) = (self.on(t), self.on(e.f(8)));
                // (broken off before the bristles are there: only what was heard till then)
                let done = later
                    .iter()
                    .find(|n| {
                        matches!(
                            n.kind.as_str(),
                            "tb_splat" | "tb_wet" | "tb_off" | "tba_start" | "tbb_start" | "tbc_start"
                        )
                    })
                    .map(|n| n.kind.as_str());
                let to = self.near(land, UP)?;
                let mwah = Play {
                    technique: Technique::SoftTongue,
                    ..plunger(0.0, 0.35, 0.3 * beat, slide(to, to - 2, 0.5 * beat, 0.7 * beat, 0.5))
                };
                self.horn("mwah", t0, mwah, 0.42);
                self.fx("dip", t0 + 0.1 * beat, foley::drop(620.0), 0.06);
                if matches!(done, Some("tb_splat" | "tb_wet")) {
                    let lead = 0.2;
                    let hits = done == Some("tb_splat");
                    let smear = slide(to - 2, to, lead, lead + 0.45 * beat, 0.8);
                    self.horn("smear", land - lead, smear, if hits { 0.95 } else { 0.6 });
                    self.fx(
                        "swing",
                        land - 0.24,
                        synth::whoosh(0.26, 300.0, 1700.0, true, seed),
                        0.16,
                    );
                }
            }
            "tb_splat" => self.fx("splat", t, foley::splat(1.0, seed), 0.8),
            // nobody there: a long wet stroke on the floor
            "tb_wet" => self.fx("stroke", t - 0.1, foley::stroke(0.42, 1.0, seed), 0.24),
            // the look: a rest for everybody (all of a rest before the full brush, and for the first of the fight)
            "tb_look" => {
                let z = t + beat;
                let full = later
                    .iter()
                    .take_while(|n| n.t < z + 0.3 * beat)
                    .any(|n| n.kind == "tb_bonk" && n.i(7) == 1);
                let first = self.dips.is_empty();
                let to = if full || first { 0.0 } else { 0.35 };
                let rest = full || first;
                self.dips.push(Dip {
                    a: t,
                    z,
                    to,
                    foe: to.max(0.25),
                    hush: rest.then_some(z),
                });
                // (a silence is better)
                if e.i(5) == 1 && !rest {
                    let tq = self.on(t);
                    let m = self.near(tq, HIGH - 5)?;
                    let hm = plunger(0.0, 0.12, 0.2, slide(m, m + 1, 0.3 * beat, 0.36 * beat, 0.5));
                    self.horn("hm", tq + 0.5 * beat, hm, 0.4);
                }
            }
            "tb_bonk" => {
                let tq = self.on(t);
                let full = e.i(7) == 1;
                self.fx("bonk", t, foley::bonk(if full { 1.35 } else { 1.0 }, seed), 0.75);
                let growl = |p: Play| Play {
                    technique: Technique::Growl,
                    ..p
                };
                if full {
                    // three legs, a beat each: down, up, down
                    let hi = self.near(tq, UP)?;
                    for (j, (a, b)) in [(hi, hi - 6), (hi - 6, hi), (hi, hi - 6)].into_iter().enumerate() {
                        let long = if j == 2 { 1.35 } else { 0.98 } * beat;
                        let leg = Play {
                            accent: 0.6,
                            tie: j < 2,
                            ..slide(a, b, 0.86 * beat, long, 1.0)
                        };
                        self.horn("leg", tq + j as f64 * beat, growl(leg), 1.15);
                    }
                } else {
                    // the root, and it falls for as long as the enemy flies
                    let m = self.root(tq, DEEP)?;
                    let hold = 0.22 * beat;
                    let start = Play {
                        accent: 1.0,
                        tie: true,
                        ..tone(m, hold, 1.0)
                    };
                    self.horn("growl", tq, growl(start), 1.15);
                    let long = beats::FLY * beat - hold;
                    let fall = swelling(1.0, 0.45, slide(m, m - 6, 0.92 * long, long, 1.0));
                    self.horn("flight", tq + hold, growl(fall), 1.0);
                }
                self.fx("paints", t + 0.03, foley::stroke(1.35 * beat, 1.2, seed + 1), 0.2);
            }
            // the ropes: wet, and wood
            "tb_slam" => {
                self.fx("slap", t, foley::splat(1.25, seed), 0.6);
                self.fx("ropes", t, synth::thud(0.24, 150.0, 60.0, seed + 1), 0.3);
            }
            "tb_verdict" => {
                let tq = self.on(t);
                let m = self.near(tq, HIGH - 1)?;
                match e.i(3) {
                    // good: it nods
                    0 => self.mutters(tq, &[(m, 0.55 * beat, 0.0, 0.9)], 0.62),
                    // not enough: it shakes its head
                    1 => self.mutters(tq, &[(m, 0.45 * beat, 0.0, 0.6), (m - 2, 0.5 * beat, 0.7, 0.1)], 0.62),
                    // a great one: it lifts its beret
                    _ => {
                        let low = self.near(tq, m - 4)?;
                        self.mutters(tq, &[(low, 0.3 * beat, 0.0, 0.5), (m, 0.9 * beat, 0.3, 1.0)], 0.75);
                    }
                }
            }
            // whoever hit it gets the brush
            "tb_clip" => {
                let tq = self.on(t);
                let hit = e.i(5) == 1;
                let m = self.near(tq, UP)?;
                let bark = Play {
                    accent: 1.0,
                    mute: Mute::Choked,
                    ..slide(m - 3, m, 0.07, 0.17, 1.0)
                };
                self.horn("bark", tq, bark, 0.9);
                self.fx("swing", t - 0.05, synth::whoosh(0.2, 400.0, 2200.0, true, seed), 0.14);
                if hit {
                    self.fx("splat", t, foley::splat(0.8, seed), 0.6);
                }
            }
            // broken off: a sag
            "tb_off" => {
                let m = self.near(t, HIGH - 3)?;
                let sag = Play {
                    mute: Mute::Cup,
                    ..slide(m, m - 3, 0.35 * beat, 0.45 * beat, 0.5)
                };
                self.horn("sag", self.on(t), sag, 0.45);
            }
            _ => {}
        }
        Ok(())
    }

    // ---------------------------------------------------------------- SAD TROMBONE

    fn sad(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        // the chord of the last note counts: the others come down to it by semitones
        match e.kind.as_str() {
            "tba_start" => {
                let t0 = e.f(3);
                // a rip up into the SPLAT, in two slides
                let land = t0 + beats::STICKS * beat;
                let m = self.near(land, UP)?;
                let step = 0.3 * beat;
                let up = |a: i32, b: i32, tie: bool, secs: f64| Play {
                    tie,
                    ..slide(a, b, step, secs, 0.9)
                };
                self.horn("rip", land - 2.0 * step, up(m - 9, m - 4, true, step), 0.8);
                self.horn("rip", land - step, up(m - 4, m, false, step + 0.2 * beat), 0.95);
                self.fx("dip", t0 + 0.2 * beat, foley::pop(seed), 0.12);
                self.fx(
                    "slide",
                    land - 1.6 * step,
                    synth::whoosh(1.6 * step, 300.0, 2000.0, true, seed),
                    0.16,
                );
                let end = later
                    .iter()
                    .find(|n| matches!(n.kind.as_str(), "tba_off" | "tba_torn"))
                    .map_or(self.t_ko, |n| n.t);
                self.dips.push(Dip {
                    a: t0 + (beats::STICKS + 0.85) * beat,
                    z: end,
                    to: 0.13,
                    foe: 0.3,
                    hush: None,
                });
                // (all four are planned here; what is broken off before its turn is not played)
                let last = self.near(t0 + beats::MOUTH * beat, SAD)?;
                for n in later.iter().take_while(|n| n.t <= end + 1e-9) {
                    let tq = self.on(n.t);
                    match n.kind.as_str() {
                        "tba_mark" => {
                            let i = n.i(3).clamp(0, 2) as i32;
                            for (at, play) in self.wah(last + 3 - i, 0.8) {
                                self.horn_alone("wah", tq + at, play, 1.0, 0.0);
                            }
                            self.alone("mark", n.t, foley::splat(0.8, seed_at(n.t)), 0.3);
                        }
                        "tba_mouth" => {
                            let secs = (n.f(4) - tq).min(end - tq);
                            if secs > 0.15 {
                                let long = secs.min(1.3);
                                for (at, play) in self.waaah(last, long, 0.9) {
                                    self.horn_alone("waaah", tq + at, play, 1.15, 0.0);
                                }
                                self.alone("mouth", n.t, foley::stroke(secs, 0.9, seed_at(n.t)), 0.1);
                            }
                        }
                        _ => {}
                    }
                }
            }
            "tba_splat" => self.fx("splat", t, foley::splat(1.1, seed), 0.85),
            // off the bristles, into the ropes
            "tba_off" => {
                self.fx("pop", t, foley::pop(seed), 0.4);
                self.fx("fling", t, synth::whoosh(0.3, 500.0, 2400.0, true, seed), 0.2);
            }
            "tba_torn" => {
                self.fx("pop", t, foley::pop(seed), 0.4);
                let m = self.near(t, SAD)?;
                self.horn("sag", t + 0.05, slide(m, m - 4, 0.25, 0.32, 0.6), 0.6);
            }
            _ => {}
        }
        Ok(())
    }

    // ---------------------------------------------------------------- LOOK DOWN

    fn look_down(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        let next = |kinds: &[&str]| later.iter().find(|n| kinds.contains(&n.kind.as_str())).map(|n| n.t);
        match e.kind.as_str() {
            "tbb_start" => {
                let t0 = self.on(e.f(3));
                // three strokes of the brush
                let m = self.near(t0, UP)?;
                for (j, (a, b)) in [(m, m - 3), (m - 3, m), (m, m - 3)].into_iter().enumerate() {
                    let at = t0 + 0.25 * j as f64 * beat;
                    let play = Play {
                        mute: Mute::Cup,
                        technique: if j == 0 {
                            Technique::Normal
                        } else {
                            Technique::SoftTongue
                        },
                        ..slide(a, b, 0.18 * beat, 0.21 * beat, 0.7)
                    };
                    self.horn("paint", at, play, 0.62);
                    self.fx("stroke", at, foley::stroke(0.24 * beat, 1.0, seed + j as u64), 0.24);
                }
                // it is dragged: a low flutter
                let from = t0 + beat;
                let to = next(&["tbb_under", "tbb_oh", "tbb_end"])
                    .unwrap_or(self.t_ko)
                    .min(from + 3.6 * beat);
                if to > from + 0.12 {
                    let low = self.root(from, DEEP)?;
                    let drag = Play {
                        technique: Technique::Flutter,
                        mute: Mute::Cup,
                        ..tone(low, to - from, 0.5)
                    };
                    self.horn("drag", from, drag, 0.42);
                    let rub = synth::bp(&synth::noise(seed + 9, ((to - from) * SRF) as usize), 140.0, 900.0, 2);
                    let n = rub.len() as f64;
                    let rub = rub
                        .iter()
                        .enumerate()
                        .map(|(i, v)| v * (i as f64 / 900.0).min(1.0) * ((n - i as f64) / 2400.0).min(1.0))
                        .collect();
                    self.fx("drags", from, rub, 0.05);
                }
            }
            // it looks: "wa?"
            "tbb_oh" => {
                let tq = self.on(t);
                let m = self.near(tq, UP - 3)?;
                let wa = plunger(0.2, 1.0, 0.16, slide(m - 2, m + 3, 0.4 * beat, 0.66 * beat, 0.6));
                self.horn_alone("wa", tq + 0.25 * beat, wa, 0.8, self.pan);
                // (after the THUD a beat of nothing)
                let z = next(&["tbb_thud", "tbb_end"]).unwrap_or(self.t_ko);
                self.dips.push(Dip {
                    a: t,
                    z: next(&["tbb_thud"]).map_or(z, |z| z + beat),
                    to: 0.06,
                    foe: 0.0,
                    hush: Some(z),
                });
            }
            // down it goes, smaller and smaller
            "tbb_fall" => {
                let (a, b) = (e.f(3), e.f(4));
                let secs = b - a;
                let m = self.near(a, HIGH)?;
                let first = 0.5 * secs;
                let one = Play {
                    tie: true,
                    ..swelling(1.0, 0.7, slide(m, m - 6, first, first, 0.8))
                };
                let two = swelling(0.7, 0.12, slide(m - 6, m - 12, 0.9 * first, first, 0.8));
                self.horn_alone("fall", a, one, 0.9, self.pan);
                self.horn_alone("fall", a + first, two, 0.6, self.pan);
                self.alone("wind", a, synth::whoosh(secs, 300.0, 1600.0, false, seed), 0.07);
            }
            // and out of the top of the picture
            "tbb_drop" => {
                let (a, b) = (e.f(3), e.f(4));
                let m = self.near(b, SAD + 3)?;
                let play = Play {
                    mute: Mute::Choked,
                    ..swelling(0.3, 1.0, slide(m, m - 6, 0.95 * (b - a), b - a, 1.0))
                };
                self.horn_alone("drop", a, play, 1.0, self.pan);
                self.alone("air", a, synth::whoosh(b - a, 250.0, 2600.0, true, seed), 0.16);
            }
            "tbb_pull" => self.alone(
                "rug",
                e.f(3),
                foley::stroke((e.f(4) - e.f(3)).max(0.08), 0.6, seed),
                0.12,
            ),
            // THUD
            "tbb_thud" => {
                self.fx("thud", t, foley::boom(1.7, seed), 1.0);
                self.fx("thud", t, foley::splat(1.7, seed + 3), 0.45);
                let tq = self.on(t);
                let m = self.root(tq, DEEP - 6)?;
                let blat = Play {
                    accent: 1.0,
                    technique: Technique::Flutter,
                    ..tone(m, 0.6 * beat, 1.0)
                };
                self.horn("blat", tq, blat, 1.1);
            }
            _ => {}
        }
        Ok(())
    }

    // ---------------------------------------------------------------- JUST PAINT

    fn just_paint(&mut self, e: &Event) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            // the easel comes down; and all that needs no event
            "tbc_start" => {
                let t0 = self.on(e.f(3));
                let at = |b: f64| t0 + b * beat;
                self.fx(
                    "falls",
                    t0,
                    synth::whoosh(beats::STANDS * beat, 250.0, 1500.0, true, seed),
                    0.12,
                );
                self.fx("easel", at(beats::STANDS), foley::beam(1.3, seed), 1.1);
                self.dips.push(Dip {
                    a: at(beats::SMACK),
                    z: at(beats::TRAIN),
                    to: 0.0,
                    foe: 0.0,
                    hush: Some(at(beats::TRAIN)),
                });
                // a beat of nothing; then the enemy slides down the canvas, and rolls away
                let from = beats::STILL;
                let long = (beats::CLEAR - from) * beat;
                let m = self.near(at(beats::CLEAR), HIGH)?;
                let slips = Play {
                    mute: Mute::Cup,
                    technique: Technique::SoftTongue,
                    ..slide(m + 5, m - 1, 0.92 * long, long, 0.5)
                };
                self.horn_alone("slips", at(from), slips, 0.55, 0.0);
                self.alone("slips", at(from), foley::squeak(long, 1150.0, 640.0, seed + 2), 0.025);
                self.alone("sits", at(beats::DOWN), foley::splat(0.6, seed + 3), 0.12);
                // two steps, the beret lifted, two more, and it is gone
                let [r, third, fifth] = self.triad(at(6.75), DEEP + 4)?;
                for (j, (b, m, k)) in [(6.35, fifth, 1.0), (6.8, third, 1.0), (7.9, third, 0.7), (8.3, r, 0.4)]
                    .into_iter()
                    .enumerate()
                {
                    let step = Play {
                        mute: Mute::Cup,
                        technique: Technique::SoftTongue,
                        ..tone(m, 0.13, 0.4)
                    };
                    self.horn_alone("step", at(b), step, 0.42 * k, 0.0);
                    self.alone(
                        "step",
                        at(b),
                        synth::thud(0.07, 190.0, 100.0, seed + 5 + j as u64),
                        0.07 * k,
                    );
                }
                self.alone("beret", at(7.05), foley::pop(seed + 9), 0.1);
                // far off, something chugs: eighths, then sixteenths
                let low = self.root(at(beats::DOT), DEEP)?;
                let under = if low - 5 >= DEEP - 6 { low - 5 } else { low + 7 };
                let mut b = beats::DOT + 0.5;
                let mut j = 0u64;
                while b < beats::TRAIN - 1e-6 {
                    let u = (b - beats::DOT) / (beats::TRAIN - beats::DOT);
                    let step = if b < beats::TRAIN - 1.0 - 1e-6 { 0.5 } else { 0.25 };
                    let chug = Play {
                        mute: Mute::Choked,
                        accent: 0.4,
                        ..tone(
                            if j.is_multiple_of(2) { low } else { under },
                            0.6 * step * beat,
                            0.4 + 0.5 * u,
                        )
                    };
                    self.horn_alone("chug", at(b), chug, 0.25 + 0.65 * u, 0.0);
                    self.alone("chuff", at(b), foley::chuff(u, seed + 11 + j), 0.05 + 0.2 * u * u);
                    b += step;
                    j += 1;
                }
                let coming = (beats::TRAIN - beats::DOT) * beat;
                self.alone("wheels", at(beats::DOT), foley::wheels(coming, true, seed + 40), 0.2);
            }
            "tbc_stroke" => {
                let tq = self.on(t);
                match e.i(3) {
                    // the arch of the tunnel: up, and down again
                    0 => {
                        let m = self.near(tq, UP - 3)?;
                        let up = Play {
                            tie: true,
                            ..slide(m, m + 3, 0.36 * beat, 0.4 * beat, 0.7)
                        };
                        self.horn("arch", tq, up, 0.8);
                        self.horn(
                            "arch",
                            tq + 0.4 * beat,
                            slide(m + 3, m, 0.36 * beat, 0.42 * beat, 0.7),
                            0.8,
                        );
                    }
                    // the dark in it
                    1 => {
                        let m = self.near(tq, HIGH - 3)?;
                        let dark = Play {
                            technique: Technique::Flutter,
                            mute: Mute::Cup,
                            ..tone(m, 0.72 * beat, 0.7)
                        };
                        self.horn("dark", tq, dark, 0.8);
                    }
                    // the rails, out across the floor
                    _ => {
                        let m = self.near(tq, HIGH)?;
                        self.horn("rails", tq, slide(m, m - 6, 0.7 * beat, 0.85 * beat, 0.8), 0.9);
                    }
                }
                self.fx("stroke", t, foley::stroke(0.8 * beat, 1.2, seed), 0.26);
            }
            "tbc_swat" => {
                let smack = self.on(t + (beats::SMACK - beats::SWAT) * beat);
                let m = self.near(smack, UP)?;
                let long = smack - t;
                let smear = Play {
                    mute: Mute::Choked,
                    ..swelling(0.6, 1.0, slide(m - 5, m, 0.95 * long, long, 1.0))
                };
                self.horn("smear", t, smear, 0.6);
                self.fx("swat", t, foley::splat(1.0, seed), 0.45);
                self.fx("flies", t, synth::whoosh(long, 300.0, 2600.0, true, seed), 0.2);
            }
            // SMACK, and that is all there is to hear
            "tbc_smack" => {
                self.alone("smack", t, foley::splat(1.9, seed), 2.0);
                self.alone("smack", t, foley::beam(1.6, seed + 1), 0.9);
            }
            // a real train
            "tbc_out" => {
                let (a, b) = (self.on(e.f(3)), e.f(4));
                let chord = self.triad(a, HIGH - 2)?;
                for (j, m) in chord.into_iter().enumerate() {
                    let wide = 0.5 * (j as f64 - 1.0);
                    let hold = 0.75 * beat;
                    let blast = Play {
                        accent: 0.8,
                        tie: true,
                        together: 3,
                        ..tone(m, hold, 1.0)
                    };
                    let by = Play {
                        together: 3,
                        ..swelling(1.0, 0.35, slide(m, m - 2, 0.3 * beat, 1.35 * beat, 1.0))
                    };
                    self.cue("whistle", a, Out::Alone, Make::Horn(Box::new(blast)), 0.95, wide);
                    self.cue("whistle", a + hold, Out::Alone, Make::Horn(Box::new(by)), 0.85, wide);
                }
                self.fx("roar", a, foley::wheels(1.6 * (b - a) + 0.3, false, seed), 0.6);
                self.fx("roar", a, foley::boom(1.6, seed + 1), 0.45);
                for j in 0..6u64 {
                    let at = a + 0.25 * j as f64 * beat;
                    self.fx("chuff", at, foley::chuff(1.0, seed + 2 + j), 0.3 - 0.03 * j as f64);
                }
            }
            "tbc_hit" => {
                let back = e.i(5) == 1;
                self.fx("hit", t, foley::bonk(1.9, seed), if back { 0.55 } else { 0.7 });
                self.fx("hit", t, foley::boom(1.2, seed + 1), 0.55);
            }
            // backwards, and it says so
            "tbc_back" => {
                let (a, b) = (self.on(e.f(3)), e.f(4));
                let f = synth::mtof(f64::from(self.near(a, 80)?));
                self.dips.push(Dip {
                    a,
                    z: b,
                    to: 0.35,
                    foe: 0.5,
                    hush: None,
                });
                let mut j = 0u64;
                while a + 0.5 * j as f64 * beat < b - 0.2 * beat {
                    let at = a + 0.5 * j as f64 * beat;
                    self.fx("beep", at, foley::beep(f, 0.26 * beat), 0.35);
                    self.fx("chuff", at + 0.25 * beat, foley::chuff(0.8, seed + j), 0.15);
                    j += 1;
                }
            }
            // the canvas falls on its face
            "tbc_fall" => {
                let secs = 0.28 * beat;
                self.fx("canvas", t, foley::flop(secs, seed), 0.85);
                let tq = self.on(t + beats::LIES * beat);
                let m = self.near(tq, DEEP + 5)?;
                let womp = plunger(1.0, 0.1, 0.4 * beat, slide(m, m - 3, 0.4 * beat, 0.6 * beat, 0.8));
                self.horn("womp", tq, womp, 0.75);
            }
            _ => {}
        }
        Ok(())
    }

    // ---------------------------------------------------------------- the end

    /// It has won: a side of the frame and a sad note on each of four beats, SOLD, and what it paints on the loser.
    fn won(&mut self, w: &When) -> Result<(), MusicError> {
        self.alone_fx("flop", w.t_hs + FLIES, foley::splat(1.6, 71), 0.8);
        self.alone_fx("flop", w.t_hs + FLIES, foley::boom(1.0, 72), 0.7);
        let last = self.near(w.bang(3), SAD)?;
        for i in 0..4 {
            let t = w.bang(i);
            self.alone_fx("side", t, foley::beam(1.0 + 0.12 * i as f64, 80 + i as u64), 0.5);
            if i < 3 {
                for (at, play) in self.wah(last + 3 - i as i32, 0.9) {
                    self.horn("wah", t + at, play, 1.1);
                }
            } else {
                // (the stamp cuts it off)
                let long = (w.sold() - t - 0.02).min(1.5);
                for (at, play) in self.waaah(last, long, 1.0) {
                    self.horn("waaah", t + at, play, 1.25);
                }
            }
        }
        // SOLD: a stamp
        self.alone_fx("sold", w.sold(), foley::beam(0.7, 91), 0.9);
        for (j, (what, a, b)) in w.touches().enumerate() {
            let n = if what == Touch::Moustache { 2 } else { 1 };
            let each = (b - a) / f64::from(n);
            for i in 0..n {
                let at = a + each * f64::from(i);
                self.alone_fx(
                    "brush",
                    at,
                    foley::stroke(0.8 * each, 0.5, 100 + 7 * j as u64 + i as u64),
                    0.16,
                );
                self.alone_fx(
                    "glass",
                    at,
                    foley::squeak(0.7 * each, 760.0, 980.0, 130 + j as u64),
                    0.03,
                );
            }
            if what == Touch::Nose {
                self.alone_fx("honk", b, foley::honk(311.0), 0.2);
            }
        }
        Ok(())
    }

    /// It has lost: three weak ones, and a frame much too small.
    fn lost(&mut self, w: &When) -> Result<(), MusicError> {
        let last = self.near(w.bang(3), SAD - 5)?;
        for i in 0..3 {
            for (at, play) in self.wah(last + 3 - i, 0.4) {
                let weak = Play {
                    technique: Technique::Breath,
                    ..play
                };
                self.horn("wah", w.bang(i as usize) + at, weak, 0.7 - 0.12 * f64::from(i));
            }
        }
        self.alone_fx("frame", w.unsold(), foley::beam(0.55, 61), 0.35);
        self.alone_fx("beret", w.unsold() + 1.0, foley::stroke(0.12, 0.8, 62), 0.08);
        Ok(())
    }

    fn alone_fx(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, Out::Fx, Make::Foley(x), gain, 0.0);
    }
}

/// Its part on one side of a fight.
#[derive(Clone, Copy, Debug)]
pub(super) struct ArtistPart {
    k: usize,
}

impl ArtistPart {
    /// The part, if the Trombone of this fight is the Artist.
    pub(super) fn of(ctx: &MusicCtx, k: usize) -> Option<ArtistPart> {
        (ctx.rec.form(k) == FORM).then_some(ArtistPart { k })
    }

    fn when(ctx: &MusicCtx) -> When {
        When::new(&ctx.show.grid, ctx.show.t_ko, ctx.show.t_hs, ctx.show.t_solo)
    }

    fn blank<'a>(&self, ctx: &'a MusicCtx, t_ko: f64) -> Plan<'a> {
        Plan {
            harmony: &ctx.harmony,
            beat: ctx.show.grid.beat,
            t_ko,
            // (a little to its own side)
            pan: if self.k == 0 { -0.15 } else { 0.15 },
            cues: Vec::new(),
            dips: Vec::new(),
        }
    }

    /// The part of the fight, up to the K.O.
    fn plan<'a>(&self, ctx: &'a MusicCtx) -> Result<Plan<'a>, MusicError> {
        let mine: Vec<&Event> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(|e| {
                e.who() == Some(self.k)
                    && e.kind.starts_with("tb")
                    && !matches!(
                        e.kind.as_str(),
                        "tb_pose" | "tba_line" | "tbb_at" | "tbc_rail" | "tbc_nose"
                    )
            })
            .collect();
        self.blank(ctx, ctx.show.t_ko).all(&mine)
    }

    /// Puts the cues into the mix, its horn on `bus`.
    fn sound<'c>(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, cues: impl Iterator<Item = &'c Cue>) -> Played {
        let name = &ctx.cfg[self.k].pp;
        let slides = ctx.engine2_of(name).is_some();
        let lift = ALONE[usize::from(ctx.written.is_none())];
        for c in cues {
            let (bus, up) = match c.out {
                Out::Own => (bus, 1.0),
                Out::Fx => ("fx", 1.0),
                Out::Alone => ("fx", lift),
            };
            match &c.make {
                Make::Foley(x) => mix.place("fx", &Sig::Mono(x.clone()), c.t, c.gain, c.pan),
                Make::Horn(play) => {
                    let (x, level) = sounded(ctx, name, play, round_nd(play.dur + 0.3, 2))
                        .map_err(|e| MusicError::new(H, format!("{}: {e}", c.what)))?;
                    // (Classic's voice has one way to play a note: the slides are made on the note itself)
                    let x = match (play.slur_from, play.bend) {
                        (Some(a), Some(b)) if !slides => music::gliss(&x, play.midi - a, b.over)?,
                        _ => x.to_vec(),
                    };
                    mix.place(bus, &Sig::Mono(x), c.t, TUNE_GAIN * level * c.gain * up, c.pan);
                }
            }
        }
        Ok(())
    }

    pub(super) fn play(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let plan = self.plan(ctx)?;
        self.sound(ctx, mix, bus, plan.cues.iter().filter(|c| c.out != Out::Alone))
    }

    /// The band's silences, and then what sounds in them.
    pub(super) fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let plan = self.plan(ctx)?;
        let foe = ctx.bus_of(&ctx.cfg[1 - self.k].name);
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        // (its own sounds and the effects are what the band makes room for; in a full silence the effects go too)
        for name in names.iter().filter(|n| *n != bus) {
            let b = mix.gives_way(name);
            for d in &plan.dips {
                let fx = name == "fx";
                let z = match d.hush {
                    _ if !fx => d.z,
                    Some(z) => z,
                    None => continue,
                };
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = ((z.max(0.0) * SRF) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let t = i as f64 / SRF;
                    let g = if fx {
                        d.at(t, z, HUSHED)
                    } else {
                        d.gain(t, *name == foe)
                    };
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
        self.sound(ctx, mix, bus, plan.cues.iter().filter(|c| c.out == Out::Alone))
    }

    /// The end, if it has won: on the solo's bus.
    pub(super) fn won(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.pan = 0.0;
        plan.won(&Self::when(ctx))?;
        self.sound(ctx, mix, "solo", plan.cues.iter())
    }

    /// The end, if it has lost.
    pub(super) fn lost(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.lost(&Self::when(ctx))?;
        self.sound(ctx, mix, bus, plan.cues.iter())
    }

    /// The VS card: two strokes of the brush on the enemy's ball.
    pub(super) fn moustache(&self, ctx: &MusicCtx, mix: &mut Mix) {
        let t = 2.0 * ctx.show.grid.beat + 0.19;
        for j in 0..2u64 {
            let at = t + 0.1 * j as f64;
            mix.place("fx", &Sig::Mono(foley::stroke(0.1, 0.55, 33 + j)), at, 0.22, 0.2);
            mix.place(
                "fx",
                &Sig::Mono(foley::squeak(0.09, 820.0 + 160.0 * j as f64, 1050.0, 35 + j)),
                at,
                0.05,
                0.2,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value;
    use bf_core::grid::Grid;
    use bf_core::harmony::{chords_for, scale};

    use super::*;

    const LOOP: [&str; 8] = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"];

    /// A fight in D minor at 140, its K.O. at 50 s.
    fn harmony() -> (Harmony, Grid) {
        let g = Grid::new(140.0);
        let s = |x: &[&str]| x.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let chords = chords_for(&s(&["Dm", "A7"]), &s(&LOOP), &s(&["Bb7", "A7"]), g.n_bars);
        let h = Harmony::new(&g, "D", scale("harmonic minor").unwrap(), chords, Some(s(&LOOP)), 2).unwrap();
        (h, g)
    }

    fn event(t: f64, kind: &str, rest: &[f64]) -> Event {
        let mut fields = vec![Value::Int(0)];
        // (whole numbers are read as either)
        fields.extend(rest.iter().map(|x| {
            if x.fract() == 0.0 {
                Value::Int(*x as i64)
            } else {
                Value::Float(*x)
            }
        }));
        Event {
            t,
            kind: kind.to_string(),
            fields,
        }
    }

    fn plan_to(t_ko: f64, events: &[Event]) -> (Vec<Cue>, Vec<Dip>) {
        let (harmony, g) = harmony();
        let plan = Plan {
            harmony: &harmony,
            beat: g.beat,
            t_ko,
            pan: -0.15,
            cues: Vec::new(),
            dips: Vec::new(),
        }
        .all(&events.iter().collect::<Vec<_>>())
        .unwrap();
        (plan.cues, plan.dips)
    }

    /// The horn's notes called `what`: when each starts, and what it plays.
    fn notes(cues: &[Cue], what: &str) -> Vec<(f64, Play)> {
        cues.iter()
            .filter(|c| c.what == what)
            .filter_map(|c| match &c.make {
                Make::Horn(p) => Some((c.t, (**p).clone())),
                Make::Foley(_) => None,
            })
            .collect()
    }

    fn is_chord_tone(h: &Harmony, t: f64, midi: f64) -> bool {
        h.chord_pcs(h.chord_at(t + 1e-4))
            .unwrap()
            .contains(&(midi as i32).rem_euclid(12))
    }

    /// One standard attack from `t` on, with the BONK a full brush if `full`.
    fn gesture(t: f64, beat: f64, full: bool) -> Vec<Event> {
        let full = f64::from(u8::from(full));
        vec![
            event(t, "tb_wind", &[t, 1.0, 0.0, 2.0, 1.5, t + beat, 0.0, 1.0]),
            event(t + beat, "tb_splat", &[1.0, 1.0, 1.0, 0.0]),
            event(t + 2.0 * beat, "tb_look", &[0.0, 0.0, 1.0]),
            event(t + 3.0 * beat, "tb_bonk", &[1.0, 1.0, 1.0, 0.0, full, 0.0]),
        ]
    }

    /// SAD TROMBONE from `t` on.
    fn sad(t: f64, beat: f64) -> Vec<Event> {
        let at = |b: f64| t + b * beat;
        vec![
            event(t, "tba_start", &[t, beat, 1.0]),
            event(at(1.0), "tba_splat", &[1.0, 1.0, 1.0]),
            event(at(2.0), "tba_mark", &[0.0, 1.0, 1.0, 1.0]),
            event(at(3.0), "tba_mark", &[1.0, 1.0, 1.0, 1.0]),
            event(at(4.0), "tba_mark", &[2.0, 1.0, 1.0, 1.0]),
            event(at(5.0), "tba_mouth", &[at(5.0), at(7.5)]),
            event(at(8.0), "tba_off", &[1.0, 1.0, 1.0, 0.0, 1.0]),
        ]
    }

    #[test]
    fn four_sad_notes_come_down_to_the_chord() {
        let (h, g) = harmony();
        for bar in 2..14 {
            let t = (f64::from(bar) + 0.75) * g.bar;
            let (cues, dips) = plan_to(50.0, &sad(t, g.beat));
            // (a WAH is two notes of one breath: it opens and shuts)
            let wahs = notes(&cues, "wah");
            assert_eq!(wahs.len(), 6);
            let long = notes(&cues, "waaah");
            assert_eq!(long.len(), 3, "opens, shakes, shuts");
            let line: Vec<f64> = wahs.iter().step_by(2).chain(&long[..1]).map(|(_, p)| p.midi).collect();
            assert!(line.windows(2).all(|w| w[1] == w[0] - 1.0), "{line:?}");
            assert!(is_chord_tone(&h, long[0].0, line[3]), "{line:?} at {}", long[0].0);
            for (i, (at, _)) in wahs.iter().step_by(2).chain(&long[..1]).enumerate() {
                assert!((at - t - (2.0 + i as f64) * g.beat).abs() < 1e-6, "note {i} at {at}");
            }
            // the band makes room for all four, and is back for the way into the ropes
            let d = dips[0];
            assert!(d.a < wahs[0].0 && d.z >= long[2].0 + long[2].1.dur && d.z <= t + 8.01 * g.beat);
        }
    }

    #[test]
    fn a_face_that_is_torn_off_stops_singing() {
        let (_, g) = harmony();
        let t = 6.75 * g.bar;
        let mut events: Vec<Event> = sad(t, g.beat).into_iter().take(4).collect();
        let torn = t + 3.4 * g.beat;
        events.push(event(torn, "tba_torn", &[1.0, 1.0]));
        let (cues, dips) = plan_to(50.0, &events);
        assert_eq!(notes(&cues, "wah").len(), 4, "two of four");
        assert!(notes(&cues, "waaah").is_empty());
        assert!((dips[0].z - torn).abs() < 1e-9, "and the band is back at once");
    }

    #[test]
    fn the_smear_arrives_with_the_splat_and_the_growl_falls_while_the_enemy_flies() {
        let (h, g) = harmony();
        for bar in 2..14 {
            for full in [false, true] {
                let t = f64::from(bar) * g.bar;
                let (cues, dips) = plan_to(50.0, &gesture(t, g.beat, full));
                let (at, smear) = &notes(&cues, "smear")[0];
                assert!((at + smear.bend.unwrap().over - t - g.beat).abs() < 1e-3);
                assert!(is_chord_tone(&h, t + g.beat, smear.midi));
                assert!(smear.slur_from.unwrap() < smear.midi, "it comes from below");
                let bonk = t + 3.0 * g.beat;
                if full {
                    let legs = notes(&cues, "leg");
                    assert_eq!(legs.len(), 3, "one a leg");
                    for (j, (at, leg)) in legs.iter().enumerate() {
                        assert!((at - bonk - j as f64 * g.beat).abs() < 1e-6);
                        assert_eq!(leg.midi < leg.slur_from.unwrap(), j != 1, "down, up, down");
                    }
                } else {
                    let (at, fall) = &notes(&cues, "flight")[0];
                    assert!(is_chord_tone(&h, bonk, fall.slur_from.unwrap()));
                    assert!(fall.midi < fall.slur_from.unwrap());
                    assert!((at + fall.dur - bonk - beats::FLY * g.beat).abs() < 2e-3);
                }
                // the look is a rest for everybody
                assert!((dips[0].a - t - 2.0 * g.beat).abs() < 1e-9 && (dips[0].z - bonk).abs() < 1e-9);
                assert_eq!(dips[0].to, 0.0);
            }
        }
    }

    #[test]
    fn its_silences_are_only_broken_by_what_is_alone_in_them() {
        let (_, g) = harmony();
        let t = 20.0 * g.beat;
        let at = |b: f64| t + b * g.beat;
        let events = [
            event(t, "tbc_start", &[t, g.beat, 0.0, 0.5, 3.0]),
            event(at(1.0), "tbc_stroke", &[0.0]),
            event(at(2.0), "tbc_stroke", &[1.0]),
            event(at(3.0), "tbc_stroke", &[2.0]),
            event(at(4.5), "tbc_swat", &[1.0, 1.0, 1.0]),
            event(at(5.0), "tbc_smack", &[1.0, 1.0]),
            event(at(8.5), "tbc_in", &[at(8.5)]),
            event(at(11.5), "tbc_lock", &[0.5, 6.0]),
            event(at(12.0), "tbc_out", &[at(12.0), at(13.0)]),
            event(at(12.5), "tbc_hit", &[1.0, 1.0, 0.0]),
            event(at(13.6), "tbc_back", &[at(13.6), at(14.75)]),
            event(at(15.0), "tbc_fall", &[]),
            event(at(15.7), "tbc_end", &[]),
        ];
        let (cues, dips) = plan_to(50.0, &events);
        let d = dips[0];
        assert!((d.a - at(5.0)).abs() < 1e-9 && (d.z - at(12.0)).abs() < 1e-9 && d.to == 0.0);
        let inside: Vec<&Cue> = cues.iter().filter(|c| c.t > d.a - 1e-6 && c.t < d.z - 0.01).collect();
        assert!(inside.iter().all(|c| c.out == Out::Alone));
        // it grows out of nothing: nothing at all before the dot, then louder and louder
        let chugs: Vec<&&Cue> = inside.iter().filter(|c| c.what == "chug").collect();
        assert!(chugs.len() >= 6 && chugs[0].t > at(beats::DOT));
        assert!(chugs.windows(2).all(|w| w[1].gain > w[0].gain && w[1].t > w[0].t));
        // the whistle: three trombones, a chord, on the train's beat, and bent down a tone as it goes by
        let whistle = notes(&cues, "whistle");
        assert_eq!(whistle.len(), 6);
        for w in whistle.chunks(2) {
            assert!((w[0].0 - at(12.0)).abs() < 1e-6);
            assert_eq!(w[1].1.midi, w[0].1.midi - 2.0);
        }
    }

    #[test]
    fn every_note_is_one_its_horn_can_play_and_none_comes_after_the_ko() {
        let (_, g) = harmony();
        for i in 0..64 {
            let t = (16.0 + f64::from(i)) * g.beat;
            let mut events = gesture(t, g.beat, i % 3 == 2);
            events.extend(sad(t + 8.0 * g.beat, g.beat));
            let ko = t + 13.2 * g.beat;
            let (cues, _) = plan_to(ko, &events);
            for c in &cues {
                assert!(c.t <= ko + 0.01, "{} at {}", c.what, c.t);
                let Make::Horn(p) = &c.make else { continue };
                assert!(p.dur >= LEAST - 1e-9, "{} of {}", c.what, p.dur);
                for m in [Some(p.midi), p.slur_from].into_iter().flatten() {
                    assert!((29.0..=72.0).contains(&m), "{}: {m}", c.what);
                }
            }
        }
    }

    /// Its horn stays on the partial a slide comes from: one that goes up must not go over F.
    #[test]
    fn no_slide_goes_up_further_than_its_horn_can() {
        let (_, g) = harmony();
        for i in 0..64 {
            let t = (16.0 + f64::from(i)) * g.beat;
            let at = |b: f64| t + b * g.beat;
            let mut events = gesture(t, g.beat, i % 2 == 1);
            events.extend(sad(at(8.0), g.beat));
            events.push(event(at(20.0), "tbb_start", &[at(20.0), 1.0, 1.0, 1.4, 1.0]));
            events.push(event(at(23.0), "tbb_oh", &[1.0, 1.0, 0.0]));
            events.push(event(at(28.0), "tbc_start", &[at(28.0), g.beat, 0.0, 0.5, 3.0]));
            events.push(event(at(29.0), "tbc_stroke", &[0.0]));
            events.push(event(at(32.5), "tbc_swat", &[1.0, 1.0, 1.0]));
            for c in plan_to(f64::MAX, &events).0 {
                let Make::Horn(p) = &c.make else { continue };
                if p.slur_from.is_some_and(|a| a < p.midi) {
                    assert!((41.0..=53.0).contains(&p.midi), "{} up to {}", c.what, p.midi);
                }
            }
        }
    }

    #[test]
    fn the_band_gives_way_and_comes_back() {
        let d = Dip {
            a: 1.0,
            z: 2.0,
            to: 0.2,
            foe: 0.5,
            hush: None,
        };
        assert_eq!(d.gain(0.99, false), 1.0);
        assert!((d.gain(1.5, false) - 0.2).abs() < 1e-9 && (d.gain(1.5, true) - 0.5).abs() < 1e-9);
        assert!((d.gain(2.0, false) - 1.0).abs() < 1e-9);
    }
}

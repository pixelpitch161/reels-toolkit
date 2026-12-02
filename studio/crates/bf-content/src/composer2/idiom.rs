//! The idiom sheets of Composer 2: what each instrument does with a written note. One per instrument, grouped by the
//! Voice Engine 2 families. A sheet holds the range the tune stays in (and the top range kept for the fighter's own
//! special moves), how fast it can play and whether it breathes, its light, middle and heavy techniques with the
//! notes each may go on, its heavy-hit sound, what kind of backing part it plays, which of the recording's events
//! are its own, and how long each of its special-move sounds lasts.
//!
//! Every technique the instrument has in `docs/studio/voice-engine-2-playing.md` is on its sheet: at a level with a
//! place it fits, or in [`Idiom::aside`] with the reason (the standing rule that every instrument exposes all its
//! techniques). The technique ramp runs from the light list at FIGHT! to the heavy one by the K.O.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::fight_map::Reads;

/// Which notes a way of playing may go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fits {
    /// A note joined to the one before it (no rest between) and within a fifth of it, when no hit lands on either.
    Joined,
    /// Any backing note.
    Backing,
    /// A held backing note (six sixteenths or more).
    LongBacking,
    /// Any tune note.
    Tune,
    /// A tune note of a beat or more.
    LongTune,
    /// The top note of a phrase.
    Peak,
    /// The last note of a phrase, when it is long enough to shape.
    PhraseEnd,
    /// The first note of a phrase.
    PhraseStart,
    /// A short tune note with a rest after it.
    Short,
    /// The second of two tune notes a sixteenth apart: the "k" of a double-tongued run.
    Run,
}

/// A way of playing a note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// Slurred from the note before.
    Slur,
    /// A glide from the note before (a smear, a slide).
    Glide,
    /// A crescendo through the note.
    Swell,
    /// The breath thrown in and dropped back.
    Sforzando,
    /// A start other than the plain tongue: soft, breath, the "k" of double tonguing.
    Tongue(Technique),
    /// A mute.
    Mute(Mute),
    /// A plunger opening over the note: a wah.
    Wah,
    /// A special way of sounding the note (a growl, a flutter, a shake...).
    Tech(Technique),
    /// A scoop into the note from this many cents (negative: from under it).
    Scoop(f64),
    /// A fall off the note's end by this many cents (negative).
    Fall(f64),
    /// A doit: the pitch rising off the note's end by this many cents.
    Doit(f64),
    /// A bend of the held note by this many cents.
    Bend(f64),
    /// A vibrato of this many cents.
    Vibrato(f64),
    /// A tongue stop: the note cut short.
    Stop,
}

impl Way {
    /// A showy way: it stands out, so it never sits on two notes in a row and its share of the notes is capped.
    pub fn showy(&self) -> bool {
        match self {
            // a subtone is a quiet colour, as a mute is
            Way::Tech(t) => *t != Technique::Subtone,
            Way::Glide | Way::Wah | Way::Scoop(_) | Way::Fall(_) | Way::Doit(_) | Way::Bend(_) => true,
            _ => false,
        }
    }

    /// The technique's name in the playing guide.
    pub fn named(&self) -> String {
        match self {
            Way::Slur => "Slur".into(),
            Way::Glide => "Smear, glide".into(),
            Way::Swell => "Crescendo, diminuendo".into(),
            Way::Sforzando => "Sforzando".into(),
            Way::Tongue(t) | Way::Tech(t) => format!("{t:?}"),
            Way::Mute(m) => format!("Mute {m:?}"),
            Way::Wah => "Plunger".into(),
            Way::Scoop(_) => "Scoop".into(),
            Way::Fall(_) => "Fall".into(),
            Way::Doit(_) => "Doit".into(),
            Way::Bend(_) => "Bend".into(),
            Way::Vibrato(_) => "Vibrato".into(),
            Way::Stop => "Tongue stop".into(),
        }
    }
}

/// A way of playing and the notes it may go on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Use {
    pub way: Way,
    pub on: Fits,
    /// Only while its own level lasts: the quiet colours of the light level (a mute, a subtone) go when the middle
    /// level begins. Every other way stays once the ramp has reached it.
    pub only: bool,
}

const fn on(way: Way, on: Fits) -> Use {
    Use { way, on, only: false }
}

const fn only(way: Way, on: Fits) -> Use {
    Use { way, on, only: true }
}

/// What a fighter plays while the other has the tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backing {
    /// Long notes that fit the chord and move smoothly from one to the next.
    Held,
    /// A bass line in the style of the theme.
    BassLine,
}

/// An instrument's idiom sheet.
#[derive(Debug, PartialEq)]
pub struct Idiom {
    pub name: &'static str,
    /// The range the tune stays in, MIDI, both ends included.
    pub tune: (i32, i32),
    /// The top of the instrument as its own special moves use it: the notes over `tune.1` up to here are theirs.
    pub top: i32,
    /// Where a tune phrase starts from.
    pub centre: i32,
    /// Its backing part, and the range it stays in.
    pub backing: Backing,
    pub back: (i32, i32),
    /// The shortest note it plays cleanly, in seconds: where a sixteenth is shorter, it gets no sixteenth runs.
    pub fastest: f64,
    /// It breathes: the longest it plays without a rest, in bars (`None`: no need).
    pub breath: Option<f64>,
    /// Its techniques by the level of the ramp that brings them in.
    pub light: &'static [Use],
    pub middle: &'static [Use],
    pub heavy: &'static [Use],
    /// Its heavy-hit sound: the ways laid on the note a heavy hit lands on (or on a short extra note).
    pub heavy_hit: &'static [Way],
    /// How hard a strong hit re-strikes a held backing note: the accent of the new start.
    pub restrike: f64,
    /// Which of a recording's events are this fighter kind's, and how long its special-move sounds last.
    pub reads: Reads,
    /// The techniques kept off the written part, each with the reason: `(the playing guide's name, why)`.
    pub aside: &'static [(&'static str, &'static str)],
}

/// What every sheet has without listing it: the performer always uses them.
pub const ALWAYS: [&str; 4] = ["Plain note", "Strength", "Accent", "Normal"];

use Fits::{Joined, LongBacking, LongTune, Peak, PhraseEnd, PhraseStart, Run, Short};
use Technique::{BackTongue, Breath, Flutter, Growl, HalfValve, Shake, Slap, SoftTongue, Subtone};

static TRUMPET: Idiom = Idiom {
    name: "TRUMPET",
    tune: (62, 79),
    top: 86,
    centre: 71,
    backing: Backing::Held,
    back: (57, 67),
    fastest: 0.09,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Harmon), Fits::Tune),
        only(Way::Mute(Mute::HarmonStem), Fits::Tune),
        only(Way::Mute(Mute::Straight), Fits::Tune),
        only(Way::Mute(Mute::Cup), Fits::Backing),
    ],
    middle: &[
        on(Way::Tech(Shake), Peak),
        on(Way::Fall(-500.0), PhraseEnd),
        on(Way::Doit(300.0), PhraseEnd),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Vibrato(14.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
        only(Way::Wah, LongTune),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Glide, Joined),
        on(Way::Bend(-70.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Fall(-600.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["piston"],
        lights: &["punch"],
        moves: &[("FANFARE", 0.95), ("DOUBLE TONGUE", 0.45), ("HIGH C", 2.0)],
    },
    aside: &[
        (
            "Harmonic",
            "special moves only: FANFARE's call is the natural notes; a written tune takes the usual fingering",
        ),
        (
            "Fingering",
            "special moves only: an alternate fingering is heard on a repeated pitch, which the writer never writes",
        ),
        (
            "Mute Practice",
            "special moves only: a practice mute is built to be nearly silent and would vanish under the band",
        ),
        (
            "Mute StopMute",
            "special moves only: a stopping mute is a horn's colour, kept for a move that wants a far-off trumpet",
        ),
        (
            "Mute Stopped",
            "special moves only: the hand in the bell is a horn's technique",
        ),
        ("Mute Muted", "the straight mute under its other name"),
    ],
};

static CLARINET: Idiom = Idiom {
    name: "CLARINET",
    tune: (55, 79),
    top: 86,
    centre: 67,
    backing: Backing::Held,
    back: (50, 62),
    fastest: 0.08,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Swell, LongBacking),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongBacking),
        on(Way::Stop, Short),
        only(Way::Tech(Subtone), Fits::Backing),
    ],
    middle: &[
        on(Way::Scoop(-180.0), Peak),
        on(Way::Fall(-400.0), PhraseEnd),
        on(Way::Doit(250.0), PhraseEnd),
        on(Way::Glide, Joined),
        on(Way::Vibrato(12.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Scoop(-150.0), PhraseStart),
        on(Way::Tech(Shake), Peak),
        on(Way::Bend(-80.0), LongTune),
        on(Way::Tech(Slap), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Growl), Way::Scoop(-250.0), Way::Fall(-500.0)],
    restrike: 0.7,
    reads: Reads {
        plain_hits: &["cut"],
        lights: &["jump"],
        moves: &[("SQUEAK", 0.35), ("CLARION", 0.3), ("RHAPSODY", 2.0)],
    },
    aside: &[
        (
            "Sung",
            "special moves only: a hummed second pitch is a note the writer has not checked against the other part",
        ),
        (
            "KeyClick",
            "special moves only: a key click has no tone to carry a written pitch through a band",
        ),
        (
            "AirTone",
            "special moves only: breath with hardly a note cannot carry a tune or a backing line",
        ),
        (
            "Harmonic",
            "special moves only: the register follows the pitch; an asked-for register is CLARION's and RHAPSODY's",
        ),
    ],
};

static TUBA: Idiom = Idiom {
    name: "TUBA",
    tune: (41, 53),
    top: 58,
    centre: 48,
    backing: Backing::BassLine,
    back: (33, 46),
    fastest: 0.14,
    breath: Some(2.0),
    light: &[
        on(Way::Slur, Joined),
        on(Way::Tongue(SoftTongue), Fits::Backing),
        only(Way::Tongue(Breath), LongTune),
        on(Way::Swell, LongBacking),
        on(Way::Stop, Short),
        only(Way::Mute(Mute::Straight), Fits::Tune),
    ],
    middle: &[
        on(Way::Fall(-300.0), PhraseEnd),
        on(Way::Doit(200.0), PhraseEnd),
        on(Way::Scoop(-120.0), PhraseStart),
        on(Way::Vibrato(10.0), LongTune),
        on(Way::Tongue(BackTongue), Run),
    ],
    heavy: &[
        on(Way::Tech(Growl), LongTune),
        on(Way::Tech(Flutter), LongTune),
        on(Way::Tech(Shake), Peak),
        on(Way::Glide, Joined),
        on(Way::Bend(-60.0), LongTune),
        on(Way::Tech(HalfValve), Short),
        on(Way::Sforzando, LongBacking),
    ],
    heavy_hit: &[Way::Tech(Flutter), Way::Fall(-400.0)],
    restrike: 0.6,
    reads: Reads {
        plain_hits: &["gulp", "spit", "cannon"],
        lights: &["oom", "pah"],
        moves: &[("OOMPAH", 0.6), ("BRASS WALL", 1.5), ("SUBSONIC", 2.6)],
    },
    aside: &[
        (
            "Harmonic",
            "special moves only: OOMPAH's rip runs up the natural notes; a written line takes the usual fingering",
        ),
        (
            "Fingering",
            "special moves only: an alternate fingering is heard on a repeated pitch, which the writer never writes",
        ),
        (
            "Mute Cup",
            "special moves only: a tuba player carries a straight mute at most",
        ),
        ("Mute Harmon", "special moves only: as the cup mute"),
        ("Mute HarmonStem", "special moves only: as the cup mute"),
        ("Plunger", "special moves only: no plunger covers a tuba's bell"),
        ("Mute Practice", "special moves only: nearly silent by design"),
        ("Mute StopMute", "special moves only: a horn's colour"),
        (
            "Mute Stopped",
            "special moves only: the hand in the bell is a horn's technique",
        ),
        ("Mute Muted", "the straight mute under its other name"),
    ],
};

/// The idiom sheet of fighter `name`, if its instrument has been converted to written parts.
pub fn sheet(name: &str) -> Option<&'static Idiom> {
    [&TRUMPET, &CLARINET, &TUBA].into_iter().find(|i| i.name == name)
}

impl Idiom {
    /// Every use of the sheet with the level that brings it in (0 light, 1 middle, 2 heavy).
    pub fn uses(&self) -> impl Iterator<Item = (usize, &Use)> {
        [self.light, self.middle, self.heavy]
            .into_iter()
            .enumerate()
            .flat_map(|(level, list)| list.iter().map(move |u| (level, u)))
    }

    /// Every technique the sheet places, uses always or sets aside, by the playing guide's names.
    pub fn named(&self) -> Vec<String> {
        let mut out: Vec<String> = ALWAYS.iter().map(|s| s.to_string()).collect();
        out.extend(self.uses().map(|(_, u)| u.way.named()));
        out.extend(self.heavy_hit.iter().map(Way::named));
        out.extend(self.aside.iter().map(|(name, _)| name.to_string()));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::personality::personality;

    /// The brass rows of `docs/studio/voice-engine-2-playing.md` ("The brass and flutes' techniques", without the
    /// flutes' own).
    const BRASS: &[&str] = &[
        "Plain note",
        "Strength",
        "Accent",
        "Sforzando",
        "Crescendo, diminuendo",
        "BackTongue",
        "SoftTongue",
        "Breath",
        "Slur",
        "Smear, glide",
        "Scoop",
        "Fall",
        "Doit",
        "Bend",
        "Vibrato",
        "Tongue stop",
        "Shake",
        "Flutter",
        "Growl",
        "HalfValve",
        "Harmonic",
        "Fingering",
        "Mute Muted",
        "Mute Straight",
        "Mute Cup",
        "Mute Harmon",
        "Mute HarmonStem",
        "Mute Practice",
        "Mute StopMute",
        "Plunger",
        "Mute Stopped",
    ];

    /// The reeds' rows a clarinet has ("The reeds' techniques", without the bagpipe's and the accordion's own).
    const REEDS: &[&str] = &[
        "Strength",
        "Accent",
        "Normal",
        "BackTongue",
        "SoftTongue",
        "Breath",
        "KeyClick",
        "Slur",
        "Smear, glide",
        "Bend",
        "Fall",
        "Doit",
        "Scoop",
        "Crescendo, diminuendo",
        "Sforzando",
        "Vibrato",
        "Tongue stop",
        "Growl",
        "Sung",
        "Flutter",
        "Subtone",
        "Slap",
        "AirTone",
        "Harmonic",
        "Shake",
    ];

    #[test]
    fn every_technique_of_the_playing_guide_is_on_the_sheet() {
        for (name, rows) in [("TRUMPET", BRASS), ("TUBA", BRASS), ("CLARINET", REEDS)] {
            let named = sheet(name).unwrap().named();
            for row in rows {
                assert!(named.iter().any(|n| n == row), "{name}: {row} is not on the sheet");
            }
        }
    }

    #[test]
    fn the_ranges_hold_together() {
        for name in ["TRUMPET", "CLARINET", "TUBA"] {
            let i = sheet(name).unwrap();
            let p = personality(name).unwrap();
            let (lo, hi) = (i32::from(p.register.0), i32::from(p.register.1));
            assert!(i.tune.0 < i.tune.1 && i.tune.1 < i.top, "{name}");
            assert!(lo <= i.tune.0 && i.top <= hi.max(i.top), "{name}");
            assert!((i.tune.0..=i.tune.1).contains(&i.centre), "{name}");
            assert!(i.back.0 < i.back.1 && i.back.1 <= i.tune.1, "{name}");
            // the tune keeps out of the top: at least a fifth of the instrument stays for its special moves
            assert!(i.top - i.tune.1 >= 5, "{name}");
            // an octave and a bit to write a tune in
            assert!(i.tune.1 - i.tune.0 >= 12, "{name}");
            assert!(i.fastest > 0.0 && !i.heavy_hit.is_empty());
            // the quiet colours are the light level's alone
            assert!(
                i.uses()
                    .all(|(level, u)| !matches!(u.way, Way::Mute(_)) || (level == 0 && u.only))
            );
            // every showy way waits for the middle level
            assert!(i.uses().all(|(level, u)| !u.way.showy() || level >= 1), "{name}");
        }
        assert!(sheet("FLUTE").is_none());
    }
}

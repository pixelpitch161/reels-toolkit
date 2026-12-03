//! The idiom sheets of Composer 2: what each instrument does with a written note. One per instrument, grouped by the
//! Voice Engine 2 families. A sheet holds the range the tune stays in (and the top range kept for the fighter's own
//! special moves), how fast it can play and whether it breathes, its light, middle and heavy techniques with the
//! notes each may go on, its heavy-hit sound, what kind of backing part it plays, which of the recording's events
//! are its own, and how long each of its special-move sounds lasts.
//!
//! Every technique the instrument has in `docs/studio/voice-engine-2-playing.md` is on its sheet: at a level with a
//! place it fits, or in [`Idiom::aside`] with the reason (the standing rule that every instrument exposes all its
//! techniques). The technique ramp runs from the light list at FIGHT! to the heavy one by the K.O.

use bf_sound::voice::engine2::play::{Mute, Register, Stops, Technique};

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
    /// Where the bow sits, as a part of the string from the bridge: by the bridge (under 0.1, sul ponticello) glassy
    /// and thin, over the fingerboard (sul tasto) soft and sweet.
    Bow(f64),
    /// How a string is plucked (the fingers' flesh, the thumb, the nails, a pick), on every note it fits.
    Pluck(Technique),
    /// Where a string is plucked, as a part of the string from the bridge: by the bridge (under 0.1) thin and
    /// bright, over the neck round and soft.
    At(f64),
    /// A hammer-on or pull-off: the note joined to the one before with no new pluck.
    Hammer,
    /// Let go early: a short note with air after it, at its pitch.
    Staccato,
    /// A dead note: the string damped as it is plucked, a short thud with hardly a pitch.
    Dead,
    /// The string bent up into the note from this many cents under it.
    BendUp(f64),
    /// A natural harmonic that sounds the written note: the string an octave under it, touched in the middle.
    Chime,
    /// The chord rolled (or strummed) up to the note: a few of its notes under the tune's, one after another.
    Roll,
    /// The note doubled an octave under.
    Octave,
    /// Tremolo picking: the note plucked again and again, as fast as the hand goes, for its whole length.
    Trem,
    /// A piano's sustain pedal, down this far (1 all the way: the note rings on to the next; less is a half pedal).
    Pedal(f64),
    /// A piano's soft pedal (una corda).
    Soft,
    /// A piano's middle pedal (sostenuto): the note's own dampers stay up, nothing rings along.
    Sostenuto,
    /// An organ's registration.
    Stops(Set),
    /// An organ's octave coupler: every note also an octave over.
    Coupler,
    /// An organ's swell box opening through the note.
    Box,
    /// An accordion's register.
    Reg(Register),
}

/// An organ's ready sets of stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Soft,
    Flutes,
    Strings,
    Principal,
    Chorus,
    Grand,
    Full,
    Trumpet,
    Oboe,
}

impl Set {
    /// The stops of the set.
    pub fn stops(self) -> Stops {
        match self {
            Set::Soft => Stops::soft(),
            Set::Flutes => Stops::flutes(),
            Set::Strings => Stops::strings(),
            Set::Principal => Stops::principal(),
            Set::Chorus => Stops::chorus(),
            Set::Grand => Stops::grand(),
            Set::Full => Stops::full(),
            Set::Trumpet => Stops::trumpet(),
            Set::Oboe => Stops::oboe(),
        }
    }

    /// A set that stands out on one note: the reeds, and the full organ.
    pub fn showy(self) -> bool {
        matches!(self, Set::Full | Set::Trumpet | Set::Oboe)
    }
}

impl Way {
    /// A showy way: it stands out, so it never sits on two notes in a row and its share of the notes is capped.
    pub fn showy(&self) -> bool {
        match self {
            // a subtone is a quiet colour, as a mute is, and so is a plucked phrase; bowed is how a bass's note
            // sounds, not a special way
            Way::Tech(t) => !matches!(t, Technique::Subtone | Technique::Pizzicato | Technique::Arco),
            // by the bridge stands out; over the fingerboard is a quiet colour
            Way::Bow(at) | Way::At(at) => *at < 0.1,
            Way::Glide | Way::Wah | Way::Scoop(_) | Way::Fall(_) | Way::Doit(_) | Way::Bend(_) => true,
            Way::Dead | Way::BendUp(_) | Way::Chime | Way::Roll | Way::Octave | Way::Trem | Way::Coupler => true,
            Way::Stops(set) => set.showy(),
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
            Way::Bow(at) if *at < 0.1 => "Sul ponticello".into(),
            Way::Bow(_) => "Sul tasto".into(),
            Way::Pluck(t) => format!("{t:?}"),
            Way::At(_) => "Pluck point".into(),
            Way::Hammer => "Hammer".into(),
            Way::Staccato => "Staccato".into(),
            Way::Dead => "Dead note".into(),
            Way::BendUp(_) => "Bend".into(),
            Way::Chime => "Harmonic".into(),
            Way::Roll => "Rolled chord".into(),
            Way::Octave => "Octave".into(),
            Way::Trem => "Tremolo picking".into(),
            Way::Pedal(d) if *d >= 0.95 => "Sustain pedal".into(),
            Way::Pedal(_) => "Half pedal".into(),
            Way::Soft => "Soft pedal".into(),
            Way::Sostenuto => "Middle pedal".into(),
            Way::Stops(_) => "Registration".into(),
            Way::Coupler => "Couplers".into(),
            Way::Box => "Swell box".into(),
            Way::Reg(_) => "Registers".into(),
        }
    }
}

/// A way of playing and the notes it may go on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Use {
    pub way: Way,
    pub on: Fits,
    /// Only while its own level lasts: the quiet colours of the light level (a mute, a subtone, a plucked or sul
    /// tasto phrase) go when the middle level begins. Every other way stays once the ramp has reached it.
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
    /// The chord in the style's rhythm: `voices` notes of it at once, `spread_ms` milliseconds from one to the next
    /// (a strum, a harp's roll; 0 for a keyboard's hands), `strum` for a hand that goes down on the beats and up
    /// between them.
    Chords { voices: u8, spread_ms: u8, strum: bool },
}

impl Backing {
    /// Whether the backing part is chords.
    pub fn chords(self) -> bool {
        matches!(self, Backing::Chords { .. })
    }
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

mod bowed;
mod brass;
mod flutes;
mod keys;
mod plucked;
mod reeds;

/// The idiom sheet of fighter `name`, if its instrument has been converted to written parts.
pub fn sheet(name: &str) -> Option<&'static Idiom> {
    brass::SHEETS
        .iter()
        .chain(flutes::SHEETS)
        .chain(reeds::SHEETS)
        .chain(bowed::SHEETS)
        .chain(plucked::SHEETS)
        .chain(keys::SHEETS)
        .copied()
        .find(|i| i.name == name)
}

impl Idiom {
    /// Every use of the sheet with the level that brings it in (0 light, 1 middle, 2 heavy).
    pub fn uses(&self) -> impl Iterator<Item = (usize, &Use)> {
        [self.light, self.middle, self.heavy]
            .into_iter()
            .enumerate()
            .flat_map(|(level, list)| list.iter().map(move |u| (level, u)))
    }

    /// Whether the part is played with a bow: its sheet places the bow on the string somewhere.
    pub fn bowed(&self) -> bool {
        self.uses().any(|(_, u)| matches!(u.way, Way::Bow(_)))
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

    /// The flutes' rows of "The brass and flutes' techniques": the rows both take, and the flutes' own.
    const FLUTES: &[&str] = &[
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
        "Flutter",
        "Harmonic",
        "WhistleTone",
        "JetWhistle",
        "KeyClick",
        "AirTone",
        "Sung",
    ];

    /// The rows of "The bowed strings' techniques" every bowed string has. A sheet places the hand's damping as
    /// the winds' tongue stop or sets it aside as "Choked"; the basses' own row is the slap.
    const BOWED: &[&str] = &[
        "Strength",
        "Accent",
        "Slur",
        "Smear, glide",
        "Bend",
        "Scoop",
        "Fall",
        "Martele",
        "Spiccato",
        "Tremolo",
        "ColLegno",
        "ColLegnoTratto",
        "Sul ponticello",
        "Sul tasto",
        "Harmonic",
        "Mute Muted",
        "Pizzicato",
        "SnapPizz",
        "LeftHandPizz",
        "Vibrato",
        "Crescendo, diminuendo",
        "As short as it goes",
        "Which string",
    ];

    /// The rows of "The plucked strings' techniques" every plucked string has (the bass's slap and pop, the
    /// electric's pinch harmonic and tapping are checked by name below).
    const PLUCKED: &[&str] = &[
        "Strength",
        "Accent",
        "Staccato",
        "Fingers",
        "Picked",
        "Nails",
        "Thumb",
        "Pluck point",
        "Which string",
        "Hammer",
        "Smear, glide",
        "Bend",
        "Vibrato",
        "Harmonic",
        "Mute Muted",
        "Dead note",
        "As short as it goes",
    ];

    /// The rows of "The piano's techniques".
    const PIANO: &[&str] = &[
        "Strength",
        "Accent",
        "Staccato",
        "Sustain pedal",
        "Half pedal",
        "Soft pedal",
        "Middle pedal",
        "Mute Muted",
        "Tongue stop",
        "Harmonic",
        "Plucked",
    ];

    /// The rows of "The organ's techniques".
    const ORGAN: &[&str] = &[
        "Registration",
        "Couplers",
        "Crescendo, diminuendo",
        "Swell box",
        "Vibrato",
        "Accent",
        "Tongue stop",
    ];

    /// The rows of "The reeds' techniques" an accordion has, and its own.
    const ACCORDION: &[&str] = &[
        "Strength",
        "Accent",
        "Slur",
        "Bend",
        "Crescendo, diminuendo",
        "Sforzando",
        "Vibrato",
        "Tongue stop",
        "AirTone",
        "Registers",
        "Tremolo",
    ];

    fn all() -> impl Iterator<Item = &'static Idiom> {
        brass::SHEETS
            .iter()
            .chain(flutes::SHEETS)
            .chain(reeds::SHEETS)
            .chain(bowed::SHEETS)
            .chain(plucked::SHEETS)
            .chain(keys::SHEETS)
            .copied()
    }

    #[test]
    fn every_technique_of_the_playing_guide_is_on_the_sheet() {
        for (sheets, rows) in [
            (brass::SHEETS, BRASS),
            (flutes::SHEETS, FLUTES),
            (reeds::SHEETS, REEDS),
            (bowed::SHEETS, BOWED),
        ] {
            for i in sheets {
                let named = i.named();
                for row in rows {
                    assert!(named.iter().any(|n| n == row), "{}: {row} is not on the sheet", i.name);
                }
            }
        }
        // the ophicleide's own row: the clap of its keys
        assert!(sheet("OPHICLEIDE").unwrap().named().iter().any(|n| n == "KeyClick"));
        // a bowed string's damping hand, and the basses' slap
        for i in bowed::SHEETS {
            let named = i.named();
            assert!(named.iter().any(|n| n == "Tongue stop" || n == "Choked"), "{}", i.name);
        }
        for name in ["CONTRABASS", "OCTOBASS"] {
            assert!(sheet(name).unwrap().named().iter().any(|n| n == "Slap"), "{name}");
        }
        // the plucked strings and the keys, each against its own table
        let has = |name: &str, rows: &[&str]| {
            let named = sheet(name).unwrap_or_else(|| panic!("{name} has no sheet")).named();
            for row in rows {
                assert!(named.iter().any(|n| n == row), "{name}: {row} is not on the sheet");
            }
        };
        for i in plucked::SHEETS {
            has(i.name, PLUCKED);
        }
        has("BASS GUITAR", &["Slap", "Pop", "Tapped"]);
        has("ELECTRIC", &["PinchHarmonic", "Tapped"]);
        has("PIANO", PIANO);
        has("ORGAN", ORGAN);
        has("ACCORDION", ACCORDION);
        // an instrument that plays chords shows it on its sheet: the rolled chord under a tune note
        // (an organ's pipes and an accordion's reeds hold a chord: there is nothing to roll)
        for i in all().filter(|i| i.backing.chords() && !["ORGAN", "ACCORDION"].contains(&i.name)) {
            assert!(i.named().iter().any(|n| n == "Rolled chord"), "{}", i.name);
        }
    }

    /// The owner's rule (2026-12-03): the organ is the church organ all fight, and nothing is played with a hand
    /// inside the piano.
    #[test]
    fn the_organ_keeps_its_stops_and_the_piano_its_keys() {
        let ways = |name: &str| -> Vec<Way> {
            let i = sheet(name).unwrap();
            i.uses()
                .map(|(_, u)| u.way)
                .chain(i.heavy_hit.iter().copied())
                .collect()
        };
        assert!(
            !ways("ORGAN")
                .iter()
                .any(|w| matches!(w, Way::Stops(_) | Way::Swell | Way::Vibrato(_)))
        );
        assert!(
            !ways("PIANO")
                .iter()
                .any(|w| matches!(w, Way::Tech(_) | Way::Chime | Way::Mute(_) | Way::Dead))
        );
    }

    #[test]
    fn the_ranges_hold_together() {
        let mut names = Vec::new();
        for i in all() {
            let name = i.name;
            assert!(!names.contains(&name), "{name} has two sheets");
            names.push(name);
            assert_eq!(sheet(name), Some(i));
            let p = personality(name).unwrap_or_else(|| panic!("{name} is no fighter"));
            let lo = i32::from(p.register.0);
            assert!(i.tune.0 < i.tune.1 && i.tune.1 <= i.top, "{name}");
            // the tune starts no lower than a fourth under the register the fighter's line has kept to
            assert!(lo - 5 <= i.tune.0, "{name}");
            assert!((i.tune.0..=i.tune.1).contains(&i.centre), "{name}");
            assert!(i.back.0 < i.back.1 && i.back.1 <= i.tune.1, "{name}");
            // the tune keeps out of the top: at least a fifth of the instrument stays for its special moves (a
            // bagpipe's chanter has nine notes, and the tune has them all)
            assert!(i.top - i.tune.1 >= 5 || name == "BAGPIPES", "{name}");
            // an octave and a bit to write a tune in
            assert!(i.tune.1 - i.tune.0 >= 12, "{name}");
            // room for a bass line or a held part under the tune
            assert!(i.back.1 - i.back.0 >= 9, "{name}");
            assert!(i.fastest > 0.0 && !i.heavy_hit.is_empty(), "{name}");
            assert!(!i.reads.plain_hits.is_empty() && !i.reads.moves.is_empty(), "{name}");
            // the quiet colours are the light level's alone
            assert!(
                i.uses().all(|(level, u)| {
                    let quiet = match u.way {
                        Way::Mute(_) | Way::Tech(Technique::Pizzicato) | Way::Soft => true,
                        Way::Bow(at) | Way::At(at) => at >= 0.1,
                        _ => false,
                    };
                    !quiet || (level == 0 && u.only)
                }),
                "{name}"
            );
            // every showy way waits for the middle level, and each level past the first has one
            assert!(i.uses().all(|(level, u)| !u.way.showy() || level >= 1), "{name}");
            for level in [1, 2] {
                assert!(
                    i.uses().any(|(l, u)| l == level && u.way.showy()),
                    "{name}: level {level}"
                );
            }
        }
        assert!(sheet("MARIMBA").is_none());
    }
}

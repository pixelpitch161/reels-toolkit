//! The style guides of Composer 2: what a family of themes asks of the writer. A guide holds habits, not tunes: the
//! rhythm patterns the tune may use at each level of busyness, how a phrase closes, the bass line a bass-role fighter
//! plays, the chords of the middle section, and the ornaments and techniques that belong (or do not).
//!
//! The swing is not here: it is the theme's own, the same as its band's ([`bf_sound::music::groove`]).
//!
//! Every family of themes has its guide ([`guide_of`]); [`GENERAL`] is the plain one the others were measured
//! against. What the band uses to kick a heavy hit is what the band has: its kit's kick and a choked crash, else
//! its percussion's clap, else the chord (`bf_sound::music::layers`).

use bf_sound::voice::engine2::play::Technique;

use crate::themes::family::{self, Family};

/// A rhythm pattern: the sixteenths of a bar its notes start on, in order.
pub type Cell = &'static [u8];

/// Where a note of a bass line goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BassStep {
    /// The chord's root.
    Root,
    /// Its third.
    Third,
    /// Its fifth.
    Fifth,
    /// The root an octave up.
    Octave,
    /// A scale tone on the way from the note before to the next bar's root.
    Walk,
    /// A step (a semitone or a tone) from the next bar's root, leading into it.
    Approach,
}

/// What a stroke of a drum fighter's groove strikes: a kit's kick, its snare, its hi-hat. A single drum plays all
/// three on its one head, each as hard as its sheet weighs it (`Kit::leans`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    Low,
    Back,
    Tick,
}

/// A drum fighter's groove at each level of busyness: `(the sixteenth of the bar, what it strikes, how hard out of
/// 100)`, one stroke a sixteenth at most.
pub type Groove = [&'static [(u8, Beat, u8)]; 3];

/// A style guide.
#[derive(Debug, PartialEq)]
pub struct Guide {
    pub name: &'static str,
    /// How many bars a phrase is: the tune is handed over every phrase.
    pub phrase_bars: usize,
    /// The tune's rhythm patterns at each level of busyness (0 the sparsest), for every bar of a phrase but its last.
    pub cells: [&'static [Cell]; 3],
    /// The patterns of a phrase's last bar: they stop early enough to end on a long note and leave a rest.
    pub closes: [&'static [Cell]; 3],
    /// A bass-role fighter's line at each level: `(sixteenth, where the note goes)`.
    pub bass: [&'static [(u8, BassStep)]; 3],
    /// A chord instrument's backing rhythm at each level: `(sixteenth, length in sixteenths)` of each chord.
    pub comp: [&'static [(u8, u8)]; 3],
    /// The middle section's chords for a fight in a minor-like scale: `(semitones over the key, chord quality)`.
    pub middle_minor: [(i32, &'static str); 8],
    /// The same for a major-like scale.
    pub middle_major: [(i32, &'static str); 8],
    /// Grace notes belong in this style.
    pub grace: bool,
    /// Turns and trills belong in this style.
    pub turns: bool,
    /// The techniques that do not belong in this style, whatever an idiom sheet offers. (A heavy hit keeps its own
    /// way of playing in every style: it is the fighter's voice, as its special-move sounds are.)
    pub left_out: &'static [Technique],
    /// A drum fighter's groove under the other fighter's tune in this style. `None`: the groove of its own sheet.
    pub groove: Option<Groove>,
}

use BassStep::{Approach, Fifth, Octave, Root, Third, Walk};
use Beat::{Back, Low, Tick};

/// The guide for every family that has none of its own yet: straight, song-like phrases.
pub static GENERAL: Guide = Guide {
    name: "general",
    phrase_bars: 2,
    cells: [
        &[
            &[0, 4, 8, 12],
            &[0, 6, 8],
            &[0, 4, 6, 8],
            &[0, 8, 10, 12],
            &[2, 4, 8, 12],
            &[0, 4, 10, 12],
            &[0, 6, 8, 12],
            &[4, 6, 8, 12],
        ],
        &[
            &[0, 2, 4, 8, 10, 11, 12],
            &[0, 2, 4, 7, 8, 10, 12],
            &[0, 4, 6, 8, 12, 14],
            &[2, 4, 6, 8, 10, 12],
            &[0, 2, 4, 6, 8, 12],
            &[0, 6, 8, 10, 12, 14],
            &[0, 2, 6, 8, 12, 14],
            &[4, 6, 8, 10, 12, 14],
            &[0, 2, 4, 6, 8, 10, 12],
            &[0, 3, 6, 8, 10, 12],
            &[0, 2, 4, 8, 10, 12],
            &[0, 4, 8, 10, 12, 14],
        ],
        &[
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 2, 3, 4, 6, 8, 10, 12, 14],
            &[0, 2, 4, 5, 6, 8, 10, 11, 12, 14],
            &[0, 1, 2, 4, 6, 8, 9, 10, 12, 14],
            &[0, 2, 4, 6, 7, 8, 10, 12, 13, 14],
            &[0, 3, 4, 6, 8, 10, 11, 12, 14],
            &[0, 2, 4, 6, 8, 9, 10, 11, 12, 14],
            &[0, 2, 4, 6, 8, 10, 11, 12, 13, 14],
        ],
    ],
    closes: [
        &[&[0, 4, 8], &[0, 4, 6], &[0, 2, 4], &[0, 6, 8]],
        &[
            &[0, 2, 4, 8],
            &[0, 4, 6, 8],
            &[0, 2, 4, 6, 8],
            &[0, 3, 6, 8],
            &[2, 4, 6, 8],
        ],
        &[
            &[0, 2, 4, 6, 8],
            &[0, 2, 3, 4, 6, 8],
            &[0, 1, 2, 4, 6, 8],
            &[0, 2, 4, 6, 7, 8],
            &[0, 2, 4, 5, 6, 8, 10],
        ],
    ],
    bass: [
        &[(0, Root), (8, Fifth)],
        &[(0, Root), (4, Fifth), (8, Root), (12, Fifth)],
        &[(0, Root), (4, Third), (8, Fifth), (10, Octave), (12, Approach)],
    ],
    comp: [
        &[(0, 7), (8, 6)],
        &[(0, 4), (6, 2), (8, 4), (14, 2)],
        &[(0, 2), (3, 1), (4, 2), (6, 2), (8, 2), (11, 1), (12, 2), (14, 2)],
    ],
    middle_minor: [
        (5, "m"),
        (5, "m"),
        (0, "m"),
        (0, "m"),
        (8, "7"),
        (8, "7"),
        (7, "7"),
        (7, "7"),
    ],
    middle_major: [
        (5, ""),
        (5, ""),
        (0, ""),
        (0, ""),
        (2, "7"),
        (2, "7"),
        (7, "7"),
        (7, "7"),
    ],
    grace: true,
    turns: true,
    left_out: &[],
    groove: None,
};

/// Jazz and swing: eighth-note lines that lean on the off-beats, sixteenths only as double-time bursts late in the
/// fight, a two-feel that becomes a walking bass.
pub static JAZZ: Guide = Guide {
    name: "jazz",
    phrase_bars: 2,
    cells: [
        &[
            &[0, 6, 8],
            &[2, 4, 6],
            &[0, 4, 6, 10],
            &[4, 6, 8, 14],
            &[0, 6, 10, 12],
            &[2, 6, 8, 12],
            &[0, 2, 6, 14],
            &[6, 8, 10, 14],
        ],
        &[
            &[0, 2, 4, 6, 10, 12],
            &[2, 4, 6, 8, 10, 14],
            &[0, 4, 6, 8, 10, 12, 14],
            &[0, 2, 6, 8, 10, 14],
            &[2, 4, 6, 10, 12, 14],
            &[0, 2, 4, 6, 8, 12, 14],
            &[0, 2, 4, 8, 10, 12, 14],
            &[2, 4, 6, 8, 12, 14],
            &[0, 4, 6, 10, 12, 14],
        ],
        &[
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 2, 4, 6, 8, 10, 11, 12, 14],
            &[0, 2, 3, 4, 6, 8, 10, 12, 14],
            &[2, 4, 6, 8, 10, 12, 13, 14],
            &[0, 2, 4, 5, 6, 8, 10, 12, 14],
            &[0, 1, 2, 3, 4, 6, 8, 10, 12, 14],
            &[0, 2, 4, 6, 8, 9, 10, 11, 12, 14],
        ],
    ],
    closes: [
        &[&[0, 4, 6], &[0, 2, 6], &[2, 4, 6], &[0, 6, 8]],
        &[
            &[0, 2, 4, 6],
            &[2, 4, 6, 8],
            &[0, 2, 6, 8],
            &[0, 4, 6, 8, 10],
            &[0, 2, 4, 6, 10],
        ],
        &[
            &[0, 2, 4, 6, 8, 10],
            &[0, 2, 3, 4, 6, 8],
            &[0, 2, 4, 5, 6, 8, 10],
            &[2, 4, 6, 8, 9, 10],
        ],
    ],
    bass: [
        &[(0, Root), (8, Fifth)],
        &[(0, Root), (4, Third), (8, Fifth), (12, Approach)],
        &[(0, Root), (4, Walk), (8, Fifth), (10, Octave), (12, Approach)],
    ],
    comp: [
        &[(0, 3), (6, 6)],
        &[(2, 2), (6, 4), (10, 2), (14, 2)],
        &[(0, 2), (3, 3), (6, 2), (10, 2), (12, 1), (14, 2)],
    ],
    middle_minor: [
        (5, "m"),
        (5, "m"),
        (0, "m"),
        (0, "m"),
        (8, "7"),
        (8, "7"),
        (7, "7"),
        (7, "7"),
    ],
    middle_major: [
        (4, "7"),
        (4, "7"),
        (9, "7"),
        (9, "7"),
        (2, "7"),
        (2, "7"),
        (7, "7"),
        (7, "7"),
    ],
    grace: true,
    turns: false,
    left_out: &[Technique::KeyClick, Technique::AirTone],
    // the ride's time: the beats, the skip notes before one and three, a soft snare on two and four
    groove: Some([
        &[(0, Low, 50), (4, Back, 45), (8, Low, 45), (12, Back, 45)],
        &[
            (0, Low, 50),
            (4, Back, 50),
            (6, Tick, 40),
            (8, Low, 50),
            (12, Back, 50),
            (14, Tick, 40),
        ],
        &[
            (0, Low, 60),
            (4, Back, 60),
            (6, Tick, 45),
            (8, Tick, 55),
            (10, Low, 45),
            (12, Back, 60),
            (14, Tick, 45),
        ],
    ]),
};

/// Latin: the tune leans on the tresillo (three, three, two) and the cinquillo and pushes into the next beat; the
/// bass leaves the beat for the anticipated fifth (the tumbao); chords are struck in a montuno's off-beats; the middle
/// section walks the circle of fifths.
pub static LATIN: Guide = Guide {
    name: "latin",
    phrase_bars: 2,
    cells: [
        &[
            &[0, 6, 12],
            &[0, 6, 8, 14],
            &[4, 6, 12],
            &[0, 6, 10, 12],
            &[0, 4, 6, 12],
            &[2, 6, 8, 12],
            &[0, 6, 12, 14],
            &[6, 8, 12],
        ],
        &[
            &[0, 4, 6, 10, 12],
            &[0, 3, 6, 8, 11, 14],
            &[0, 2, 6, 8, 12, 14],
            &[0, 4, 6, 10, 12, 14],
            &[2, 4, 6, 10, 12, 14],
            &[0, 3, 6, 10, 12, 14],
            &[0, 2, 4, 6, 10, 12],
            &[0, 6, 8, 10, 12, 14],
            &[0, 3, 6, 8, 10, 12, 14],
        ],
        &[
            &[0, 2, 3, 6, 8, 10, 11, 14],
            &[0, 3, 4, 6, 8, 11, 12, 14],
            &[0, 2, 4, 6, 7, 8, 10, 12, 14],
            &[0, 1, 2, 4, 6, 8, 10, 11, 12, 14],
            &[0, 3, 6, 7, 8, 10, 11, 12, 14],
            &[0, 2, 3, 4, 6, 8, 10, 12, 13, 14],
            &[0, 2, 4, 6, 8, 10, 11, 12, 14],
            &[0, 3, 4, 6, 7, 8, 10, 12, 14, 15],
        ],
    ],
    closes: [
        &[&[0, 6, 8], &[0, 3, 6], &[0, 4, 6], &[2, 6, 8]],
        &[
            &[0, 3, 6, 8],
            &[0, 2, 6, 8],
            &[0, 4, 6, 10],
            &[2, 4, 6, 8],
            &[0, 3, 6, 10],
        ],
        &[
            &[0, 2, 3, 6, 8],
            &[0, 3, 4, 6, 8, 10],
            &[0, 2, 4, 6, 7, 8],
            &[0, 1, 2, 4, 6, 8],
            &[0, 3, 6, 7, 8, 10],
        ],
    ],
    bass: [
        &[(0, Root), (6, Fifth), (12, Root)],
        &[(0, Root), (6, Fifth), (8, Root), (14, Fifth)],
        &[
            (0, Root),
            (4, Third),
            (6, Fifth),
            (8, Octave),
            (12, Fifth),
            (14, Approach),
        ],
    ],
    comp: [
        &[(0, 5), (6, 5), (12, 4)],
        &[(0, 2), (3, 2), (6, 2), (10, 2), (12, 2)],
        &[(0, 2), (3, 2), (6, 2), (8, 2), (10, 1), (11, 2), (14, 2)],
    ],
    middle_minor: [
        (5, "m"),
        (10, "7"),
        (3, ""),
        (8, ""),
        (5, "m"),
        (5, "m"),
        (7, "7"),
        (7, "7"),
    ],
    middle_major: [
        (2, "m"),
        (7, "7"),
        (0, ""),
        (9, "m"),
        (2, "m"),
        (2, "m"),
        (7, "7"),
        (7, "7"),
    ],
    grace: true,
    turns: true,
    left_out: &[Technique::KeyClick, Technique::AirTone],
    // the low drum plays the tresillo's first two strokes and the backbeat its third; the cinquillo fills in
    groove: Some([
        &[(0, Low, 75), (6, Low, 55), (12, Back, 65)],
        &[
            (0, Low, 75),
            (3, Tick, 40),
            (6, Low, 55),
            (10, Tick, 40),
            (12, Back, 70),
            (14, Tick, 45),
        ],
        &[
            (0, Low, 80),
            (2, Tick, 40),
            (3, Back, 45),
            (6, Low, 60),
            (8, Tick, 45),
            (10, Back, 55),
            (12, Back, 75),
            (14, Low, 55),
            (15, Tick, 35),
        ],
    ]),
};

/// Rock and pop: square riffs on the beats and the eighths, a push before the bar line; the bass sits on the root
/// and ends up driving eighths; chords are held, then chugged; the middle section climbs from the flat sixth.
pub static ROCK: Guide = Guide {
    name: "rock",
    phrase_bars: 2,
    cells: [
        &[
            &[0, 4, 8, 12],
            &[0, 6, 8],
            &[0, 4, 6, 12],
            &[0, 8, 12],
            &[0, 4, 8, 14],
            &[0, 6, 8, 12],
            &[2, 4, 8, 12],
            &[0, 4, 10, 12],
        ],
        &[
            &[0, 2, 4, 6, 8, 12],
            &[0, 2, 4, 8, 10, 12],
            &[0, 4, 6, 8, 10, 14],
            &[0, 2, 6, 8, 10, 12, 14],
            &[0, 2, 4, 6, 10, 12],
            &[0, 4, 6, 8, 12, 14],
            &[0, 2, 4, 6, 8, 10, 12],
            &[2, 4, 6, 8, 12, 14],
            &[0, 2, 6, 8, 12, 14],
        ],
        &[
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 2, 3, 4, 6, 8, 10, 11, 12, 14],
            &[0, 2, 4, 6, 7, 8, 10, 12, 14],
            &[0, 1, 2, 4, 6, 8, 9, 10, 12, 14],
            &[0, 2, 4, 6, 8, 10, 12, 13, 14],
            &[0, 2, 4, 5, 6, 8, 10, 12, 14],
            &[0, 2, 4, 6, 8, 10, 11, 12, 14, 15],
        ],
    ],
    closes: [
        &[&[0, 4, 8], &[0, 4, 6], &[0, 6, 8], &[0, 2, 4]],
        &[
            &[0, 2, 4, 8],
            &[0, 4, 6, 8],
            &[0, 2, 4, 6, 8],
            &[2, 4, 6, 8],
            &[0, 2, 6, 8],
        ],
        &[
            &[0, 2, 4, 6, 8],
            &[0, 2, 3, 4, 6, 8],
            &[0, 2, 4, 6, 7, 8],
            &[0, 1, 2, 4, 6, 8],
            &[0, 2, 4, 6, 8, 10],
        ],
    ],
    bass: [
        &[(0, Root), (8, Root)],
        &[(0, Root), (4, Root), (8, Root), (12, Fifth)],
        &[
            (0, Root),
            (2, Root),
            (4, Root),
            (6, Root),
            (8, Root),
            (10, Root),
            (12, Fifth),
            (14, Approach),
        ],
    ],
    comp: [
        &[(0, 6), (8, 6)],
        &[(0, 4), (4, 2), (8, 4), (12, 2), (14, 2)],
        &[(0, 2), (2, 2), (4, 2), (6, 2), (8, 2), (10, 2), (12, 2), (14, 2)],
    ],
    middle_minor: [
        (8, ""),
        (8, ""),
        (10, ""),
        (10, ""),
        (0, "m"),
        (0, "m"),
        (7, ""),
        (7, ""),
    ],
    middle_major: [(5, ""), (5, ""), (0, ""), (0, ""), (10, ""), (10, ""), (7, ""), (7, "")],
    grace: true,
    turns: false,
    left_out: &[Technique::Subtone, Technique::AirTone, Technique::KeyClick],
    // kick on one and three, snare on two and four, eighths on the hat, a second kick late in the fight
    groove: Some([
        &[(0, Low, 80), (4, Back, 75), (8, Low, 75), (12, Back, 75)],
        &[
            (0, Low, 85),
            (2, Tick, 50),
            (4, Back, 80),
            (6, Tick, 50),
            (8, Low, 80),
            (10, Low, 60),
            (12, Back, 80),
            (14, Tick, 50),
        ],
        &[
            (0, Low, 90),
            (2, Tick, 55),
            (4, Back, 88),
            (6, Low, 65),
            (8, Low, 80),
            (10, Tick, 55),
            (11, Low, 55),
            (12, Back, 88),
            (14, Tick, 55),
            (15, Back, 25),
        ],
    ]),
};

/// Electronic and hip-hop: short loops on the sixteenth grid (threes against the beat, off-beat notes), no ornaments;
/// the bass repeats its root and jumps the octave; chords are stabs on the off-beats.
pub static ELECTRONIC: Guide = Guide {
    name: "electronic",
    phrase_bars: 2,
    cells: [
        &[
            &[0, 6, 12],
            &[0, 3, 6],
            &[0, 8, 11, 14],
            &[0, 6, 8, 14],
            &[2, 6, 10, 14],
            &[0, 3, 6, 12],
            &[0, 4, 6, 12],
            &[0, 6, 10, 12],
        ],
        &[
            &[0, 3, 6, 9, 12, 14],
            &[0, 3, 6, 8, 11, 14],
            &[0, 2, 6, 8, 10, 14],
            &[2, 4, 6, 10, 12, 14],
            &[0, 3, 6, 8, 12, 14],
            &[0, 2, 3, 6, 8, 11, 14],
            &[0, 4, 6, 8, 10, 12, 14],
            &[0, 3, 4, 6, 10, 12],
            &[0, 2, 6, 8, 11, 14],
        ],
        &[
            &[0, 2, 3, 6, 8, 10, 11, 14],
            &[0, 1, 3, 4, 6, 8, 9, 11, 12, 14],
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 3, 4, 6, 7, 8, 10, 12, 14, 15],
            &[0, 2, 3, 5, 6, 8, 10, 11, 13, 14],
            &[0, 2, 4, 5, 6, 8, 10, 12, 13, 14],
            &[0, 3, 6, 8, 9, 10, 11, 12, 14],
        ],
    ],
    closes: [
        &[&[0, 3, 6], &[0, 6, 8], &[0, 4, 6], &[2, 6, 8]],
        &[
            &[0, 3, 6, 8],
            &[0, 2, 6, 8],
            &[0, 3, 6, 9],
            &[2, 4, 6, 8],
            &[0, 3, 4, 6, 10],
        ],
        &[
            &[0, 2, 3, 6, 8],
            &[0, 3, 6, 8, 9, 10],
            &[0, 2, 4, 6, 7, 8],
            &[0, 1, 3, 4, 6, 8],
            &[0, 2, 3, 5, 6, 8, 10],
        ],
    ],
    bass: [
        &[(0, Root), (6, Root), (12, Fifth)],
        &[(0, Root), (6, Root), (8, Root), (14, Octave)],
        &[
            (0, Root),
            (2, Octave),
            (4, Root),
            (6, Octave),
            (8, Root),
            (10, Octave),
            (12, Root),
            (14, Approach),
        ],
    ],
    comp: [
        &[(0, 3), (6, 3), (12, 3)],
        &[(2, 2), (6, 2), (10, 2), (14, 2)],
        &[(0, 2), (3, 2), (6, 2), (8, 2), (11, 2), (14, 2)],
    ],
    middle_minor: [
        (8, ""),
        (8, ""),
        (10, ""),
        (10, ""),
        (5, "m"),
        (5, "m"),
        (7, ""),
        (7, ""),
    ],
    middle_major: [(9, "m"), (9, "m"), (5, ""), (5, ""), (0, ""), (0, ""), (7, ""), (7, "")],
    grace: false,
    turns: false,
    left_out: &[Technique::Shake],
    // a kick on every beat, the hat on the off-beats, the clap on two and four once the fight is busy
    groove: Some([
        &[(0, Low, 80), (4, Low, 75), (8, Low, 80), (12, Low, 75)],
        &[
            (0, Low, 85),
            (2, Tick, 50),
            (4, Low, 80),
            (6, Tick, 50),
            (8, Low, 85),
            (10, Tick, 50),
            (12, Low, 80),
            (14, Tick, 55),
        ],
        &[
            (0, Low, 85),
            (2, Tick, 55),
            (3, Tick, 35),
            (4, Back, 80),
            (6, Tick, 55),
            (8, Low, 85),
            (10, Tick, 55),
            (11, Low, 50),
            (12, Back, 80),
            (14, Tick, 55),
            (15, Tick, 35),
        ],
    ]),
};

/// Orchestral and film: four-bar phrases, long notes and dotted rhythms that grow into runs; the bass holds, then
/// walks; chords are held, then become a dotted ostinato; turns and trills belong, a growl and a slapped string do not.
pub static ORCHESTRAL: Guide = Guide {
    name: "orchestral",
    phrase_bars: 4,
    cells: [
        &[
            &[0, 8],
            &[0, 6, 8],
            &[0, 8, 12],
            &[0, 4, 8, 12],
            &[0, 6, 8, 14],
            &[0, 8, 10, 12],
            &[0, 4, 8],
            &[0, 6, 8, 12],
        ],
        &[
            &[0, 3, 4, 8, 11, 12],
            &[0, 4, 6, 8, 12, 14],
            &[0, 2, 4, 8, 10, 12],
            &[0, 6, 8, 10, 12, 14],
            &[0, 4, 8, 10, 12, 14],
            &[0, 3, 4, 6, 8, 12],
            &[0, 2, 4, 6, 8, 12],
            &[0, 4, 6, 8, 10, 12, 14],
            &[0, 3, 4, 8, 12, 14],
        ],
        &[
            &[0, 1, 2, 3, 4, 8, 10, 12, 14],
            &[0, 2, 4, 6, 8, 9, 10, 11, 12, 14],
            &[0, 2, 3, 4, 6, 8, 10, 11, 12, 14],
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 3, 4, 6, 8, 11, 12, 13, 14, 15],
            &[0, 2, 4, 5, 6, 7, 8, 10, 12, 14],
            &[0, 1, 2, 4, 6, 8, 10, 12, 13, 14],
        ],
    ],
    closes: [
        &[&[0, 4, 8], &[0, 8], &[0, 6, 8], &[0, 4, 6]],
        &[
            &[0, 3, 4, 8],
            &[0, 2, 4, 8],
            &[0, 4, 6, 8],
            &[0, 2, 4, 6, 8],
            &[0, 3, 4, 6, 8],
        ],
        &[
            &[0, 1, 2, 3, 4, 8],
            &[0, 2, 4, 6, 8],
            &[0, 2, 3, 4, 6, 8],
            &[0, 2, 4, 5, 6, 8, 10],
            &[0, 1, 2, 4, 6, 8],
        ],
    ],
    bass: [
        &[(0, Root), (8, Root)],
        &[(0, Root), (4, Fifth), (8, Third), (12, Fifth)],
        &[(0, Root), (4, Walk), (8, Fifth), (12, Walk), (14, Approach)],
    ],
    comp: [
        &[(0, 8), (8, 6)],
        &[(0, 4), (4, 2), (6, 2), (8, 4), (12, 4)],
        &[(0, 3), (3, 1), (4, 2), (6, 2), (8, 3), (11, 1), (12, 2), (14, 2)],
    ],
    middle_minor: [
        (8, ""),
        (8, ""),
        (5, "m"),
        (5, "m"),
        (3, ""),
        (3, ""),
        (7, "7"),
        (7, "7"),
    ],
    middle_major: [
        (9, "m"),
        (9, "m"),
        (5, ""),
        (5, ""),
        (2, "m"),
        (2, "m"),
        (7, "7"),
        (7, "7"),
    ],
    grace: true,
    turns: true,
    left_out: &[Technique::Growl, Technique::Shake, Technique::Slap, Technique::Pop],
    // the low drum on one and three, then a dotted figure, then the snare's ostinato with its three strokes into the bar
    groove: Some([
        &[(0, Low, 75), (8, Low, 65)],
        &[
            (0, Low, 80),
            (6, Tick, 40),
            (8, Low, 70),
            (12, Back, 60),
            (14, Tick, 40),
        ],
        &[
            (0, Low, 85),
            (3, Tick, 40),
            (4, Back, 60),
            (6, Tick, 45),
            (8, Low, 75),
            (10, Tick, 45),
            (11, Tick, 40),
            (12, Back, 70),
            (14, Back, 50),
            (15, Back, 55),
        ],
    ]),
};

/// Folk and world: dance tunes that run in eighths with grace notes and turns; the bass plays root and fifth; chords
/// are struck on the off-beats (boom, chuck); the middle section goes to the relative chord and comes home.
pub static FOLK: Guide = Guide {
    name: "folk",
    phrase_bars: 2,
    cells: [
        &[
            &[0, 4, 8, 12],
            &[0, 4, 6, 8],
            &[0, 6, 8, 12],
            &[0, 4, 8, 10],
            &[0, 2, 4, 8],
            &[4, 6, 8, 12],
            &[0, 6, 8],
            &[0, 4, 10, 12],
        ],
        &[
            &[0, 2, 4, 6, 8, 10, 12],
            &[0, 2, 4, 6, 8, 12, 14],
            &[0, 3, 4, 6, 8, 11, 12],
            &[0, 4, 6, 8, 10, 12, 14],
            &[0, 2, 4, 8, 10, 12, 14],
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 2, 6, 8, 10, 12, 14],
            &[0, 4, 6, 8, 12, 14],
            &[0, 2, 4, 6, 10, 12],
        ],
        &[
            &[0, 2, 3, 4, 6, 8, 10, 11, 12, 14],
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 1, 2, 4, 6, 8, 9, 10, 12, 14],
            &[0, 2, 4, 5, 6, 8, 10, 12, 13, 14],
            &[0, 2, 4, 6, 7, 8, 10, 12, 14, 15],
            &[0, 2, 3, 4, 6, 7, 8, 10, 12, 14],
            &[0, 1, 2, 3, 4, 6, 8, 10, 12, 14],
        ],
    ],
    closes: [
        &[&[0, 4, 8], &[0, 4, 6], &[0, 2, 4], &[0, 6, 8]],
        &[
            &[0, 2, 4, 8],
            &[0, 2, 4, 6, 8],
            &[0, 4, 6, 8],
            &[2, 4, 6, 8],
            &[0, 2, 6, 8],
        ],
        &[
            &[0, 2, 4, 6, 8],
            &[0, 2, 3, 4, 6, 8],
            &[0, 1, 2, 4, 6, 8],
            &[0, 2, 4, 6, 7, 8],
            &[0, 2, 4, 5, 6, 8, 10],
        ],
    ],
    bass: [
        &[(0, Root), (8, Fifth)],
        &[(0, Root), (4, Fifth), (8, Root), (12, Fifth)],
        &[
            (0, Root),
            (4, Fifth),
            (8, Root),
            (10, Third),
            (12, Fifth),
            (14, Approach),
        ],
    ],
    comp: [
        &[(4, 3), (12, 3)],
        &[(2, 2), (6, 2), (10, 2), (14, 2)],
        &[(2, 2), (4, 2), (6, 2), (10, 2), (12, 2), (14, 2)],
    ],
    middle_minor: [
        (3, ""),
        (3, ""),
        (10, ""),
        (10, ""),
        (0, "m"),
        (0, "m"),
        (7, "7"),
        (7, "7"),
    ],
    middle_major: [(5, ""), (5, ""), (0, ""), (0, ""), (5, ""), (5, ""), (7, "7"), (7, "7")],
    grace: true,
    turns: true,
    left_out: &[
        Technique::Growl,
        Technique::Flutter,
        Technique::Slap,
        Technique::Pop,
        Technique::PinchHarmonic,
        Technique::Tapped,
    ],
    // the low drum on one and three, a lighter stroke on two and four, then the frame drum's running taps
    groove: Some([
        &[(0, Low, 75), (4, Back, 55), (8, Low, 70), (12, Back, 55)],
        &[
            (0, Low, 78),
            (4, Back, 60),
            (6, Tick, 40),
            (8, Low, 72),
            (12, Back, 60),
            (14, Tick, 45),
        ],
        &[
            (0, Low, 80),
            (2, Tick, 45),
            (4, Back, 65),
            (6, Tick, 45),
            (7, Tick, 35),
            (8, Low, 75),
            (10, Tick, 45),
            (12, Back, 65),
            (14, Tick, 50),
            (15, Tick, 35),
        ],
    ]),
};

/// Marching bands, and every theme without a family: tunes on the beats with dotted figures and repeated notes; an
/// oom-pah bass; chords on the after-beats; the middle section is the trio, in the key a fourth up.
pub static MARCHING: Guide = Guide {
    name: "marching",
    phrase_bars: 2,
    cells: [
        &[
            &[0, 4, 8, 12],
            &[0, 6, 8],
            &[0, 8, 12],
            &[0, 4, 8],
            &[0, 3, 4, 8],
            &[0, 6, 8, 12],
            &[0, 8, 10, 12],
            &[0, 4, 6, 8],
        ],
        &[
            &[0, 3, 4, 8, 11, 12],
            &[0, 4, 6, 8, 12, 14],
            &[0, 3, 4, 6, 8, 12],
            &[0, 2, 4, 8, 10, 12],
            &[0, 4, 6, 7, 8, 12],
            &[0, 3, 4, 8, 10, 12, 14],
            &[0, 4, 8, 10, 11, 12],
            &[0, 2, 4, 6, 8, 12],
            &[0, 3, 4, 8, 12, 14],
        ],
        &[
            &[0, 2, 3, 4, 6, 8, 10, 11, 12, 14],
            &[0, 3, 4, 6, 7, 8, 11, 12, 14, 15],
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[0, 1, 2, 3, 4, 8, 10, 12, 14],
            &[0, 2, 4, 6, 7, 8, 10, 12, 14, 15],
            &[0, 3, 4, 7, 8, 10, 11, 12, 14],
            &[0, 2, 4, 5, 6, 7, 8, 12, 14],
        ],
    ],
    closes: [
        &[&[0, 4, 8], &[0, 3, 4], &[0, 6, 8], &[0, 4, 6]],
        &[
            &[0, 3, 4, 8],
            &[0, 2, 4, 8],
            &[0, 4, 6, 8],
            &[0, 3, 4, 6, 8],
            &[0, 4, 6, 7, 8],
        ],
        &[
            &[0, 2, 3, 4, 6, 8],
            &[0, 3, 4, 6, 7, 8],
            &[0, 2, 4, 6, 8],
            &[0, 1, 2, 3, 4, 8],
            &[0, 3, 4, 7, 8, 10],
        ],
    ],
    bass: [
        &[(0, Root), (8, Fifth)],
        &[(0, Root), (4, Fifth), (8, Root), (12, Fifth)],
        &[(0, Root), (4, Fifth), (8, Root), (12, Walk), (14, Approach)],
    ],
    comp: [
        &[(4, 3), (12, 3)],
        &[(4, 2), (6, 2), (12, 2), (14, 2)],
        &[(2, 2), (4, 2), (6, 2), (10, 2), (12, 2), (14, 2)],
    ],
    middle_minor: [
        (3, ""),
        (3, ""),
        (10, "7"),
        (10, "7"),
        (3, ""),
        (8, ""),
        (7, "7"),
        (7, "7"),
    ],
    middle_major: [
        (5, ""),
        (5, ""),
        (0, ""),
        (0, ""),
        (5, ""),
        (2, "7"),
        (7, "7"),
        (7, "7"),
    ],
    grace: true,
    turns: true,
    left_out: &[
        Technique::Growl,
        Technique::Subtone,
        Technique::AirTone,
        Technique::Slap,
        Technique::Pop,
    ],
    // a street beat: the bass drum on one and three, the snare's taps and its strokes into the next bar
    groove: Some([
        &[(0, Low, 80), (4, Back, 60), (8, Low, 75), (12, Back, 60)],
        &[
            (0, Low, 80),
            (4, Back, 65),
            (6, Tick, 40),
            (7, Tick, 40),
            (8, Low, 75),
            (12, Back, 65),
            (14, Back, 50),
        ],
        &[
            (0, Low, 85),
            (3, Tick, 40),
            (4, Back, 70),
            (6, Tick, 45),
            (7, Tick, 45),
            (8, Low, 78),
            (10, Back, 50),
            (11, Tick, 40),
            (12, Back, 72),
            (13, Tick, 35),
            (14, Back, 55),
            (15, Back, 60),
        ],
    ]),
};

/// Every guide: the general one, then a family's each.
pub static ALL: [&Guide; 8] = [
    &GENERAL,
    &LATIN,
    &JAZZ,
    &ROCK,
    &ORCHESTRAL,
    &ELECTRONIC,
    &FOLK,
    &MARCHING,
];

/// The guide of the family theme `theme` belongs to.
pub fn guide_of(theme: &str) -> &'static Guide {
    guide_of_family(family::of(theme))
}

/// A family's guide.
pub fn guide_of_family(family: Family) -> &'static Guide {
    match family {
        Family::Latin => &LATIN,
        Family::Jazz => &JAZZ,
        Family::Rock => &ROCK,
        Family::Orchestral => &ORCHESTRAL,
        Family::Electronic => &ELECTRONIC,
        Family::Folk => &FOLK,
        Family::Marching => &MARCHING,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guides_are_well_formed() {
        for g in ALL {
            assert!(g.phrase_bars >= 1, "{}", g.name);
            for level in 0..3 {
                for (what, cells) in [("cells", g.cells[level]), ("closes", g.closes[level])] {
                    assert!(cells.len() >= 4, "{} {what} {level}", g.name);
                    for c in cells {
                        assert!(
                            !c.is_empty() && c.windows(2).all(|w| w[0] < w[1]),
                            "{} {what} {c:?}",
                            g.name
                        );
                        assert!(*c.last().unwrap() < 16);
                    }
                }
                // a phrase's last bar leaves a rest: nothing starts in its last beat and a half
                assert!(g.closes[level].iter().all(|c| *c.last().unwrap() <= 10), "{}", g.name);
                let bass = g.bass[level];
                assert!(bass[0] == (0, BassStep::Root) && bass.windows(2).all(|w| w[0].0 < w[1].0));
            }
            // busier by level: the mean number of notes a bar rises
            let mean = |cells: &[Cell]| cells.iter().map(|c| c.len()).sum::<usize>() as f64 / cells.len() as f64;
            assert!(mean(g.cells[0]) + 1.0 < mean(g.cells[1]) && mean(g.cells[1]) + 1.0 < mean(g.cells[2]));
            assert!(mean(g.cells[0]) <= 4.0 && mean(g.cells[2]) >= 8.0);
            assert!(g.bass[0].len() < g.bass[2].len());
            // chords: in order, none running into the next or over the bar line
            for comp in g.comp {
                assert!(!comp.is_empty(), "{}", g.name);
                assert!(comp.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0), "{}", g.name);
                assert!(comp.iter().all(|(s, len)| *len >= 1 && s + len <= 16), "{}", g.name);
            }
            assert!(g.comp[0].len() < g.comp[2].len(), "{}", g.name);
            // the middle section comes home through the dominant
            for recipe in [&g.middle_minor, &g.middle_major] {
                assert_eq!(recipe[6].0, 7, "{}", g.name);
                assert_eq!(recipe[7].0, 7, "{}", g.name);
                assert!(recipe[0].0 != 0, "{}: the middle section leaves home", g.name);
            }
            // a groove: a stroke a sixteenth at most, in order, a low stroke on one, no ghost note on a beat,
            // busier by level
            if let Some(groove) = g.groove {
                for level in groove {
                    assert!(level.windows(2).all(|w| w[0].0 < w[1].0), "{}", g.name);
                    assert!(
                        level.iter().all(|(s, _, v)| *s < 16 && (10..=100).contains(v)),
                        "{}",
                        g.name
                    );
                    assert!(level.iter().all(|(s, _, v)| *v >= 35 || s % 4 != 0), "{}", g.name);
                    assert!(matches!(level[0], (0, Beat::Low | Beat::Tick, _)), "{}", g.name);
                    // (a drum that plays only the low strokes still has two a bar)
                    assert!(level.iter().filter(|x| x.1 == Beat::Low).count() >= 2, "{}", g.name);
                }
                assert!(
                    groove[0].len() < groove[1].len() && groove[1].len() < groove[2].len(),
                    "{}",
                    g.name
                );
            }
        }
    }

    #[test]
    fn every_family_has_its_own_guide() {
        let mut names: Vec<_> = Family::ALL.iter().map(|f| guide_of_family(*f).name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 7);
        assert!(!names.contains(&"general"));
    }

    #[test]
    fn a_theme_gets_the_guide_of_its_family() {
        assert_eq!(guide_of("hot_jazz").name, "jazz");
        assert_eq!(guide_of("big_band_swing").name, "jazz");
        assert_eq!(guide_of("mambo").name, "latin");
        assert_eq!(guide_of("stadium_rock").name, "rock");
        assert_eq!(guide_of("heroic_fanfare").name, "orchestral");
        assert_eq!(guide_of("synthwave").name, "electronic");
        assert_eq!(guide_of("celtic_reel").name, "folk");
        assert_eq!(guide_of("big_top").name, "marching");
        assert_eq!(guide_of("no such theme").name, "marching");
    }

    #[test]
    fn the_jazz_tune_keeps_sixteenths_for_the_last_level() {
        let odd = |cells: &[Cell]| cells.iter().flat_map(|c| c.iter()).filter(|s| *s % 2 == 1).count();
        assert_eq!(odd(JAZZ.cells[0]) + odd(JAZZ.cells[1]), 0);
        assert!(odd(JAZZ.cells[2]) > 0);
    }
}

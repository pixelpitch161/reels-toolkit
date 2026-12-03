//! The style guides of Composer 2: what a family of themes asks of the writer. A guide holds habits, not tunes: the
//! rhythm patterns the tune may use at each level of busyness, how a phrase closes, the bass line a bass-role fighter
//! plays, the chords of the middle section, and the ornaments and techniques that belong (or do not).
//!
//! The swing is not here: it is the theme's own, the same as its band's ([`bf_sound::music::groove`]).
//!
//! A family without its own guide yet uses [`GENERAL`], so every theme works. What the band uses to kick a heavy hit
//! is, until a guide needs to name it, what the band has: its kit's kick and a choked crash, else its percussion's
//! clap, else the chord (`bf_sound::music::layers`).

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
    /// The techniques that do not belong in this style, whatever an idiom sheet offers.
    pub left_out: &'static [Technique],
}

use BassStep::{Approach, Fifth, Octave, Root, Third, Walk};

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
};

/// The guide of the family theme `theme` belongs to.
pub fn guide_of(theme: &str) -> &'static Guide {
    match family::of(theme) {
        Family::Jazz => &JAZZ,
        _ => &GENERAL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guides_are_well_formed() {
        for g in [&GENERAL, &JAZZ] {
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
        }
    }

    #[test]
    fn jazz_themes_get_the_jazz_guide_and_the_rest_the_general_one() {
        assert_eq!(guide_of("hot_jazz").name, "jazz");
        assert_eq!(guide_of("big_band_swing").name, "jazz");
        assert_eq!(guide_of("mambo").name, "general");
        assert_eq!(guide_of("big_top").name, "general");
        assert_eq!(guide_of("no such theme").name, "general");
    }

    #[test]
    fn the_jazz_tune_keeps_sixteenths_for_the_last_level() {
        let odd = |cells: &[Cell]| cells.iter().flat_map(|c| c.iter()).filter(|s| *s % 2 == 1).count();
        assert_eq!(odd(JAZZ.cells[0]) + odd(JAZZ.cells[1]), 0);
        assert!(odd(JAZZ.cells[2]) > 0);
    }
}

//! The every-arena check (2026-12-10): every fighter's effects must read in every arena, the original, the twelve
//! venues, the Main Event's moods and any arena added later. GLASS SHATTER's floor of glass was lost on the new
//! arenas' floors (designed on the original's violet canvas, its light washed out on the bright floors and its
//! glaze never showed); this check is how such a loss is found before it ships.
//!
//! A moment of a fight is drawn in every arena twice: as it is, and with one fighter's own effects left out
//! ([`bf_picture::ring::Picture::mute_effects`]). The pixels that differ are that fighter's effects as the viewer
//! sees them. An arena where far fewer pixels differ than in the original arena is one where the effects do not
//! read: they vanish into a dark floor, wash out on a bright one, or are not drawn at all.
//!
//! `ballfight arenas` draws the sheets and prints the table for a fight file or the whole roster; the tests in
//! `tests/every_arena.rs` hold a few known moments to it on every arena in [`arenas`].

use std::sync::Arc;

use bf_core::fightfile::{FightFile, VENUE_MOODS, VENUES, venue_moods};
use bf_core::recording::Recording;
use bf_picture::Rgb8;

use crate::error::ContentError;

/// A pixel is one of the effects' when one of its channels moved at least this much.
pub const SEEN_STEP: u8 = 24;
/// A moment is measured only when its effects change at least this many pixels in the original arena (smaller
/// changes are a spark or two, not an effect to read).
pub const MIN_SEEN: usize = 400;
/// An arena fails a moment when its effects change fewer pixels than this share of the original arena's (they
/// vanish into the floor: a glaze or a mark of light that the floor swallows)...
pub const MIN_SHARE: f64 = 0.5;
/// ...or show with less than this share of the original arena's strength (they wash out: light on a bright floor).
pub const MIN_STRENGTH: f64 = 0.5;
/// Under this share of the original's pixels or strength an arena passes but is marked weaker: the effects read,
/// with less contrast (a cream paper on a pale floor), and the sheet is worth a look.
pub const WEAK: f64 = 0.7;

/// An arena as a fight file names it: `(venue, venue_mood)`.
pub type Arena = (&'static str, &'static str);

/// Every arena the check draws: the original first, then each venue, then each other mood of the arenas that
/// have some (a mood changes the canvas). Made from the fight file's own lists, so a new arena is checked as soon
/// as a fight file can name it.
pub fn arenas() -> Vec<Arena> {
    let mut out: Vec<Arena> = VENUES.iter().map(|v| (*v, VENUE_MOODS[0])).collect();
    for v in VENUES {
        out.extend(venue_moods(v).iter().skip(1).map(|m| (v, *m)));
    }
    out
}

/// The short name of an arena for a sheet or a table: its word, with the mood after a slash.
pub fn arena_name(a: Arena) -> String {
    if a.1 == VENUE_MOODS[0] {
        a.0.to_string()
    } else {
        format!("{}/{}", a.0, a.1)
    }
}

/// How many pixels differ by at least [`SEEN_STEP`] in a channel between `on` and `off`.
pub fn effect_pixels(on: &Rgb8, off: &Rgb8) -> usize {
    on.data
        .as_chunks::<3>()
        .0
        .iter()
        .zip(off.data.as_chunks::<3>().0)
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) >= SEEN_STEP))
        .count()
}

/// How strongly the effects show: the sum over every pixel of how far its most-moved channel moved between `on`
/// and `off` (0 to 255), so a change of colour counts as well as one of brightness. A white line on a white floor
/// moves little; on a dark one it moves a lot; a gold ring on a white floor still moves its blue.
pub fn effect_strength(on: &Rgb8, off: &Rgb8) -> f64 {
    on.data
        .as_chunks::<3>()
        .0
        .iter()
        .zip(off.data.as_chunks::<3>().0)
        .map(|(a, b)| {
            a.iter()
                .zip(b.iter())
                .map(|(x, y)| x.abs_diff(*y))
                .max()
                .map_or(0.0, f64::from)
        })
        .sum()
}

/// One arena's frames of the moments: each frame as drawn, and with fighter `k`'s effects left out.
pub struct ArenaFrames {
    pub arena: Arena,
    pub on: Vec<Rgb8>,
    pub off: Vec<Rgb8>,
}

impl ArenaFrames {
    /// The effects' pixels on each frame.
    pub fn seen(&self) -> Vec<usize> {
        self.on
            .iter()
            .zip(&self.off)
            .map(|(a, b)| effect_pixels(a, b))
            .collect()
    }

    /// The effects' strength on each frame.
    pub fn strength(&self) -> Vec<f64> {
        self.on
            .iter()
            .zip(&self.off)
            .map(|(a, b)| effect_strength(a, b))
            .collect()
    }
}

/// The fight file `ff` drawn in arena `a`.
pub fn in_arena(ff: &FightFile, a: Arena) -> FightFile {
    let mut out = ff.clone();
    out.picture.venue = a.0.to_string();
    out.picture.venue_mood = a.1.to_string();
    out
}

/// Draws `frames` of the fight `rec` of `ff` in arena `a`, with and without fighter `k`'s effects.
///
/// # Errors
/// What [`crate::build_picture`] refuses.
pub fn draw_arena(
    rec: &Arc<Recording>,
    ff: &FightFile,
    k: usize,
    frames: &[usize],
    a: Arena,
) -> Result<ArenaFrames, ContentError> {
    let ff = in_arena(ff, a);
    let on_pic = crate::build_picture(Arc::clone(rec), &ff)?;
    let mut off_pic = crate::build_picture(Arc::clone(rec), &ff)?;
    off_pic.mute_effects(k);
    Ok(ArenaFrames {
        arena: a,
        on: frames.iter().map(|&f| on_pic.frame(f)).collect(),
        off: frames.iter().map(|&f| off_pic.frame(f)).collect(),
    })
}

/// [`draw_arena`] for every one of [`arenas`], on up to `workers` threads, in [`arenas`]' order.
///
/// # Errors
/// The first arena [`crate::build_picture`] refuses.
pub fn draw_all(
    rec: &Arc<Recording>,
    ff: &FightFile,
    k: usize,
    frames: &[usize],
    workers: usize,
) -> Result<Vec<ArenaFrames>, ContentError> {
    let all = arenas();
    let workers = workers.clamp(1, all.len());
    let mut out: Vec<Option<Result<ArenaFrames, ContentError>>> = (0..all.len()).map(|_| None).collect();
    std::thread::scope(|s| {
        let chunks: Vec<_> = out.chunks_mut(all.len().div_ceil(workers)).collect();
        let mut start = 0;
        for chunk in chunks {
            let first = start;
            start += chunk.len();
            let all = &all;
            s.spawn(move || {
                for (j, slot) in chunk.iter_mut().enumerate() {
                    *slot = Some(draw_arena(rec, ff, k, frames, all[first + j]));
                }
            });
        }
    });
    out.into_iter().map(|r| r.expect("every arena drawn")).collect()
}

/// A moment's verdict in one arena.
#[derive(Clone, Debug, PartialEq)]
pub struct Share {
    pub arena: Arena,
    /// The effects' pixels here.
    pub seen: usize,
    /// The effects' pixels in the original arena.
    pub seen_original: usize,
    /// How strongly the effects show here ([`effect_strength`]).
    pub strength: f64,
    /// How strongly they show in the original arena.
    pub strength_original: f64,
}

impl Share {
    /// This arena's pixels as a share of the original arena's.
    pub fn share(&self) -> f64 {
        self.seen as f64 / self.seen_original.max(1) as f64
    }

    /// This arena's strength as a share of the original arena's.
    pub fn strength_share(&self) -> f64 {
        self.strength / self.strength_original.max(1.0)
    }

    /// Whether the moment is measured here ([`MIN_SEEN`]) and its effects lost too much of their pixels
    /// ([`MIN_SHARE`]) or of their strength ([`MIN_STRENGTH`]).
    pub fn fails(&self) -> bool {
        self.seen_original >= MIN_SEEN && (self.share() < MIN_SHARE || self.strength_share() < MIN_STRENGTH)
    }

    /// Whether the moment passes here, measured, with less than [`WEAK`] of the original's pixels or strength.
    pub fn weak(&self) -> bool {
        self.seen_original >= MIN_SEEN && !self.fails() && (self.share() < WEAK || self.strength_share() < WEAK)
    }
}

/// Each frame's verdict in each arena (frames outer, arenas inner, the original first): the arenas' frames as
/// [`draw_all`] gives them.
pub fn shares(drawn: &[ArenaFrames]) -> Vec<Vec<Share>> {
    let seen: Vec<Vec<usize>> = drawn.iter().map(ArenaFrames::seen).collect();
    let strength: Vec<Vec<f64>> = drawn.iter().map(ArenaFrames::strength).collect();
    let n = seen.first().map_or(0, Vec::len);
    (0..n)
        .map(|f| {
            drawn
                .iter()
                .enumerate()
                .map(|(i, d)| Share {
                    arena: d.arena,
                    seen: seen[i][f],
                    seen_original: seen[0][f],
                    strength: strength[i][f],
                    strength_original: strength[0][f],
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_arena_and_mood_is_checked_once_the_original_first() {
        let a = arenas();
        assert_eq!(a[0], ("original", "purple"));
        for v in VENUES {
            assert!(a.iter().any(|x| x.0 == v), "{v} is not checked");
        }
        for v in ["main_event", "remaster"] {
            for m in venue_moods(v) {
                assert!(a.contains(&(v, *m)), "{v} in {m} is not checked");
            }
        }
        assert_eq!(a.len(), VENUES.len() + 2 * 5);
    }

    #[test]
    fn a_pixel_counts_when_a_channel_moves_far_enough() {
        let mut a = Rgb8::new(2, 1, 3);
        let b = a.clone();
        a.data[0] = SEEN_STEP;
        a.data[5] = SEEN_STEP - 1;
        assert_eq!(effect_pixels(&a, &b), 1);
    }

    #[test]
    fn strength_counts_a_change_of_colour_by_its_most_moved_channel() {
        let mut a = Rgb8::new(2, 1, 3);
        // a gold mark on a white floor: little change of brightness, a large one of blue
        a.data[..3].copy_from_slice(&[255, 255, 255]);
        let mut c = a.clone();
        c.data[..3].copy_from_slice(&[255, 220, 80]);
        assert_eq!(effect_strength(&c, &a), 175.0);
        assert_eq!(effect_strength(&a, &a.clone()), 0.0);
    }
}

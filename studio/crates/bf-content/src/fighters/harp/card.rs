//! HARP's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Harp's (its second form, the harp seal,
//! `docs/studio/2026-12-23-harp-rework-design.md`), the one a new fight gets. The rest is #35's: its colour, its tags.

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts.
const TAGS: [&str; 2] = ["#harp", "#harpist"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Glissando",
    text: "A harp seal carries the harp on its nose, and the ball must never fall. It slides in on its belly, tosses \
           its ball up, slaps the enemy with its tail and catches the ball again. Every hit earns it a fish, and every \
           fish makes it rounder: from four on, the enemy comes back off the ropes for a second slap.",
    abilities: [
        "Harp Seal: it bends into a harp with strings from nose to tail, scoops the enemy into them and shoots it into \
         the corner post, twice; the third time it is busy eating a fish",
        "Sealed: the ring folds up into an envelope with the enemy inside, the seal lands on it as the wax seal, and the \
         letter is sent off and comes back",
        "Orca-stra: a fin circles the seal, so it pays with all its fish, and an orca comes up through the ice with the \
         enemy on its nose, below 250 HP",
    ],
    colour: "Pearl gold",
    usually_plays: "Melody",
    music_title: "Harp, the circus waltz",
    music_text: "Every slide is a sweep up its strings, every catch a harmonic, tink, on the next strong note of Over the \
                 Waves. The fatter the seal, the fuller the harp under it.",
    can_play_bass: false,
    // The harp emoji (U+1FA89) is too new for most fonts: the musical notes.
    emoji: "\u{1F3B6}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

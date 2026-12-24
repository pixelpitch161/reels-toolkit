//! DRUMS's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Drums' (their second form, `docs/studio/2026-12-23-drums-rework-design.md`), the one a new fight
//! gets. The rest is from #28's README and `audio.py` and its roster entry.

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts.
const TAGS: [&str; 2] = ["#drums", "#drummer"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Two cymbals",
    text: "The kit is run by a wind-up toy: a monkey with a cymbal in each hand, a drum for a hat and a key in its \
           back. It counts the beat on its hat, walks up and claps the enemy flat, and every fight it is wound up \
           tighter, so it claps more often. Wound too far, it falls over and kicks at the air.",
    abilities: [
        "Head Empty: it beats the enemy down between its cymbals until the instrument falls out of its ball, and takes its place in there",
        "Hat Trick: its hat is swapped for the ring, the floor is a drum skin, and two sticks as big as trees play it",
        "Round of Applause: it runs down, and the whole crowd claps it up again, until something far bigger claps too, \
         below 250 HP",
    ],
    colour: "Orange",
    usually_plays: "The beat",
    music_title: "Drums, the wind-up kit",
    music_text: "The toy taps the beat on its own hat, its cymbals crash when they close on the enemy, and its three \
                 specials are drum breaks: a solo, a roll with four giant strokes, and a crowd that claps in time.",
    can_play_bass: false,
    emoji: "\u{1F941}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

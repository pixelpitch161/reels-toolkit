//! ACCORDION's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Accordion's (its second form, it hugs its enemy into an accordion
//! and then plays him, `docs/studio/2026-12-23-accordion-rework-design.md`), the one a new fight gets. The colour
//! (magenta) is #30's.

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts.
const TAGS: [&str; 2] = ["#accordion", "#squeezebox"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "The Hug",
    text: "It only wants to hug you. It opens its arms, runs at you and claps its two big flat hands together, and you \
           come out folded into pleats. Every hug folds you smaller and you spring back further; after the third it \
           sticks its keys and its buttons on your two ends and plays you.",
    abilities: [
        "Paper Dolls: it claps you flat, pulls you out into a row of paper dolls that all dance, and packs up everyone \
         but you",
        "Downstairs: one push and you go down the stairs end over end like a toy spring; then the stairs turn out to \
         be an escalator",
        "The Big Squeeze: it takes the video itself by its two edges and plays it like an accordion with you inside, \
         below 250 HP",
    ],
    colour: "Magenta",
    usually_plays: "Chords",
    music_title: "Accordion, the hug",
    music_text: "It breathes in when it opens its arms and claps out a chord, tighter and lower with every fold. When \
                 it has you between its hands it plays a tune on you, and the push of its bellows is the push you see.",
    can_play_bass: false,
    emoji: "\u{1FA97}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

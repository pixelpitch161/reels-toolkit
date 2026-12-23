//! BARITONE HORN's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities
//! are the reworked Baritone Horn's (its second form, `docs/studio/2026-12-23-baritone-horn-rework-design.md`), the one a
//! new fight gets; the rest is as it was written for its first form.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "The cape",
    text: "A bullfighter who never lifts a finger, and it is the enemy that wears the horns. It shakes its cape, the \
           enemy gallops into it and crashes into the ropes all by itself, right on the note the horn left out. Every \
           clean pass is ruder than the one before, until the twelfth, when the enemy tosses it into the air.",
    abilities: [
        "Point taken: a fence stands behind the cape; the enemy's horns stick in it, and it takes off with a plank",
        "Love at first sight: a real bull climbs into the ring, falls in love with the enemy, and sits on it",
        "The rose: it pulls the ring's canvas out from under the enemy and folds it into a giant rose, below 250 HP",
    ],
    colour: "Band-jacket wine",
    usually_plays: "Harmony",
    music_title: "Baritone horn, the toreador",
    music_text: "It plays the bullfighter's song from Carmen and stops one note short; the enemy's crash is that note.",
    can_play_bass: false,
    // There is no baritone horn emoji: the trumpet, its brass cousin.
    emoji: "\u{1F3BA}",
    tags: &["#bandkids", "#brass", "#brassband", "#baritonehorn"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

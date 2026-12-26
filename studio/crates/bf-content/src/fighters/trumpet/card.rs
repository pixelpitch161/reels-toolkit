//! TRUMPET's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities are the
//! reworked Trumpet's (its second form, `docs/studio/2026-12-23-trumpet-rework-design.md`), the one a new fight gets.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Red carpet",
    text: "A herald that gives its enemy the royal treatment, and every honor flattens it. It bows, kicks a rolled-up \
           carpet at the enemy, walks up on it and punches with three white gloves, and the third one is the big one. It \
           also pulls the carpet away, or rolls the enemy up in it.",
    abilities: [
        "Knighty knight: the enemy kneels on a cushion. A tap on one side with a giant sword, a tap on the other, and \
         then the flat of the blade",
        "Guard of honor: six guards hold up their trumpets, and the enemy is hauled down the avenue. The herald comes \
         after it on top of a giant carpet, and one guard is always late",
        "If the crown fits: a red carpet covers the whole ring and a crown falls out of the lights, four times too big. \
         Two giant gloves hammer it down until it fits, once, below 250 HP",
    ],
    colour: "Yellow",
    usually_plays: "Melody",
    music_title: "Trumpet, the royal fanfare",
    music_text: "It plays one old royal fanfare for the whole fight, a bite at a time, and only goes on when its big \
                 glove has landed. The last three notes are kept for the crown.",
    can_play_bass: false,
    emoji: "\u{1F3BA}",
    tags: &["#bandkids", "#marchingband"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

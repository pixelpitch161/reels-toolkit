//! MARIMBA's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon, its abilities and its music are the reworked Marimba's (its second form,
//! `docs/studio/2026-12-23-marimba-rework-design.md`), the one a new fight gets: a piñata party.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "No peeking",
    text: "It is at a piñata party, blindfolded, and sure that the enemy is the piñata. Every bar it spins round, pokes \
           about for the enemy, winds up and whacks. Every whack that lands makes a paper cone pop out of the enemy. After \
           five of them the next whack bursts it, and the mallet gets bigger.",
    abilities: [
        "Your turn: the enemy gets the blindfold and the mallet. It is spun round, and then it hits a corner post and its \
         own head",
        "Grandma's turn: the enemy hangs on a rope and the Marimba swings and misses. Then Grandma takes the mallet, waits, \
         and does not miss",
        "Everybody's turn: an enormous piñata comes down, breaks and buries the enemy in sweets, and forty children run in \
         to get them, once, below 250 HP",
    ],
    colour: "Jacaranda",
    usually_plays: "Melody",
    music_title: "Marimba, the last note",
    music_text: "It plays the Mexican hat dance, and the last note is always missing. That note is the enemy, so one hears \
                 it only when the whack lands. The children bring La Cucaracha.",
    can_play_bass: false,
    // The piñata: what it takes the enemy for.
    emoji: "\u{1FA85}",
    tags: &["#marimba", "#percussion", "#pinata"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! CONTRABASS CLARINET's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities
//! are the reworked Contrabass Clarinet's (its second form, the tugboat,
//! `docs/studio/2026-12-23-contrabass-clarinet-rework-design.md`), the one a new fight gets; its colour is abyss teal.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Tug life",
    text: "The lowest horn in the roster lives on the smallest boat: a stubborn little tug with a tyre on its bow. It toots \
           which way it is coming, shoves the enemy until its rope runs out, and lets them fly into the ropes. Its tow \
           rope runs into a bank of fog, and every shove that lands hauls something in there a step closer.",
    abilities: [
        "Oh Buoy: down the rope comes a jolly buoy, which is a mine; whoever touches it fourth goes up with it",
        "Ship Ahoy: the lights in the fog blink, and a kraken has the enemy, until the tug sounds its horn",
        "Bigger Boat: the lights were only the bridge; the ship comes down the whole ring, below 250 HP",
    ],
    colour: "Abyss teal",
    usually_plays: "Bass",
    music_title: "Contrabass clarinet, the tugboat",
    music_text: "What shall we do with the drunken sailor, from the bottom of the sea: every shove that lands moves the \
                 song on a line, every miss repeats it, and up she rises belongs to the ship.",
    can_play_bass: true,
    // There is no clarinet emoji: the note, as for the other clarinets.
    emoji: "\u{1F3B5}",
    tags: &["#contrabassclarinet", "#woodwinds"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

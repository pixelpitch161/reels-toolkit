//! BASS TRUMPET's card: what the Match-up corner card and the Music screen say about it. Written for the Studio
//! (the brainstorm of Dec 10, 2026; the owner's picks CH13E, VK1E, SL2E and AV1E, all in ember).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Hammer throw",
    text: "A trumpet an octave down, made famous by Wagner, who gave it the sword motif in the Ring. A red-hot \
           blade spins round it on a chain, faster with each note of the motif, and at full speed it lets the \
           chain run and throws the blade straight at the enemy, then reels it back in. A blade that meets the \
           enemy bounces off and spins the other way.",
    abilities: [
        "Valkyrie ride: four burning riders gallop across the ring one after another, every lane aimed through \
         the enemy, and each one tramples whoever is still in its way",
        "Shield charge: four shields whirl up round it as it backs away, lock in front, and it charges once from \
         rope to rope, its biggest hit",
        "Splitting the anvil: an anvil drops in front of it and one blow of the blade splits it, sending three \
         cracks of fire across the floor that burst under the enemy, below 250 HP",
    ],
    colour: "Ember red",
    usually_plays: "Melody",
    music_title: "Bass trumpet, the sword motif",
    music_text: "A trumpet's bright edge an octave down, on a trombone's length of tube: the sword motif's three \
                 rising notes, played straight and heroic.",
    can_play_bass: true,
    emoji: "\u{1F3BA}",
    tags: &["#basstrumpet", "#trumpet", "#wagner"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

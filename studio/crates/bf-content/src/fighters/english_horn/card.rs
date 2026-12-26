//! ENGLISH HORN's card: what the Match-up corner card and the Music screen say about it. Written for the Studio
//! (design `docs/superpowers/specs/2026-12-03-english-horn-fighter-design.md`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "The swan",
    text: "A white swan swims beside it. Every two beats black water runs out across the floor toward the enemy and \
           the swan glides down it to strike with its neck. The water slows whatever stands in it, and every strike \
           that lands lets the swan glide further.",
    abilities: [
        "River of Tuonela: a river opens across the ring through the enemy and its current carries it to the ropes",
        "Still water: a pool spreads under the enemy and its own reflection bursts up out of it",
        "Two rubber stamps, NOT ENGLISH and NOT A HORN, and a giant pear bell, when it has had enough below 250 HP",
    ],
    colour: "Dusk mauve",
    usually_plays: "Melody",
    music_title: "English horn, the swan's song",
    music_text: "The alto oboe sings the long, sad solo line, a fifth under the oboe and veiled by its pear-shaped \
                 bell: the voice of the swan of Tuonela, and of Going Home.",
    can_play_bass: false,
    // There is no English horn emoji: the swan.
    emoji: "\u{1F9A2}",
    tags: &["#bandkids", "#woodwinds", "#doublereed", "#englishhorn", "#coranglais"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! ELECTRIC's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Electric's (its second form, the one who never looks back,
//! `docs/studio/2026-12-23-electric-rework-design.md`), the one a new fight gets. The colour and the tags are the kit
//! module's (`kit/fighters/electric.py`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Wait for it",
    text: "It catches lightning with its headstock, plants the bolt in the enemy and strolls off without looking back. \
           The fuse burns, everything goes quiet, and the thunder comes on the beat. It gets impatient: the waits grow \
           shorter and the blasts wider. Once in a while a bolt is a dud, and it goes back to knock on it.",
    abilities: [
        "Distortion: a giant fuzz pedal comes down on the enemy, one stomp, and the enemy is a cube that has to be \
         tipped across the ring edge by edge",
        "Tapping: it stands up on two legs of lightning, walks over the ring with them, fences the enemy in and sits \
         down on it",
        "Guitar Smash: the lights go out, it breaks the ring in two with its own guitar, and the six strings pull the \
         halves shut again on the enemy, below 250 HP",
    ],
    colour: "Neon green",
    usually_plays: "Riffs",
    music_title: "Electric, wait for it",
    music_text: "While a fuse burns it chugs with the palm on the strings, shorter and shorter; then half a beat of \
                 nothing at all, and the thunder is a power chord. Whoever is under its fuzz pedal sounds square.",
    can_play_bass: false,
    emoji: "\u{26A1}",
    tags: &["#electric", "#riff", "#bandkids"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

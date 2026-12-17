//! VOICE's card (a developer fighter while it is on the try-out workbench: the app never shows it, but a fight
//! file's tools may ask).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Karaoke",
    text: "The oldest instrument of all: two small folds in the throat, a couple of centimetres long, buzzing \
           hundreds of times a second, shaped into words by the mouth. Karaoke, \"empty orchestra\", was born in \
           Kobe in 1971. Its lyrics lie on the floor; every word it lands on lights up and burns.",
    abilities: ["Karaoke", "Big finish", "Encore"],
    colour: "Rose",
    usually_plays: "Melody",
    music_title: "Voice, la la la",
    music_text: "A syllable on every word it lands on, the last word of the line held.",
    can_play_bass: false,
    emoji: "\u{1F3A4}",
    tags: &["#dev"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

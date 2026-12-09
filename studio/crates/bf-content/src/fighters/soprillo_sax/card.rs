//! SOPRILLO SAX's card (a developer fighter while it is on the try-out workbench: the app never shows it, but a
//! fight file's tools may ask).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Earworm",
    text: "The smallest saxophone there is: 33 centimetres with its mouthpiece, an octave above the soprano, its \
           top octave key on the mouthpiece itself. Its move set is being tried out, so what it does depends on the \
           fight's try-out codes.",
    abilities: ["Your Own Size", "Octave Leap", "33 Centimetres"],
    colour: "Canary yellow",
    usually_plays: "Melody",
    music_title: "Soprillo sax, the top line",
    music_text: "Quick bright notes above everyone, an octave over the soprano.",
    can_play_bass: false,
    emoji: "\u{1F3B7}",
    tags: &["#dev"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

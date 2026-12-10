//! BASS TRUMPET's card (a developer fighter while it is on the try-out workbench: the app never shows it, but a
//! fight file's tools may ask).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Chain blade",
    text: "A trumpet an octave down, first made in Germany in the 1820s and made famous by Wagner, who gave it the \
           sword motif in the Ring. Usually played by trombonists. A blade hangs from its bell on a chain and \
           whirls round it without ever stopping.",
    abilities: ["Sword motif", "Chain blade", "Reel in"],
    colour: "Brass",
    usually_plays: "Melody",
    music_title: "Bass trumpet, the sword motif",
    music_text: "Three rising notes a bar, each paying out more chain.",
    can_play_bass: true,
    emoji: "\u{1F3BA}",
    tags: &["#dev"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! SUB-CONTRABASS SAX's card (a developer fighter while it is on the try-out workbench: the app never shows it,
//! but a fight file's tools may ask).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "26 Hertz",
    text: "The biggest saxophone one person can play: 2.74 metres of tube, on paper since 1846 and first built in \
           2010. Its move set is being tried out, so what it does depends on the fight's try-out codes.",
    abilities: ["Octave Down", "World Record", "164 Years"],
    colour: "Pitch black",
    usually_plays: "Bass",
    music_title: "Sub-contrabass sax, the bourdon",
    music_text: "Notes an octave under the bass sax, felt more than heard.",
    can_play_bass: true,
    emoji: "\u{1F3B7}",
    tags: &["#dev"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

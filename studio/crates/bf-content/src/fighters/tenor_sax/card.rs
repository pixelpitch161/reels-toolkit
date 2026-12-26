//! TENOR SAX's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Tenor's (its second form, THE GOOSE,
//! `docs/studio/2026-12-23-tenor-sax-rework-design.md`), the one a new fight gets. The rest comes from the colour table of
//! `docs/ballfight/RULES.md` (burnt orange) and its kit config (role `melody`; the tags of its captions).

use crate::cards::FighterCard;

/// Its card. (No text names the instrument by its second word alone: the fight file retires that word, and the test
/// below reads every text word by word.)
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Finders Keepers",
    text: "There is a goose in the horn, and it steals the screen. What it loses falls to the floor as a number; it picks \
           that up, stares, and hits you with it for exactly what it says. Every third thing it takes is a letter of \
           your name. When two small numbers lie close it hits with both together.",
    abilities: [
        "My Kids!: goslings follow the enemy in a line; the goose counts them, spreads its wings and charges through \
         the ring",
        "Do Not Feed: a slice of bread lands on the enemy's head, the whole flock looks at it, and then they all come",
        "Mine Now: it unscrews the enemy's health bar, hits them with it, and keeps half for the rest of the fight, \
         below 250 HP",
    ],
    colour: "Burnt orange",
    usually_plays: "Melody",
    music_title: "Tenor, the goose",
    music_text: "A husky low line that shuffles as it walks. It honks on the very frame of a blow, lower the heavier the \
                 thing it swings, and every letter it steals is one more line of an old song about a grey goose.",
    can_play_bass: false,
    emoji: "\u{1FABF}",
    tags: &["#tenorsax", "#jazz", "#goose"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

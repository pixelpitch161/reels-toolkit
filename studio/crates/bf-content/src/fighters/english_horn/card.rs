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

#[cfg(test)]
mod tests {
    use super::*;

    /// The card is there, every text says something, in the interface's style (sentence case, no shouting, no
    /// retired name), with a line for each of its three abilities.
    #[test]
    fn the_card_is_written() {
        let c = card().expect("ENGLISH HORN's card");
        let texts = [
            c.weapon,
            c.text,
            c.abilities[0],
            c.abilities[1],
            c.abilities[2],
            c.colour,
            c.usually_plays,
            c.music_title,
            c.music_text,
        ];
        for text in texts {
            assert!(!text.trim().is_empty());
            assert!(
                text.starts_with(|ch: char| ch.is_uppercase()),
                "{text:?} starts in lower case"
            );
            assert_ne!(text, text.to_uppercase(), "{text:?} shouts");
            for retired in bf_core::fightfile::RETIRED {
                assert!(!text.to_uppercase().contains(retired), "{text:?}");
            }
        }
        assert!(c.abilities[2].ends_with("below 250 HP"));
        assert!(!c.can_play_bass && !c.emoji.is_empty());
        assert!(c.tags.iter().all(|t| t.starts_with('#') && *t == t.to_lowercase()));
        // the dispatch finds it
        assert_eq!(crate::fighters::card("ENGLISH HORN"), Some(c));
    }
}

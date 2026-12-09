//! SOPRILLO SAX's card: what the Match-up corner card and the Music screen say about it. Written for the Studio
//! (design `docs/studio/2026-12-09-soprillo-sax-design.md`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Run rings",
    text: "The smallest horn of its family runs laps round its enemy, and the line it draws is a fence: when the \
           ring closes it snaps shut on whoever is inside. Between laps it steps in and out on the beat, and every \
           four beats it blinks straight through the enemy, cutting it on the way. Knock it into a rope and the \
           rope fires it right back. It is so small that every hit on it counts double.",
    abilities: [
        "Your own size: the enemy is shrunk to the Soprillo's size for eight beats, and hits like its size for \
         as long",
        "Small world: the ropes close in to a small ring for eight beats, the ropes are live, and the Soprillo \
         circles inside them, clipping the enemy on every lap",
        "33 centimetres: it shrinks to a speck and bounces off the ropes dozens of times, marking the enemy on \
         every pass, then every mark goes off at once, below 250 HP",
    ],
    colour: "Canary yellow",
    usually_plays: "Melody",
    music_title: "Soprillo sax, the top line",
    music_text: "An octave over the soprano sax on a horn 33 centimetres long, its top octave key in the \
                 mouthpiece: quick bright skips and runs above everyone, thin and piercing.",
    can_play_bass: false,
    emoji: "\u{1F3B7}",
    tags: &["#soprillo", "#saxophone", "#smallestsax"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The card is there, every fight text says something, in the interface's style (sentence case, no shouting,
    /// no retired name), with a line for each of its three abilities.
    #[test]
    fn the_card_is_written() {
        let c = card().expect("SOPRILLO SAX's card");
        let texts = [
            c.weapon,
            c.text,
            c.abilities[0],
            c.abilities[1],
            c.abilities[2],
            c.colour,
            c.usually_plays,
        ];
        for text in texts {
            assert!(!text.trim().is_empty());
            assert!(
                text.starts_with(|ch: char| ch.is_uppercase() || ch.is_ascii_digit()),
                "{text:?} starts in lower case"
            );
            assert_ne!(text, text.to_uppercase(), "{text:?} shouts");
            for retired in bf_core::fightfile::RETIRED {
                assert!(!text.to_uppercase().contains(retired), "{text:?}");
            }
        }
        // it was a rework fighter from the start: its HP is out of 1000
        assert!(c.abilities[2].ends_with("below 250 HP"));
        assert!(!c.can_play_bass && !c.emoji.is_empty());
        assert!(c.tags.iter().all(|t| t.starts_with('#') && *t == t.to_lowercase()));
        // the dispatch finds it
        assert_eq!(crate::fighters::card("SOPRILLO SAX"), Some(c));
    }
}

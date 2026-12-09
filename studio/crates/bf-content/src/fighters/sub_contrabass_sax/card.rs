//! SUB-CONTRABASS SAX's card: what the Match-up corner card and the Music screen say about it. Written for the
//! Studio (design `docs/studio/2026-12-09-sub-contrabass-sax-design.md`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "26 hertz",
    text: "The lowest horn of its family walks in giant steps, one a beat, and every footfall stomps whoever stands \
           beside it. Every fourth beat its bell locks on and four waves roll out of it in a cone; on an enemy that \
           has come close, the whole horn stands up and falls on it instead. After each of its notes the ropes hum \
           and bite whoever leans on them.",
    abilities: [
        "13 metres: the whole floor shakes for six beats and hurts everywhere but in the calm patch round it",
        "World record: for eight beats it is record size, strides straight at the enemy and every footfall is a \
         big stomp",
        "164 years: a lane follows the enemy while the years count up from 1846, then the whole horn is built down \
         it at once, below 250 HP",
    ],
    colour: "Pitch black",
    usually_plays: "Bass",
    music_title: "Sub-contrabass sax, the floor",
    music_text: "An octave under the bass sax, down to a 26 hertz A flat whose wave is 13 metres long: slow single \
                 notes that are felt as much as heard, a buzz of breath and reed with the tune far above it.",
    can_play_bass: true,
    emoji: "\u{1F3B7}",
    tags: &["#subcontrabasssax", "#saxophone", "#lowestnote"],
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
        let c = card().expect("SUB-CONTRABASS SAX's card");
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
        assert!(c.can_play_bass && !c.emoji.is_empty());
        assert!(c.tags.iter().all(|t| t.starts_with('#') && *t == t.to_lowercase()));
        // the dispatch finds it
        assert_eq!(crate::fighters::card("SUB-CONTRABASS SAX"), Some(c));
    }
}

//! BASS TRUMPET's card: what the Match-up corner card and the Music screen say about it. Written for the Studio
//! (the brainstorm of Dec 10, 2026; the owner's picks CH13E, VK1E, SL2E and AV1E, all in ember).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Hammer throw",
    text: "A trumpet an octave down, made famous by Wagner, who gave it the sword motif in the Ring. A red-hot \
           blade spins round it on a chain, faster with each note of the motif, and at full speed it lets the \
           chain run and throws the blade straight at the enemy, then reels it back in. A blade that meets the \
           enemy bounces off and spins the other way.",
    abilities: [
        "Valkyrie ride: four burning riders gallop across the ring one after another, every lane aimed through \
         the enemy, and each one tramples whoever is still in its way",
        "Shield charge: four shields whirl up round it as it backs away, lock in front, and it charges once from \
         rope to rope, its biggest hit",
        "Splitting the anvil: an anvil drops in front of it and one blow of the blade splits it, sending three \
         cracks of fire across the floor that burst under the enemy, below 250 HP",
    ],
    colour: "Ember red",
    usually_plays: "Melody",
    music_title: "Bass trumpet, the sword motif",
    music_text: "A trumpet's bright edge an octave down, on a trombone's length of tube: the sword motif's three \
                 rising notes, played straight and heroic.",
    can_play_bass: true,
    emoji: "\u{1F3BA}",
    tags: &["#basstrumpet", "#trumpet", "#wagner"],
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
        let c = card().expect("BASS TRUMPET's card");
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
        assert_eq!(crate::fighters::card("BASS TRUMPET"), Some(c));
    }
}

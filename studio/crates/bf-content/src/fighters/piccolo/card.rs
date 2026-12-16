//! PICCOLO's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Piccolo's (its second form,
//! `docs/studio/2026-12-10-piccolo-rework-design.md`), the one a new fight gets: the bank shot, birdsong, the echo
//! canon and the shattered floor.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Bank shot",
    text: "It never fires straight at the enemy. For a beat it stands and lines up a shot off one of the ropes, the \
           line drawn on the floor, then one razor-thin high note banks off that rope, pierces the enemy and throws \
           them into the ropes. Between shots it keeps its distance and looks for the next angle.",
    abilities: [
        "Birdsong: six small birds of light circle the enemy for 6 beats, and every half beat one of them dives",
        "Echo canon: it plays four notes, one a beat, each a ring across the floor that every rope sends back",
        "The shattered floor: three blows crack the floor like glass, light burns through the cracks, then it all \
         breaks and stuns the enemy, below 250 HP",
    ],
    colour: "Lemon",
    usually_plays: "Melody",
    music_title: "Piccolo, the sharpshooter",
    music_text: "The highest voice in the band: a trill while it lines up a shot, one long top note as it flies, \
                 every bounce a quick tick up the scale, and a hit that rings out over the line.",
    can_play_bass: false,
    // There is no piccolo emoji: the flute's.
    emoji: "\u{1FA88}",
    tags: &["#piccolo", "#woodwinds", "#marchingband"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_is_written() {
        let c = card().expect("PICCOLO's card");
        for text in [
            c.weapon,
            c.text,
            c.abilities[0],
            c.abilities[1],
            c.abilities[2],
            c.colour,
            c.usually_plays,
        ] {
            assert!(!text.trim().is_empty());
            assert!(text.starts_with(|ch: char| ch.is_uppercase()), "{text:?}");
            assert_ne!(text, text.to_uppercase(), "{text:?} shouts");
            for retired in bf_core::fightfile::RETIRED {
                assert!(!text.to_uppercase().contains(retired), "{text:?}");
            }
        }
        // the reworked Piccolo's (its second form): the bank shot and what its three moves do now
        assert_eq!(c.weapon, "Bank shot");
        assert!(c.abilities[0].starts_with("Birdsong: ") && c.abilities[0].contains("six small birds"));
        assert!(c.abilities[1].starts_with("Echo canon: ") && c.abilities[1].contains("four notes"));
        assert!(c.abilities[2].starts_with("The shattered floor: ") && c.abilities[2].ends_with("below 250 HP"));
        assert!(c.tags.iter().all(|t| t.starts_with('#') && *t == t.to_lowercase()));
        assert_eq!(crate::fighters::card("PICCOLO"), Some(c));
    }
}

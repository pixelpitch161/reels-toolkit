//! BASS SAX's card: what the Match-up corner card and the Music screen say about it. (No checked text names the
//! instrument by its second word, alone or inside "saxophone": the fight file retires that word.)

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Pad bumpers",
    text: "The biggest horn of its family has key pads the size of saucers, and here they are pinball bumpers. \
           It tosses them onto the floor ahead of it, and an enemy that touches one is popped away, often into \
           the next. Every pop in a chain hits harder, and a good chain earns it another bumper.",
    abilities: [
        "Flippers: two key levers at the enemy's corner flip on every beat and bat it back into the bumpers",
        "Multiball: three pearl buttons shoot out, bounce round the ring and speed up off every bumper",
        "Tilt: the whole floor tips and the enemy slides down a lane of bumpers into the ropes, below 250 HP",
    ],
    colour: "Navy blue",
    usually_plays: "Bass",
    music_title: "Bass sax, the pinball machine",
    music_text: "It honks the bass line of a 1920s dance band, two bouncing beats to the bar. Every bumper pop is a \
                 slap-tongue note that climbs as the chain grows, the flippers clack, the pearls ring off the \
                 bumpers, and Tilt is one long growl sliding down to a slam.",
    can_play_bass: true,
    emoji: "\u{1F3B7}",
    tags: &["#basssax", "#saxophone", "#pinball"],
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
        let c = card().expect("BASS SAX's card");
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
        assert!(c.abilities[2].ends_with("below 250 HP"));
        assert!(c.tags.iter().all(|t| t.starts_with('#') && *t == t.to_lowercase()));
        assert_eq!(crate::fighters::card("BASS SAX"), Some(c));
    }
}

//! VIBRAPHONE's card: what the Match-up corner card and the Music screen say about it. From its design
//! (`docs/studio/2026-12-22-vibraphone-design.md`): THE SANDMAN, the calmest thing in the ring.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Sleepwalk",
    text: "The calmest thing in the ring. It rolls a road of bars out under its enemy and flicks a nightcap onto its \
           head: fast asleep, the enemy hops up the road, its own feet playing the tune, to where the mallet waits. \
           The smack is the last note. Hurt the Vibraphone three times on the way and the sleeper wakes.",
    abilities: [
        "Counting sheep: the yarn balls at the ropes grow legs and jump on the enemy's head, one a beat, each making \
         it slower; one of them is a wolf, and it fetches",
        "Vibe check: the floor becomes a metal plate, a bow draws sand on it into figures, and whoever is not on a \
         line when the plate heaves is thrown up; three strokes, then the sand writes how it went",
        "Sweet dreams: the enemy dreams that it is the mallet and plays a tune everybody knows on five huge bars, \
         with its head, below 250 HP",
    ],
    colour: "Rose gold",
    usually_plays: "Melody",
    music_title: "Vibraphone, the slow waves",
    music_text: "Metal bars over tubes with a little motor-driven disc in each, so every note comes and goes in slow \
                 waves and rings on as long as the pedal is down. Soft yarn mallets, a bow for the long notes, and \
                 the last note of the tune kept back for the blow.",
    can_play_bass: false,
    // There is no vibraphone emoji: it puts its enemies to sleep.
    emoji: "\u{1F4A4}",
    tags: &["#vibraphone", "#vibes", "#percussion"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! PIANO's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Piano's (its second form, `docs/studio/2026-12-23-piano-rework-design.md`),
//! the one a new fight gets.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Wrong note",
    text: "A grand piano that cannot finish F\u{fc}r Elise, because the last key is wired to dynamite. Its feet run along \
           its own keys on the ropes, and every key fires a felt hammer straight across the ring. Then its foot hangs \
           over the red key, it does not dare, and it stamps the wrong one, right in front of the enemy.",
    abilities: [
        "Chopsticks: two giant chopsticks play the waltz of that name: they grip the enemy and dunk it, it slips out, \
         they peck at it, and at last they clap",
        "Inside Job: it grows into a whole grand piano, its keylid snaps up the enemy, and it plays it from the inside: \
         every note is a bump in the lid",
        "Right Note: below 250 HP it finally plays the last key, with the enemy on it, and the row flies up and comes \
         down one key at a time",
    ],
    colour: "Blue",
    usually_plays: "Melody",
    music_title: "Piano, F\u{fc}r Elise",
    music_text: "Every key it lands on is a note of F\u{fc}r Elise, on the beat, and every hammer that hits is felt on \
                 strings. The song waits for one note, the whole fight long.",
    can_play_bass: false,
    emoji: "\u{1F3B9}",
    tags: &["#piano", "#pianist"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! ACOUSTIC's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked ACOUSTIC's (its second form, WHERE'S MY PICK?,
//! `docs/studio/2026-12-23-acoustic-rework-design.md`), the one a new fight gets. The rest comes from the kit
//! module's docstring (`kit/fighters/acoustic.py`), the roster entry and `docs/ballfight/RULES.md`'s colour table.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Smash hit",
    text: "It has lost its pick, and it takes it out on guitars. It brings one down over the enemy's head, strums it \
           while the enemy wears it, grabs the neck and slings them into the ropes. Every guitar has another price tag \
           and another way to break, something falls out of every one, and it is never the pick.",
    abilities: [
        "Just tuning: a peg goes into the glass and the string tunes the enemy up, down and just right, then one more \
         turn, and it snaps",
        "Press F: a giant hand holds the enemy down on the fretboard, but the first finger of an F chord never sits \
         right, until it does",
        "Lost pick: it sits in a giant guitar's hole and shakes the thing for its pick, hundreds of others pour out, and \
         then it looks behind itself, below 250 HP",
    ],
    colour: "Wood tan",
    usually_plays: "Chords",
    music_title: "Acoustic, where's my pick?",
    music_text: "It plays with its bare thumb, soft and round, and knocks on the wood where a chord is too hard. The moment \
                 it has its pick again it is all six strings, bright and hard by the bridge.",
    can_play_bass: false,
    emoji: "\u{1F3B8}",
    tags: &["#acoustic", "#guitarpick", "#bandkids"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

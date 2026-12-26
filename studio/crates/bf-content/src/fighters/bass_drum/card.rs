//! BASS DRUM's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Bass Drum's (its second form,
//! `docs/studio/2026-12-23-bass-drum-rework-design.md`), the one a new fight gets. The rest comes from the kit module's
//! docstring (`kit/fighters/bass_drum.py`), the roster entry and `docs/ballfight/RULES.md`'s colour table.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "The kick",
    text: "In a drum kit the bass drum is called the kick, so here it kicks, and the enemy is the ball. Two touches, \
           the foot down, and a shot at one of two goals: the net holds the enemy, the post sends it back for a \
           volley. Every goal counts, and the crowd claps the score.",
    abilities: [
        "Foul Play: the enemy brushes it, and it rolls over the canvas crying fountains; the referee shows the enemy a card as \
         big as a door, and a second yellow is a red",
        "Drum Head: it chips the enemy up high, jumps after it and heads it against the glass of your screen",
        "Sudden Death: a penalty on fresh grass with a golden boot, through the goal, out of the arena and into the O \
         of the word GOOOAL, below 250 HP",
    ],
    colour: "Gunmetal",
    usually_plays: "The beat",
    music_title: "Bass drum, the kick",
    music_text: "It is the band's bass drum, and its fight is a groove: tip-tap, the foot, the kick. Every goal it \
                 scores gives it a deeper drum, and the crowd claps the score.",
    can_play_bass: false,
    emoji: "\u{1F941}",
    tags: &["#bassdrum", "#drumline", "#bandkids"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

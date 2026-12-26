//! GLOCKENSPIEL's card: what the Match-up corner card and the Music screen say about it. Written for the Studio (the design of
//! Dec 22, 2026).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Ricochet",
    text: "Glocken are bells and Spiel is play: a row of steel bars that differ only in how long they are, played with \
           hard mallets and heard over a whole orchestra. Its ball is the head of a mallet. Steel bars tip up on the \
           floor and it flies off one after another, dead straight, a ting on every beat, and into the enemy on the \
           downbeat. Bars it struck ring on and sting anyone who touches them.",
    abilities: [
        "Magic bells: as in Mozart's Magic Flute, whoever hears them has to dance: two red shoes clamp under the \
         enemy, dance it step by step up onto the ropes and off them, and then come back to kick it",
        "Joust: the two knights of Munich's town-hall Glockenspiel: both ride at each other on painted horses, and on \
         the second pass its lance bends, shatters and throws the enemy off its horse, as it has every day since 1908",
        "Ring the bell: the strongman's tower: it hammers the enemy up past eight bars to one note short of the gold \
         bell, then one tiny tap brings the bell down on its head and both all the way to the floor, below 250 HP",
    ],
    colour: "Bavarian blue",
    usually_plays: "Melody",
    music_title: "Glockenspiel",
    music_text: "Built from how a steel bar rings: a note as clear as glass with a spark on top that dies at once, struck \
                 with brass, plastic or rubber, damped by hand or left to ring; every ting of its ricochet is a note of \
                 the tune.",
    can_play_bass: false,
    emoji: "\u{1F514}",
    tags: &["#glockenspiel", "#percussion", "#bells"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

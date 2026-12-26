//! CONTRABASS's card: what the Match-up corner card and the Music screen say about it. From the kit module's
//! docstring (`kit/fighters/contrabass.py`), the roster entry, its kit config (`ballfight_cello_vs_contrabass`:
//! the bass) and `docs/ballfight/RULES.md`'s colour table.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Walking bass",
    text: "It never glides: it takes one heavy step toward the enemy on every beat. While it steps nothing knocks it \
           back or holds it, and every footfall sends a small quake across the floor. Every quake that lands makes \
           the next one reach further.",
    abilities: [
        "A sharp slap that knocks the enemy away and breaks a grab; it waits until the enemy is close",
        "Twice as fast for 8 beats: it walks on the eighths",
        "A stampede for 6 beats: it charges the enemy, tramples it and shakes the floor, below 250 HP",
    ],
    colour: "Steel blue",
    usually_plays: "Bass",
    music_title: "Contrabass, the walker",
    music_text: "Its footfalls are the walking bass line, plucked on the beat, with slaps and a bowed elephant tune.",
    can_play_bass: true,
    // There is no double bass emoji: the violin, as for the other strings.
    emoji: "\u{1F3BB}",
    tags: &["#doublebass", "#walkingbass", "#jazz"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

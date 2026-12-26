//! EUPHONIUM's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities
//! are the reworked Euphonium's (its second form, `docs/studio/2026-12-09-euphonium-rework-design.md`), the one a
//! new fight gets; the rest is from `kit/fighters/euphonium.py`'s docstring, the series colour table (amber) and
//! its role in its kit config (the warm tenor melody of #38).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Bell mortar",
    text: "A parade gunner: it marches the ropes from corner to corner, a step on every beat. Every two beats the \
           upright bell lobs one big shell whose landing mark creeps after the enemy and locks half a beat before \
           it lands, even right beside itself. Every landing leaves a pool of molten brass that slows the enemy for \
           six beats.",
    abilities: [
        "Marching orders: a marching band crosses the ring in 4 beats and tramples the enemy; one lane stays open",
        "It lobs a bomb over its own head and swaps places with the enemy just before it lands; a solid hit on it \
         calls the swap off",
        "The big one: a giant shell whose mark follows the enemy, then locks a beat before it lands, below 250 HP",
    ],
    colour: "Amber",
    usually_plays: "Melody",
    music_title: "Euphonium, the artillery",
    music_text: "The warm tenor melody: every salvo plays its line's note on the beat, a landing a fat chord tone.",
    can_play_bass: false,
    // There is no euphonium emoji: the trumpet, its brass cousin.
    emoji: "\u{1F3BA}",
    tags: &["#bandkids", "#brass", "#euphonium"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

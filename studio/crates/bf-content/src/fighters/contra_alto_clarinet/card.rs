//! CONTRA-ALTO CLARINET's card: what the Match-up corner card and the Music screen say about it. From its design
//! (`docs/studio/2026-12-22-contra-alto-clarinet-design.md`): THE PAPERCLIP, the office worker nobody knows by name.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "See attached",
    text: "Players really call the metal one the paperclip: over two metres of silver tube folded up like one. It \
           flicks paperclips along the floor; each one that bites hangs on the last, so the enemy drags a rattling \
           chain. With three on, it jumps on the chain's end and sits there. The enemy runs on until the chain is \
           tight, and is yanked off its feet, over its head, and slammed down.",
    abilities: [
        "Take a number: a rubber stamp bigger than a ball hangs over the enemy and prints No. 1, No. 3 and DENIED; \
         whoever it lands on is hammered flat, and its next attack is refused",
        "Pulled into a meeting: a box of paperclips tips over the enemy, then a giant red magnet snatches it across \
         the ring by its own clips, and drags the Contra-alto Clarinet in after it",
        "No paperclips: the floor turns into paper and feeds the enemy into a shredder; it comes out in strips, the \
         Contra-alto Clarinet jams the machine, and it coughs the strips back up, below 250 HP",
    ],
    colour: "Pink slip",
    usually_plays: "Bass",
    music_title: "Contra-alto clarinet, the paperclip",
    music_text: "The low clarinet nobody can name: deep and woody with a bright metal edge, every note popped off \
                 with a slap of the tongue, and the odd overtones of its closed tube stacked up clip by clip.",
    can_play_bass: true,
    // the real nickname of its folded metal form
    emoji: "\u{1F4CE}",
    tags: &["#contraaltoclarinet", "#lowclarinet", "#woodwinds"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

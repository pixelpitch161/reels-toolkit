//! BASS CLARINET's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Bass Clarinet's (its second form,
//! `docs/studio/2026-12-23-bass-clarinet-rework-design.md`), the one a new fight gets: the prima ballerina. The rest
//! comes from `docs/ballfight/RULES.md`'s colour table (slate blue) and its roles in its kit configs (a counter-line an
//! octave over the bari's bass in #40, the growling bass line in #55: it can play the bass).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "One pointe shoe, size 60",
    text: "The prima ballerina. It goes up on its floor peg, turns once, and the shoe is in the enemy's face. Then it \
           holds the pose, so the enemy comes back off the ropes into the same shoe. Every hit gives its tutu one more \
           layer. When it misses, it gets dizzy, or does the splits as if that had been the plan.",
    abilities: [
        "It leaps into the enemy's arms and gets the perfect lift, for three beats. The next time it does the lifting",
        "A nutcracker as big as a house gets the enemy between its teeth, and the ballerina jumps on the lever",
        "It is the star on a Christmas tree, wraps the enemy round it and lets the tree fall over, below 250 HP",
    ],
    colour: "Slate blue",
    usually_plays: "Counter-line",
    music_title: "Bass clarinet, the ballerina",
    music_text: "On its toe it plays a tune after the Sugar Plum Fairy's, high and small, a bar for each attack. Then \
                 four notes run down, and the shoe is its lowest one. When it misses, that note is missing too. The \
                 last note of the bar is the enemy's, on the held shoe.",
    can_play_bass: true,
    // There is no clarinet emoji: the note, as for the CLARINET.
    emoji: "\u{1F3B5}",
    tags: &["#bandkids", "#woodwinds"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

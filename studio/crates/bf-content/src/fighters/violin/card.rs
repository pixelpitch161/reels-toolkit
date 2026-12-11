//! VIOLIN's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Violin's (its second form,
//! `docs/studio/2026-12-09-violin-rework-design.md`), the one a new fight gets: the ring is the violin, the
//! slingshot, the tremolo storm and all four strings. The rest comes from the colour table (violet) and its episodes
//! (#28 `ballfight_drums_vs_violin`, #42 `ballfight_viola_vs_violin`: the violin plays the melody).

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts.
const TAGS: [&str; 2] = ["#violin", "#strings"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "The ring's ropes",
    text: "The ropes are its strings. It runs round the edge to the rope behind it, bows a stretch for a beat and a \
           quarter, and the note peels off as a wave across the ring that throws whoever it meets into the far rope. \
           The wave only covers the stretch it bowed, and its lane shows while the stroke is drawn.",
    abilities: [
        "Pizzicato: it runs back into a rope, and the rope fires it at the enemy like a slingshot",
        "Tremolo: three seconds of sawing on one stretch of rope, a stream of ripples that follows the enemy",
        "Screech: one lap of the ring on the bow, then all four ropes sound and close on the middle, below 250 HP",
    ],
    colour: "Violet",
    usually_plays: "Melody",
    music_title: "Violin, the ring is the violin",
    music_text: "Every stroke on the rope is a bowed note with a fifth; a creak and a twang for the slingshot, a real \
                 tremolo, and the four open strings for the screech.",
    can_play_bass: false,
    emoji: "\u{1F3BB}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

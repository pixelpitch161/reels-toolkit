//! CONTRABASSOON's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities are the
//! reworked Contrabassoon's (its second form, the plumber, `docs/studio/2026-12-23-contrabassoon-rework-design.md`), the one a
//! new fight gets; its colour is oxblood.

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts.
const TAGS: [&str; 2] = ["#contrabassoon", "#doublereed"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Lefty loosey",
    text: "Five and a half metres of plumbing, and the worst plumber in the world. It takes the enemy for a rusty nut: a \
           giant wrench closes on them, two turns, and off they come with the main under them. Every job leaves a leak \
           that goes on spitting at the enemy, and hardly any job goes as planned. FIXED.",
    abilities: [
        "Fishbowl: it hangs a tap over them and fills their glass, fish and all, then knocks it off with the wrench",
        "There's your problem: the enemy goes through every bend of a huge pipe, gets stuck, and is shot across the ring",
        "Royal Flush: it pulls the chain that says DO NOT PULL, and the whole ring is a toilet, below 250 HP",
    ],
    colour: "Oxblood",
    usually_plays: "Bass",
    music_title: "Contrabassoon, the worst plumber",
    music_text: "The Blue Danube, an octave lower than anybody asked for: a clank, two creaks and a bang are its first four \
                 notes, and every leak in the ring answers with one of the high ones.",
    can_play_bass: true,
    // There is no bassoon emoji: the double reeds' caption uses the flute.
    emoji: "\u{1FA88}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! HORN's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked French Horn's (its second form,
//! `docs/studio/2026-12-09-horn-rework-design.md`), the one a new fight gets: the flamethrower, the backdraft, the
//! rocket rip and FLASHOVER. The rest comes from the docstring of `kit/fighters/horn.py`, the colour table of
//! `docs/ballfight/RULES.md` (copper) and its kit config `ballfight_trombone_vs_horn` (role `melody`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Flamethrower",
    text: "The bell breathes fire for three beats, then takes a beat of breath. It stands off at the length of its \
           flame and walks the jet onto the enemy, who keeps burning for a beat after. The bell turns slowly while it \
           burns, so the way out is round the side of the jet.",
    abilities: [
        "Backdraft: the hand shuts the bell for 2 beats, then a wide cone of fire throws the enemy into the ropes",
        "Rocket rip: three dashes from rope to rope, each lane shown first, leaving a trail of fire",
        "Flashover: the floor burns from the ropes inward until only a small circle in the middle is safe, below 250 \
         HP",
    ],
    colour: "Copper",
    usually_plays: "Melody",
    music_title: "French horn, the flamethrower",
    music_text: "A round, mellow call on every beat, each echo quieter and darker, a hunting call in fifths.",
    can_play_bass: false,
    // No horn of its own among the emoji: the postal horn is the nearest.
    emoji: "\u{1F4EF}",
    tags: &["#bandkids", "#marchingband"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

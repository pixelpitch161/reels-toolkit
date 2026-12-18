//! BARITONE HORN's card: what the Match-up corner card and the Music screen say about it. Written for the Studio
//! (design `docs/superpowers/specs/2026-12-02-baritone-horn-fighter-design.md`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Triad",
    text: "Every bar its three silver valve caps pop off one beat at a time and land round the enemy: root, third, \
           fifth. On beat four the chord sounds and the triangle between the caps hits whatever is inside. Every \
           chord that lands makes the next triangle wider.",
    abilities: [
        "Inversion: the caps land at once, fire through the middle one by one, and the flipped triangle rings",
        "Suspension: strings from the caps hold the enemy still for two beats, then the chord resolves",
        "A rope of notes, one for every hit it has taken, when its name is got wrong below 250 HP",
    ],
    colour: "Band-jacket wine",
    usually_plays: "Harmony",
    music_title: "Baritone horn, the inner voice",
    music_text: "It fills in the chord: each cap that lands plays its note of the harmony, root, third, fifth, and \
                 beat four is the whole chord.",
    can_play_bass: false,
    // There is no baritone horn emoji: the trumpet, its brass cousin.
    emoji: "\u{1F3BA}",
    tags: &["#bandkids", "#brass", "#brassband", "#baritonehorn"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

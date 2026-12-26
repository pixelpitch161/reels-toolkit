//! BASS OBOE's card: what the Match-up corner card and the Music screen say about it. Written for the Studio (design
//! `docs/superpowers/specs/2026-12-22-bass-oboe-fighter-design.md`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Closing time",
    text: "An oboe twice the size and an octave down, best known for its solo in Holst's Saturn, the Bringer of Old \
           Age. So the enemy grows old as it loses, beard and all. The instrument comes apart into two clock hands \
           that snap shut round the enemy, ten past ten, five past eleven, twelve, and squeeze it out into the ropes.",
    abilities: [
        "The works: the floor opens on the clock's own gears and the enemy is fed between them, beard first, a tooth \
         at a time, until they jam and one last heave pops it out the other side",
        "Happy returns: a birthday cake heaves up under the enemy with a candle for every ten years of its age, and \
         one big breath puts them out, until they all relight at once and blow it into the ropes",
        "The last grain: the ring turns into an hourglass with the enemy stuck in its neck, and one last grain of sand \
         brings the whole thing down on it, below 250 HP",
    ],
    colour: "Midnight blue",
    usually_plays: "Melody",
    music_title: "Bass oboe, Saturn's voice",
    music_text: "The oboe's voice an octave down, darker and rounder through its bulb-shaped bell, in long, sighing \
                 lines over a ticking clock. As the hands close on the enemy its two notes close with them, from a \
                 fifth to a semitone, and the hour strikes on one.",
    can_play_bass: false,
    // There is no oboe emoji: twelve o'clock.
    emoji: "\u{1F55B}",
    tags: &["#bassoboe", "#doublereed", "#woodwinds", "#holst"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

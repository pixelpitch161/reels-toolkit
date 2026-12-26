//! BASS RECORDER's card: what the Match-up corner card and the Music screen say about it (written for the Studio; the design of Dec 22, 2026).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Playback",
    text: "Yes, that recorder. To record once meant to learn a tune by heart, and this one still does: it tapes everything the \
           enemy does and plays it back at it. The enemy's own path lies on the floor as a ribbon of tape; a double of it, wound \
           out of tape, runs up the ribbon behind it and slams it on the last note of Hot Cross Buns, the only song it knows.",
    abilities: [
        "Stuck on repeat: two pearwood reels rise out of the floor and the ring becomes a tape deck; the same hit lands six \
         times on the same spot, once a beat, then the loop snaps and all six knocks go off at once",
        "Bad edit: giant scissors cut the ring and the enemy in two; the halves hop about out of step and bump into each other \
         until splicing tape slaps them together again, crooked, and the enemy skips for a bar",
        "Greatest hits: its reel jams, tape bursts out and wraps the enemy up, a giant pencil winds it in, and the three biggest \
         hits of the whole fight land again, number three, number two, number one, below 250 HP",
    ],
    colour: "Display aqua",
    usually_plays: "Melody",
    music_title: "Bass recorder, F3 up",
    music_text: "A wooden whistle a metre long, built from how one works: breath through a narrow slot onto an edge that never \
                 moves, so every note starts with a soft chiff and blowing harder only makes it sharper. Warm, breathy, calm.",
    can_play_bass: false,
    emoji: "\u{1F4FC}",
    tags: &["#bassrecorder", "#recorder", "#hotcrossbuns"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

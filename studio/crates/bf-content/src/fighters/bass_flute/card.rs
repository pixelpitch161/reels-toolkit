//! BASS FLUTE's card: what the Match-up corner card and the Music screen say about it. Written for the Studio
//! (`docs/studio/2026-12-22-bass-flute-design.md`).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Umbrella",
    text: "Nearly a metre and a half of flute, its head bent back in a J so that you can reach the mouth hole. Turn it \
           over and it is an umbrella. It catches the enemy with the J, drags it close and opens the umbrella in its \
           face. Every pop turns three panels of the canopy red; with all eight red, the next one is the big pop, \
           which throws the enemy right across the ring. Between pops the open canopy is a shield in front of it.",
    abilities: [
        "Just you: it breathes out a small cloud that follows the enemy and rains on nobody else. Then it kindly lends \
         the enemy its umbrella, takes it back, and the cloud wrings itself out in one splash",
        "Up and away: a gust lifts them both, the enemy hanging from the J. Out over the edge of the video they go, back \
         in from the other side, and the umbrella flips inside out: they fall, the enemy underneath",
        "One drop: one drop of water dares to touch it, below 250 HP. It taps the floor and eight umbrellas come down as \
         a wall, sweep the enemy from rope to rope, close round it, and all open at once",
    ],
    colour: "Rain cobalt",
    usually_plays: "Melody",
    music_title: "Bass flute, a quiet spy",
    music_text: "An octave below the flute, all velvet and breath, close to the microphone: slow creeping tunes low down, \
                 and the noises only a big flute makes, its keys slapped shut like rain and its tongue popping like a \
                 cork.",
    can_play_bass: false,
    emoji: "\u{2602}\u{FE0F}",
    tags: &["#bassflute", "#flute", "#umbrella"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

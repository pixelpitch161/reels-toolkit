//! CIMBASSO's card: what the Match-up corner card and the Music screen say about it. Written for the Studio (the
//! brainstorm of Dec 22, 2026).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "House down",
    text: "A trombone's big low brother on valves, with its bell pointing straight ahead: Verdi and Puccini wrote for \
           it, and it is the BRAAAM of film trailers. It has played in front of painted scenery all its life, so \
           scenery is what it throws. It drives a painted house front at the enemy, blows, and the whole front falls \
           flat on it; stand where the open window lands and it misses. Every hit makes the next house taller.",
    abilities: [
        "Mind the glass: two workmen carry a big pane of glass behind the enemy, and the enemy goes through it; the \
         ropes throw it back through a bigger one",
        "Wrong door: five coloured doors, one for each valve; it knocks the enemy into one and the enemy flies out of \
         another, three times, until a door falls on it",
        "Full house: a whole theatre goes up behind the ropes and comes down over the ring, and only the ball in the \
         one open window is left standing, below 250 HP",
    ],
    colour: "Limelight",
    usually_plays: "Bass line",
    music_title: "Cimbasso, a contrabass trombone on valves",
    music_text: "Built from how the horn works: a trombone's long narrow tube and small bell on a tuba's mouthpiece, \
                 so it is dark, focused and sharp-edged, with stabs, long leaps, growls, half-valve smears and the \
                 pedal note swelled into a blast.",
    can_play_bass: true,
    emoji: "\u{1F3DA}",
    tags: &["#cimbasso", "#lowbrass", "#opera"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

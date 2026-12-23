//! UKULELE's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities are the
//! reworked Ukulele's (its second form, `docs/studio/2026-12-23-ukulele-surf-design.md`), the one a new fight gets.

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts.
const TAGS: [&str; 3] = ["#ukulele", "#uke", "#surfing"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Surf's up",
    text: "It stands on a surfboard, and there is a wave every bar. They come in threes: on the small one it bonks the \
           enemy with the board's nose, on the next it jumps and comes down like an axe, and the big one picks the enemy \
           up and throws it over the falls. A heavy hit knocks it off its board.",
    abilities: [
        "Facepalm: a palm tree grows out of the ring, bends back notch by notch and lets go. Then the coconuts come down, \
         one for the enemy and one for the Ukulele",
        "Floor is lava: the enemy hops from rock to rock while they sink. The surfboard burns, so the Ukulele surfs the \
         enemy instead, until a wave puts it all out",
        "Hang ten: the crowd turns into a giant wave, and the whole ring is the surfboard. The enemy goes over the nose, \
         and the wave closes on it, once, below 250 HP",
    ],
    colour: "Pink",
    usually_plays: "Chords",
    music_title: "Ukulele, the surf strum",
    music_text: "It strums what the water does. The bigger the wave, the lower the note, and the longer the silence before \
                 it breaks. In Hang ten it plays a line of Aloha 'Oe, first softly, then like a surf band.",
    can_play_bass: false,
    emoji: "\u{1F3C4}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! FLUGELHORN's card: what the Match-up corner card and the Music screen say about it. About its second form, the moth
//! (`docs/studio/2026-12-23-flugelhorn-rework-design.md`), which is who a new fight gets.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Lamp",
    text: "The softest horn of the brass is a moth, and the enemy is its lamp. A click, the enemy lights up, and three \
           beats later there is a head against the glass. The brighter the lamp, the more it loves it: the white one it \
           hugs until it bursts. Then it is dark, and nobody sees the moth on the floor.",
    abilities: [
        "Loose Thread: the enemy gets a Christmas jumper, and the moth pulls the whole of it off by one thread",
        "Glow Up: it spins the enemy into a cocoon; out comes a butterfly, and both of them see a very nice violet light",
        "Big Lamp: it flies up to the moon, and its shadow, as big as the ring, claps its wings on the enemy, below 250 HP",
    ],
    colour: "Sage",
    usually_plays: "Melody",
    music_title: "Flugelhorn, the moth",
    music_text: "Pop Goes the Weasel on the darkest, roundest horn of the brass, a line of it to every lamp. It leaves the \
                 last note of the line out: that one is its head on the enemy's glass. And the pop is the pop.",
    can_play_bass: false,
    // No flugelhorn emoji: the trumpet, its nearest relative.
    emoji: "\u{1F3BA}",
    tags: &["#flugelhorn", "#jazz", "#moth"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

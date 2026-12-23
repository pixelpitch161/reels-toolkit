//! TIMPANI's card: what the Match-up corner card and the Music screen say about it.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Abduction",
    text: "A flying saucer that came for a cow, and you got in the way. The saucer is a kettledrum: its two mallets beat \
           a roll and the roll is the light that lifts you, a little higher each time, until it lets go. Then it hits \
           you with itself, swings you into the ropes or drops the cow on you. Whoever keeps running in zigzags gets \
           out of the light.",
    abilities: [
        "Holy cow: the enemy goes up into the hatch, then the cow does too, and what falls out is one cow with the \
         enemy inside; its own bell scares it, it bolts into the ropes and bursts at the seams",
        "Crop circle: wheat grows over the floor and the saucer mows a picture into it with the enemy for a pencil: \
         a smiley with a grin that ends in the ropes, or a landing pad, and then it lands",
        "Mothership: it calls its mother, a drum as wide as the ring; the enemy is bounced on her skin by two giant \
         mallets, goes through it, is pulled out and dropped, below 250 HP",
    ],
    colour: "Silver",
    usually_plays: "Roots and fifths",
    music_title: "Timpani, the flying saucer",
    music_text: "Copper kettles under a skin that a pedal tightens, so every drum is a note: the drop is the chord's \
                 root, the ram its fifth, and the light a soft roll that slides from one to the other. A cow's moo lies \
                 right in the middle of the drums' range, so she sings along.",
    can_play_bass: true,
    // There is no kettledrum emoji, and this one came from further away.
    emoji: "\u{1F6F8}",
    tags: &["#timpani", "#percussion", "#orchestra"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

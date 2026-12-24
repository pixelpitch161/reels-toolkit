//! OPHICLEIDE's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities are the
//! reworked Ophicleide's (its second form, `docs/studio/2026-12-23-ophicleide-rework-design.md`), the one a new fight gets.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Whiplash",
    text: "Ophicleide is Greek for serpent with keys, and here is the most famous snake in the world: a brass one, with \
           keys for spots and the ball for a rattle. It bites, a hump runs down its body, every key claps, and the \
           enemy is cracked into the ropes like a whip. Then it looks at you as if nothing had happened.",
    abilities: [
        "Forbidden fruit: an apple tree grows in the ring, somebody bites, and the thundercloud always blames the enemy",
        "Snake: the ring is the old phone game's board, and the snake eats its way round it until the enemy is the last \
         free square",
        "Bad hair day: Medusa rises behind the ring with this snake for a hair, and the enemy turns to stone, below 250 HP",
    ],
    colour: "Tarnished brass",
    usually_plays: "Bass",
    music_title: "Ophicleide, the most famous snake",
    music_text: "It plays the bass with a woolly, slightly veiled brass tone, the low horn of the orchestra before the \
                 tuba took its chair. Berlioz gave it the old Dies irae chant, and that is its tune here: a rattle and a \
                 hiss, four notes and a crack.",
    can_play_bass: true,
    emoji: "\u{1F40D}",
    tags: &["#ophicleide", "#brass", "#serpent"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

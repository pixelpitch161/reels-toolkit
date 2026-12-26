//! CELLO's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Cello's (its second form,
//! `docs/studio/2026-12-23-cello-rework-design.md`), the one a new fight gets: William Tell with a cello bow. The rest
//! comes from the kit module's docstring (`kit/fighters/cello.py`) and `docs/ballfight/RULES.md`'s colour table.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Cello bow and one arrow",
    text: "William Tell. The enemy has an apple on its head and the cello aims at the apple. It hits the enemy, every \
           time. The long note is the bow being drawn; when it stops, the shot comes. It owns one arrow, so it has to \
           go and pull it out again. The fruit gets bigger with every second shot. It does not help.",
    abilities: [
        "A heart on the arrow: the enemy falls in love with a corner post, which slaps it, bumps it and lets it fly past",
        "The whole crowd bows. The enemy does not, so a bow as wide as the ring teaches it, one to three strokes",
        "One last try at an apple nobody could miss, and it hits. Then it takes the other arrow, below 250 HP",
    ],
    colour: "Rust",
    usually_plays: "Melody",
    music_title: "Cello, the archer",
    music_text: "It sings the tune with long bowed notes and draws its bow on one low note that stops dead before the \
                 shot. Rossini's overture for five cellos comes in pieces, and the famous gallop only once it hits.",
    can_play_bass: false,
    emoji: "\u{1F3BB}",
    tags: &["#cello", "#strings", "#orchestra"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

//! OPHICLEIDE's card: what the Match-up corner card and the Music screen say about it.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Keyed serpent",
    text: "Ophicleide is Greek for serpent with keys, and it replaced the serpent, a black wooden horn shaped like \
           a snake. Here the ball is the snake's head and a brass body follows the exact path it took, laid across \
           its enemy's way. On every beat the key cups along the body clap shut, and the nearest one snaps out on \
           its lever to bite an enemy close by. Each bite makes the body longer.",
    abilities: [
        "Shed skin: it leaves its whole body behind as a pale husk whose keys keep biting, and grows a new one",
        "Constrict: it catches the enemy, winds its body round it in a loop and squeezes on every beat",
        "The serpent: a giant black wooden serpent winds in from the ropes and rams the enemy, below 250 HP",
    ],
    colour: "Tarnished brass",
    usually_plays: "Bass",
    music_title: "Ophicleide, the keyed serpent",
    music_text: "It plays the bass with a woolly, slightly veiled brass tone, the low horn of the orchestra before \
                 the tuba took its chair. Each key clap is a dry pad slap, constrict is a creak and a swelling low \
                 note, and the serpent arrives on the old Dies irae chant in bare low octaves.",
    can_play_bass: true,
    emoji: "\u{1F40D}",
    tags: &["#ophicleide", "#brass", "#serpent"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_is_written() {
        let c = card().expect("OPHICLEIDE's card");
        for text in [
            c.weapon,
            c.text,
            c.abilities[0],
            c.abilities[1],
            c.abilities[2],
            c.colour,
            c.usually_plays,
        ] {
            assert!(!text.trim().is_empty());
            assert!(text.starts_with(|ch: char| ch.is_uppercase()), "{text:?}");
            assert_ne!(text, text.to_uppercase(), "{text:?} shouts");
            for retired in bf_core::fightfile::RETIRED {
                assert!(!text.to_uppercase().contains(retired), "{text:?}");
            }
        }
        assert!(c.abilities[2].ends_with("below 250 HP"));
        assert!(c.tags.iter().all(|t| t.starts_with('#') && *t == t.to_lowercase()));
        assert_eq!(crate::fighters::card("OPHICLEIDE"), Some(c));
    }
}

//! TUBA's card: what the Match-up corner card and the Music screen say about it. The weapon and its abilities are
//! the reworked Tuba's (its second form, `docs/studio/2026-12-08-tuba-rework-design.md`), the one a new fight
//! gets; the rest is from the roster entry and `docs/ballfight/RULES.md`'s colour table.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Oom-pah swallow",
    text: "A heavyweight bouncer: small knocks bounce off it and it walks the enemy to the ropes. Every four beats \
           the bell breathes in for two beats (oom) and drags in whatever is in front of it; an enemy that reaches \
           the bell is swallowed whole and, on the pah, spat like a cannonball into the nearest rope. A breath \
           that catches nobody ends in a gust that blows the enemy back into the ropes.",
    abilities: [
        "A rampage: it winds up and charges every 2 beats, for 8 beats",
        "A brass pen drops round the enemy for 6 beats; its only door opens while the tuba breathes in",
        "A belly flop: it leaps and comes down on the enemy, then has to catch its breath, below 250 HP",
    ],
    colour: "Indigo",
    usually_plays: "Bass",
    music_title: "Tuba, the oom-pah",
    music_text: "Its ooms are the bass line: the root held on every oom, the fifth as a short blast on every pah, and \
                 the octave when it spits the enemy out.",
    can_play_bass: true,
    // There is no tuba emoji: the trumpet, as for the other brass.
    emoji: "\u{1F3BA}",
    tags: &["#tuba", "#brassband", "#bandkids"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_is_written_and_names_no_retired_fighter() {
        let c = card().expect("the card is written");
        let mut texts = vec![
            c.weapon,
            c.text,
            c.colour,
            c.usually_plays,
            c.music_title,
            c.music_text,
            c.emoji,
        ];
        texts.extend(c.abilities);
        texts.extend(c.tags.iter().copied());
        for text in texts {
            assert!(!text.trim().is_empty());
            // a retired name as a word of its own (the names come from the fight file's list)
            for retired in bf_core::fightfile::RETIRED {
                let upper = text.to_uppercase();
                assert!(
                    !upper.split(|c: char| !c.is_alphanumeric()).any(|w| w == retired),
                    "{text}"
                );
            }
        }
        assert!(c.can_play_bass, "its ooms are the bass line");
    }
}

//! OBOE's card: what the Match-up corner card and the Music screen say about it. The texts come from the kit
//! module's docstring (`kit/fighters/oboe.py`), the roster's numbers, `docs/ballfight/RULES.md`'s colour table and
//! the fighter's role in its two kit episodes.

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Tuning A",
    text: "Every bar it sounds its A as a narrow beam. A beam that lands knocks the enemy out of tune for 2 bars: the \
           enemy hits weaker, and every eighth note of the oboe stings it. Each beam that lands puts the enemy \
           further out of tune.",
    abilities: [
        "Two blades snap shut on an enemy close by, half a beat after they open",
        "The beam is held for 4 beats and follows the enemy",
        "A sour gust that puts the enemy fully out of tune, below 250 HP",
    ],
    colour: "Olive",
    usually_plays: "Melody",
    music_title: "Oboe, the nasal reed",
    music_text: "High and nasal. Its tuning A with every beam, running eighths as it stings.",
    can_play_bass: false,
    // The series uses the flute: there is no oboe emoji.
    emoji: "\u{1FA88}",
    tags: &["#bandkids", "#marchingband"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

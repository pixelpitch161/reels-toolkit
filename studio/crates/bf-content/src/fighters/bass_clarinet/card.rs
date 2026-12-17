//! BASS CLARINET's card: what the Match-up corner card and the Music screen say about it. From
//! `kit/fighters/bass_clarinet.py`'s docstring, its roster entry (ENDPIN ANCHOR every bar; SLAP TONGUE a heavy
//! knockback smack, MULTIPHONICS a ghost twin for 8 beats, LIGHTS OUT a bar in the shadows below 25 HP),
//! `docs/ballfight/RULES.md`'s colour table (slate blue) and its roles in its kit configs (a counter-line an octave
//! over the bari's bass in #40, the growling bass line in #55: it can play the bass).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Endpin anchor",
    text: "Every bar it drives its floor peg into the canvas and whirls round it like a hammer-thrower. The whirl \
           smashes whatever it sweeps over. Every smash that lands widens the orbit.",
    abilities: [
        "The reed slaps out like a paddle: a heavy knockback smack",
        "A ghost twin whirls on the far side of the peg for 8 beats",
        "The arena dims, it sinks into the shadows for a bar, then erupts, below 250 HP",
    ],
    colour: "Slate blue",
    usually_plays: "Counter-line",
    music_title: "Bass clarinet, the hammer-thrower",
    music_text: "A chalumeau growl, the line on every 8th of a whirl. A smash pops a slap tongue.",
    can_play_bass: true,
    // There is no clarinet emoji: the note, as for the CLARINET.
    emoji: "\u{1F3B5}",
    tags: &["#bandkids", "#woodwinds"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

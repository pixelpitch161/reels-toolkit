//! VOICE's card (shown as the MIC): what the Match-up corner card and the Music screen say about it. Written for the Studio (the
//! brainstorm of Dec 17, 2026; the owner's picks VF2 without the speakers, VM26K, BV7K, DR4K and MIC30, all in
//! karaoke neon).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Karaoke",
    text: "The oldest instrument of all: two small folds in the throat, under two and a half centimetres long, \
           buzzing hundreds of times a second, the throat and mouth shaping the buzz into words. Karaoke, \"empty \
           orchestra\", was born in Japan in 1971. Its lyrics light up on the floor round the enemy; it hops along \
           them a word a beat, every word it lands on burns, and the last word is a big jump onto the enemy.",
    abilities: [
        "Doo-wop: three neon backing singers slide in behind it and fire DOO and WOP at the enemy like bullets, two \
         a beat, then all three sing SH-BOOM! and the big word knocks the enemy back",
        "Word steps: it sings up the scale, DO RE MI, and every note raises a word block under the enemy, a step \
         higher each time, until the high DO! bursts the stair into letters and the enemy falls to the floor",
        "Mic drop: the mic jumps out of the ball, follows the enemy from above and drops on it head first so hard \
         the whole ring shakes, and the enemy bounces, hurt on every landing, below 250 HP",
    ],
    colour: "Rose",
    usually_plays: "Melody",
    music_title: "Mic, a pop singer",
    music_text: "A singer built from how a voice works, the folds' buzz shaped by the throat and mouth: the tune \
                 sung on \"ah\", the backing on \"oo\" and hums, every word of the karaoke sung as it lands.",
    can_play_bass: false,
    emoji: "\u{1F3A4}",
    tags: &["#microphone", "#singing", "#karaoke"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

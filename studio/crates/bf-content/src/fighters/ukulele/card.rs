//! UKULELE's card: what the Match-up corner card and the Music screen say about it. From the design of its rework
//! (`docs/studio/2026-12-23-ukulele-rework-design.md`): THE JUMPING FLEA, which is what its name means.

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts.
const TAGS: [&str; 3] = ["#ukulele", "#uke", "#mydoghasfleas"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "My dog has fleas",
    text: "Ukulele means jumping flea, and it is tuned to \"my dog has fleas\". It plays that tune one note a beat: it \
           leaps, it bites, the enemy's own hind leg comes up to scratch, and on the last note the enemy kicks itself \
           across the ring. With every bite it is more of a dog. A heavy hit throws the flea off.",
    abilities: [
        "Fetch: it swings a stick and does not let go, twice, and the enemy runs after nothing, into the ropes and \
         into the post. When the enemy has had enough of it, the stick comes after all, at its head",
        "Flea circus: it is shot out of a cannon at the enemy and does one damage. Then it is the enemy's turn, and \
         that one does a great deal more",
        "Bless you: there is a much bigger dog asleep behind the ring. It lands on the nose, and the sneeze blows the \
         enemy across the ring, once, below 250 HP",
    ],
    colour: "Pink",
    usually_plays: "Chords",
    music_title: "Ukulele, my dog has fleas",
    music_text: "Four soft strings on a very small box, tuned G C E A with the G on top, so that they are a tune already: my, \
                 dog, has, fleas. The tune goes with every attack, moved to the fight's key, and a strummed bar of the \
                 song's chords comes after it.",
    can_play_bass: false,
    // there is no flea emoji; its enemy is the dog
    emoji: "\u{1F415}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

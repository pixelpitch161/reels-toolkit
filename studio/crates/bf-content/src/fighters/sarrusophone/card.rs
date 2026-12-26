//! SARRUSOPHONE's card: what the Match-up corner card and the Music screen say about it. Written for the Studio
//! (the brainstorm of Dec 22, 2026).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Stomp stomp chomp",
    text: "A metal double-reed horn, patented in Paris in 1856 to play outdoors, where bassoons could not be heard. \
           Hardly any have been built since 1930, so here it is extinct: a T. rex skeleton with the ball in its \
           ribs. It stomps twice, then chomps. Each bite adds a tail bone, each solid hit knocks one off, and a long \
           tail swats the enemy into the ropes.",
    abilities: [
        "Baby teeth: it lays an egg, a baby T. rex hatches, sprints at the enemy and hangs on by its teeth, then \
         parent and baby pull the enemy from both sides until it pops loose into the ropes",
        "Stuck in amber: it slings a drop of amber that sets hard round the enemy, and as its arms are too short to \
         push the block, it whacks it across the ring with its tail, and it comes sliding back",
        "Meteor snack: this time it catches the meteor in its jaws, crunches it and swallows, and its bones grow \
         back into a living T. rex that bites twice as often, below 250 HP",
    ],
    colour: "Fern green",
    usually_plays: "Bass",
    music_title: "Sarrusophone, the contrabass in E flat",
    music_text: "A double reed on a wide metal cone, built from how it works: low, loud and full of rattle, a \
                 bassoon's buzz with a big horn's body, made to be heard across a parade ground.",
    can_play_bass: true,
    emoji: "\u{1F996}",
    tags: &["#sarrusophone", "#dinosaur", "#trex"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

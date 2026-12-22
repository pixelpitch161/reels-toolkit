//! ALTO CLARINET's card: what the Match-up corner card and the Music screen say about it. The history is from the
//! instrument's own (checked on Dec 22, 2026; the design note names the sources).

use crate::cards::FighterCard;

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Take a seat",
    text: "A clarinet a fifth lower, with a bent metal neck and a bell that turns up. Berlioz called it a very \
           beautiful instrument that ought to have a place in every good orchestra; wind bands of the 1940s debated \
           taking its chair away. So it brought its own. It hits the enemy with a chair, sits them down in it, and the \
           chair throws them out, and every hit gets it a better seat: folding chair, office chair, recliner, sofa.",
    abilities: [
        "Musical chairs: the ring turns into a school gym and both run round two chairs, then one, until a red ALTO! \
         stops the music; whoever is nearer gets the last chair, and the clarinet never plays fair",
        "Chair reaction: nine chairs snap up round the ring, each bigger than the last; it sits on the smallest, they \
         topple like dominoes, and the last one, bigger than both fighters, falls on the enemy",
        "First chair: a folding chair as big as the ring snaps shut on the enemy, the music stops, and for once it \
         plays all alone, until the chair springs open and throws the enemy at your screen, below 250 HP",
    ],
    colour: "Bottle green",
    usually_plays: "Counter-melody",
    music_title: "Alto clarinet, the one in the middle",
    music_text: "Built from how the instrument works: darker and breathier than the clarinet, quicker than the bass \
                 clarinet. A slap of the tongue on every chair, a run up the scale as the chairs fall, and one lonely \
                 phrase it only finishes when it wins.",
    can_play_bass: false,
    emoji: "\u{1FA91}",
    tags: &["#altoclarinet", "#clarinet", "#musicalchairs"],
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

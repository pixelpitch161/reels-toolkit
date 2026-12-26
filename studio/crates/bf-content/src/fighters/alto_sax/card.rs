//! ALTO SAX's card: what the Match-up corner card and the Music screen say about it.
//!
//! The weapon and its abilities are the reworked Alto's (its second form,
//! `docs/studio/2026-12-11-alto-sax-rework-design.md`), the one a new fight gets: the afterglow, the constellation,
//! the satellite and the last dance. The rest comes from the colour table of `docs/ballfight/RULES.md` (orchid) and
//! its kit config `ballfight_altosax_vs_tenorsax` (role `melody`; the tags of its captions).

use crate::cards::FighterCard;

/// Its own tags, for the caption drafts (the kit's alto against tenor captions).
const TAGS: [&str; 2] = ["#altosax", "#saxophone"];

/// Its card.
pub static CARD: Option<FighterCard> = Some(FighterCard {
    weapon: "Afterglow",
    text: "Every other beat a spotlight runs a lane across the whole ring, and where it has been a neon tube stays \
           lit on the floor. Four lanes box the enemy in, the tubes burn and throw back whoever touches them, and \
           the box seals with a flare. It hides behind its own afterglow.",
    abilities: [
        "Constellation: stars come out round them in the shape of a giant sax, the lines join, and the bell fires a \
         shooting star",
        "Satellite: it rises over the ropes, circles the ring and pours a column of light on them, then drops back \
         with a ring of force",
        "Last Dance: the floor turns into a disco floor, every beat its lit tiles shoot columns of light while it \
         hops the dark ones, below 250 HP",
    ],
    colour: "Orchid",
    usually_plays: "Melody",
    music_title: "Alto sax, the afterglow",
    music_text: "The bright lead. Every light's run is a scale up the alto, each side of the box a step higher, \
                 so a box builds like a riff; a growl on every touch, a squeal on every catch.",
    can_play_bass: false,
    emoji: "\u{1F3B7}",
    tags: &TAGS,
});

/// [`CARD`], as the app asks for it.
pub fn card() -> Option<&'static FighterCard> {
    CARD.as_ref()
}

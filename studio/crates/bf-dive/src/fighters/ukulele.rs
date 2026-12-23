//! Ukulele, it surfs everything: A tiny pink ball with bare feet that treats the stage as an island: it keeps jumping off and coming back with the sea.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "UKULELE",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Surf's up",
            "Walks to an edge or gap and jumps off with its board. A wave brings it back over any edge, up to 3 squares in. The first enemy there gets the board's nose, and the Ukulele stays beside it.",
        ),
        Move::new(
            "CRAB WALK",
            "A big crab drops onto an enemy up to 4 squares away and pinches it. Then it patrols that row, 2 squares sideways on every turn, back and forth, and pinches every enemy it meets. It cannot leave the row.",
        ),
        Move::new(
            "FLOOR IS LAVA",
            "The floor turns to lava for one round. A few rocks are left, always one too few for the enemies (a single enemy gets one, three steps off). In its turn, every beat on lava burns an enemy.",
        ),
        Move::new(
            "HANG TEN",
            "Jumps onto an enemy up to 3 squares away and surfs on it, up to 6 squares, round corners and over gaps, through every other enemy on the way. It parks the enemy where it likes and hops off.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

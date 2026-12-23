//! Ophicleide, the snake game: The old computer game come alive: it winds round you, grows, and fills the stage.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "OPHICLEIDE",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Coil",
            "Its body lies on the last three squares it walked, in the enemies' way. On the big beat it tightens: an enemy is squeezed harder for every piece of snake next to it. Each squeeze makes it a square longer.",
        ),
        Move::new(
            "SHED SKIN",
            "Slips out of its skin: the new head strikes an enemy up to 3 squares away. The old body stays for two rounds as a pale, hollow fence, and its keys clap shut on every enemy beside it, now and whenever one steps next to it.",
        ),
        Move::new(
            "SNAKE",
            "The stage becomes the old computer game. The snake races straight ahead, out over one edge and in again at the opposite one, may turn once, and bites every enemy on its 12 squares. Each bite makes it longer.",
        ),
        Move::new(
            "BAD HAIR DAY",
            "Snakes sprout from its head like Medusa's and look down all eight lines at once. The first enemy in each line turns to stone: it is hit hard and misses its next turn. Whoever stands off the lines is safe.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

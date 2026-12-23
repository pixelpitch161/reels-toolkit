//! Bari Sax, the building site: A clumsy worker in a yellow hard hat who builds on you, bumps into you and pours you in concrete.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BARI SAX",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Brick by brick",
            "Puts a brick on the head of an enemy up to 3 squares away, each time one more on top. After the third it plants a tiny flag, and that is too much: everything crashes down, on neighbours too.",
        ),
        Move::new(
            "COMING THROUGH",
            "Takes a steel beam, five squares long, on its shoulder. Now, and whenever somebody plays before its next turn, it turns round to look, and the ends hit every enemy exactly 2 squares away. Beside it you are safe.",
        ),
        Move::new(
            "BLOCKHEAD",
            "The cement mixer swallows an enemy up to 3 squares away and pours it out as a concrete cube. A cube cannot roll: it tips over, one square a turn, until the next hit cracks it open and hurts double.",
        ),
        Move::new(
            "CLICK CLACK",
            "The crane hangs up to three enemies within 4 squares in a row with its steel balls, like the desk toy with five balls on strings. The wrecking ball hits one end, the other end flies: click, clack, click, clack.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

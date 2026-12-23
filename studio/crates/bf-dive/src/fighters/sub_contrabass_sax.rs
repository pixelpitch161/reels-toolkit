//! Sub-Contrabass Sax, the biggest and slowest: Everybody sees it coming, for ages, and it still lands on them.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SUB-CONTRABASS SAX",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Topple",
            "It walks one square at most. Then it falls over like a tree, 3 squares long, in any direction, even across a gap. Every enemy under it is hit, and it gets up where its top came down.",
        ),
        Move::new(
            "ASSEMBLY REQUIRED",
            "The plan of a giant sax, 3 by 3 squares, lights up under any enemy. Now and on every turn a part drops onto an enemy there. The fifth finishes it: it plays one note and collapses on its neighbours.",
        ),
        Move::new(
            "SNAIL MAIL",
            "Hits an enemy up to 4 squares away and sits a snail down beside it. That enemy's next hit goes by snail: the snail carries it, one square a turn, to the square it was aimed at.",
        ),
        Move::new(
            "164 YEARS",
            "164 years pass on one beat, for every enemy on the stage. It takes a hard hit, and it is old now: on its next two turns it can walk or it can hit, but not both.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

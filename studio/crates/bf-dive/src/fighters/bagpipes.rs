//! Bagpipes, the Highland games: Half sports day, half farmyard, and always too much air.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BAGPIPES",
    size: Size::Medium,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hot air",
            "Pumps its bag full and lets go: it whizzes off like a balloon, zigzag over up to 5 squares, over gaps and heads, and bumps every enemy on the way. It flops down on the last square.",
        ),
        Move::new(
            "COUNTING SHEEP",
            "Three sheep jump over an enemy up to 4 squares away. The third one doesn't make it and lands on its head. The enemy is asleep: it misses its next turn, unless somebody hits it awake first.",
        ),
        Move::new(
            "HIGHLAND FLING",
            "Stands a tree trunk up with an enemy from next to it on the tip, then lets it fall along a row: the enemy comes down 4 squares away, and whoever is under the trunk gets it too.",
        ),
        Move::new(
            "BAG BURST",
            "Swells until it fills 3 by 3 squares and squeezes everyone out. The first enemy to hit it does no harm: the bag bursts in its face. If nobody dares, it rolls after them next turn and bursts.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

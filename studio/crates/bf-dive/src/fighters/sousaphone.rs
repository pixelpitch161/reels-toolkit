//! Sousaphone, the drill: No square is safe: it comes from below and takes the stage apart.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SOUSAPHONE",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Drill set",
            "Dives into the floor, drills along under it, below people and walls, and comes up right under an enemy up to 4 squares away. The enemy is thrown onto the next square, the Sousaphone stands in its place.",
        ),
        Move::new(
            "SCREW LOOSE",
            "Puts its drill on an enemy next to it and screws it into the floor up to the neck. On its next turn the enemy needs its whole walk to unscrew itself, then it can hit from there.",
        ),
        Move::new(
            "SINKHOLE",
            "Sinks in, and for a round the floor 2 squares all round it becomes a funnel. Now, and at the end of its own turn, every enemy on the slope slides a square down. At the bottom waits the drill.",
        ),
        Move::new(
            "CUT TIME",
            "Drills a dotted line of holes round its own square. Crack. Its square stays up in the air, and the whole rest of the stage drops one floor with every enemy on it, then is winched up again.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

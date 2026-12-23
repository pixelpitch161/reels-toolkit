//! Bassoon, the sorcerer's naughty apprentice: Sneaks about on tiptoe, plays pranks, hates cleaning up, and everything it starts gets out of hand.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASSOON",
    size: Size::Medium,
    reach: 1,
    walk: 5,
    ghost: true,
    moves: [
        Move::new(
            "Under the rug",
            "Lifts the edge of a square like a carpet, sweeps an enemy up to 2 squares away under it and stamps on the lump. The lump runs on under the floor and comes out on any free square beside it.",
        ),
        Move::new(
            "BROOM SERVICE",
            "A broom hops up to 4 squares to the nearest enemy and empties its bucket over it. The enemy whacks it in two, and both halves are whole brooms. They all come again on the Bassoon's next two turns.",
        ),
        Move::new(
            "KICK ME",
            "Sticks a note with a picture of a boot on the back of an enemy next to it, and gives it the first kick. For two rounds everybody who walks past that enemy kicks it too, even its own friends.",
        ),
        Move::new(
            "MOUNTAIN KING",
            "A giant troll climbs up far from an enemy and stamps after it, over everybody and every gap: one step, next turn two, then four, then eight, always to the music. The last step is right on top of it.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

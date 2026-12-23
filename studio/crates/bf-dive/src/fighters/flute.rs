//! Flute, the snake charmer: You dance to its tune, there is always a snake in the way, and the smallest one is the worst.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "FLUTE",
    size: Size::Light,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Charm offensive",
            "An enemy up to 5 squares away has to dance along: every step the Flute walks, it takes too, at the same moment. On the big beat the tune stops, and it falls flat on its face.",
        ),
        Move::new(
            "FLUTTER TONGUE",
            "Puts a basket on a free square up to 3 squares away. The cobra in it guards the eight squares around for two rounds: every enemy who stands there or steps in is bitten, and its walk is over.",
        ),
        Move::new(
            "SNAKES AND LADDERS",
            "A giant snake flops across the stage, its head under an enemy up to 4 squares away, who slides down to its tail. For two rounds every enemy stepping on the head slides too; friends climb the ladder.",
        ),
        Move::new(
            "PICCOLO",
            "The tiniest snake wriggles up to 5 squares to an enemy and nips it: the worst poison there is. It hurts again on each of its turns, until it or a friend has reached the antidote, far across the stage.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

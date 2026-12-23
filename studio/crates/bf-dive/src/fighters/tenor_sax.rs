//! Tenor Sax, the goose: A goose with no manners: she takes things off the screen that are not hers and hits you with them.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TENOR SAX",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Finders keepers",
            "The number of the last hit, whoever made it, falls to the floor, white and solid. The goose picks it up and breaks it on an enemy up to 3 squares away. It costs exactly what the number says.",
        ),
        Move::new(
            "MY KIDS!",
            "Three goslings take an enemy up to 4 squares away for their mother and trot behind it. Now, and on her next two turns, the goose storms to it from anywhere, through everybody, and takes one gosling home.",
        ),
        Move::new(
            "DO NOT FEED",
            "Throws bread onto an enemy's head, up to 5 squares away. Geese storm in from all four edges, along its row and its column, trample every enemy on the way and heap up on the one with the bread.",
        ),
        Move::new(
            "MINE NOW",
            "Bites into the health bar of an enemy up to 2 squares away and walks backwards with it, up to 3 squares, while the enemy hangs on to the other end. It stretches like rubber. Then the goose lets go.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

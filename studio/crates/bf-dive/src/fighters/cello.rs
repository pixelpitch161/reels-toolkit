//! Cello, william Tell: It aims at the apple, honest, and it hits you, every single time.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CELLO",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hold still",
            "One enemy wears an apple. From anywhere on the stage the Cello shoots at the apple and hits the enemy, who quickly throws the apple onto a friend's head: that one is next. Alone, it is always next.",
        ),
        Move::new(
            "LOVE HURTS",
            "A heart arrow makes any enemy fall in love with a cactus, which the Cello puts up to 3 squares from it. It runs over and hugs it. On its next turn it first goes back for another hug.",
        ),
        Move::new(
            "TAKE A BOW",
            "A cello bow as long as the stage is wide sweeps across it, over everybody's heads. All the enemies duck just in time. They get up again, very proud of themselves. That is when it comes back.",
        ),
        Move::new(
            "LAST TRY, HONEST",
            "The apple on any enemy's head swells to two by two squares. At last the arrow hits it: it squashes the enemy, splits, and the halves roll off both ways, over every other enemy in that row.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

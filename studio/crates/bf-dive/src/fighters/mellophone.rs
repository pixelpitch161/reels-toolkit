//! Mellophone, the halftime show: A whole halftime show by itself, with its own echo for a partner; sooner or later every enemy is part of the show.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "MELLOPHONE",
    size: Size::Medium,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Slapback",
            "Blasts a fighter up to 3 squares away. A see-through echo of itself stays where it stood: on its next turn, when the real one has walked on, the echo blasts the nearest enemy within 3 squares as well.",
        ),
        Move::new(
            "HALFTIME",
            "Both teams change ends: everybody runs straight through the middle to the opposite square, all at the same time. In passing, the Mellophone and its friends give every enemy they meet a high five, far too hard.",
        ),
        Move::new(
            "KISS CAM",
            "The big screen picks two enemies anywhere on the stage. They have to rush together, over gaps too, and kiss with a crash. One enemy alone has to kiss the Mellophone's echo: that is only air, and it falls flat.",
        ),
        Move::new(
            "GRAND FINALE",
            "Straps a rocket to an enemy up to 4 squares away. It shoots up and bursts into a giant picture of itself, 3 by 3 squares large. The sparks rain on every enemy under it; then it drops down itself.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

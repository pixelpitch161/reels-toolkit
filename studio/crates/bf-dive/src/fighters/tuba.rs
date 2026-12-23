//! Tuba, the big eater: It eats everything in sight, people and floor, and nothing stays down for long.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TUBA",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Gulp",
            "Swallows an enemy up to 2 squares away and spits it out onto any free square up to 3 squares from the Tuba, over gaps too. Enemies next to where it lands get half.",
        ),
        Move::new(
            "OOMPAH",
            "OOM: it pulls three free squares next to it out of the floor and swallows them. PAH: it shoots them, one after the other, at an enemy up to 5 squares away. The holes stay for one round.",
        ),
        Move::new(
            "DINNER BELL",
            "Throws its bell over an enemy up to 4 squares away, like the cover over a hot dish. The enemy can walk under it, but its next attack stays inside and hits only itself. Then the bell flies home.",
        ),
        Move::new(
            "HICCUPS",
            "It ate too fast. Now, and right after each of the next three turns, no matter whose, a hiccup throws it high into the air and it comes down on the nearest enemy up to 3 squares away.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

//! Alto Sax, the light show: It only moves the lights, and the lights do things lights should never do.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ALTO SAX",
    size: Size::Medium,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Shadow boxing",
            "Shines a spotlight on an enemy up to 4 squares away, in any direction. Its own shadow falls on the square behind it, stands up and punches it. Another enemy standing in that shadow is punched as well.",
        ),
        Move::new(
            "LASER SHOW",
            "A laser dot jumps about in front of an enemy up to 5 squares away. Like a cat, it must pounce after it, three squares, wherever the Alto wants, and ends flat on its nose or on a friend.",
        ),
        Move::new(
            "LIVE VIA SATELLITE",
            "A satellite films one enemy, anywhere, and shows it live on the floor, 3 x 3 squares large, for two rounds. Whoever steps on the picture steps on the enemy: every step hurts it, its own steps too.",
        ),
        Move::new(
            "SUNNY SIDE UP",
            "The sun that was going down behind the stage comes back up, huge. It shines down the stage from the back wall to the front and fries every enemy, except those who stand in somebody's shadow.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

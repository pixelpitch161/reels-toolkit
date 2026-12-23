//! Oboe, the duck: Calm, a little snooty, everybody has to listen to it, and sooner or later there is a duck.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "OBOE",
    size: Size::Light,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pecking order",
            "Pecks an enemy up to 3 squares away. Whoever is pecked must peck the nearest of its own side, up to 2 squares away, and so on, nobody twice. The last one has nobody left and pecks itself.",
        ),
        Move::new(
            "DUCK!",
            "A giant duck drops out of the sky on 2 by 2 squares, up to 4 squares away, and sits down as if on eggs. Enemies under it can’t walk until it gets up on the Oboe’s next turn.",
        ),
        Move::new(
            "MOTHER DUCK",
            "An egg drops over an enemy up to 4 squares away and cracks. It hatches as a duckling and takes the Oboe for its mother: on its next turn it waddles over and cuddles up instead of hitting.",
        ),
        Move::new(
            "TUNE UP",
            "Everybody tunes to the Oboe. It holds one note, and the health bar of the healthiest enemy slides down while its own slides up, by the same amount, until both are level or the note is over.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

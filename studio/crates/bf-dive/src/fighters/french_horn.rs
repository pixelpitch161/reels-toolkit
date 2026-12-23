//! French Horn, the fire-breather: It only ever lights one little fire; the enemies carry it round the stage themselves.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "HORN",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Flamethrower",
            "Breathes fire on a fighter up to 3 squares away and sets it alight. On its next turn every square it walks across catches fire as well and burns for one round. Any enemy who steps in gets burnt.",
        ),
        Move::new(
            "STOPPED HORN",
            "Plugs its bell with its hand and blows. The fire comes out of the bell of an enemy up to 5 squares away: that enemy is scorched, and so is every other one within 3 squares in front of it.",
        ),
        Move::new(
            "STOP DROP ROLL",
            "Sets a fighter up to 3 squares away ablaze: on beat 1 it stops, on 2 it drops, on 3 it rolls, as far as it goes, wherever the Horn wants. Every other enemy it bowls over catches fire.",
        ),
        Move::new(
            "FLASHOVER",
            "Lights one square up to 4 away. On every beat the fire doubles: 2 squares, 4, 8, then 16, always towards the enemies, over gaps too. Every enemy it reaches is hit. The squares burn on for one round.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

//! Trumpet, the king: A very small king who never sets foot on bare floor and has people for everything.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TRUMPET",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Red carpet",
            "A red carpet rolls out up to 4 squares in any direction, over gaps too, under everybody there. Then it yanks it away: every enemy on it flips over and needs its first step next turn to get up.",
        ),
        Move::new(
            "FANFARE",
            "Two heralds blast a fighter up to 3 squares away. Then a palace guard stands beside the king for two rounds. The first enemy who hits the king is picked up, carried to the farthest free square and dumped there.",
        ),
        Move::new(
            "EXCALIBUR",
            "Drops a stone with a sword in it up to 3 squares away. Every enemy who comes next to it has to pull, slips and falls over. The king walks up, gets it out, and sweeps all squares round him.",
        ),
        Move::new(
            "KNIGHT SCHOOL",
            "Knights line both sides of a row up to 5 squares long in front of the king. Every enemy in it has to march all the way to him, and at every square two swords come down on its head.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

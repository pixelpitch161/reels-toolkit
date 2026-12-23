//! Bass Trumpet, the Valkyrie: A whole heavy opera in one ball: its hammer always lies somewhere, and you are always standing in its way home.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS TRUMPET",
    size: Size::Medium,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hammer",
            "One turn it throws its hammer at a fighter up to 4 squares away, and the hammer stays lying there. The next turn it walks where it likes and calls it home: every enemy in between is hit.",
        ),
        Move::new(
            "VALKYRIE RIDE",
            "Winged horses land, one for it and one for each friend. For one round its side rides instead of walking: up to 6 squares, over gaps and heads, and every enemy they ride over is trampled. It goes first.",
        ),
        Move::new(
            "B FLAT",
            "Hammers an enemy next to it flat as a plate, three blows on its anvil, and wears it as a shield. For one round every hit meant for the Bass Trumpet lands on that enemy; then it pops off.",
        ),
        Move::new(
            "NOT OVER YET",
            "Puts on the opera helmet and rams its spear into the floor. Until it has sung, nothing can knock it out: its health stops at 1. Next turn it sings: one giant note on the enemy with the least health.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

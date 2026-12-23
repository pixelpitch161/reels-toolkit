//! Contrabass Clarinet, the tugboat: Put, put, put: a tiny, stubborn tugboat with a giant horn, and something is always hanging on its rope.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRABASS CLARINET",
    size: Size::Heavy,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Tug life",
            "Throws its rope round an enemy up to 4 squares away and yanks. The rope stays on: when the tugboat walks on its next turn, that enemy is towed along behind it, square by square, wherever it goes.",
        ),
        Move::new(
            "SPARE TIRE",
            "Rolls a fat tire at an enemy up to 4 squares away, and it sticks round its belly. For two turns that enemy bounces off everybody it walks up to: both land a square further apart, and it gets hurt.",
        ),
        Move::new(
            "FOG BANK",
            "Fog covers 3 by 3 squares up to 4 squares away and creeps one square every turn towards the nearest enemy, for two rounds. Every enemy it swallows is rammed by something you never see, and thrown out.",
        ),
        Move::new(
            "BIGGER BOAT",
            "Pulls a giant ship onto the stage: its front crashes in over the edge, three rows wide, and rams every enemy there. On its next two turns the ship follows wherever the tugboat walks, and rams again.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

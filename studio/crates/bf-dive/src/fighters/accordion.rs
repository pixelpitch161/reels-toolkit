//! Accordion, the folder: Nothing stays flat: it folds the floor, the enemy, and in the end the whole stage.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ACCORDION",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Short cut",
            "Folds up the floor between itself and an enemy up to 4 squares away in a row, until the enemy bumps into it. Then the floor springs flat and everybody is back in place. Enemies in between get pinched.",
        ),
        Move::new(
            "PAPER DOLLS",
            "Folds up an enemy up to 3 squares away, snips, and pulls out a chain: three paper copies stand beside it for two rounds, wherever there is room. A hit on a copy tears it and hurts the real one.",
        ),
        Move::new(
            "DA CAPO",
            "Clips a bellows between an enemy up to 4 squares away and the square it stands on. On its next turn it walks off, and just before it strikes the bellows snaps it back to where it started.",
        ),
        Move::new(
            "PAGE TURNER",
            "Lifts one half of the stage like the page of a book and claps it down on the other half. Every enemy on it is slammed onto the square opposite, and onto whoever stands there. The half swings back empty.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

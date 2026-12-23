//! Synth, the glitch: The stage is only a screen to it: it programs the squares, cuts pieces out of the picture and breaks it.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SYNTH",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Step sequencer",
            "Switches on the square under an enemy up to 4 squares away. Then a bar of light sweeps over the stage, and all squares switched on in the last two rounds go off, under any enemy who stands there.",
        ),
        Move::new(
            "CUT AND PASTE",
            "Frames 2 by 2 squares with an enemy on them, up to 4 squares away, cuts them out and pastes them outside the stage: an island without a bridge. After one round they snap back.",
        ),
        Move::new(
            "SCREENSAVER",
            "An enemy up to 4 squares away floats off on the diagonal, one square on every beat for two turns. It bounces off the edges, and every bounce hurts. If it drifts right into a corner, the corner explodes.",
        ),
        Move::new(
            "WHITE NOISE",
            "The picture breaks: every row with an enemy slips sideways, up to 3 squares. That hurts; but whoever slides out on one side and comes back in on the other is hurt twice as much.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

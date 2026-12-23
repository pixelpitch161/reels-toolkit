//! Bass Drum, the footballer: The most annoying footballer alive: you are the ball, the referee is a mole, and it falls over when nobody touches it.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS DRUM",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Kick drum",
            "Kicks a fighter next to it straight on until something stops it: an edge, a wall or somebody. There it bounces off and rolls all the way back to its boot. An enemy it bounces off is hurt too.",
        ),
        Move::new(
            "FOUL PLAY",
            "Falls over though nobody touched it. A mole with a whistle comes up beside an enemy, anywhere, and gives it a yellow card. If that enemy hits anybody on its next turn, the mole comes back with the red one.",
        ),
        Move::new(
            "DRUM HEAD",
            "Chips a fighter next to it up and heads it straight at the viewer: splat, on the inside of the phone. It slides down the glass and drops onto the front row of the stage, on whoever stands there.",
        ),
        Move::new(
            "SUDDEN DEATH",
            "Penalty! A goal rises at one end of the stage. One enemy, from anywhere, is put on the spot in the middle: it is the ball. Another one, if there is one, keeps goal. One shot, both in the net.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

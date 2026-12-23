//! Organ, the haunted cathedral: It hardly moves; its ghosts do the work, and two eyes in the dark show you where they are hiding.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ORGAN",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Haunted pipes",
            "A new pipe shoots up, and the ghost flies into it from the Organ or from its last pipe, up to 4 squares, straight through every enemy on the way. The old pipe sinks.",
        ),
        Move::new(
            "REST IN PEACE",
            "A huge sleepy ghost drops onto an enemy up to 4 squares away and sleeps there for one round. Every enemy who plays within 2 squares of it wakes it up and gets its pillow in the face.",
        ),
        Move::new(
            "ORGAN DONOR",
            "A phantom swaps the instrument of an enemy up to 4 squares away for a rubber chicken: on its next turn it can only squeak. Then the Organ shoots the instrument back home, through everybody in the way.",
        ),
        Move::new(
            "TOCCATA",
            "A ghost choir, one row as wide as the stage, rises at one edge and walks right across, two squares on every turn. There is one gap in it. Enemies who aren't in the gap when it passes are hit.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

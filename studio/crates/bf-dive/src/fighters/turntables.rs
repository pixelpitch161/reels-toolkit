//! Turntables, the stage is the record: It does not hit anybody, it plays them: it turns the floor, stops the music and winds the video back.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TURNTABLES",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Scratch",
            "The floor round it, 2 squares far, is a record. It puts the needle down on one side and turns the floor a quarter round, with everybody on it. Every enemy who passes under the needle is scratched.",
        ),
        Move::new(
            "SILENT DISCO",
            "Puts headphones on an enemy up to 4 squares away. Now it feels nothing: every hit on it is piled up on its head. When the Turntables plays next, the pile crashes down, half again as hard.",
        ),
        Move::new(
            "REWIND",
            "The turn an enemy has just played runs backwards: steps, hit, lost health. Then it starts again, but now the Turntables knows it already: before that enemy can hit, a record flies into its face, from any distance.",
        ),
        Move::new(
            "BASS DROP",
            "The music stops. A giant bass, the fish, falls on 3 by 3 squares, up to 5 away. Then it flops on for one more turn, a square on every beat, after the nearest enemy, and slides off the stage.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

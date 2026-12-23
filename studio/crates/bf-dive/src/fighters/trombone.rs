//! Trombone, the artist: A dead serious painter in a red beret: what it paints is real, and what it rubs out is gone.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TROMBONE",
    size: Size::Medium,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "One way",
            "Slaps a painted arrow under a fighter up to 3 squares away, pointing wherever it likes: off it slides, 2 squares that way. The arrow stays for one round and sends every enemy who comes onto it the same way.",
        ),
        Move::new(
            "SAD TROMBONE",
            "Turns its slide into an eraser and rubs out an enemy up to 3 squares away, a quarter on every sad note. On its turn that enemy quickly draws itself again, like a child would, and hits half as hard.",
        ),
        Move::new(
            "LOOK DOWN",
            "Pulls a painted hole under a fighter up to 4 squares away. It hangs in the air until it looks down. Then it falls. On its next turn it has to climb out first, and that takes its whole walk.",
        ),
        Move::new(
            "JUST PAINT",
            "Paints a tunnel at the edge of the stage and rails coming out of it: up to 10 squares, round any corner, through as many enemies as it can. A real train comes out and follows them.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

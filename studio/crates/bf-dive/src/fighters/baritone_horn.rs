//! Baritone Horn, the bullfighter: It hardly lifts a finger; the enemies grow horns and hurt themselves.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BARITONE HORN",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Olé",
            "Shakes its red cape at an enemy up to 5 squares away in a straight line. The enemy grows horns and charges all the way; behind the cape stands a plank fence. The longer the run-up, the harder the crash.",
        ),
        Move::new(
            "POINT TAKEN",
            "Sticks a long red plank on the horns of an enemy up to 3 squares away. On its next turn the plank swings round with every move it makes and hits its friends beside it, or else its own head.",
        ),
        Move::new(
            "DON'T MOVE",
            "A black bull lands on a free square for one round. Any enemy who takes a step is charged at once, from across the stage, and its walk is over. If nobody moves, it takes the nearest.",
        ),
        Move::new(
            "THE ROSE",
            "Throws its rose onto the back of one enemy, anywhere on the stage. That whole side sees red: its friends charge at it from wherever they stand, and it chases its own back in circles until it drops.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

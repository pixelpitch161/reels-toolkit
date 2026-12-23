//! Euphonium, the little army: A gunner who always misses twice, with the bravest little marchers in the world.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "EUPHONIUM",
    size: Size::Medium,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Bell mortar",
            "Three shells at an enemy 2 to 5 squares away, over heads, gaps and walls: one on the square in front of it, one on the square behind it, one right on it. Enemies on those squares are hit too.",
        ),
        Move::new(
            "MARCHING ORDERS",
            "One marcher jumps out and marches off on his own, a square on every beat, also during other fighters' turns, always to the nearest enemy and right over its head. After three heads he salutes and is gone.",
        ),
        Move::new(
            "IDENTITY CRISIS",
            "Shoots a bomb straight up over its own head. Just before it comes down, the Euphonium and one enemy anywhere on the stage change places. The bomb hits that enemy, and enemies next to it get half.",
        ),
        Move::new(
            "NOT A TUBA",
            "A big wooden tuba on wheels rolls up beside any enemy and opens. Marchers climb out, stand on every free square round that enemy, up to eight, and all drum on it at once. More room, more marchers.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

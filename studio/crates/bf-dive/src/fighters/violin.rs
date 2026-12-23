//! Violin, the duellist: The most elegant blade on the stage with the worst manners: it cuts in passing, and it cheats.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "VIOLIN",
    size: Size::Light,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Clean cut",
            "On its walk it strolls straight through up to two enemies, and nothing seems to happen. On the big beat it puts its bow away, and they fall apart in two halves and snap together again.",
        ),
        Move::new(
            "DUEL AT DAWN",
            "An enemy up to 3 squares away must turn its back. On 1, 2, 3 both walk away from each other; on the big beat they turn and strike. The Violin turns first. The further apart, the harder it hits.",
        ),
        Move::new(
            "TREMOLO",
            "Throws nine blades at an enemy up to 4 squares away. Eight miss: one sticks in every square round it. The ninth, on the big beat, hits. For a round the eight cut every enemy who steps over them.",
        ),
        Move::new(
            "BY A THREAD",
            "Hangs a blade over any enemy on its own four strings. It follows that enemy everywhere. Each step and each hit the enemy makes snaps a string. With the fourth, or on the Violin's next turn, it falls.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

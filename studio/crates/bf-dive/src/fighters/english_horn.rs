//! English Horn, the swan: A white swan on black water at midnight, slow, sad, elegant, and quietly making fools of everybody.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ENGLISH HORN",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Still water",
            "In the black water its reflection is a swan, always on the exact opposite side of the stage: when it steps left, the swan steps right. On the big beat the swan strikes an enemy within 2 squares of it.",
        ),
        Move::new(
            "SWAN BOAT",
            "Scoops up an enemy up to 4 squares away in a swan pedal boat. Alone in it you only go in circles: on its next turn it pedals round four squares, back to where it was, and rams its friends.",
        ),
        Move::new(
            "MIND THE GAP",
            "Splits the stage open along any enemy’s row. It holds on to both sides, stretched across the black river like a bridge, and whoever crosses walks over it. On its next turn it lets go: splash, and the swan bites.",
        ),
        Move::new(
            "NEITHER ENGLISH NOR A HORN",
            "Two stand-ins rise beside it: one is very English, one is a real horn. Both hit the nearest enemy at once. For two rounds, the next two hits meant for the English Horn land on them instead.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

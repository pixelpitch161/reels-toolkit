//! Contrabass, the elephant: A big gentle elephant that never looks where it is going, or where it sits down.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRABASS",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Backing track",
            "Walks backwards without looking, beep, beep, beep, and on the big beat sits down: on the enemy right behind it, and half on whoever stands to the left and right of that one. Then it gets up again.",
        ),
        Move::new(
            "SLAP BASS",
            "Jumps onto the near end of a row, and its five squares tip like a seesaw. The enemy furthest out flies up, the further out the higher, and comes down on a friend's head, or behind the Contrabass.",
        ),
        Move::new(
            "NEVER FORGETS",
            "Its trunk swats an enemy up to 3 squares away, and it ties a knot in it so as not to forget. Until its next turn every hit it takes ties one more. Then they all come undone: one whack each, for whoever tied it, wherever they stand.",
        ),
        Move::new(
            "THE ELEPHANT",
            "A mouse runs in. The Contrabass turns into a huge elephant, panics and runs up to 8 squares criss-cross over the stage, two a beat. Every enemy in its way is trampled, as often as it comes past.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

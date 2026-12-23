//! Piano, the unfinished tune: A crazy little grand that stops before the last note every time, and everybody waits for the bang.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "PIANO",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Wrong note",
            "The square under a fighter up to 4 squares away becomes a red piano key, pressed down, with a small bomb wired to it. When that fighter leaves it, walking or pushed, the key comes up: bang.",
        ),
        Move::new(
            "BLACK AND WHITE",
            "The whole stage turns into piano keys, black and white like a chessboard. The Piano plays one colour now and the other on its next turn: every enemy who stands on that colour is thrown into the air.",
        ),
        Move::new(
            "PIANO ROLL",
            "The brake is off: the grand rolls up to 6 squares, may turn once, and scoops up every enemy in its way onto its lid. Then it stops dead, and all of them shoot off, one behind the other.",
        ),
        Move::new(
            "HIGH STRUNG",
            "Ties every enemy within 4 squares to itself, each by a piano string with a bomb on it. On the Piano's next big beat the longest string snaps, and that bomb goes off: so they all crowd round the Piano.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

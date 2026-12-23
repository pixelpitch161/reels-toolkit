//! Harp, the harp seal: A round, vain seal with a glass ball on its nose: it does circus tricks, and everything that comes out of its ice bites.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "HARP",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Glissando",
            "The seal throws its glass ball straight up, slides on its belly up to 3 squares in any straight line, slaps the first enemy there with its tail, and is back to catch the ball. Its track turns to ice.",
        ),
        Move::new(
            "HARP SEAL",
            "Its pup sits down on a free square up to 4 squares away. On their next turn all enemies within 3 squares must walk over and stroke it. It bites the first one. Then that one may still hit.",
        ),
        Move::new(
            "SEALED",
            "The floor round an enemy up to 4 squares away folds over it like an envelope, sealed with wax. The letter flies away. When the enemy's next turn starts, it falls out on a free square the Harp chose.",
        ),
        Move::new(
            "ORCA-STRA",
            "A black fin saws a ring, 3 by 3 squares, through the floor round one enemy, anywhere. On the big beat an orca bursts up in the middle: it tosses that enemy and throws other enemies out of the ring.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

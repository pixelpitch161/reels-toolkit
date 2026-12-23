//! Cornet, the hustler: The fastest hands on the stage: the floor, the hats, even you, nothing stays where it was.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CORNET",
    size: Size::Light,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Plunger",
            "Sticks a plunger on the square under a fighter up to 3 squares away, lifts square and fighter and slams them down in place of any square next to it. The two squares change places, with whoever stands on them.",
        ),
        Move::new(
            "PASS THE HAT",
            "Its derby hops from enemy to enemy, three hops of up to 4 squares. Everybody it lands on has to pay in some health, as gold coins. On the big beat it tips them all out over the last one.",
        ),
        Move::new(
            "DERBY HAT",
            "Three derby hats drop round an enemy up to 3 squares away; one hides the Cornet. They swap places and it has to guess: always wrong, a plunger jumps out. The first attack on the hidden Cornet goes wrong too.",
        ),
        Move::new(
            "STOP-TIME",
            "The band stops and everybody else freezes. The Cornet alone walks up to 6 squares and leaves five plungers hanging in the air, aimed at the enemies it passes. When the band comes back in, all five hit at once.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

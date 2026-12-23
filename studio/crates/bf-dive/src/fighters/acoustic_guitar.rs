//! Acoustic Guitar, where's my pick?: He has lost his pick and breaks everything open to find it, and the whole time it sits on top of his own head.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ACOUSTIC",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Smash hit",
            "Breaks a guitar over an enemy up to 2 squares away; it wears the guitar. Next turn, if that one is still that near, he grabs the neck sticking out and swings it once round himself, into its friends.",
        ),
        Move::new(
            "NOT MINE",
            "Takes the instrument out of an enemy up to 2 squares away, shakes it and throws it 2 squares off. The enemy's ball is empty: it has to walk there and pick it up before it can hit.",
        ),
        Move::new(
            "PRESS F",
            "A giant finger lies down across any one row, from edge to edge. Every enemy there is stuck under it and cannot walk, and nobody gets past, until his next turn. Then he strums again, and the finger lifts.",
        ),
        Move::new(
            "LOST PICK",
            "Dives head first into the ball of an enemy up to 2 squares away and throws out what he finds, at it and all enemies within 2 squares, bigger on every beat. The last thing is a sofa.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

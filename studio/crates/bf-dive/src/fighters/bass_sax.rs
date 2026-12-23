//! Bass Sax, the pinball machine: The stage is its pinball table, and everybody else is the ball.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS SAX",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pad bumpers",
            "Two bumpers pop up out of the floor on both sides of an enemy up to 3 squares away, and it rattles between them: ding, ding, ding, ding. Then it shoots out on a free side.",
        ),
        Move::new(
            "MULTIBALL",
            "Three steel balls roll off across the stage and do not stop: with every turn, no matter whose, each rolls 2 squares further and bounces off edges and fighters. A ball is gone when it has hit an enemy.",
        ),
        Move::new(
            "TILT",
            "Tips the whole stage three times, on beats 2, 3 and 4, each time to another side. Every enemy rolls until something stops it: an edge, a fighter, a bumper. Every crash hurts. Its own side holds on.",
        ),
        Move::new(
            "EXTRA BALL",
            "Two giant flippers fold out at the front edge and bat the nearest enemy up the stage. They wait there. When the Bass Sax is knocked out, they shoot it back in, with a tenth of its health.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

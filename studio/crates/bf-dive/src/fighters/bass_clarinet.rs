//! Bass Clarinet, the prima ballerina: A big dark horn in a pink tutu that takes ballet deadly seriously, and sooner or later everybody has to dance.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS CLARINET",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "On point",
            "Leaps up to 2 squares onto the tiny point where four squares meet, spins there on one toe and kicks every enemy standing on those four. Then it steps down onto any free square beside it.",
        ),
        Move::new(
            "RED SHOES",
            "Puts red shoes on an enemy up to 4 squares away. They dance to every tune: the next four times anybody plays, they run two squares with it, wherever the ballerina likes. Bumping into friends or the edge hurts.",
        ),
        Move::new(
            "TOUGH NUT",
            "Sends a wooden nutcracker soldier to an enemy up to 4 squares away. It bites onto the ball and hangs on, wherever the enemy goes: one crack every turn, as many as the enemy has quarters of its health left.",
        ),
        Move::new(
            "HANG IN THERE",
            "Its tutu grows into a Christmas tree, and all enemies hang on it like Christmas balls; they are glass, after all. It turns on its toe, faster and faster, and on the big beat they fly off to all sides.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

//! Piccolo, the sharpshooter: The smallest one on the stage never misses, and it likes to play with its targets first.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "PICCOLO",
    size: Size::Light,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Crack shot",
            "Never aims at the enemy, always at the disco ball hanging above it, up to 6 squares away, whoever stands in between. It drops on the enemy’s head and bursts, and the splinters hit everyone of its side beside it.",
        ),
        Move::new(
            "FAIR GAME",
            "Turns any enemy’s row into a shooting gallery and shoots that enemy flat. For two rounds the row moves one square sideways every turn; an enemy who reaches the end tips over and comes in again at the other.",
        ),
        Move::new(
            "OVER THE BAND",
            "From the top of the LED wall, where nobody can reach it, it puts a target ring on any enemy: one shot now, one when that enemy has walked again. On its next turn it jumps down anywhere.",
        ),
        Move::new(
            "GLASS SHATTER",
            "The whole floor turns to glass, and cracks shoot up under every enemy. Until the Piccolo’s next turn, each square an enemy steps off breaks behind it and cuts it, and nobody can stand on a broken one.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

//! Flugelhorn, the moth: A soft, clumsy moth in love with every light it sees; it only wants to cuddle, and everybody else gets hurt.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "FLUGELHORN",
    size: Size::Light,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Lamp",
            "Switches one enemy on like a lamp, anywhere on the stage, even across a gap. It cannot help itself: it flies there, whirls once round the lamp, bumping every enemy next to it, and stays on a square beside it.",
        ),
        Move::new(
            "LOOSE THREAD",
            "The floor is knitted, and it finds the loose end. It pulls: up to 6 squares in front of it unravel, one by one. Whoever stands there falls in, is hurt, and climbs out beside the gap.",
        ),
        Move::new(
            "BUTTERFLY EFFECT",
            "Beats its wings once, very gently. The puff of air grows with every square it crosses and always goes for the enemy farthest away. When it gets there it is a tornado: the longer the way, the harder it hits.",
        ),
        Move::new(
            "FAIRY LIGHTS",
            "Winds one string of little lights round up to three enemies, anywhere; one alone gets all of it. It only wants one bulb and pulls it out. One goes out, they all go out, with a bang.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

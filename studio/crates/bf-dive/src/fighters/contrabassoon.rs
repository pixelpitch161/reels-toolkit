//! Contrabassoon, the worst plumber: Very proud, very big wrench, and after every job there is more water.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRABASSOON",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Lefty loosey",
            "Unscrews the square under an enemy up to 2 squares away with its giant wrench, like the cap of a shaken bottle. Pop: a jet of water shoots the enemy up, and it comes down on a square beside it.",
        ),
        Move::new(
            "SPIN CYCLE",
            "A washing machine drops over an enemy up to 3 squares away and washes it. When that enemy's next turn starts comes the last spin: the machine rattles three squares across the stage, bumps everybody in its way and spits the enemy out.",
        ),
        Move::new(
            "PIPE DREAM",
            "Screws a crooked copper pipe from the bell of an enemy up to 4 squares away to the nearest other enemy. For two rounds every hit on one of them shoots out of the other one too, half as hard. One alone gets both ends.",
        ),
        Move::new(
            "ROYAL FLUSH",
            "Pulls a chain, and 3 x 3 squares round an enemy up to 4 squares away become a whirlpool. Every enemy in it goes round, down the hole, gone. A beat later they fall from the sky beside the plumber.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

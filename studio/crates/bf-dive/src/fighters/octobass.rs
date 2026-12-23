//! Octobass, the machine: It hardly moves. It pulls a lever, and the stage does the fighting.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "OCTOBASS",
    size: Size::Heavy,
    reach: 1,
    walk: 2,
    ghost: false,
    moves: [
        Move::new(
            "Lever punch",
            "On every beat it either takes a step or unfolds one more joint of its lever arm, round any corner and past everybody. On the big beat the felt fist hits an enemy, up to 4 squares away.",
        ),
        Move::new(
            "METRONOME",
            "Stands a metronome, tall as a house, on a free square up to 3 away. On every big beat, whoever's turn it is, its arm swings across and hits enemies on the two squares there. After six swings it stops.",
        ),
        Move::new(
            "SEVEN LEVERS",
            "Up to seven levers stand up on a winding path to an enemy, each bigger than the one before. They fall like dominoes, two a beat. The more levers, the bigger the last one, which falls on the enemy.",
        ),
        Move::new(
            "YOU'RE TOAST",
            "Pulls a lever, and two squares side by side, up to 4 squares away, sink into the floor like bread into a toaster. They glow on 2 and 3. On the big beat the enemies on them pop up, burnt.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

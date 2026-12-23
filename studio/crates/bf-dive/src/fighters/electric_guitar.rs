//! Electric Guitar, never looks back: The coolest one on the stage: it leaves lightning on you, turns its back and strolls on, and everything behind it blows up.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ELECTRIC",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Wait for it",
            "Just strolls past, up to 3 squares. On every enemy that is next to it on the way it sticks a bolt of lightning, like a candle. On the big beat they all go off behind its back.",
        ),
        Move::new(
            "DISTORTION",
            "Turns an enemy up to 2 squares away into a foot pedal, sunk into its square, and jumps on it: on, off. Until that enemy's next turn, any friend of the Electric who walks over it sets it off again.",
        ),
        Move::new(
            "TAPPING",
            "Clips jumper cables onto an enemy up to 4 squares away and taps its power. On its next turn that enemy only starts on the third try: one step, and half a hit. The other half goes on top of the Electric's next one.",
        ),
        Move::new(
            "GUITAR SMASH",
            "Smashes a guitar on an enemy up to 2 squares away and leaves it lying there, still plugged in. It whines louder and louder, and its glowing ring grows by a square on every turn, up to three. When the Electric plays again, it all blows up behind its back.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

//! Snare Drum, the drill sergeant: It drums an order and everybody, however big, has to obey; you laugh at what they are made to do.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SNARE DRUM",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Bounce roll",
            "On its order an enemy next to it hops onto the drum skin and bounces like on a trampoline, faster and faster, until the drum steps aside on the big beat. The enemy lands flat where the drum stood.",
        ),
        Move::new(
            "GIVE ME TWENTY",
            "Orders an enemy up to 5 squares away onto the floor. On its next turn it can't walk: on beats 1, 2 and 3 it does a push-up instead, and each one costs it health. Then it may still hit.",
        ),
        Move::new(
            "FALL IN",
            "It stands still and drums. Up to three enemies within 4 squares have to march up and stand side by side in front of it. On the big beat its stick runs along the line like along a fence.",
        ),
        Move::new(
            "DRUM ROLL",
            "Stands still and rolls. An enemy up to 5 squares away climbs a ladder, beat by beat, and on the big beat must dive into a tiny tub up to 3 squares off. The splash hits enemies next to it.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

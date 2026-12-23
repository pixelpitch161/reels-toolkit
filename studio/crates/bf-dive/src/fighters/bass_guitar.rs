//! Bass Guitar, the pick and four strings: It plays billiards with its pick, and it knows a hundred things to do with four strings, all of them to you.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS GUITAR",
    size: Size::Medium,
    reach: 6,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pick toss",
            "Throws its pick, only on the diagonals. It bounces off every edge, up to three times, and gets bigger with every bounce, until it hits an enemy. A straight hit is small, a trick shot is huge.",
        ),
        Move::new(
            "STRINGS ATTACHED",
            "Four strings hook onto an enemy up to 4 squares away. On its next turn it is a puppet: the Bass Guitar walks it up to 3 squares and makes it hit its own friend with its own attack. One alone has to hit itself.",
        ),
        Move::new(
            "ON THE ROPES",
            "Pulls four strings up round itself and an enemy up to 2 squares away: a little boxing ring, 3 by 3 squares. The enemy bounces from rope to rope. Until its next turn nobody and nothing gets in or out.",
        ),
        Move::new(
            "SLINGSHOT",
            "Loads an enemy up to 3 squares away into a giant slingshot at the front edge and shoots it into the video wall at the back, bowling over every enemy in that column. It lands below the wall.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

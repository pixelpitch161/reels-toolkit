//! Soprillo Sax, the tiniest: A yellow spark that is always somewhere else: behind you, under your feet, and in the end inside you.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SOPRILLO SAX",
    size: Size::Light,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Run rings",
            "A live wire unrolls behind it while it walks. On the big beat the wire snaps straight, from its first square to its last, and shocks every enemy on that line. So it runs round you and stops behind you.",
        ),
        Move::new(
            "YOUR OWN SIZE",
            "Swaps sizes with an enemy up to 3 squares away for one round. Now the Soprillo is the giant and hits like one. The enemy is a marble: it only tickles, and needs a whole turn for one square.",
        ),
        Move::new(
            "SMALL WORLD",
            "Live wire closes round the 3 by 3 squares it stands in. For one round the whole floor outside is live: every enemy out there gets a shock now, and another if it ends its turn out there.",
        ),
        Move::new(
            "33 CENTIMETRES",
            "Jumps into the glass ball of an enemy up to 3 squares away and stays inside until its next turn. Nobody can hit it there. Every step of that enemy rattles it. Then the Soprillo pops out like a cork.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

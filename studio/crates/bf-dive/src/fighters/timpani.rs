//! Timpani, the flying saucer: A copper saucer that picks up whatever it likes, you or a piece of the stage, and puts it down again all wrong.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "TIMPANI",
    size: Size::Heavy,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Abduction",
            "Its light picks up a fighter within 2 squares. Then it flies on, up to 3 squares, also over gaps, with that fighter hanging below, and lets go on the big beat: on another enemy's head if it can.",
        ),
        Move::new(
            "HOLY COW",
            "Sucks in an enemy up to 4 squares away and drops it back as a cow. On its next turn the cow can only trot and butt somebody next to it, for half a hit. Then the costume bursts.",
        ),
        Move::new(
            "CROP CIRCLE",
            "Wheat shoots up on 3 by 3 squares round an enemy up to 4 squares away. The light drags it through like a pen and draws a grin; two mallets stamp the eyes. Enemies under the drawing are hit too.",
        ),
        Move::new(
            "MOTHERSHIP",
            "A giant saucer cuts 3 by 3 squares out of the stage, anywhere, and lifts the piece with everybody on it. On the big beat it drops it, turned half round. Every enemy on it is hit; friends land softly.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

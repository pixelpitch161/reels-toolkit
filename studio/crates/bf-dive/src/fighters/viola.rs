//! Viola, the one nobody notices: Nobody ever looks at it, and that is exactly how it gets everybody.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "VIOLA",
    size: Size::Light,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Shoulder tap",
            "Taps an enemy next to it on the far shoulder. The enemy whirls round: if another enemy stands there, the two bump heads. If nobody is there, the Viola whacks it while it looks the wrong way.",
        ),
        Move::new(
            "BEHIND YOU",
            "Slips behind an enemy up to 3 squares away, where nobody can see or hit it. On that enemy's turn it sneaks along behind, then scares it on the big beat. An enemy that is alone searches and hits nobody.",
        ),
        Move::new(
            "MELODY AT LAST",
            "At last it plays the tune, and up to three enemies within 4 squares have to run round one chair to it. On the big beat the music stops. The Viola is already sitting; the others sit down on nothing.",
        ),
        Move::new(
            "VIOLA JOKE",
            "A door lands next to an enemy up to 5 squares away. Knock, knock. The enemy opens it, and the whole viola section storms out, over it and down the row to the end, over every enemy in the way.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

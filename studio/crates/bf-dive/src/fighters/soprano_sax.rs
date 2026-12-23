//! Soprano Sax, the hornets: A tiny green sax whose hornets can be anything: a fist, the edge of the stage, even the sax itself.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SOPRANO SAX",
    size: Size::Light,
    reach: 5,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Hive mind",
            "Its hornets form one giant thing and hit one enemy up to 4 squares away. Next to it: a fist. In a straight line: an arrow, through everybody in it. Anywhere else: a fly swatter, from above.",
        ),
        Move::new(
            "SWELL",
            "One hornet stings an enemy up to 4 squares away, and it swells up until it fills 2 x 2 squares. For two rounds it fits over no bridge, and whatever covers two of its squares hits it twice.",
        ),
        Move::new(
            "BUZZ OFF",
            "The yellow and black stripes round the stage take off: they were hornets all along. On every beat they close in by a square from all sides and drive the enemies to the middle. Big beat: they all sting.",
        ),
        Move::new(
            "TAKE FIVE",
            "Ball and sax burst into five hornets, each on a free square next to an enemy, and all sting. For two rounds each is a fifth of its health and has to be hit by itself. Then they fly together.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

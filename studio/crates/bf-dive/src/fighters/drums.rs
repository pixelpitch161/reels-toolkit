//! Drums, the wind-up monkey: A clockwork monkey with two cymbals and no brakes; whatever it claps, the joke is on you.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "DRUMS",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Clap trap",
            "One spring arm grabs an enemy up to 3 squares away, the other grabs whatever is nearest: a second enemy, something that stands about on the stage, or a tent from the crowd. Then it claps the two together.",
        ),
        Move::new(
            "MONKEY BUSINESS",
            "Throws a banana peel at an enemy up to 4 squares away; it stays stuck underneath. The next time that enemy plays a special, its name comes up, it takes a run, slips and falls flat instead.",
        ),
        Move::new(
            "POP GOES THE...",
            "Throws a jack-in-the-box at an enemy up to 4 squares away. It stays there, and every step an enemy takes turns its crank one note further through Pop Goes the Weasel. Whoever's step is Pop gets the monkey inside.",
        ),
        Move::new(
            "LIGHTS OUT",
            "Claps once, and the light goes out. In the dark all enemies jump on the monkey, but they only get hold of each other, or, all alone, of a tent. Second clap, light on: the monkey sits far away.",
        ),
    ],
};

pub(crate) const MOVES: Option<Moves> = None;

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

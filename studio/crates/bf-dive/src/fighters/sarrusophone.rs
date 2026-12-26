//! Sarrusophone, the skeleton: 66 million years old, huge, scary, and hopelessly badly built.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SARRUSOPHONE",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Short arms",
            "Swings its tiny arms at an enemy up to 2 squares away and can't reach. Tries again. Turns away, ashamed, and the long tail comes round: it sweeps every enemy in half a circle, 2 squares far, off its feet.",
        ),
        Move::new(
            "NO GUTS",
            "Runs up to 5 squares straight on, jaws open, and swallows every enemy in its way. But it is a skeleton: they rattle down over its ribs and fall out behind it.",
        ),
        Move::new(
            "BONE TO PICK",
            "Drops one tiny bone, bends down for it, and falls to pieces: its bones roll away behind every enemy within 4 squares. Then the skull clacks its teeth, and all bones come flying home, right through the enemies.",
        ),
        Move::new(
            "NOT THIS TIME",
            "The meteor comes back, straight at the dinosaur. This time it is ready: its tail bats it away along any of the eight lines, through every enemy there, and it blows up under the last one, 3 by 3 squares.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(near, ability),
    Act::Foe(near, lv2),
    Act::Foe(near, lv3),
    Act::Foe(near, low),
]);

/// What its moves leave on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

// (plain hits, until its moves are built)

fn near(fight: &Fight, me: usize) -> Heads {
    fight.near(me, 4)
}

fn ability(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.0);
}

fn lv2(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.5);
}

fn lv3(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.9);
}

fn low(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 2.5);
}

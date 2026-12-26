//! Bass Trombone, the stone guest: a marble statue with perfect manners, arranging your funeral while you are still fighting.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS TROMBONE",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Condolences",
            "Hangs a stone wreath round an enemy up to 4 squares away. It wobbles round it like a dropped coin, lower and faster, knock, knock, and claps down flat. Climbing out costs it one step of its next walk.",
        ),
        Move::new(
            "PAPER BEATS ROCK",
            "Plays rock, paper, scissors with an enemy up to 5 squares away, but only has a stone fist. The enemy shows paper, wins and hops for joy. The fist, 2 by 2 squares big, falls on it anyway, and on whoever is beside it.",
        ),
        Move::new(
            "FUNERAL MARCH",
            "Four little stone men lift an enemy up to 4 squares away into a coffin and dance off with it: two squares now, three more instead of its next walk, bumping into its friends. Then they drop it. It may still hit.",
        ),
        Move::new(
            "STONE GUEST",
            "A hooded statue stands at the edge farthest from one enemy. Nobody sees it move, but after every big beat it is half as far away. Behind its guest it closes its arms. It comes even if the Bass Trombone is out.",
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

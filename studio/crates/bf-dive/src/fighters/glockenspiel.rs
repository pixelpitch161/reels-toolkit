//! Glockenspiel, one tiny tap: ting. A pause. Then something far, far too big arrives.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "GLOCKENSPIEL",
    size: Size::Light,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Cuckoo",
            "Taps once, very gently. Behind an enemy, at the end of its row, a little door opens, and a giant cuckoo shoots out and pecks the first enemy there. Every time it is an hour later: one peck more, up to four.",
        ),
        Move::new(
            "ROOM SERVICE",
            "A golden hotel bell lands beside an enemy up to 4 squares away. Every enemy who stands or steps beside it has to ring, once a turn, and something falls on its head: a flowerpot, then a bathtub, then the whole hotel.",
        ),
        Move::new(
            "RING THE BELL",
            "The column an enemy stands in, up to 5 squares away, stands up like the strongman's tower at a fair, a golden bell on top. One tiny tap: the enemy shoots up, past everybody hanging on there, ding, and falls all the way down.",
        ),
        Move::new(
            "SNOW GLOBE",
            "Taps on the glass, and the picture zooms out: the whole stage stands in a snow globe. It is shaken, and all enemies tumble about and land hard, deep in the snow. On their next turn they get only one square far.",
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

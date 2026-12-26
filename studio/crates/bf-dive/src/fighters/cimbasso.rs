//! Cimbasso, the falling scenery: everything in this theatre falls down, always on the others, and it is always standing in exactly the right place.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CIMBASSO",
    size: Size::Heavy,
    reach: 1,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "House down",
            "A painted house front stands up behind the Cimbasso and falls right over it, flat on the 3 by 3 squares round it and on every enemy there. Only the Cimbasso is standing exactly where the open window comes down.",
        ),
        Move::new(
            "MIND THE GLASS",
            "Slides a very clean pane of glass, 3 squares wide, into an enemy up to 4 squares away. No enemy can see it: for two rounds whoever walks that way runs flat into it, and its walk is over. The third smack breaks it.",
        ),
        Move::new(
            "WRONG DOOR",
            "Four doors land on free squares. The Cimbasso chases an enemy up to 4 squares away in at one, out at another, twice; the second time it comes out in front. All shut. Then one flies open, right into the enemy's face.",
        ),
        Move::new(
            "INTERMISSION",
            "The red curtain closes in front of the whole stage. It bulges, it rattles, it shakes. When it opens again, all enemies lie in one heap where the Cimbasso wants them, badly hurt. Nobody saw how.",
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

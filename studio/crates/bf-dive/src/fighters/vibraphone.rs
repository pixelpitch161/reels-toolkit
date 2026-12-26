//! Vibraphone, the Sandman: the softest, sleepiest villain: first you go "aww", and then you go "oh no".

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "VIBRAPHONE",
    size: Size::Heavy,
    reach: 4,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Snooze",
            "Sprinkles sand on an enemy up to 4 squares away. Fast asleep it comes walking, its sleep bubble bigger with every step, over gaps, through its own side, right up to the mallet. Bang: the bubble pops.",
        ),
        Move::new(
            "CONTAGIOUS",
            "An enemy up to 4 squares away yawns, and a bag of sand flies into its mouth: its next hit is only half as hard. After every turn the yawn jumps to one of its side nearby who hasn't had it yet. One alone yawns twice.",
        ),
        Move::new(
            "IN YOUR DREAMS",
            "Puts its nightcap on an enemy up to 4 squares away. Its next turn is the best of its life: it smashes the Vibraphone to bits. Then the picture shimmers: it was only a dream, it never moved. The mallet comes down.",
        ),
        Move::new(
            "UNDER THE BED",
            "The stage is a bed, and something lives under it. Two long furry arms reach up, each grabs an enemy, pulls it under and throws it out again. For one round they also grab every enemy who ends its turn at an edge.",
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

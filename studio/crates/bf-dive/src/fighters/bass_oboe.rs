//! Bass Oboe, old Father Time: slow, kind, a hundred years old, and time is always on its side.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS OBOE",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Closing time",
            "It stands in the middle of a clock, whose two hands are 2 squares long. Beat by beat they close from both sides and sweep up every enemy they meet. On the big beat they clap shut, with all of them in between.",
        ),
        Move::new(
            "STEP ON IT",
            "An enemy up to 4 squares away grows a long white beard, and the Bass Oboe steps on it: down it goes. For two rounds it trails behind. Whoever steps on it yanks it down again, until the third time: then it comes off.",
        ),
        Move::new(
            "HAPPY RETURNS",
            "It is the birthday of an enemy up to 5 squares away: a cake in the face. And because time flies, it is its birthday again on each of its next two turns: one candle more, and the cake comes from another side.",
        ),
        Move::new(
            "THE LAST GRAIN",
            "Puts an enemy, from anywhere, into a giant hourglass. It squeezes through the neck, drops onto the nearest one of its side, gets up and turns to go. The music stops. One last grain of sand falls: it weighs a ton.",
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

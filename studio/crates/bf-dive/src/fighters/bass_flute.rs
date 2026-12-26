//! Bass Flute, the gentleman with the umbrella: perfect manners, terrible weather, always for you and never for him.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS FLUTE",
    size: Size::Light,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Pop-up",
            "Politely pokes its closed umbrella into an enemy up to 2 squares away and opens it inside. For a moment that ball is a tent, 3 squares wide with eight points, and every other enemy beside it gets poked.",
        ),
        Move::new(
            "JUST YOU",
            "A small black cloud follows an enemy up to 5 squares away and rains into its glass ball. After four turns, no matter whose, the ball is full and tips over: a hard hit, and the flood hits enemies beside it.",
        ),
        Move::new(
            "TAXI!",
            "Hails a taxi, which races down a row up to 3 squares away. Every enemy in it jumps aside just in time. Then the taxi hits a puddle, and the wave gets every enemy in the rows beside it. The Bass Flute stays dry.",
        ),
        Move::new(
            "CATS AND DOGS",
            "It rains a cat and a dog. The cat clings to an enemy's head, anywhere. The dog races after it and bowls over that enemy and any other in its way. But the cat is already on the next head. Four chases in a row.",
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

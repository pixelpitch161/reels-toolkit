//! Mic, the diva: a spoilt star: it winds you up in its cable, sings you out of your glass, and at the end it drops the mic.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "VOICE",
    size: Size::Light,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Mic swing",
            "Swings its mic on the cable at an enemy up to 3 squares away. The cable winds round it, tighter and tighter, and the mic comes last: bonk. One yank, and the enemy spins off like a top, one square to the side.",
        ),
        Move::new(
            "SING ALONG",
            "The golden karaoke ball hops onto an enemy up to 5 squares away. For one round it goes on hopping, each time onto whoever's turn it is. Enemies get it on the head, its own side bounces one square further.",
        ),
        Move::new(
            "HIGH NOTE",
            "Sings at an enemy up to 4 squares away until its glass ball bursts. Three pieces land beside it. Until it has walked over all three, it stands there bare, and every hit on it counts half more.",
        ),
        Move::new(
            "MIC DROP",
            "A giant mic falls head first onto any enemy, and for one beat the music stops. Then it tips over and rolls round in a circle, over every enemy within 2 squares, and at the end over the first one again.",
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

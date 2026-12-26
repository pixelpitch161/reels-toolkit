//! Contra-Alto Clarinet, the office: the quietest colleague of all, who beats you with queues and stationery and never once looks up.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "CONTRA-ALTO CLARINET",
    size: Size::Medium,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Rubber stamp",
            "Grabs an enemy up to 2 squares away as its rubber stamp and thumps it down three times, each time a square further, in any direction, also on other enemies' heads. It stays where the last thump was.",
        ),
        Move::new(
            "SEE ATTACHED",
            "Clips an enemy up to 4 squares away to the nearest one of its side with a giant paperclip. For one round, where one walks, the other is dragged along and bangs into it. One alone drags a filing cabinet.",
        ),
        Move::new(
            "TAKE A NUMBER",
            "Red belts on golden posts make a queue round an enemy up to 4 squares away. It spends its whole next turn walking the zigzag, though nobody else is waiting. At the counter the shutter slams down on it.",
        ),
        Move::new(
            "SHREDDER",
            "The floor turns to paper, and a shredder at one edge pulls it in, row by row, enemies and all, until at least one has gone through. It comes out at the opposite edge, in strips. Its own side holds on to a paperclip.",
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

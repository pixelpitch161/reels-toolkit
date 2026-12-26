//! Alto Clarinet, the chairs: always a chair ready for you, always a better one, and no seat it offers is safe.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "ALTO CLARINET",
    size: Size::Medium,
    reach: 3,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Take a seat",
            "Pushes a chair under an enemy up to 3 squares away, a better one every time. The folding chair snaps shut, the office chair rolls away, the armchair throws it over its back, the sofa swallows it and burps it out.",
        ),
        Move::new(
            "LOOK BOTH WAYS",
            "Plants a red stop sign beside a row. For two rounds every enemy who stands there or steps in has to stop, look left, look right. Then an empty office chair races down the row and knocks it over; its walk is over.",
        ),
        Move::new(
            "ECONOMY CLASS",
            "Plane seats grow out behind it, up to 5 squares in a row, and every enemy there is belted in. It sits in front and leans back: each seat slams into the one behind, harder every time. The last can't lean back.",
        ),
        Move::new(
            "FIRST CHAIR",
            "Sits down on a golden throne. Up to four enemies within 4 squares must run over and carry it two squares, wherever it points. Then it lays one small cushion on top. That is too much: the throne crashes down on them.",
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

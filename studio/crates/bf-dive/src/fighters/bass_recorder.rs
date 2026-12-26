//! Bass Recorder, the tape recorder: it has recorded the whole fight, and now you get it back.

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "BASS RECORDER",
    size: Size::Medium,
    reach: 9,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Playback",
            "Plays back the last walk of any enemy: a copy of it made of brown tape takes the same steps and crashes into its back. The further it walked, the harder. If it stood still, the copy falls on its head.",
        ),
        Move::new(
            "FAST FORWARD",
            "Winds on an enemy up to 5 squares away. Its next turn runs at double speed, without brakes: always six squares, past everything it wanted, bumping whoever is in the way. It strikes from wherever it ends up.",
        ),
        Move::new(
            "TAPE SALAD",
            "A cassette bursts over 3 by 3 squares, up to 4 away. The tape sticks to every enemy there, wherever it walks. A round later a giant pencil winds it all up into one fat ball, enemies included, and slams it down.",
        ),
        Move::new(
            "GREATEST HITS",
            "The three hardest hits of this whole fight land again, all on one enemy, anywhere. The tape drags it from one to the next, and brown copies of the fighters who made them are waiting there.",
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

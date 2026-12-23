//! For the fighters' own tests: a few of them on an empty stage, one move at a time.

use bf_core::rng::Generator;

use crate::clock::Clock;
use crate::kit::Slot;
use crate::lineup::{Kind, Start};
use crate::moves::Aim;
use crate::record::{Cause, Event, What};
use crate::setup::{Pick, Setup};
use crate::stage::{At, Sq, StageMap};
use crate::state::Fight;
use crate::tape::Tape;

/// Fighters on an empty stage of 7 by 7, in the turn of the first of them: who, and on which square. Two of them are a
/// duel, and four are two teams, side by side.
pub(crate) fn on_stage(who: &[(&str, (i8, i8))]) -> Fight {
    let names: Vec<String> = who.iter().map(|w| w.0.to_string()).collect();
    let kind = if who.len() == 2 { Kind::Duel } else { Kind::Teams };
    let names: Vec<Vec<String>> = names.chunks(who.len() / 2).map(<[String]>::to_vec).collect();
    let squares = who.iter().map(|w| Sq::new(w.1.0, w.1.1)).collect();
    let (pick, clock) = (Pick::Own(StageMap::square(7)), Clock::of_tempo(118.0));
    let setup = Setup::new(kind, &names, pick, Start::Hand, Some(squares), clock, 1).unwrap();
    let mut fight = Fight::new(&setup, Tape::new(Box::new(Generator::new(1))));
    fight.now.sn = 1;
    (fight.now.hit, fight.now.start) = (4.0, fight.of(0).at);
    fight.set_time(4.0);
    fight
}

/// The square in column `c` and row `r`.
pub(crate) fn q(fight: &Fight, c: i8, r: i8) -> At {
    fight.field.stage.find(Sq::new(c, r)).expect("a square")
}

/// Column and row of `v`.
pub(crate) fn sq(fight: &Fight, v: usize) -> (i8, i8) {
    let s = fight.field.sq(fight.at(v));
    (s.c, s.r)
}

/// `me` plays `slot`, aimed at `aim`, from where it stands. The beats of its turn go by.
pub(crate) fn play_at(fight: &mut Fight, me: usize, slot: Slot, aim: Aim) {
    assert!(
        fight.act(me, slot).aims(fight, me).contains(&aim),
        "{aim:?} is no aim of {slot:?}"
    );
    fight.beats(me, 3);
    fight.set_time(fight.now.hit);
    fight.play(me, slot, aim);
    fight.beats(me, 4);
}

/// The same, aimed at the first thing it can be aimed at.
pub(crate) fn play(fight: &mut Fight, me: usize, slot: Slot) {
    let aim = fight.act(me, slot).aims(fight, me)[0];
    play_at(fight, me, slot, aim);
}

/// `me` has a turn in which it only walks over `path`, column and row of every square: all that goes with a turn happens.
pub(crate) fn walks(fight: &mut Fight, me: usize, path: &[(i8, i8)]) {
    fight.now.sn += 1;
    fight.now.hit += 4.0;
    fight.set_time(fight.now.hit - 3.0);
    fight.start_turn(me);
    let path = path.iter().map(|&(c, r)| q(fight, c, r)).collect();
    fight.walk(me, path, 0.0, None);
    fight.beats(me, 4);
    fight.end_turn(me);
}

pub(crate) fn log(fight: &Fight) -> &[Event] {
    fight.tape.as_ref().unwrap().written()
}

/// What took health off `v` so far, and how much.
pub(crate) fn losses(fight: &Fight, v: usize) -> Vec<(Cause, u16)> {
    let its = |e: &Event| match e.what {
        What::Hurt { who, dmg, from, .. } if who == v => Some((from, dmg)),
        _ => None,
    };
    log(fight).iter().filter_map(its).collect()
}

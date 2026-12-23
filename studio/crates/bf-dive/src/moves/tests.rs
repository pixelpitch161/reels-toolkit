use bf_core::rng::Generator;

use super::*;
use crate::clock::Clock;
use crate::kit::KITS;
use crate::lineup::{Kind, Start};
use crate::record::{Cause, Event, Guard, How, Lay, Plant, Sign};
use crate::setup::{Pick, Setup};
use crate::stage::{Sq, StageMap};
use crate::state::ThingKind;
use crate::tape::Tape;

#[test]
fn everybody_has_its_moves() {
    for kit in &KITS {
        for (act, slot) in acts(kit.key).iter().zip(Slot::ALL) {
            let guard = matches!(act, Act::Guard(_));
            assert_eq!(guard, kit.mv(slot).guard, "{} {slot:?}", kit.key);
        }
    }
}

/// Fighters on an empty stage of 7 by 7, in the turn of the first of them: who, and on which square. Two of them are a
/// duel, and four are two teams, side by side.
fn on_stage(who: &[(&str, (i8, i8))]) -> Fight {
    let names: Vec<String> = who.iter().map(|w| w.0.to_string()).collect();
    let kind = if who.len() == 2 { Kind::Duel } else { Kind::Teams };
    let names: Vec<Vec<String>> = names.chunks(who.len() / 2).map(<[String]>::to_vec).collect();
    let squares = who.iter().map(|w| Sq::new(w.1.0, w.1.1)).collect();
    let (pick, clock) = (Pick::Own(StageMap::square(7)), Clock::of_tempo(118.0));
    let setup = Setup::new(kind, &names, pick, Start::Hand, Some(squares), clock, 1).unwrap();
    let mut fight = Fight::new(&setup, Tape::new(Box::new(Generator::new(1))));
    (fight.now.sn, fight.now.hit) = (1, 4.0);
    fight.set_time(4.0);
    fight
}

/// `me` plays `slot`, aimed at the first thing it can be aimed at.
fn play(fight: &mut Fight, me: usize, slot: Slot) {
    let aim = fight.act(me, slot).aims(fight, me)[0];
    fight.play(me, slot, aim);
}

/// Where somebody stands.
fn sq(fight: &Fight, v: usize) -> (i8, i8) {
    let s = fight.field.sq(fight.at(v));
    (s.c, s.r)
}

fn log(fight: &Fight) -> &[Event] {
    fight.tape.as_ref().unwrap().written()
}

/// What took health off `v` so far, and how much.
fn losses(fight: &Fight, v: usize) -> Vec<(Cause, u16)> {
    let its = |e: &Event| match e.what {
        What::Hurt { who, dmg, from, .. } if who == v => Some((from, dmg)),
        _ => None,
    };
    log(fight).iter().filter_map(its).collect()
}

#[test]
fn shed_skin_slips_two_squares_away() {
    let mut fight = on_stage(&[("OPHICLEIDE", (3, 3)), ("TUBA", (3, 4))]);
    play(&mut fight, 0, Slot::Lv2);
    let (c, r) = sq(&fight, 0);
    assert_eq!((c - 3).abs().max((r - 3).abs()), 2, "{:?}", (c, r));
    // (its snake still catches the other one from there, and the next hit only gets the skin)
    assert_eq!(losses(&fight, 1).len(), 1);
    assert_eq!(fight.hit(1, 0, 1.0), 0);
    assert!(fight.hit(1, 0, 1.0) == 0 && fight.hit(1, 0, 1.0) == 0);
    fight.now.sn += 1;
    assert!(fight.hit(1, 0, 1.0) > 0);
}

#[test]
fn whoever_comes_next_to_hot_pipes_catches_fire() {
    let mut fight = on_stage(&[
        ("CONTRABASSOON", (0, 0)),
        ("FLUTE", (4, 0)),
        ("HARP", (6, 6)),
        ("OBOE", (6, 5)),
    ]);
    fight.sign(0, Sign::Hot, 2, 0);
    let path = [(3, 0), (2, 0)].map(|(c, r)| fight.field.stage.find(Sq::new(c, r)).unwrap());
    fight.walk(2, path.into_iter().collect(), 0.0, None);
    assert_eq!(fight.of(2).burn, 0, "still two squares away");
    fight.push_exactly(2, fight.toward(2, 0), 1, How::Push);
    fight.put(1, fight.field.stage.find(Sq::new(0, 1)).unwrap(), How::Fly);
    assert_eq!((sq(&fight, 2), fight.of(2).burn), ((1, 0), 3));
    assert_eq!(fight.of(1).burn, 0, "its own side");
}

#[test]
fn a_record_hum_reaches_three_squares() {
    let mut fight = on_stage(&[("SUB-CONTRABASS SAX", (0, 0)), ("TUBA", (3, 0))]);
    assert!(fight.act(0, Slot::Ability).aims(&fight, 0).is_empty());
    play(&mut fight, 0, Slot::Lv3);
    fight.end_turn(0);
    for left in [2, 1] {
        assert_eq!(fight.of(0).record, left);
        play(&mut fight, 0, Slot::Ability);
        fight.end_turn(0);
    }
    assert_eq!(losses(&fight, 1).len(), 3);
    assert!(fight.act(0, Slot::Ability).aims(&fight, 0).is_empty());
}

#[test]
fn a_weak_hit_waits_for_the_next_hit() {
    let mut fight = on_stage(&[("CORNET", (0, 0)), ("TUBA", (1, 0))]);
    play(&mut fight, 0, Slot::Ability);
    fight.sign(1, Sign::Freeze, 1, 0);
    fight.skip_turn(1);
    assert_eq!(fight.of(1).weak, 0.5, "it hasn't hit anybody yet");
    play(&mut fight, 1, Slot::Ability);
    fight.end_turn(1);
    assert_eq!(fight.of(1).weak, 1.0);
}

#[test]
fn what_hurts_one_end_of_a_cable_hurts_the_other() {
    let mut fight = on_stage(&[("SYNTH", (0, 0)), ("HORN", (6, 6)), ("TUBA", (2, 0)), ("HARP", (3, 0))]);
    fight.plug_in(0, 2, 3, true);
    fight.hurt(2, 40.0, None, Cause::Burn);
    assert_eq!(losses(&fight, 3), [(Cause::Link, 20)]);
    // Until the Synth has hit again, not only had a turn.
    fight.now.sn += 4;
    fight.end_turn(0);
    assert!(fight.of(2).cable.is_some());
    play(&mut fight, 0, Slot::Ability);
    fight.now.sn += 1;
    play(&mut fight, 0, Slot::Lv2);
    fight.end_turn(0);
    assert!(fight.of(2).cable.is_none() && fight.of(3).cable.is_none());
}

#[test]
fn nothing_hurts_who_is_folded_shut() {
    let mut fight = on_stage(&[
        ("ACCORDION", (3, 3)),
        ("CELLO", (6, 6)),
        ("TUBA", (4, 3)),
        ("HARP", (0, 0)),
    ]);
    play(&mut fight, 0, Slot::Lv3);
    for from in [Cause::Link, Cause::Sustain, Cause::Bumper] {
        assert_eq!(fight.hurt(0, 50.0, None, from), 0, "{from:?}");
    }
    assert_eq!(fight.pierce(2, 0, 1.0), 0);
}

#[test]
fn the_mountain_king_runs_from_one_to_the_next() {
    let mut fight = on_stage(&[
        ("BASSOON", (0, 3)),
        ("HARP", (0, 0)),
        ("TUBA", (2, 3)),
        ("OBOE", (5, 3)),
    ]);
    play(&mut fight, 0, Slot::Low);
    let runs = log(&fight).iter().filter(|e| {
        matches!(
            e.what,
            What::Move {
                who: 0,
                how: How::Run,
                ..
            }
        )
    });
    assert_eq!(runs.count(), 7);
    let kicks: Vec<usize> = [2, 3].map(|v| losses(&fight, v).len()).to_vec();
    assert_eq!(kicks, [4, 3]);
}

#[test]
fn who_goes_out_over_its_own_attack_stops_there() {
    let mut fight = on_stage(&[
        ("UKULELE", (0, 0)),
        ("HARP", (0, 6)),
        ("BASS SAX", (1, 0)),
        ("TUBA", (2, 0)),
    ]);
    fight.sign(3, Sign::Shield(Guard::Back), 1, 3);
    fight.hurt(0, 999.0, None, Cause::Burn);
    // Its wave hits the nearest one last, but it is batted back by the one before that.
    let before = log(&fight).len();
    let wave = Aim::Way(fight.toward(0, 2));
    fight.play(0, Slot::Ability, wave);
    assert!(!fight.alive(0));
    assert_eq!(losses(&fight, 2), [], "its hit came later");
    let after = &log(&fight)[before..];
    assert!(
        matches!(after.last().unwrap().what, What::Out { who: 0, .. }),
        "{after:?}"
    );
    assert!(fight.lies(fight.at(2)).is_none(), "no wet floor");
}

#[test]
fn what_a_fighter_keeps_up_ends_when_it_goes_out() {
    let mut fight = on_stage(&[
        ("ORGAN", (0, 0)),
        ("HARP", (0, 6)),
        ("BASS SAX", (1, 0)),
        ("TUBA", (2, 0)),
    ]);
    fight.sign(1, Sign::Arch, 0, 0);
    fight.sign(2, Sign::Mark, 0, 0);
    fight.hold(0, 3);
    fight.plant(0, ThingKind::Echo { row: None, until: 9 }, 0.8);
    fight.hurt(0, 1000.0, Some(2), Cause::Hit);
    let x = [1, 2, 3].map(|v| *fight.of(v));
    assert!(x[0].arch.is_none() && x[1].mark.is_none() && x[2].stuck == 0);
    assert!(fight.things.is_empty());
    let ended = |what: What| log(&fight).iter().any(|e| e.what == what);
    let what = Plant::Echo { sq: None };
    assert!(ended(What::Gone { by: 0, what }));
    for (who, sign) in [(1, Sign::Arch), (2, Sign::Mark), (3, Sign::Stuck)] {
        assert!(ended(What::Off { who, sign }), "{sign:?}");
    }
}

#[test]
fn nobody_lands_on_somebody() {
    let mut fight = on_stage(&[("TENOR SAX", (0, 0)), ("TUBA", (3, 3))]);
    fight.put(0, fight.at(1), How::Dive);
    assert_eq!(fight.apart(0, 1), 1);
    fight.now.hitting = true;
    fight.hurt(1, 1000.0, Some(0), Cause::Hit);
    let there = sq(&fight, 1);
    fight.put(1, 0, How::Push);
    assert_eq!((sq(&fight, 1), fight.who(0)), (there, None));
}

#[test]
fn a_fifth_bumper_takes_the_first_ones_place() {
    let mut fight = on_stage(&[("BASS SAX", (3, 3)), ("TUBA", (5, 3))]);
    for (sn, c) in [(1, 6), (2, 0), (3, 1), (4, 2)] {
        fight.now.sn = sn;
        let q = fight.field.stage.find(Sq::new(c, 6)).unwrap();
        fight.lay(0, Lay::Bumper, [q], 9);
    }
    fight.now.sn = 5;
    play(&mut fight, 0, Slot::Ability);
    let first = What::Clear {
        sq: vec![Sq::new(6, 6)],
    };
    assert!(log(&fight).iter().any(|e| e.what == first));
    let bumpers = (0..49).filter(|&q| fight.lies(q).is_some_and(|l| l.what == Lay::Bumper));
    assert_eq!(bumpers.count(), 4);
}

#[test]
fn a_wall_stops_the_pick() {
    let mut fight = on_stage(&[("BASS GUITAR", (3, 3)), ("TUBA", (5, 5))]);
    let across = |fight: &Fight| {
        fight
            .act(0, Slot::Ability)
            .aims(fight, 0)
            .contains(&Aim::Way(fight.toward(0, 1)))
    };
    assert!(across(&fight));
    let between = fight.field.stage.find(Sq::new(4, 4)).unwrap();
    fight.wall(1, [between]);
    assert!(!across(&fight));
}

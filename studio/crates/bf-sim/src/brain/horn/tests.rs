//! Scripted fights for the Horn's second form: the jet's bar and its burn, the backdraft, the rocket rip's three
//! dashes, FLASHOVER's shrinking safe circle and its name, and that the starter Horn is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::specials::{BACK_HALF, BACK_REACH, FLASH_R0, FLASH_R1};
use super::*;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// HORN and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(
        parse_roster(include_str!("../../../../bf-content/data/roster_dev.json")).expect("the dev roster loads"),
    );
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find("HORN"), find(other)]
}

/// A rework fight with the HORN (left) in the form `form`.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(form), Value::Int(1)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(1)),
            ("forms".to_string(), forms),
        ]))
        .unwrap();
    setup
}

/// Puts the two balls down, at rest.
fn place(f: &mut Fight, horn: V2, enemy: V2) {
    f.balls[0].p = horn;
    f.balls[0].v = [0.0, 0.0];
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// The form's own steps and sixteenths for `secs`, from sixteenth `k16`, with the enemy held at `enemy` when given.
/// No ball moves by itself here. The next sixteenth.
fn run(f: &mut Fight, secs: f64, mut k16: i64, enemy: Option<V2>) -> i64 {
    let dt = f.rules.dt;
    let s16 = f.rules.beat / 4.0;
    let mut next = f.t;
    for _ in 0..(secs / dt).round() as usize {
        if let Some(p) = enemy {
            f.balls[1].p = p;
        }
        if f.t >= next - 1e-9 {
            tick(f, 0, k16);
            k16 += 1;
            next += s16;
        }
        step(f, 0, dt);
        f.t += dt;
    }
    k16
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
}

fn of_kind<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn count(events: &[Event], kind: &str) -> usize {
    of_kind(events, kind).len()
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        Value::Int(i) => *i as f64,
        other => panic!("{other:?} is not a number"),
    }
}

/// What a hit took, against what the form's number gives in this fight.
fn took(f: &Fight, hit: &Event, dmg: f64) {
    assert!(
        (num(&hit.fields[2]) - dmg * f.rules.dmg_scale).abs() < 1e-9,
        "{:?}",
        hit.fields
    );
}

#[test]
fn only_a_reworked_horn_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false), "the opponent is no horn");
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&rework(&p, 1, FORM + 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form("HORN"), FORM);
    // the three moves this form replaces are the roster's, in their slots
    assert_eq!(p[0].unlock1.kind, AbilityKind::Shield);
    assert_eq!(p[0].unlock2.kind, AbilityKind::Haste);
    assert_eq!(
        (p[0].low.kind.clone(), p[0].low.name.as_str()),
        (AbilityKind::Flick, "FINAL FLICK")
    );
}

#[test]
fn the_starter_horn_fights_as_it_always_did() {
    // a whole fight in form 1 calls its echo and never lights a flame
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, 1), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    for kind in ["flame_on", "fx_fl", "backdraft", "burner", "flash"] {
        assert_eq!(count(&f.events, kind), 0, "{kind}");
    }
    assert!(count(&f.events, "echo_call") > 0);
}

#[test]
fn a_second_form_fight_burns_and_never_calls_an_echo() {
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, FORM), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert_eq!(count(&f.events, "echo_call"), 0);
    assert!(count(&f.events, "flame_on") > 0 && !hits(&f.events, "flame").is_empty());
}

#[test]
fn the_jet_burns_three_beats_rests_one_and_burns_on() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    // the enemy stands in the jet's reach, then out of it
    place(&mut f, [-2.0, 0.0], [0.4, 0.0]);
    let k16 = run(&mut f, 4.0 * beat, 0, Some([0.4, 0.0]));
    let on = of_kind(&f.events, "flame_on");
    let off = of_kind(&f.events, "flame_off");
    assert_eq!((on.len(), off.len()), (1, 1));
    assert!(
        (off[0].t - on[0].t - 3.0 * beat).abs() <= f.rules.dt + 1e-9,
        "three beats of fire"
    );
    let flame = hits(&f.events, "flame");
    assert!(!flame.is_empty(), "it reaches an enemy 2.4 away");
    took(&f, flame[0], DMG_FLAME);
    // the last puffs still fly for their short life after the jet goes out, then nothing while it breathes
    let tail = off[0].t + PUFF_LIFE + f.rules.beat / 4.0;
    assert!(flame.iter().all(|h| h.t < tail), "no fire while it breathes");
    let last = flame.last().expect("a flame").t;
    // out of reach (5 away) the jet touches nothing
    let (n, t_far) = (f.events.len(), f.t);
    f.balls[1].p = [3.4, 3.4];
    run(&mut f, 4.0 * beat, k16, Some([3.4, 3.4]));
    // (the first sixteenth still counts what the last step's puffs touched)
    assert!(hits(&f.events[n..], "flame").iter().all(|h| h.t < t_far + beat / 4.0));
    // what it burnt keeps burning for a beat after the jet is out
    let burns = hits(&f.events, "burn");
    assert!(burns.iter().any(|h| h.t > last && h.t < last + 1.3 * beat));
    assert!(burns.iter().all(|h| h.t < last + 1.3 * beat));
}

#[test]
fn the_backdraft_shuts_the_jet_locks_and_throws() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let enemy = [1.5, 0.0];
    place(&mut f, [-2.0, 0.0], enemy);
    f.brain.horn[0].jet.aim(0.0);
    abilities::trigger(&mut f, 0, Slot::Unlock1);
    assert_eq!(count(&f.events, "backdraft"), 1);
    let t0 = f.t;
    // the special's step comes first, so the jet is shut before the bar's first sixteenth
    let dt = f.rules.dt;
    specials::step(&mut f, 0, dt);
    // a beat and a half of pressure: the jet stays shut and nothing burns
    let k16 = run(&mut f, 1.6 * beat, 0, Some(enemy));
    assert_eq!(count(&f.events, "flame_on"), 0, "the hand is in the bell");
    let lock = of_kind(&f.events, "bd_lock");
    assert_eq!(lock.len(), 1);
    assert!((lock[0].t - t0 - 1.5 * beat).abs() <= f.rules.dt + 1e-9);
    run(&mut f, 0.5 * beat, k16, Some(enemy));
    let go = of_kind(&f.events, "bd_go");
    assert_eq!(go.len(), 1);
    assert!((go[0].t - t0 - 2.0 * beat).abs() <= f.rules.dt + 1e-9);
    assert_eq!((num(&go[0].fields[4]), num(&go[0].fields[5])), (BACK_REACH, BACK_HALF));
    assert_eq!(go[0].fields[6], Value::Int(1));
    let hit = hits(&f.events, "backdraft");
    assert_eq!(hit.len(), 1);
    took(&f, hit[0], 15.0 * TUNE);
    // thrown: the enemy flies away from the bell, toward a rope that counts
    assert!(f.balls[1].v[0] > 0.0 && f.balls[1].boost > 0.0);
    assert!(f.flick.rope[0].is_some());
}

#[test]
fn the_rocket_rip_dashes_three_times_each_shown_first() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    place(&mut f, [-2.5, 0.0], [1.0, 0.0]);
    abilities::trigger(&mut f, 0, Slot::Unlock2);
    assert_eq!(count(&f.events, "burner"), 1);
    // the enemy stands where the first lane goes, then steps aside
    run(&mut f, 8.0 * beat, 0, None);
    let locks = of_kind(&f.events, "rip_lock");
    let goes = of_kind(&f.events, "burner_go");
    assert_eq!((locks.len(), goes.len()), (3, 3), "three dashes");
    for (l, g) in locks.iter().zip(&goes) {
        assert!(g.t > l.t + 0.3 * beat, "each lane is shown before it goes");
    }
    // at most one ram a dash, each for the ram's damage, and a trail behind
    let rams = hits(&f.events, "ram");
    assert!(!rams.is_empty() && rams.len() <= 3);
    took(&f, rams[0], 7.0 * TUNE);
    let mut dashes: Vec<i64> = rams.iter().map(|h| num(&h.fields[6]) as i64).collect();
    dashes.dedup();
    assert_eq!(dashes.len(), rams.len());
    assert!(count(&f.events, "patch") > 5);
    assert_eq!(count(&f.events, "burner_off"), 3, "it is over");
}

#[test]
fn flashover_burns_only_outside_its_shrinking_circle_and_has_its_name() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    place(&mut f, [0.0, 0.0], [0.0, 1.0]);
    abilities::trigger(&mut f, 0, Slot::Low);
    let ability = of_kind(&f.events, "ability");
    assert_eq!(
        ability[0].fields[1],
        Value::Str(LOW_NAME.to_string()),
        "shown as FLASHOVER"
    );
    let flash = of_kind(&f.events, "flash");
    assert_eq!(
        (num(&flash[0].fields[5]), num(&flash[0].fields[6])),
        (FLASH_R0, FLASH_R1)
    );
    // inside the last circle all the way: never burnt
    let k16 = run(&mut f, 9.0 * beat, 0, Some([0.0, 1.0]));
    assert!(hits(&f.events, "flashover").is_empty());
    // a new one, the enemy at 3: safe while the circle is wider, burnt once it has shrunk past it
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], [3.0, 0.0]);
    abilities::trigger(&mut f, 0, Slot::Low);
    let t0 = f.t;
    f.brain.horn[0].jet.over.shut = true;
    run(&mut f, 9.0 * beat, k16, Some([3.0, 0.0]));
    let burnt = hits(&f.events, "flashover");
    assert!(!burnt.is_empty());
    // the circle is 3.1 wide after (4.4 - 3.1) / (4.4 - 1.45) of the burning in
    let edge = t0 + beat + 4.0 * beat * (FLASH_R0 - 3.1) / (FLASH_R0 - FLASH_R1);
    assert!(
        burnt
            .iter()
            .all(|h| h.t >= edge - f.rules.dt && h.t < t0 + 9.0 * beat + 1e-6)
    );
}

#[test]
fn the_starter_horns_low_move_keeps_its_name() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, 1), false);
    let _sched = Schedule::new(&mut f);
    abilities::trigger(&mut f, 0, Slot::Low);
    let ability = of_kind(&f.events, "ability");
    assert_eq!(ability[0].fields[1], Value::Str("FINAL FLICK".to_string()));
}

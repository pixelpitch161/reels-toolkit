//! Scripted fights for the Piccolo's second form: the bank shot, birdsong, the echo canon, the shattered floor, and
//! that the starter Piccolo is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::specials::{BIRDS, SHF_GLAZE, SHF_HOLD, SHF_SWEEP};
use super::*;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// PICCOLO and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(
        parse_roster(include_str!("../../../../bf-content/data/roster_new.json")).expect("the new roster loads"),
    );
    all.extend(
        parse_roster(include_str!("../../../../bf-content/data/roster_dev.json")).expect("the dev roster loads"),
    );
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find("PICCOLO"), find(other)]
}

/// A rework fight with the PICCOLO (left) in the form `form`.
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
fn place(f: &mut Fight, me: V2, enemy: V2) {
    f.balls[0].p = me;
    f.balls[0].v = [0.0, 0.0];
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// The form's own steps for `secs`, with the enemy held at `enemy` and the Piccolo held still.
fn run(f: &mut Fight, secs: f64, me: V2, enemy: V2) {
    let dt = f.rules.dt;
    for _ in 0..(secs / dt).round() as usize {
        place(f, me, enemy);
        step(f, 0, dt);
        f.t += dt;
    }
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
}

fn count(events: &[Event], kind: &str) -> usize {
    events.iter().filter(|e| e.kind == kind).count()
}

#[test]
fn only_a_reworked_piccolo_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false), "the opponent is no piccolo");
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&rework(&p, 1, FORM + 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form("PICCOLO"), FORM);
}

#[test]
fn the_starter_piccolo_fights_as_it_always_did() {
    // a whole fight in form 1 fires its needles and none of this form's moves
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, 1), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(f.events.iter().all(|e| !e.kind.starts_with("pc_")));
    assert!(count(&f.events, "needle") > 0);
}

#[test]
fn a_second_form_fight_banks_its_shots() {
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, FORM), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(count(&f.events, "pc_ready") > 3 && count(&f.events, "pc_proj") > 3);
    assert!(count(&f.events, "pc_bounce") > 0);
    assert_eq!(count(&f.events, "needle"), 0, "the needles are off");
    assert!(!hits(&f.events, "shot").is_empty());
}

#[test]
fn a_shot_aims_for_a_beat_and_pierces_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let (me, enemy) = ([-2.0, -1.0], [1.5, 1.0]);
    run(&mut f, 1.9 * beat, me, enemy);
    // one shot a beat, after a beat of aiming
    let shots: Vec<&Event> = f.events.iter().filter(|e| e.kind == "pc_proj").collect();
    assert_eq!(shots.len(), 1);
    assert!((shots[0].t - beat).abs() < 2.0 * f.rules.dt, "fired at {}", shots[0].t);
    // a shot pierces once, though it flies on through the enemy and off the ropes
    run(&mut f, 1.5, me, enemy);
    let mut ids: Vec<&Value> = f
        .events
        .iter()
        .filter(|e| e.kind == "pc_hit")
        .map(|e| &e.fields[1])
        .collect();
    let n = ids.len();
    ids.dedup();
    assert!(n > 1 && ids.len() == n, "each shot hits once");
}

#[test]
fn birdsong_sends_six_birds_diving_by_turns() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let (me, enemy) = ([-2.0, 0.0], [1.0, 0.0]);
    place(&mut f, me, enemy);
    let slot = [Slot::Unlock1, Slot::Unlock2, Slot::Low]
        .into_iter()
        .find(|s| s.of(f.balls[0].cfg).kind == AbilityKind::Haste)
        .expect("the PICCOLO has TRILL");
    abilities::trigger(&mut f, 0, slot);
    run(&mut f, 7.0 * beat, me, enemy);
    assert_eq!(count(&f.events, "pb_flock"), 1);
    let dives = count(&f.events, "pb_dive");
    assert!(dives >= BIRDS as usize && dives <= 12, "{dives} dives");
    assert!(!hits(&f.events, "peck").is_empty());
    assert_eq!(count(&f.events, "pb_gone"), 1);
}

#[test]
fn the_echo_canon_sings_four_notes_and_the_ropes_answer() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let (me, enemy) = ([-1.0, 0.0], [1.5, 0.5]);
    place(&mut f, me, enemy);
    let slot = [Slot::Unlock1, Slot::Unlock2, Slot::Low]
        .into_iter()
        .find(|s| s.of(f.balls[0].cfg).kind == AbilityKind::OverBand)
        .expect("the PICCOLO has OVER THE BAND");
    abilities::trigger(&mut f, 0, slot);
    run(&mut f, 6.0 * beat, me, enemy);
    assert_eq!(count(&f.events, "pec_note"), 4);
    let echoes = hits(&f.events, "echo");
    assert!(
        echoes.len() > 4,
        "the rings and some of their echoes land: {}",
        echoes.len()
    );
    assert!(echoes.len() <= 20, "each ring and echo once: {}", echoes.len());
}

#[test]
fn the_shattered_floor_cracks_lights_and_breaks_with_a_stun() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let (me, enemy) = ([-2.0, -2.0], [1.0, 1.2]);
    place(&mut f, me, enemy);
    let slot = [Slot::Unlock1, Slot::Unlock2, Slot::Low]
        .into_iter()
        .find(|s| s.of(f.balls[0].cfg).kind == AbilityKind::Shatter)
        .expect("the PICCOLO has GLASS SHATTER");
    abilities::trigger(&mut f, 0, slot);
    let total = (SHF_GLAZE + SHF_SWEEP + SHF_HOLD) * beat;
    run(&mut f, total + 0.1, me, enemy);
    assert_eq!(count(&f.events, "pgf_glass"), 1);
    assert_eq!(count(&f.events, "pgf_blow"), 3);
    assert!(count(&f.events, "pgf_path") > 20, "the floor cracks all over");
    let brk = f
        .events
        .iter()
        .find(|e| e.kind == "pgf_break")
        .expect("the floor breaks");
    assert!((brk.t - total).abs() < 2.0 * f.rules.dt);
    assert_eq!(hits(&f.events, "shatter_floor").len(), 1);
    assert!(f.balls[1].stun > 0.0, "the break stuns");
}

//! Scripted fights for the ACOUSTIC's second form: the guitars and what is in them, the three specials with their shown names, the
//! pick, and that the starter ACOUSTIC is left alone.

use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// ACOUSTIC and an opponent from the rosters.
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
    [find(NAME), find(other)]
}

/// A rework fight with the ACOUSTIC (left) in the form `form`.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(form), Value::Int(1)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .unwrap();
    setup
}

/// `secs` of a fight against `other`, his special in `slot` (if any) fired at two seconds; nobody ever leaves the ring.
fn fight(other: &str, seed: u64, form: i64, slot: Option<Slot>, secs: f64) -> Vec<Event> {
    let p = pair(other);
    let mut f = testing::fight(&rework(&p, seed, form), false);
    let mut sched = Schedule::new(&mut f);
    let mut fired = slot.is_none();
    while f.t < secs {
        if let (false, true, Some(slot)) = (fired, f.t >= 2.0, slot) {
            fired = true;
            abilities::trigger(&mut f, 0, slot);
        }
        sched.step(&mut f);
        for b in &f.balls {
            assert!(
                b.p[0].is_finite() && b.p[0].abs() < 3.2 && b.p[1].abs() < 3.2,
                "{other}: {:?} at {}",
                b.p,
                f.t
            );
        }
    }
    f.events
}

fn count(events: &[Event], kind: &str) -> usize {
    events.iter().filter(|e| e.kind == kind).count()
}

/// Field `i` (3: the first after the fighter) of every `kind`.
fn all(events: &[Event], kind: &str, i: usize) -> Vec<i64> {
    events.iter().filter(|e| e.kind == kind).map(|e| e.i(i)).collect()
}

/// The names the fight's `ability` events show for fighter 0.
fn shown(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .filter(|e| e.kind == "ability" && e.fields.first() == Some(&Value::Int(0)))
        .filter_map(|e| match e.fields.get(1) {
            Some(Value::Str(s)) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn only_a_reworked_acoustic_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false));
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
}

#[test]
fn the_starter_acoustic_fights_as_it_always_did() {
    let ev = fight("TRUMPET", 3, 1, None, 20.0);
    let mine = ["ag_", "agt_", "agf_", "agl_"];
    assert!(ev.iter().all(|e| !mine.iter().any(|p| e.kind.starts_with(p))));
    for name in shown(&ev) {
        assert!(["CAPO", "FINGERPICK", "BIG STRUM"].contains(&name.as_str()), "{name}");
    }
}

#[test]
fn every_guitar_has_its_price_and_something_in_it() {
    let ev = fight("TARGET DUMMY", 2, FORM, None, 40.0);
    let smashed: Vec<i64> = ev
        .iter()
        .filter(|e| e.kind == "ag_smash" && e.i(6) != 0)
        .map(|e| e.i(3))
        .collect();
    assert!(smashed.len() >= 6, "{} guitars in 40 seconds", smashed.len());
    assert_eq!(&smashed[..3], &[smash::TWENTY, smash::NINETY_NINE, smash::GOLD]);
    let dropped = all(&ev, "ag_drop", 3);
    assert!(
        dropped.len() >= 5 && dropped.windows(2).all(|w| w[0] != w[1]),
        "{dropped:?}"
    );
    // it is worn, strummed on, and thrown away with its wearer
    assert!(count(&ev, "ag_strum") >= 6);
    assert!(count(&ev, "ag_sling") >= 3 && count(&ev, "ag_burst") >= 3);
    // and nobody has seen the pick
    assert_eq!(all(&ev, "ag_strum", 7).iter().sum::<i64>(), 0);
}

#[test]
fn just_tuning_ends_with_one_turn_too_many() {
    let ev = fight("TARGET DUMMY", 1, FORM, Some(Slot::Unlock1), 14.0);
    assert!(shown(&ev).contains(&bf_core::roster::JUST_TUNING.to_string()));
    assert_eq!(
        all(&ev, "agt_crank", 3)[..4],
        [0, 1, 2, 3],
        "sharp, flat, right, one more"
    );
    assert!(count(&ev, "agt_more") >= 1 && count(&ev, "agt_pling") >= 1);
}

#[test]
fn press_f_buzzes_before_it_is_clean() {
    // (the dummy stands still, so the first finger always finds it: eight fights with somebody who walks)
    let (mut clean, mut buzzed) = (0, 0);
    for seed in 1..=8 {
        let ev = fight("TRUMPET", seed, FORM, Some(Slot::Unlock2), 12.0);
        assert!(shown(&ev).contains(&bf_core::roster::PRESS_F.to_string()));
        assert_eq!(all(&ev, "agf_finger", 3).first(), Some(&(grip::ORDER[0] as i64)));
        let at = |kind: &str| ev.iter().find(|e| e.kind == kind).map(|e| e.t);
        if let (Some(a), Some(b)) = (at("agf_buzz"), at("agf_clean")) {
            assert!(a < b, "it is wrong before it is right");
            buzzed += 1;
        }
        clean += count(&ev, "agf_clean");
    }
    assert!(clean >= 5, "{clean} clean chords");
    assert!(buzzed >= 1, "never a buzz");
}

#[test]
fn lost_pick_finds_it_and_from_then_on_he_plays_with_it() {
    let ev = fight("TARGET DUMMY", 1, FORM, Some(Slot::Low), 26.0);
    assert!(shown(&ev).contains(&bf_core::roster::LOST_PICK.to_string()));
    assert_eq!(all(&ev, "agl_shake", 3), [0, 1, 2], "a coin, a sock, a pick (not his)");
    assert_eq!(count(&ev, "agl_wave"), 6, "six strings");
    assert_eq!(all(&ev, "agl_end", 3), [1]);
    let found = ev.iter().find(|e| e.kind == "agl_strum").expect("he strums").t;
    for e in ev.iter().filter(|e| e.kind == "ag_strum") {
        assert_eq!(e.i(7) != 0, e.t > found, "at {}", e.t);
    }
    assert!(ev.iter().any(|e| e.kind == "ag_strum" && e.t > found));
}

#[test]
fn a_fight_replays() {
    let one = || fight("FLUTE", 7, FORM, None, 25.0);
    let (a, b) = (one(), one());
    assert_eq!(a.len(), b.len());
    assert!(
        a.iter()
            .zip(&b)
            .all(|(a, b)| a.kind == b.kind && a.t == b.t && a.fields == b.fields)
    );
}

#[test]
fn he_leaps_in_one_arc_whoever_runs_from_him() {
    // (seeds in which the enemy runs along the ropes: he used to change his mind about the side in the air, and was there;
    // and in one special of seven he was beside the enemy at once instead of where he had come down)
    for seed in 1..=60 {
        let p = pair("PIANO");
        let mut f = testing::fight(&rework(&p, seed, FORM), false);
        let mut sched = Schedule::new(&mut f);
        let mut was = f.balls[0].p;
        while f.t < 45.0 {
            sched.step(&mut f);
            let far = geom::norm(geom::sub(f.balls[0].p, was));
            assert!(far < 0.6, "seed {seed}: {far} in one step at {}", f.t);
            was = f.balls[0].p;
        }
    }
}

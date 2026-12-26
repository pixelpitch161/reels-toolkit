//! Scripted fights for the Alto Sax's second form: the afterglow, its three specials and their shown names, and
//! that the starter Alto is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Setup;
use crate::roster::{AbilityKind, FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// ALTO SAX and an opponent from the rosters.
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
    [find("ALTO SAX"), find(other)]
}

/// A rework fight with the ALTO SAX (left) in the form `form`.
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

fn count(events: &[Event], kind: &str) -> usize {
    events.iter().filter(|e| e.kind == kind).count()
}

fn hits(events: &[Event], how: &str) -> usize {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .count()
}

/// A second-form fight against the dummy: `secs` of it, with the special of kind `kind` fired at `at` seconds.
fn special(kind: &AbilityKind, at: f64, secs: f64) -> Vec<Event> {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    let slot = [Slot::Unlock1, Slot::Unlock2, Slot::Low]
        .into_iter()
        .find(|s| &s.of(f.balls[0].cfg).kind == kind)
        .expect("the ALTO SAX has the special");
    let mut fired = false;
    while f.t < secs {
        if !fired && f.t >= at {
            fired = true;
            abilities::trigger(&mut f, 0, slot);
        }
        sched.step(&mut f);
    }
    f.events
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
fn only_a_reworked_alto_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false), "the opponent is no alto");
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&rework(&p, 1, FORM + 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form("ALTO SAX"), FORM);
}

#[test]
fn the_starter_alto_fights_as_it_always_did() {
    // a whole fight in form 1 runs its spotlight and none of this form's moves
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, 1), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(
        f.events
            .iter()
            .all(|e| !["al_", "an_", "au_", "af_"].iter().any(|p| e.kind.starts_with(p)))
    );
    assert!(count(&f.events, "spot") > 0);
    for name in shown(&f.events) {
        assert!(["OCTAVE KEY", "ALTISSIMO", "ENCORE"].contains(&name.as_str()), "{name}");
    }
}

#[test]
fn a_second_form_fight_boxes_them_in_with_its_afterglow() {
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, FORM), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    let boxes = count(&f.events, "al_box");
    assert!(boxes > 1, "{boxes} boxes");
    assert!(count(&f.events, "al_sweep") >= boxes, "a box is swept side by side");
    assert!(count(&f.events, "al_seal") > 0);
    assert_eq!(count(&f.events, "spot"), 0, "the spotlight solo is off");
    assert!(hits(&f.events, "sweep") + hits(&f.events, "stripe") + hits(&f.events, "seal") > 0);
}

#[test]
fn constellation_lights_its_stars_and_fires_a_shooting_star() {
    let ev = special(&AbilityKind::Octave, 2.0, 14.0);
    assert!(shown(&ev).contains(&bf_core::roster::CONSTELLATION.to_string()));
    assert!(!shown(&ev).contains(&"OCTAVE KEY".to_string()));
    assert!(count(&ev, "an_sky") >= 1);
    assert!(count(&ev, "an_star") > 5, "the stars come out one by one");
    assert!(
        count(&ev, "an_shot") >= 1 && count(&ev, "an_land") >= 1,
        "the shooting star leaves the bell and lands"
    );
}

#[test]
fn satellite_circles_up_high_and_lands() {
    let ev = special(&AbilityKind::Altissimo, 2.0, 14.0);
    assert!(shown(&ev).contains(&bf_core::roster::SATELLITE.to_string()));
    assert!(count(&ev, "au_sat") >= 1);
    assert!(count(&ev, "au_col") > 30, "the column is drawn 30 times a second");
    assert!(count(&ev, "au_pulse") > 0);
    assert!(count(&ev, "au_land") >= 1, "it comes back down");
}

#[test]
fn last_dance_lights_eight_beats_of_columns() {
    let ev = special(&AbilityKind::Encore, 2.0, 14.0);
    assert!(shown(&ev).contains(&bf_core::roster::LAST_DANCE.to_string()));
    let floors = count(&ev, "af_floor");
    assert!(floors >= 1);
    assert_eq!(count(&ev, "af_beat"), 8 * floors, "eight patterns a floor");
    assert_eq!(count(&ev, "af_rise"), 8 * floors);
    assert!(count(&ev, "af_hop") > 0, "it hops the dark tiles");
}

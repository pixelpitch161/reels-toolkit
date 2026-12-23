//! Scripted fights for the second form's TENOR SAX: what it loses falls off and comes back for exactly what it says, the
//! letters, and the three specials, each of which must come out, end, and leave nobody carried or outside the ropes.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Tenor and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(NAME), find(other)]
}

/// A rework fight with the goose on the left; the hits count `scale`.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, scale: f64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(FORM), Value::Int(1)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .unwrap();
    setup.rules.dmg_scale = scale;
    setup
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

/// Runs a fight step by step up to `secs`; `each` sees every step.
fn play(setup: Setup<'_>, secs: f64, mut each: impl FnMut(&mut Fight, &mut Schedule)) -> Vec<Event> {
    let mut f = Fight::new(&setup, false).unwrap();
    let mut s = Schedule::new(&mut f);
    let steps = (secs / f.rules.dt) as usize;
    for _ in 0..steps {
        s.step(&mut f);
        each(&mut f, &mut s);
        if f.winner.is_some() {
            break;
        }
    }
    f.events
}

#[test]
fn what_it_loses_falls_off_and_comes_back_for_what_it_says() {
    let (mut dropped, mut back, mut letters) = (0, 0, 0);
    for seed in 1..=6 {
        let p = pair("CLARINET");
        let events = play(rework(&p, seed, 0.45), 40.0, |f, _| {
            assert!(f.brain.tenor[0].lying.len() <= LITTER);
        });
        dropped += seen(&events, "tn_drop").len();
        letters += seen(&events, "tn_heap").len();
        // every blow with a number costs what it says
        for e in seen(&events, "tn_whack") {
            if num(e, 5) as i64 == 0 && num(e, 2) as i64 == 1 {
                let hit = events
                    .iter()
                    .rfind(|h| h.kind == "hit" && h.t == e.t && h.fields.get(5) == Some(&Value::Str("whack".into())));
                let hit = hit.expect("a blow is a hit");
                let hp = hit.fields.iter().filter_map(|v| match v {
                    Value::Float(x) => Some(*x),
                    _ => None,
                });
                let says = num(e, 6) / SHOWN;
                assert!(hp.into_iter().any(|x| (x - says).abs() < 1e-6), "{says} in {hit:?}");
                back += 1;
            }
        }
    }
    println!("{dropped} fell, {back} came back, {letters} letters");
    assert!(dropped > 12 && back > 8 && letters > 8);
}

/// Every special comes out, ends, and leaves nobody carried or outside the ropes, against every fighter.
#[test]
fn its_specials_always_finish() {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../../../bf-content/data/roster_new.json")).expect("it loads"));
    let mut open = Vec::new();
    for foe in &all {
        let p = pair(&foe.name);
        for seed in 1..=2 {
            let (mut busy, mut worst) = (0.0_f64, 0.0_f64);
            play(rework(&p, seed, 0.3), 58.0, |f, _| {
                let s = &f.brain.tenor[0];
                let on = s.kids.is_some() || s.bread.is_some() || s.mine.is_some();
                busy = if on { busy + f.rules.dt / f.rules.beat } else { 0.0 };
                worst = worst.max(busy);
                if !on && foe.name != "VIBRAPHONE" {
                    assert!(!f.balls[0].carried, "{}", foe.name);
                }
                let p = f.balls[0].p;
                assert!(p[0].abs() < 3.0 && p[1].abs() < 3.0, "{} {p:?}", foe.name);
            });
            if worst > 34.0 {
                open.push((foe.name.clone(), seed, worst));
            }
        }
    }
    assert!(open.is_empty(), "{open:?}");
}

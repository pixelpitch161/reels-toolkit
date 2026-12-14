//! Scripted fights for the BASS TRUMPET: the blade that spins up before it is thrown and is reeled back in after
//! each throw, the four riders of VALKYRIE RIDE, the one charge of SHIELD CHARGE, and the HP gate, the three cracks
//! and the one burst that lands of SPLITTING THE ANVIL.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Bass Trumpet and an opponent from the rosters.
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

/// A rework fight with the Bass Trumpet on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    setup
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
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

/// Steps the fight until `kind` has been seen `n` times (at most `limit` steps).
fn until(f: &mut Fight, sched: &mut Schedule, kind: &str, n: usize, limit: usize) {
    let mut steps = 0;
    while seen(&f.events, kind).len() < n {
        sched.step(f);
        steps += 1;
        assert!(
            steps < limit,
            "{kind} came {} times of {n}",
            seen(&f.events, kind).len()
        );
    }
}

#[test]
fn a_bass_trumpet_is_on_in_every_fight_and_nobody_else_is() {
    let p = pair("TARGET DUMMY");
    let f = testing::fight(&rework(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no Bass Trumpet");
    assert!(on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    // it was a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
    // it is frail: once it has stepped, every hit on it counts 1.75 times, and the opponent's do not
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..200 {
        sched.step(&mut f);
    }
    assert!(f.balls[0].resting && (f.balls[0].guard - FRAIL).abs() < 1e-12);
    assert!(!f.balls[1].resting);
}

#[test]
fn the_blade_spins_up_before_each_throw_and_is_reeled_back_in() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bt_throw", 3, 20_000);
    until(&mut f, &mut sched, "bt_reel", 3, 4_000);
    let pieces: Vec<&Event> = f
        .events
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "bt_spin" | "bt_throw" | "bt_reel"))
        .collect();
    let mut spin = 0.0;
    let mut out = false;
    for e in &pieces {
        match e.kind.as_str() {
            "bt_spin" => {
                assert!(!out, "it spins while the blade is out");
                spin = num(e, 4);
                assert!((0.0..=SPIN[3] + 1e-9).contains(&spin), "spin {spin}");
            }
            "bt_throw" => {
                assert!(!out, "a second throw before the first was reeled in");
                assert!(spin >= SPIN[THROW_AT] - 1e-9, "thrown at spin {spin}");
                out = true;
            }
            _ => {
                assert!(out, "a reel with no blade out");
                out = false;
            }
        }
    }
    // a thrown blade cuts once at most
    assert!(hits(&f.events, "throw").len() <= seen(&f.events, "bt_throw").len());
    assert!(
        !hits(&f.events, "throw").is_empty(),
        "no throw ever met the still dummy"
    );
}

#[test]
fn valkyrie_ride_sends_four_riders_and_each_tramples_once_at_most() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bk_end", 1, 30_000);
    let lanes = seen(&f.events, "bk_lane");
    assert_eq!(lanes.len(), ride::RIDERS);
    let mut riders: Vec<i64> = lanes.iter().map(|e| num(e, 1) as i64).collect();
    riders.sort_unstable();
    assert_eq!(riders, [0, 1, 2, 3]);
    let tramples: Vec<i64> = seen(&f.events, "bk_hit").iter().map(|e| num(e, 3) as i64).collect();
    let mut once = tramples.clone();
    once.dedup();
    assert_eq!(once, tramples, "a rider trampled twice: {tramples:?}");
    assert_eq!(hits(&f.events, "ride").len(), tramples.len());
    assert!(!tramples.is_empty(), "no rider met the still dummy");
}

#[test]
fn shield_charge_winds_up_locks_and_charges_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bs_end", 1, 40_000);
    let at = |kind: &str| {
        let v = seen(&f.events, kind);
        assert_eq!(v.len(), 1, "{kind}");
        v[0].t
    };
    let (wind, lock, go, stop) = (at("bs_wind"), at("bs_lock"), at("bs_go"), at("bs_stop"));
    assert!(wind < lock && lock <= go && go <= stop);
    let how = num(seen(&f.events, "bs_stop")[0], 3) as i64;
    let charged = hits(&f.events, "charge").len();
    assert!(charged <= 1);
    assert_eq!(charged, seen(&f.events, "bs_hit").len());
    assert_eq!(how == 0, charged == 1, "it stops at the hit, how {how}");
}

#[test]
fn the_anvil_comes_only_at_low_health_splits_into_three_cracks_and_one_burst_lands_at_most() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..600 {
        sched.step(&mut f);
    }
    assert!(seen(&f.events, "ba_drop").is_empty(), "at full health it never starts");
    f.balls[0].hp = f.rules.low_hp - 1.0;
    until(&mut f, &mut sched, "ba_end", 1, 6_000);
    let named = f
        .events
        .iter()
        .any(|e| e.kind == "ability" && e.fields.contains(&Value::Str("SPLITTING THE ANVIL".to_string())));
    assert!(named, "it is announced by its name");
    for kind in ["ba_drop", "ba_land", "ba_split"] {
        assert_eq!(seen(&f.events, kind).len(), 1, "{kind}");
    }
    assert!(seen(&f.events, "ba_drop")[0].t < seen(&f.events, "ba_split")[0].t);
    let bursts = seen(&f.events, "ba_burst");
    let mut cracks: Vec<i64> = bursts.iter().map(|e| num(e, 3) as i64).collect();
    cracks.sort_unstable();
    assert_eq!(cracks, [0, 1, 2], "a burst at the end of each crack");
    let landed = bursts.iter().filter(|e| num(e, 4) == 1.0).count();
    assert!(landed <= 1, "only one burst lands");
    assert_eq!(hits(&f.events, "anvil").len(), landed);
}

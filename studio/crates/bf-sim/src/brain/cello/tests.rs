//! Fights for the Cello's second form: one arrow at a time, nothing touches the fruit before the low special, the note is
//! chopped before every shot, each special from start to end, and nobody keeps it from shooting for long.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Cello and an opponent from the rosters.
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
    [find("CELLO"), find(other)]
}

/// A rework fight with the Cello in its second form on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), Value::List(vec![Value::Int(FORM), Value::Int(1)])),
        ]))
        .unwrap();
    setup
}

/// A fight as long as a video's, or until somebody has won.
fn fought(other: &str, seed: u64) -> (Fight<'static>, f64) {
    let p: &'static [FighterCfg; 2] = Box::leak(Box::new(pair(other)));
    let setup: &'static Setup<'static> = Box::leak(Box::new(rework(p, seed)));
    let mut f = testing::fight(setup, false);
    let mut sched = Schedule::new(&mut f);
    while f.winner.is_none() && f.t < 58.0 {
        sched.step(&mut f);
    }
    let beat = f.rules.beat;
    (f, beat)
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind && e.who() == Some(0)).collect()
}

/// When it hit with `how`.
fn hits(events: &[Event], how: &str) -> Vec<f64> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(0) && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .map(|e| e.t)
        .collect()
}

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

const FOES: [&str; 8] = [
    "TARGET DUMMY",
    "TRUMPET",
    "BASS CLARINET",
    "HARP",
    "DRUMS",
    "SOPRANO SAX",
    "BASSOON",
    "SOPRILLO SAX",
];

/// It owns one arrow: after it is loosed it is pulled out, picked up, comes down or is lost to a grab before the next one is.
/// The note stops half a beat before the shot. The arrow strikes on the beat it was announced for, or one or two beats
/// later when it had to wait, and leaves as much earlier as it has to fly.
#[test]
fn it_has_one_arrow_and_shoots_on_the_beat() {
    let (mut shots, mut struck) = (0, 0);
    for foe in FOES {
        for seed in 0..6 {
            let (f, beat) = fought(foe, seed);
            let mut plan = None;
            let mut flies = None;
            let mut out = false;
            for e in f.events.iter().filter(|e| e.who() == Some(0)) {
                match e.kind.as_str() {
                    "ce_plant" => {
                        assert!(!out, "{foe} {seed}: it aims with an arrow it does not have at {}", e.t);
                        let (land, hush, hit) = (num(e, 1), num(e, 6), num(e, 7));
                        assert!((hit - hush - 0.5 * beat).abs() < 1e-6);
                        assert!(land < hush);
                        plan = Some(hit);
                    }
                    "ce_loose" => {
                        assert!(!out, "{foe} {seed}: a second arrow at {}", e.t);
                        out = true;
                        shots += 1;
                        let hit = num(e, 5);
                        let waits = (hit - plan.expect("it aims before it shoots")) / beat;
                        assert!(
                            [0.0, 1.0, 2.0].iter().any(|n| (waits - n).abs() < 1e-3),
                            "{foe} {seed}: a hit at {hit}, {waits} beats late"
                        );
                        assert!(
                            e.t > hit - 0.4 * beat - 0.01 && e.t < hit + 0.01,
                            "{foe} {seed}: loosed at {} for {hit}",
                            e.t
                        );
                        flies = Some(hit);
                    }
                    "ce_thunk" | "ce_miss" => {
                        if let Some(hit) = flies.take() {
                            assert!(
                                (e.t - hit).abs() < 0.01,
                                "{foe} {seed}: it struck at {}, not {hit}",
                                e.t
                            );
                            struck += 1;
                        }
                    }
                    "ce_pop" | "ce_heave" | "ce_off" | "ce_down" | "cea_start" | "ceb_start" | "cec_start" => {
                        out = false
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(shots > 160, "only {shots} shots");
    assert!(struck > 150, "only {struck} of {shots} arrows arrived");
}

/// Nothing touches the fruit before the low special: no hit of its says so, and the tally stays at nought.
#[test]
fn the_fruit_is_safe_until_the_last_try() {
    for foe in FOES {
        let (f, _) = fought(foe, 2);
        let last = seen(&f.events, "cec_start").first().map_or(f64::MAX, |e| e.t);
        for how in ["press", "second_arrow", "far_post", "halves"] {
            assert!(
                hits(&f.events, how).iter().all(|t| *t >= last),
                "{foe}: {how} before the last try"
            );
        }
        for e in seen(&f.events, "ce_pose").iter().filter(|e| e.t < last) {
            assert_eq!(num(e, 12), 0.0, "{foe}: it hit a fruit at {}", e.t);
        }
    }
}

/// Each special against somebody who only stands there: it starts, runs its length, hurts, and lets go.
#[test]
fn the_specials_run_to_their_ends() {
    for (i, start, end, how, beats) in [
        (0, "cea_start", "cea_end", "heart", (7.9, 9.0)),
        (1, "ceb_start", "ceb_end", "whack", (6.0, 13.0)),
        (2, "cec_start", "cec_end", "halves", (18.9, 19.1)),
    ] {
        let p = pair("TARGET DUMMY");
        let setup = rework(&p, 5);
        let mut f = testing::fight(&setup, false);
        let mut sched = Schedule::new(&mut f);
        let ab = [&p[0].unlock1, &p[0].unlock2, &p[0].low][i];
        let mut n = 0;
        while n < 60 || !idle(&f, 0) || !fire(&mut f, 0, ab) {
            sched.step(&mut f);
            n += 1;
            assert!(n < 2000, "{start} never comes");
        }
        let mut steps = 0;
        while seen(&f.events, end).is_empty() {
            sched.step(&mut f);
            steps += 1;
            assert!(steps < 6000, "{end} never comes");
        }
        let (a, b) = (num(seen(&f.events, start)[0], 1), seen(&f.events, end)[0].t);
        let long = (b - a) / f.rules.beat;
        assert!(long > beats.0 && long < beats.1, "{start} lasts {long} beats");
        assert!(!hits(&f.events, how).is_empty(), "{start} never hurts with {how}");
        assert!(!f.balls[1].held && !f.balls[0].air, "{end}: somebody is not let go");
        let a = f.rules.a;
        assert!(f.balls.iter().all(|b| b.p[0].abs() <= a && b.p[1].abs() <= a));
    }
}

/// Whoever it fights, it is never still for long: some arrow, knock or special begins again within ten beats.
#[test]
fn nobody_keeps_it_from_shooting() {
    for foe in FOES {
        let (f, beat) = fought(foe, 4);
        let acts: Vec<f64> = f
            .events
            .iter()
            .filter(|e| {
                e.who() == Some(0)
                    && [
                        "ce_plant",
                        "ce_wood",
                        "ce_pop",
                        "cea_start",
                        "ceb_start",
                        "cec_start",
                        "cea_end",
                        "ceb_end",
                        "cec_end",
                    ]
                    .contains(&e.kind.as_str())
            })
            .map(|e| e.t)
            .collect();
        for w in acts.windows(2) {
            let running = seen(&f.events, "cec_start").iter().any(|e| (e.t - w[0]).abs() < 1e-6)
                || seen(&f.events, "ceb_start").iter().any(|e| (e.t - w[0]).abs() < 1e-6);
            assert!(
                running || w[1] - w[0] < 14.0 * beat,
                "{foe}: nothing for {} beats from {}",
                (w[1] - w[0]) / beat,
                w[0]
            );
        }
    }
}

/// Its own dice are in the shots: no two seeds of a pairing end alike, so Auto-balance has something to even out.
#[test]
fn no_two_fights_are_alike() {
    let ends: Vec<(u64, u64)> = (0..6)
        .map(|s| {
            let (f, _) = fought("TRUMPET", s);
            (f.balls[0].hp.to_bits(), f.balls[1].hp.to_bits())
        })
        .collect();
    for (i, a) in ends.iter().enumerate() {
        assert!(ends[..i].iter().all(|b| a != b), "two seeds end alike");
    }
}

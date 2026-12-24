//! Fights for the ballerina: the shoe is where the enemy is on the beat, nobody leaves the ring or jumps, the enemy really
//! comes back to the held sole, all three figures are shown early, each special runs from start to end, and nothing keeps it
//! from dancing for long.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Bass Clarinet and an opponent from the rosters.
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

/// One step of a fight: the time, its place while it moves itself, the enemy's while it carries that, and whether it was in
/// no attack and no special (`None` for the last where it is stunned).
type Step = (f64, Option<V2>, Option<V2>, Option<bool>);

/// One fight, step by step: every step's places of both and the fight at its end.
struct Fought {
    f: Fight<'static>,
    beat: f64,
    track: Vec<Step>,
}

/// A rework fight with the Bass Clarinet in its second form on the left, as long as a video's or until somebody has won.
fn fought(other: &str, seed: u64) -> Fought {
    let p: &'static [FighterCfg; 2] = Box::leak(Box::new(pair(other)));
    let form = crate::brain::starter::latest_form(other);
    let mut setup = testing::bare_setup(p, seed);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            (
                "forms".to_string(),
                Value::List(vec![Value::Int(FORM), Value::Int(form)]),
            ),
            ("dmg_scale".to_string(), Value::Float(0.45)),
        ]))
        .unwrap();
    let setup: &'static Setup<'static> = Box::leak(Box::new(setup));
    let mut f = testing::fight(setup, false);
    let mut sched = Schedule::new(&mut f);
    let mut track = Vec::new();
    while f.winner.is_none() && f.t < 50.0 {
        sched.step(&mut f);
        let free = (!lost(&f, 0) && !stunned(&f, 0)).then(|| idle(&f, 0));
        let me = f.brain.bclar[0].me.map(|_| f.balls[0].p);
        let them = f.brain.bclar[0].foe.map(|_| f.balls[1].p);
        track.push((f.t, me, them, free));
    }
    let beat = f.rules.beat;
    Fought { f, beat, track }
}

fn mine<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind && e.who() == Some(0)).collect()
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

/// The shoe hits on the beat it was announced for (or a bar half later, when it had to wait), with the enemy at its leg's
/// length; and an enemy that is brought back meets the sole when and where the hit said.
#[test]
fn the_answer_comes_back() {
    let (mut shoes, mut tocks) = (0, 0);
    for foe in FOES {
        for seed in 0..4 {
            let g = fought(foe, seed);
            let mut plan = 0.0;
            let mut back: Option<(f64, V2)> = None;
            for e in g.f.events.iter().filter(|e| e.who() == Some(0)) {
                match e.kind.as_str() {
                    "bc_tok" => plan = num(e, 6),
                    "bc_hit" => {
                        shoes += 1;
                        let late = (e.t - plan) / g.beat;
                        assert!(
                            [0.0, 2.0, 4.0, 6.0, 8.0].iter().any(|n| (late - n).abs() < 0.05),
                            "{foe} {seed}: a hit {late} beats late"
                        );
                        let d = dist([num(e, 2), num(e, 3)], [num(e, 6), num(e, 7)]);
                        assert!((0.6..2.95).contains(&d), "{foe} {seed}: hit from {d}");
                        back = (num(e, 10) > 0.0).then(|| (num(e, 14), [num(e, 15), num(e, 16)]));
                    }
                    "bc_tock" => {
                        let (t, at) = back.expect("it came from somewhere");
                        assert!((e.t - t).abs() < 0.03, "{foe} {seed}: TOCK at {}, not {t}", e.t);
                        assert!(dist(at, [num(e, 2), num(e, 3)]) < 1e-6);
                        tocks += 1;
                        back = None;
                    }
                    "bc_rope" if back.is_none() => back = Some((num(e, 4), [num(e, 5), num(e, 6)])),
                    _ => {}
                }
            }
        }
    }
    assert!(shoes > 120 && tocks > 70, "{shoes} shoes, {tocks} tocks");
}

/// Neither ball leaves the ring, and the ballerina never jumps from one place to another.
#[test]
fn nobody_leaves_the_ring_or_jumps() {
    for foe in FOES {
        for seed in 0..3 {
            let g = fought(foe, seed);
            let mut was: Option<V2> = None;
            for &(t, me, them, _) in &g.track {
                for p in [me, them].into_iter().flatten() {
                    assert!(p[0].abs().max(p[1].abs()) < 3.01, "{foe} {seed}: {p:?} at {t}");
                }
                // (SOPRILLO SAX makes the ring small and big again, and whoever is in it goes along)
                if let (Some(p), Some(q), true) = (was, me, foe != "SOPRILLO SAX") {
                    assert!(dist(p, q) < 0.45, "{foe} {seed}: it jumped {} at {t}", dist(p, q));
                }
                was = me;
            }
        }
    }
}

/// All three figures are seen within its first five attacks in most fights, and it never walks about for more than a bar and
/// a half while it is free.
#[test]
fn it_shows_all_it_can_and_never_idles() {
    let (mut fights, mut all) = (0, 0);
    for foe in FOES {
        for seed in 0..4 {
            let g = fought(foe, seed);
            let figures: Vec<i64> = mine(&g.f.events, "bc_figure")
                .iter()
                .map(|e| num(e, 1) as i64)
                .collect();
            if figures.len() >= 5 {
                fights += 1;
                all += i32::from((0..3).all(|n| figures[..5].contains(&n)));
            }
            let mut idle = 0.0;
            for w in g.track.windows(2) {
                idle = match w[1].3 {
                    Some(true) => idle + w[1].0 - w[0].0,
                    Some(false) => 0.0,
                    None => idle,
                };
                assert!(
                    idle < 7.0 * g.beat,
                    "{foe} {seed}: idle for {:.1} beats at {}",
                    idle / g.beat,
                    w[1].0
                );
            }
        }
    }
    assert!(fights > 12 && all * 3 >= fights * 2, "{all} of {fights}");
}

/// Its specials run from start to end; CATCH ME takes turns between its two versions; TIMBER comes once.
#[test]
fn the_specials_run_to_their_ends() {
    let mut seen = [0; 3];
    for foe in FOES {
        for seed in 0..4 {
            let g = fought(foe, seed);
            let over = g.f.winner.is_some() || g.f.t >= 49.9;
            for (i, (a, b)) in [
                ("bcc_start", "bcc_end"),
                ("bcn_start", "bcn_end"),
                ("bct_start", "bct_end"),
            ]
            .iter()
            .enumerate()
            {
                let (starts, ends) = (mine(&g.f.events, a).len(), mine(&g.f.events, b).len());
                seen[i] += ends;
                assert!(
                    starts == ends || (over && starts == ends + 1),
                    "{foe} {seed}: {starts} {a}, {ends} ends"
                );
            }
            for (i, e) in mine(&g.f.events, "bcc_start").iter().enumerate() {
                assert_eq!(num(e, 2) as usize, i % 2, "{foe} {seed}");
            }
            assert!(mine(&g.f.events, "bct_start").len() <= 1);
        }
    }
    assert!(seen.iter().all(|n| *n > 5), "{seen:?}");
}

/// A fight without the second form knows nothing of the ballerina.
#[test]
fn the_first_form_is_left_alone() {
    let p: &'static [FighterCfg; 2] = Box::leak(Box::new(pair("TRUMPET")));
    let mut setup = testing::bare_setup(p, 5);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), Value::List(vec![Value::Int(1), Value::Int(1)])),
        ]))
        .unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    while f.winner.is_none() && f.t < 20.0 {
        sched.step(&mut f);
    }
    assert!(f.events.iter().all(|e| !e.kind.starts_with("bc")));
    assert!(
        f.events
            .iter()
            .any(|e| e.kind.starts_with("anchor") || e.kind == "plant")
    );
}

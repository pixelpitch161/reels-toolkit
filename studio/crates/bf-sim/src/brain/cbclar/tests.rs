//! Scripted fights for the CONTRABASS CLARINET's second form: the bar of TUG LIFE, the steps in the fog, the three toots, the
//! spin, the three specials beat by beat, that nothing but their last hits ends a fight, that nobody keeps the tug from acting,
//! that nobody jumps from one place to another, and that the starter is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// CONTRABASS CLARINET and an opponent from the rosters.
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

/// A fight under the newest ground rules with the CONTRABASS CLARINET (left) in the form `form`, its opponent in its newest.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = [form, crate::brain::starter::latest_form(&pair[1].name)];
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), Value::List(forms.map(Value::Int).to_vec())),
        ]))
        .unwrap();
    setup
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
}

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

/// Steps the fight until `kind` has been seen `n` times (at most `limit` seconds).
fn until(f: &mut Fight, sched: &mut Schedule, kind: &str, n: usize, limit: f64) {
    let end = f.t + limit;
    while seen(&f.events, kind).len() < n {
        sched.step(f);
        assert!(f.t < end, "{kind} came {} times of {n}", seen(&f.events, kind).len());
    }
}

/// The beats after `t0` at which events of `kind` came.
fn beats(f: &Fight, kind: &str, t0: f64) -> Vec<f64> {
    let to = |e: &&Event| ((e.t - t0) / f.rules.beat * 100.0).round() / 100.0;
    seen(&f.events, kind)
        .iter()
        .filter(|e| e.t >= t0 - 1e-6)
        .map(to)
        .collect()
}

/// Whether the beats `got` are the beats `want`, to a step or two.
fn on_time(f: &Fight, got: &[f64], want: &[f64]) -> bool {
    let off = 2.5 * f.rules.dt / f.rules.beat + 0.01;
    got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < off)
}

/// Makes the special in `slot` due now, against the still dummy, and fights on until `ends` has been seen.
fn special(f: &mut Fight, sched: &mut Schedule, slot: Slot, ends: &str) {
    if slot == Slot::Low {
        f.balls[0].hp = 20.0;
    } else {
        f.balls[0].ready[slot.index()] = Some(f.t);
    }
    until(f, sched, ends, 1, 20.0);
}

/// Every ball's biggest way in one step of the fight, for the tug and for whom it has in its hand.
fn biggest(f: &mut Fight, sched: &mut Schedule, big: &mut [(f64, f64); 2]) {
    let was = [f.balls[0].p, f.balls[1].p];
    let had = f.brain.cbclar[0].hand.is_some();
    let ours = !stopped(f, 0) && f.balls[0].boost < 0.05;
    sched.step(f);
    let has = f.brain.cbclar[0].hand.is_some();
    for i in 0..2 {
        let d = dist(was[i], f.balls[i].p);
        if d > 0.3 && std::env::var("JUMPS").is_ok() && (i == 0 && ours && !stopped(f, 0) || i == 1 && (had || has)) {
            let s = &f.brain.cbclar[0];
            let part = s.shove.as_ref().map(|s| s.mode());
            println!(
                "  jump {i} {d:.2} at {:.2}: mode {} shove {part:?} foe {} hand {had}/{has} stopped {} held {} flight {} from {:?} to {:?} last {:?}",
                f.t, mode(f, 0), s.foe, stopped(f, 0), f.balls[1].held, s.flight.is_some(), was[i], f.balls[i].p,
                f.events.iter().rev().filter(|e| e.kind != "kc_pose").take(3).map(|e| e.kind.clone()).collect::<Vec<_>>()
            );
        }
        if (i == 0 && ours && !stopped(f, 0) || i == 1 && (had || has)) && d > big[i].0 {
            big[i] = (d, f.t);
        }
    }
}

/// `cargo test -p bf-sim --release cbclar::tests::look -- --ignored --nocapture`: what happens in a fight, on its beats.
#[test]
#[ignore = "prints a fight"]
fn look() {
    let var = |n: &str, d: &str| std::env::var(n).unwrap_or_else(|_| d.to_string());
    let p = pair(&var("FOE", "TRUMPET"));
    let mut setup = rework(&p, var("SEED", "1").parse().unwrap(), FORM);
    setup.rules.dmg_scale = 0.45;
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    let mut big = [(0.0, 0.0); 2];
    while f.t < 90.0 && f.balls[0].hp > 0.0 && f.balls[1].hp > 0.0 {
        biggest(&mut f, &mut sched, &mut big);
    }
    let zero = f.brain.cbclar[0].zero.unwrap();
    for e in &f.events {
        let mine = e.kind.starts_with("kc") && e.kind != "kc_pose";
        if mine || ["hit", "ability", "rope_slam"].contains(&e.kind.as_str()) {
            let x = (e.t - zero) / f.rules.beat;
            let data: Vec<String> = e
                .fields
                .iter()
                .map(|v| match v {
                    Value::Float(x) => format!("{x:.2}"),
                    Value::Str(s) => s.clone(),
                    Value::Int(n) => n.to_string(),
                    _ => "?".to_string(),
                })
                .collect();
            println!("{:4}:{:4.2} {:7.2}s {:10} {}", (x / 4.0).floor(), x.rem_euclid(4.0), e.t, e.kind, data.join(" "));
        }
    }
    let hp = [f.balls[0].hp, f.balls[1].hp];
    println!("end {:.1}s hp {hp:?} held {:.1}s big {big:?} beat {:.3}", f.t, f.brain.cbclar[0].held, f.rules.beat);
}

/// `cargo test -p bf-sim --release cbclar::tests::counts -- --ignored --nocapture`: what comes how often, over many fights.
#[test]
#[ignore = "counts over many fights"]
fn counts() {
    let foes = [
        "TRUMPET", "VIOLIN", "FLUTE", "PIANO", "TUBA", "BASSOON", "CONTRABASS", "CELLO", "HARP", "MARIMBA",
        "SOPRILLO SAX", "HORN", "VOICE", "TIMPANI", "TROMBONE", "ACOUSTIC", "CONTRABASSOON", NAME,
    ];
    let (mut wins, mut fights, mut secs, mut held) = (0, 0, 0.0, 0.0);
    for other in foes {
        let all = std::panic::catch_unwind(|| pair(other));
        let Ok(p) = all else {
            println!("no {other}");
            continue;
        };
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        let mut big = [(0.0, 0.0); 2];
        let (mut won, mut time, mut hold) = (0, 0.0, 0.0);
        for seed in 1..=6 {
            let mut setup = rework(&p, seed, FORM);
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            while f.t < 90.0 && f.balls[0].hp > 0.0 && f.balls[1].hp > 0.0 {
                biggest(&mut f, &mut sched, &mut big);
            }
            won += usize::from(f.balls[1].hp <= 0.0);
            time += f.t - f.rules.t_fight;
            hold += f.brain.cbclar[0].held;
            for e in f.events.iter().filter(|e| e.kind.starts_with("kc") && e.fields[0] == Value::Int(0)) {
                let name = match e.kind.as_str() {
                    "kc_bomp" => format!("bomp{}", num(e, 5)),
                    "kc_snap" => format!("snap{}", num(e, 5)),
                    "kc_sail" => format!("sail{}", num(e, 3)),
                    "kcm_boom" => format!("boom{}", num(e, 3)),
                    "kcf_grab" => format!("grab{}", num(e, 3)),
                    "kcs_end" => format!("ship{}", num(e, 1)),
                    "kc_spin" | "kc_stop" | "kcf_end" => e.kind.clone(),
                    _ => continue,
                };
                *tally.entry(name).or_default() += 1;
            }
        }
        wins += won;
        fights += 6;
        secs += time;
        held += hold;
        println!(
            "{other:14} won {won}/6 {:5.1}s held {:2.0}% big {:.2}@{:.1} {:.2}@{:.1} {tally:?}",
            time / 6.0,
            100.0 * hold / time,
            big[0].0,
            big[0].1,
            big[1].0,
            big[1].1
        );
    }
    println!("won {wins}/{fights}, {:.1}s, held {:.0}%", secs / fights as f64, 100.0 * held / secs);
}

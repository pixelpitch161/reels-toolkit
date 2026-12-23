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

/// Runs a fight step by step up to `secs` or to the K.O. (which `schedule::run` looks for after each step, so this does
/// too); `each` sees every step.
fn play(setup: Setup<'_>, secs: f64, mut each: impl FnMut(&mut Fight, &mut Schedule)) -> Vec<Event> {
    let mut f = Fight::new(&setup, false).unwrap();
    let mut s = Schedule::new(&mut f);
    let steps = (secs / f.rules.dt) as usize;
    for _ in 0..steps {
        s.step(&mut f);
        if let Some(dead) = (0..2)
            .filter(|&k| f.balls[k].hp <= 0.0)
            .min_by(|&a, &b| f.balls[a].hp.total_cmp(&f.balls[b].hp))
        {
            f.winner = Some(1 - dead);
        }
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

/// Whole fights against the whole roster in both corners, measured: for the eye (`-- --ignored --nocapture`).
#[test]
#[ignore = "a measurement, not a check"]
fn whole_fights() {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../../../bf-content/data/roster_new.json")).expect("it loads"));
    let only = std::env::var("TN_ONLY").unwrap_or_default();
    let seeds: u64 = std::env::var("TN_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
    let names: Vec<String> = all
        .iter()
        .map(|f| f.name.clone())
        .filter(|n| n != NAME && (only.is_empty() || only.split(',').any(|o| o == n)))
        .collect();
    let rows: Vec<String> = std::thread::scope(|sc| {
        let jobs: Vec<_> = (0..3)
            .map(|j| {
                let names = &names;
                sc.spawn(move || {
                    let mut out = Vec::new();
                    for name in names.iter().skip(j).step_by(3) {
                        out.push(measure(name, seeds));
                    }
                    out
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    let mut rows = rows;
    rows.sort();
    println!(
        "{:22} win  no  len idle% stare  num/10 let 1st  brk look  kids bread low/mine  longest kids bread mine again",
        ""
    );
    for r in rows {
        println!("{r}");
    }
}

/// One line of [`whole_fights`].
fn measure(foe: &str, seeds: u64) -> String {
    let [me, other] = pair(foe);
    let mut sum = [0.0_f64; 12];
    let mut long = [0.0_f64; 3];
    let (mut wins, mut open, mut n) = (0, 0, 0.0);
    let mut stuck = String::new();
    for corner in 0..2 {
        let p = if corner == 0 {
            [me.clone(), other.clone()]
        } else {
            [other.clone(), me.clone()]
        };
        for seed in 1..=seeds {
            let mut setup = rework(&p, seed, 0.45);
            if corner == 1 {
                let forms = Value::List(vec![Value::Int(1), Value::Int(FORM)]);
                setup
                    .rules
                    .apply(&BTreeMap::from([("forms".to_string(), forms)]))
                    .unwrap();
            }
            let k = corner;
            let (mut idle, mut end, mut low, mut busy) = (0.0, 0.0, false, [0.0_f64; 3]);
            let mut out = 0;
            let mut left = 0.0_f64;
            let (mut won, mut began) = (false, 0.0);
            let events = play(setup, 58.0, |f, _| {
                let s = &f.brain.tenor[k];
                let dt = f.rules.dt;
                let on = [s.kids.is_some(), s.bread.is_some(), s.mine.is_some()];
                for i in 0..3 {
                    busy[i] = if on[i] { busy[i] + dt / f.rules.beat } else { 0.0 };
                    long[i] = long[i].max(busy[i]);
                }
                let own = kids::charges(s) || on[1] || on[2];
                if !own && matches!(s.act, Act::Free | Act::Stalk { .. }) {
                    idle += dt;
                }
                if !own && f.balls[k].carried && f.balls[1 - k].name != "VIBRAPHONE" {
                    left += dt;
                }
                let q = f.balls[k].p;
                out = if q[0].abs() > 3.0 || q[1].abs() > 3.0 {
                    out + 1
                } else {
                    0
                };
                if out > 6 && !stuck.contains("out") {
                    stuck.push_str(" out");
                }
                low |= f.balls[k].hp < 25.0 && f.balls[k].hp > 0.0;
                end = f.t - f.rules.t_fight;
                began = f.rules.t_fight;
                won = f.winner.map(|w| w as usize) == Some(k);
            });
            let mine: Vec<&Event> = events.iter().filter(|e| e.who() == Some(k)).collect();
            let c = |kind: &str| mine.iter().filter(|e| e.kind == kind).count() as f64;
            let nums = mine
                .iter()
                .filter(|e| e.kind == "tn_whack" && num(e, 5) as i64 == 0 && num(e, 2) as i64 == 1)
                .count() as f64;
            let letters: Vec<f64> = mine
                .iter()
                .filter(|e| e.kind == "tn_pop" && num(e, 1) as i64 == 1)
                .map(|e| e.t - began)
                .collect();
            let first = letters.first().copied().unwrap_or(end);
            let looks = mine
                .iter()
                .filter(|e| e.kind == "tn_stare" && num(e, 2) as i64 == 1)
                .count() as f64;
            wins += i32::from(won);
            open += i32::from(end > 57.9);
            n += 1.0;
            for (a, b) in sum.iter_mut().zip([
                end,
                100.0 * idle / end,
                c("tn_stare"),
                10.0 * nums / end,
                letters.len() as f64,
                first,
                c("tn_break"),
                looks,
                c("tn_kids"),
                c("tn_bread"),
                f64::from(u8::from(low)),
                c("tn_grab"),
            ]) {
                *a += b;
            }
            if c("tn_mine") > c("tn_grab") + 0.5 {
                stuck.push_str(&format!(" {corner}{seed}:{}", c("tn_mine")));
            }
            if left > 0.05 {
                stuck.push_str(" carried");
            }
        }
    }
    let m = sum.map(|x| x / n);
    format!(
        "{foe:22} {:3.0}% {open:2} {:4.1} {:4.0}% {:5.1} {:6.1} {:4.1} {:4.1} {:4.1} {:4.1} {:5.1} {:5.1} {:4.1}/{:3.1} {:9.1} {:5.1} {:5.1} {stuck}",
        100.0 * f64::from(wins) / n,
        m[0],
        m[1],
        m[2],
        m[3],
        m[4],
        m[5],
        m[6],
        m[7],
        m[8],
        m[9],
        m[10],
        m[11],
        long[0],
        long[1],
        long[2],
    )
}

/// What stops it, and for how long, against some of them: for the eye (`TN_ONLY`).
#[test]
#[ignore = "a measurement, not a check"]
fn what_stops_it() {
    let only = std::env::var("TN_ONLY").unwrap_or("CELLO".into());
    for foe in only.split(',') {
        let p = pair(foe);
        for seed in 1..=2 {
            let mut was = String::new();
            let mut t0 = 0.0;
            let mut tally: BTreeMap<String, (i32, f64)> = BTreeMap::new();
            let mut idle: BTreeMap<String, f64> = BTreeMap::new();
            let ev = play(rework(&p, seed, 0.45), 58.0, |f, _| {
                let b = &f.balls[0];
                let mut why = String::new();
                for (on, name) in [
                    (b.held, "held"),
                    (b.stun > 0.0, "stun"),
                    (b.boost > THROWN_OFF, "boost"),
                    (stopped(f, 0), "stopped"),
                    (stunned(f, 0), "stunned"),
                    (b.air, "air"),
                    (gone_from(f, 1), "foe gone"),
                    (stopped(f, 1), "foe stopped"),
                ] {
                    if on {
                        why.push_str(name);
                        why.push(' ');
                    }
                }
                let s = &f.brain.tenor[0];
                if s.bread.is_none() && s.mine.is_none() && !kids::charges(s) {
                    let d = geom::norm(geom::sub(f.balls[0].p, f.balls[1].p));
                    let a = format!("{:?}", s.act);
                    let a = a.split([' ', '{']).next().unwrap().to_string();
                    let far = if d > 2.6 { "far" } else { "near" };
                    *idle.entry(format!("{a} {far} {why}")).or_default() += f.rules.dt;
                }
                if why != was {
                    let e = tally.entry(was.clone()).or_default();
                    e.0 += 1;
                    e.1 += f.t - t0;
                    was = why;
                    t0 = f.t;
                }
            });
            println!("{foe} seed {seed}, {} s", ev.last().map_or(0.0, |e| e.t.round()));
            for (w, (n, s)) in tally {
                println!("   {n:4} times {s:5.1} s  [{w}]");
            }
            let mut l: Vec<_> = idle.into_iter().filter(|x| x.1 > 0.8).collect();
            l.sort_by(|a, b| b.1.total_cmp(&a.1));
            println!(
                "   {}",
                l.iter()
                    .map(|(a, s)| format!("{a}{s:.1}"))
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
        }
    }
}

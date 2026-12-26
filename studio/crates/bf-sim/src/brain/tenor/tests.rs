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

/// Everybody it can meet.
fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../../../bf-content/data/roster_new.json")).expect("it loads"));
    all
}

/// The same fight with the goose in corner `k`.
fn corner<'a>(p: &'a [FighterCfg; 2], k: usize, seed: u64, scale: f64) -> Setup<'a> {
    let mut setup = rework(p, seed, scale);
    if k == 1 {
        let forms = Value::List(vec![Value::Int(1), Value::Int(FORM)]);
        setup
            .rules
            .apply(&BTreeMap::from([("forms".to_string(), forms)]))
            .unwrap();
    }
    setup
}

/// Whole fights against every fighter in both corners: every special it starts ends in good time, it is not sent back to the
/// ropes again and again, and when none is on nothing moves it or holds it outside the ropes. (The CONTRA-ALTO CLARINET's
/// shredder holds whoever it has beyond the ropes, every fighter: only a goose that nobody holds must be inside.)
#[test]
fn its_specials_always_finish() {
    let (mut kids_out, mut loaves, mut bars, mut fights) = (0, 0, 0, 0);
    for foe in roster().iter().filter(|f| f.name != NAME) {
        let [me, other] = pair(&foe.name);
        for (k, seed) in [(0, 1), (1, 2)] {
            let p = if k == 0 {
                [me.clone(), other.clone()]
            } else {
                [other.clone(), me.clone()]
            };
            let (mut busy, mut out) = ([0.0_f64; 3], 0);
            let events = play(corner(&p, k, seed, 0.45), 58.0, |f, _| {
                let (s, b) = (&f.brain.tenor[k], &f.balls[k]);
                let on = [s.kids.is_some(), s.bread.is_some(), s.mine.is_some()];
                for i in 0..3 {
                    busy[i] = if on[i] {
                        busy[i] + f.rules.dt / f.rules.beat
                    } else {
                        0.0
                    };
                    assert!(busy[i] < [24.0, 10.5, 30.0][i], "{} {k}: {:?}", foe.name, busy);
                }
                if !on.contains(&true) && foe.name != "VIBRAPHONE" {
                    assert!(!b.carried && !b.walking, "{} {k} at {:.2}", foe.name, f.t);
                }
                let far = b.p[0].abs().max(b.p[1].abs());
                out = if far > f.rules.a && !b.held { out + 1 } else { 0 };
                assert!(out < 6, "{} {k} at {:.2}: {:?}", foe.name, f.t, b.p);
            });
            let mine: Vec<&Event> = events.iter().filter(|e| e.who() == Some(k)).collect();
            let c = |kind: &str| mine.iter().filter(|e| e.kind == kind).count();
            assert!(
                c("tn_mine") < 5,
                "{} {k}: {} times to the ropes",
                foe.name,
                c("tn_mine")
            );
            assert!(c("tn_half") <= 1 && c("tn_rip") <= 1);
            assert!(c("tn_peep") <= c("tn_kids"), "{} {k}: one peep a brood", foe.name);
            kids_out += c("tn_kids").min(1);
            loaves += c("tn_bread").min(1);
            bars += c("tn_rip");
            fights += 1;
        }
    }
    println!("of {fights} fights: {kids_out} with goslings, {loaves} with bread, {bars} with the bar");
    assert!(kids_out * 10 > fights * 9 && loaves * 10 > fights * 6 && bars * 10 > fights * 3);
}

/// The rhythm of the standard attack over whole fights: it is seldom idle, the first letter goes early, it hits often, and
/// it looks at YOU.
#[test]
fn it_is_never_dull() {
    let (mut idle, mut secs, mut blows, mut first, mut looked, mut fights) = (0.0, 0.0, 0, Vec::new(), 0, 0);
    for foe in ["TRUMPET", "VIOLIN", "PIANO", "CELLO", "CORNET", "TUBA", "HARP", "FLUTE"] {
        let p = pair(foe);
        for seed in 1..=3 {
            let mut t0 = 0.0;
            let events = play(rework(&p, seed, 0.45), 58.0, |f, _| {
                t0 = f.rules.t_fight;
                let s = &f.brain.tenor[0];
                if kids::charges(s) || s.bread.is_some() || s.mine.is_some() {
                    return;
                }
                secs += f.rules.dt;
                if matches!(s.act, Act::Free | Act::Stalk { .. }) {
                    idle += f.rules.dt;
                }
            });
            blows += seen(&events, "tn_whack")
                .iter()
                .filter(|e| num(e, 2) as i64 == 1)
                .count();
            first.extend(
                seen(&events, "tn_pop")
                    .iter()
                    .find(|e| num(e, 1) as i64 == 1)
                    .map(|e| e.t - t0),
            );
            looked += i32::from(seen(&events, "tn_stare").iter().any(|e| num(e, 2) as i64 == 1));
            fights += 1;
        }
    }
    let early = first.iter().sum::<f64>() / first.len() as f64;
    let rate = 10.0 * blows as f64 / secs;
    println!(
        "idle {:.0}%, {rate:.1} blows in 10 s, first letter {early:.1} s, {looked} of {fights} look at YOU",
        100.0 * idle / secs
    );
    assert!(idle < 0.2 * secs && rate > 2.0 && early < 8.0 && 10 * looked > 6 * fights);
}

/// What a number says is what it costs, to a hair: in both corners, with a handicap, at any scale of the hits, and with an
/// enemy that has a guard of its own up.
#[test]
fn a_number_costs_what_it_says() {
    for (k, scale, handicap) in [
        (0, 0.45, [0.6, 1.5]),
        (1, 0.45, [0.6, 1.5]),
        (0, 1.0, [1.7, 0.4]),
        (1, 0.3, [1.0, 1.0]),
    ] {
        let mut n = 0;
        // (the four have a guard, a shield, a shell or a rest of their own)
        for (foe, seed) in [
            ("TRUMPET", 3),
            ("TROMBONE", 4),
            ("BASS OBOE", 5),
            ("ALTO CLARINET", 6),
            ("VOICE", 7),
        ] {
            let [me, other] = pair(foe);
            let p = if k == 0 { [me, other] } else { [other, me] };
            let mut setup = corner(&p, k, seed, scale);
            setup.rules.dmg_side = Some(handicap);
            let (mut was, mut before) = (100.0, 0);
            play(setup, 40.0, |f, _| {
                let hp = f.balls[1 - k].hp;
                let new = &f.events[before..];
                let blow = new
                    .iter()
                    .find(|e| e.kind == "tn_whack" && num(e, 5) as i64 == 0 && num(e, 2) as i64 == 1);
                let hits = new
                    .iter()
                    .filter(|e| e.kind == "hit" && e.fields[1] == Value::Int(1 - k as i64));
                if let Some(e) = blow.filter(|_| hits.count() == 1 && hp > 0.0) {
                    let (cost, says) = (was - hp, num(e, 6) / SHOWN);
                    assert!((cost - says).abs() < 1e-6, "{foe} {k}: says {says}, costs {cost}");
                    n += 1;
                }
                before = f.events.len();
                was = hp;
            });
        }
        // (at x1 a fight is over after a few)
        assert!(n > 2, "corner {k}, x{scale}: only {n} numbers came back");
    }
}

/// The three specials step by step: their beats, their numbers, and what stays.
#[test]
fn the_beats_of_the_three_specials() {
    let (mut rams, mut floods, mut halves) = (0, 0, 0);
    for (foe, seed) in [
        ("TRUMPET", 1),
        ("CLARINET", 2),
        ("SNARE DRUM", 3),
        ("CONTRABASS", 4),
        ("DRUMS", 5),
        ("OBOE", 6),
    ] {
        let p = pair(foe);
        let mut beat = 0.0;
        let mut half = false;
        let events = play(rework(&p, seed, 0.45), 58.0, |f, _| {
            beat = f.rules.beat;
            half |= f.brain.tenor[0].half;
            // the half bar is its for good, and there is no number to pick up any more
            assert!(!half || f.brain.tenor[0].half);
        });
        let after = |e: &Event, kind: &str| {
            events
                .iter()
                .find(|q| q.kind == kind && q.t > e.t - 1e-9)
                .map(|q| (q.t - e.t) / beat)
        };
        // the goslings: 3, 5, then 8; the wings after 3.5 beats at the earliest, unless she was bumped into
        for (i, e) in seen(&events, "tn_kids").iter().enumerate() {
            assert_eq!(num(e, 1) as i64, [3, 5, 8][i.min(2)]);
            if let Some(x) = after(e, "tn_bang") {
                assert!(x > 2.4, "{foe}: she charges after {x:.1} beats");
            }
        }
        rams += seen(&events, "tn_ram").len();
        // the bread: a crumb 5.5 beats after it is thrown, all of them half a beat later, gone two beats after that
        for e in seen(&events, "tn_flood") {
            let crumb = events
                .iter()
                .rfind(|q| q.kind == "tn_crumb" && q.t <= e.t)
                .expect("one crumb falls first");
            assert!(((e.t - crumb.t) / beat - 0.5).abs() < 0.05);
            if let Some(x) = after(e, "tn_scatter") {
                assert!((x - 2.0).abs() < 0.05, "{foe}: they stay {x:.2} beats");
                let pecks = events
                    .iter()
                    .filter(|q| q.kind == "tn_peck" && q.t >= e.t && q.t < e.t + 2.01 * beat);
                assert_eq!(pecks.count(), bread::PECKS);
                floods += 1;
            }
        }
        // the bar: on the beats of the design, and every letter still to come falls off with it
        if let Some(rip) = seen(&events, "tn_rip").first() {
            let grab = events.iter().rfind(|q| q.kind == "tn_grab" && q.t < rip.t).unwrap();
            assert!(((rip.t - grab.t) / beat - 2.0).abs() < 0.05);
            assert!(
                !events.iter().any(|q| q.kind == "tn_pop" && q.t > rip.t),
                "no letter is left"
            );
            if let Some(e) = seen(&events, "tn_half").first() {
                halves += 1;
                assert!(half);
                assert!(
                    !events
                        .iter()
                        .any(|q| matches!(q.kind.as_str(), "tn_snap" | "tn_drop") && q.t > e.t)
                );
                let own = events.iter().filter(|q| q.kind == "tn_whack" && q.t > e.t);
                assert!(
                    own.clone().all(|q| num(q, 5) as i64 == 2),
                    "it hits with the half bar only"
                );
            }
        }
    }
    println!("{rams} rams, {floods} floods, {halves} halves");
    assert!(rams > 5 && floods > 3 && halves > 3);
}

/// Whole fights against the whole roster in both corners, measured: for the eye (`-- --ignored --nocapture`).
#[test]
#[ignore = "a measurement, not a check"]
fn whole_fights() {
    let all = roster();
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
    for k in 0..2 {
        let p = if k == 0 {
            [me.clone(), other.clone()]
        } else {
            [other.clone(), me.clone()]
        };
        for seed in 1..=seeds {
            let setup = corner(&p, k, seed, 0.45);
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
                won = f.winner == Some(k);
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
                stuck.push_str(&format!(" {k}{seed}:{}", c("tn_mine")));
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
        for seed in 1..=4 {
            let mut was = String::new();
            let mut t0 = 0.0;
            let mut tally: BTreeMap<String, (i32, f64)> = BTreeMap::new();
            let mut idle: BTreeMap<String, f64> = BTreeMap::new();
            let mut mine = false;
            let ev = play(rework(&p, seed, 0.45), 58.0, |f, _| {
                let b = &f.balls[0];
                let on = f.brain.tenor[0].mine.is_some();
                if on && (!mine || stopped(f, 0)) {
                    let last = f
                        .events
                        .iter()
                        .rev()
                        .find(|e| e.who() == Some(1))
                        .map(|e| e.kind.clone());
                    println!(
                        "  {:.2} mine {:?} held {} grabbed {} last {last:?}",
                        f.t, f.brain.tenor[0].mine, b.held, b.grabbed
                    );
                }
                mine = on;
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

/// Where its time goes, over the whole roster: for the eye.
#[test]
#[ignore = "a measurement, not a check"]
fn where_its_time_goes() {
    let all = roster();
    let mut sum: BTreeMap<String, f64> = BTreeMap::new();
    let mut n: BTreeMap<String, i32> = BTreeMap::new();
    let mut secs = 0.0;
    // what the bread costs the goose while it stands there, and the enemy
    let mut bread = [0.0; 2];
    for foe in all.iter().filter(|f| f.name != NAME) {
        let p = pair(&foe.name);
        for seed in 1..=2 {
            let mut was = String::new();
            let mut hp = [100.0; 2];
            play(rework(&p, seed, 0.45), 58.0, |f, _| {
                let s = &f.brain.tenor[0];
                let a = if s.bread.is_some() {
                    "BREAD".into()
                } else if s.mine.is_some() {
                    "MINE".into()
                } else if kids::charges(s) {
                    "KIDS".into()
                } else {
                    let a = format!("{:?}", s.act);
                    a.split([' ', '{']).next().unwrap().to_string()
                };
                for j in 0..2 {
                    if s.bread.is_some() {
                        bread[j] += hp[j] - f.balls[j].hp;
                    }
                    hp[j] = f.balls[j].hp;
                }
                *sum.entry(a.clone()).or_default() += f.rules.dt / f.rules.beat;
                secs += f.rules.dt / f.rules.beat;
                if a != was {
                    *n.entry(a.clone()).or_default() += 1;
                    was = a;
                }
            });
        }
    }
    let loaves = f64::from(n["BREAD"]);
    println!(
        "a loaf costs the goose {:.1} HP and the enemy {:.1}",
        bread[0] / loaves,
        bread[1] / loaves
    );
    for (a, x) in sum {
        println!(
            "{a:8} {:5.1}%  {:5} times, {:4.2} beats each",
            100.0 * x / secs,
            n[&a],
            x / f64::from(n[&a])
        );
    }
}

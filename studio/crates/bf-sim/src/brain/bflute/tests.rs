//! The BASS FLUTE's fight, against every other fighter of the rosters.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// Every fighter of the rosters.
fn everyone() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../../../bf-content/data/roster_new.json")).expect("the roster loads"));
    all
}

fn pair(other: &str) -> [FighterCfg; 2] {
    let all = everyone();
    let find = |name: &str| all.iter().find(|f| f.name == name).expect("in the rosters").clone();
    [find(NAME), find(other)]
}

/// Plays a fight of `secs` seconds, looking at it after every step.
fn play(p: &[FighterCfg; 2], seed: u64, secs: f64, mut look: impl FnMut(&Fight)) -> Vec<Event> {
    let mut setup = testing::bare_setup(p, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
        .unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    while f.t < f.rules.t_fight + secs && f.balls.iter().all(|b| b.hp > 0.0) {
        sched.step(&mut f);
        look(&f);
    }
    f.events.clone()
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Int(x) => *x as f64,
        Value::Float(x) => *x,
        _ => f64::NAN,
    }
}

#[test]
fn show() {
    let who = std::env::var("BF_FOE").unwrap_or("TRUMPET".into());
    let ev = play(&pair(&who), 3, 40.0, |_| {});
    for e in ev {
        if e.kind.starts_with("bf_cloud_at") || e.kind == "bf_rain" {
            continue;
        }
        if e.kind.starts_with("bf_") || e.kind == "hit" || e.kind == "ability" || e.kind == "rope_slam" {
            println!("{:7.3} {:10} {}", e.t, e.kind, e.fields.iter().map(|v| match v { Value::Str(s) => s.clone(), v => format!("{:.2}", num(v)) }).collect::<Vec<_>>().join(" "));
        }
    }
}

#[test]
fn stats() {
    let all = everyone();
    let mut sum = [0.0f64; 16];
    for o in &all {
        if o.name == NAME { continue; }
        let mut c = [0i64; 16];
        let mut wins = 0;
        for seed in 1..=6 {
            let mut last = (0.0, 0.0, 0.0);
            let ev = play(&pair(&o.name), seed, 60.0, |f| last = (f.balls[0].hp, f.balls[1].hp, f.t - f.rules.t_fight));
            if last.0 > last.1 { wins += 1; }
            c[15] += last.2 as i64;
            for e in &ev {
                let who0 = e.fields.first() == Some(&Value::Int(0));
                match e.kind.as_str() {
                    "bf_cast" => c[0] += 1,
                    "bf_catch" => { c[1] += 1; if num(&e.fields[1]) > 0.5 { c[2] += 1; } }
                    "bf_zip" => c[3] += 1,
                    "bf_break" => c[4] += 1,
                    "bf_slip" => c[5] += 1,
                    "bf_pop" => { c[6] += 1; if num(&e.fields[7]) > 0.5 { c[7] += 1; } if num(&e.fields[6]) > 0.5 { c[8] += 1; } }
                    "bf_cloud" => c[9] += 1,
                    "bf_splash" => if num(&e.fields[3]) > 0.5 { c[10] += 1 },
                    "bf_up" => c[11] += 1,
                    "bf_up_break" => c[12] += 1,
                    "bf_low" => c[13] += 1,
                    "bf_bloom" => if num(&e.fields[3]) > 0.5 { c[14] += 1 },
                    _ => {}
                }
                let _ = who0;
            }
        }
        println!("{:20} w{} cast {:3} catch {:3} swing {:2} zip {:3} brk {:2} slip {:2} | pop {:3} hit {:3} big {:2} | cloud {:2} spl {:2} | up {:2} brk {:2} | low {} bloom {} | {}s", o.name, wins, c[0],c[1],c[2],c[3],c[4],c[5],c[6],c[7],c[8],c[9],c[10],c[11],c[12],c[13],c[14],c[15]/6);
        for i in 0..16 { sum[i] += c[i] as f64; }
        sum[0] += 0.0;
        WINS.fetch_add(wins, std::sync::atomic::Ordering::Relaxed);
    }
    println!("sum {:?} wins {}", sum, WINS.load(std::sync::atomic::Ordering::Relaxed));
}
static WINS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
#[test]
fn whatdrives() {
    for n in ["BASSOON", "BASS CLARINET", "CLARINET", "SOPRILLO SAX", "FLUGELHORN", "VIOLA", "CONTRABASS"] {
        let mut c = [0i64; 14];
        play(&pair(n), 2, 20.0, |f| {
            let b = &f.balls[1];
            let fl = [b.held, b.grabbed, b.pinned, b.air, b.walking, b.smashed > 0.0, b.shadow > 0.0, b.anc.is_some(), b.swan.is_some(), b.strut.is_some(), b.dive.is_some(), rewinding(f, 1), stunned(f, 0), f.balls[0].boost > SHAKEN];
            for i in 0..14 { c[i] += i64::from(fl[i]); }
        });
        println!("{n} held grab pin air walk smash shadow anc swan strut dive rew | mestun meshaken {c:?}");
    }
}

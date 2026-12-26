//! Fights for CLOSING TIME: the four beats, the hands' story as the picture is told it, the beard, a special that
//! takes the instrument, on both sides of the ring.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Bass Oboe in corner `k` and an opponent from the rosters.
fn pair(k: usize, other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    let find = |name: &str| {
        let f = all.iter().find(|f| f.name == name);
        f.unwrap_or_else(|| panic!("{name} is not in the rosters")).clone()
    };
    let mut p = [find(super::super::NAME), find(other)];
    p.rotate_left(k);
    p
}

/// Field `i` of an event after its kind: 0 is the fighter.
fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

/// A fight of `secs` seconds with the Bass Oboe in corner `k`, looked at after every step.
fn fight(k: usize, other: &str, seed: u64, secs: f64, mut look: impl FnMut(&Fight)) -> (Vec<Event>, f64) {
    let p = pair(k, other);
    let mut setup = testing::bare_setup(&p, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
        .unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    while f.t < secs && f.t_ko.is_none() {
        sched.step(&mut f);
        look(&f);
    }
    (f.events.clone(), f.rules.beat)
}

fn kinds<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

/// Open, TICK, TOCK, DONG: a beat apart, in both corners; six touches at most, and none after the clap.
#[test]
fn a_loop_is_four_beats() {
    for k in 0..2 {
        let (events, beat) = fight(k, "TARGET DUMMY", 1, 60.0, |_| {});
        let opens = kinds(&events, "bo_open");
        assert!(opens.len() > 3, "only {} loops", opens.len());
        let mut whole = 0;
        for (i, open) in opens.iter().enumerate() {
            let end = opens.get(i + 1).map_or(f64::INFINITY, |e| e.t);
            let own: Vec<&Event> = events.iter().filter(|e| e.t >= open.t && e.t < end).collect();
            let Some(shut) = own.iter().find(|e| e.kind == "bo_shut") else {
                continue;
            };
            whole += 1;
            assert_eq!(num(open, 0) as usize, k);
            assert!((shut.t - open.t - 3.0 * beat).abs() < 0.01);
            let ticks: Vec<f64> = own.iter().filter(|e| e.kind == "bo_tick").map(|e| e.t).collect();
            assert_eq!(ticks.len(), 2);
            for (n, t) in ticks.iter().enumerate() {
                assert!((t - open.t - (n as f64 + 1.0) * beat).abs() < 0.01);
            }
            let touches: Vec<&&Event> = own.iter().filter(|e| e.kind == "bo_touch").collect();
            assert!(touches.len() as i64 <= TOUCHES && touches.iter().all(|e| e.t <= shut.t));
        }
        assert!(whole > 2);
    }
}

/// Whoever it holds stays inside the ropes, and nobody is held once the hands are home.
#[test]
fn the_enemy_stays_in_the_ring() {
    for (seed, foe) in [(1, "TRUMPET"), (2, "PIANO"), (3, "BASS DRUM"), (4, "TARGET DUMMY")] {
        for k in 0..2 {
            let o = 1 - k;
            fight(k, foe, seed, 25.0, |f| {
                let c = &f.brain.boboe[k].closing;
                let p = f.balls[o].p;
                assert!(p[0].is_finite() && p[1].is_finite());
                if c.rattle.is_some() || c.pin.is_some() || c.catch.is_some() {
                    let lim = f.rules.a - radius(f, o) + 1e-6;
                    assert!(p[0].abs() <= lim && p[1].abs() <= lim, "{foe} at {p:?}");
                    assert_ne!(c.phase, Phase::Walk, "{foe} is held by folded hands");
                }
            });
        }
    }
}

/// The hands as `bo_hand` tells them are where the engine has them: the picture shows what hits.
#[test]
fn the_picture_is_told_every_move() {
    for k in 0..2 {
        let mut worst = 0.0_f64;
        let (events, _) = fight(k, "PIANO", 5, 20.0, |f| {
            let c = &f.brain.boboe[k].closing;
            if c.phase == Phase::Walk {
                return;
            }
            for h in 0..2 {
                let last = f.events.iter().rev();
                let e = last
                    .take_while(|e| e.kind != "bo_open")
                    .find(|e| e.kind == "bo_hand" && num(e, 1) as usize == h);
                let Some(e) = e else {
                    continue;
                };
                let (from, to, secs) = (num(e, 2), num(e, 3), num(e, 4));
                let u = if secs > 0.0 {
                    clamp((f.t - e.t) / secs, 0.0, 1.0)
                } else {
                    1.0
                };
                let whirl = num(e, 5) as i64 == Why::Whirl as i64;
                let u = if whirl { 1.0 - (1.0 - u) * (1.0 - u) } else { smooth(u) };
                let there = bearing(c.angle(h, c.hands[h].at));
                worst = worst.max(geom::wrap(from + (to - from) * u - there).abs());
            }
        });
        assert!(kinds(&events, "bo_hand").len() > 20);
        assert!(
            worst < 12.0 * DEG,
            "a hand is {:.0} degrees from where it is told",
            worst / DEG
        );
    }
}

/// From sixty on a clap catches the beard, and the enemy is back in the hands a beat after it.
#[test]
fn the_beard_brings_it_back_on_the_beat() {
    let mut seen = 0;
    for (k, seed) in [(0, 1), (1, 2), (0, 3)] {
        let (events, beat) = fight(k, "TARGET DUMMY", seed, 90.0, |_| {});
        let caught = kinds(&events, "bo_shut").into_iter().filter(|e| num(e, 8) > 0.5);
        for shut in caught {
            let back = events.iter().find(|e| e.kind == "bo_boink" && e.t > shut.t);
            if let Some(back) = back.filter(|e| e.t < shut.t + 1.5 * beat) {
                assert!((back.t - shut.t - beat).abs() < 0.03, "{}", back.t - shut.t - beat);
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "no beard was caught");
}

/// A special that starts on the clap gets a free enemy and folded hands.
#[test]
fn a_special_takes_the_instrument() {
    let mut seen = 0;
    for k in 0..2 {
        let (events, _) = fight(k, "TARGET DUMMY", 1, 60.0, |_| {});
        for ab in kinds(&events, "ability")
            .into_iter()
            .filter(|e| num(e, 0) as usize == k)
        {
            let shut = events.iter().find(|e| e.kind == "bo_shut" && (e.t - ab.t).abs() < 1e-9);
            if shut.is_some() {
                let fold = events.iter().find(|e| e.kind == "bo_fold" && e.t == ab.t);
                assert_eq!(fold.map(|e| num(e, 1) as i64), Some(1));
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "no special started on a clap");
}

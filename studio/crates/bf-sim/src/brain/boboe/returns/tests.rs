//! Fights for HAPPY RETURNS: its beats, where the cake and the two stand, how it ends, on both sides of the ring.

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
        all.iter()
            .find(|f| f.name == name)
            .expect("it is in the rosters")
            .clone()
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

/// A fight of `secs` seconds with the Bass Oboe in corner `k`, looked at after every step. The special comes at
/// `at` seconds, whatever its level, as soon as it may; the enemy then has `hp` left.
fn fight(k: usize, other: &str, at: f64, hp: f64, secs: f64, mut look: impl FnMut(&Fight)) -> (Vec<Event>, f64) {
    let p = pair(k, other);
    let mut setup = testing::bare_setup(&p, 3);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
        .unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    let mut due = true;
    while f.t < secs && f.t_ko.is_none() {
        sched.step(&mut f);
        let ready = f.t >= at && !super::super::special(&f, k) && super::super::closing::between(&f, k);
        if due && ready && super::super::free(&f, 1 - k) {
            due = false;
            f.balls[1 - k].hp = hp;
            super::super::closing::give_way(&mut f, k);
            start(&mut f, k);
        }
        look(&f);
    }
    (f.events.clone(), f.rules.beat)
}

fn only<'e>(events: &'e [Event], kind: &str) -> &'e Event {
    events
        .iter()
        .find(|e| e.kind == kind)
        .unwrap_or_else(|| panic!("no {kind}"))
}

#[test]
fn it_keeps_its_beats() {
    for k in 0..2 {
        for foe in ["TARGET DUMMY", "TRUMPET", "BASS DRUM"] {
            let (events, beat) = fight(k, foe, 3.0, 50.0, 12.0, |_| {});
            let t0 = only(&events, "bor_start").t;
            assert_eq!(num(only(&events, "bor_start"), 0) as usize, k);
            for (kind, q) in [("bor_cake", SPLAT), ("bor_fire", FIRE), ("bor_end", END)] {
                let e = only(&events, kind);
                assert!(
                    (e.t - t0 - q * beat / 4.0).abs() < 0.01,
                    "{foe}: {kind} at {}",
                    e.t - t0
                );
            }
            assert_eq!(num(only(&events, "bor_end"), 1), 0.0, "{foe}");
        }
    }
}

/// The cake never touches the ropes; the fighter stands beside it at its mark, on its own side of the screen; the
/// enemy sits on it, burns away from the fighter, stays in the ring and is let go at the ropes.
#[test]
fn everybody_is_in_his_place() {
    for k in 0..2 {
        let o = 1 - k;
        for at in [2.0, 3.5, 5.0, 6.5] {
            let mut sat = 0;
            let mut furthest = 0.0_f64;
            let (events, beat) = fight(k, "TRUMPET", at, 60.0, at + 8.0, |f| {
                let Some(s) = &f.brain.boboe[k].returns else { return };
                let q = 4.0 * (f.t - s.t0) / f.rules.beat;
                let (me, foe) = (f.balls[k].p, f.balls[o].p);
                let lim = f.rules.a - radius(f, o) + 1e-6;
                assert!(foe.iter().chain(&me).all(|v| v.abs() <= lim), "{me:?} {foe:?}");
                if (SPLAT..FIRE).contains(&q) {
                    sat += 1;
                    assert!(geom::norm(geom::sub(foe, s.cake)) < 1e-6);
                    assert!(s.cake.iter().all(|v| v.abs() <= CAKE));
                    let gap = geom::sub(me, s.cake);
                    assert!(geom::dot(gap, s.way) < -(MARK - 0.05), "{gap:?}");
                    assert!(f.balls[o].held && f.balls[o].stun > 0.0);
                }
                if s.fire {
                    furthest = furthest.max(geom::dot(geom::sub(foe, s.cake), s.way));
                }
                if q > ROPES {
                    assert!(!f.balls[o].held);
                }
            });
            assert!(sat > 50 && furthest > 1.5, "{furthest}");
            let start = only(&events, "bor_start");
            assert!(matches!(num(start, 3), 1.0 | -1.0));
            assert!(beat > 0.0);
        }
    }
}

/// It takes damage twice; a hit that kills ends it there.
#[test]
fn it_ends_cleanly_when_it_kills() {
    for (hp, how) in [(0.5, "cake"), (12.0, "candles")] {
        let (events, _) = fight(0, "TARGET DUMMY", 3.0, hp, 20.0, |_| {});
        let hits: Vec<String> = events
            .iter()
            .filter(|e| e.kind == "hit" && matches!(e.s(7), "cake" | "candles"))
            .map(|e| e.s(7).to_string())
            .collect();
        assert_eq!(hits.last().map(String::as_str), Some(how));
        assert!(events.iter().any(|e| e.kind == "ko"));
        assert!(events.iter().all(|e| e.kind != "bor_end" || num(e, 1) == 2.0));
    }
}

#[test]
fn a_candle_for_every_ten_years() {
    assert_eq!([0.0, 36.0, 40.0, 41.0, 57.0, 100.0].map(candles), [4, 4, 4, 5, 6, 9]);
}

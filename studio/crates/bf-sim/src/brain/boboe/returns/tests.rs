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
    while f.t < secs && f.balls.iter().all(|b| b.hp > 0.0) {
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
                if (SPLAT..RELIGHT).contains(&q) {
                    sat += 1;
                    assert!(geom::norm(geom::sub(foe, s.cake)) < 1e-6);
                    let (cake, gap) = (to_screen(s.cake), geom::sub(me, s.cake));
                    assert!(cake[0].abs() < CAKE[1] + 1e-6 && cake[1].abs() < CAKE_Z + 1e-6);
                    assert!(cake[0] * to_screen(s.way)[0] > 0.0, "{cake:?}");
                    assert!((geom::dot(gap, s.way) + MARK[0]).abs() < 1e-6, "{gap:?}");
                    assert!(geom::norm(gap) < 2.9, "{gap:?}");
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

/// It hurts twice, and either can be the end of the fight.
#[test]
fn both_hits_can_kill() {
    for (hp, how) in [(1.0, "cake"), (12.0, "candles"), (90.0, "rope_slam")] {
        let (events, _) = fight(0, "TARGET DUMMY", 3.0, hp, 6.4, |_| {});
        let last = events.iter().rfind(|e| e.kind == "hit").map(|e| e.s(7));
        assert_eq!(last, Some(how));
    }
}

/// Something else takes the fighter in the middle of it: the enemy is let go and the cake goes down.
#[test]
fn it_lets_go_when_it_is_broken_off() {
    let p = pair(1, "TARGET DUMMY");
    let mut f = testing::fight(&testing::bare_setup(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    sched.step(&mut f);
    start(&mut f, 1);
    while f.t < f.rules.t_fight + 1.0 {
        sched.step(&mut f);
        f.balls[1].grabbed = f.t > f.rules.t_fight + 0.8;
    }
    let end = only(&f.events, "bor_end");
    assert_eq!(num(end, 1), 1.0);
    assert!(!f.balls[0].held && f.brain.boboe[1].returns.is_none());
}

#[test]
fn a_candle_for_every_ten_years() {
    assert_eq!([0.0, 36.0, 40.0, 41.0, 57.0, 100.0].map(candles), [4, 4, 4, 5, 6, 9]);
}

#[test]
fn it_waits_for_the_ropes_to_be_back() {
    // the SOPRILLO SAX's SMALL WORLD draws the ring in: a special of ours has no room there and comes afterwards
    for k in 0..2 {
        let p = pair(k, "SOPRILLO SAX");
        let mut setup = testing::bare_setup(&p, 3);
        setup
            .rules
            .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
            .unwrap();
        let mut f = testing::fight(&setup, false);
        let mut sched = Schedule::new(&mut f);
        sched.step(&mut f);
        let ab = &p[k].unlock2;
        while !super::super::closing::between(&f, k) || !super::super::takeable(&f, 1 - k) {
            sched.step(&mut f);
        }
        assert!(!super::super::taken(&f, k, ab));
        let full = f.rules.a;
        f.rules.a = 1.85;
        assert!(super::super::taken(&f, k, ab));
        assert!(!super::super::due(&f, k));
        // and one that is started all the same stands inside the ropes
        start(&mut f, k);
        assert!(f.brain.boboe[k].returns.is_some());
        f.rules.a = full;
    }
}

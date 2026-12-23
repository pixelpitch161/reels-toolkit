//! Fights for THE LAST GRAIN: it runs its nine beats in both corners, the enemy stays inside the ropes and lives until
//! the burst, and it lets go whatever breaks it off.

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

/// A fight with the Bass Oboe in corner `k` whose special is fired on beat `on`, for `beats` more; `each` may meddle
/// after every step (it is given the quarters since the start).
fn fight(k: usize, on: i64, beats: f64, each: impl FnMut(&mut Fight, f64)) -> (Vec<Event>, f64) {
    fight_with("TARGET DUMMY", k, on, beats, each)
}

/// [`fight`] with an opponent by name.
fn fight_with(other: &str, k: usize, on: i64, beats: f64, mut each: impl FnMut(&mut Fight, f64)) -> (Vec<Event>, f64) {
    let p = pair(k, other);
    let mut setup = testing::bare_setup(&p, 4);
    let mut forms = [Value::Int(1), Value::Int(1)];
    forms[k] = Value::Int(2);
    let rules = [
        ("rework", Value::Int(2)),
        ("forms", Value::List(forms.to_vec())),
        ("lab", Value::List(vec![Value::Str(format!("@low:{on}"))])),
    ];
    let rules: BTreeMap<_, _> = rules.into_iter().map(|(n, v)| (n.to_string(), v)).collect();
    setup.rules.apply(&rules).unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let mut t0 = None;
    while f.t_ko.is_none() && f.t < 60.0 && t0.is_none_or(|t| f.t < t + beats * beat) {
        if t0.is_none() {
            // (no level comes, so no other special is under way on that beat)
            f.balls[k].dealt = 0.0;
        }
        sched.step(&mut f);
        if t0.is_none() && f.brain.boboe[k].grain.is_some() {
            t0 = Some(f.t);
        }
        if let Some(t0) = t0 {
            let q = (f.t - t0) / (beat / 4.0);
            each(&mut f, q);
        }
    }
    (f.events.clone(), beat)
}

fn of<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

#[test]
fn the_moments_come_in_order() {
    assert!(MOMENTS.windows(2).all(|m| m[0].0 <= m[1].0));
    // the big ones on the beat
    for q in [MEET, TURN[1], TINK, FALL[1], BURST, END] {
        assert_eq!(q % 4.0, 0.0);
    }
    // the silence is half a beat at least
    const { assert!(TAP - TINK >= 2.0) };
}

#[test]
fn the_turn_leans_back_goes_over_and_comes_to_rest() {
    assert_eq!(turned(TURN[0]), 0.0);
    assert!((turned(TURN[0] + 1.0) + LEAN).abs() < 1e-9);
    assert!((turned(TURN[1]) - 180.0).abs() < 1e-9);
    let most = (0..600)
        .map(|i| turned(TURN[0] + 0.01 * f64::from(i)))
        .fold(0.0, f64::max);
    assert!((180.5..=180.0 + LEAN + 1e-9).contains(&most), "{most}");
    // it never jumps
    for i in 0..600 {
        let q = TURN[0] - 0.1 + 0.01 * f64::from(i);
        assert!((turned(q + 0.01) - turned(q)).abs() < 1.2, "at {q}");
    }
}

/// All nine beats, in both corners: every moment once, the enemy held inside the ropes until it is shot out, on the
/// side away from the fighter.
#[test]
fn it_runs_its_nine_beats_in_both_corners() {
    for k in 0..2 {
        let o = 1 - k;
        let mut most = 0.0f64;
        let (events, beat) = fight(k, 8, 14.0, |f, q| {
            if q > 0.0 && q < FREE - 0.1 {
                assert!(f.balls[o].held, "let go at {q}");
                most = most.max(f.balls[o].p[0].abs()).max(f.balls[o].p[1].abs());
            }
        });
        assert!(most <= 2.4 + 1e-6, "{most}");
        let start = of(&events, "bog_start")[0];
        for (kind, q) in [
            ("bog_meet", MEET),
            ("bog_cork", TURN[1]),
            ("bog_tink", TINK),
            ("bog_tap", TAP),
            ("bog_tick", FALL[1]),
            ("bog_burst", BURST),
            ("bog_end", END),
        ] {
            let e = of(&events, kind);
            assert_eq!(e.len(), 1, "{kind}");
            assert!((e[0].t - start.t - q * beat / 4.0).abs() < 0.02, "{kind} at {}", e[0].t);
        }
        assert_eq!(num(of(&events, "bog_end")[0], 1), 0.0);
        let free = of(&events, "bog_free")[0];
        let way = to_screen([num(free, 3), num(free, 4)]);
        assert!(way[1] > 0.9 && way[0] * num(start, 2) < 0.0, "{way:?}");
        // the fighter stands on its side
        let steps = of(&events, "bo_walk");
        let last = steps.iter().rfind(|e| e.t < start.t + MEET * beat / 4.0).unwrap();
        let there = to_screen([num(last, 3), num(last, 4)]);
        assert!((there[0] - num(start, 2) * BESIDE[0]).abs() < 0.05, "{there:?}");
        // four, the cork, the burst; the swing does nothing
        let hits: Vec<&str> = events
            .iter()
            .filter(|e| e.kind == "hit" && e.t > start.t + 0.01 && e.t < free.t)
            .filter_map(|e| match &e.fields[5] {
                Value::Str(how) => Some(how.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            hits,
            ["sandfall", "sandfall", "sandfall", "sandfall", "cork", "last_grain"]
        );
    }
}

/// An enemy that is nearly beaten lives until the burst, and falls to it.
#[test]
fn nothing_before_the_burst_beats_the_enemy() {
    let (events, beat) = fight(0, 8, 14.0, |f, q| {
        if q < 1.0 {
            f.balls[1].hp = 2.0;
        }
    });
    let start = of(&events, "bog_start")[0].t;
    let burst = of(&events, "bog_burst");
    assert_eq!(burst.len(), 1, "it fell before");
    assert!((burst[0].t - start - BURST * beat / 4.0).abs() < 0.02);
}

/// Taken by something else in the middle of it, the enemy is let go and the special says so once.
#[test]
fn it_ends_cleanly_when_it_is_broken_off() {
    for q0 in [1.0, 7.0, 13.0, 25.0, 33.0] {
        let (events, _) = fight(0, 8, 44.0, |f, q| {
            f.balls[1].hp = f.rules.hp;
            if q >= q0 && f.brain.boboe[0].grain.is_some() {
                f.balls[1].grabbed = true;
            } else if f.balls[1].grabbed {
                assert!(!f.balls[1].held);
                f.balls[1].grabbed = false;
            }
        });
        let end = of(&events, "bog_end");
        assert_eq!(end.len(), 1);
        assert_eq!(num(end[0], 1), 1.0);
        assert!(of(&events, "bog_burst").is_empty() || q0 > BURST);
        // the clock goes on
        assert!(of(&events, "bo_open").iter().any(|e| e.t > end[0].t), "after {q0}");
    }
}

/// A special of the enemy's own that comes due inside the glass waits until it is out.
#[test]
fn the_enemys_own_special_waits_outside_the_glass() {
    let mut due = false;
    let (events, _) = fight_with("BASS DRUM", 0, 8, 34.0, |f, q| {
        if !due && q > POUR[1] {
            due = true;
            f.balls[1].ready = [Some(f.t); 2];
        }
    });
    let start = of(&events, "bog_start")[0].t;
    let free = of(&events, "bog_free")[0].t;
    assert_eq!(num(of(&events, "bog_end")[0], 1), 0.0);
    let rolls = of(&events, "drum_roll");
    assert!(rolls.iter().all(|e| e.t < start || e.t > free));
    assert!(rolls.iter().any(|e| e.t > free), "it never came");
}

/// Its health falls under the mark while the hands are out: the loop ends as it would, and then the clock does not open
/// again before the glass.
#[test]
fn the_clock_does_not_open_before_it() {
    for other in ["TARGET DUMMY", "SNARE DRUM", "CONTRABASS"] {
        let p = pair(0, other);
        let mut setup = testing::bare_setup(&p, 4);
        setup
            .rules
            .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
            .unwrap();
        let mut f = testing::fight(&setup, false);
        let mut sched = Schedule::new(&mut f);
        let mut low = None;
        while f.t < 40.0 && of(&f.events, "bog_start").is_empty() {
            f.balls[0].dealt = 0.0;
            f.balls[1].hp = f.rules.hp;
            sched.step(&mut f);
            if low.is_none() && f.t > 8.0 && !super::super::closing::between(&f, 0) {
                low = Some(f.t);
            }
            f.balls[0].hp = if low.is_some() {
                0.9 * f.rules.low_hp
            } else {
                f.rules.hp
            };
        }
        let (low, start) = (low.unwrap(), of(&f.events, "bog_start")[0].t);
        assert!(start - low < 7.0 * f.rules.beat, "{other}: {low} to {start}");
        assert!(of(&f.events, "bo_open").iter().all(|e| e.t <= low), "{other}");
    }
}

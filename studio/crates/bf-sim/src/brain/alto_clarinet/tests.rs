//! Scripted fights for the ALTO CLARINET: the WHACK, the seat and the way out in order, a better seat for every WHACK
//! that lands, both endings of MUSICAL CHAIRS, the nine falls and the one crash of CHAIR REACTION, FIRST CHAIR from its
//! shadow to the floor, and, against every fighter there is, that a chair never fights another move for the enemy.

use std::collections::{BTreeMap, BTreeSet};

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// Every fighter there is.
fn everybody() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    all
}

/// The Alto Clarinet and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let all = everybody();
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(NAME), find(other)]
}

/// A rework fight with the Alto Clarinet on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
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

/// Steps the fight until `kind` has been seen `n` times (at most `limit` steps).
fn until(f: &mut Fight, sched: &mut Schedule, kind: &str, n: usize, limit: usize) {
    let mut steps = 0;
    while seen(&f.events, kind).len() < n {
        sched.step(f);
        steps += 1;
        assert!(
            steps < limit,
            "{kind} came {} times of {n}",
            seen(&f.events, kind).len()
        );
    }
}

#[test]
fn an_alto_clarinet_is_on_in_every_fight_and_nobody_else_is() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    assert!(on(&f, 0) && !on(&f, 1));
    assert!(on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..200 {
        sched.step(&mut f);
    }
    assert!(f.balls[0].resting && (f.balls[0].guard - FRAIL).abs() < 1e-12);
    assert!(!f.balls[1].resting);
}

#[test]
fn every_whack_that_lands_sits_them_down_throws_them_out_and_gets_a_better_seat() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    // (no special comes in between)
    f.balls[1].hp = 1e9;
    f.rules.lv_dmg = (1e9, 1e9);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "ac_out", 8, 40_000);
    let mine: Vec<&Event> = f
        .events
        .iter()
        .filter(|e| ["ac_wind", "ac_whack", "ac_plop", "ac_out"].contains(&e.kind.as_str()))
        .collect();
    let beat = f.rules.beat;
    let mut seats = Vec::new();
    for four in mine.as_chunks::<4>().0 {
        let kinds: Vec<&str> = four.iter().map(|e| e.kind.as_str()).collect();
        assert_eq!(kinds, ["ac_wind", "ac_whack", "ac_plop", "ac_out"]);
        let seat = num(four[0], 1) as usize;
        let b = |i: usize| (four[i].t - num(four[0], 3)) / beat;
        assert!((b(0) + WIND).abs() < 0.03 && b(1).abs() < 0.03 && (b(2) - PLOP).abs() < 0.03);
        assert!((b(3) - OUT[seat]).abs() < 0.03, "seat {seat} throws out at {}", b(3));
        // it leaves the seat with floor in front of it
        let (at, way) = ([num(four[3], 2), num(four[3], 3)], [num(four[3], 4), num(four[3], 5)]);
        assert!(room(at, way, 2.4) > 0.4, "thrown into the ropes at {at:?} {way:?}");
        seats.push(seat);
    }
    assert_eq!(seats, [0, 1, 2, 3, RECLINER, SOFA, OFFICE, SOFA]);
    let tags = seen(&f.events, "ac_wind").iter().filter(|e| num(e, 4) == 1.0).count();
    assert_eq!(tags, 4, "each rank shows its tag once");
}

#[test]
fn musical_chairs_goes_either_way() {
    let mut won = BTreeSet::new();
    for seed in 0..12 {
        let p = pair("TARGET DUMMY");
        let mut f = testing::fight(&rework(&p, seed), false);
        f.balls[1].hp = 1e9;
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "ac_mend", 1, 30_000);
        let at = |kind: &str| seen(&f.events, kind).first().map(|e| e.t);
        let start = seen(&f.events, "ac_music")[0];
        let b = |t: f64| (t - num(start, 1)) / num(start, 2);
        let alto = seen(&f.events, "ac_alto")[0];
        assert!((b(alto.t) - chairs::STOP).abs() < 0.03);
        let who = num(alto, 1) as i64;
        won.insert(who);
        match who {
            0 => assert!(at("ac_whip") < at("ac_whump") && at("ac_boot").is_none()),
            1 => assert!(at("ac_boot").is_some() && at("ac_whump").is_none()),
            _ => {}
        }
        let clang = seen(&f.events, "ac_clang")[0];
        assert!((b(clang.t) - chairs::CLANG).abs() < 0.03);
        assert!(!f.balls[0].held && !f.balls[1].held);
        assert_eq!(num(seen(&f.events, "ac_mend")[0], 1), 0.0, "seed {seed}: broken off");
    }
    assert!(won.contains(&0) && won.contains(&1), "always the same one: {won:?}");
}

#[test]
fn chair_reaction_tips_all_nine_in_order_and_the_biggest_falls_once() {
    let mut hit = 0;
    for seed in 0..6 {
        let p = pair("TARGET DUMMY");
        let mut f = testing::fight(&rework(&p, seed), false);
        f.balls[1].hp = 1e9;
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "ac_rend", 1, 60_000);
        let tips: Vec<i64> = seen(&f.events, "ac_tip").iter().map(|e| num(e, 1) as i64).collect();
        assert_eq!(tips, (0..9).collect::<Vec<i64>>());
        assert!(seen(&f.events, "ac_clip").len() <= 4);
        let crash = seen(&f.events, "ac_crash");
        assert_eq!(crash.len(), 1);
        hit += i64::from(num(crash[0], 3) > 0.0);
        assert!(!f.balls[0].held);
    }
    assert!(hit >= 4, "the biggest hit a still enemy {hit} times of 6");
}

#[test]
fn first_chair_comes_only_at_low_health_and_ends_on_the_floor() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..600 {
        sched.step(&mut f);
    }
    assert!(seen(&f.events, "ac_giant").is_empty(), "at full health it never starts");
    f.balls[0].hp = f.rules.low_hp - 1.0;
    f.balls[1].hp = 1e9;
    until(&mut f, &mut sched, "ac_gend", 1, 9_000);
    let named = f
        .events
        .iter()
        .any(|e| e.kind == "ability" && e.fields.contains(&Value::Str("FIRST CHAIR".to_string())));
    assert!(named, "it is announced by its name");
    let at = |kind: &str| {
        let v = seen(&f.events, kind);
        assert_eq!(v.len(), 1, "{kind}");
        v[0].t
    };
    assert_eq!(seen(&f.events, "ac_leg").len(), 4);
    assert!(at("ac_giant") < at("ac_snap") && at("ac_snap") < at("ac_spring"));
    assert!(at("ac_spring") < at("ac_splat") && at("ac_splat") < at("ac_thud"));
    assert!(!f.balls[0].held && !f.balls[1].held);
    assert!(
        seen(&f.events, "ac_out")
            .iter()
            .all(|e| e.t <= at("ac_giant") || e.t >= at("ac_gend"))
    );
}

/// Against every fighter there is, for whole fights: a chair lets go of the enemy as soon as another move has it,
/// everybody stays in the ring, and nobody is left in a chair when the fight is over.
#[test]
fn a_chair_never_fights_another_move_for_the_enemy() {
    for other in everybody() {
        if other.name == NAME || other.name == "TARGET DUMMY" {
            continue;
        }
        let p = pair(&other.name);
        for seed in 0..2 {
            let mut setup = rework(&p, seed);
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let (mut was, mut jumped) = (None::<V2>, false);
            for n in 0..60_000 {
                sched.step(&mut f);
                let s = &f.brain.altcl[0];
                let mine = s.shot.as_ref().is_some_and(|x| x.ride.is_some())
                    || s.first.as_ref().is_some_and(first::First::has)
                    || s.chairs.as_ref().is_some_and(chairs::Chairs::has);
                let q = f.balls[1].p;
                for b in &f.balls {
                    assert!(
                        b.p.iter().chain(&b.v).all(|x| x.is_finite()) && b.p[0].abs() < 4.6 && b.p[1].abs() < 4.6,
                        "{} seed {seed} step {n}: {:?} {:?}",
                        other.name,
                        b.p,
                        b.v
                    );
                }
                // (another rule may have moved it: then the chair lets go on the very next step)
                assert!(
                    !(jumped && mine),
                    "{} seed {seed} step {n}: two moves have the enemy",
                    other.name
                );
                jumped = mine && was.is_some_and(|p| geom::norm(geom::sub(q, p)) > 0.4);
                was = mine.then_some(q);
                if f.balls.iter().any(|b| b.hp <= 0.0) {
                    f.winner = Some(usize::from(f.balls[0].hp <= 0.0));
                    break;
                }
            }
            // a second more: whoever won, nobody hangs in a chair
            for _ in 0..200 {
                sched.step(&mut f);
            }
            let s = &f.brain.altcl[0];
            assert!(
                s.shot.is_none() && !special(&f, 0),
                "{} seed {seed}: a chair goes on",
                other.name
            );
            assert!(!f.balls[0].held || f.brain.altcl[0].ready, "{}", other.name);
        }
    }
}

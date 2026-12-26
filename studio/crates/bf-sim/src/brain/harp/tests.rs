//! Scripted fights for the HARP's second form: the bar of GLISSANDO, the fish that keep the score, the rally, HIC, the
//! three specials beat by beat, that nothing but their last hits ends a fight, that nobody keeps the seal from acting, and
//! that the starter Harp is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// HARP and an opponent from the rosters.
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

/// A fight under the newest ground rules with the HARP (left) in the form `form`, its opponent in its newest.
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

#[test]
fn only_a_reworked_harp_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let f = testing::fight(setup, false);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false), "the opponent is no harp");
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
}

#[test]
fn the_starter_harp_fights_as_it_always_did_and_the_seal_lays_no_strings() {
    let p = pair("TRUMPET");
    let run = |form: i64| {
        let mut f = testing::fight(&rework(&p, 3, form), false);
        let mut sched = Schedule::new(&mut f);
        while f.t < 40.0 && f.winner.is_none() {
            sched.step(&mut f);
        }
        let strings = f.trap.strings.len() + hits(&f.events, "trap").len();
        let ours = f.events.iter().filter(|e| e.kind.starts_with("hp")).count();
        let names: Vec<String> = seen(&f.events, "ability")
            .iter()
            .filter(|e| e.fields[0] == Value::Int(0))
            .map(|e| match &e.fields[1] {
                Value::Str(s) => s.clone(),
                _ => String::new(),
            })
            .collect();
        (strings, ours, names)
    };
    let (_, ours, names) = run(1);
    assert_eq!(ours, 0);
    assert!(
        !names.is_empty()
            && names
                .iter()
                .all(|n| ["PLUCK", "ANGEL WINGS", "47 STRINGS"].contains(&n.as_str()))
    );
    let (strings, ours, names) = run(FORM);
    assert!(ours > 0 && strings == 0);
    assert!(
        !names.is_empty()
            && names
                .iter()
                .all(|n| ["HARP SEAL", "SEALED", "ORCA-STRA"].contains(&n.as_str()))
    );
}

#[test]
fn a_glissando_is_a_bar_and_a_slap_that_lands_is_paid_with_a_fish() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "hp_slide", 1, 10.0);
    let t0 = num(seen(&f.events, "hp_slide")[0], 1);
    until(&mut f, &mut sched, "hp_tink", 1, 5.0);
    assert!(on_time(&f, &beats(&f, "hp_toss", t0), &[1.0]));
    assert!(on_time(&f, &beats(&f, "hp_slap", t0), &[2.0]));
    assert!(on_time(&f, &beats(&f, "hp_tink", t0), &[3.0]));
    assert_eq!(
        hits(&f.events, "slap").len(),
        1,
        "it reaches a still enemy with its first slide"
    );
    // (the first catch just gets under the ball, and the fish is still in the air)
    assert_eq!(num(seen(&f.events, "hp_tink")[0], 1), 0.0);
    assert_eq!(f.brain.harp[0].fish, 0);
    until(&mut f, &mut sched, "hp_slap", 2, 5.0);
    assert_eq!(f.brain.harp[0].fish, 1);
}

#[test]
fn from_four_fish_on_the_enemy_comes_back_for_a_second_slap() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.brain.harp[0].fish = RALLY;
    until(&mut f, &mut sched, "hp_bow", 1, 15.0);
    let t0 = seen(&f.events, "hp_fly")[0].t - 2.0 * f.rules.beat;
    assert!(on_time(&f, &beats(&f, "hp_fly", t0), &[2.0, 3.0]));
    assert!(on_time(&f, &beats(&f, "hp_slap", t0), &[2.0, 4.0]));
    assert!(on_time(&f, &beats(&f, "hp_tink", t0), &[3.0, 5.0]));
    assert!(on_time(&f, &beats(&f, "hp_bow", t0), &[6.0]));
    assert_eq!(hits(&f.events, "slap2").len(), 1);
    assert!(
        !f.balls[1].held && f.brain.harp[0].hand.is_none(),
        "it is on its own feet again"
    );
}

#[test]
fn a_hard_hit_while_the_ball_is_up_costs_a_fish_and_the_slap() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.brain.harp[0].fish = 2;
    until(&mut f, &mut sched, "hp_toss", 1, 10.0);
    f.balls[0].hp -= HARD + 1.0;
    until(&mut f, &mut sched, "hp_tink", 1, 5.0);
    assert_eq!(seen(&f.events, "hp_hic").len(), 1);
    assert_eq!(f.brain.harp[0].fish, 1);
    assert!(seen(&f.events, "hp_slap").is_empty(), "the slap to come is lost");
    // it digs in for the next bar, and slaps again
    assert!(f.t < f.brain.harp[0].braced);
    until(&mut f, &mut sched, "hp_slap", 1, 5.0);
}

#[test]
fn harp_seal_fires_the_enemy_from_corner_post_to_corner_post() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    special(&mut f, &mut sched, Slot::Unlock1, "hpb_end");
    let t0 = num(seen(&f.events, "hpb_bend")[0], 1);
    assert!(on_time(&f, &beats(&f, "hpb_pluck", t0), &[4.0, 4.5]));
    assert!(on_time(&f, &beats(&f, "hpb_twang", t0), &[5.0, 6.0]));
    assert!(on_time(&f, &beats(&f, "hpb_post", t0), &[5.5, 6.5, 7.5]));
    assert!(on_time(&f, &beats(&f, "hpb_end", t0), &[8.0]));
    assert_eq!(
        (hits(&f.events, "strings").len(), hits(&f.events, "post").len()),
        (4, 3)
    );
    // the last post is the opposite one
    let posts = seen(&f.events, "hpb_post");
    assert!((num(posts[0], 2) + num(posts[2], 2)).abs() < 1e-9 && (num(posts[0], 3) + num(posts[2], 3)).abs() < 1e-9);
    assert!(!f.balls[1].held && !special_on(&f));
}

fn special_on(f: &Fight) -> bool {
    super::special(f, 0) || f.brain.harp[0].hand.is_some() || f.brain.harp[0].stand.is_some()
}

#[test]
fn sealed_folds_the_ring_and_bursts_on_its_eleventh_beat() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    special(&mut f, &mut sched, Slot::Unlock2, "hpc_end");
    let t0 = num(seen(&f.events, "hpc_start")[0], 1);
    assert!(on_time(&f, &beats(&f, "hpc_in", t0), &[5.0]));
    assert!(on_time(&f, &beats(&f, "hpc_splat", t0), &[7.0]));
    assert!(on_time(&f, &beats(&f, "hpc_burst", t0), &[11.0]));
    assert!(on_time(&f, &beats(&f, "hpc_end", t0), &[12.0]));
    assert_eq!(
        (hits(&f.events, "splat").len(), hits(&f.events, "letter").len()),
        (1, 1)
    );
    assert_eq!(num(seen(&f.events, "hpc_end")[0], 1), 1.0);
    assert!(!f.balls[1].held && !special_on(&f));
}

#[test]
fn orca_stra_is_paid_with_every_fish_and_leaves_four() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.brain.harp[0].fish = 6;
    special(&mut f, &mut sched, Slot::Low, "hpd_hole");
    assert_eq!(f.brain.harp[0].fish, 0, "the heap is gone");
    until(&mut f, &mut sched, "hpd_end", 1, 10.0);
    let t0 = num(seen(&f.events, "hpd_start")[0], 1);
    assert!(on_time(&f, &beats(&f, "hpd_hole", t0), &[9.0]));
    assert!(on_time(&f, &beats(&f, "hpd_breach", t0), &[10.0]));
    assert!(on_time(&f, &beats(&f, "hpd_tail", t0), &[14.0]));
    assert!(on_time(&f, &beats(&f, "hpd_end", t0), &[16.0]));
    let count = |how: &str| hits(&f.events, how).len();
    assert_eq!((count("breach"), count("tap"), count("tail")), (1, 2, 1));
    assert_eq!(f.brain.harp[0].fish, RALLY);
    assert!(!f.balls[1].held && !special_on(&f));
}

#[test]
fn only_the_last_hit_of_a_special_ends_the_fight() {
    let p = pair("TARGET DUMMY");
    for (slot, how) in [(Slot::Unlock1, "post"), (Slot::Unlock2, "letter"), (Slot::Low, "tail")] {
        let mut f = testing::fight(&rework(&p, 2, FORM), false);
        let mut sched = Schedule::new(&mut f);
        if slot == Slot::Low {
            f.balls[0].hp = 20.0;
        } else {
            f.balls[0].ready[slot.index()] = Some(f.t);
        }
        while !super::special(&f, 0) {
            sched.step(&mut f);
        }
        f.balls[1].hp = 3.0;
        while f.winner.is_none() && f.balls[1].hp > 0.0 {
            sched.step(&mut f);
            assert!(f.t < 30.0, "{how} never ended it");
        }
        let last = f.events.iter().rev().find(|e| e.kind == "hit").expect("a hit");
        assert_eq!(last.fields[5], Value::Str(how.to_string()));
    }
}

#[test]
fn a_shield_does_not_help_from_the_inside() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.balls[0].ready[Slot::Unlock2.index()] = Some(f.t);
    until(&mut f, &mut sched, "hpc_in", 1, 15.0);
    f.balls[1].shield = 60.0;
    until(&mut f, &mut sched, "hpc_burst", 1, 10.0);
    assert_eq!(
        (hits(&f.events, "splat").len(), hits(&f.events, "letter").len()),
        (1, 1)
    );
}

#[test]
fn nobody_keeps_it_from_acting() {
    for other in [
        "BASSOON",
        "CONTRABASS",
        "TUBA",
        "CELLO",
        "SOPRILLO SAX",
        "CONTRA-ALTO CLARINET",
        "VIBRAPHONE",
        "HARP",
    ] {
        let p = pair(other);
        for seed in 1..=2 {
            let mut setup = rework(&p, seed, FORM);
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let (beat, tag) = (f.rules.beat, format!("{other}, seed {seed}"));
            let mut low = None;
            let mut since = f.t;
            while f.t < 50.0 && f.balls[0].hp > 0.0 && f.balls[1].hp > 0.0 {
                sched.step(&mut f);
                let o = &f.balls[1];
                assert!(
                    f.balls.iter().all(|b| b.p[0].is_finite() && b.p[1].is_finite()),
                    "{tag}"
                );
                // the enemy is only ever held by a hand that knows it
                if f.brain.harp[0].hand.is_some() {
                    assert!(o.held || gone(&f, 1), "{tag}: a hand with nothing in it at {}", f.t);
                }
                // it is not idle for long: its longest special is 16 beats
                let idle = f.brain.harp[0].slap.is_none() && !super::special(&f, 0);
                if !idle || stopped(&f, 0) {
                    since = f.t;
                }
                assert!(f.t < since + 6.0 * beat, "{tag}: it has done nothing since {since}");
                // ORCA-STRA comes as soon as what is under way is over
                if f.balls[0].hp < f.rules.low_hp && low.is_none() {
                    low = Some(f.t);
                }
                if let Some(t0) = low {
                    assert!(f.balls[0].low_done || f.t < t0 + 40.0 * beat, "{tag}: no low special");
                }
            }
            assert!(!seen(&f.events, "hp_slap").is_empty(), "{tag}");
        }
    }
}

#[test]
fn no_two_fights_are_alike() {
    let p = pair("TARGET DUMMY");
    let run = |seed: u64| {
        let mut f = testing::fight(&rework(&p, seed, FORM), false);
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "hp_slap", 2, 15.0);
        f.balls[1].hp
    };
    assert_eq!(run(5), run(5));
    assert!((run(5) - run(6)).abs() > 1e-6);
}

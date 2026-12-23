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

/// Makes the special in `slot` due now, and no other.
fn due_now(f: &mut Fight, slot: Slot) {
    let t = f.t;
    f.balls[0].level = 3;
    f.balls[0].ready = [None; 2];
    if slot == Slot::Low {
        f.balls[0].hp = 20.0;
    } else {
        f.balls[0].ready[slot.index()] = Some(t);
    }
}

/// Makes the special in `slot` due now, against the still dummy, and fights on until `ends` has been seen.
fn special(f: &mut Fight, sched: &mut Schedule, slot: Slot, ends: &str) {
    due_now(f, slot);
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
        if (i == 0 && ours && !stopped(f, 0) || i == 1 && (had || has)) && d > big[i].0 {
            big[i] = (d, f.t);
        }
    }
}

#[test]
fn only_a_reworked_contrabass_clarinet_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let f = testing::fight(setup, false);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(
        ready(&rework(&p, 1, FORM)),
        (true, false),
        "the opponent is no contrabass clarinet"
    );
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
}

#[test]
fn the_starter_fights_as_it_always_did_and_the_tug_blows_no_foghorn() {
    let p = pair("TRUMPET");
    let run = |form: i64| {
        let mut f = testing::fight(&rework(&p, 3, form), false);
        let mut sched = Schedule::new(&mut f);
        while f.t < 40.0 && f.winner.is_none() {
            sched.step(&mut f);
        }
        let horns = seen(&f.events, "horn").len();
        let ours = f.events.iter().filter(|e| e.kind.starts_with("kc")).count();
        let names: Vec<String> = seen(&f.events, "ability")
            .iter()
            .filter(|e| e.fields[0] == Value::Int(0))
            .map(|e| match &e.fields[1] {
                Value::Str(s) => s.clone(),
                _ => String::new(),
            })
            .collect();
        (horns, ours, names)
    };
    let all = |names: &[String], of: [&str; 3]| !names.is_empty() && names.iter().all(|n| of.contains(&n.as_str()));
    let (horns, ours, names) = run(1);
    assert!(horns > 0 && ours == 0);
    assert!(all(&names, ["FOG BANK", "MOTORBOAT", "SHIP'S HORN"]), "{names:?}");
    let (horns, ours, names) = run(FORM);
    assert!(horns == 0 && ours > 0);
    assert!(all(&names, ["OH BUOY", "SHIP AHOY", "BIGGER BOAT"]), "{names:?}");
}

#[test]
fn tug_life_is_a_bar_and_a_shove_that_lands_hauls_the_thing_in_the_fog_a_step() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "kc_toot", 2, 12.0);
    let t0 = num(seen(&f.events, "kc_toot")[0], 2);
    assert!(on_time(&f, &beats(&f, "kc_toot", t0), &[0.0, 4.0]));
    assert!(on_time(&f, &beats(&f, "kc_sail", t0), &[1.0]));
    assert!(on_time(&f, &beats(&f, "kc_bomp", t0), &[2.0]));
    assert!(on_time(&f, &beats(&f, "kc_twang", t0), &[3.0]));
    let slams = beats(&f, "rope_slam", t0);
    assert!(slams.len() == 1 && slams[0] > 3.0 && slams[0] < 3.8, "{slams:?}");
    assert_eq!(
        hits(&f.events, "bomp").len(),
        1,
        "it reaches a still enemy with its first shove"
    );
    assert_eq!(f.brain.cbclar[0].steps, 1);
    // the toots say which way it comes round, and that is where it goes
    let toots = num(seen(&f.events, "kc_toot")[0], 1);
    assert_eq!(num(seen(&f.events, "kc_sail")[0], 3), toots);
    assert!(!f.balls[1].held && f.brain.cbclar[0].hand.is_none());
}

#[test]
fn the_steps_end_at_six() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.balls[1].hp = 1000.0;
    f.balls[0].level = 3;
    until(&mut f, &mut sched, "kc_toot", 12, 40.0);
    let steps: Vec<f64> = seen(&f.events, "kc_step").iter().map(|e| num(e, 1)).collect();
    assert_eq!(steps, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
}

#[test]
fn three_toots_lay_the_rope_round_the_feet_of_an_enemy_before_the_post() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.balls[1].p = [-2.3, -2.3];
    f.balls[0].p = [0.0, 0.0];
    until(&mut f, &mut sched, "kc_snap", 1, 10.0);
    let t0 = num(seen(&f.events, "kc_toot")[0], 2);
    assert_eq!(num(seen(&f.events, "kc_toot")[0], 1), 3.0);
    assert!(on_time(&f, &beats(&f, "kc_snap", t0), &[3.0]));
    assert_eq!(seen(&f.events, "kc_loop").len(), 2, "it lies still before it snaps");
    assert_eq!((hits(&f.events, "rope_trip").len(), f.brain.cbclar[0].steps), (1, 1));
    assert!(f.brain.cbclar[0].flight.is_some(), "over the rope it goes");
}

#[test]
fn a_hard_hit_while_it_sails_costs_the_shove_but_not_two_bars_running() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "kc_sail", 1, 10.0);
    f.balls[0].hp -= HARD + 1.0;
    until(&mut f, &mut sched, "kc_sail", 2, 5.0);
    assert_eq!(seen(&f.events, "kc_spin").len(), 1);
    assert!(seen(&f.events, "kc_bomp").is_empty(), "the shove is lost");
    f.balls[0].hp -= HARD + 1.0;
    until(&mut f, &mut sched, "kc_bomp", 1, 5.0);
    assert_eq!(seen(&f.events, "kc_spin").len(), 1, "it digs in");
}

#[test]
fn a_shove_broken_off_before_its_touch_is_owed_on_the_next_beat() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    // one that has touched is done with: the next one comes with the next bar
    until(&mut f, &mut sched, "kc_bomp", 1, 10.0);
    let off = f.t;
    stop(&mut f, 0);
    until(&mut f, &mut sched, "kc_toot", 2, 5.0);
    assert!(f.t - off > 1.5 * f.rules.beat, "it waited for {} s", f.t - off);
    // one that has not comes at once
    until(&mut f, &mut sched, "kc_sail", 2, 5.0);
    let off = f.t;
    stop(&mut f, 0);
    until(&mut f, &mut sched, "kc_toot", 3, 5.0);
    assert!(f.t - off < 1.1 * f.rules.beat, "it waited for {} s", f.t - off);
}

fn special_on(f: &Fight) -> bool {
    super::special(f, 0) || f.brain.cbclar[0].hand.is_some() || f.brain.cbclar[0].stand.is_some()
}

#[test]
fn oh_buoy_goes_up_with_the_fourth_touch() {
    let p = pair("TARGET DUMMY");
    let mut seconds = 0;
    for seed in 1..=8 {
        let mut f = testing::fight(&rework(&p, seed, FORM), false);
        let mut sched = Schedule::new(&mut f);
        f.balls[1].hp = 1000.0;
        special(&mut f, &mut sched, Slot::Unlock1, "kcm_end");
        let t0 = num(seen(&f.events, "kcm_start")[0], 1);
        let by: Vec<f64> = seen(&f.events, "kcm_touch").iter().map(|e| num(e, 3)).collect();
        let on = num(seen(&f.events, "kcm_boom")[0], 3);
        if by == [1.0, 2.0, 1.0, 2.0] {
            assert!(on_time(&f, &beats(&f, "kcm_touch", t0), &[4.0, 5.0, 6.0, 7.0]));
            assert!(on_time(&f, &beats(&f, "kcm_boom", t0), &[7.0]));
            assert!(on_time(&f, &beats(&f, "kcm_end", t0), &[9.0]));
            assert!(on == 2.0 || on == 3.0);
            assert_eq!(hits(&f.events, "mine").len(), on as usize - 1);
        } else {
            // hit back hard: it is the tug that has it
            assert_eq!(by, [1.0, 3.0, 1.0]);
            assert!(on_time(&f, &beats(&f, "kcm_boom", t0), &[6.0]));
            assert!(on == 1.0 || on == 3.0);
            seconds += 1;
        }
        assert!(!special_on(&f) && !f.balls[1].held);
    }
    assert!((1..=4).contains(&seconds), "{seconds} of 8 came back hard");
}

#[test]
fn a_later_buoy_is_shorter_every_time() {
    let p = pair("TARGET DUMMY");
    for (came, touches, boom, end) in [(1, 2, 5.0, 7.0), (2, 1, 4.0, 6.0), (5, 1, 4.0, 6.0)] {
        let mut f = testing::fight(&rework(&p, 1, FORM), false);
        let mut sched = Schedule::new(&mut f);
        f.brain.cbclar[0].came[0] = came;
        special(&mut f, &mut sched, Slot::Unlock1, "kcm_end");
        let t0 = num(seen(&f.events, "kcm_start")[0], 1);
        assert_eq!(seen(&f.events, "kcm_touch").len(), touches);
        assert!(on_time(&f, &beats(&f, "kcm_boom", t0), &[boom]));
        assert!(on_time(&f, &beats(&f, "kcm_end", t0), &[end]));
    }
}

#[test]
fn ship_ahoy_slaps_twice_slams_twice_and_throws_the_first_time() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    special(&mut f, &mut sched, Slot::Unlock2, "kcf_end");
    let t0 = num(seen(&f.events, "kcf_start")[0], 1);
    assert!(on_time(&f, &beats(&f, "kcf_slap", t0), &[4.0, 5.0]));
    assert!(on_time(&f, &beats(&f, "kcf_grab", t0), &[6.0]));
    assert!(on_time(&f, &beats(&f, "kcf_slam", t0), &[7.0, 8.0]));
    assert!(on_time(&f, &beats(&f, "kcf_horn", t0), &[10.0]));
    assert!(on_time(&f, &beats(&f, "kcf_fling", t0), &[10.3]));
    assert!(on_time(&f, &beats(&f, "kcf_end", t0), &[12.0]));
    let count = |how: &str| hits(&f.events, how).iter().filter(|e| e.t >= t0).count();
    assert_eq!((count("kraken_slam"), count("rope_slam")), (2, 1));
    assert!(!special_on(&f) && !f.balls[1].held);
    // and at once when it knows its way about
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.brain.cbclar[0].came[1] = 1;
    special(&mut f, &mut sched, Slot::Unlock2, "kcf_end");
    let t0 = num(seen(&f.events, "kcf_start")[0], 1);
    assert!(seen(&f.events, "kcf_slap").is_empty());
    assert!(on_time(&f, &beats(&f, "kcf_grab", t0), &[3.0]));
    assert!(on_time(&f, &beats(&f, "kcf_end", t0), &[9.0]));
}

#[test]
fn bigger_boat_brings_all_the_lights_and_the_ship() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.brain.cbclar[0].steps = 2;
    special(&mut f, &mut sched, Slot::Low, "kcs_end");
    let t0 = num(seen(&f.events, "kcs_start")[0], 1);
    assert_eq!(f.brain.cbclar[0].steps, MOST);
    for (kind, want) in [
        ("kcs_bow", vec![4.0]),
        ("kcs_tink", vec![8.0]),
        ("kcs_pull", vec![9.0]),
        ("kcs_push", vec![10.0, 11.0, 12.0]),
        ("kcs_boop", vec![13.0]),
        ("kcs_anchor", vec![14.0]),
        ("kcs_end", vec![16.0]),
    ] {
        let got = beats(&f, kind, t0);
        assert!(on_time(&f, &got, &want), "{kind} at {got:?}");
    }
    let count = |how: &str| hits(&f.events, how).len();
    assert_eq!((count("tink"), count("stem"), count("anchor")), (1, 3, 1));
    // down the whole ring, into the near ropes
    let at = seen(&f.events, "kcs_anchor")[0];
    let (x, z) = (num(at, 1), num(at, 2));
    assert!((x.max(z) - (f.rules.a - radius(&f, 1))).abs() < 0.05, "{x} {z}");
    assert!(!special_on(&f) && !f.balls[1].held);
}

#[test]
fn only_the_last_hit_of_a_special_ends_the_fight() {
    let p = pair("TARGET DUMMY");
    for (slot, how) in [
        (Slot::Unlock1, "mine"),
        (Slot::Unlock2, "rope_slam"),
        (Slot::Low, "anchor"),
    ] {
        let mut f = testing::fight(&rework(&p, 2, FORM), false);
        let mut sched = Schedule::new(&mut f);
        due_now(&mut f, slot);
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
fn a_shield_does_not_help_in_its_hands() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    due_now(&mut f, Slot::Unlock2);
    until(&mut f, &mut sched, "kcf_grab", 1, 15.0);
    f.balls[1].shield = 60.0;
    until(&mut f, &mut sched, "kcf_end", 1, 10.0);
    assert_eq!(hits(&f.events, "kraken_slam").len(), 2);
}

#[test]
fn nobody_keeps_it_from_acting_and_nobody_jumps() {
    for other in [
        "BASSOON",
        "CONTRABASS",
        "TUBA",
        "CELLO",
        "HORN",
        "TIMPANI",
        "TROMBONE",
        "CONTRA-ALTO CLARINET",
        "VIBRAPHONE",
        "ACOUSTIC",
        NAME,
    ] {
        let p = pair(other);
        for seed in 1..=2 {
            let mut setup = rework(&p, seed, FORM);
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let (beat, tag) = (f.rules.beat, format!("{other}, seed {seed}"));
            let mut big = [(0.0, 0.0); 2];
            let mut low = None;
            let mut since = f.t;
            while f.t < 50.0 && f.balls[0].hp > 0.0 && f.balls[1].hp > 0.0 {
                biggest(&mut f, &mut sched, &mut big);
                let o = &f.balls[1];
                assert!(
                    f.balls.iter().all(|b| b.p[0].is_finite() && b.p[1].is_finite()),
                    "{tag}"
                );
                // the enemy is only ever held by a hand that knows it
                if f.brain.cbclar[0].hand.is_some() {
                    assert!(o.held || gone(&f, 1), "{tag}: a hand with nothing in it at {}", f.t);
                }
                // it is not idle for long
                let idle = f.brain.cbclar[0].shove.is_none() && !super::special(&f, 0);
                if !idle || stopped(&f, 0) || gone(&f, 1) || o.held || o.carried {
                    since = f.t;
                }
                assert!(f.t < since + 6.0 * beat, "{tag}: it has done nothing since {since}");
                // BIGGER BOAT comes as soon as what is under way is over
                if f.balls[0].hp < f.rules.low_hp && low.is_none() {
                    low = Some(f.t);
                }
                if let Some(t0) = low {
                    assert!(f.balls[0].low_done || f.t < t0 + 40.0 * beat, "{tag}: no low special");
                }
            }
            assert!(!seen(&f.events, "kc_bomp").is_empty(), "{tag}");
            // (the tug's own way is 0.12 a step at most: what is more is a collision; the enemy in its hand goes where the hand does)
            assert!(big[0].0 < 0.95, "{tag}: the tug jumped {} at {}", big[0].0, big[0].1);
            assert!(big[1].0 < 0.75, "{tag}: the enemy jumped {} at {}", big[1].0, big[1].1);
        }
    }
}

#[test]
fn no_two_fights_are_alike() {
    let p = pair("TARGET DUMMY");
    let run = |seed: u64| {
        let mut f = testing::fight(&rework(&p, seed, FORM), false);
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "kc_twang", 2, 15.0);
        f.balls[1].hp
    };
    assert_eq!(run(5), run(5));
    assert!((run(5) - run(6)).abs() > 1e-6);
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
            println!(
                "{:4}:{:4.2} {:7.2}s {:10} {}",
                (x / 4.0).floor(),
                x.rem_euclid(4.0),
                e.t,
                e.kind,
                data.join(" ")
            );
        }
    }
    let hp = [f.balls[0].hp, f.balls[1].hp];
    println!(
        "end {:.1}s hp {hp:?} held {:.1}s big {big:?} beat {:.3}",
        f.t, f.brain.cbclar[0].held, f.rules.beat
    );
}

/// `cargo test -p bf-sim --release cbclar::tests::counts -- --ignored --nocapture`: what comes how often, over many fights.
#[test]
#[ignore = "counts over many fights"]
fn counts() {
    let foes = [
        "TRUMPET",
        "VIOLIN",
        "FLUTE",
        "PIANO",
        "TUBA",
        "BASSOON",
        "CONTRABASS",
        "CELLO",
        "HARP",
        "MARIMBA",
        "SOPRILLO SAX",
        "HORN",
        "VOICE",
        "TIMPANI",
        "TROMBONE",
        "ACOUSTIC",
        "CONTRABASSOON",
        NAME,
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
            for e in f
                .events
                .iter()
                .filter(|e| e.kind.starts_with("kc") && e.fields[0] == Value::Int(0))
            {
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
    println!(
        "won {wins}/{fights}, {:.1}s, held {:.0}%",
        secs / fights as f64,
        100.0 * held / secs
    );
}

//! Scripted fights for the OPHICLEIDE's second form: the bar of WHIPLASH and its three endings, the keys, the double, the
//! skin and playing dead, the three specials beat by beat, the board and who ends up where on it, that nothing leaves the
//! ring or jumps, that everybody can be fought, and that the starter Ophicleide is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::once::{HALF, STUNG, THIRD};
use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// Everybody in the rosters but the retired.
fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    all.retain(|f| f.name != "GUITAR" && f.name != "SAX");
    all
}

/// OPHICLEIDE and an opponent.
fn pair(other: &str) -> [FighterCfg; 2] {
    let all = roster();
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(NAME), find(other)]
}

/// A fight under the newest ground rules with the OPHICLEIDE (left) in the form `form`, its opponent in its form `other`.
fn forms(pair: &[FighterCfg; 2], seed: u64, form: i64, other: i64) -> Setup<'_> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            (
                "forms".to_string(),
                Value::List(vec![Value::Int(form), Value::Int(other)]),
            ),
        ]))
        .unwrap();
    setup
}

/// The same against the opponent's newest form.
fn rework(pair: &[FighterCfg; 2], seed: u64, form: i64) -> Setup<'_> {
    forms(pair, seed, form, crate::brain::starter::latest_form(&pair[1].name))
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == kind && e.fields.first() == Some(&Value::Int(0)))
        .collect()
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    seen(events, "hit")
        .into_iter()
        .filter(|e| e.fields.get(5) == Some(&Value::Str(how.to_string())))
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

/// The beat of `t` after `t0`.
fn beat_of(f: &Fight, t: f64, t0: f64) -> f64 {
    (t - t0) / f.rules.beat
}

/// It earns no special by what it does.
fn bare(f: &mut Fight) {
    f.rules.lv_dmg = (1e6, 1e6);
}

/// Makes the special in `slot` due now, and fights on until `ends` has been seen.
fn special(f: &mut Fight, sched: &mut Schedule, slot: Slot, ends: &str) {
    if slot == Slot::Low {
        // (it has played dead before: that would come first)
        f.brain.ophi[0].dead = Dead::Been;
        f.balls[0].hp = 20.0;
    } else {
        f.balls[0].ready[slot.index()] = Some(f.t);
    }
    until(f, sched, ends, 1, 25.0);
}

#[test]
fn only_a_reworked_ophicleide_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let f = testing::fight(setup, false);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false));
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
}

#[test]
fn the_starter_ophicleide_fights_as_it_always_did_and_this_one_claps_no_keys() {
    let p = pair("TRUMPET");
    let run = |form: i64| {
        let mut f = testing::fight(&rework(&p, 3, form), true);
        let mut sched = Schedule::new(&mut f);
        while f.t < 40.0 && f.winner.is_none() {
            sched.step(&mut f);
        }
        let old = f
            .events
            .iter()
            .filter(|e| ["clap", "shed", "coil", "serpent_rise"].contains(&e.kind.as_str()))
            .count();
        let ours = f.events.iter().filter(|e| e.kind.starts_with("op")).count();
        let names: Vec<String> = seen(&f.events, "ability")
            .iter()
            .map(|e| match &e.fields[1] {
                Value::Str(s) => s.clone(),
                _ => String::new(),
            })
            .collect();
        (old, ours, names)
    };
    let (old, ours, names) = run(1);
    assert!(old > 0 && ours == 0 && !names.is_empty());
    let first = ["SHED SKIN", "CONSTRICT", "THE SERPENT"];
    assert!(names.iter().all(|n| first.contains(&n.as_str())), "{names:?}");
    let (old, ours, names) = run(FORM);
    assert!(old == 0 && ours > 0 && !names.is_empty());
    let second = ["FORBIDDEN FRUIT", "SNAKE", "BAD HAIR DAY"];
    assert!(names.iter().all(|n| second.contains(&n.as_str())), "{names:?}");
}

#[test]
fn a_whiplash_is_a_bar_and_every_crack_adds_a_key() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    bare(&mut f);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "op_bar", 1, 10.0);
    let bar = seen(&f.events, "op_bar")[0].clone();
    let t0 = num(&bar, 1);
    assert_eq!(num(&bar, 2), 0.0);
    until(&mut f, &mut sched, "op_crack", 1, 5.0);
    assert!(on_time(&f, &beats(&f, "op_lock", t0), &[1.25]));
    assert!(on_time(&f, &beats(&f, "op_bite", t0), &[2.0]));
    assert!(on_time(&f, &beats(&f, "op_crack", t0), &[3.0]));
    let bite = seen(&f.events, "op_bite")[0];
    assert_eq!((num(bite, 3), num(bite, 5)), (1.0, 4.0), "it reaches a still enemy");
    let crack = seen(&f.events, "op_crack")[0].clone();
    assert_eq!(num(&crack, 7), 5.0, "one key more");
    assert_eq!(f.brain.ophi[0].keys, 5);
    // the ropes slam it on an eighth, when the crack said they would
    let said = num(&crack, 5);
    let on = beat_of(&f, said, t0);
    assert!((on - 3.5).abs() < 1e-6 || (on - 4.0).abs() < 1e-6, "{on}");
    while f.t < said + 0.1 {
        sched.step(&mut f);
    }
    let slam = f.events.iter().find(|e| e.kind == "rope_slam").expect("a slam");
    assert!((slam.t - said).abs() < 0.03, "{} is not {said}", slam.t);
    // the next one is a bar later
    until(&mut f, &mut sched, "op_bar", 2, 5.0);
    let next = num(seen(&f.events, "op_bar")[1], 1);
    assert!((beat_of(&f, next, t0) - 4.0).abs() < 1e-6);
}

#[test]
fn every_crack_that_moves_its_enemy_slams_it_on_an_eighth() {
    let p = pair("TARGET DUMMY");
    let (mut cracks, mut slams) = (0, 0);
    for seed in 1..=12 {
        let mut f = testing::fight(&forms(&p, seed, FORM, 1 + seed as i64 % 6), false);
        f.rules.dmg_scale = 0.05;
        let mut sched = Schedule::new(&mut f);
        while f.t < 20.0 {
            sched.step(&mut f);
        }
        for e in seen(&f.events, "op_crack") {
            let t = num(e, 5);
            // (a double's first half is no flight)
            if t == 0.0 || t > 19.9 || num(e, 6) == 3.0 {
                continue;
            }
            cracks += 1;
            let met = f.events.iter().any(|s| s.kind == "rope_slam" && (s.t - t).abs() < 0.05);
            slams += usize::from(met);
            if !met {
                eprintln!("seed {seed}: none at {t:.2} of the crack at {:.2}, {:?}", e.t, e.fields);
            }
        }
    }
    eprintln!("{slams} slams of {cracks} cracks");
    assert!(cracks > 40 && slams * 10 >= cracks * 9, "{slams} of {cracks}");
}

/// Puts the enemy where the test wants it, at the moment the aim locks.
fn until_beat(f: &mut Fight, sched: &mut Schedule, t0: f64, x: f64) {
    while beat_of(f, f.t, t0) < x {
        sched.step(f);
    }
}

#[test]
fn how_far_the_enemy_is_when_the_aim_locks_decides_the_ending() {
    let p = pair("TARGET DUMMY");
    let run = |far: f64, dodges: bool| {
        let mut f = testing::fight(&rework(&p, 2, FORM), false);
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "op_bar", 1, 10.0);
        let t0 = num(seen(&f.events, "op_bar")[0], 1);
        until_beat(&mut f, &mut sched, t0, 1.2);
        // both on one line through the ring
        f.balls[0].p = [-0.5 * far * S2, -0.5 * far * S2];
        f.balls[1].p = [0.5 * far * S2, 0.5 * far * S2];
        until(&mut f, &mut sched, "op_lock", 1, 1.0);
        if dodges {
            f.balls[1].p = geom::add(f.balls[1].p, [1.2, -1.2]);
        }
        until_beat(&mut f, &mut sched, t0, 3.95);
        f
    };
    let f = run(2.6, false);
    assert_eq!(num(seen(&f.events, "op_lock")[0], 4), 0.0);
    assert_eq!((hits(&f.events, "bite").len(), hits(&f.events, "crack").len()), (1, 1));
    // close: the neck goes round it, and it leaves as a top
    let f = run(1.4, false);
    assert_eq!(num(seen(&f.events, "op_lock")[0], 4), 1.0);
    assert_eq!((hits(&f.events, "bite").len(), hits(&f.events, "rip").len()), (1, 1));
    assert_eq!(num(seen(&f.events, "op_crack")[0], 6), 2.0);
    assert!(f.brain.ophi[0].top.is_some() && f.brain.ophi[0].keys == 5);
    // it has moved: into the ropes with the head, and back
    let f = run(2.6, true);
    assert!(hits(&f.events, "bite").is_empty());
    let miss = seen(&f.events, "op_miss")[0];
    assert_eq!(num(miss, 3), 1.0, "the ropes were near enough");
    assert_eq!(num(seen(&f.events, "op_back")[0], 3), 1.0, "it stood still behind it");
    assert_eq!(hits(&f.events, "back").len(), 1);
    assert_eq!(f.brain.ophi[0].keys, 4, "a miss adds no key");
    // too far: thin air
    let f = run(5.8, false);
    assert_eq!(num(seen(&f.events, "op_lock")[0], 4), 2.0);
    assert_eq!(f.balls[1].hp, f.rules.hp);
}

#[test]
fn a_top_meets_three_ropes_at_most_and_stops_after_two_beats() {
    let p = pair("TARGET DUMMY");
    let mut most = 0;
    for seed in 1..=10 {
        let mut f = testing::fight(&rework(&p, seed, FORM), false);
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "op_bar", 1, 10.0);
        let t0 = num(seen(&f.events, "op_bar")[0], 1);
        until_beat(&mut f, &mut sched, t0, 1.2);
        f.balls[0].p = [-1.0, 0.0];
        f.balls[1].p = [0.4, 0.0];
        until_beat(&mut f, &mut sched, t0, 3.1);
        let mut far = 0.0;
        while f.brain.ophi[0].top.is_some() {
            let p = f.balls[1].p;
            sched.step(&mut f);
            far += dist(p, f.balls[1].p);
        }
        assert!((beat_of(&f, f.t, t0) - 5.0).abs() < 0.05, "it spins for two beats");
        assert!(far > 0.6 * TOP_MOST * 2.0 * f.rules.beat, "{far}");
        most = most.max(seen(&f.events, "op_spin").len());
    }
    assert!((1..=3).contains(&most), "{most}");
}

/// The top's pace, as the design gives it (units a second).
const TOP_MOST: f64 = 4.5;

#[test]
fn from_eight_keys_on_it_cracks_twice_and_not_two_bars_running() {
    let p = pair("TARGET DUMMY");
    let mut doubles = 0;
    for seed in 1..=8 {
        let mut f = testing::fight(&forms(&p, seed, FORM, 3), false);
        f.rules.dmg_scale = 0.02;
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "op_bar", 1, 10.0);
        f.brain.ophi[0].keys = GROWN;
        while f.t < 25.0 {
            sched.step(&mut f);
        }
        let how = |n: f64| -> Vec<f64> {
            seen(&f.events, "op_crack")
                .iter()
                .filter(|e| num(e, 6) == n)
                .map(|e| e.t)
                .collect()
        };
        let (first, second) = (how(3.0), how(4.0));
        assert!(first.len() - second.len() <= 1, "every first half has its second");
        doubles += first.len();
        for (a, b) in first.iter().zip(&second) {
            assert!((b - a - f.rules.beat).abs() < 0.03);
        }
        for w in first.windows(2) {
            assert!(w[1] - w[0] > 7.9 * f.rules.beat, "never two bars running");
        }
        // the bar after it starts a beat in, and still bites on its second
        for b in &second {
            let next = seen(&f.events, "op_bar").into_iter().find(|e| e.t > *b);
            if let Some(e) = next {
                assert!(num(e, 2) >= 1.0 && num(e, 1) <= b + 0.02, "{:?}", e.fields);
                assert_eq!((num(e, 3), num(e, 4)), (num(e, 5), num(e, 6)), "without a slide");
            }
        }
    }
    eprintln!("{doubles} doubles");
    assert!(doubles >= 8, "{doubles}");
}

#[test]
fn it_grows_out_of_its_skin_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "op_bar", 1, 10.0);
    f.damage(1, 0, 3.0, "poke", [0.0, 0.0], 0);
    assert!(f.balls[0].hp < f.rules.hp, "its skin still fits");
    f.brain.ophi[0].keys = GROWN - 1;
    until(&mut f, &mut sched, "op_crack", 1, 5.0);
    assert_eq!(f.brain.ophi[0].skin, Skin::Loose);
    sched.step(&mut f);
    let (hp, me, foe) = (f.balls[0].hp, f.balls[0].p, f.balls[1].p);
    assert!(!f.damage(1, 0, 9.0, "poke", me, 0), "the hit lands on an empty skin");
    sched.step(&mut f);
    assert_eq!(f.balls[0].hp, hp);
    let skin = seen(&f.events, "op_skin");
    assert_eq!(skin.len(), 1);
    assert!(dist(me, [num(skin[0], 1), num(skin[0], 2)]) < 0.1);
    let now = f.balls[0].p;
    assert!(dist(now, foe) > 1.6 && dist(now, me) > 1.0, "it is somewhere else");
    assert!(f.damage(1, 0, 3.0, "poke", now, 0), "once");
    assert_eq!(f.brain.ophi[0].skin, Skin::Shed);
}

#[test]
fn it_plays_dead_once_and_always() {
    let mut dead = 0;
    for other in ["TRUMPET", "TUBA", "CELLO", "HARP", "PIANO", "SNARE DRUM"] {
        let p = pair(other);
        for seed in 1..=3 {
            let mut setup = rework(&p, seed, FORM);
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let mut half = None;
            while f.t < 60.0 && f.balls[0].hp > 0.0 && f.balls[1].hp > 0.0 {
                sched.step(&mut f);
                if half.is_none() && f.balls[0].hp < HALF * f.rules.hp {
                    half = Some(f.t);
                }
            }
            let times = seen(&f.events, "op_dead");
            assert!(times.len() <= 1, "{other}, seed {seed}: once");
            dead += times.len();
            // a special under way goes first, and the bar after it; nothing else does
            let long = half.is_some_and(|t| f.t > t + 26.0 * f.rules.beat);
            assert!(!long || times.len() == 1, "{other}, seed {seed}: always");
        }
    }
    assert!(dead >= 17, "{dead} of 18");
    // two beats of it, on a bar's first, and it does nothing else
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    bare(&mut f);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "op_bar", 1, 10.0);
    let t0 = num(seen(&f.events, "op_bar")[0], 1);
    f.balls[0].hp -= STUNG;
    until(&mut f, &mut sched, "op_dead", 1, 10.0);
    let e = seen(&f.events, "op_dead")[0].clone();
    let on = [1, 2, 3].map(|i| beat_of(&f, num(&e, i), t0));
    assert!((on[0] - 4.0).abs() < 1e-6 && (on[1] - 5.5).abs() < 1e-6 && (on[2] - 6.0).abs() < 1e-6);
    until(&mut f, &mut sched, "op_bar", 2, 10.0);
    assert!((beat_of(&f, num(seen(&f.events, "op_bar")[1], 1), t0) - 8.0).abs() < 1e-6);
    // and one that wins without a scratch does it when the enemy has little left
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "op_bar", 1, 10.0);
    f.balls[1].hp = 0.9 * THIRD * f.rules.hp;
    f.balls[0].hp -= 0.5;
    sched.step(&mut f);
    assert_eq!(f.brain.ophi[0].dead, Dead::Due);
}

fn all_done(f: &Fight) -> bool {
    let s = &f.brain.ophi[0];
    s.special.is_none() && s.hand.is_none() && s.stand.is_none() && !s.away && (!f.balls[1].held || moving(f, 1))
}

#[test]
fn the_apple_has_three_ways_and_the_bolt_always_falls() {
    let p = pair("TARGET DUMMY");
    // it bites
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    special(&mut f, &mut sched, Slot::Unlock1, "opa_end");
    let t0 = num(seen(&f.events, "opa_start")[0], 1);
    assert_eq!(num(seen(&f.events, "opa_start")[0], 2), 1.0);
    assert!(on_time(&f, &beats(&f, "opa_crime", t0), &[3.0]));
    assert_eq!(num(seen(&f.events, "opa_crime")[0], 1), 1.0);
    assert!(on_time(&f, &beats(&f, "opa_point", t0), &[6.0]));
    assert!(on_time(&f, &beats(&f, "opa_bolt", t0), &[8.0]));
    assert!(on_time(&f, &beats(&f, "opa_end", t0), &[10.0]));
    assert_eq!(hits(&f.events, "bolt").len(), 1);
    assert!(all_done(&f));
    // the second time the snake does
    f.balls[1].hp = f.rules.hp;
    special(&mut f, &mut sched, Slot::Unlock1, "opa_end");
    while seen(&f.events, "opa_end").len() < 2 {
        sched.step(&mut f);
        assert!(f.t < 60.0);
    }
    let t1 = num(seen(&f.events, "opa_start")[1], 1);
    assert_eq!(num(seen(&f.events, "opa_start")[1], 2), 2.0);
    assert!(on_time(&f, &beats(&f, "opa_crime", t1), &[1.5]));
    assert_eq!(num(seen(&f.events, "opa_crime")[1], 1), 2.0);
    assert!(on_time(&f, &beats(&f, "opa_bolt", t1), &[5.0]));
    assert!(on_time(&f, &beats(&f, "opa_end", t1), &[6.0]));
    assert_eq!(hits(&f.events, "bolt").len(), 2);
    // one that does not come gets it thrown at it
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    special(&mut f, &mut sched, Slot::Unlock1, "opa_start");
    let t0 = num(seen(&f.events, "opa_start")[0], 1);
    until_beat(&mut f, &mut sched, t0, 2.9);
    f.balls[1].p = [-f.balls[1].p[0], -f.balls[1].p[1]];
    until(&mut f, &mut sched, "opa_end", 1, 10.0);
    let crime = seen(&f.events, "opa_crime")[0];
    assert_eq!(num(crime, 1), 3.0);
    assert!((beat_of(&f, num(crime, 4), t0) - 3.5).abs() < 1e-6);
    assert_eq!(hits(&f.events, "bolt").len(), 1, "it gets the blame all the same");
}

#[test]
fn a_route_is_a_path_over_every_square_and_ends_in_one() {
    for i in 0..board::ROUTES.len() {
        for mirror in [false, true] {
            let r = board::squares(i, mirror);
            assert_eq!(r.len(), 25);
            assert_eq!(r[0], [0, 0]);
            for a in 0..5 {
                for b in 0..5 {
                    assert_eq!(r.iter().filter(|&&q| q == [a, b]).count(), 1, "route {i}: {a}{b}");
                }
            }
            for w in r.windows(2) {
                assert_eq!(
                    w[0][0].abs_diff(w[1][0]) + w[0][1].abs_diff(w[1][1]),
                    1,
                    "route {i}: {w:?}"
                );
            }
        }
    }
    assert!(board::FILLS.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn on_the_board_every_enemy_ends_in_the_last_square() {
    let (mut all, mut there, mut shoves) = (0, 0, 0);
    // every behaviour of the dummy, and those that hop, walk, fly, charge, crawl and roll
    let mut list: Vec<(String, i64)> = (1..=6).map(|n| ("TARGET DUMMY".to_string(), n)).collect();
    for name in [
        "BASSOON",
        "CONTRABASS",
        "SOUSAPHONE",
        "BAGPIPES",
        "TIMPANI",
        "HARP",
        "CELLO",
        "BASS DRUM",
        "TROMBONE",
        "UKULELE",
        "FLUTE",
        "CONTRABASSOON",
    ] {
        list.push((name.to_string(), crate::brain::starter::latest_form(name)));
    }
    let mut late = BTreeMap::<String, usize>::new();
    for (name, form) in &list {
        let p = pair(name);
        for seed in 1..=6 {
            let mut f = testing::fight(&forms(&p, seed, FORM, *form), false);
            f.rules.dmg_scale = 0.05;
            let mut sched = Schedule::new(&mut f);
            until(&mut f, &mut sched, "op_bar", 1 + seed as usize % 3, 20.0);
            special(&mut f, &mut sched, Slot::Unlock2, "opb_end");
            let t0 = num(seen(&f.events, "opb_start")[0], 1);
            let steps = beats(&f, "opb_step", t0);
            assert!(on_time(&f, &steps, &board::FILLS), "{name}: {steps:?}");
            assert!(on_time(&f, &beats(&f, "opb_look", t0), &[9.5]));
            all += 1;
            shoves += seen(&f.events, "opb_shove").len();
            let look = seen(&f.events, "opb_look")[0];
            if num(look, 4) == 1.0 {
                there += 1;
                assert_eq!(num(seen(&f.events, "opb_bite")[0], 1), 1.0, "{name}, seed {seed}");
                assert!(on_time(&f, &beats(&f, "opb_pop", t0), &[13.0]));
                assert_eq!(hits(&f.events, "pop").len(), 1);
                assert_eq!(f.brain.ophi[0].keys, MOST);
            } else {
                *late.entry(name.clone()).or_default() += 1;
            }
            assert!(all_done(&f), "{name}, seed {seed}");
        }
    }
    eprintln!("{there} of {all} in the last square, {shoves} shoves; not: {late:?}");
    assert!(there * 20 >= all * 19, "{there} of {all}: {late:?}");
}

#[test]
fn the_filled_squares_are_walls() {
    let p = pair("TARGET DUMMY");
    for (seed, form) in [(1, 2), (2, 3), (3, 4), (4, 6)] {
        let mut f = testing::fight(&forms(&p, seed, FORM, form), false);
        f.rules.dmg_scale = 0.05;
        let mut sched = Schedule::new(&mut f);
        special(&mut f, &mut sched, Slot::Unlock2, "opb_start");
        let start = seen(&f.events, "opb_start")[0].clone();
        let Value::Str(text) = start.fields[4].clone() else {
            panic!("no route")
        };
        let digit = |i: usize| f64::from(text.as_bytes()[i] - b'0');
        let mut inside = 0;
        while seen(&f.events, "opb_look").is_empty() {
            sched.step(&mut f);
            let full = seen(&f.events, "opb_step").len();
            let q = f.balls[1].p;
            let s = f.rules.a / 2.5;
            let deep = (0..full).any(|i| {
                let m = [
                    num(&start, 2) * (2.0 - digit(2 * i)) * s,
                    num(&start, 3) * (2.0 - digit(2 * i + 1)) * s,
                ];
                (q[0] - m[0]).abs() < 0.5 * s && (q[1] - m[1]).abs() < 0.5 * s
            });
            inside += usize::from(deep);
        }
        assert!(inside <= 14, "{inside} steps inside a wall (a shove is all it may be)");
    }
}

#[test]
fn an_enemy_that_hurts_it_enough_makes_it_bite_itself() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "op_crack", 1, 10.0);
    special(&mut f, &mut sched, Slot::Unlock2, "opb_look");
    // a hundred and fifty, as we show it
    f.balls[0].hp -= 15.0;
    until(&mut f, &mut sched, "opb_bite", 1, 5.0);
    let bite = seen(&f.events, "opb_bite")[0].clone();
    assert_eq!(num(&bite, 1), 0.0);
    until(&mut f, &mut sched, "opb_end", 1, 5.0);
    assert!(seen(&f.events, "opb_pop").is_empty() && hits(&f.events, "gulp").is_empty());
    assert_eq!(f.brain.ophi[0].keys, FEWEST);
    assert!(f.balls[0].hp > 0.0 && all_done(&f));
}

#[test]
fn medusa_keeps_her_beats() {
    let p = pair("TARGET DUMMY");
    for (seed, form) in [(2, 1), (3, 2), (4, 3), (5, 4)] {
        let mut f = testing::fight(&forms(&p, seed, FORM, form), false);
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "op_bar", 1, 10.0);
        f.brain.ophi[0].dead = Dead::Been;
        f.balls[0].hp = 20.0;
        until(&mut f, &mut sched, "opc_start", 1, 10.0);
        let t0 = num(seen(&f.events, "opc_start")[0], 1);
        until_beat(&mut f, &mut sched, t0, 5.0);
        let hp = f.balls[0].hp;
        assert!(
            !f.damage(1, 0, 50.0, "poke", [0.0, 0.0], 0),
            "nobody can reach the jewel"
        );
        assert_eq!(f.balls[0].hp, hp);
        until(&mut f, &mut sched, "opc_end", 1, 20.0);
        let stone = beats(&f, "opc_stone", t0);
        assert_eq!(stone.len(), 2);
        assert!(
            (6.5..=8.05).contains(&stone[0]) && (7.98..=8.6).contains(&stone[1]),
            "{stone:?}"
        );
        assert!(on_time(&f, &beats(&f, "opc_hair", t0), &[8.0, 8.5, 9.0, 9.5, 10.0]));
        assert!(on_time(&f, &beats(&f, "opc_ours", t0), &[11.0]));
        assert!(on_time(&f, &beats(&f, "opc_glance", t0), &[11.5]));
        assert!(on_time(&f, &beats(&f, "opc_hop", t0), &[13.0]));
        assert!(on_time(&f, &beats(&f, "opc_end", t0), &[14.0]));
        assert_eq!(
            (hits(&f.events, "stone").len(), hits(&f.events, "gorgon").len()),
            (1, 1)
        );
        assert!(hits(&f.events, "hair").len() >= 3);
        assert!(all_done(&f));
    }
}

#[test]
fn only_the_last_hit_of_a_move_ends_the_fight() {
    let p = pair("TARGET DUMMY");
    for (slot, how) in [(Slot::Unlock1, "bolt"), (Slot::Unlock2, "pop"), (Slot::Low, "gorgon")] {
        let mut f = testing::fight(&rework(&p, 2, FORM), false);
        let mut sched = Schedule::new(&mut f);
        f.brain.ophi[0].dead = Dead::Been;
        // (no other one comes on the way)
        bare(&mut f);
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
    // and a bite leaves the crack its work
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    f.balls[1].hp = 1.0;
    while f.winner.is_none() && f.balls[1].hp > 0.0 {
        sched.step(&mut f);
        assert!(f.t < 30.0);
    }
    let last = f.events.iter().rev().find(|e| e.kind == "hit").expect("a hit");
    assert_eq!(last.fields[5], Value::Str("crack".to_string()));
}

#[test]
fn a_shield_costs_it_its_crack_but_does_not_help_in_a_special() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, FORM), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "op_lock", 1, 10.0);
    f.balls[1].shield = 60.0;
    until(&mut f, &mut sched, "op_bite", 1, 5.0);
    assert_eq!(num(seen(&f.events, "op_bite")[0], 3), 0.0);
    until(&mut f, &mut sched, "op_bar", 2, 5.0);
    assert!(seen(&f.events, "op_crack").is_empty() && f.brain.ophi[0].keys == FEWEST);
    special(&mut f, &mut sched, Slot::Unlock2, "opb_end");
    assert_eq!((hits(&f.events, "gulp").len(), hits(&f.events, "pop").len()), (1, 1));
}

/// Those that put its ball somewhere else themselves, in one step: a SYNTH's cable plugs it in, a CIMBASSO's bell and the
/// hands of a BASS OBOE's clock sweep it along.
const CARRIERS: [&str; 3] = ["SYNTH", "CIMBASSO", "BASS OBOE"];

/// What a fight has to say.
#[derive(Default, Debug)]
struct Tale {
    seconds: f64,
    won: Option<bool>,
    held: f64,
    count: BTreeMap<String, usize>,
    wrong: Vec<String>,
}

/// Fights to the end at the damage scale `scale`, and notes what is wrong with the ring, the hands and the jumps.
fn fought(p: &[FighterCfg; 2], seed: u64, scale: f64) -> Tale {
    let mut setup = rework(p, seed, FORM);
    setup.rules.dmg_scale = scale;
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    let tag = format!("{}, seed {seed}", p[1].name);
    let mut since = f.t;
    let mut tale = Tale::default();
    while f.t < 58.0 && f.balls[0].hp > 0.0 && f.balls[1].hp > 0.0 {
        let (was, n) = (f.balls[0].p, f.events.len());
        let seized = stopped(&f, 0);
        sched.step(&mut f);
        assert!(
            f.balls.iter().all(|b| b.p[0].is_finite() && b.p[1].is_finite()),
            "{tag}: a place that is none"
        );
        let me = f.balls[0].p;
        // (a skin; an enemy that has dropped on it, whose clash presses them apart; a EUPHONIUM that changes places)
        let odd = ["op_skin", "clash", "switch"];
        let lifted = f.events[n..].iter().any(|e| odd.contains(&e.kind.as_str()))
            || f.brain.ophi[0].away
            || seized
            || stopped(&f, 0)
            || super::rewinding(&f, 0);
        if !lifted && !CARRIERS.contains(&p[1].name.as_str()) && dist(was, me) >= 0.5 {
            let with: Vec<&str> = f.events[n..].iter().map(|e| e.kind.as_str()).collect();
            tale.wrong.push(format!(
                "{tag}: a jump of {:.2} at {:.2}: {with:?}, {}, {:?}",
                dist(was, me),
                f.t,
                mode(&f, 0),
                f.brain.ophi[0].whip
            ));
        }
        let lim = f.rules.a - 0.3;
        if !lifted && (me[0].abs() > lim || me[1].abs() > lim) {
            tale.wrong.push(format!("{tag}: out of the ring at {:.2}", f.t));
        }
        if f.brain.ophi[0].hand.is_some() && !(f.balls[1].held || gone(&f, 1)) {
            tale.wrong
                .push(format!("{tag}: jaws with nothing in them at {:.2}", f.t));
        }
        // it is not idle for long
        let s = &f.brain.ophi[0];
        if s.whip.is_some() || s.special.is_some() || matches!(s.dead, Dead::Since(_)) || stopped(&f, 0) {
            since = f.t;
        }
        let long = if on(&f, 1) { 24.0 } else { 9.0 };
        if f.t > since + long * f.rules.beat {
            tale.wrong.push(format!("{tag}: it has done nothing since {since:.2}"));
            since = f.t;
        }
    }
    tale.seconds = f.t;
    tale.won = (f.balls[0].hp <= 0.0 || f.balls[1].hp <= 0.0).then(|| f.balls[1].hp <= 0.0);
    tale.held = f.brain.ophi[0].held / (f.t - f.rules.t_fight);
    let mut add = |what: &str, n: usize| *tale.count.entry(what.to_string()).or_default() += n;
    for e in f.events.iter().filter(|e| e.fields.first() == Some(&Value::Int(0))) {
        match e.kind.as_str() {
            "op_bite" => add(
                match (num(e, 3) as i64, num(e, 4) as i64) {
                    (1, 0) => "bars far",
                    (1, _) => "bars close",
                    (_, 2) => "bars too far",
                    _ => "bars missed",
                },
                1,
            ),
            "op_crack" => add(["whip", "over", "top", "double", ""][num(e, 6) as usize], 1),
            "op_back" => add(if num(e, 3) == 1.0 { "back hit" } else { "back missed" }, 1),
            "opb_bite" => add(if num(e, 1) == 1.0 { "fork enemy" } else { "fork itself" }, 1),
            "opb_end" | "opa_end" | "opc_end" | "op_dead" | "op_skin" | "op_stop" | "op_spin" => add(&e.kind, 1),
            "opa_crime" => add(["", "apple bit", "apple own", "apple thrown"][num(e, 1) as usize], 1),
            _ => {}
        }
    }
    tale
}

#[test]
fn everybody_can_be_fought_and_nearly_every_fight_has_a_knockout() {
    let seeds: u64 = std::env::var("OPHI_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let names: Vec<String> = roster()
        .into_iter()
        .map(|f| f.name)
        .filter(|n| !n.starts_with("TARGET"))
        .collect();
    let only = std::env::var("OPHI_ONLY").ok();
    let (mut fights, mut kos, mut wins, mut secs, mut held) = (0, 0, 0, 0.0, 0.0_f64);
    let mut most = 0.0_f64;
    let mut count = BTreeMap::<String, usize>::new();
    let mut wrong = Vec::new();
    for name in names.iter().filter(|n| only.as_ref().is_none_or(|o| o == *n)) {
        let p = pair(name);
        let mut theirs = BTreeMap::<String, usize>::new();
        let (mut w, mut h) = (0, 0.0);
        for seed in 1..=seeds {
            let tale = fought(&p, seed, 0.45);
            fights += 1;
            kos += usize::from(tale.won.is_some());
            w += usize::from(tale.won == Some(true));
            secs += tale.seconds;
            h += tale.held;
            wrong.extend(tale.wrong);
            for (what, n) in tale.count {
                *count.entry(what.clone()).or_default() += n;
                *theirs.entry(what).or_default() += n;
            }
        }
        wins += w;
        held += h;
        most = most.max(h / seeds as f64);
        if seeds > 1 {
            eprintln!("{name}: won {w} of {seeds}, held {:.2}; {theirs:?}", h / seeds as f64);
        }
    }
    let n = f64::from(fights.max(1));
    eprintln!(
        "{fights} fights, {kos} knockouts, {wins} won, {:.1} s, enemy held {:.3} (at most {most:.3}); {count:?}",
        secs / n,
        held / n
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(kos as f64 >= 0.9 * n, "{kos} knockouts in {fights} fights");
}

#[test]
fn two_of_them_fight_each_other_to_the_end() {
    let p = pair(NAME);
    for seed in 1..=4 {
        let tale = fought(&p, seed, 0.45);
        assert!(tale.wrong.is_empty(), "{:?}", tale.wrong);
        assert!(tale.won.is_some(), "seed {seed}: no knockout");
        assert!(tale.count.keys().any(|k| k.starts_with("bars")), "seed {seed}");
    }
}

#[test]
fn no_two_fights_are_alike() {
    let p = pair("TARGET DUMMY");
    let run = |seed: u64| {
        let mut f = testing::fight(&rework(&p, seed, FORM), false);
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "op_crack", 2, 25.0);
        f.balls[1].hp
    };
    assert_eq!(run(5), run(5));
    assert!((run(5) - run(6)).abs() > 1e-6);
}

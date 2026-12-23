//! Scripted fights for the Ukulele's second form, the jumping flea: the tune on the beats, the three ways of scratching,
//! the strummed bar, the heavy hit that ends a ride, the stick, the cannon, the nose, that nothing it begins is left
//! half done, and that the starter Ukulele is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// UKULELE and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(
        parse_roster(include_str!("../../../../bf-content/data/roster_dev.json")).expect("the dev roster loads"),
    );
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(NAME), find(other)]
}

/// A rework fight with the UKULELE (left) in the form `form`, the enemy in its newest; every hit counts `dmg` times.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64, dmg: f64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let other = crate::brain::starter::latest_form(&pair[1].name);
    let forms = Value::List(vec![Value::Int(form), Value::Int(other)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .unwrap();
    setup.rules.dmg_scale = dmg;
    setup
}

/// The whole fight, both sides at work, for `secs` or until somebody is out.
fn go(f: &mut Fight, sched: &mut Schedule, secs: f64) {
    let until = f.t + secs;
    while f.t < until && f.balls.iter().all(|b| b.hp > 0.0) {
        sched.step(f);
    }
}

/// Against a dummy that takes everything and gives nothing, for `secs`.
fn alone(p: &[FighterCfg; 2], seed: u64, secs: f64, first: impl Fn(&mut Fight)) -> Fight<'_> {
    let mut f = testing::fight(&rework(p, seed, FORM, 0.1), false);
    let mut sched = Schedule::new(&mut f);
    first(&mut f);
    go(&mut f, &mut sched, secs);
    f
}

fn of_kind<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.first() == Some(&Value::Int(0)))
        .filter(|e| e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
}

fn num(e: &Event, i: usize) -> f64 {
    match &e.fields[i] {
        Value::Float(x) => *x,
        Value::Int(i) => *i as f64,
        other => panic!("{other:?} is not a number"),
    }
}

#[test]
fn only_a_reworked_ukulele_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM, 1.0)), (true, false));
    assert_eq!(ready(&rework(&p, 1, 1, 1.0)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
}

#[test]
fn the_starter_ukulele_keeps_its_waves() {
    let p = pair("TRUMPET");
    let run = |form| {
        let mut f = testing::fight(&rework(&p, 3, form, 0.45), false);
        let mut sched = Schedule::new(&mut f);
        go(&mut f, &mut sched, 15.0);
        f.events
    };
    let old = run(1);
    assert!(!of_kind(&old, "surf").is_empty());
    assert!(old.iter().all(|e| !e.kind.starts_with("uk")));
    let new = run(FORM);
    assert!(of_kind(&new, "surf").is_empty());
    assert!(!of_kind(&new, "uk_bite").is_empty());
}

/// MY, DOG, HAS, FLEAS: it leaps on a bar's first beat and lands on the second, the leg is up on the third, the paw lands on
/// the fourth; and the enemy is thrown into the ropes by it.
#[test]
fn the_tune_is_a_note_a_beat() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 20.0, |_| {});
    let beat = f.rules.beat;
    let bites = of_kind(&f.events, "uk_bite");
    assert!(bites.len() >= 4, "{} bites", bites.len());
    let zero = f.brain.ukulele[0].zero.expect("the fight has begun");
    let mut whole = 0;
    for b in &bites {
        if num(b, 5) != 0.0 {
            continue; // the free hop after a miss: half a kick, a beat late
        }
        let at = (b.t - zero) / beat;
        assert!((at.rem_euclid(4.0) - 1.0).abs() < 0.05, "a bite on beat {at}");
        let paw = num(b, 6);
        assert!((paw - b.t - 2.0 * beat).abs() < 0.03, "{paw} {}", b.t);
        if paw < f.t - 0.1 {
            let kick = of_kind(&f.events, "uk_kick")
                .into_iter()
                .find(|k| (k.t - paw).abs() < 0.03);
            let kick = kick.expect("a bite ends in a kick");
            assert_eq!(kick.fields[5], b.fields[4], "with the legs it said");
            whole += 1;
        }
    }
    assert!(whole >= 3);
    // the last kick of each is a flight into the ropes
    let lim = f.rules.a - f.rules.r;
    let slams = of_kind(&f.events, "uk_slam");
    assert!(!slams.is_empty() && !hits(&f.events, "rope_slam").is_empty());
    for s in slams {
        let far = num(s, 1).abs().max(num(s, 2).abs());
        assert!(
            (far - lim).abs() < 1e-6,
            "it slams {far} from the middle, the ropes are at {lim}"
        );
    }
}

/// One leg, two legs, on its back, and from the beginning; after the first kick and after every third it strums.
#[test]
fn it_scratches_in_three_ways_and_then_there_is_a_strummed_bar() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 2, 26.0, |_| {});
    let last = |e: &&&Event| num(e, 5) != 1.0 || num(e, 6) == 1.0;
    let kicks = of_kind(&f.events, "uk_kick");
    let ways: Vec<i64> = kicks.iter().filter(last).map(|k| num(k, 5) as i64).collect();
    assert!(ways.len() >= 6, "{ways:?}");
    for (i, w) in ways.iter().enumerate() {
        assert_eq!(*w, i as i64 % 3, "{ways:?}");
    }
    let perches = of_kind(&f.events, "uk_perch");
    assert!(perches.len() >= 2);
    let after: Vec<usize> = perches
        .iter()
        .map(|q| kicks.iter().filter(last).filter(|k| k.t < q.t).count())
        .collect();
    assert_eq!(
        &after[..2],
        &[1, 3],
        "it strums after the first kick and after the third"
    );
    assert!(of_kind(&f.events, "uk_strum").len() >= 8);
    // every down stroke thumps the enemy's leg on the floor
    assert!(!hits(&f.events, "thump").is_empty());
}

/// A heavy hit throws it off the enemy's back, and there is no kick then; a light one does not.
#[test]
fn one_heavy_hit_ends_the_ride() {
    let p = pair("TARGET DUMMY");
    let ride = |dmg: f64| {
        let mut f = testing::fight(&rework(&p, 1, FORM, 1.0), false);
        let mut sched = Schedule::new(&mut f);
        while of_kind(&f.events, "uk_bite").is_empty() {
            sched.step(&mut f);
        }
        let at = f.balls[0].p;
        f.damage(1, 0, dmg, "test", at, 0);
        let beat = f.rules.beat;
        go(&mut f, &mut sched, 1.9 * beat);
        let kicked = of_kind(&f.events, "uk_kick").len();
        (of_kind(&f.events, "uk_off").len(), kicked)
    };
    assert_eq!(ride(HEAVY + 1.0), (1, 0));
    assert_eq!(ride(HEAVY - 3.0).0, 0);
}

/// The stick is not thrown twice, and the enemy runs into the ropes and into the post for it; then it is thrown.
#[test]
fn fetch_is_two_lies_and_a_stick() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 18.0, |f| f.balls[0].ready[0] = Some(0.0));
    let e = &f.events;
    let beat = f.rules.beat;
    let t0 = of_kind(e, "ukf_start")[0].t;
    let at = |kind: &str| -> Vec<f64> { of_kind(e, kind).iter().map(|x| (x.t - t0) / beat).collect() };
    let near = |got: &[f64], want: &[f64]| {
        assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
        assert!(
            got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.06),
            "{got:?} {want:?}"
        );
    };
    near(&at("ukf_fake"), &[fetch::SWING, fetch::TWITCH]);
    near(&at("ukf_crash"), &[fetch::ROPES, fetch::POST]);
    near(&at("ukf_throw"), &fetch::THROW[..1]);
    near(&at("ukf_bonk"), &fetch::BONK[..1]);
    assert_eq!(at("ukf_end").len(), 1);
    assert_eq!(hits(e, "fetch").len(), 2, "the ropes and the post");
    assert_eq!(hits(e, "stick").len(), 1, "and one stick");
    // the post it runs into is a corner's
    let post = of_kind(e, "ukf_crash")[1];
    let lim = f.rules.a - f.rules.r;
    assert!((num(post, 2).abs() - lim).abs() < 1e-6 && (num(post, 3).abs() - lim).abs() < 1e-6);
}

/// The flea out of the cannon does one point of a thousand; the enemy out of the cannon goes into the ropes.
#[test]
fn the_circus_does_one_damage_and_then_a_great_deal() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM, 1.0), false);
    let mut sched = Schedule::new(&mut f);
    f.balls[0].ready[1] = Some(0.0);
    let beat = f.rules.beat;
    go(&mut f, &mut sched, 30.0 * beat);
    let e = &f.events;
    let small = hits(e, "speck");
    assert_eq!(small.len(), 1);
    assert!(
        (num(small[0], 2) - 0.1).abs() < 1e-9,
        "one of a thousand, whatever the handicap: {}",
        num(small[0], 2)
    );
    let shot = hits(e, "cannon");
    assert!(!shot.is_empty());
    assert!(num(shot[0], 2) > 60.0 * num(small[0], 2));
    let order = [
        "ukc_start",
        "ukc_boom",
        "ukc_land",
        "ukc_rise",
        "ukc_lens",
        "ukc_hup",
        "ukc_toss",
        "ukc_in",
        "ukc_fire",
        "ukc_slam",
        "ukc_end",
    ];
    let times: Vec<f64> = order
        .iter()
        .map(|k| of_kind(e, k).first().unwrap_or_else(|| panic!("no {k}")).t)
        .collect();
    assert!(times.windows(2).all(|w| w[0] <= w[1]), "{times:?}");
}

/// Four bars, the sneeze on the first beat of the last; and once in a fight.
#[test]
fn the_dog_sneezes_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM, 0.1), false);
    let mut sched = Schedule::new(&mut f);
    f.balls[0].hp = f.rules.low_hp - 1.0;
    let beat = f.rules.beat;
    go(&mut f, &mut sched, 30.0 * beat);
    let e = &f.events;
    let t0 = of_kind(e, "ukb_start")[0].t;
    let at = |kind: &str| (of_kind(e, kind)[0].t - t0) / beat;
    assert!((at("ukb_nose") - sneeze::NOSE).abs() < 0.06);
    assert!((at("ukb_choo") - sneeze::CHOO).abs() < 0.06);
    assert!((at("ukb_end") - sneeze::END).abs() < 0.06);
    let blown: Vec<_> = hits(e, "sneeze").into_iter().filter(|h| num(h, 6) == 1.0).collect();
    assert_eq!(blown.len(), 1);
    go(&mut f, &mut sched, 20.0 * beat);
    assert_eq!(of_kind(&f.events, "ukb_start").len(), 1, "the dog is asleep again");
}

/// Whatever the enemy is (one that holds, one that hops, one that never stops hitting): every special it begins it also ends,
/// in its time, and nobody is left carried, or outside the ropes.
#[test]
fn nothing_is_left_half_done() {
    for (n, foe) in ["CELLO", "TUBA", "BASSOON", "ELECTRIC", "TROMBONE"]
        .into_iter()
        .enumerate()
    {
        let p = pair(foe);
        let mut f = testing::fight(&rework(&p, 5 + n as u64, FORM, 0.3), false);
        let mut sched = Schedule::new(&mut f);
        go(&mut f, &mut sched, 75.0);
        let beat = f.rules.beat;
        let mut begun = 0;
        for (start, end, beats) in [
            ("ukf_start", "ukf_end", 9.5),
            ("ukc_start", "ukc_end", 13.5),
            ("ukb_start", "ukb_end", 16.5),
        ] {
            for s in of_kind(&f.events, start) {
                begun += 1;
                let over = f.events.iter().find(|e| e.kind == end && e.t >= s.t).map(|e| e.t);
                let late = over.unwrap_or(f.t) - s.t;
                assert!(
                    late <= beats * beat,
                    "{foe}: {start} at {:.2} took {:.1} beats",
                    s.t,
                    late / beat
                );
            }
        }
        assert!(begun > 0, "{foe}: no special in the whole fight");
        let lim = f.rules.a - f.rules.r + 1e-6;
        assert!(
            f.balls.iter().all(|b| b.p[0].abs() <= lim && b.p[1].abs() <= lim),
            "{foe}"
        );
    }
}

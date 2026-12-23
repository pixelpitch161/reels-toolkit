//! Scripted fights for the Ukulele's second form, which surfs everything: a wave a bar in sets of three, what each does, the
//! heavy hit that throws it off its board, the wave that comes without it, the palm tree, the lava, the ring as a surfboard,
//! that nothing it begins is left half done, and that the starter Ukulele is left alone.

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
    assert!(!of_kind(&new, "uk_blow").is_empty());
}

/// A wave a bar, sent on its first beat and there on the second: a small one, a middle one, a big one, and from the beginning.
#[test]
fn a_wave_a_bar_in_sets_of_three() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 24.0, |_| {});
    let beat = f.rules.beat;
    let zero = f.brain.ukulele[0].zero.expect("the fight has begun");
    let waves = of_kind(&f.events, "uk_wave");
    assert!(waves.len() >= 10, "{} waves", waves.len());
    for (i, w) in waves.iter().enumerate() {
        assert_eq!(num(w, 1) as usize, i % 3, "wave {i}");
        let at = ((num(w, 3) - zero) / beat).rem_euclid(4.0);
        assert!((at - 1.0).abs() < 0.02, "wave {i} is there on beat {at}");
    }
    // the blow falls when the shape of the water says so
    for b in of_kind(&f.events, "uk_blow") {
        let w = waves.iter().rev().find(|w| w.t < b.t).expect("a blow has a wave");
        let want = num(w, 3) + Kind::of(num(w, 1) as i64).blow() * beat;
        assert!((b.t - want).abs() < 0.03, "{} {want}", b.t);
    }
    // each its own hit, the larger the harder; and the big one ends in the ropes
    let mean = |how: &str| {
        let all = hits(&f.events, how);
        assert!(!all.is_empty(), "no {how}");
        all.iter().map(|h| num(h, 2)).sum::<f64>() / all.len() as f64
    };
    assert!(mean("axe") < mean("falls") && mean("nose") < mean("falls"));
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

/// While a wave has it, the ball is where the picture draws its board: the brain and the picture share the water's shape.
#[test]
fn it_is_where_the_wave_has_it() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM, 0.1), false);
    let mut sched = Schedule::new(&mut f);
    let mut seen = 0;
    while f.t < 16.0 {
        sched.step(&mut f);
        let Some(r) = f.brain.ukulele[0].ride else { continue };
        let b = r.w.b(f.t);
        if (0.0..r.w.kind.over() - 0.05).contains(&b) {
            let at = r.w.rider(f.t);
            // (a step's difference: the fight moves before the brain does)
            let far = geom::norm(geom::sub(f.balls[0].p, at.p));
            assert!(far < 0.12, "{far} off its board, beat {b} of {:?}", r.w.kind);
            seen += 1;
        }
    }
    assert!(seen > 500, "{seen}");
}

/// One heavy hit on a wave throws it off its board, and the board comes down on a beat; it stays on for three waves then,
/// whatever hits it. A light hit does nothing of the kind.
#[test]
fn a_heavy_hit_is_a_wipeout() {
    let p = pair("TARGET DUMMY");
    let wipes = |dmg: f64, times: usize| {
        let mut f = testing::fight(&rework(&p, 1, FORM, 1.0), false);
        let mut sched = Schedule::new(&mut f);
        for n in 1..=times {
            while of_kind(&f.events, "uk_wave").len() < n {
                sched.step(&mut f);
            }
            let beat = f.rules.beat;
            go(&mut f, &mut sched, 0.6 * beat);
            f.balls[0].hp = 100.0;
            f.balls[1].hp = 100.0;
            let at = f.balls[0].p;
            f.damage(1, 0, dmg, "test", at, 0);
            sched.step(&mut f);
        }
        let beat = f.rules.beat;
        go(&mut f, &mut sched, 4.0 * beat);
        let zero = f.brain.ukulele[0].zero.expect("the fight has begun");
        for d in of_kind(&f.events, "uk_wipe") {
            let on = ((num(d, 3) - zero) / beat).rem_euclid(1.0);
            assert!(!(0.02..=0.98).contains(&on), "the board lands {on} after a beat");
        }
        of_kind(&f.events, "uk_wipe").len()
    };
    assert_eq!(wipes(HEAVY - 1.0, 2), 0);
    assert_eq!(wipes(HEAVY + 1.0, 1), 1);
    assert_eq!(wipes(HEAVY + 1.0, 3), 1);
}

/// Somebody who has hold of it stands where its wave comes down: the wave comes without its rider.
#[test]
fn holding_it_does_not_stop_the_sea() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM, 1.0), false);
    let mut sched = Schedule::new(&mut f);
    while of_kind(&f.events, "uk_wave").is_empty() {
        sched.step(&mut f);
    }
    let beat = f.rules.beat;
    go(&mut f, &mut sched, 0.4 * beat);
    let before = f.balls[1].hp;
    let until = f.t + 2.0 * beat;
    while f.t < until {
        f.balls[0].held = true;
        sched.step(&mut f);
    }
    assert_eq!(of_kind(&f.events, "uk_empty").len(), 1);
    assert_eq!(of_kind(&f.events, "uk_blow").len(), 1);
    assert!(f.balls[1].hp < before);
}

/// Four notches, the hand, a coconut on the enemy, and one on whoever let go.
#[test]
fn the_palm_tree_lets_go() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 12.0, |f| f.balls[0].ready[0] = Some(0.0));
    let e = &f.events;
    let beat = f.rules.beat;
    let start = of_kind(e, "ukp_start")[0];
    let t0 = num(start, 1);
    let at = |kind: &str| -> Vec<f64> { of_kind(e, kind).iter().map(|x| (x.t - t0) / beat).collect() };
    let near = |got: &[f64], want: &[f64]| {
        assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
        assert!(
            got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.06),
            "{got:?} {want:?}"
        );
    };
    near(&at("ukp_notch"), &palm::NOTCHES);
    near(&at("ukp_smack"), &[palm::SMACK]);
    near(&at("ukp_tok"), &[palm::NUT]);
    let nuts = of_kind(e, "ukp_nut");
    assert_eq!((num(nuts[0], 4), num(nuts[1], 4)), (1.0, 0.0), "one each");
    assert!((num(nuts[1], 3) - t0 - palm::NUT2 * beat).abs() < 0.03);
    assert_eq!(hits(e, "palm").len(), 1);
    assert_eq!(of_kind(e, "ukp_end").len(), 1);
    // the enemy lies under it until the tree is up again
    let root = [num(start, 2), num(start, 3)];
    let smack = of_kind(e, "ukp_smack")[0];
    let far = geom::norm(geom::sub([num(smack, 1), num(smack, 2)], root));
    assert!((1.0..3.7).contains(&far), "the hand is {far} from the root");
}

/// Two rocks sink under the enemy, then the Ukulele, whose board has burnt, surfs it down the ring, and a wave ends it.
#[test]
fn the_floor_is_lava() {
    let p = pair("TARGET DUMMY");
    for seed in 1..=6 {
        let f = alone(&p, seed, 14.0, |f| f.balls[0].ready[1] = Some(0.0));
        let e = &f.events;
        let order = [
            "ukl_start",
            "ukl_pop",
            "ukl_sink",
            "ukl_mount",
            "ukl_ride",
            "ukl_carve",
            "ukl_hiss",
            "ukl_end",
        ];
        let first = |kind: &str| of_kind(e, kind).first().copied().unwrap_or_else(|| panic!("no {kind}"));
        assert!(order.windows(2).all(|w| first(w[0]).t <= first(w[1]).t + 1e-9));
        assert_eq!(
            (hits(e, "lava").len(), hits(e, "surf").len(), hits(e, "hiss").len()),
            (2, 3, 1)
        );
        let start = first("ukl_start");
        let rocks = [num(start, 3), num(start, 4), num(start, 5)];
        assert!(
            rocks[0] != rocks[1] && rocks[1] != rocks[2] && rocks[0] != rocks[2],
            "{rocks:?}"
        );
        assert!(rocks[0] != 0.0, "never the top one first");
        // it rides toward the camera
        let ride = first("ukl_ride");
        let down = on_screen([num(ride, 3), num(ride, 4)]).1 - on_screen([num(ride, 1), num(ride, 2)]).1;
        assert!(down > 1.0, "{down}");
    }
}

/// The ring is a surfboard once in a fight. It never takes the enemy's last point; the little ripple does, five beats later.
#[test]
fn hang_ten_leaves_one_point_and_a_ripple() {
    let p = pair("TARGET DUMMY");
    let play = |hp: f64| {
        let mut f = testing::fight(&rework(&p, 1, FORM, 1.0), false);
        let mut sched = Schedule::new(&mut f);
        f.balls[0].hp = f.rules.low_hp - 1.0;
        f.balls[1].hp = hp;
        let beat = f.rules.beat;
        go(&mut f, &mut sched, 40.0 * beat);
        f
    };
    let f = play(100.0);
    let beat = f.rules.beat;
    let t0 = num(of_kind(&f.events, "ukt_start")[0], 1);
    let which: Vec<i64> = of_kind(&f.events, "ukt_hit").iter().map(|h| num(h, 1) as i64).collect();
    assert_eq!(which, [0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(of_kind(&f.events, "ukt_ripple").len(), 1);
    assert_eq!(of_kind(&f.events, "ukt_start").len(), 1, "once in a fight");
    let end = (of_kind(&f.events, "ukt_end")[0].t - t0) / beat;
    assert!((end - tube::OVER).abs() < 0.1, "{end}");

    let f = play(6.0);
    let last = hits(&f.events, "ripple");
    assert_eq!(last.len(), 2, "before it, and at its end");
    let ko = (last[1].t - t0) / beat;
    assert!((ko - tube::TOUCH).abs() < 0.1, "{ko}");
    assert!(f.balls[1].hp <= 0.0);
}

/// Whatever the enemy is (one that holds, one that swallows, one that hops, one that never stops hitting): every special it
/// begins it also ends, in its time, and nobody is left outside the ropes.
#[test]
fn nothing_is_left_half_done() {
    for (n, foe) in ["CELLO", "TUBA", "BASSOON", "ELECTRIC", "TROMBONE", "FLUTE"]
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
            ("ukp_start", "ukp_end", 8.5),
            ("ukl_start", "ukl_end", 16.5),
            ("ukt_start", "ukt_end", 29.5),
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
        // (on its board it leans over the lowest rope a little)
        let lim = f.rules.a - 0.75 * f.rules.r + 1e-6;
        assert!(
            f.balls.iter().all(|b| b.p[0].abs() <= lim && b.p[1].abs() <= lim),
            "{foe}"
        );
    }
}

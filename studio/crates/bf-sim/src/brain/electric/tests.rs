//! Scripted fights for the Electric Guitar's second form, the one who never looks back: the thunder on the 1 of a bar, how long it
//! is waited for, the dud, the bolt that jumps into a hitter, the box, the stilts, the broken ring, that nothing it begins is left
//! half done and nobody jumps, and that the starter Electric is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// ELECTRIC and an opponent from the rosters.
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

/// A rework fight with the ELECTRIC (left) in the form `form`, the enemy in its newest; every hit counts `dmg` times.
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

/// The number `i` that an event tells after whose it is.
fn num(e: &Event, i: usize) -> f64 {
    match &e.fields[i + 1] {
        Value::Float(x) => *x,
        Value::Int(i) => *i as f64,
        other => panic!("{other:?} is not a number"),
    }
}

/// How far from a whole number of bars after the fight's first beat the time `t` is, in beats.
fn off_the_one(f: &Fight, t: f64) -> f64 {
    let zero = f.brain.electric[0].zero.expect("the fight has begun");
    let b = ((t - zero) / f.rules.beat).rem_euclid(4.0);
    b.min(4.0 - b)
}

#[test]
fn only_a_reworked_electric_in_its_second_form_is_on() {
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
fn the_starter_electric_keeps_its_riff() {
    let p = pair("TRUMPET");
    let run = |form| {
        let mut f = testing::fight(&rework(&p, 3, form, 0.45), false);
        let mut sched = Schedule::new(&mut f);
        go(&mut f, &mut sched, 15.0);
        f.events
    };
    let old = run(1);
    assert!(old.iter().all(|e| !e.kind.starts_with("el_")));
    let kinds: std::collections::BTreeSet<&str> = old.iter().map(|e| e.kind.as_str()).collect();
    assert!(!hits(&old, "bolt").is_empty(), "{kinds:?}");
    let new = run(FORM);
    assert!(hits(&new, "bolt").is_empty());
    assert!(!of_kind(&new, "el_thunder").is_empty());
}

/// Two bolts of four beats, then two, then one; every thunder on the 1 of a bar, except the shortest waits', which come on the
/// beat they were promised for; and the enemy never dies of anything small.
#[test]
fn the_thunder_comes_when_it_is_due() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 2, 50.0, |f| f.rules.lv_dmg = (4.0, 8.0));
    let catches = of_kind(&f.events, "el_catch");
    let booms = of_kind(&f.events, "el_thunder");
    assert!(booms.len() >= 7, "{}", booms.len());
    let waits: Vec<i64> = catches.iter().map(|c| num(c, 1) as i64).collect();
    assert_eq!(waits[..3], [4, 4, 2], "{waits:?}");
    assert!(waits.contains(&1), "{waits:?}");
    assert!(catches.iter().any(|c| num(c, 2) == 1.0), "no long one in {waits:?}");
    for b in &booms {
        let c = catches
            .iter()
            .find(|c| num(c, 0) == num(b, 0))
            .expect("a thunder has a bolt");
        let late = (b.t - num(c, 4)) / f.rules.beat;
        assert!((late - late.round()).abs() < 0.03 && late > -0.03, "{late} beats late");
        if num(b, 3) >= 2.0 && num(b, 8) == 0.0 && late < 0.5 {
            assert!(off_the_one(&f, b.t) < 0.03, "{}", b.t);
        }
    }
    let lim = f.rules.a - f.rules.r;
    let slams = of_kind(&f.events, "el_slam");
    assert!(!slams.is_empty());
    for s in slams {
        let far = num(s, 0).abs().max(num(s, 1).abs());
        assert!(
            (far - lim).abs() < 0.05,
            "it slams {far} from the middle, the ropes are at {lim}"
        );
    }
}

/// One bolt does not go off, the third or the fourth: then it goes back to look, and the thunder comes a bar late and has them both.
#[test]
fn the_dud_comes_once_it_looks() {
    let p = pair("TARGET DUMMY");
    for seed in 1..=8 {
        let f = alone(&p, seed, 26.0, |_| {});
        let duds = of_kind(&f.events, "el_dud");
        assert!(!duds.is_empty(), "seed {seed}");
        let d = duds[0];
        assert!((3.0..=4.0).contains(&num(d, 0)), "seed {seed}: bolt {}", num(d, 0));
        let b = of_kind(&f.events, "el_thunder")
            .into_iter()
            .find(|b| num(b, 0) == num(d, 0))
            .expect("it goes off after all");
        assert!((b.t - d.t - dud::LATE * f.rules.beat).abs() < 0.03, "seed {seed}");
        assert_eq!((num(b, 7), num(b, 8)), (1.0, 1.0), "seed {seed}: on it, and the dud's");
        assert_eq!(hits(&f.events, "own").len(), 0, "`own` is the enemy's hit in the books");
    }
}

/// A heavy hit from close by while it holds the bolt, and the bolt is in the hitter.
#[test]
fn the_bolt_jumps_into_a_hitter() {
    let p = pair("TARGET DUMMY");
    let jumps = |dmg: f64| {
        let mut f = testing::fight(&rework(&p, 1, FORM, 1.0), false);
        let mut sched = Schedule::new(&mut f);
        while of_kind(&f.events, "el_catch").is_empty() {
            sched.step(&mut f);
        }
        let beat = f.rules.beat;
        go(&mut f, &mut sched, 0.3 * beat);
        f.balls[1].p = geom::add(f.balls[0].p, geom::scale(unit(geom::scale(f.balls[0].p, -1.0)), 1.3));
        let at = f.balls[0].p;
        f.damage(1, 0, dmg, "test", at, 0);
        go(&mut f, &mut sched, beat);
        of_kind(&f.events, "el_plant")
            .iter()
            .filter(|e| num(e, 1) == 2.0)
            .count()
    };
    assert_eq!(jumps(JUMP_AT / FRAIL - 1.0), 0);
    assert_eq!(jumps(JUMP_AT + 2.0), 1);
}

/// The box comes down on the enemy, the click makes a cube of it, and it goes edge by edge into the ropes.
#[test]
fn a_round_wave_goes_in_and_a_square_one_comes_out() {
    let p = pair("TARGET DUMMY");
    let mut caught = 0;
    for seed in 1..=8 {
        let f = alone(&p, seed, 14.0, |f| f.balls[0].ready[0] = Some(0.0));
        let e = &f.events;
        let beat = f.rules.beat;
        let t0 = of_kind(e, "ela_mark")[0].t;
        let at = |kind: &str| of_kind(e, kind).first().map(|x| (x.t - t0) / beat);
        assert!((at("ela_clank").unwrap() - cube::CLANK).abs() < 0.05);
        if num(of_kind(e, "ela_clank")[0], 2) == 1.0 {
            caught += 1;
            assert!((at("ela_cube").expect("a cube") - cube::CLICK).abs() < 1.1);
            let edges = of_kind(e, "ela_edge").len();
            assert!((2..=5).contains(&edges), "{edges} edges");
            assert_eq!(hits(e, "pop").len(), 1);
            let pop = of_kind(e, "ela_pop")[0];
            let lim = f.rules.a - f.rules.r;
            let far = num(pop, 0).abs().max(num(pop, 1).abs());
            assert!(far > lim - 0.25, "it pops round {far} from the middle");
        } else {
            assert!((at("ela_self").expect("it is under the box itself") - cube::ITSELF).abs() < 0.05);
            assert!((at("ela_round").expect("round again") - cube::ROUND).abs() < 0.05);
        }
    }
    assert!(caught >= 5, "the box caught it {caught} times in 8");
}

/// Up on two bolts, eight steps, and down it sits, on the 1.
#[test]
fn it_walks_over_its_enemy_and_sits_down() {
    let p = pair("TARGET DUMMY");
    let mut sat = 0;
    for seed in 1..=8 {
        let f = alone(&p, seed, 14.0, |f| f.balls[0].ready[1] = Some(0.0));
        let e = &f.events;
        let beat = f.rules.beat;
        let t0 = of_kind(e, "elb_rise")[0].t;
        let sit = of_kind(e, "elb_sit")[0];
        assert!(((sit.t - t0) / beat - legs::SITS).abs() < 0.05);
        assert!(off_the_one(&f, sit.t) < 0.05);
        assert_eq!(of_kind(e, "elb_tap").len(), legs::STEPS.len() + legs::FENCE.len());
        sat += hits(e, "sit").len();
    }
    assert!(sat >= 5, "it sat on it {sat} times in 8");
}

/// Low, once a fight: the ring breaks in two, and the thunder it owes comes on the 1. The enemy lives until then.
#[test]
fn the_ring_breaks_once_and_the_clap_ends_it() {
    let p = pair("TARGET DUMMY");
    let play = |hp: f64| {
        let mut f = testing::fight(&rework(&p, 1, FORM, 1.0), false);
        let mut sched = Schedule::new(&mut f);
        f.balls[0].hp = f.rules.low_hp - 1.0;
        f.balls[1].hp = hp;
        let beat = f.rules.beat;
        go(&mut f, &mut sched, 34.0 * beat);
        f
    };
    let f = play(400.0);
    let beat = f.rules.beat;
    let dark = of_kind(&f.events, "elc_dark");
    assert_eq!(dark.len(), 1, "once a fight");
    let t0 = dark[0].t;
    assert_eq!(of_kind(&f.events, "elc_chug").len(), 4);
    assert_eq!(of_kind(&f.events, "elc_string").len(), 6);
    for (kind, at) in [
        ("elc_nothing", smash::NOTHING),
        ("elc_off", smash::OFF),
        ("elc_smash", smash::SMASH),
        ("elc_clap", smash::CLAP),
        ("elc_end", smash::END),
    ] {
        let got = (of_kind(&f.events, kind)[0].t - t0) / beat;
        assert!((got - at).abs() < 0.05, "{kind} at {got}, not {at}");
    }
    assert_eq!(hits(&f.events, "clap").len(), 1);
    let f = play(6.0);
    assert!(f.balls[1].hp <= 0.0);
    let last = f.events.iter().rfind(|e| e.kind == "hit").expect("a last hit");
    assert_eq!(last.fields[5], Value::Str("clap".to_string()));
}

/// Whatever the enemy is (one that holds, one that hops, one that never stops hitting, one with its own ideas about its feet): what
/// the Electric begins it also ends, nobody is left outside the ropes, and nobody jumps from one place to another.
#[test]
fn nothing_is_left_half_done_and_nobody_jumps() {
    for (n, foe) in [
        "CELLO", "TIMPANI", "BASSOON", "HARP", "TROMBONE", "FLUTE", "VIOLIN", "UKULELE", "BARI SAX",
    ]
    .into_iter()
    .enumerate()
    {
        let p = pair(foe);
        let mut f = testing::fight(&rework(&p, 5 + n as u64, FORM, 0.3), false);
        let mut sched = Schedule::new(&mut f);
        let mut most = (0.0, 0.0, 0);
        let until = 70.0;
        while f.t < until && f.balls.iter().all(|b| b.hp > 0.0) {
            let (was, had) = (f.balls[1].p, f.brain.electric[0].foe.is_some());
            let me = f.balls[0].p;
            sched.step(&mut f);
            // (the box puts whoever it comes down on in its middle: nobody sees under it)
            let boxed = !had && of_kind(&f.events, "ela_clank").iter().any(|e| e.t > f.t - 0.02);
            if !boxed && (had || f.brain.electric[0].foe.is_some()) {
                let far = dist(was, f.balls[1].p);
                most = if far > most.0 { (far, f.t, 1) } else { most };
            }
            if special(&f.brain.electric[0]) {
                let far = dist(me, f.balls[0].p);
                most = if far > most.0 { (far, f.t, 0) } else { most };
            }
        }
        assert!(most.0 < 0.35, "{foe}: a jump of {most:?}");
        let beat = f.rules.beat;
        let mut begun = 0;
        for (start, ends, beats) in [
            ("ela_mark", ["ela_round", "ela_off", "ela_pop"], 10.5),
            ("elb_rise", ["elb_up", "elb_off", "ko"], 11.5),
            ("elc_dark", ["elc_end", "elc_end", "ko"], 20.5),
        ] {
            for s in of_kind(&f.events, start) {
                begun += 1;
                let over = f.events.iter().find(|e| ends.contains(&e.kind.as_str()) && e.t >= s.t);
                let took = (over.map_or(f.t, |e| e.t) - s.t) / beat;
                assert!(took <= beats, "{foe}: {start} at {:.2} took {took:.1} beats", s.t);
            }
        }
        assert!(begun > 0, "{foe}: no special in the whole fight");
        let lim = f.rules.a - 0.75 * f.rules.r + 1e-6;
        assert!(
            f.balls.iter().all(|b| b.p[0].abs() <= lim && b.p[1].abs() <= lim),
            "{foe}"
        );
    }
}

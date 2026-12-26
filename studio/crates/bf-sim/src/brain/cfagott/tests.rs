//! Scripted fights for the CONTRABASSOON's second form: the job on its beats, the deck of what goes wrong, the leaks on
//! their drips, the three specials from their first beat to their last, and that it keeps going against everybody.

use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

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

/// The Contrabassoon and an opponent from the rosters.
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

/// A rework fight with the Contrabassoon on the left in form `form`; `lab` are stage directions of the workbench.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64, lab: &[&str]) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let rules = BTreeMap::from([("rework".to_string(), Value::Int(2))]);
    setup.rules.apply(&rules).unwrap();
    setup.rules.forms = Some([form, crate::brain::starter::latest_form(&pair[1].name)]);
    setup.rules.lab = lab.iter().map(ToString::to_string).collect();
    setup
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == kind && (e.who() == Some(0) || kind == "ko"))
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

/// Fights `setup` for `beats` beats.
fn fought(setup: &Setup<'_>, beats: f64) -> (Vec<Event>, f64) {
    let mut f = testing::fight(setup, false);
    let mut sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let end = f.rules.t_fight + beats * beat;
    while f.t < end && f.winner.is_none() {
        sched.step(&mut f);
    }
    (f.events.clone(), beat)
}

/// How far `t` is from the nearest half beat (in beats).
fn off_beat(t: f64, beat: f64) -> f64 {
    let x = 2.0 * t / beat;
    (x - x.round()).abs() / 2.0
}

#[test]
fn only_a_contrabassoon_in_form_2_is_the_plumber() {
    let p = pair("TARGET DUMMY");
    let f = testing::fight(&rework(&p, 1, 2, &[]), false);
    assert!(on(&f, 0) && !on(&f, 1));
    assert!(!on(&testing::fight(&rework(&p, 1, 1, &[]), false), 0));
    assert!(!on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
    // form 1 fights as before: nothing of the plumber's happens in it
    let (events, _) = fought(&rework(&p, 1, 1, &[]), 40.0);
    assert!(!events.iter().any(|e| e.kind.starts_with("cf_")));
}

#[test]
fn a_job_is_a_clank_two_creaks_and_a_pop_a_beat_apart() {
    let p = pair("TARGET DUMMY");
    let (events, beat) = fought(&rework(&p, 1, 2, &[]), 12.0);
    let first = |kind: &str| seen(&events, kind).first().map(|e| e.t).expect(kind);
    let start = first("cf_job");
    let near = |t: f64, x: f64| ((t - start) / beat - x).abs() < 0.03;
    assert!(near(first("cf_clank"), 1.0) && near(first("cf_pop"), 4.0));
    let creaks = seen(&events, "cf_creak");
    assert!(near(creaks[0].t, 2.0) && near(creaks[1].t, 3.0));
    // it is proud of it before the bang
    assert!(first("cf_done") > creaks[1].t && first("cf_done") < first("cf_pop"));
    // the first one is straight: the enemy goes up on the column, is thrown, and comes down
    assert_eq!(num(seen(&events, "cf_job")[0], 1) as i64, jobs::Card::Straight as i64);
    assert_eq!(hits(&events, "clank").len(), 1);
    assert_eq!(hits(&events, "pop").len(), 1);
    assert!(first("cf_throw") > first("cf_pop") && first("cf_land") > first("cf_throw"));
    assert_eq!(seen(&events, "cf_leak").len(), 1, "one job, one leak");
}

#[test]
fn whatever_can_go_wrong_does_and_no_two_fights_go_alike() {
    let p = pair("TARGET DUMMY");
    let mut cards = BTreeMap::<i64, usize>::new();
    let mut orders = Vec::new();
    for seed in 1..=8 {
        let (events, _) = fought(&rework(&p, seed, 2, &[]), 100.0);
        let order: Vec<i64> = seen(&events, "cf_job").iter().map(|e| num(e, 1) as i64).collect();
        assert_eq!(order[0], jobs::Card::Straight as i64);
        // the worst one comes once a fight
        let twice = order.iter().filter(|&&c| c == jobs::Card::OtherWay as i64).count();
        assert!(twice <= 1, "OTHER WAY {twice} times");
        for c in &order {
            *cards.entry(*c).or_default() += 1;
        }
        orders.push(order);
    }
    for c in 0..=5 {
        assert!(cards.contains_key(&c), "card {c} never came: {cards:?}");
    }
    orders.sort();
    orders.dedup();
    assert!(orders.len() >= 5, "the fights hardly differ: {orders:?}");
}

#[test]
fn the_leaks_shoot_on_their_own_drips_and_there_are_never_more_than_five() {
    let p = pair("TARGET DUMMY");
    let (events, beat) = fought(&rework(&p, 3, 2, &[]), 100.0);
    let mut open = 0i64;
    for e in &events {
        match e.kind.as_str() {
            "cf_leak" => open += 1,
            "cf_shut" => open -= 1,
            _ => continue,
        }
        assert!((0..=5).contains(&open), "{open} leaks at {}", e.t);
    }
    let drips = seen(&events, "cf_drip");
    assert!(drips.len() > 10);
    for e in drips {
        assert!(off_beat(e.t, beat) < 0.03, "a drip {} beats off", off_beat(e.t, beat));
        assert!((0..5).contains(&(num(e, 2) as usize)));
    }
}

#[test]
fn it_fills_the_enemy_up_and_lets_the_water_drive_it_off_the_ropes() {
    let p = pair("BASSOON");
    let (events, beat) = fought(&rework(&p, 2, 2, &["@1:6"]), 30.0);
    let start = seen(&events, "cfa_start")[0].t;
    assert_eq!(seen(&events, "cfa_tap").len(), 3);
    assert_eq!(seen(&events, "cfa_fish").len(), 1);
    let clonk = seen(&events, "cfa_clonk");
    let hit = clonk.iter().find(|e| num(e, 1) as i64 == 1).expect("a CLONK lands");
    assert!(((hit.t - start) / beat).round() >= 8.0);
    assert!(!seen(&events, "cfa_bump").is_empty(), "it never met a rope");
    assert_eq!(num(seen(&events, "cfa_out")[0], 3) as i64, 1);
    assert_eq!(seen(&events, "cfa_end").len(), 1);
}

#[test]
fn the_pipe_waits_and_then_does_what_a_blocked_pipe_does() {
    let p = pair("BASSOON");
    let (events, beat) = fought(&rework(&p, 2, 2, &["@2:6"]), 34.0);
    let t = |kind: &str| seen(&events, kind).first().map(|e| e.t).expect(kind);
    assert_eq!(seen(&events, "cfb_bend").len(), 3);
    assert!(t("cfb_stuck") < t("cfb_duck") && t("cfb_duck") < t("cfb_turn") && t("cfb_turn") < t("cfb_bang"));
    // three beats of nothing before the end of it
    assert!(((t("cfb_bang") - t("cfb_stuck")) / beat - 3.0).abs() < 0.05);
    assert_eq!(num(seen(&events, "cfb_bang")[0], 5) as i64, 1);
    let bang = &hits(&events, "bang")[0];
    assert!(hits(&events, "bend").iter().all(|b| num(b, 2) < num(bang, 2) / 4.0));
    assert_eq!(seen(&events, "cfb_end").len(), 1);
}

#[test]
fn the_flush_takes_the_leaks_with_it_and_gives_the_enemy_back() {
    let p = pair("BASSOON");
    let mut setup = rework(&p, 4, 2, &["@low:28"]);
    // (so weak that it earns no other special first)
    setup.rules.dmg_scale = 0.1;
    let (events, beat) = fought(&setup, 60.0);
    let t = |kind: &str| seen(&events, kind).first().map(|e| e.t).expect(kind);
    let pulls = seen(&events, "cfc_pull");
    assert!(num(pulls[0], 1) as i64 == 0 && num(pulls[1], 1) as i64 == 1);
    let seat = seen(&events, "cfc_seat")[0];
    let ran_in = num(seat, 1) as i64;
    assert!(ran_in >= 1, "no leak ran in");
    let gone = seen(&events, "cf_shut")
        .iter()
        .filter(|e| num(e, 2) as i64 == 1)
        .count();
    assert_eq!(gone as i64, ran_in);
    assert_eq!(seen(&events, "cfc_lap").len(), 3);
    assert!(((t("cfc_splash") - t("cfc_glug")) / beat - 2.0).abs() < 0.05);
    assert_eq!(hits(&events, "splash").len(), 1);
    assert_eq!(seen(&events, "cfc_end").len(), 1);
    // and it goes back to work
    let end = t("cfc_end");
    assert!(seen(&events, "cf_job").iter().any(|e| e.t > end));
}

/// Against everybody, to the end: it lands its wrench, its specials come and end, nobody leaves the ring, and it does not
/// have the enemy in hand for much more than a third of the time.
#[test]
fn it_gets_its_wrench_round_everybody() {
    let all = everybody();
    let me = all.iter().find(|f| f.name == NAME).unwrap();
    let mut starts = BTreeMap::<&str, [usize; 2]>::new();
    for foe in all
        .iter()
        .filter(|f| f.name != NAME && !["GUITAR", "SAX", "TARGET DUMMY"].contains(&f.name.as_str()))
    {
        let p = [me.clone(), foe.clone()];
        let mut setup = rework(&p, 5, 2, &[]);
        setup.rules.dmg_scale = 0.45;
        let mut f = testing::fight(&setup, false);
        let mut sched = Schedule::new(&mut f);
        let t0 = f.rules.t_fight;
        while f.t < t0 + 48.0 && f.winner.is_none() {
            sched.step(&mut f);
            // (some of the others lean over the ropes in moves of their own, and carry it there; a BASS DRUM kicks it into
            // the net of its goal behind them)
            for (i, b) in f.balls.iter().enumerate() {
                let over = if i == 0 && !b.held && !b.carried { 0.3 } else { 1.0 };
                let out = b.p[0].abs().max(b.p[1].abs()) - f.rules.a.max(3.0) - over;
                assert!(
                    out < 1e-6,
                    "{} is out of the ring by {out} at {} v {}",
                    b.cfg.name,
                    f.t,
                    foe.name
                );
            }
        }
        let name = &foe.name;
        assert!(!hits(&f.events, "clank").is_empty(), "never had {name} in its jaws");
        let share = f.brain.cfagott[0].helpless * f.rules.beat / (f.t - t0);
        assert!(share < 0.5, "had {name} in hand {share} of the time");
        for [from, to] in [
            ["cfa_start", "cfa_end"],
            ["cfb_start", "cfb_end"],
            ["cfc_start", "cfc_end"],
        ] {
            let n = [seen(&f.events, from).len(), seen(&f.events, to).len()];
            assert!(n[0] - n[1] <= 1, "{from} {} times, {to} {} v {name}", n[0], n[1]);
            let all = starts.entry(from).or_default();
            all[0] += n[0];
            all[1] += n[1];
        }
    }
    assert!(starts.values().all(|n| n[1] >= 10), "{starts:?}");
}

/// The BARITONE HORN's passes throw it into the ropes on the first beat of its phrase, and nobody is asked for anything on
/// a beat like that: the job comes a little later, and is not forgotten.
#[test]
fn a_job_is_owed_when_its_beat_was_a_knock() {
    let pair = pair("BARITONE HORN");
    let mut firsts = Vec::new();
    for seed in 1..=12 {
        let mut setup = rework(&pair, seed, FORM, &[]);
        setup.rules.dmg_scale = 0.45;
        let (events, beat) = fought(&setup, 60.0);
        firsts.push(
            seen(&events, "cf_job")
                .first()
                .map_or(60.0, |e| (e.t - setup.rules.t_fight) / beat),
        );
    }
    firsts.sort_by(f64::total_cmp);
    assert!(firsts[8] < 14.0, "its first job begins on beats {firsts:.0?}");
}

#[test]
fn whoever_is_in_its_jaws_stays_in_them() {
    // these set their own feet in some of what they do, held or not
    for name in ["VIOLIN", "BARI SAX", "BASS CLARINET", "TIMPANI", "HORN"] {
        let pair = pair(name);
        for seed in 1..=4 {
            let setup = rework(&pair, seed, FORM, &[]);
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let (mut held, mut most) = (0, 0.0f64);
            while f.t < 50.0 && f.winner.is_none() {
                sched.step(&mut f);
                let s = &f.brain.cfagott[0];
                if s.does != Does::Holds || s.foe_is != Is::Held || !f.balls[1].held {
                    held = 0;
                    continue;
                }
                held += 1;
                // (the first moments pull it to where the jaws want it)
                if f64::from(held) * f.rules.dt > 0.3 * f.rules.beat {
                    let jaws = geom::add(f.balls[0].p, geom::scale(dirv(s.th), s.out));
                    most = most.max(dist(jaws, f.balls[1].p));
                }
            }
            assert!(most < 0.1, "{name} seed {seed}: {most:.2} from the jaws");
        }
    }
}

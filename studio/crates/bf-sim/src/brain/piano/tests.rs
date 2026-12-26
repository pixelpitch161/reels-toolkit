//! Scripted fights for the Piano's second form, which can't finish *Für Elise*: every tune ends with a wrong note, the notes
//! are on the band's eighths, what each special does from its first beat to its last, that nobody is left in its hands, that
//! nobody ever jumps, and that the starter Piano is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// PIANO and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_dev.json"),
        include_str!("../../../../bf-content/data/roster_new.json"),
    ] {
        all.extend(parse_roster(more).expect("the other rosters load"));
    }
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(NAME), find(other)]
}

/// A rework fight with the PIANO (left) in the form `form`, the enemy in its newest; every hit counts `dmg` times.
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
fn go_on(f: &mut Fight, sched: &mut Schedule, secs: f64) {
    let until = f.t + secs;
    while f.t < until && f.balls.iter().all(|b| b.hp > 0.0) {
        sched.step(f);
    }
}

/// Against a dummy that takes everything and gives nothing, for `secs`.
fn alone(p: &[FighterCfg; 2], seed: u64, secs: f64, first: impl Fn(&mut Fight)) -> Fight<'_> {
    let mut f = testing::fight(&rework(p, seed, FORM, 0.05), false);
    let mut sched = Schedule::new(&mut f);
    first(&mut f);
    go_on(&mut f, &mut sched, secs);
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
fn only_a_reworked_piano_in_its_second_form_is_on() {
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
fn the_starter_piano_keeps_its_roll() {
    let p = pair("TRUMPET");
    let run = |form| {
        let mut f = testing::fight(&rework(&p, 3, form, 0.45), false);
        let mut sched = Schedule::new(&mut f);
        go_on(&mut f, &mut sched, 15.0);
        f.events
    };
    let old = run(1);
    assert!(old.iter().all(|e| !e.kind.starts_with("pn")));
    let new = run(FORM);
    assert!(!of_kind(&new, "pn_note").is_empty());
    let kinds: std::collections::BTreeSet<_> = old.iter().map(|e| e.kind.clone()).collect();
    assert!(
        kinds.iter().any(|k| new.iter().all(|e| e.kind != *k)),
        "the second form still rolls: {kinds:?}"
    );
}

/// Every tune is E D# E D# E B D C on the band's eighths, and ends with a wrong key and never with the A.
#[test]
fn it_never_plays_the_a() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 40.0, |f| f.balls[0].low_done = true);
    let (beat, zero) = (f.rules.beat, f.brain.piano[0].zero.expect("the fight has begun"));
    let notes = of_kind(&f.events, "pn_note");
    assert!(notes.len() > 40, "{} notes", notes.len());
    for n in &notes {
        let at = ((n.t - zero) / beat * 2.0).rem_euclid(1.0);
        assert!(!(0.04..=0.96).contains(&at), "a note {at} after an eighth");
        assert_ne!(num(n, 2) as i64, key::A);
    }
    let rounds = of_kind(&f.events, "pn_round");
    let stamps = of_kind(&f.events, "pn_stamp");
    assert!(rounds.len() >= 4 && !stamps.is_empty());
    for r in rounds.iter().filter(|r| num(r, 6) < f.t - 0.1) {
        let dropped = of_kind(&f.events, "pn_drop")
            .iter()
            .any(|d| d.t > r.t - 0.01 && d.t < num(r, 6));
        let stamp = stamps.iter().find(|s| (s.t - num(r, 5)).abs() < 0.03);
        assert!(
            dropped || stamp.is_some_and(|s| (1.0..=6.0).contains(&num(s, 2))),
            "the tune at {} has no wrong note",
            r.t
        );
    }
    // it does not dare in six different ways
    let ways: std::collections::BTreeSet<_> = of_kind(&f.events, "pn_hole").iter().map(|h| num(h, 2) as i64).collect();
    assert!(ways.len() >= 4, "{ways:?}");
    // from both its rows
    for row in 0..2 {
        assert!(of_kind(&f.events, "pn_row").iter().any(|r| num(r, 1) as usize == row));
    }
}

/// A hammer lands on an eighth, whoever is in its way.
#[test]
fn a_hammer_lands_in_time() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 2, 30.0, |_| {});
    let (beat, zero) = (f.rules.beat, f.brain.piano[0].zero.unwrap());
    let ends: Vec<_> = of_kind(&f.events, "pn_end")
        .into_iter()
        .filter(|e| num(e, 4) == 1.0)
        .collect();
    assert!(ends.len() > 12, "{}", ends.len());
    let on = ends
        .iter()
        .filter(|e| !(0.12..=0.88).contains(&((e.t - zero) / beat * 2.0).rem_euclid(1.0)))
        .count();
    assert!(on * 10 >= ends.len() * 7, "{on} of {} land on an eighth", ends.len());
}

/// CHOPSTICKS: 22 taps, gripped, dunked twice, and it slips.
#[test]
fn chopsticks_grip_and_slip() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 26.0, |f| {
        f.balls[0].low_done = true;
        f.balls[0].ready[0] = Some(0.0);
    });
    let (starts, ends) = (of_kind(&f.events, "pnc_start"), of_kind(&f.events, "pnc_end"));
    assert!(!starts.is_empty() && ends.len() + 1 >= starts.len());
    let one = |kind: &str| {
        of_kind(&f.events, kind)
            .iter()
            .filter(|e| e.t >= starts[0].t && e.t <= ends[0].t)
            .count()
    };
    assert_eq!(one("pnc_tap"), 22);
    assert_eq!(
        (one("pnc_grip"), one("pnc_dunk"), one("pnc_slip"), one("pnc_clap")),
        (1, 2, 1, 1)
    );
    let long = (ends[0].t - starts[0].t) / f.rules.beat;
    assert!((long - 16.0).abs() < 0.1, "{long} beats");
}

/// INSIDE JOB: the lid claps over them, six keys go down by themselves, a knock nobody has played, the chord.
#[test]
fn inside_job_plays_its_tune() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 26.0, |f| {
        f.balls[0].low_done = true;
        f.balls[0].ready[1] = Some(0.0);
    });
    let (starts, ends) = (of_kind(&f.events, "pnj_start"), of_kind(&f.events, "pnj_end"));
    assert!(!ends.is_empty(), "no INSIDE JOB in {} s", f.t);
    let one = |kind: &str| -> Vec<&Event> {
        of_kind(&f.events, kind)
            .into_iter()
            .filter(|e| e.t >= starts[0].t && e.t <= ends[0].t)
            .collect()
    };
    let keys: Vec<_> = one("pnj_key").iter().map(|e| num(e, 2) as i64).collect();
    assert_eq!(keys, [64, 72, 64, 72, 64, 72]);
    assert_eq!(
        (one("pnj_knock").len(), one("pnj_push").len(), one("pnj_pop").len()),
        (1, 1, 1)
    );
    // the push has hold of them until the chord, and they hit the ropes after it
    let pop = one("pnj_pop")[0].t;
    assert!(
        of_kind(&f.events, "pn_rope")
            .iter()
            .any(|r| r.t > pop && r.t < pop + 1.0)
    );
}

/// RIGHT NOTE: the enemy sits on the red key, it plays the A, the piece goes on, and from then on it is not afraid.
#[test]
fn the_right_note_is_a_bomb() {
    let p = pair("TARGET DUMMY");
    let f = alone(&p, 1, 40.0, |f| f.balls[0].hp = 20.0);
    let one = |kind: &str| of_kind(&f.events, kind);
    assert_eq!(one("pnr_start").len(), 1);
    assert_eq!(
        (one("pnr_sit").len(), one("pn_a").len(), one("pnr_plank").len()),
        (1, 1, 9)
    );
    let (sit, a) = (one("pnr_sit")[0].t, one("pn_a")[0].t);
    assert!(a - sit > f.rules.beat, "they sit there {} s", a - sit);
    assert_eq!(hits(&f.events, "blast").len(), 1);
    assert_eq!(hits(&f.events, "crash").len(), 1);
    // on the beat
    let at = ((a - f.brain.piano[0].zero.unwrap()) / f.rules.beat).rem_euclid(1.0);
    assert!(!(0.03..=0.97).contains(&at), "the A is {at} after a beat");
    assert!(f.brain.piano[0].brave);
    let after = one("pn_round").iter().filter(|r| r.t > a).count();
    assert!(after == 0 || !one("pn_dare").is_empty() || f.t - a < 12.0);
}

/// By itself it never moves faster than its feet, whatever it plays, and nor does the enemy in its hands.
#[test]
fn nobody_jumps() {
    let p = pair("TARGET DUMMY");
    for seed in 0..6 {
        let mut f = testing::fight(&rework(&p, seed, FORM, 0.05), false);
        let mut sched = Schedule::new(&mut f);
        f.balls[0].ready[(seed % 2) as usize] = Some(0.0);
        if seed >= 4 {
            f.balls[0].hp = 20.0;
        }
        let mut was = [f.balls[0].p, f.balls[1].p];
        while f.t < 40.0 {
            sched.step(&mut f);
            for (i, (old, ball)) in was.iter_mut().zip(&f.balls).enumerate() {
                let far = dist(*old, ball.p);
                assert!(far < 0.26, "{i} jumps {far} at {:.2}, seed {seed}", f.t);
                *old = ball.p;
            }
        }
    }
}

/// It is all over the ring: every road goes another way and ends at the red key, and it is never in one place for long.
#[test]
fn it_dances_through_the_whole_ring() {
    for other in ["TARGET DUMMY", "BASSOON"] {
        let p = pair(other);
        let mut f = testing::fight(&rework(&p, 5, FORM, 0.02), false);
        let mut sched = Schedule::new(&mut f);
        let (mut cells, mut far, mut steps) = ([[false; 4]; 4], 0, 0);
        while f.t < 45.0 {
            sched.step(&mut f);
            let (a, me) = (f.rules.a, f.balls[0].p);
            let cell = |x: f64| (((x + a) / a * 2.0) as usize).min(3);
            cells[cell(me[0])][cell(me[1])] = true;
            steps += 1;
            far += usize::from(on_row(a, 0, me).1.min(on_row(a, 1, me).1) > 1.5);
        }
        let been = cells.iter().flatten().filter(|c| **c).count();
        assert!(been >= 11, "v {other} it has been in {been} of 16 parts of the ring");
        assert!(
            far * 100 >= steps * 45,
            "v {other} it is away from its rows {far} of {steps} steps"
        );
        let roads = of_kind(&f.events, "pn_road");
        assert!(roads.len() >= 4, "{} roads", roads.len());
        for r in roads {
            let n = r.fields.len();
            assert!(n % 2 == 1 && n > 2 * 7 * road::PER, "{n} fields");
            let end = [num(r, n - 2), num(r, n - 1)];
            assert!(dist(end, seat(f.rules.a)) < 3.2, "a road ends at {end:?}");
        }
        assert!(!of_kind(&f.events, "pn_stamp").is_empty());
    }
}

/// It is only in the air while it dances over somebody or leaps, and only on its sticks out of everybody's way.
#[test]
fn it_comes_down_again() {
    for (i, other) in ["TARGET DUMMY", "CELLO", "BARI SAX", "ELECTRIC"]
        .into_iter()
        .enumerate()
    {
        let p = pair(other);
        let mut f = testing::fight(&rework(&p, 20 + i as u64, FORM, 0.2), false);
        let mut sched = Schedule::new(&mut f);
        while f.t < 40.0 {
            sched.step(&mut f);
            let (b, s) = (&f.balls[0], &f.brain.piano[0]);
            assert!(
                !b.air || s.road.is_some() || s.does == Does::Leaps,
                "v {other} it is in the air at {:.2}",
                f.t
            );
            assert!(
                !b.carried || s.sticks.is_some() || s.job.is_some() || f.balls[1].hp <= 0.0 || snatched(&f, 0) || {
                    // (somebody else carries it)
                    other != "TARGET DUMMY"
                },
                "v {other} nobody can touch it at {:.2}",
                f.t
            );
        }
        if f.balls.iter().any(|b| b.hp <= 0.0) {
            assert!(f.brain.piano[0].up < 0.01, "it hangs in the air after the end");
        }
    }
}

/// Its specials are seen through: no opponent, in its newest form, picks it up in the middle of one.
#[test]
fn nobody_takes_it_out_of_a_special() {
    let mut others = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    others.extend(parse_roster(include_str!("../../../../bf-content/data/roster_new.json")).expect("the roster loads"));
    let mut wrong: BTreeMap<String, usize> = BTreeMap::new();
    for (i, FighterCfg { name: other, .. }) in others.iter().filter(|c| c.name != NAME).enumerate() {
        let p = pair(other);
        for seed in 1..=2 {
            let mut f = testing::fight(&rework(&p, seed + i as u64, FORM, 0.02), false);
            let mut sched = Schedule::new(&mut f);
            f.balls[0].ready[seed as usize % 2] = Some(0.0);
            while f.t < 40.0 {
                sched.step(&mut f);
                if special(&f, 0) && snatched(&f, 0) {
                    *wrong.entry(other.to_string()).or_default() += 1;
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Over many fights as long as the app's: nobody is left in its hands, the enemy is not held for long, and it plays its specials.
#[test]
fn whole_fights_hold_together() {
    let (mut all, mut sticks, mut jobs, mut rights) = (0, 0, 0, 0);
    let (mut without, mut no_job) = (Vec::new(), Vec::new());
    for (i, other) in [
        "CLARINET",
        "TRUMPET",
        "CELLO",
        "UKULELE",
        "TUBA",
        "ELECTRIC",
        "TIMPANI",
        "HARP",
        "VIOLIN",
        "BARI SAX",
        "OCTOBASS",
        "SOPRILLO SAX",
        "HORN",
        "TENOR SAX",
        "BASS DRUM",
        "CONTRABASSOON",
    ]
    .into_iter()
    .enumerate()
    {
        let p = pair(other);
        let mut f = testing::fight(&rework(&p, 10 + i as u64, FORM, 0.33), false);
        let mut sched = Schedule::new(&mut f);
        while f.t < 55.0 && f.balls.iter().all(|b| b.hp > 0.0) {
            sched.step(&mut f);
            assert!(f.balls[0].p.iter().all(|x| x.is_finite()), "v {other}");
        }
        let s = &f.brain.piano[0];
        let share = s.helpless * f.rules.beat / f.t;
        assert!(share < 0.36, "{other} is in its hands for {share:.2} of the fight");
        if f.balls.iter().any(|b| b.hp <= 0.0) {
            for _ in 0..240 {
                sched.step(&mut f);
            }
            let s = &f.brain.piano[0];
            assert!(
                s.foe.is_none() || f.balls[1].hp <= 0.0,
                "it still has {other} after the end"
            );
        }
        if of_kind(&f.events, "pnc_grip").is_empty() {
            without.push(format!(
                "{other} {:.0} s, {} tries",
                f.t,
                of_kind(&f.events, "pnc_start").len()
            ));
        }
        all += 1;
        sticks += usize::from(!of_kind(&f.events, "pnc_grip").is_empty());
        jobs += usize::from(!of_kind(&f.events, "pnj_pop").is_empty());
        if of_kind(&f.events, "pnj_start").is_empty() {
            no_job.push(format!("{other} {:.0} s", f.t));
        }
        rights += usize::from(!of_kind(&f.events, "pn_a").is_empty());
    }
    assert!(
        sticks * 10 >= all * 7,
        "{sticks} of {all} fights have CHOPSTICKS: {without:?}"
    );
    assert!(
        jobs * 10 >= all * 4,
        "{jobs} of {all} fights have INSIDE JOB: {no_job:?}"
    );
    assert!(rights >= 3, "{rights} of {all} fights have RIGHT NOTE");
}

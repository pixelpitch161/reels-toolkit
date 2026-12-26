//! Scripted fights for DRUMS' second form: its groove keeps the beat and its key winds, what becomes of whom it claps, each special from
//! start to end, nobody leaves the ring, and the drumhead of form 1 is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// DRUMS and an opponent from the rosters.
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

/// A rework fight with DRUMS (left) in the form `form`.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(form), Value::Int(1)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .unwrap();
    // (as the Studio's fights: a hit takes less than half of its number)
    setup.rules.dmg_scale = 0.3;
    setup
}

/// What a scripted fight left behind.
struct Seen {
    ev: Vec<Event>,
    beat: f64,
    zero: f64,
    /// The largest way either ball made between two steps, and the furthest either was from the middle on one axis.
    jump: [f64; 2],
    out: f64,
}

/// `secs` of a fight against `other`; with `slot`, that special is fired on the first beat of its third bar.
fn fought(other: &str, seed: u64, secs: f64, slot: Option<Slot>) -> Seen {
    let p = pair(other);
    let mut f = testing::fight(&rework(&p, seed, FORM), false);
    let mut sched = Schedule::new(&mut f);
    let mut slot = slot;
    let (beat, zero) = (f.rules.beat, f.rules.t_fight);
    let (mut jump, mut out, mut last) = ([0.0f64; 2], 0.0f64, [f.balls[0].p, f.balls[1].p]);
    while f.t < zero + secs && f.winner.is_none() {
        sched.step(&mut f);
        if f.t + 1e-9 >= zero + 8.0 * beat
            && let Some(s) = slot.take()
        {
            abilities::trigger(&mut f, 0, s);
        }
        for b in 0..2 {
            let by = geom::norm(geom::sub(f.balls[b].p, last[b]));
            jump[b] = jump[b].max(by);
            last[b] = f.balls[b].p;
            out = out.max(last[b][0].abs().max(last[b][1].abs()));
        }
    }
    Seen {
        ev: f.events,
        beat,
        zero,
        jump,
        out,
    }
}

impl Seen {
    fn all(&self, kind: &str) -> Vec<&Event> {
        self.ev.iter().filter(|e| e.kind == kind).collect()
    }

    fn hits(&self, how: &str) -> usize {
        let how = Value::Str(how.to_string());
        self.ev
            .iter()
            .filter(|e| e.kind == "hit" && e.who() == Some(0) && e.fields.get(5) == Some(&how))
            .count()
    }

    /// Which beat of its bar `t` is.
    fn in_bar(&self, t: f64) -> f64 {
        ((t - self.zero) / self.beat + 0.02).rem_euclid(4.0) - 0.02
    }
}

#[test]
fn only_reworked_drums_in_their_second_form_are_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(
        ready(&rework(&p, 1, FORM)),
        (true, false),
        "the opponent is no drum kit"
    );
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
}

#[test]
fn the_drumhead_of_form_1_fights_as_it_always_did() {
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, 1), false);
    let mut sched = Schedule::new(&mut f);
    while f.t < 20.0 {
        sched.step(&mut f);
    }
    assert!(
        f.events.iter().all(|e| !e.kind.starts_with("dk")),
        "nothing of its second form"
    );
    assert!(f.events.iter().any(|e| e.kind == "pulse"), "its rings go out");
}

#[test]
fn it_claps_on_the_beats_of_its_gear_and_never_sends_out_a_ring() {
    let mut landed = 0;
    for seed in 1..6 {
        let s = fought("TRUMPET", seed, 25.0, None);
        assert!(s.all("pulse").is_empty(), "the drumhead sleeps");
        let mut gear = 1;
        let mut told: Vec<(f64, i64)> = Vec::new();
        for e in &s.ev {
            match e.kind.as_str() {
                "dk_gear" => told.push((e.f(4), e.i(3))),
                "dk_clap" => {
                    for &(from, g) in &told {
                        if e.t + 0.01 >= from {
                            gear = g;
                        }
                    }
                    let b = s.in_bar(e.t);
                    let on: Vec<f64> = CLAPS[gear as usize - 1].iter().chain(SLOW).copied().collect();
                    assert!(on.iter().any(|q| (q - b).abs() < 0.08), "gear {gear} clapped on {b}");
                    landed += usize::from(e.i(7) != 0);
                }
                _ => {}
            }
        }
    }
    assert!(landed > 15, "{landed} claps landed in five fights");
}

#[test]
fn its_key_winds_up_to_one_bar_of_frenzy_and_then_it_falls_over() {
    let s = (1..12)
        .map(|seed| fought("SNARE DRUM", seed, 40.0, None))
        .find(|s| !s.all("dk_topple").is_empty())
        .expect("it is wound up in one of the fights");
    let fall = s.all("dk_topple")[0];
    assert!(s.in_bar(fall.t).abs() < 0.08, "it falls on the first beat of a bar");
    let before = s.all("dk_gear").iter().any(|e| e.i(3) == 4 && e.t < fall.t);
    assert!(before, "it was fully wound before");
    let up = s
        .all("dk_up")
        .iter()
        .map(|e| e.t)
        .find(|&t| t > fall.t)
        .unwrap_or(f64::MAX);
    let mid = s.all("dk_clap").iter().any(|e| e.t > fall.t + 0.01 && e.t < up);
    assert!(!mid, "it claps at nobody as it lies there");
}

#[test]
fn a_clap_has_every_outcome() {
    let mut seen = [0usize; 7];
    for (i, other) in ["TRUMPET", "TARGET DUMMY", "HORN", "SNARE DRUM", "ACCORDION", "TROMBONE"]
        .iter()
        .enumerate()
    {
        for seed in 0..4 {
            let s = fought(other, 10 * i as u64 + seed, 30.0, None);
            for e in s.all("dk_clap") {
                seen[e.i(7) as usize] += 1;
            }
            if seen[4] > 0 && s.all("dk_tok").is_empty() && s.all("dk_clap").iter().any(|e| e.i(7) == 4) {
                panic!("popped up, but never on its hat");
            }
        }
    }
    for (i, what) in ["miss", "coin", "pancake", "soap", "hat"].iter().enumerate() {
        assert!(seen[i] > 2, "{what}: {} of {seen:?}", seen[i]);
    }
}

#[test]
fn nobody_leaves_the_ring_or_jumps() {
    for (i, other) in ["TRUMPET", "HORN", "PICCOLO", "TROMBONE", "VIOLIN", "OBOE"]
        .iter()
        .enumerate()
    {
        for slot in [None, Some(Slot::Unlock1), Some(Slot::Unlock2), Some(Slot::Low)] {
            let s = fought(other, 40 + i as u64, 14.0, slot);
            assert!(s.out <= 3.0, "{other} {slot:?}: {} from the middle", s.out);
            assert!(s.jump[0] < 0.35, "{other} {slot:?}: it jumped {}", s.jump[0]);
            assert!(s.jump[1] < 0.9, "{other} {slot:?}: the enemy jumped {}", s.jump[1]);
        }
    }
}

#[test]
fn head_empty_marches_them_into_its_arms_or_past_them() {
    let (mut had, mut past) = (0, 0);
    for seed in 0..24 {
        let s = fought("TRUMPET", seed, 13.0, Some(Slot::Unlock1));
        let Some(snap) = s.all("dka_snap").first().copied() else {
            continue;
        };
        assert!(s.in_bar(snap.t).abs() < 0.08, "the snap is on the first beat of a bar");
        assert!(s.all("dka_step").len() >= 5 && !s.all("dka_bump").is_empty());
        assert!(!s.all("dka_end").is_empty(), "it is over");
        if snap.i(6) == 1 {
            had += 1;
            assert_eq!(s.hits("snap"), 1);
        } else {
            past += 1;
            assert_eq!((s.hits("snap"), s.hits("pop")), (0, 1));
        }
    }
    assert!(had >= 12 && past >= 1, "{had} in its arms, {past} past them");
}

#[test]
fn hat_trick_plays_the_ring_and_ends_with_both_sticks() {
    let mut on = 0;
    for seed in 0..8 {
        let s = fought("TRUMPET", seed, 13.0, Some(Slot::Unlock2));
        let start = s.all("dkb_start")[0].t;
        let at = |t: f64| (t - start) / s.beat;
        let strokes = s.all("dkb_hit");
        assert_eq!(strokes.len(), 4);
        for (e, b) in strokes.iter().zip(hat::STROKES) {
            assert!((at(e.t) - b).abs() < 0.08);
            on += usize::from(e.i(6) < 2);
        }
        assert_eq!(s.all("dkb_tap").len(), hat::TAPS);
        let boom = s.all("dkb_boom")[0];
        assert!((at(boom.t) - hat::BOOM).abs() < 0.08 && s.in_bar(boom.t).abs() < 0.08);
        assert!(!s.all("dkb_end").is_empty());
    }
    assert!(on >= 12, "{on} of 32 strokes came near them");
}

#[test]
fn the_applause_wakes_somebody_bigger_once() {
    let mut full = 0;
    for seed in 0..8 {
        let s = fought("TRUMPET", seed, 13.0, Some(Slot::Low));
        let start = s.all("dkc_start")[0].t;
        let crash = s.all("dkc_crash");
        assert_eq!(crash.len(), 1);
        assert!(((crash[0].t - start) / s.beat - applause::CRASH).abs() < 0.08);
        assert_eq!(s.hits("crash") + s.hits("edge"), 1);
        full += s.hits("crash");
        assert!(!s.all("dkc_end").is_empty());
        let key = s.all("dk_key");
        assert!(key.iter().any(|e| e.i(4) == 3), "the finger turns the key");
    }
    assert!(full >= 5, "{full} of 8 full on");
}

#[test]
#[ignore = "prints numbers"]
fn numbers() {
    let names = std::env::var("AGAINST").unwrap_or_else(|_| {
        "CLARINET,TRUMPET,CELLO,VIOLIN,PICCOLO,PIANO,HARP,TUBA,BASSOON,BASS DRUM,TIMPANI,ORGAN".into()
    });
    let secs: f64 = std::env::var("SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(45.0);
    println!(
        "{:22} claps miss coin panc soap  hat rnd clng hoop hit | topl slow LV2 LV3 LOW | held% foe  wins   ko",
        ""
    );
    for name in names.split(',') {
        let p = pair(name);
        let (mut out, mut n, mut wins, mut ko, mut held, mut steps) =
            ([0usize; 7], BTreeMap::new(), 0, 0.0, 0usize, 0usize);
        let seeds = 12;
        for seed in 0..seeds {
            let mut setup = rework(&p, seed, FORM);
            let forms = Value::List(vec![
                Value::Int(FORM),
                Value::Int(crate::brain::starter::latest_form(name)),
            ]);
            setup
                .rules
                .apply(&BTreeMap::from([("forms".to_string(), forms)]))
                .unwrap();
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let zero = f.rules.t_fight;
            while f.t < zero + secs && f.winner.is_none() && f.balls[0].hp > 0.0 && f.balls[1].hp > 0.0 {
                sched.step(&mut f);
                steps += 1;
                held += usize::from(f.brain.drumkit[0].foe.is_some_and(|p| p.whole));
            }
            wins += usize::from(f.balls[1].hp < f.balls[0].hp);
            ko += f.t - zero;
            for e in &f.events {
                if e.kind == "dk_clap" {
                    out[e.i(7) as usize] += 1;
                }
                *n.entry(e.kind.clone()).or_insert(0usize) += 1;
            }
        }
        let g = |k: &str| *n.get(k).unwrap_or(&0) as f64 / seeds as f64;
        let all: usize = out.iter().sum();
        let pc = |i: usize| 100.0 * out[i] as f64 / all.max(1) as f64;
        println!(
            "{name:22} {:5.1} {:4.0} {:4.0} {:4.0} {:4.0} {:4.0} {:3.0} {:4.0} {:4.1} {:3.1} | {:4.1} {:4.1} {:3.1} {:3.1} {:3.1} | {:4.0}% {:3}/{seeds} {:5.1}",
            all as f64 / seeds as f64,
            pc(0),
            pc(1),
            pc(2),
            pc(3),
            pc(4),
            pc(5),
            pc(6),
            g("dk_hoop"),
            g("dk_hooped"),
            g("dk_topple"),
            g("dk_slow"),
            g("dka_start"),
            g("dkb_start"),
            g("dkc_start"),
            100.0 * held as f64 / steps as f64,
            wins,
            ko / seeds as f64
        );
    }
}

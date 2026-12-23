//! Scripted fights for the BASS DRUM's second form: its plays keep the beat, the enemy stays in the ring but for the net, each special from start
//! to end, and the steamroller of form 1 is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The BASS DRUM and an opponent from the rosters.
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

/// A rework fight with the BASS DRUM (left) in the form `form`.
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

/// `secs` of a fight against `other`; with `slot`, that special is fired at 4 s.
fn fought(other: &str, seed: u64, secs: f64, slot: Option<Slot>) -> (Vec<Event>, f64) {
    let p = pair(other);
    let mut f = testing::fight(&rework(&p, seed, FORM), false);
    let mut sched = Schedule::new(&mut f);
    let mut slot = slot;
    while f.t < secs {
        if f.t >= 4.0
            && let Some(s) = slot.take()
        {
            abilities::trigger(&mut f, 0, s);
        }
        sched.step(&mut f);
    }
    let beat = f.rules.beat;
    (f.events, beat)
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn hits(events: &[Event], how: &str) -> usize {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.who() == Some(0) && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .count()
}

/// Whether `t` is on a beat, or on half of one.
fn on_the_grid(t: f64, beat: f64, step: f64) -> bool {
    let b = t / beat / step;
    (b - b.round()).abs() * beat * step < 0.03
}

#[test]
fn only_a_reworked_bass_drum_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(
        ready(&rework(&p, 1, FORM)),
        (true, false),
        "the opponent is no bass drum"
    );
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
}

#[test]
fn the_steamroller_fights_as_it_always_did() {
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, 1), false);
    let mut sched = Schedule::new(&mut f);
    while f.t < 20.0 {
        sched.step(&mut f);
    }
    assert!(
        f.events.iter().all(|e| !e.kind.starts_with("bd")),
        "nothing of its second form"
    );
    assert!(hits(&f.events, "roll") > 0, "it rolls");
}

#[test]
fn a_play_is_a_trap_a_foot_down_a_kick_and_an_answer_each_a_beat_after_the_other() {
    let (ev, beat) = fought("TRUMPET", 3, 25.0, None);
    let plays = seen(&ev, "bd_play");
    assert!(plays.len() > 2, "{} plays", plays.len());
    for e in &plays {
        let (plant, kick, knows) = (e.f(9), e.f(10), e.f(11));
        assert!(on_the_grid(plant, beat, 1.0), "the foot is down on a beat: {plant}");
        assert!((kick - plant - beat).abs() < 0.03 && (knows - kick - beat).abs() < 0.03);
        // the spot is in the ring, and in front of the goal
        assert!(e.f(5).abs().max(e.f(6).abs()) < 2.5, "the spot is in the ring");
    }
    // the first kick of a fight is a goal, and it counts
    assert_eq!(seen(&ev, "bd_in")[0].i(6), 1);
    let scores = seen(&ev, "bd_score");
    for (n, e) in scores.iter().enumerate() {
        assert_eq!(e.i(3), n as i64 + 1, "one goal at a time");
    }
    assert!(hits(&ev, "kick") >= scores.len());
}

#[test]
fn it_never_misses_twice_running_unless_it_is_hit() {
    for seed in 1..=6 {
        let (ev, _) = fought("TARGET DUMMY", seed, 45.0, None);
        let mut missed = false;
        for e in &ev {
            let hit_first = e.kind == "bd_air" && e.i(5) == 1;
            match e.kind.as_str() {
                "bd_in" => missed = false,
                "bd_wide" | "bd_air" | "bd_bonk" => {
                    assert!(!missed || hit_first, "seed {seed}: two misses running at {}", e.t);
                    missed = true;
                }
                _ => {}
            }
        }
        assert!(seen(&ev, "bd_in").len() > 3, "seed {seed}: it scores");
    }
}

#[test]
fn the_goal_changes_ends_with_every_goal() {
    let (ev, _) = fought("TARGET DUMMY", 2, 40.0, None);
    let ends: Vec<i64> = seen(&ev, "bd_in").iter().map(|e| e.i(5)).collect();
    assert!(ends.len() > 2);
    for w in ends.windows(2) {
        assert_ne!(w[0], w[1], "{ends:?}");
    }
}

#[test]
fn foul_play_shows_a_yellow_and_then_a_red() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let mut sched = Schedule::new(&mut f);
    let mut fired = [false; 2];
    while f.t < 26.0 {
        for (i, at) in [4.0, 15.0].into_iter().enumerate() {
            if f.t >= at && !fired[i] && !special(&f, 0) {
                fired[i] = true;
                abilities::trigger(&mut f, 0, Slot::Unlock1);
            }
        }
        sched.step(&mut f);
    }
    let cards: Vec<i64> = seen(&f.events, "bdf_slap").iter().map(|e| e.i(5)).collect();
    assert!(cards.len() >= 2 && cards[..2] == [0, 1], "{cards:?}");
    assert_eq!(hits(&f.events, "card"), cards.len(), "each card lands");
    assert_eq!(seen(&f.events, "bdf_end").len(), seen(&f.events, "bdf_start").len());
}

#[test]
fn drum_head_goes_up_onto_the_glass_and_down() {
    let (ev, beat) = fought("TARGET DUMMY", 1, 12.0, Some(Slot::Unlock2));
    let at = |kind: &str| seen(&ev, kind).first().unwrap_or_else(|| panic!("no {kind}")).t;
    let t0 = at("bdh_start");
    for (kind, b) in [
        ("bdh_chip", head::CHIP),
        ("bdh_boom", head::BOOM),
        ("bdh_splat", head::SPLAT),
        ("bdh_land", head::LAND),
        ("bdh_end", head::END),
    ] {
        assert!((at(kind) - t0 - b * beat).abs() < 0.06, "{kind}");
    }
    for how in ["chip", "header", "splat", "drop"] {
        assert_eq!(hits(&ev, how), 1, "{how}");
    }
}

#[test]
fn sudden_death_ends_with_the_enemy_as_the_o() {
    let (ev, beat) = fought("TARGET DUMMY", 1, 14.0, Some(Slot::Low));
    let at = |kind: &str| seen(&ev, kind).first().unwrap_or_else(|| panic!("no {kind}")).t;
    let t0 = at("bds_start");
    assert_eq!(seen(&ev, "bds_grow").len(), 3, "the boot grows three times");
    for (kind, b) in [
        ("bds_plant", penalty::PLANT),
        ("bds_kick", penalty::KICK),
        ("bds_gone", penalty::GONE),
        ("bds_o", penalty::THE_O),
        ("bds_end", penalty::END),
    ] {
        assert!((at(kind) - t0 - b * beat).abs() < 0.06, "{kind}");
    }
    assert_eq!((hits(&ev, "penalty"), hits(&ev, "the_o")), (1, 1));
    // the shot is taken for show: only the last blow of it may end a fight
    assert!(seen(&ev, "ko").iter().all(|e| e.t >= at("bds_o") - 1e-6));
}

#[test]
fn a_leg_starts_where_it_starts_and_ends_where_it_ends() {
    for how in [How::Even, How::Ease, How::Out, How::In] {
        let mut leg = Leg::floor([1.0, 0.5], [-1.0, 2.0], 3.0, 4.0, how);
        leg.bow = 0.6;
        for (t, p) in [(2.0, leg.a), (3.0, leg.a), (4.0, leg.b), (9.0, leg.b)] {
            let q = leg.at(t);
            assert!((q[0] - p[0]).abs() + (q[1] - p[1]).abs() < 1e-9, "{how:?} at {t}");
        }
    }
    assert_eq!(Leg::still([0.3, 0.4], 1.0).at(5.0), [0.3, 0.4]);
}

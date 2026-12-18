//! Scripted fights for the Violin's second form: the stroke and its wave, the slingshot, the tremolo storm, SCREECH's
//! lap and clash, and that the starter Violin is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::specials::{LAP_SPEED, SLING_SPEED, TREM_SPEED};
use super::*;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// VIOLIN and an opponent from the rosters.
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
    [find("VIOLIN"), find(other)]
}

/// A rework fight with the VIOLIN (left) in the form `form`.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(form), Value::Int(1)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(1)),
            ("forms".to_string(), forms),
        ]))
        .unwrap();
    setup
}

/// Puts the two balls down, at rest.
fn place(f: &mut Fight, me: V2, enemy: V2) {
    f.balls[0].p = me;
    f.balls[0].v = [0.0, 0.0];
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// The form's own steps for `secs`, with the enemy held at `enemy`. Nothing else moves a ball here.
fn run(f: &mut Fight, secs: f64, enemy: V2) {
    let dt = f.rules.dt;
    for _ in 0..(secs / dt).round() as usize {
        f.balls[1].p = enemy;
        f.balls[1].v = [0.0, 0.0];
        step(f, 0, dt);
        f.t += dt;
    }
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
}

fn of_kind<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn count(events: &[Event], kind: &str) -> usize {
    of_kind(events, kind).len()
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        Value::Int(i) => *i as f64,
        other => panic!("{other:?} is not a number"),
    }
}

/// What a hit took, against what the form's number gives in this fight.
fn took(f: &Fight, hit: &Event, dmg: f64) {
    assert!(
        (num(&hit.fields[2]) - dmg * f.rules.dmg_scale).abs() < 1e-9,
        "{:?}",
        hit.fields
    );
}

/// The waves of one style.
fn waves(events: &[Event], style: i64) -> Vec<&Event> {
    of_kind(events, "vl_wave")
        .into_iter()
        .filter(|e| e.fields[6] == Value::Int(style))
        .collect()
}

#[test]
fn only_a_reworked_violin_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false), "the opponent is no violin");
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&rework(&p, 1, FORM + 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form("VIOLIN"), FORM);
    // the three moves this form replaces are the roster's, in their slots
    assert_eq!(p[0].unlock1.kind, AbilityKind::Arc);
    assert_eq!(p[0].unlock2.kind, AbilityKind::Haste);
    assert_eq!(p[0].low.kind, AbilityKind::Wave);
}

#[test]
fn the_starter_violin_fights_as_it_always_did() {
    // a whole fight in form 1 spins its bow and never bows a rope
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, 1), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(f.events.iter().all(|e| !e.kind.starts_with("vl_")));
}

#[test]
fn a_second_form_fight_bows_the_ropes() {
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, FORM), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(count(&f.events, "vl_stroke") > 3 && count(&f.events, "vl_wave") > 3);
    assert!(!hits(&f.events, "wave").is_empty());
}

#[test]
fn a_stroke_lasts_a_beat_and_a_quarter_and_its_wave_crosses_only_the_bowed_lane() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let (beat, lim) = (f.rules.beat, f.rules.a - f.rules.r);
    // on the left rope where its stroke starts, the enemy across the ring
    let enemy = [1.0, 0.5];
    place(&mut f, [-lim, enemy[1] - 0.5 * STROKE_LEN], enemy);
    run(&mut f, 1.25 * beat + 0.2, enemy);
    let strokes = of_kind(&f.events, "vl_stroke");
    assert_eq!(strokes.len(), 1);
    assert!((num(&strokes[0].fields[5]) - 1.25 * beat).abs() < 1e-9);
    let w = waves(&f.events, 0);
    assert_eq!(w.len(), 1, "the note leaves at the end of the stroke");
    let (lo, hi) = (num(&w[0].fields[3]), num(&w[0].fields[4]));
    assert!(hi - lo <= STROKE_LEN + 1e-9 && lo - 0.3 < enemy[1] && enemy[1] < hi + 0.3);
    assert_eq!(num(&w[0].fields[5]), WAVE_SPEED);
    // the wave reaches the enemy and throws it at the far rope
    run(&mut f, 1.6, enemy);
    let wave = hits(&f.events, "wave");
    assert!(!wave.is_empty());
    took(&f, wave[0], DMG_WAVE);
    assert!(f.flick.rope[0].is_some());
    // an enemy out of the lane is not touched by a wave already on its way
    let mut g = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut g);
    place(&mut g, [-lim, enemy[1] - 0.5 * STROKE_LEN], enemy);
    run(&mut g, 1.25 * beat + 0.02, enemy);
    let w = waves(&g.events, 0);
    let away = [1.0, if num(&w[0].fields[3]) > 0.0 { -3.0 } else { 3.6 }];
    run(&mut g, 1.0, away);
    assert!(hits(&g.events, "wave").is_empty());
}

#[test]
fn the_slingshot_runs_into_the_rope_behind_and_rams_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let enemy = [2.0, 0.3];
    place(&mut f, [-1.0, 0.0], enemy);
    abilities::trigger(&mut f, 0, Slot::Unlock1);
    run(&mut f, 3.0, enemy);
    assert_eq!(count(&f.events, "vl_sling_wind"), 1);
    let sling = of_kind(&f.events, "vl_sling");
    assert_eq!(sling.len(), 1);
    // fired off the rope behind it (the left one), toward the enemy, at the sling's speed
    assert!(num(&sling[0].fields[1]) < -2.0 && num(&sling[0].fields[3]) > 0.0);
    assert_eq!(num(&sling[0].fields[5]), SLING_SPEED);
    let rams = hits(&f.events, "sling");
    assert_eq!(rams.len(), 1, "one ram at most");
    took(&f, rams[0], specials_dmg::SLING);
    // the special is over: no second flight
    run(&mut f, 2.0, enemy);
    assert_eq!(count(&f.events, "vl_sling"), 1);
}

#[test]
fn the_tremolo_storm_saws_for_its_length_and_ripples_follow_the_enemy() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let lim = f.rules.a - f.rules.r;
    let enemy = [1.5, 0.0];
    place(&mut f, [-lim, 0.0], enemy);
    abilities::trigger(&mut f, 0, Slot::Unlock2);
    run(&mut f, 5.0, enemy);
    let on = of_kind(&f.events, "vl_trem");
    let end = of_kind(&f.events, "vl_trem_end");
    assert_eq!((on.len(), end.len()), (1, 1));
    let dur = num(&on[0].fields[4]);
    assert!((dur - 3.0).abs() < 1e-9, "TREMOLO lasts three seconds");
    assert!((end[0].t - on[0].t - dur).abs() <= f.rules.dt + 1e-9);
    let ripples = waves(&f.events, 1);
    assert!(ripples.len() >= 20, "{} ripples", ripples.len());
    assert!(ripples.iter().all(|w| num(&w.fields[5]) == TREM_SPEED));
    let rippled: Vec<_> = hits(&f.events, "wave");
    assert!(!rippled.is_empty());
    took(&f, rippled[0], specials_dmg::TREM);
}

#[test]
fn screech_laps_all_four_ropes_and_clashes_only_near_the_middle() {
    let p = pair("TARGET DUMMY");
    let clash = |enemy: V2| {
        let mut f = testing::fight(&rework(&p, 1, FORM), false);
        let _sched = Schedule::new(&mut f);
        let lim = f.rules.a - f.rules.r;
        place(&mut f, [-lim, -lim], enemy);
        abilities::trigger(&mut f, 0, Slot::Low);
        run(&mut f, 6.0, enemy);
        f
    };
    let f = clash([0.0, 0.3]);
    assert_eq!(count(&f.events, "vl_lap"), 1);
    let closed = of_kind(&f.events, "vl_close")[0].t;
    let legs = of_kind(&f.events, "vl_stroke").iter().filter(|e| e.t <= closed).count();
    assert_eq!(legs, 4, "one leg on each rope");
    let walls = waves(&f.events, 2);
    assert_eq!(walls.len(), 4, "all four ropes sound");
    assert!(walls.iter().all(|w| num(&w.fields[5]) == LAP_SPEED));
    let meet = of_kind(&f.events, "vl_meet")[0].t;
    let at_meet: Vec<_> = hits(&f.events, "wave")
        .into_iter()
        .filter(|h| (h.t - meet).abs() < 1e-9)
        .collect();
    assert_eq!(at_meet.len(), 1, "the clash");
    took(&f, at_meet[0], specials_dmg::MEET);
    assert_eq!(count(&f.events, "vl_meet_hit"), 1);
    // in a corner the clash does not reach
    let f = clash([2.9, 2.9]);
    assert_eq!(count(&f.events, "vl_meet"), 1);
    assert_eq!(count(&f.events, "vl_meet_hit"), 0);
}

/// The specials' damage numbers, as the tests see them.
mod specials_dmg {
    use super::TUNE;
    pub const SLING: f64 = 8.0 * TUNE;
    pub const TREM: f64 = 0.8 * TUNE;
    pub const MEET: f64 = 6.0 * TUNE;
}

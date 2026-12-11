//! Scripted fights for the SUB-CONTRABASS SAX: the cone of 26 HERTZ, when and where TIMBER falls, the ropes that
//! bite only while it plays, the calm patch of 13 METRES, the end of WORLD RECORD, and the lane and the HP gate of
//! 164 YEARS.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The sax and an opponent from the rosters.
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

/// A rework fight with the sax on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    setup
}

/// Puts the two balls down, at rest, with the bell aimed along `th`.
fn place(f: &mut Fight, sax: V2, th: f64, enemy: V2) {
    f.balls[0].p = sax;
    f.balls[0].v = [0.0, 0.0];
    f.balls[0].th = th;
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// The sax's own step for `beats` beats, with nothing else of the fight moving.
fn run(f: &mut Fight, beats: f64) {
    let dt = f.rules.dt;
    for _ in 0..(beats * f.rules.beat / dt).ceil() as usize {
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

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

#[test]
fn a_sax_is_on_in_every_fight_and_nobody_else_is() {
    let p = pair("TARGET DUMMY");
    let f = testing::fight(&rework(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no sax");
    assert!(on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    // it was a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
}

#[test]
fn hertz_hits_inside_its_cone_and_not_outside() {
    let p = pair("TARGET DUMMY");
    // in front of the bell, further than TIMBER reaches: all four fronts land
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [3.4, 0.0]);
    beat(&mut f, 0, 0);
    assert_eq!(seen(&f.events, "fx_aim").len(), 1, "a far enemy gets 26 HERTZ");
    assert!(seen(&f.events, "fx_timber").is_empty());
    run(&mut f, 8.0);
    assert_eq!(seen(&f.events, "fx_front").len(), FRONTS as usize);
    assert_eq!(hits(&f.events, "front").len(), FRONTS as usize);

    // behind the bell: the bell only creeps while it winds up, so the cone never reaches it
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [-3.4, 0.1]);
    beat(&mut f, 0, 0);
    run(&mut f, 8.0);
    assert_eq!(seen(&f.events, "fx_front").len(), FRONTS as usize);
    assert!(hits(&f.events, "front").is_empty(), "outside the cone nothing lands");
}

#[test]
fn hertz_starts_only_on_every_fourth_beat_and_not_while_its_body_is_taken() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [3.4, 0.0]);
    for kb in 1..4 {
        beat(&mut f, 0, kb);
    }
    assert!(seen(&f.events, "fx_aim").is_empty());
    beat(&mut f, 0, 4);
    assert_eq!(seen(&f.events, "fx_aim").len(), 1);
    // the volley is still under way on the next fourth beat
    beat(&mut f, 0, 8);
    assert_eq!(seen(&f.events, "fx_aim").len(), 1);
}

#[test]
fn timber_falls_only_on_a_near_enemy_and_only_along_its_locked_lane() {
    let p = pair("TARGET DUMMY");
    // just outside its distance: no fall
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [TIMBER_CLOSE + 0.05, 0.0]);
    beat(&mut f, 0, 0);
    assert!(seen(&f.events, "fx_timber").is_empty());

    // inside it, and standing still: the horn lands on it, and the sax gets up where its bell fell
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-2.0, 0.0], 1.0, [0.0, 0.0]);
    beat(&mut f, 0, 0);
    assert_eq!(seen(&f.events, "fx_timber").len(), 1);
    assert!(seen(&f.events, "fx_aim").is_empty());
    run(&mut f, TIMBER_BEATS[3] + 0.1);
    assert_eq!(hits(&f.events, "timber").len(), 1);
    let at = f.balls[0].p;
    assert!(
        (at[0] - (TIMBER_LEN - 0.3 - 2.0)).abs() < 1e-6 && at[1].abs() < 1e-6,
        "{at:?}"
    );
    assert!(f.brain.subsax[0].timber.is_none(), "it is up again");

    // an enemy that steps out of the lane after the lock is missed
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [2.0, 0.0]);
    beat(&mut f, 0, 0);
    run(&mut f, TIMBER_BEATS[0] + 0.05);
    assert_eq!(seen(&f.events, "timber_lock").len(), 1);
    f.balls[1].p = [2.0, TIMBER_HALF + 0.5];
    run(&mut f, TIMBER_BEATS[3]);
    assert_eq!(seen(&f.events, "timber").len(), 1, "it fell");
    assert!(hits(&f.events, "timber").is_empty(), "beside the lane it misses");
}

#[test]
fn the_ropes_bite_only_while_it_plays() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    // the enemy leans on the rope behind the sax, out of its cone
    let lim = f.rules.a - f.rules.r;
    place(&mut f, [0.0, 0.0], 0.0, [-lim, 0.0]);
    run(&mut f, 4.0);
    assert!(hits(&f.events, "hum").is_empty(), "a silent sax leaves the ropes alone");
    beat(&mut f, 0, 0);
    run(&mut f, 2.0);
    assert_eq!(seen(&f.events, "fx_hum").len(), 1, "one hum for the whole volley");
    assert_eq!(hits(&f.events, "hum").len(), 1);
    assert_eq!(seen(&f.events, "hum_hit").len(), 1);
    assert!(f.balls[1].v[0] > 0.0, "it is thrown off the rope, into the ring");
    // long after the last note the ropes are quiet again
    run(&mut f, 6.0);
    let n = hits(&f.events, "hum").len();
    run(&mut f, 4.0);
    assert_eq!(hits(&f.events, "hum").len(), n);
}

#[test]
fn thirteen_metres_spares_the_calm_patch() {
    let p = pair("TARGET DUMMY");
    for (far, hurt) in [(FAR_R - 0.3, false), (FAR_R + 0.3, true)] {
        let mut f = testing::fight(&rework(&p, 1), false);
        let _sched = Schedule::new(&mut f);
        place(&mut f, [0.0, 0.0], 0.0, [far, 0.0]);
        let cfg = f.balls[0].cfg;
        assert!(fire(&mut f, 0, &cfg.unlock1));
        assert_eq!(seen(&f.events, "far").len(), 1);
        run(&mut f, FAR_BEATS + 1.0);
        assert_eq!(seen(&f.events, "fx_tick").len(), 12, "one shake an 8th for six beats");
        let n = hits(&f.events, "rumble").len();
        if hurt {
            assert_eq!(n, 12, "past the calm patch every shake lands");
        } else {
            assert_eq!(n, 0, "beside the sax the floor is calm");
        }
        assert!(f.brain.subsax[0].far.is_none(), "it ends");
    }
}

#[test]
fn world_record_grows_it_and_ends() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [3.4, 0.0]);
    // a volley under way is cut short
    beat(&mut f, 0, 0);
    let cfg = f.balls[0].cfg;
    assert!(fire(&mut f, 0, &cfg.unlock2));
    let big = (f.rules.r * RECORD_X).min(RECORD_MAX);
    assert_eq!(f.balls[0].rad, Some(big));
    assert_eq!(f.balls[0].mass, Some(RECORD_MASS));
    assert!(f.brain.subsax[0].volley.is_none());
    // no main attack starts while it is record size
    beat(&mut f, 0, 4);
    assert_eq!(seen(&f.events, "fx_aim").len(), 1);
    run(&mut f, RECORD_BEATS + 0.1);
    assert_eq!(seen(&f.events, "record_end").len(), 1);
    assert_eq!((f.balls[0].rad, f.balls[0].mass), (None, None));
    assert!(f.brain.subsax[0].record.is_none());
}

#[test]
fn another_fighter_gets_nothing_from_the_sax_specials() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let cfg = f.balls[0].cfg;
    for ab in [&cfg.unlock1, &cfg.unlock2, &cfg.low] {
        assert!(!fire(&mut f, 1, ab));
    }
    let n = f.events.len();
    crate::abilities::trigger_quiet(&mut f, 1, &cfg.unlock2);
    assert_eq!(f.events.len(), n);
    assert_eq!(f.balls[1].rad, None);
}

#[test]
fn the_years_are_built_only_down_their_lane() {
    let p = pair("TARGET DUMMY");
    // an enemy that stands still: the lane turns onto it, locks, and the horn is built on it
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [3.0, 1.0]);
    let cfg = f.balls[0].cfg;
    assert!(fire(&mut f, 0, &cfg.low));
    run(&mut f, YEARS_BEATS + 0.1);
    assert_eq!(seen(&f.events, "years_lock").len(), 1);
    assert_eq!(seen(&f.events, "built").len(), 1);
    assert_eq!(hits(&f.events, "years").len(), 1);
    assert!(f.balls[1].stun > 0.0);

    // one that leaves the lane after the lock is missed
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [3.0, 0.0]);
    assert!(fire(&mut f, 0, &cfg.low));
    run(&mut f, YEARS_BEATS - YEARS_LOCK + 0.1);
    assert_eq!(seen(&f.events, "years_lock").len(), 1);
    f.balls[1].p = [3.0, YEARS_HALF + 0.6];
    run(&mut f, YEARS_LOCK + 0.1);
    assert_eq!(seen(&f.events, "built").len(), 1);
    assert!(
        hits(&f.events, "years").is_empty(),
        "beside the lane nothing is built on it"
    );
}

#[test]
fn the_years_come_only_at_low_health() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..600 {
        sched.step(&mut f);
    }
    assert!(seen(&f.events, "years").is_empty(), "at full health it never starts");
    f.balls[0].hp = f.rules.low_hp - 1.0;
    // it starts on a beat, once the fight's pacing lets a special start
    let mut n = 0;
    while seen(&f.events, "years").is_empty() {
        sched.step(&mut f);
        n += 1;
        assert!(n < 2000, "164 YEARS never started");
    }
    assert_eq!(seen(&f.events, "years").len(), 1);
    let named = f
        .events
        .iter()
        .any(|e| e.kind == "ability" && e.fields.contains(&Value::Str("164 YEARS".to_string())));
    assert!(named, "it is announced by its name");
}

#[test]
fn a_stride_a_beat_and_a_footfall_that_stomps() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    for _ in 0..(8.0 * beat / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    let steps = seen(&f.events, "fx_step").len();
    assert!((1..=9).contains(&steps), "at most one footfall a beat: {steps}");
    // a fight without brains has no footwork of its own, so no footfalls
    let mut f = testing::fight(&testing::bare_setup(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(8.0 * beat / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(seen(&f.events, "fx_step").is_empty());
}

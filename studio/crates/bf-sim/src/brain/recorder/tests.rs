//! The BASS RECORDER's own tests.
use std::collections::BTreeMap;

use bf_core::event::Value;

use super::*;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The recorder and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    let find = |name: &str| all.iter().find(|f| f.name == name).expect("in the rosters").clone();
    [find(NAME), find(other)]
}

/// Steps a rework fight against `other` for `secs` and hands it to `look` after every step.
fn play(other: &str, seed: u64, secs: f64, mut look: impl FnMut(&mut Fight)) {
    let p = pair(other);
    let mut setup = testing::bare_setup(&p, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(secs * 120.0) as usize {
        sched.step(&mut f);
        look(&mut f);
    }
}

/// The tune is Hot Cross Buns: three notes, three notes, eight, three.
#[test]
fn the_tune_is_hot_cross_buns() {
    let bar = |b: usize| TUNE[b * 8..b * 8 + 8].iter().flatten().copied().collect::<Vec<_>>();
    assert_eq!(bar(0), [2, 1, 0]);
    assert_eq!(bar(1), [2, 1, 0]);
    assert_eq!(bar(2), [0, 0, 0, 0, 1, 1, 1, 1]);
    assert_eq!(bar(3), [2, 1, 0]);
}

/// The tape is never longer than it may be, and ends at the enemy; every finite.
#[test]
fn the_tape_stays_on_the_enemy() {
    play("CLARINET", 3, 12.0, |f| {
        let s = &f.brain.recorder[0];
        if s.taping && s.tape.len() > 2 && f.t > f.rules.t_fight + 1.0 {
            assert!(length(&s.tape) <= TAPE + 1.5, "{} long", length(&s.tape));
            let end = s.tape.last().unwrap();
            assert!(geom::norm(geom::sub(*end, f.balls[1].p)) <= LAY + 0.05);
        }
    });
}

/// The three biggest hits are kept, the biggest first.
#[test]
fn the_chart_keeps_the_three_biggest() {
    let mut best = Vec::new();
    for dmg in [3.0, 9.0, 1.0, 13.0, 9.0, 10.0] {
        hits::remember(&mut best, hits::Hit { dmg, way: U });
    }
    assert_eq!(best.iter().map(|h| h.dmg).collect::<Vec<_>>(), [13.0, 10.0, 9.0]);
}

/// A take that lands lands on its note: most of the *do*s that hit do so within a sixteenth of the beat they are due.
#[test]
fn takes_land_on_the_beat() {
    let mut landed = Vec::new();
    let mut seen = 0;
    play("TARGET DUMMY", 2, 20.0, |f| {
        let s = &f.brain.recorder[0];
        for t in &s.landed[seen.min(s.landed.len())..] {
            landed.push((f.t - t) / f.rules.beat);
        }
        seen = s.landed.len();
    });
    assert!(landed.len() >= 4, "{} landed", landed.len());
    let good = landed.iter().filter(|d| d.abs() < 0.25).count();
    assert!(good * 10 >= landed.len() * 8, "{landed:?}");
}

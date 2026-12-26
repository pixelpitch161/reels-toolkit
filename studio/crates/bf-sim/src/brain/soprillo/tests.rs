//! Scripted fights for the SOPRILLO SAX: where the teleport lands and that it cuts once, the ring that snaps shut
//! once, the rope that fires it back, the eight beats of YOUR OWN SIZE, the ropes of SMALL WORLD closing and
//! opening again with the Soprillo circling inside, and the HP gate, the bounces and the one tally of 33
//! CENTIMETRES.

use std::collections::BTreeMap;

use bf_core::dmath::{PI, TAU};
use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Soprillo and an opponent from the rosters.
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

/// A rework fight with the Soprillo on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    setup
}

/// Puts the two balls down, at rest.
fn place(f: &mut Fight, sax: V2, enemy: V2) {
    f.balls[0].p = sax;
    f.balls[0].v = [0.0, 0.0];
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// The Soprillo's own step for `beats` beats, with nothing else of the fight moving.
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

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

#[test]
fn a_soprillo_is_on_in_every_fight_and_nobody_else_is() {
    let p = pair("TARGET DUMMY");
    let f = testing::fight(&rework(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no Soprillo");
    assert!(on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    // it was a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
}

#[test]
fn the_teleport_lands_past_the_enemy_inside_the_ropes_and_cuts_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-1.7, 0.0], [0.0, 0.0]);
    // early in a four-beat count it waits
    f.t = f.rules.t_fight + 0.2 * f.rules.beat;
    run(&mut f, 0.1);
    assert!(seen(&f.events, "fx_blink").is_empty());
    f.t = f.rules.t_fight + 0.6 * f.rules.beat;
    run(&mut f, 2.0);
    let blinks = seen(&f.events, "fx_blink");
    assert_eq!(blinks.len(), 1, "once in a four-beat count");
    let to = [num(blinks[0], 3), num(blinks[0], 4)];
    assert!(to[0] > 0.6, "it stands on the far side of the enemy: {to:?}");
    let lim = f.rules.a - f.brain.soprillo[0].rad + 1e-9;
    assert!(to[0].abs() <= lim && to[1].abs() <= lim);
    assert_eq!(f.balls[0].p, to);
    assert_eq!(
        hits(&f.events, "jab").len(),
        1,
        "it cuts the enemy on the way through, once"
    );

    // out of its range it stays where it is
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-2.6, -2.6], [2.0, 2.0]);
    f.t = f.rules.t_fight + 0.6 * f.rules.beat;
    run(&mut f, 2.0);
    assert!(seen(&f.events, "fx_blink").is_empty());

    // an enemy in a corner: wherever it lands, it lands inside the ropes with the enemy on its way
    for at in [[2.3, 2.3], [2.3, 0.0], [-2.2, 1.9], [1.0, -2.3]] {
        let mut f = testing::fight(&rework(&p, 1), false);
        let _sched = Schedule::new(&mut f);
        place(&mut f, [at[0] * 0.35, at[1] * 0.35], at);
        f.t = f.rules.t_fight + 0.6 * f.rules.beat;
        run(&mut f, 3.0);
        for b in seen(&f.events, "fx_blink") {
            let to = [num(b, 3), num(b, 4)];
            assert!(to[0].abs() <= lim && to[1].abs() <= lim, "{at:?}: it landed at {to:?}");
        }
        assert_eq!(
            hits(&f.events, "jab").len(),
            seen(&f.events, "fx_blink").len(),
            "{at:?}"
        );
    }
}

#[test]
fn a_closed_ring_snaps_shut_on_the_enemy_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    let mut n = 0;
    while hits(&f.events, "ring").is_empty() {
        sched.step(&mut f);
        n += 1;
        assert!(n < 12_000, "no ring ever closed on the still dummy");
    }
    // every ring that closed with the enemy inside hit it once, and no other did
    let shut = seen(&f.events, "ring_snap").iter().filter(|e| num(e, 4) == 1.0).count();
    assert_eq!(hits(&f.events, "ring").len(), shut);
    assert!(!seen(&f.events, "fx_lap").is_empty() && !seen(&f.events, "fx_lap_pt").is_empty());
}

#[test]
fn a_rope_fires_it_back_at_the_enemy() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [2.3, 0.0], [0.0, 0.0]);
    // early in a four-beat count, so no teleport moves it first
    f.t = f.rules.t_fight + 4.1 * f.rules.beat;
    let dt = f.rules.dt;
    // a rope it only brushes does nothing
    step(&mut f, 0, dt);
    f.ev("rope", 0, vec![iv(0), iv(1), fv(2.3), fv(0.0), fv(3.0)]);
    step(&mut f, 0, dt);
    assert!(seen(&f.events, "spring").is_empty());
    // knocked hard, the next rope is its springboard
    f.balls[0].boost = SPRING_KNOCK + 0.5;
    step(&mut f, 0, dt);
    f.ev("rope", 0, vec![iv(0), iv(1), fv(2.3), fv(0.0), fv(6.0)]);
    step(&mut f, 0, dt);
    assert_eq!(seen(&f.events, "spring").len(), 1);
    assert!(f.balls[0].held, "the rope holds it while it stretches");
    run(&mut f, 4.0);
    assert_eq!(seen(&f.events, "spring_end").len(), 1);
    assert!(!f.balls[0].held);
    assert_eq!(hits(&f.events, "spring").len(), 1, "it goes through the enemy once");
    let end = seen(&f.events, "spring_end")[0];
    assert!(
        num(end, 1) < 0.0,
        "and out the other side: it stopped at x = {}",
        num(end, 1)
    );
}

#[test]
fn your_own_size_shrinks_a_near_enemy_for_eight_beats() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-1.5, 0.0], [1.0, 0.0]);
    f.t = f.rules.t_fight + 4.6 * f.rules.beat;
    let cfg = f.balls[0].cfg;
    let full = f.balls[1].rad;
    assert!(fire(&mut f, 0, &cfg.unlock1));
    assert_eq!(seen(&f.events, "fx_shrink").len(), 1);
    run(&mut f, SHRINK_WIND + 0.1);
    assert_eq!(hits(&f.events, "shrink").len(), 1);
    assert_eq!(f.balls[1].rad, Some(f.rules.r * SHRINK_X));
    assert!(
        f.balls[0].resting && (f.balls[0].guard - FRAIL * SHRINK_WEAK).abs() < 1e-9,
        "a shrunk enemy hits like its size"
    );
    run(&mut f, SHRINK_BEATS - 0.5);
    assert!(seen(&f.events, "shrink_end").is_empty());
    run(&mut f, 0.6);
    assert_eq!(seen(&f.events, "shrink_end").len(), 1);
    assert_eq!(f.balls[1].rad, full);
    // it is frail: with the enemy its own size again, every hit on it counts double
    assert!(f.balls[0].resting && (f.balls[0].guard - FRAIL).abs() < 1e-9);

    // out of its reach nothing shrinks
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-2.6, -2.6], [2.6, 2.6]);
    f.t = f.rules.t_fight + 4.6 * f.rules.beat;
    assert!(fire(&mut f, 0, &cfg.unlock1));
    run(&mut f, SHRINK_WIND + 0.1);
    assert_eq!(seen(&f.events, "shrink").len(), 1);
    assert!(hits(&f.events, "shrink").is_empty());
    assert_eq!(f.balls[1].rad, full);
}

#[test]
fn small_world_closes_the_ropes_and_opens_them_again_and_it_circles_inside() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    for _ in 0..(4.0 * beat / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    let a0 = f.rules.a;
    let cfg = f.balls[0].cfg;
    assert!(fire(&mut f, 0, &cfg.unlock2));
    assert_eq!(seen(&f.events, "world").len(), 1);
    let (mut small, mut swept, mut last) = (a0, 0.0, None::<f64>);
    for _ in 0..((WORLD_CLOSE + WORLD_BEATS + WORLD_OPEN + 1.0) * beat / f.rules.dt) as usize {
        sched.step(&mut f);
        small = small.min(f.rules.a);
        let me = f.balls[0].p;
        assert!(
            me[0].abs() <= f.rules.a + 0.3 && me[1].abs() <= f.rules.a + 0.3,
            "it left the ropes: {me:?} with the ropes at {}",
            f.rules.a
        );
        if f.rules.a <= WORLD_A + 1e-6 {
            let th = dmath::atan2(me[1], me[0]);
            if let Some(l) = last {
                let mut d: f64 = th - l;
                if d > PI {
                    d -= TAU;
                } else if d < -PI {
                    d += TAU;
                }
                swept += d;
            }
            last = Some(th);
        }
    }
    assert!(
        (small - WORLD_A).abs() < 1e-6,
        "the ropes close to the small ring: {small}"
    );
    assert_eq!(seen(&f.events, "world_end").len(), 1);
    assert!((f.rules.a - a0).abs() < 1e-9, "and open again");
    assert!(f.brain.soprillo[0].world.is_none());
    let laps = swept.abs() / TAU;
    assert!(laps > 4.0, "it circles inside the closed ropes: {laps:.1} laps");
}

#[test]
fn another_fighter_gets_nothing_from_the_soprillos_specials() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let cfg = f.balls[0].cfg;
    for ab in [&cfg.unlock1, &cfg.unlock2, &cfg.low] {
        assert!(!fire(&mut f, 1, ab));
    }
    assert!(
        f.events
            .iter()
            .all(|e| !matches!(e.kind.as_str(), "fx_shrink" | "world" | "tiny"))
    );
}

#[test]
fn the_speck_comes_only_at_low_health_bounces_dozens_of_times_and_tallies_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..600 {
        sched.step(&mut f);
    }
    assert!(seen(&f.events, "tiny").is_empty(), "at full health it never starts");
    f.balls[0].hp = f.rules.low_hp - 1.0;
    let mut n = 0;
    while seen(&f.events, "tiny").is_empty() {
        sched.step(&mut f);
        n += 1;
        assert!(n < 2000, "33 CENTIMETRES never started");
    }
    let named = f
        .events
        .iter()
        .any(|e| e.kind == "ability" && e.fields.contains(&Value::Str("33 CENTIMETRES".to_string())));
    assert!(named, "it is announced by its name");
    let small = f.balls[0].rad.expect("it is a speck");
    assert!(small < 0.5 * f.brain.soprillo[0].rad);
    let mut n = 0;
    while seen(&f.events, "tiny_end").is_empty() {
        sched.step(&mut f);
        n += 1;
        assert!(n < 3000, "33 CENTIMETRES never ended");
    }
    let bounces = seen(&f.events, "fx_zip").len();
    assert!(bounces >= 30, "dozens of bounces: {bounces}");
    let marks = seen(&f.events, "mark").len();
    assert!(marks >= 10, "it marks the enemy on its passes: {marks}");
    assert_eq!(hits(&f.events, "zip").len(), marks);
    // every mark goes off in one hit
    assert_eq!(seen(&f.events, "marks_pop").len(), 1);
    assert_eq!(hits(&f.events, "tally").len(), 1);
    assert_eq!(seen(&f.events, "tiny").len(), 1);
    assert!(f.brain.soprillo[0].tiny.is_none());
}

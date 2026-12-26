//! Scripted fights for the SARRUSOPHONE: the bar of STOMP STOMP CHOMP and its tail, the tail bones that keep the
//! score, the bar it digs in for after it was thrown off one, the egg, the tug of war and the way home of BABY TEETH,
//! the block of STUCK IN AMBER, and METEOR SNACK, which comes once, at low health, and leaves it alive.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Sarrusophone and an opponent from the rosters.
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

/// A rework fight with the Sarrusophone on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    setup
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

/// Steps the fight until `kind` has been seen `n` times (at most `limit` steps).
fn until(f: &mut Fight, sched: &mut Schedule, kind: &str, n: usize, limit: usize) {
    let mut steps = 0;
    while seen(&f.events, kind).len() < n {
        sched.step(f);
        steps += 1;
        assert!(
            steps < limit,
            "{kind} came {} times of {n}",
            seen(&f.events, kind).len()
        );
    }
}

#[test]
fn a_sarrusophone_is_on_in_every_fight_and_nobody_else_is() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no Sarrusophone");
    assert!(on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    // it was a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
    // every hit on it counts more, and the opponent's do not; it moves its own ball
    let mut sched = Schedule::new(&mut f);
    for _ in 0..200 {
        sched.step(&mut f);
    }
    assert!(f.balls[0].resting && (f.balls[0].guard - FRAIL).abs() < 1e-12);
    assert!(f.balls[0].hopper && !f.balls[1].resting);
}

#[test]
fn it_stomps_stomps_and_chomps_on_the_beat_and_its_tail_follows_a_bite() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "sx_swat", 3, 20_000);
    let beat = f.rules.beat;
    let bites = seen(&f.events, "sx_chomp");
    assert!(bites.len() >= 3);
    let egg = seen(&f.events, "sx_egg").first().map_or(f64::INFINITY, |e| e.t);
    for e in bites.iter().chain(&seen(&f.events, "sx_stomp")).filter(|e| e.t < egg) {
        let off = (e.t / beat).rem_euclid(1.0);
        let step = 1.5 * f.rules.dt / beat;
        assert!(off < step || off > 1.0 - step, "{} {off} of a beat late", e.kind);
    }
    // four beats from bite to bite
    for w in bites.windows(2).filter(|w| w[1].t < egg) {
        assert!(
            (w[1].t - w[0].t - 4.0 * beat).abs() < 0.05,
            "bites at {} and {}",
            w[0].t,
            w[1].t
        );
    }
    // the strides never hurt: all it has done so far is bite and bat (and what its specials do)
    assert_eq!(
        hits(&f.events, HELD).len(),
        bites.iter().filter(|e| matches!(num(e, 1) as i64, 1 | 3)).count()
    );
    assert!(
        !hits(&f.events, "tail").is_empty(),
        "the tail never met the still dummy"
    );
    // a spin comes only of a bite: it let go of the enemy, or bit where the enemy had been
    for s in seen(&f.events, "sx_spin") {
        let let_go = seen(&f.events, "sx_let").iter().any(|e| (e.t - s.t).abs() < 1e-9);
        let missed = bites.iter().any(|e| (e.t - s.t).abs() < 1e-9 && num(e, 1) as i64 == 0);
        assert!(let_go || missed, "a spin at {} out of nothing", s.t);
    }
}

#[test]
fn a_bite_grows_a_tail_bone_and_lost_health_knocks_one_off() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "sx_let", 1, 20_000);
    assert_eq!(f.brain.sarrus[0].bones, BONES + 1);
    assert_eq!(num(seen(&f.events, "sx_bones")[0], 1) as usize, BONES + 1);
    // a tenth of its health: one bone lies on the floor
    f.balls[0].hp -= 1.01 * LOSE * f.rules.hp;
    sched.step(&mut f);
    assert_eq!(f.brain.sarrus[0].bones, BONES);
    assert_eq!(seen(&f.events, "sx_drop").len(), 1);
    let d = seen(&f.events, "sx_drop")[0];
    assert!(
        num(d, 4).abs() < f.rules.a && num(d, 5).abs() < f.rules.a,
        "it lies in the ring"
    );
    // it never goes under two, however much it loses
    for _ in 0..6 {
        f.balls[0].hp -= LOSE * f.rules.hp;
        sched.step(&mut f);
    }
    assert_eq!(f.brain.sarrus[0].bones, FEWEST);
}

#[test]
fn it_digs_in_for_the_next_bar_when_a_knock_threw_it_off_one() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "sx_wind", 1, 20_000);
    f.balls[0].boost = 1.4;
    sched.step(&mut f);
    assert_eq!(seen(&f.events, "sx_break").len(), 1, "a hard knock breaks its bar off");
    assert!(f.brain.sarrus[0].braced);
    // the same knock again, on the bar after: it bites all the same
    let bites = seen(&f.events, "sx_chomp").len();
    until(&mut f, &mut sched, "sx_wind", 2, 20_000);
    f.balls[0].boost = 1.4;
    until(&mut f, &mut sched, "sx_chomp", bites + 1, 2_000);
    assert_eq!(seen(&f.events, "sx_break").len(), 1);
    assert!(!f.brain.sarrus[0].braced);
}

#[test]
fn baby_teeth_hatches_one_baby_that_hangs_on_and_goes_home() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "sx_in", 1, 40_000);
    let at = |kind: &str| {
        let v = seen(&f.events, kind);
        assert!(!v.is_empty(), "no {kind}");
        v[0].t
    };
    assert!(at("sx_egg") < at("sx_crack") && at("sx_crack") < at("sx_leap"));
    assert!(at("sx_leap") < at("sx_hang") && at("sx_hang") <= at("sx_home") && at("sx_home") <= at("sx_in"));
    assert!(seen(&f.events, "sx_trip").len() <= 1, "it falls over once at most");
    assert_eq!(
        seen(&f.events, "sx_nip").len(),
        hits(&f.events, "nip").len(),
        "a nip is a hit"
    );
    // a tug of war ends in a POP
    assert_eq!(seen(&f.events, "sx_tug").len(), seen(&f.events, "sx_pop").len());
    assert_eq!(f.brain.sarrus[0].hatched, 1);
}

#[test]
fn stuck_in_amber_holds_the_enemy_until_the_block_bursts_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "sx_amber", 1, 60_000);
    assert_eq!(
        num(seen(&f.events, "sx_amber")[0], 3) as i64,
        1,
        "a still dummy is caught"
    );
    assert!(f.balls[1].held, "it is stuck");
    until(&mut f, &mut sched, "sx_whack", 1, 4_000);
    assert!(f.balls[1].held, "and slides with the block");
    until(&mut f, &mut sched, "sx_burst", 1, 6_000);
    assert!(!f.balls[1].held, "the burst sets it free");
    let pushes = seen(&f.events, "sx_push").len();
    assert_eq!(pushes, 3, "a push and two pats");
    let (whacks, scoops) = (seen(&f.events, "sx_whack").len(), seen(&f.events, "sx_scoop").len());
    assert_eq!(whacks + scoops, 2, "a second WHACK, or a ride: {whacks} and {scoops}");
    assert_eq!(hits(&f.events, "burst").len(), 1);
}

#[test]
fn meteor_snack_comes_once_at_low_health_and_leaves_it_alive() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..600 {
        sched.step(&mut f);
    }
    assert!(
        seen(&f.events, "sx_whistle").is_empty(),
        "at full health it never starts"
    );
    f.balls[0].hp = f.rules.low_hp - 1.0;
    until(&mut f, &mut sched, "sx_catch", 1, 8_000);
    // it cannot be knocked out while it holds the rock
    let hp = f.balls[0].hp;
    f.damage(1, 0, 30.0, "test", [0.0, 0.0], 0);
    assert!(f.balls[0].hp > 0.0 && f.winner.is_none(), "from {hp}");
    until(&mut f, &mut sched, "sx_roar", 1, 8_000);
    let order: Vec<f64> = [
        "sx_whistle",
        "sx_catch",
        "sx_crunch",
        "sx_gulp",
        "sx_thump",
        "sx_eye",
        "sx_roar",
    ]
    .into_iter()
    .map(|kind| seen(&f.events, kind)[0].t)
    .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    assert_eq!(seen(&f.events, "sx_thump").len(), 4);
    assert!(f.brain.sarrus[0].alive && f.brain.sarrus[0].bones == MOST);
    // alive it bites every second beat, never spins, and every hit on it counts more
    let (t0, spins) = (f.t, seen(&f.events, "sx_spin").len());
    let bites = seen(&f.events, "sx_chomp").len();
    until(&mut f, &mut sched, "sx_chomp", bites + 4, 8_000);
    let v: Vec<f64> = seen(&f.events, "sx_chomp")
        .iter()
        .filter(|e| e.t > t0)
        .map(|e| e.t)
        .collect();
    assert!(
        v.windows(2).any(|w| (w[1] - w[0] - 2.0 * f.rules.beat).abs() < 0.05),
        "{v:?}"
    );
    assert_eq!(seen(&f.events, "sx_spin").len(), spins);
    assert!((f.balls[0].guard - FRAIL * SOFT).abs() < 1e-12);
    assert_eq!(seen(&f.events, "sx_whistle").len(), 1);
}

#[test]
fn nothing_pushes_it_out_through_the_ropes_while_it_eats_the_meteor() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    f.balls[0].hp = f.rules.low_hp - 1.0;
    until(&mut f, &mut sched, "sx_still", 1, 8_000);
    let feet = f.balls[0].p;
    let mut left = 8_000;
    while seen(&f.events, "sx_roar").is_empty() {
        // an enemy that gives no way (a ram, a rolling drum) presses it towards the ropes, all the while
        f.balls[0].p = geom::add(f.balls[0].p, [-0.2, 0.05]);
        sched.step(&mut f);
        let off = geom::norm(geom::sub(f.balls[0].p, feet));
        assert!(off < 0.3, "pushed {off} away");
        left -= 1;
        assert!(left > 0, "it never roars");
    }
}

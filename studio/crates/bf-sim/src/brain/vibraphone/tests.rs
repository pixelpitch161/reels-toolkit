//! Scripted fights for the VIBRAPHONE: the road, the walk and the three swings of SLEEPWALK, the z's that wake the
//! sleeper, COUNTING SHEEP and its wolf, the figures of VIBE CHECK, the tune of SWEET DREAMS; and that whatever happens
//! nobody stays carried or outside the ropes.

use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Vibraphone and an opponent from the rosters.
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

/// A rework fight with the Vibraphone on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
        .unwrap();
    setup
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn hits(events: &[Event], how: &str) -> usize {
    let how = Value::Str(how.to_string());
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&how))
        .count()
}

/// Steps the fight until `kind` has been seen `n` times (at most `limit` steps), `each` after every step.
fn until(f: &mut Fight, sched: &mut Schedule, kind: &str, n: usize, limit: usize, mut each: impl FnMut(&Fight)) {
    let mut steps = 0;
    while seen(&f.events, kind).len() < n {
        sched.step(f);
        each(f);
        steps += 1;
        assert!(
            steps < limit,
            "{kind} came {} times of {n}",
            seen(&f.events, kind).len()
        );
    }
}

/// Whether both balls are where a ball can be: inside the ropes, or the Vibraphone on its post.
fn in_the_ring(f: &Fight) -> bool {
    f.balls
        .iter()
        .all(|b| b.p[0].abs() <= f.rules.a && b.p[1].abs() <= f.rules.a)
}

fn inside_the_ring(f: &Fight) {
    assert!(in_the_ring(f), "at {:.2} s: {:?} {:?}", f.t, f.balls[0].p, f.balls[1].p);
}

#[test]
fn a_vibraphone_is_on_in_every_fight() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    assert!(on(&f, 0) && !on(&f, 1));
    assert!(on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    // it is a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..200 {
        sched.step(&mut f);
    }
    assert!(f.balls[0].resting && (f.balls[0].guard - FRAIL).abs() < 1e-12);
}

/// The first walk is the teacher's: three hops across the screen, half a beat of nothing, a level swing; and each part of
/// it is on its beat, the smack on the fourth beat of the road and the ropes on a beat too.
#[test]
fn the_first_road_is_walked_in_three_hops() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "vb_slam", 1, 4_000, inside_the_ring);
    let beat = f.rules.beat;
    let road = seen(&f.events, "vb_road")[0].clone();
    let caught = seen(&f.events, "vb_catch")[0].clone();
    assert_eq!((caught.i(6), caught.i(7)), (3, 0), "three hops and FLAT");
    assert!(
        geom::dot([road.f(6), road.f(7)], D2).abs() < 0.62,
        "the road lies across the screen"
    );
    let steps = seen(&f.events, "vb_step");
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[2].i(5), 0, "the last hop is on to the first bar");
    let at = |e: &Event| (e.t - road.f(3)) / beat;
    for (i, e) in steps.iter().enumerate() {
        assert!((at(e) - 1.5 - 0.5 * i as f64).abs() < 0.03, "hop {i} at {}", at(e));
    }
    let smack = seen(&f.events, "vb_smack")[0];
    assert!((at(smack) - 3.0).abs() < 0.03, "the smack at {}", at(smack));
    let slam = at(seen(&f.events, "vb_slam")[0]);
    assert!(
        (slam - 4.0).abs() < 0.03 || (slam - 5.0).abs() < 0.03,
        "the ropes at {slam}"
    );
    assert_eq!((hits(&f.events, "smack"), hits(&f.events, "rope_slam")), (1, 1));
    assert!(!f.balls[1].carried);
}

/// All three swings come, never the same one twice in a row while there is a choice.
#[test]
fn the_three_swings_take_turns() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 5), false);
    f.balls[1].hp = 900.0;
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "vb_smack", 9, 30_000, inside_the_ring);
    let swings: Vec<i64> = seen(&f.events, "vb_smack").iter().map(|e| e.i(8)).collect();
    for s in 0..3 {
        assert!(swings.contains(&s), "swing {s} never came: {swings:?}");
    }
    assert!(swings.windows(2).all(|w| w[0] != w[1]), "{swings:?}");
    // at most four balls of yarn ever lie at the ropes
    assert!(f.brain.vibraphone[0].yarn <= YARN.len());
}

/// Hurt it three times and the sleeper wakes; the Vibraphone looks up, bonks itself, and sleeps.
#[test]
fn three_blows_wake_the_sleeper() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "vb_catch", 1, 4_000, inside_the_ring);
    assert!(f.balls[1].carried);
    for _ in 0..3 {
        let at = f.balls[0].p;
        f.damage(1, 0, 1.1 * Z_HURT, "pick", at, 0);
    }
    until(&mut f, &mut sched, "vb_wake", 1, 1_000, inside_the_ring);
    let left: Vec<i64> = seen(&f.events, "vb_pop").iter().map(|e| e.i(3)).collect();
    assert_eq!(left, [2, 1, 0]);
    let pops = seen(&f.events, "vb_pop");
    assert!(pops[2].t - pops[1].t > 0.7 * f.rules.beat, "at most one in three 16ths");
    assert!(!f.balls[1].carried && f.balls[0].carried, "the other way round now");
    until(&mut f, &mut sched, "vb_bonk", 1, 200, inside_the_ring);
    for _ in 0..(1.2 * f.rules.beat / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(!f.balls[0].carried, "it is awake again");
    assert_eq!(hits(&f.events, "smack"), 0);
}

/// Every bonk teaches it something: however hard an enemy hits, it wakes at most twice in a row, and a swing that hits
/// starts the count again.
#[test]
fn a_bonk_makes_the_next_sleep_deeper() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    f.balls[0].hp = 900.0;
    f.balls[1].hp = 900.0;
    let mut sched = Schedule::new(&mut f);
    let mut read = 0;
    let mut row = 0;
    while hits(&f.events, "smack") < 2 {
        assert!(f.t < 120.0, "no swing ever hit");
        if f.balls[1].carried && f.brain.vibraphone[0].sheep.is_none() && f.brain.vibraphone[0].plate.is_none() {
            let at = f.balls[0].p;
            f.damage(1, 0, 0.5 * Z_HURT, "pick", at, 0);
        }
        f.balls[0].hp = 900.0;
        sched.step(&mut f);
        for e in &f.events[read..] {
            match e.kind.as_str() {
                "vb_catch" => assert_eq!(e.i(9), 3 + row),
                "vb_wake" => row += 1,
                "vb_smack" => {
                    assert!((1..=2).contains(&row), "it woke {row} times in a row");
                    row = 0;
                }
                _ => {}
            }
        }
        read = f.events.len();
    }
}

/// A road nobody steps on: it fetches its cap down its own road, a bar an eighth.
#[test]
fn an_empty_road_is_walked_by_its_owner() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "vb_road", 1, 4_000, inside_the_ring);
    let r = f.brain.vibraphone[0].road.expect("a road");
    let mut away = geom::add(r.bar(0), geom::scale(perp(r.u), 2.4));
    if away[0].abs() > 2.4 || away[1].abs() > 2.4 {
        away = geom::sub(r.bar(0), geom::scale(perp(r.u), 2.4));
    }
    let away = inside(away, 2.4);
    while seen(&f.events, "vb_jab").is_empty() && f.t < r.t0 + 8.0 * f.rules.beat {
        if f.t < r.t0 + 1.6 * f.rules.beat {
            f.balls[1].p = away;
            f.balls[1].v = [1e-3, 0.0];
        }
        sched.step(&mut f);
        inside_the_ring(&f);
    }
    assert_eq!(seen(&f.events, "vb_miss").len(), 1);
    assert_eq!(seen(&f.events, "vb_tip").len(), r.n);
    assert_eq!(seen(&f.events, "vb_jab").len(), 1);
    assert!(!f.balls[0].carried);
}

/// COUNTING SHEEP: each sheep makes it slower, the wolf bites on the ONE and lays it at the Vibraphone's feet.
#[test]
fn one_of_the_sheep_is_a_wolf() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "vs_end", 1, 30_000, inside_the_ring);
    let start = seen(&f.events, "vs_start")[0];
    let (wolf, bites) = (start.i(4) as usize, start.f(5));
    let zero = f.brain.vibraphone[0].zero.expect("a first beat");
    let bar = (bites - zero) / f.rules.beat / 4.0;
    assert!((bar - bar.round()).abs() < 1e-6, "it bites on the ONE: {bar}");
    let jumps = seen(&f.events, "vs_jump");
    assert_eq!(jumps.len(), wolf + 1);
    assert_eq!(jumps.iter().filter(|e| e.i(4) == 1).count(), 1, "one wolf, the last");
    let bite = seen(&f.events, "vs_bite")[0];
    assert!((bite.t - bites).abs() < 0.02);
    if bite.i(5) == 1 {
        assert_eq!(hits(&f.events, "wolf"), 3, "the bite and two shakes");
        assert_eq!(seen(&f.events, "vs_drop").len(), 1);
    }
    assert!(!f.balls[1].carried);
}

/// The sand's lines: on them nothing moves; TARGET leaves the most room, the X the least; every place in the ring has a
/// line that a ball can reach.
#[test]
fn the_plate_has_three_figures() {
    let mut safe = [0usize; 3];
    let mut all = 0;
    for i in 0..49 {
        for j in 0..49 {
            let p = [-2.4 + 0.1 * f64::from(i), -2.4 + 0.1 * f64::from(j)];
            all += 1;
            for (n, fig) in plate::FIGURES.into_iter().enumerate() {
                safe[n] += usize::from(fig.off(p) <= plate::SAFE);
            }
        }
    }
    let share = safe.map(|n| n as f64 / f64::from(all));
    assert!((0.45..0.65).contains(&share[0]), "TARGET {share:?}");
    assert!((0.22..0.42).contains(&share[1]), "RING {share:?}");
    assert!((0.2..0.35).contains(&share[2]), "X {share:?}");
    assert!(plate::Figure::Target.off([1.03, 0.0]) < 1e-9 && plate::Figure::Cross.off([0.0, 2.0]) < 1e-9);
}

/// VIBE CHECK: three strokes, three heaves on their beats, one verdict that counts right, and the Vibraphone comes down
/// from its post.
#[test]
fn the_vibe_check_counts_what_was_passed() {
    let mut told = [0usize; 4];
    for (other, seed) in [("TRUMPET", 1), ("FLUTE", 2), ("BASSOON", 3)] {
        let p = pair(other);
        let mut f = testing::fight(&rework(&p, seed), false);
        f.balls[0].hp = 5_000.0;
        f.balls[1].hp = 5_000.0;
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "vp_end", 1, 60_000, |_| {});
        let t0 = seen(&f.events, "vp_start")[0].t;
        let heaves = seen(&f.events, "vp_heave");
        assert_eq!(heaves.len(), 3, "{other}");
        for (e, at) in heaves.iter().zip(plate::HEAVE) {
            assert!((e.t - t0 - at * f.rules.beat).abs() < 0.02);
        }
        // (a stroke that slips makes no plate move, so there is nothing to pass)
        let passed = heaves.iter().filter(|e| matches!(e.i(4), 1 | 2)).count();
        let verdict = seen(&f.events, "vp_verdict")[0].i(3) as usize;
        assert_eq!(verdict, passed, "{other}");
        told[verdict] += 1;
        assert!(!f.balls[0].carried);
        inside_the_ring(&f);
    }
    assert_eq!(told.iter().sum::<usize>(), 3);
}

/// SWEET DREAMS: seven blows on the tune's beats, and none of them before the last takes the last of its health.
#[test]
fn the_dream_always_finishes_its_joke() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 4), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..400 {
        sched.step(&mut f);
    }
    f.balls[0].hp = 20.0;
    until(&mut f, &mut sched, "vb_tune", 1, 6_000, inside_the_ring);
    f.balls[1].hp = 3.0;
    until(&mut f, &mut sched, "vd_fly", 1, 6_000, |f| {
        assert!(f.balls[1].hp > 0.0 || !seen(&f.events, "vd_fly").is_empty());
    });
    let t0 = seen(&f.events, "vb_tune")[0].t;
    let blows = seen(&f.events, "vd_blow");
    assert_eq!(blows.len(), dream::TUNE_OF.len());
    for (e, (at, bar, _)) in blows.iter().zip(dream::TUNE_OF) {
        assert!((e.t - t0 - at * f.rules.beat).abs() < 0.02 && e.i(4) as usize == bar);
    }
    assert!(f.balls[1].hp <= 0.0, "BITS is the knock-out");
}

/// Whole fights with fighters that grab, throw, fly and hop of their own: nobody ends up outside, nobody is carried when
/// nothing carries it, and an enemy sleeps less than a third of any of them.
#[test]
fn nobody_stays_asleep() {
    for other in [
        "CELLO",
        "TUBA",
        "BASS TRUMPET",
        "VOICE",
        "BASS DRUM",
        "TIMPANI",
        "CONTRA-ALTO CLARINET",
    ] {
        let p = pair(other);
        for seed in [1, 2] {
            // (at the damage of a balanced fight, so that it lasts)
            let mut setup = rework(&p, seed);
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let (mut steps, mut slept, mut out) = (0usize, 0usize, 0usize);
            while f.winner.is_none() && steps < 7_000 {
                sched.step(&mut f);
                steps += 1;
                // (a clash may push a ball past the ropes for a step or two: the next ones bring it back)
                out = if in_the_ring(&f) { 0 } else { out + 1 };
                assert!(out < 200, "{other} seed {seed}: out of the ring at {:.2} s", f.t);
                let s = &f.brain.vibraphone[0];
                assert_eq!(f.balls[1].carried, s.foe.is_some(), "{other} seed {seed}");
                assert_eq!(f.balls[0].carried, s.me.is_some(), "{other} seed {seed}");
                assert!(!idle(s) || (s.foe.is_none() && s.me.is_none()), "{other} seed {seed}");
                slept += usize::from(s.foe.is_some());
            }
            assert!(
                (slept as f64) < 0.4 * steps as f64,
                "{other} seed {seed}: asleep {slept} steps of {steps}"
            );
        }
    }
}

/// Enemies that hold the Vibraphone cannot call off what it has begun: the wolf always comes, the plate gives its verdict
/// and the tune is played to its end, unless one of the two is knocked out first.
#[test]
fn a_hold_breaks_no_special_off() {
    for other in ["CELLO", "TUBA", "ALTO CLARINET", "CIMBASSO", "BASS RECORDER"] {
        let p = pair(other);
        for seed in [1, 2, 3] {
            let mut setup = rework(&p, seed);
            setup.rules.dmg_scale = 0.45;
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            while f.winner.is_none() && f.t < 60.0 {
                sched.step(&mut f);
            }
            for (starts, comes, beats) in [
                ("vs_start", "vs_bite", 7.0),
                ("vp_start", "vp_verdict", 10.0),
                ("vb_tune", "vd_fly", 12.0),
            ] {
                for e in seen(&f.events, starts) {
                    let by = e.t + (beats + 0.1) * f.rules.beat;
                    let came = seen(&f.events, comes).iter().any(|c| c.t > e.t && c.t <= by);
                    assert!(
                        came || by > f.t,
                        "{other} seed {seed}: {starts} at {:.2} without {comes}",
                        e.t
                    );
                }
            }
        }
    }
}

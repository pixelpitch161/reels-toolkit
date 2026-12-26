//! Scripted fights for the CIMBASSO: where a falling house hits, spares and misses, the front that is pulled down over
//! both, the one that falls the wrong way, the houses that grow, and its three specials from start to end.

use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The cimbasso and the target dummy from the rosters.
fn pair() -> [FighterCfg; 2] {
    let mut all = Vec::new();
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
    [find(NAME), find("TARGET DUMMY")]
}

/// A rework fight with the cimbasso on the left.
fn rework(pair: &[FighterCfg; 2]) -> Setup<'_> {
    let mut setup = testing::bare_setup(pair, 1);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
        .unwrap();
    setup
}

/// Puts the two balls down, at rest.
fn place(f: &mut Fight, me: V2, foe: V2) {
    for (i, p) in [me, foe].into_iter().enumerate() {
        f.balls[i].p = p;
        f.balls[i].v = [0.0, 0.0];
    }
}

/// The cimbasso's own step for `beats` beats, with nothing else of the fight moving.
fn run(f: &mut Fight, beats: f64) {
    let dt = f.rules.dt;
    for _ in 0..(beats * f.rules.beat / dt).ceil() as usize {
        step(f, 0, dt);
        f.t += dt;
    }
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn hits(events: &[Event], how: &str) -> usize {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .count()
}

/// How the last front landed.
fn landed(events: &[Event]) -> &Value {
    &seen(events, "cs_slam").last().expect("a slam").fields[1]
}

/// A front of house `kind` that falls up the screen, its window in the middle, before a cimbasso at `me`.
fn front(f: &mut Fight, kind: usize, me: V2) -> Front {
    let u = WAYS[0];
    let w = Front {
        t0: f.t,
        kind,
        u,
        e: across(u),
        hole: [0.0, 1.6],
        hang: false,
        back: false,
        want: [1.3, 1.6],
        phase: Phase::Drive,
        base: me,
        told: false,
        tooted: false,
        clap: false,
    };
    f.brain.cimbasso[0].front = Some(w.clone());
    w
}

/// The floor point `(across, up)` of a front that falls up the screen before a cimbasso at `me`.
fn under(me: V2, w: &Front, q: V2) -> V2 {
    on_floor(q, foot(me, w.u, w.e, w.hole), w.u, w.e)
}

#[test]
fn it_is_on_in_every_fight_and_nobody_else_is() {
    let p = pair();
    let f = testing::fight(&rework(&p), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no cimbasso");
    // it was a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
}

#[test]
fn a_house_hits_under_its_wood_spares_in_its_window_and_misses_beside_it() {
    let p = pair();
    let me = [1.4, 1.4];
    for (q, how, house, shutter) in [
        // beside the window, on the wood
        ([1.4, 1.6], 1, 1, 0),
        // in the window: the shutters clap on it
        ([0.1, 1.6], 2, 0, 1),
        // beside the house
        ([2.7, 1.6], 0, 0, 0),
    ] {
        let mut f = testing::fight(&rework(&p), false);
        let _sched = Schedule::new(&mut f);
        let w = front(&mut f, 0, me);
        let foe = under(me, &w, q);
        place(&mut f, me, foe);
        // (stood still from the blow on: the drive's push is not what this looks at)
        f.balls[1].stun = 9.0;
        run(&mut f, CLAP + 0.1);
        assert_eq!(landed(&f.events), &Value::Int(how), "at {q:?}");
        assert_eq!(hits(&f.events, "house"), house, "at {q:?}");
        assert_eq!(hits(&f.events, "shutter"), shutter, "at {q:?}");
        assert_eq!(f.balls[1].boost > 1.0, how == 1, "only the wood throws it");
        assert!(seen(&f.events, "cs_blow")[0].fields[4] == Value::Int(0), "blown over");
    }
}

#[test]
fn an_enemy_on_its_own_side_gets_the_house_pulled_down_over_both() {
    let p = pair();
    let me = [-0.4, -0.4];
    let mut f = testing::fight(&rework(&p), false);
    let _sched = Schedule::new(&mut f);
    let w = front(&mut f, 0, me);
    // beside the cimbasso, behind the front
    let foe = geom::add(me, geom::scale(w.e, 1.3));
    place(&mut f, me, foe);
    f.balls[1].stun = 9.0;
    run(&mut f, SLAM + 0.05);
    assert_eq!(seen(&f.events, "cs_blow")[0].fields[4], Value::Int(1), "pulled over");
    assert_eq!(landed(&f.events), &Value::Int(1));
    assert_eq!(hits(&f.events, "house"), 1);
    // and the cimbasso stands in the window
    let w = f.brain.cimbasso[0].front.clone().expect("the front lies there");
    let q = on_front(f.balls[0].p, w.base, w.u, w.e);
    assert_eq!(lies(q, KINDS[w.kind], w.hole), (false, true), "at {q:?}");
}

#[test]
fn a_hard_knock_topples_the_front_and_the_next_one_holds() {
    let p = pair();
    let mut f = testing::fight(&rework(&p), false);
    let _sched = Schedule::new(&mut f);
    front(&mut f, 0, [0.0, 0.0]);
    place(&mut f, [0.0, 0.0], [2.0, -2.0]);
    f.balls[0].boost = KNOCKED + 0.5;
    run(&mut f, 0.1);
    assert_eq!(seen(&f.events, "cs_wrong").len(), 1);
    run(&mut f, WRONG + 1.1);
    assert!(f.brain.cimbasso[0].front.is_none(), "a turn lost");
    assert_eq!(hits(&f.events, "house"), 0);
    // the next one it holds on to, and after that a knock topples one again
    front(&mut f, 0, [0.0, 0.0]);
    f.balls[0].boost = KNOCKED + 0.5;
    run(&mut f, BLOW + 0.1);
    assert_eq!(seen(&f.events, "cs_wrong").len(), 1);
    assert_eq!(seen(&f.events, "cs_blow").len(), 1);
    front(&mut f, 0, [0.0, 0.0]);
    run(&mut f, 0.1);
    assert_eq!(seen(&f.events, "cs_wrong").len(), 2);
}

#[test]
fn every_hit_builds_a_taller_house_and_then_the_three_tallest_take_turns() {
    let got: Vec<usize> = (0..10).map(kind_after).collect();
    assert_eq!(got, [0, 1, 2, 3, 4, 5, 3, 4, 5, 3]);
    // every house has its whole window in its wall, low or high
    for (kind, house) in KINDS.iter().enumerate() {
        for count in 0..30 {
            let [hu, hv] = window(count, kind);
            assert!(hu.abs() + HOLE_W < house.half + 1e-9, "house {kind}, front {count}");
            assert!(
                hv - HOLE_H > 0.2 && hv + HOLE_H < house.tall - 0.4,
                "house {kind}, front {count}"
            );
        }
    }
}

#[test]
fn a_front_goes_up_on_the_second_and_fourth_beat_unless_a_special_starts_there() {
    let p = pair();
    let mut f = testing::fight(&rework(&p), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-1.5, 0.0], [1.5, 0.0]);
    beat(&mut f, 0, 4);
    run(&mut f, 0.1);
    assert!(seen(&f.events, "cs_up").is_empty(), "not on the first beat");
    beat(&mut f, 0, 5);
    glass::start(&mut f, 0);
    run(&mut f, 0.1);
    assert!(seen(&f.events, "cs_up").is_empty(), "the special goes first");
    f.brain.cimbasso[0].glass = None;
    beat(&mut f, 0, 7);
    run(&mut f, 0.1);
    assert_eq!(seen(&f.events, "cs_up").len(), 1);
}

/// One special alone, with the enemy in reach: what it hits with, and that it lets go of the enemy at the end.
fn special(start: fn(&mut Fight, usize), beats: f64, end: &str, want: &[(&str, usize)]) {
    let p = pair();
    let mut f = testing::fight(&rework(&p), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-0.8, 0.8], [0.9, -0.9]);
    start(&mut f, 0);
    assert!(busy(&f, 0));
    run(&mut f, beats);
    assert_eq!(seen(&f.events, end).len(), 1, "it ends");
    assert!(!busy(&f, 0));
    for &(how, n) in want {
        assert_eq!(hits(&f.events, how), n, "{how}");
    }
    assert!(!f.balls[1].held, "the enemy is free again");
    assert!(!f.balls[0].air, "the cimbasso is on its feet again");
    for b in &f.balls {
        let lim = f.rules.a - f.rules.r + 1e-6;
        assert!(
            b.p[0].abs() <= lim && b.p[1].abs() <= lim,
            "inside the ropes: {:?}",
            b.p
        );
    }
}

#[test]
fn mind_the_glass_runs_the_enemy_through_two_panes() {
    special(glass::start, 9.2, "cg_end", &[("ram", 1), ("glass", 2)]);
}

#[test]
fn wrong_door_bats_the_enemy_in_three_times_and_drops_the_last_door_on_it() {
    special(doors::start, 10.0, "cd_end", &[("bat", 3), ("doorfall", 1)]);
}

#[test]
fn full_house_lands_on_the_enemy_and_leaves_the_cimbasso_standing_in_its_window() {
    special(
        house::start,
        12.2,
        "ch_end",
        &[("shove", 2), ("theatre", 1), ("burst", 1)],
    );
}

#[test]
fn a_special_waits_while_another_runs_or_a_house_falls() {
    let p = pair();
    let mut f = testing::fight(&rework(&p), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [1.4, 1.4], [0.9, -0.9]);
    let ab = &p[0].unlock1;
    assert!(!taken(&f, 0, ab));
    doors::start(&mut f, 0);
    assert!(taken(&f, 0, ab), "one at a time");
    f.brain.cimbasso[0].doors = None;
    front(&mut f, 0, [1.4, 1.4]);
    assert!(!taken(&f, 0, ab), "a front that only stands folds down for it");
    run(&mut f, BLOW + 0.1);
    assert!(taken(&f, 0, ab), "a falling house lands first");
}

/// How a special that dashes at its enemy starts.
type Start = fn(&mut Fight, usize);

#[test]
fn its_run_stays_inside_the_ropes_and_meets_an_enemy_that_stands_against_them() {
    let p = pair();
    let spots = [-2.4, -1.2, 0.0, 1.2, 2.4];
    let runs: [(Start, &str, f64); 2] = [
        (glass::start, "cg_hit", glass::HIT),
        (doors::start, "cd_bat", doors::BATS[0]),
    ];
    for (start, meets, beats) in runs {
        for (x, y) in spots.iter().flat_map(|&x| spots.iter().map(move |&y| (x, y))) {
            for me in [[0.0, 0.0], [-2.0, 1.6], [2.3, 2.3], [1.9, -2.2]] {
                if geom::norm(geom::sub([x, y], me)) < 1.2 {
                    continue;
                }
                let mut f = testing::fight(&rework(&p), false);
                let _sched = Schedule::new(&mut f);
                place(&mut f, me, [x, y]);
                start(&mut f, 0);
                let (dt, lim) = (f.rules.dt, f.rules.a - radius(&f, 0) + 1e-9);
                let case = format!("{meets}: from {me:?} at an enemy at {:?}", [x, y]);
                for _ in 0..((beats + 0.1) * f.rules.beat / dt).ceil() as usize {
                    step(&mut f, 0, dt);
                    f.t += dt;
                    let at = f.balls[0].p;
                    assert!(
                        at[0].abs() <= lim && at[1].abs() <= lim,
                        "{case}: out over the ropes at {at:?}"
                    );
                    if !seen(&f.events, meets).is_empty() {
                        break;
                    }
                }
                assert_eq!(seen(&f.events, meets).len(), 1, "{case}: it gets there");
                let gap = geom::norm(geom::sub(f.balls[0].p, f.balls[1].p));
                assert!((1.18..1.4).contains(&gap), "{case}: body to body, not {gap:.2} apart");
            }
        }
    }
}

#[test]
fn two_cimbassos_run_their_specials_one_after_the_other() {
    let [cimbasso, _] = pair();
    let twins = [cimbasso.clone(), cimbasso];
    // the ground rules of the first edition drop a special that cannot start, later ones let it wait
    for edition in [1, 2] {
        let mut setup = testing::bare_setup(&twins, 1);
        let rework = BTreeMap::from([("rework".to_string(), Value::Int(edition))]);
        setup.rules.apply(&rework).unwrap();
        let mut f = testing::fight(&setup, false);
        let _sched = Schedule::new(&mut f);
        place(&mut f, [-1.0, 0.3], [1.0, -0.4]);
        // the same beat unlocks it for both
        assert!(fire(&mut f, 0, &twins[0].unlock1));
        assert!(taken(&f, 1, &twins[1].unlock1), "the other's waits");
        assert!(fire(&mut f, 1, &twins[1].unlock1));
        assert!(busy(&f, 0) && !busy(&f, 1), "two runs at each other would never meet");
    }
}

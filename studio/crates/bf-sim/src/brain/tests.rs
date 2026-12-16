//! Scripted fights for the rework's footwork, moves and pacing rules. The fighters are the tests' bare pair (no
//! weapon, no abilities the engine knows), given starter rows by hand, so only the code under test acts.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::blocks::{Charge, Hunt};
use super::starter::{self, Class, Cost, Plan, Starter};
use super::tells::{self, Shape};
use super::{MIN_PACE, STAGGER, blocks, in_control, lead, pacing};
use crate::ball::Slot;
use crate::fight::{Fight, Setup};
use crate::geom;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

fn reworked<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    edition(1, pair, seed)
}

/// A fight under edition `n` of the ground rules.
fn edition<'a>(n: i64, pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(n))]))
        .unwrap();
    setup
}

/// Two fighters of the rosters (the offered ones, the new ones and the dev fighters).
fn roster_pair(a: &str, b: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../../bf-content/data/roster_new.json")).expect("the new roster loads"));
    all.extend(parse_roster(include_str!("../../../bf-content/data/roster_dev.json")).expect("the dev roster loads"));
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(a), find(b)]
}

fn row(plan: Plan) -> Starter {
    Starter {
        name: "TEST",
        class: Class::Middle,
        plan,
        every: 2.0,
        lead: 0.0,
        cost: Cost::None,
    }
}

const HUNT: Hunt = Hunt {
    every: 4.0,
    lead: 0.0,
    win: 0.3,
    appr: 0.6,
    reach: 1.5,
    out: 2.7,
    burst: 1.45,
};

/// Runs the fight for `secs`. The bare fighters never hit each other, so the dead-air rule is kept quiet (its
/// own test steps the fight itself).
fn run_for(fight: &mut Fight, sched: &mut Schedule, secs: f64, mut each: impl FnMut(&Fight)) {
    let steps = (secs / fight.rules.dt).round() as usize;
    for _ in 0..steps {
        fight.brain.pacing.t_last_hit = Some(f64::MAX);
        fight.brain.pacing.t_last_own = [Some(f64::MAX); 2];
        sched.step(fight);
        each(fight);
    }
}

fn kinds<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn dist(f: &Fight) -> f64 {
    geom::norm(geom::sub(f.balls[1].p, f.balls[0].p))
}

#[test]
fn off_without_rework_and_plain_with_it_until_a_plan_steers() {
    let bare = testing::bare_pair();
    let mut plain = testing::fight(&testing::bare_setup(&bare, 3), false);
    assert!(!plain.brain.on);
    let mut on = testing::fight(&reworked(&bare, 3), false);
    assert!(on.brain.on);
    // bare fighters have no row: nothing steers, so the two fights are the same fight
    assert_eq!(on.brain.minds[0].row.plan, Plan::Own);
    assert_eq!((on.balls[0].mass, on.balls[1].mass), (None, None));
    let (mut sa, mut sb) = (Schedule::new(&mut plain), Schedule::new(&mut on));
    for _ in 0..600 {
        sa.step(&mut plain);
        sb.step(&mut on);
    }
    for k in 0..2 {
        assert_eq!(plain.balls[k].p, on.balls[k].p);
        assert_eq!(plain.balls[k].v, on.balls[k].v);
    }
    assert_eq!(plain.events, on.events);
}

#[test]
fn a_roster_fighter_gets_its_row_and_weight() {
    let roster = testing::roster();
    let mut setup = testing::episode_setup(&roster, 5);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    let fight = Fight::new(&setup, false).unwrap();
    assert_eq!(fight.brain.minds[0].row.name, "FLUTE");
    assert_eq!(fight.brain.minds[1].row.name, "TROMBONE");
    assert_eq!((fight.balls[0].mass, fight.balls[1].mass), (Some(1.0), Some(2.0)));
    // and without the switch nothing is set
    let plain = Fight::new(&testing::episode_setup(&roster, 5), false).unwrap();
    assert_eq!((plain.balls[0].mass, plain.balls[1].mass), (None, None));
}

#[test]
fn every_roster_row_is_a_fighter_once_and_none_is_retired() {
    let mut names: Vec<&str> = starter::ROWS.iter().map(|r| r.name).collect();
    assert!(!names.contains(&"GUITAR") && !names.contains(&"SAX"));
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(names.len(), before, "a fighter has two rows");
    for f in testing::roster() {
        assert_eq!(starter::row(&f.name).name, f.name, "{} has no starter row", f.name);
    }
    assert_eq!(starter::row("NOBODY").plan, Plan::Own);
}

#[test]
fn it_turns_no_faster_than_its_turn_rate_and_its_pace_eases() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.brain.minds[0].row = row(Plan::Keep { d: 2.0, pace: 1.0 });
    fight.brain.minds[1].row = row(Plan::Still);
    let mut sched = Schedule::new(&mut fight);
    let dt = fight.rules.dt;
    let mut last = fight.balls[0].v;
    let mut last_pace = fight.brain.minds[0].pace;
    run_for(&mut fight, &mut sched, 2.0, |f| {
        let v = f.balls[0].v;
        let cross = last[0] * v[1] - last[1] * v[0];
        let dot = geom::dot(last, v);
        let turned = bf_core::dmath::atan2(cross, dot).abs().to_degrees();
        // Keep turns at 420 degrees a second
        assert!(turned <= 420.0 * dt + 1e-6, "turned {turned} degrees in one step");
        let pace = f.brain.minds[0].pace;
        assert!(
            (pace - last_pace).abs() <= 8.0 * dt + 1e-9,
            "pace jumped {last_pace} to {pace}"
        );
        last = v;
        last_pace = pace;
    });
}

#[test]
fn a_still_fighter_stays_put_and_keeps_a_heading() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.brain.minds[0].row = row(Plan::Still);
    let mut sched = Schedule::new(&mut fight);
    run_for(&mut fight, &mut sched, 1.0, |_| {});
    let at = fight.balls[0].p;
    run_for(&mut fight, &mut sched, 3.0, |_| {});
    let b = &fight.balls[0];
    assert!(geom::norm(geom::sub(b.p, at)) < 0.2, "the still fighter moved");
    let speed = geom::norm(b.v);
    assert!((speed - fight.rules.v * MIN_PACE).abs() < 1e-9, "speed {speed}");
}

#[test]
fn in_control_it_stops_at_the_rope_and_staggered_it_bounces() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    // backing away from a still enemy into the rope behind it
    fight.brain.minds[0].row = row(Plan::Keep { d: 4.0, pace: 1.2 });
    fight.brain.minds[1].row = row(Plan::Still);
    fight.balls[0].p = [1.9, 0.0];
    fight.balls[0].v = [fight.rules.v, 0.0];
    fight.balls[1].p = [0.5, 0.0];
    let mut sched = Schedule::new(&mut fight);
    let lim = fight.rules.a - fight.rules.r;
    run_for(&mut fight, &mut sched, 2.0, |f| {
        assert!(f.balls[0].p[0].abs() <= lim + 1e-9 && f.balls[0].p[1].abs() <= lim + 1e-9);
    });
    assert!(kinds(&fight.events, "rope").is_empty(), "a fighter in control bounced");
    // knocked hard at the rope: no control, and it bounces as balls always have
    fight.balls[0].p = [2.0, 0.0];
    fight.knock(0, [1.0, 0.0], 0.7);
    assert!(fight.balls[0].boost > STAGGER && !in_control(&fight, 0));
    run_for(&mut fight, &mut sched, 0.3, |_| {});
    assert_eq!(kinds(&fight.events, "rope").len(), 1);
}

#[test]
fn a_ball_its_weapon_moves_is_left_alone() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.brain.minds[0].row = row(Plan::Hunt(HUNT));
    assert!(in_control(&fight, 0));
    fight.balls[0].walker = true;
    assert!(!in_control(&fight, 0));
    fight.balls[0].walker = false;
    fight.balls[0].hopper = true;
    assert!(!in_control(&fight, 0));
}

#[test]
fn a_hunter_is_in_reach_on_its_beats_and_away_between_them() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 2), false);
    fight.brain.minds[0].row = row(Plan::Hunt(HUNT));
    fight.brain.minds[1].row = row(Plan::Still);
    let mut sched = Schedule::new(&mut fight);
    run_for(&mut fight, &mut sched, 2.0, |_| {});
    let (mut at_strike, mut between) = (Vec::new(), Vec::new());
    let beat = fight.rules.beat;
    let t_fight = fight.rules.t_fight;
    run_for(&mut fight, &mut sched, 32.0 * beat, |f| {
        let ph = ((f.t - t_fight) / beat).rem_euclid(4.0);
        if ph < 0.05 {
            at_strike.push(dist(f));
        } else if (ph - 1.8).abs() < 0.05 {
            between.push(dist(f));
        }
    });
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    assert!(
        mean(&at_strike) < 1.5 + 0.4,
        "at its strikes it is {} away",
        mean(&at_strike)
    );
    assert!(mean(&between) > mean(&at_strike) + 0.5, "it never peels away");
}

#[test]
fn keep_holds_its_distance_and_circle_goes_round() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 4), false);
    fight.brain.minds[0].row = row(Plan::Keep { d: 2.6, pace: 1.0 });
    fight.brain.minds[1].row = row(Plan::Still);
    let mut sched = Schedule::new(&mut fight);
    run_for(&mut fight, &mut sched, 2.0, |_| {});
    let mut ds = Vec::new();
    run_for(&mut fight, &mut sched, 4.0, |f| ds.push(dist(f)));
    let mean = ds.iter().sum::<f64>() / ds.len() as f64;
    assert!((mean - 2.6).abs() < 0.5, "keep: mean distance {mean}");

    let mut fight = testing::fight(&reworked(&bare, 4), false);
    fight.brain.minds[0].row = row(Plan::Circle { d: 1.8, pace: 1.0 });
    fight.brain.minds[1].row = row(Plan::Still);
    fight.balls[1].p = [0.0, 0.0];
    let mut sched = Schedule::new(&mut fight);
    run_for(&mut fight, &mut sched, 2.0, |_| {});
    let angle = |f: &Fight| {
        let r = geom::sub(f.balls[0].p, f.balls[1].p);
        bf_core::dmath::atan2(r[1], r[0])
    };
    let (mut swept, mut last, mut ds) = (0.0, angle(&fight), Vec::new());
    run_for(&mut fight, &mut sched, 4.0, |f| {
        let a = angle(f);
        swept += geom::wrap(a - last);
        last = a;
        ds.push(dist(f));
    });
    let mean = ds.iter().sum::<f64>() / ds.len() as f64;
    assert!((mean - 1.8).abs() < 0.4, "circle: mean distance {mean}");
    assert!(f64::abs(swept) > std::f64::consts::PI, "circle: swept only {swept} rad");
}

#[test]
fn herd_stands_on_the_centre_side_and_cut_off_catches_a_flier() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 4), false);
    fight.brain.minds[0].row = row(Plan::Herd {
        stand: 1.4,
        burst: 1.5,
        out: 2.6,
    });
    fight.brain.minds[1].row = row(Plan::Still);
    fight.balls[1].p = [1.6, 0.4];
    let mut sched = Schedule::new(&mut fight);
    run_for(&mut fight, &mut sched, 3.0, |_| {});
    let foe = fight.balls[1].p;
    let me = fight.balls[0].p;
    assert!(geom::norm(me) < geom::norm(foe), "the herder is not on the centre side");
    assert!(
        (dist(&fight) - 1.4).abs() < 0.5,
        "the herder stands {} away",
        dist(&fight)
    );

    // the enemy flies as balls always have; the cutter gets within its reach
    let mut fight = testing::fight(&reworked(&bare, 6), false);
    fight.brain.minds[0].row = row(Plan::CutOff {
        reach: 1.4,
        pace: 1.2,
        out: 2.6,
    });
    let mut sched = Schedule::new(&mut fight);
    let mut nearest = f64::MAX;
    run_for(&mut fight, &mut sched, 4.0, |f| nearest = nearest.min(dist(f)));
    assert!(nearest < 1.4 + 0.3, "the cutter never got nearer than {nearest}");
}

#[test]
fn a_charge_winds_up_on_the_beat_dashes_straight_and_is_announced() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 4), false);
    let p = Charge {
        every: 4.0,
        wind: 1.0,
        run: 1.1,
        dash: 2.7,
        out: 2.4,
    };
    fight.brain.minds[0].row = row(Plan::Charge(p));
    fight.brain.minds[1].row = row(Plan::Still);
    let mut sched = Schedule::new(&mut fight);
    let (beat, t_fight, dt) = (fight.rules.beat, fight.rules.t_fight, fight.rules.dt);
    let mut top = 0.0f64;
    run_for(&mut fight, &mut sched, 7.9 * beat, |f| {
        if f.brain.minds[0].mode == 2 {
            top = top.max(geom::norm(f.balls[0].v));
            assert_eq!(f.brain.tells.iter().filter(|t| t.who == 0).count(), 1);
        }
    });
    let tells = kinds(&fight.events, "tell");
    let dashes = kinds(&fight.events, "dash");
    assert_eq!((tells.len(), dashes.len()), (2, 2), "{:?}", fight.events);
    for (tell, dash) in tells.iter().zip(&dashes) {
        let cyc = (tell.t - t_fight) / beat;
        assert!(
            (cyc - cyc.round()).abs() < 2.0 * dt / beat && (cyc.round() as i64) % 4 == 0,
            "wind-up at beat {cyc}"
        );
        assert!(
            ((dash.t - tell.t) / beat - 1.0).abs() < 2.0 * dt / beat,
            "the dash is not a beat later"
        );
        assert_eq!(tell.fields[0], Value::Int(0));
        assert_eq!(tell.fields[1], Value::Float(1.0 * beat));
    }
    assert!(top > 2.3 * fight.rules.v, "the dash only reached {top}");
    // a dash ends on contact: it barges the enemy away (a knock, an event) and does not grind against it
    let barges = kinds(&fight.events, "barge");
    assert!(!barges.is_empty(), "{:?}", fight.events);
    assert_eq!(barges[0].fields[0], Value::Int(0));
    assert!(
        kinds(&fight.events, "clash").len() <= 8,
        "{} clashes",
        kinds(&fight.events, "clash").len()
    );
}

#[test]
fn a_barge_is_harder_from_a_heavier_fighter() {
    let push = |me: f64, foe: f64| {
        let bare = testing::bare_pair();
        let mut fight = testing::fight(&reworked(&bare, 4), false);
        fight.balls[0].mass = Some(me);
        fight.balls[1].mass = Some(foe);
        fight.brain.minds[0].row = row(Plan::Charge(Charge {
            every: 4.0,
            wind: 1.0,
            run: 1.1,
            dash: 2.7,
            out: 2.4,
        }));
        fight.brain.minds[1].row = row(Plan::Still);
        fight.balls[0].p = [-1.2, 0.0];
        fight.balls[1].p = [1.2, 0.0];
        let mut sched = Schedule::new(&mut fight);
        let mut top = 0.0f64;
        let secs = 3.0 * fight.rules.beat;
        run_for(&mut fight, &mut sched, secs, |f| top = top.max(f.balls[1].boost));
        top
    };
    let (heavy, even, light) = (push(4.0, 1.0), push(2.0, 2.0), push(1.0, 4.0));
    assert!(heavy > even && even > light && light > 0.0, "{heavy} {even} {light}");
    // a heavy fighter's barge is a heavy knock: twice as far, and the next rope is a slam
    assert!(heavy >= blocks::BARGE_MAX * pacing::KNOCK_X * 0.9, "{heavy}");
}

#[test]
fn a_fighter_that_lands_nothing_for_long_sends_both_charging() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.brain.minds[0].row = row(Plan::Keep { d: 3.0, pace: 1.0 });
    fight.brain.minds[1].row = row(Plan::Keep { d: 3.0, pace: 1.0 });
    let mut sched = Schedule::new(&mut fight);
    let (beat, dt) = (fight.rules.beat, fight.rules.dt);
    // the left fighter keeps landing (so there is no dead air); the right one lands nothing
    let steps = |beats: f64| (beats * beat / dt) as usize;
    let mut step = |fight: &mut Fight| {
        let now = fight.t.max(fight.rules.t_fight);
        fight.brain.pacing.t_last_hit = Some(now);
        fight.brain.pacing.t_last_own[0] = Some(now);
        sched.step(fight);
    };
    for _ in 0..steps(pacing::DROUGHT_BEATS - 0.2) {
        step(&mut fight);
    }
    assert!(kinds(&fight.events, "tell").is_empty(), "{:?}", fight.events);
    for _ in 0..steps(2.0) {
        step(&mut fight);
    }
    let who: Vec<_> = kinds(&fight.events, "tell")
        .iter()
        .map(|e| e.fields[0].clone())
        .collect();
    assert!(who.contains(&Value::Int(0)) && who.contains(&Value::Int(1)), "{who:?}");
}

#[test]
fn a_fighter_is_sent_flying_at_most_once_in_a_while() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.knock(1, [1.0, 0.0], 1.0);
    assert_eq!(fight.balls[1].boost, 1.0 * pacing::KNOCK_X);
    fight.balls[1].boost = 0.0;
    fight.knock(1, [1.0, 0.0], 1.0);
    assert_eq!(
        fight.balls[1].boost, 1.0,
        "a second heavy knock at once is an ordinary one"
    );
    // a hit of 4% of full HP sends its victim flying whatever its weapon's knock, by the attack's own size
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.rules.dmg_scale = 0.5;
    let at = fight.balls[1].p;
    assert!(fight.damage(0, 1, 4.0, "test", at, 0));
    assert_eq!(fight.balls[1].boost, pacing::KNOCK_HEAVY * pacing::KNOCK_X);
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    assert!(fight.damage(0, 1, 3.9, "test", at, 0));
    assert_eq!(fight.balls[1].boost, 0.0);
}

#[test]
fn the_aim_leads_a_steering_enemy_along_its_curve() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.brain.minds[1].row = row(Plan::Circle { d: 2.0, pace: 1.0 });
    fight.balls[0].p = [0.0, 0.0];
    fight.balls[1].p = [2.0, 0.0];
    fight.balls[1].v = [0.0, 2.6];
    // a quarter turn of the circle later it is still 2.0 from the aimer, not out along the tangent
    let secs = std::f64::consts::FRAC_PI_2 * 2.0 / 2.6;
    let to = geom::add(fight.balls[1].p, lead(&fight, [0.0, 0.0], 1, secs));
    assert!((geom::norm(to) - 2.0).abs() < 1e-9 && to[1] > 1.9, "{to:?}");
    // an enemy flying from a knock keeps its line
    fight.balls[1].boost = 1.0;
    assert_eq!(lead(&fight, [0.0, 0.0], 1, 0.5), [0.0, 1.3]);
}

#[test]
fn the_dummy_does_what_its_form_says() {
    let pair = roster_pair("TRUMPET", starter::DUMMY);
    let moved = |form: i64, secs: f64| {
        let mut setup = reworked(&pair, 3);
        setup.rules.forms = (form != 1).then_some([1, form]);
        let mut fight = testing::fight(&setup, false);
        fight.brain.minds[0].row = row(Plan::Keep { d: 2.6, pace: 1.0 });
        let from = fight.balls[1].p;
        let mut sched = Schedule::new(&mut fight);
        let (mut path, mut last) = (0.0, from);
        run_for(&mut fight, &mut sched, secs, |f| {
            path += geom::norm(geom::sub(f.balls[1].p, last));
            last = f.balls[1].p;
        });
        (path, fight)
    };
    assert_eq!(
        starter::DUMMY_BEHAVIOURS.map(|(name, _)| name),
        ["still", "straight", "strafing", "charging", "keep-away", "dodging"]
    );
    let (still, _) = moved(1, 3.0);
    assert!(still < 0.3, "the still dummy moved {still}");
    // straight: the shared speed, as balls fly today
    let (straight, fight) = moved(2, 3.0);
    assert!((straight - 3.0 * fight.rules.v).abs() < 0.2, "{straight}");
    // strafing: it changes pace and hands
    let (strafe, _) = moved(3, 6.0);
    assert!(strafe > 6.0, "the strafing dummy only moved {strafe}");
    // charging: wind-ups and dashes of its own
    let (_, fight) = moved(4, 6.0);
    assert!(
        kinds(&fight.events, "dash")
            .iter()
            .any(|e| e.fields[0] == Value::Int(1))
    );
    // keep-away: it ends far from the fighter
    let (_, fight) = moved(5, 4.0);
    assert!(dist(&fight) > 2.4, "{}", dist(&fight));
    // dodging: still until something is announced
    let (dodging, _) = moved(6, 3.0);
    assert!(
        dodging < 0.3,
        "the dodging dummy moved {dodging} with nothing announced"
    );
}

#[test]
fn every_starter_lands_on_the_still_dummy() {
    let all: Vec<&str> = starter::ROWS
        .iter()
        .map(|r| r.name)
        // the developer fighter has no starter attack
        .filter(|n| *n != starter::DUMMY)
        .collect();
    let mut none = Vec::new();
    for name in all {
        let pair = roster_pair(name, starter::DUMMY);
        let landed = (1..=3).any(|seed| {
            let mut fight = testing::fight(&reworked(&pair, seed), false);
            let mut sched = Schedule::new(&mut fight);
            let t_end = fight.rules.t_fight + 30.0;
            while fight.t < t_end && fight.balls[1].hp > 0.0 {
                sched.step(&mut fight);
            }
            kinds(&fight.events, "hit").iter().any(|e| e.fields[0] == Value::Int(0))
        });
        if !landed {
            none.push(name);
        }
    }
    assert!(none.is_empty(), "no hit on the still dummy in 30 s: {none:?}");
}

#[test]
fn a_fighter_steps_out_of_an_announced_lane_unless_it_is_staggered() {
    let bare = testing::bare_pair();
    let mut stepped_out = 0;
    for seed in 1..=8 {
        let mut fight = testing::fight(&reworked(&bare, seed), false);
        // a herder whose place is the middle of the lane: left to itself it stays in it
        fight.brain.minds[0].row = row(Plan::Herd {
            stand: 2.2,
            burst: 1.0,
            out: 2.2,
        });
        fight.brain.minds[1].row = row(Plan::Still);
        fight.balls[0].p = [0.0, 0.0];
        fight.balls[0].v = [-fight.rules.v, 0.0];
        fight.balls[1].p = [-2.2, 0.0];
        let mut sched = Schedule::new(&mut fight);
        run_for(&mut fight, &mut sched, 0.1, |_| {});
        let lane = Shape::Line {
            p0: [-2.2, fight.balls[0].p[1]],
            u: [1.0, 0.0],
            len: 5.0,
            half: 0.85,
        };
        let t_hit = fight.t + 0.7;
        tells::publish(&mut fight, 1, lane, t_hit);
        let y0 = fight.balls[0].p[1];
        run_for(&mut fight, &mut sched, 0.65, |_| {});
        let out = (fight.balls[0].p[1] - y0).abs() > 0.85;
        let missed = fight.brain.minds[0].danger_missed;
        assert_eq!(kinds(&fight.events, "dodge").len(), usize::from(!missed), "seed {seed}");
        assert!(out != missed, "seed {seed}: out {out}, misread {missed}");
        stepped_out += usize::from(out);
    }
    assert!(stepped_out >= 5, "only {stepped_out} of 8 stepped out");

    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.brain.minds[0].row = row(Plan::Keep { d: 2.5, pace: 0.6 });
    fight.balls[0].p = [0.0, 0.0];
    let mut sched = Schedule::new(&mut fight);
    let t_hit = fight.t + 0.5;
    tells::publish(&mut fight, 1, Shape::Circle { c: [0.0, 0.0], r: 1.5 }, t_hit);
    fight.balls[0].boost = 3.0;
    run_for(&mut fight, &mut sched, 0.3, |_| {});
    assert!(kinds(&fight.events, "dodge").is_empty(), "a staggered fighter dodged");
}

#[test]
fn a_heavy_knock_is_doubled_and_a_tap_is_not() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.knock(1, [1.0, 0.0], 0.5);
    assert_eq!(fight.balls[1].boost, 0.5);
    fight.balls[1].boost = 0.0;
    fight.knock(1, [1.0, 0.0], 0.9);
    assert_eq!(fight.balls[1].boost, 0.9 * pacing::KNOCK_X);
    let mut plain = testing::fight(&testing::bare_setup(&bare, 1), false);
    plain.knock(1, [1.0, 0.0], 0.9);
    assert_eq!(plain.balls[1].boost, 0.9);
}

#[test]
fn after_a_heavy_hit_the_attacker_gets_one_follow_up_then_rests_two_beats() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    let mut sched = Schedule::new(&mut fight);
    run_for(&mut fight, &mut sched, 0.5, |_| {});
    assert!(pacing::may_engage(&fight, 0));
    let at = fight.balls[1].p;
    assert!(fight.damage(0, 1, 2.0, "test", at, 0));
    fight.knock(1, [1.0, 0.0], 1.0);
    let t0 = fight.t;
    // the victim is flying: the follow-up is open
    assert!(pacing::may_follow(&fight, 0) && pacing::may_engage(&fight, 0));
    run_for(&mut fight, &mut sched, 0.1, |_| {});
    let at = fight.balls[1].p;
    assert!(fight.damage(0, 1, 1.0, "test", at, 0));
    assert!(
        !pacing::may_follow(&fight, 0) && !pacing::may_engage(&fight, 0),
        "a second follow-up is open"
    );
    // the victim is free all along
    assert!(pacing::may_engage(&fight, 1));
    let beat = fight.rules.beat;
    let left = t0 + 2.0 * beat - fight.t - 0.02;
    run_for(&mut fight, &mut sched, left, |f| assert!(!pacing::may_engage(f, 0)));
    run_for(&mut fight, &mut sched, 0.05, |_| {});
    assert!(pacing::may_engage(&fight, 0));
    // under a quarter of its HP it never rests
    fight.knock(1, [1.0, 0.0], 1.0);
    fight.balls[1].boost = 0.0;
    assert!(!pacing::may_engage(&fight, 0));
    fight.balls[0].hp = 24.0;
    assert!(pacing::may_engage(&fight, 0));
}

#[test]
fn a_rope_slam_hurts_once_throws_back_and_can_knock_out() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.balls[0].p = [-1.0, 0.0];
    fight.balls[1].p = [2.0, 0.0];
    let mut sched = Schedule::new(&mut fight);
    fight.knock(1, [1.0, 0.0], 1.0);
    run_for(&mut fight, &mut sched, 0.4, |_| {});
    let slams = kinds(&fight.events, "rope_slam");
    assert_eq!(slams.len(), 1, "{:?}", fight.events);
    assert_eq!(slams[0].fields[0], Value::Int(1));
    let hits = kinds(&fight.events, "hit");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].fields[5], Value::Str("rope_slam".into()));
    assert_eq!(fight.balls[1].hp, 100.0 - pacing::SLAM_DMG);
    assert_eq!(fight.balls[0].dealt, pacing::SLAM_DMG);
    assert!(fight.balls[1].v[0] < 0.0, "not thrown back toward the middle");
    // a slam is not the attacker's follow-up
    assert!(!fight.brain.pacing.followed[0]);
    // a second heavy knock at once: within the gap, no second slam
    fight.balls[1].p = [2.3, 0.0];
    fight.knock(1, [1.0, 0.0], 1.0);
    run_for(&mut fight, &mut sched, 0.3, |_| {});
    assert_eq!(kinds(&fight.events, "rope_slam").len(), 1);
    // and a slam can be the last hit (once it can be sent flying again)
    let wait = pacing::FLY_BEATS * fight.rules.beat;
    run_for(&mut fight, &mut sched, wait, |_| {});
    fight.balls[1].hp = 1.0;
    fight.balls[1].p = [2.0, 0.0];
    fight.knock(1, [1.0, 0.0], 1.0);
    run_for(&mut fight, &mut sched, 0.4, |_| {});
    assert_eq!(kinds(&fight.events, "rope_slam").len(), 2);
    assert!(fight.balls[1].hp < 0.0);
}

#[test]
fn dead_air_makes_both_fighters_charge_once() {
    let bare = testing::bare_pair();
    let mut fight = testing::fight(&reworked(&bare, 1), false);
    fight.brain.minds[0].row = row(Plan::Keep { d: 3.0, pace: 1.0 });
    fight.brain.minds[1].row = row(Plan::Keep { d: 3.0, pace: 1.0 });
    let mut sched = Schedule::new(&mut fight);
    let (beat, dt) = (fight.rules.beat, fight.rules.dt);
    for _ in 0..(7.9 * beat / dt) as usize {
        sched.step(&mut fight);
    }
    assert!(kinds(&fight.events, "tell").is_empty());
    for _ in 0..(4.0 * beat / dt) as usize {
        sched.step(&mut fight);
    }
    let who: Vec<&Value> = kinds(&fight.events, "tell").iter().map(|e| &e.fields[0]).collect();
    assert_eq!(who, [&Value::Int(0), &Value::Int(1)]);
    assert_eq!(kinds(&fight.events, "dash").len(), 2);
    assert!(
        fight.brain.minds.iter().all(|m| m.forced.is_none() && m.mode == 0),
        "the charge never ended"
    );
}

/// Every dead air sends both charging, not only the first: under the first edition a second forced charge never
/// started, and its fighter circled at half pace until the K.O.
#[test]
fn every_dead_air_makes_both_fighters_charge() {
    let charges = |n: i64| {
        let bare = testing::bare_pair();
        let mut fight = testing::fight(&edition(n, &bare, 1), false);
        fight.brain.minds[0].row = row(Plan::Keep { d: 3.0, pace: 1.0 });
        fight.brain.minds[1].row = row(Plan::Keep { d: 3.0, pace: 1.0 });
        let mut sched = Schedule::new(&mut fight);
        // nobody hits anybody: dead air at beat 8, 16, 24 and 32
        for _ in 0..(39.0 * fight.rules.beat / fight.rules.dt) as usize {
            sched.step(&mut fight);
        }
        let of = |kind: &str, k: usize| kinds(&fight.events, kind).iter().filter(|e| e.who() == Some(k)).count();
        let free = fight.brain.minds.iter().all(|m| m.forced.is_none() && m.mode == 0);
        ([of("tell", 0), of("dash", 0), of("tell", 1), of("dash", 1)], free)
    };
    assert_eq!(charges(2), ([4; 4], true));
    // a fight made under the first edition replays as it was
    assert_eq!(charges(1), ([1; 4], false));
}

/// A charger's own rhythm: each charge starts on its beat and winds up for as long as it says. Under the first edition
/// a charge that dead air forced was followed by one more at once, in the middle of its cycle, without its wind-up.
#[test]
fn a_charger_keeps_its_beat_after_a_forced_charge() {
    let wind_ups = |n: i64| {
        let bare = testing::bare_pair();
        let mut fight = testing::fight(&edition(n, &bare, 1), false);
        fight.brain.minds[0].row = row(Plan::Charge(Charge {
            every: 5.0,
            wind: 1.0,
            run: 1.1,
            dash: 2.7,
            out: 2.4,
        }));
        fight.brain.minds[1].row = row(Plan::Still);
        // out of the charger's way: it never reaches it, so nobody is knocked
        fight.balls[1].p = [2.4, 2.4];
        fight.balls[0].p = [-2.4, -2.4];
        let mut sched = Schedule::new(&mut fight);
        let (beat, t_fight, dt) = (fight.rules.beat, fight.rules.t_fight, fight.rules.dt);
        for _ in 0..(13.5 * beat / dt) as usize {
            sched.step(&mut fight);
            // held back from its enemy
            let p = fight.balls[0].p;
            fight.balls[0].p = [p[0].min(0.8), p[1].min(0.8)];
        }
        let mine: Vec<&Event> = fight.events.iter().filter(|e| e.who() == Some(0)).collect();
        let at = |e: &Event| ((e.t - t_fight) / beat * 10.0).round() / 10.0;
        let of = |kind: &str| -> Vec<f64> { mine.iter().filter(|e| e.kind == kind).map(|e| at(e)).collect() };
        (of("tell"), of("dash"))
    };
    // its own at beat 0 and 5, and dead air's at 9 (the beat after it is noticed), which takes the place of its own
    // at 10
    assert_eq!(wind_ups(2), (vec![0.0, 5.0, 9.0], vec![1.0, 6.0, 10.0]));
    assert_eq!(wind_ups(1), (vec![0.0, 5.0, 9.0, 11.1], vec![1.0, 6.0, 10.0, 11.1]));
}

/// What a charge announces comes true: the wind-up ends when it said, and a dash that starts runs. A fighter that was
/// flying over its beat leaves that charge out, and one knocked out of its wind-up for too long calls it off.
#[test]
fn a_charge_announces_only_what_it_does() {
    let bare = testing::bare_pair();
    let p = Charge {
        every: 4.0,
        wind: 1.0,
        run: 1.1,
        dash: 2.7,
        out: 2.4,
    };
    // the charger's enemy stands in the far corner, and the charger is sent flying at beat `at` for `secs`
    let charge = |n: i64, at: f64, beats: f64| {
        let mut fight = testing::fight(&edition(n, &bare, 1), false);
        fight.brain.minds[0].row = row(Plan::Charge(p));
        fight.brain.minds[1].row = row(Plan::Still);
        fight.balls[0].p = [-2.0, -2.0];
        fight.balls[1].p = [2.4, 2.4];
        let mut sched = Schedule::new(&mut fight);
        let (beat, t_fight) = (fight.rules.beat, fight.rules.t_fight);
        run_for(&mut fight, &mut sched, at * beat, |_| {});
        let steps = (beats * beat / fight.rules.dt).round() as usize;
        for _ in 0..steps {
            fight.balls[0].boost = STAGGER + 0.1;
            fight.brain.pacing.t_last_hit = Some(f64::MAX);
            fight.brain.pacing.t_last_own = [Some(f64::MAX); 2];
            sched.step(&mut fight);
        }
        fight.balls[0].boost = 0.0;
        let left = (7.9 - at - beats) * beat;
        run_for(&mut fight, &mut sched, left, |_| {});
        let round = |x: f64| (x * 10.0).round() / 10.0;
        let of = |kind: &str| -> Vec<(f64, f64)> {
            let mine = fight.events.iter().filter(|e| e.kind == kind && e.who() == Some(0));
            mine.map(|e| {
                // a `tell`'s seconds; a `dash`'s length, as the seconds it takes
                let secs = match kind {
                    "tell" => e.f(3),
                    _ => e.f(5) / (fight.rules.v * p.dash),
                };
                (round((e.t - t_fight) / beat), round(secs / beat))
            })
            .collect()
        };
        (of("tell"), of("dash"))
    };
    // undisturbed: a beat of wind-up, then the dash, at beat 0 and 4
    let whole = (vec![(0.0, 1.0), (4.0, 1.0)], vec![(1.0, 1.1), (5.0, 1.1)]);
    assert_eq!(charge(1, 6.5, 0.5), whole);
    assert_eq!(charge(2, 6.5, 0.5), whole);
    // flying over beat 4 until 4.3: a shorter wind-up, announced as that
    assert_eq!(charge(2, 3.8, 0.5).0, [(0.0, 1.0), (4.3, 0.7)]);
    // until 4.8, and until 5.5: no time left to wind up
    assert_eq!(charge(2, 3.8, 1.0), (vec![(0.0, 1.0)], vec![(1.0, 1.1)]));
    assert_eq!(charge(2, 3.8, 1.7), (vec![(0.0, 1.0)], vec![(1.0, 1.1)]));
    // knocked out of the wind-up until 5.5: the dash it still has time for
    assert_eq!(charge(2, 4.5, 1.0).1, [(1.0, 1.1), (5.5, 0.6)]);
    // until 6: called off
    assert_eq!(charge(2, 4.5, 1.5).1, [(1.0, 1.1)]);
    // the first edition announced a whole beat and a whole dash every time
    assert_eq!(charge(1, 3.8, 1.7).0, [(0.0, 1.0), (5.5, 1.0)]);
    assert_eq!(charge(1, 4.5, 1.5).1, [(1.0, 1.1), (6.0, 1.1)]);
}

#[test]
fn a_special_that_lands_near_waits_for_reach_or_its_deadline() {
    let roster = testing::roster();
    let mut setup = testing::episode_setup(&roster, 5);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    // TROMBONE's SAD TROMBONE is a shockwave; FLUTE's first unlock is not of a kind that lands near
    let mut fight = Fight::new(&setup, false).unwrap();
    fight.balls[0].p = [-2.0, 0.0];
    fight.balls[1].p = [2.0, 0.0];
    fight.t = 10.0;
    assert!(!pacing::holds_special(&mut fight, 0, Slot::Unlock1));
    assert!(pacing::holds_special(&mut fight, 1, Slot::Unlock1));
    assert!(pacing::holds_special(&mut fight, 1, Slot::Unlock1));
    let setups = kinds(&fight.events, "setup");
    assert_eq!(setups.len(), 1);
    assert_eq!(setups[0].fields[0], Value::Int(1));
    assert_eq!(setups[0].fields[1], Value::Str("SAD TROMBONE".into()));
    // in reach: it fires
    fight.balls[0].p = [0.5, 0.0];
    assert!(!pacing::holds_special(&mut fight, 1, Slot::Unlock1));
    // far again: a new wait, which ends at its deadline
    fight.balls[0].p = [-2.0, 0.0];
    assert!(pacing::holds_special(&mut fight, 1, Slot::Unlock1));
    fight.t += pacing::SETUP_BEATS * fight.rules.beat;
    assert!(!pacing::holds_special(&mut fight, 1, Slot::Unlock1));
    // without the rework nothing ever waits
    let mut plain = Fight::new(&testing::episode_setup(&roster, 5), false).unwrap();
    plain.balls[0].p = [-2.0, 0.0];
    plain.balls[1].p = [2.0, 0.0];
    assert!(!pacing::holds_special(&mut plain, 1, Slot::Unlock1));
}

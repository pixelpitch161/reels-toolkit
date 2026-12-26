//! Scripted fights for the Flute's second form: the strike that rears, locks and can be dodged, the thrown
//! baskets, the bodyguard, the blowpipe's sixteen darts, the dance, the king and its HP gate, the trapper's
//! footwork, and that the starter Flute is left alone.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// FLUTE and an opponent from the rosters.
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
    [find("FLUTE"), find(other)]
}

/// A rework fight with the FLUTE (left) in the form `form`.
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
fn place(f: &mut Fight, flute: V2, enemy: V2) {
    f.balls[0].p = flute;
    f.balls[0].v = [0.0, 0.0];
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// Sets a basket down at `at` whose cobra is already up.
fn risen_basket(f: &mut Fight, at: V2) -> i64 {
    let id = drop_basket(f, 0, at, MAX_BASKETS);
    let beat = f.rules.beat;
    basket_mut(f, 0, id).expect("the basket is down").t_drop -= beat;
    id
}

/// The form's own steps for `secs`, with the enemy held at `enemy` when given. No ball moves by itself here.
fn run(f: &mut Fight, secs: f64, enemy: Option<V2>) {
    let dt = f.rules.dt;
    for _ in 0..(secs / dt).round() as usize {
        if let Some(p) = enemy {
            f.balls[1].p = p;
        }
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

#[test]
fn only_a_reworked_flute_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let ready = |setup: &Setup| {
        let mut f = testing::fight(setup, false);
        let _sched = Schedule::new(&mut f);
        (on(&f, 0), on(&f, 1))
    };
    assert_eq!(ready(&rework(&p, 1, FORM)), (true, false), "the opponent is no flute");
    // its starter brain, a later form, and a fight without the ground rules are not this file's
    assert_eq!(ready(&rework(&p, 1, 1)), (false, false));
    assert_eq!(ready(&rework(&p, 1, FORM + 1)), (false, false));
    assert_eq!(ready(&testing::bare_setup(&p, 1)), (false, false));
    assert_eq!(crate::brain::starter::latest_form("FLUTE"), FORM);
    // the three moves this form replaces are the roster's, in their slots
    assert_eq!(p[0].unlock1.kind, AbilityKind::Haste);
    assert_eq!(p[0].unlock2.kind, AbilityKind::Dance);
    assert_eq!(p[0].low.kind, AbilityKind::Wave);
}

#[test]
fn the_starter_flute_fights_as_it_always_did() {
    // a whole fight in form 1 sends none of this form's events, and its cobras nip on the striker's own grid
    let p = pair("TRUMPET");
    let mut f = testing::fight(&rework(&p, 3, 1), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(20.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    for kind in [
        "fx_rear",
        "fx_aim",
        "fx_toss",
        "fx_guard_tell",
        "guard",
        "dart",
        "blowpipe",
        "king",
    ] {
        assert_eq!(count(&f.events, kind), 0, "{kind}");
    }
    assert!(count(&f.events, "basket") > 0 && count(&f.events, "strike") > 0);
    for how in ["guard", "dart", "dance_fang", "king"] {
        assert!(hits(&f.events, how).is_empty(), "{how}");
    }
}

#[test]
fn a_cobra_only_rears_with_the_enemy_in_reach_locks_and_bites() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    // the Flute stands well away, so its bodyguard has nothing to do
    place(&mut f, [-2.4, -2.4], [REACH + REACH_SLACK + 0.2, 0.0]);
    let id = risen_basket(&mut f, [0.0, 0.0]);
    // out of reach: it stays down; in reach but off the beat: it waits for the beat
    tick(&mut f, 0, 0);
    assert_eq!(count(&f.events, "fx_rear"), 0);
    let enemy = [2.0, 0.0];
    f.balls[1].p = enemy;
    tick(&mut f, 0, 2);
    assert_eq!(count(&f.events, "fx_rear"), 0);
    // on the beat it rears, for a whole beat
    let t0 = f.t;
    tick(&mut f, 0, 4);
    let rears = of_kind(&f.events, "fx_rear");
    assert_eq!(rears.len(), 1);
    assert_eq!(rears[0].fields[1], Value::Int(id));
    assert!((num(&rears[0].fields[2]) - REAR_BEATS * beat).abs() < 1e-9);
    // and does not rear twice
    tick(&mut f, 0, 8);
    assert_eq!(count(&f.events, "fx_rear"), 1);
    run(&mut f, (REAR_BEATS + 0.5) * beat, Some(enemy));
    // the lane locks a third of a beat before it goes
    let aim = of_kind(&f.events, "fx_aim");
    let strike = of_kind(&f.events, "strike");
    assert_eq!((aim.len(), strike.len()), (1, 1));
    assert!((strike[0].t - t0 - REAR_BEATS * beat).abs() <= dt + 1e-9);
    assert!((strike[0].t - aim[0].t - LOCK_BEATS * beat).abs() <= dt + 1e-9);
    assert!(
        num(&aim[0].fields[4]).abs() < 1e-6,
        "the lane points at the still enemy"
    );
    // it bites what is on the lane, for the strike's damage
    let fang = hits(&f.events, "fang");
    assert_eq!(fang.len(), 1);
    took(&f, fang[0], DMG_FANG);
    let bite = of_kind(&f.events, "fx_bite");
    assert_eq!(bite[0].fields[2], Value::Int(1));
    // it rests two beats before it rears again (the striker's own step has taken the lunge back by then)
    let t_bite = bite[0].t;
    basket_mut(&mut f, 0, id).expect("its basket").strike = None;
    f.t = t_bite + (REST_BEATS - 0.25) * beat;
    tick(&mut f, 0, 12);
    assert_eq!(count(&f.events, "fx_rear"), 1, "still resting");
    f.t = t_bite + REST_BEATS * beat + dt;
    tick(&mut f, 0, 16);
    assert_eq!(count(&f.events, "fx_rear"), 2);
}

#[test]
fn a_strike_can_be_dodged_once_its_lane_has_locked() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    place(&mut f, [-2.4, -2.4], [2.0, 0.0]);
    risen_basket(&mut f, [0.0, 0.0]);
    tick(&mut f, 0, 0);
    // the enemy stands until the lane locks, then steps aside
    for _ in 0..((REAR_BEATS + 0.5) * beat / dt).round() as usize {
        if count(&f.events, "fx_aim") == 1 {
            f.balls[1].p = [2.0, 1.4];
        }
        step(&mut f, 0, dt);
        f.t += dt;
    }
    assert_eq!(count(&f.events, "strike"), 1);
    assert!(hits(&f.events, "fang").is_empty(), "the bite went down the locked lane");
    assert_eq!(of_kind(&f.events, "fx_bite")[0].fields[2], Value::Int(0));
    // the enemy's brain was told the lane when it locked
    assert_eq!(f.brain.tells.len(), 1);
}

#[test]
fn a_basket_is_thrown_every_four_beats_and_three_stay_down() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    place(&mut f, [-2.0, 0.0], [1.5, 0.5]);
    let mut first = None;
    for kb in 0..24 {
        // the enemy wanders, so the baskets land apart
        f.balls[1].p = [1.5 - 0.15 * kb as f64, 0.5 + 0.08 * kb as f64];
        let before = count(&f.events, "fx_toss");
        beat_of(&mut f, kb);
        let thrown = count(&f.events, "fx_toss") - before;
        assert_eq!(thrown, usize::from(kb % TOSS_EVERY == 0), "beat {kb}");
        if thrown == 1 {
            let toss = *of_kind(&f.events, "fx_toss").last().unwrap();
            assert!(
                (num(&toss.fields[5]) - TOSS_BEATS * beat).abs() < 1e-9,
                "a beat in the air"
            );
            assert!(baskets(&f, 0).len() <= MAX_BASKETS);
        }
        run(&mut f, beat, None);
        assert!(baskets(&f, 0).len() <= MAX_BASKETS, "beat {kb}");
        first = first.or(baskets(&f, 0).first().map(|b| b.id));
    }
    // six throws: three stay, and each landing past the third took the oldest back
    let landed = of_kind(&f.events, "basket");
    assert_eq!(landed.len(), 6);
    assert_eq!(baskets(&f, 0).len(), MAX_BASKETS);
    assert_eq!(landed[2].fields[4], Value::Int(-1));
    assert_eq!(landed[3].fields[4], Value::Int(first.expect("a basket landed")));
}

#[test]
fn a_basket_is_thrown_to_where_the_enemy_is_going_and_clear_of_one_already_there() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-2.0, 0.0], [0.5, -1.0]);
    // the enemy heads up the ring: the basket goes ahead of it
    f.balls[1].v = [0.0, 1.5];
    beat_of(&mut f, 0);
    let toss = of_kind(&f.events, "fx_toss");
    let to = [num(&toss[0].fields[3]), num(&toss[0].fields[4])];
    assert!(to[1] > -1.0 + 0.5, "ahead of the enemy: {to:?}");
    // an enemy standing on a basket: the next one lands a step clear of it
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [-2.0, 0.0], [0.5, -1.0]);
    risen_basket(&mut f, [0.5, -1.0]);
    beat_of(&mut f, 0);
    let toss = of_kind(&f.events, "fx_toss");
    let to = [num(&toss[0].fields[3]), num(&toss[0].fields[4])];
    assert!((geom::norm(geom::sub(to, [0.5, -1.0])) - TOSS_APART).abs() < 1e-9);
}

/// The form's beat `kb`.
fn beat_of(f: &mut Fight, kb: i64) {
    beat(f, 0, kb);
}

#[test]
fn the_bodyguard_bites_who_touches_the_flute_and_then_rests_three_beats() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat, r) = (f.rules.dt, f.rules.beat, f.rules.r);
    // a step away: nothing
    place(&mut f, [0.0, 0.0], [2.0 * r + GUARD_NEAR + 0.2, 0.0]);
    tick(&mut f, 0, 0);
    assert_eq!(count(&f.events, "fx_guard_tell"), 0);
    // in touch: it has seen them, and a quarter of a beat later it strikes
    let touch = [2.0 * r + 0.1, 0.0];
    f.balls[1].p = touch;
    let t0 = f.t;
    tick(&mut f, 0, 1);
    assert_eq!(count(&f.events, "fx_guard_tell"), 1);
    run(&mut f, 0.5 * beat, Some(touch));
    let guard = of_kind(&f.events, "guard");
    assert_eq!(guard.len(), 1);
    assert!((guard[0].t - t0 - GUARD_TELL_BEATS * beat).abs() <= dt + 1e-9);
    assert_eq!(guard[0].fields[2], Value::Int(1));
    let bit = hits(&f.events, "guard");
    assert_eq!(bit.len(), 1);
    took(&f, bit[0], DMG_GUARD);
    // still in touch: not again for three beats
    f.t = t0 + (GUARD_REST_BEATS - 0.25) * beat;
    tick(&mut f, 0, 12);
    assert_eq!(count(&f.events, "fx_guard_tell"), 1);
    f.t = t0 + GUARD_REST_BEATS * beat + dt;
    tick(&mut f, 0, 13);
    assert_eq!(count(&f.events, "fx_guard_tell"), 2);
    // an enemy that got away in time is not bitten
    run(&mut f, 0.5 * beat, Some([2.0 * r + GUARD_REACH + 0.3, 0.0]));
    assert_eq!(count(&f.events, "guard"), 2);
    assert_eq!(hits(&f.events, "guard").len(), 1);
}

#[test]
fn the_blowpipe_fires_sixteen_darts_in_four_beats() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    let enemy = [1.5, 0.0];
    place(&mut f, [-2.0, 0.0], enemy);
    let t0 = f.t;
    assert!(fire(&mut f, 0, &p[0].unlock1));
    assert_eq!(count(&f.events, "blowpipe"), 1);
    assert_eq!(count(&f.events, "haste"), 0, "in place of the speed-up");
    // it stands while it blows
    let v = View::of(&mut f, 0);
    assert_eq!(want(&f, 0, &v).expect("its own footwork").pace, 0.0);
    // a second special while the pipe is out is swallowed
    assert!(fire(&mut f, 0, &p[0].unlock2));
    assert_eq!(count(&f.events, "dance"), 0);
    // the sixteenths of the next six beats
    let s16 = beat / 4.0;
    let mut k16 = 0;
    while f.t < t0 + 6.0 * beat {
        if f.t + 1e-9 >= t0 + k16 as f64 * s16 {
            tick(&mut f, 0, k16);
            k16 += 1;
        }
        f.balls[1].p = enemy;
        step(&mut f, 0, dt);
        f.t += dt;
    }
    let darts = of_kind(&f.events, "dart");
    assert_eq!(darts.len(), 16);
    assert!(darts[0].t >= t0 + PIPE_BREATH_BEATS * beat - 1e-9, "after the breath");
    assert!(darts[15].t < t0 + (PIPE_BREATH_BEATS + PIPE_BEATS) * beat);
    for (n, d) in darts.iter().enumerate() {
        assert_eq!(d.fields[7], Value::Int(n as i64), "each its own note");
    }
    for pair in darts.windows(2) {
        assert!((pair[1].t - pair[0].t - s16).abs() <= dt + 1e-9, "one a sixteenth");
    }
    // a still enemy takes them all, each for a dart's damage
    let stuck = hits(&f.events, "dart");
    assert_eq!(stuck.len(), 16);
    for h in &stuck {
        took(&f, h, DMG_DART);
    }
    assert_eq!(count(&f.events, "dart_hit"), 16);
    // then the pipe is away and the Flute moves again
    assert_eq!(count(&f.events, "fx_pipe_end"), 1);
    let v = View::of(&mut f, 0);
    assert!(want(&f, 0, &v).expect("its own footwork").pace > 0.0);
}

#[test]
fn the_dance_gathers_for_three_beats_and_then_every_cobra_strikes() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    let enemy = [0.5, 0.0];
    place(&mut f, [-2.4, -2.4], enemy);
    for at in [[-2.0, 1.5], [2.0, 2.0], [1.0, -2.2]] {
        risen_basket(&mut f, at);
    }
    let t0 = f.t;
    assert!(fire(&mut f, 0, &p[0].unlock2));
    let dance = of_kind(&f.events, "dance");
    assert_eq!(dance.len(), 1);
    assert!((num(&dance[0].fields[1]) - DANCE_GATHER_BEATS * beat).abs() < 1e-9);
    // while they gather nothing strikes, no cobra rears by itself and no basket is thrown
    run(&mut f, (DANCE_GATHER_BEATS - 0.1) * beat, Some(enemy));
    tick(&mut f, 0, 4);
    beat_of(&mut f, 4);
    assert_eq!(count(&f.events, "fx_rear"), 0);
    assert_eq!(count(&f.events, "strike"), 0);
    assert_eq!(count(&f.events, "fx_toss"), 0);
    // they stand in a ring round the enemy
    for b in baskets(&f, 0) {
        let d = geom::norm(geom::sub(b.cp, enemy));
        assert!((d - DANCE_RING).abs() < 0.05, "cobra {} is {d} from the enemy", b.id);
        assert!(geom::norm(geom::sub(b.cp, b.home)) > 0.5, "off its basket");
    }
    // then all three rear and strike inward at once
    run(&mut f, (DANCE_BEATS - DANCE_GATHER_BEATS + 0.2) * beat, Some(enemy));
    assert_eq!(count(&f.events, "dance_strike"), 1);
    let strikes = of_kind(&f.events, "strike");
    assert_eq!(strikes.len(), 3);
    for s in &strikes {
        assert!((s.t - t0 - (DANCE_GATHER_BEATS + DANCE_REAR_BEATS) * beat).abs() <= 2.0 * dt + 1e-9);
    }
    let bites = hits(&f.events, "dance_fang");
    assert_eq!(bites.len(), 3);
    for h in &bites {
        took(&f, h, DMG_DANCE);
    }
    // and it is over after four beats
    let end = of_kind(&f.events, "fx_dance_end");
    assert_eq!(end.len(), 1);
    assert!((end[0].t - t0 - DANCE_BEATS * beat).abs() <= 2.0 * dt + 1e-9);
    assert!(!f.brain.flute[0].busy());
}

#[test]
fn the_king_stands_eight_beats_and_bites_hard() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    let enemy = [1.0, 0.0];
    place(&mut f, [-2.0, 0.0], enemy);
    for at in [[-1.0, 2.0], [2.0, 2.0]] {
        risen_basket(&mut f, at);
    }
    let t0 = f.t;
    assert!(fire(&mut f, 0, &p[0].low));
    assert_eq!(count(&f.events, "wave"), 0, "in place of the wave");
    // every basket is taken back and the king's comes up between the two
    assert_eq!(count(&f.events, "fx_basket_gone"), 2);
    let king = of_kind(&f.events, "king");
    assert_eq!(king.len(), 1);
    assert!((8.0..9.0).contains(&KING_BEATS));
    assert!((num(&king[0].fields[2]) - KING_BEATS * beat).abs() < 1e-9);
    let at = [num(&king[0].fields[3]), num(&king[0].fields[4])];
    assert!(at[0] > -2.0 && at[0] < enemy[0] && at[1].abs() < 1e-9);
    assert_eq!(baskets(&f, 0).len(), 1);
    let size = of_kind(&f.events, "fx_size");
    assert_eq!(num(&size[0].fields[2]), KING_SIZE);
    // while it stands no basket is thrown
    beat_of(&mut f, 4);
    assert_eq!(count(&f.events, "fx_toss"), 0);
    run(&mut f, (KING_BEATS + 0.2) * beat, Some(enemy));
    // it reared every two beats from the first, with the king's reach, and bit for the king's damage
    let rears = of_kind(&f.events, "fx_rear");
    assert_eq!(rears.len(), 4);
    for (n, r) in rears.iter().enumerate() {
        let due = t0 + (KING_FIRST_BEATS + KING_EVERY_BEATS * n as f64) * beat;
        assert!((r.t - due).abs() <= dt + 1e-9, "rear {n}");
        assert_eq!(num(&r.fields[3]), KING_REACH);
    }
    const { assert!(KING_REACH > REACH + 1.0) };
    let bites = hits(&f.events, "king");
    assert_eq!(bites.len(), 4);
    for h in &bites {
        took(&f, h, DMG_KING);
    }
    const { assert!(DMG_KING > 2.0 * DMG_FANG) };
    // then it is gone, and its basket with it
    let end = of_kind(&f.events, "fx_king_end");
    assert_eq!(end.len(), 1);
    assert!((end[0].t - t0 - KING_BEATS * beat).abs() <= dt + 1e-9);
    assert!(baskets(&f, 0).is_empty());
    assert!(!f.brain.flute[0].busy());
}

#[test]
fn the_king_only_comes_under_25_hp() {
    // 25 of the engine's 100: the 250 HP the app shows
    let p = pair("HORN");
    let mut kings = 0;
    for seed in 1..=6 {
        let mut f = testing::fight(&rework(&p, seed, FORM), false);
        let mut sched = Schedule::new(&mut f);
        let mut seen = 0;
        for _ in 0..(60.0 / f.rules.dt) as usize {
            sched.step(&mut f);
            for e in &f.events[seen..] {
                if e.kind == "king" && e.fields[0] == Value::Int(0) {
                    kings += 1;
                    assert!(f.balls[0].hp < 25.0, "seed {seed}: the king at {} HP", f.balls[0].hp);
                }
            }
            seen = f.events.len();
            if f.balls.iter().any(|b| b.hp <= 0.0) {
                break;
            }
        }
    }
    assert!(kings > 0, "no fight came to the king");
}

#[test]
fn the_trapper_circles_and_runs_ahead_of_the_enemy_before_each_basket() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    place(&mut f, [-2.0, -1.0], [0.4, 0.0]);
    // the enemy heads up the ring
    f.balls[1].v = [0.0, 3.0];
    beat_of(&mut f, 4);
    let t0 = f.t;
    let mut trapping = Vec::new();
    for tenth in 0..40 {
        f.t = t0 + f64::from(tenth) * 0.1 * beat;
        let v = View::of(&mut f, 0);
        let w = want(&f, 0, &v).expect("its own footwork");
        let (circle, cut) = (
            blocks::circle(&v, CIRCLE, CIRCLE_PACE),
            blocks::cut_off(&v, TRAP_REACH, TRAP_PACE),
        );
        let trap = f64::from(tenth) * 0.1 >= TRAP_FROM - 1e-9;
        let like = if trap { cut } else { circle };
        assert_eq!((w.dir, w.pace), (like.dir, like.pace), "{tenth} tenths of a beat in");
        if trap {
            trapping.push(w);
        }
    }
    // the last beat and a half before the next basket it runs to where the enemy is going, not at where it is
    assert_eq!(trapping.len(), 17);
    let to_enemy = unit(geom::sub(f.balls[1].p, f.balls[0].p));
    assert!(
        trapping[0].dir[1] > to_enemy[1] + 0.1,
        "it leads the enemy: {:?}",
        trapping[0].dir
    );
    // the opponent's footwork is not this file's
    let v = View::of(&mut f, 1);
    assert!(want(&f, 1, &v).is_none());
}

//! Scripted fights for the Euphonium's second form: the mark that creeps and locks, point blank, the craters, the
//! band's open lane, the switch and what calls it off, and the big one's HP gate and its damage by distance.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// EUPHONIUM and an opponent from the rosters.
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
    [find("EUPHONIUM"), find(other)]
}

/// A rework fight with the EUPHONIUM (left) in its newest form.
fn form2<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    form_n(pair, seed, FORM)
}

/// A rework fight with the EUPHONIUM (left) in form `n`.
fn form_n<'a>(pair: &'a [FighterCfg; 2], seed: u64, n: i64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(n), Value::Int(1)]);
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
fn place(f: &mut Fight, euph: V2, enemy: V2) {
    f.balls[0].p = euph;
    f.balls[0].v = [0.0, 0.0];
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// One of its shells has just landed at `at`.
fn landed(f: &mut Fight, at: V2, salvo: i64) {
    f.ev("shell", 0, vec![fv(at[0]), fv(at[1]), Value::Int(0), Value::Int(salvo)]);
}

/// The shell it fired last has just landed at `at`.
fn last_landed(f: &mut Fight, at: V2) {
    let salvo = f.next_salvo - 1;
    landed(f, at, salvo);
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
}

fn count(events: &[Event], kind: &str) -> usize {
    events.iter().filter(|e| e.kind == kind).count()
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        Value::Int(i) => *i as f64,
        other => panic!("{other:?} is not a number"),
    }
}

#[test]
fn only_a_reworked_euphonium_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let f = testing::fight(&form2(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no euphonium");
    // its starter brain, and a fight without the ground rules, go as they always have
    let mut starter = testing::bare_setup(&p, 1);
    starter
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    assert!(!on(&testing::fight(&starter, false), 0));
    assert!(!on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    assert_eq!(crate::brain::starter::latest_form("EUPHONIUM"), FORM);
    // the three moves this form replaces are the roster's, in their slots
    assert_eq!(p[0].unlock1.kind, AbilityKind::Haste);
    assert_eq!(p[0].unlock2.kind, AbilityKind::Copy);
    assert_eq!(p[0].low.kind, AbilityKind::Barrage);
}

#[test]
fn the_mark_creeps_after_the_enemy_and_locks_half_a_beat_before_the_landing() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    place(&mut f, [-2.0, 0.0], [1.0, 0.0]);
    tick(&mut f, 0, 0);
    assert_eq!(f.shells.len(), 1, "one big shell");
    assert_eq!(count(&f.events, "mortar"), 1);
    let (t1, mut mark) = (f.shells[0].t1, f.shells[0].p1);
    assert!((t1 - f.t - SHELL_BEATS * beat).abs() < 1e-9);
    // the enemy walks off sideways faster than the mark creeps
    let t_lock = t1 - LOCK_BEATS * beat;
    let mut crept = 0.0;
    while f.t + dt < t1 {
        f.balls[1].p[1] += 2.6 * dt;
        step(&mut f, 0, dt);
        let now = f.shells[0].p1;
        let moved = geom::norm(geom::sub(now, mark));
        if f.t < t_lock {
            assert!(moved <= SHELL_CREEP * dt + 1e-9, "it creeps at a walk");
            assert!(
                geom::norm(geom::sub(f.balls[1].p, now)) <= geom::norm(geom::sub(f.balls[1].p, mark)) + 1e-9,
                "after the enemy"
            );
            crept += moved;
        } else {
            assert_eq!(now, mark, "locked at {} before the landing", t1 - f.t);
        }
        mark = now;
        f.t += dt;
    }
    assert!(crept > 0.5, "it followed for a beat and a half: {crept}");
    // and off the two-beat grid it does not fire
    tick(&mut f, 0, 4);
    assert_eq!(f.shells.len(), 1);
}

#[test]
fn form_3_shells_an_enemy_in_touch_instead_of_the_point_blank() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form_n(&p, 1, FORM), false);
    let _sched = Schedule::new(&mut f);
    let r = f.rules.r;
    assert!(on(&f, 0));
    place(&mut f, [0.0, 0.0], [2.0 * r + 0.3, 0.0]);
    tick(&mut f, 0, 8);
    assert_eq!(
        count(&f.events, "blast") + count(&f.events, "fx_arc"),
        0,
        "no bell in its face"
    );
    assert_eq!(f.shells.len(), 1, "a shell instead");
    let land = f.shells[0].p1;
    assert!(geom::norm(land) < 2.0 * r + 1.0, "close to itself: {land:?}");
}

#[test]
fn point_blank_only_fires_at_an_enemy_in_touch_as_a_shell_comes_due() {
    let p = pair("TARGET DUMMY");
    // (form 2's: it stays as it was merged)
    let mut f = testing::fight(&form_n(&p, 1, FORM_2), false);
    let _sched = Schedule::new(&mut f);
    let r = f.rules.r;
    // in touch, but no shell is due: nothing
    place(&mut f, [0.0, 0.0], [2.0 * r + 0.3, 0.0]);
    tick(&mut f, 0, 4);
    assert!(f.shells.is_empty() && count(&f.events, "blast") == 0);
    // in touch as a shell comes due: the bell in its face, and no shell
    tick(&mut f, 0, 8);
    assert!(f.shells.is_empty(), "it does not lob");
    assert_eq!(count(&f.events, "blast"), 1);
    let blast = hits(&f.events, "blast");
    assert_eq!(blast.len(), 1);
    assert!((num(&blast[0].fields[2]) - DMG_BLAST * f.rules.dmg_scale).abs() < 1e-9);
    // out of touch: the shell, and no blast
    place(&mut f, [0.0, 0.0], [2.0 * r + BLANK_GAP + 0.2, 0.0]);
    tick(&mut f, 0, 16);
    assert_eq!(f.shells.len(), 1);
    assert_eq!(count(&f.events, "blast"), 1);
}

#[test]
fn a_crater_slows_the_enemy_and_not_the_euphonium_and_is_gone_in_six_beats() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    place(&mut f, [1.0, 0.1], [1.0, -0.1]);
    landed(&mut f, [1.0, 0.0], 77);
    step(&mut f, 0, dt);
    assert_eq!(count(&f.events, "fx_crater"), 1);
    // both stand in it and take the same step
    let (me, foe) = (f.balls[0].p, f.balls[1].p);
    f.balls[0].p[0] += 0.02;
    f.balls[1].p[0] += 0.02;
    f.t += dt;
    step(&mut f, 0, dt);
    assert!(
        (f.balls[1].p[0] - foe[0] - 0.02 * CRATER_SLOW).abs() < 1e-12,
        "the enemy wades"
    );
    assert_eq!(f.balls[0].p[0], me[0] + 0.02, "the euphonium does not");
    // six beats on it is gone
    f.t += CRATER_BEATS * beat;
    step(&mut f, 0, dt);
    let foe = f.balls[1].p;
    f.balls[1].p[0] += 0.02;
    f.t += dt;
    step(&mut f, 0, dt);
    assert_eq!(f.balls[1].p[0], foe[0] + 0.02);
    // the floor holds seven at most
    for i in 0..10 {
        landed(&mut f, [-2.0, -2.0 + 0.4 * f64::from(i)], 100 + i64::from(i));
    }
    step(&mut f, 0, dt);
    assert_eq!(f.brain.euph[0].craters.len(), CRATERS);
}

#[test]
fn the_band_leaves_the_lane_furthest_from_the_enemy_open() {
    let p = pair("TARGET DUMMY");
    for (enemy_y, open) in [(1.9, -2.0 * LANE), (-1.9, 2.0 * LANE)] {
        let mut f = testing::fight(&form2(&p, 1), false);
        let _sched = Schedule::new(&mut f);
        let (dt, beat) = (f.rules.dt, f.rules.beat);
        place(&mut f, [-2.0, 0.0], [1.5, enemy_y]);
        assert!(fire(&mut f, 0, &p[0].unlock1));
        let band = f.events.iter().find(|e| e.kind == "band").expect("the band marches in");
        // (who, axis, way, where it starts, its speed, the open lane, then the four marchers' lanes)
        assert_eq!(band.fields.len(), 10);
        assert_eq!(
            (&band.fields[1], num(&band.fields[2])),
            (&Value::Int(0), 1.0),
            "toward the enemy"
        );
        assert_eq!(num(&band.fields[5]), open);
        let lanes: Vec<f64> = band.fields[6..].iter().map(num).collect();
        assert!(lanes.iter().all(|&s| s != open));
        // a still enemy on a marcher's lane is walked into once, on the way across
        let lane = if enemy_y > 0.0 { 2.0 * LANE } else { -2.0 * LANE };
        f.balls[1].p = [1.5, lane];
        let steps = (BAND_BEATS * beat / dt).ceil() as usize + 2;
        for _ in 0..steps {
            f.balls[1].p = [1.5, lane];
            step(&mut f, 0, dt);
            f.t += dt;
        }
        let march = hits(&f.events, "march");
        assert_eq!(march.len(), 1);
        assert!((num(&march[0].fields[2]) - DMG_MARCH * f.rules.dmg_scale).abs() < 1e-9);
        assert_eq!(count(&f.events, "fx_band_end"), 1, "four beats and it is across");
        // and one in the open lane is not
        let mut f = testing::fight(&form2(&p, 1), false);
        let _sched = Schedule::new(&mut f);
        place(&mut f, [-2.0, 0.0], [1.5, enemy_y]);
        fire(&mut f, 0, &p[0].unlock1);
        for _ in 0..steps {
            f.balls[1].p = [1.5, open];
            step(&mut f, 0, dt);
            f.t += dt;
        }
        assert!(hits(&f.events, "march").is_empty());
    }
}

#[test]
fn the_switch_changes_the_two_places_half_a_beat_before_the_bomb_lands() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    let (me, foe) = ([-1.5, 0.5], [1.5, -0.5]);
    place(&mut f, me, foe);
    assert!(fire(&mut f, 0, &p[0].unlock2));
    assert_eq!(count(&f.events, "switch_call"), 1);
    let bomb = f.shells[0].clone();
    assert_eq!(bomb.p1, me, "on its own feet");
    assert!((bomb.t1 - f.t - BOMB_BEATS * beat).abs() < 1e-9);
    // a second call while it waits changes nothing, and it holds its fire
    assert!(fire(&mut f, 0, &p[0].unlock2));
    tick(&mut f, 0, 8);
    assert_eq!(f.shells.len(), 1);
    // a scratch does not call it off
    f.ev("hit", 1, vec![Value::Int(0), fv(CALL_OFF * 0.5), fv(0.0), fv(0.0)]);
    while count(&f.events, "switch") == 0 {
        step(&mut f, 0, dt);
        f.t += dt;
        assert!(f.t < bomb.t1, "the two never changed places");
    }
    assert!(
        (bomb.t1 - f.t - (BOMB_BEATS - SWAP_BEATS) * beat).abs() < 2.0 * dt,
        "half a beat before"
    );
    assert_eq!((f.balls[0].p, f.balls[1].p), (foe, me));
    assert_eq!(count(&f.events, "switch_off"), 0);
}

#[test]
fn a_hit_of_ten_shown_hp_calls_the_switch_off() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat, r) = (f.rules.dt, f.rules.beat, f.rules.r);
    let (me, foe) = ([-1.5, 0.5], [1.5, -0.5]);
    place(&mut f, me, foe);
    fire(&mut f, 0, &p[0].unlock2);
    step(&mut f, 0, dt);
    f.t += dt;
    // 1 of the engine's 100 HP is the 10 the app shows
    f.ev("hit", 1, vec![Value::Int(0), fv(CALL_OFF), fv(0.0), fv(0.0)]);
    let steps = (SWAP_BEATS * beat / dt).ceil() as usize + 2;
    for _ in 0..steps {
        step(&mut f, 0, dt);
        f.t += dt;
    }
    assert_eq!(count(&f.events, "switch_off"), 1);
    assert_eq!(count(&f.events, "switch"), 0);
    assert_eq!((f.balls[0].p, f.balls[1].p), (me, foe), "nobody moved");
    // the bomb still comes down where it was called, on the euphonium if it has not got away
    let hp = f.balls[0].hp;
    last_landed(&mut f, me);
    step(&mut f, 0, dt);
    let own = hits(&f.events, "own_shell");
    assert_eq!(own.len(), 1);
    assert!((hp - f.balls[0].hp - DMG_OWN * f.rules.dmg_scale).abs() < 1e-9);
    // and not when it has
    fire(&mut f, 0, &p[0].unlock2);
    f.ev("hit", 1, vec![Value::Int(0), fv(CALL_OFF), fv(0.0), fv(0.0)]);
    step(&mut f, 0, dt);
    f.balls[0].p = [me[0] + OWN_R + r, me[1]];
    last_landed(&mut f, me);
    step(&mut f, 0, dt);
    assert_eq!(hits(&f.events, "own_shell").len(), 1);
}

#[test]
fn the_big_one_does_all_its_damage_in_the_middle_and_two_fifths_at_the_edge() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat, r) = (f.rules.dt, f.rules.beat, f.rules.r);
    place(&mut f, [-2.0, 0.0], [1.0, 1.0]);
    assert!(fire(&mut f, 0, &p[0].low));
    let salvo = f.next_salvo - 1;
    assert_eq!(count(&f.events, "big_one"), 1);
    assert!((f.shells[0].t1 - f.t - GIANT_BEATS * beat).abs() < 1e-9);
    // its mark follows the enemy exactly, then locks a beat and a quarter before the landing
    let t_lock = f.shells[0].t1 - GIANT_LOCK_BEATS * beat;
    while f.t + dt < f.shells[0].t1 {
        f.balls[1].p[0] -= 2.6 * dt;
        let was = f.shells[0].p1;
        step(&mut f, 0, dt);
        if f.t < t_lock {
            assert_eq!(f.shells[0].p1, f.balls[1].p, "on the enemy");
        } else {
            assert_eq!(f.shells[0].p1, was, "locked");
        }
        f.t += dt;
    }
    // it lands on the enemy's middle: everything
    let at = f.shells[0].p1;
    f.balls[1].p = at;
    landed(&mut f, at, salvo);
    step(&mut f, 0, dt);
    let full = DMG_GIANT * f.rules.dmg_scale;
    let big = hits(&f.events, "big_one");
    assert_eq!(big.len(), 1);
    assert!((num(&big[0].fields[2]) - full).abs() < 1e-9);
    assert_eq!(count(&f.events, "fx_crater"), 0, "it leaves no crater");
    // at the very edge: two fifths of it; past the edge: nothing
    let reach = GIANT + 0.6 * r;
    for (d, share) in [(reach - 1e-6, Some(GIANT_EDGE)), (reach + 0.01, None)] {
        fire(&mut f, 0, &p[0].low);
        f.balls[1].p = [d - 1.0, 0.0];
        f.balls[1].v = [0.0, 0.0];
        let before = hits(&f.events, "big_one").len();
        last_landed(&mut f, [-1.0, 0.0]);
        step(&mut f, 0, dt);
        let big = hits(&f.events, "big_one");
        match share {
            Some(share) => {
                assert_eq!(big.len(), before + 1);
                assert!((num(&big[before].fields[2]) - share * full).abs() < 1e-3 * full);
            }
            None => assert_eq!(big.len(), before),
        }
    }
}

#[test]
fn the_big_one_only_comes_under_25_hp() {
    // 25 of the engine's 100: the 250 HP the app shows
    let p = pair("HORN");
    let mut bigs = 0;
    for seed in 1..=6 {
        let mut f = testing::fight(&form2(&p, seed), false);
        let mut sched = Schedule::new(&mut f);
        let mut seen = 0;
        for _ in 0..(60.0 / f.rules.dt) as usize {
            sched.step(&mut f);
            for e in &f.events[seen..] {
                if e.kind == "big_one" && e.fields[0] == Value::Int(0) {
                    bigs += 1;
                    assert!(f.balls[0].hp < 25.0, "seed {seed}: the big one at {} HP", f.balls[0].hp);
                }
            }
            seen = f.events.len();
            if f.balls.iter().any(|b| b.hp <= 0.0) {
                break;
            }
        }
    }
    assert!(bigs > 0, "no fight came to the big one");
}

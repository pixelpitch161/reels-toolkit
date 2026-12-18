//! Scripted fights for the Tuba's second form: the breath's cone, the spit's big impact on the rope it is thrown at
//! (with room and without), the pen's door, the belly flop's HP gate and the heavyweight's shrug.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// TUBA and an opponent from the rosters.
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
    [find("TUBA"), find(other)]
}

/// A rework fight with the TUBA (left) in its second form.
fn form2<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(FORM), Value::Int(1)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(1)),
            ("forms".to_string(), forms),
        ]))
        .unwrap();
    setup
}

/// Puts the two balls down, at rest, with the bell aimed along `th`.
fn place(f: &mut Fight, tuba: V2, th: f64, enemy: V2) {
    f.balls[0].p = tuba;
    f.balls[0].v = [0.0, 0.0];
    f.balls[0].th = th;
    f.balls[1].p = enemy;
    f.balls[1].v = [0.0, 0.0];
}

/// A breath that started now.
fn breathe(f: &mut Fight) {
    let (t, beat) = (f.t, f.rules.beat);
    f.swallow.sw[0] = Some(Oom {
        t0: t,
        t_in: t + INHALE_BEATS * beat,
        t_pah: t + PAH_BEATS * beat,
        caught: false,
        done: false,
    });
}

/// The enemy in the bell, with the pah due now.
fn full(f: &mut Fight) {
    let t = f.t;
    f.swallow.sw[0] = Some(Oom {
        t0: t - 1.0,
        t_in: t - 0.5,
        t_pah: t,
        caught: true,
        done: false,
    });
    f.balls[1].held = true;
    f.balls[1].p = f.balls[0].p;
}

fn hits<'e>(events: &'e [Event], how: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .collect()
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        Value::Int(i) => *i as f64,
        other => panic!("{other:?} is not a number"),
    }
}

#[test]
fn only_a_reworked_tuba_in_its_second_form_is_on() {
    let p = pair("TARGET DUMMY");
    let f = testing::fight(&form2(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no tuba");
    // its starter brain, and a fight without the ground rules, go as they always have
    let mut starter = testing::bare_setup(&p, 1);
    starter
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    assert!(!on(&testing::fight(&starter, false), 0));
    assert!(!on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    assert_eq!(crate::brain::starter::latest_form("TUBA"), FORM);
}

#[test]
fn the_breath_drags_inside_its_cone_and_not_outside() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let dt = f.rules.dt;
    let far = 2.0 * f.rules.r + 0.6 * f.balls[0].blade_len;
    // 30 degrees off the bell: inside the 40 degree cone
    let (s, c) = (dmath::sin(geom::radians(30.0)), dmath::cos(geom::radians(30.0)));
    place(&mut f, [0.0, 0.0], 0.0, [far * c, far * s]);
    breathe(&mut f);
    step(&mut f, 0, dt);
    assert!(
        geom::norm(f.balls[1].p) < far - 1e-6,
        "inside the cone it is dragged in"
    );
    // straight in front, a still target comes all the way and is swallowed before the breath ends
    place(&mut f, [0.0, 0.0], 0.0, [far, 0.0]);
    breathe(&mut f);
    let steps = (INHALE_BEATS * f.rules.beat / dt).ceil() as usize;
    for _ in 0..steps {
        step(&mut f, 0, dt);
        f.t += dt;
    }
    assert_eq!(hits(&f.events, "gulp").len(), 1);
    assert!(f.balls[1].held);

    // behind the bell: outside the cone for the whole breath, however the bell turns after it
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    place(&mut f, [0.0, 0.0], 0.0, [-far, 0.02]);
    breathe(&mut f);
    for _ in 0..steps {
        step(&mut f, 0, dt);
        f.t += dt;
        assert_eq!(f.balls[1].p, [-far, 0.02], "outside the cone nothing pulls");
    }
    assert!(hits(&f.events, "gulp").is_empty());
}

#[test]
fn with_room_the_big_impact_lands_on_the_rope_it_is_spat_at() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    let dt = f.rules.dt;
    let lim = f.rules.a - f.rules.r;
    // nearest rope: the one at +x, a good way off
    place(&mut f, [0.9, 0.2], 0.0, [0.9, 0.2]);
    full(&mut f);
    step(&mut f, 0, dt);
    assert_eq!(hits(&f.events, "spit").len(), 1);
    assert!(hits(&f.events, "cannon").is_empty(), "it has to fly there first");
    assert!(f.balls[1].v[0] > 0.0 && f.balls[1].v[1] == 0.0, "straight at that rope");
    let mut n = 0;
    while hits(&f.events, "cannon").is_empty() {
        sched.step(&mut f);
        n += 1;
        assert!(n < 400, "the cannonball never met a rope");
    }
    // the first rope the enemy met is the +x one, and the impact is there
    let rope = f
        .events
        .iter()
        .find(|e| e.kind == "rope" && e.fields[0] == Value::Int(1))
        .expect("it met a rope");
    assert_eq!((&rope.fields[1], &rope.fields[2]), (&Value::Int(0), &Value::Int(1)));
    let cannon = hits(&f.events, "cannon")[0];
    assert!((num(&cannon.fields[3]) - lim).abs() < 0.05, "{cannon:?}");
}

#[test]
fn without_room_the_big_impact_lands_at_once_on_that_rope_and_not_on_the_far_one() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let dt = f.rules.dt;
    let r = f.rules.r;
    let lim = f.rules.a - r;
    // the tuba has carried it right up to the -y rope: no ball fits between them
    let me = [0.4, -(lim - 0.3)];
    place(&mut f, me, 0.0, me);
    full(&mut f);
    step(&mut f, 0, dt);
    let cannon = hits(&f.events, "cannon");
    assert_eq!(cannon.len(), 1, "the big impact is now");
    assert!(
        (num(&cannon[0].fields[4]) + lim).abs() < 0.01,
        "on the rope it was thrown at: {:?}",
        cannon[0]
    );
    let rope = f.events.iter().find(|e| e.kind == "rope").expect("the rope takes it");
    assert_eq!(rope.fields[..3], [Value::Int(1), Value::Int(1), Value::Int(-1)]);
    // it comes off that rope past the tuba, and the tuba is kicked back off the rope after it
    assert!(f.balls[1].p[1] > me[1] + 2.0 * r && f.balls[1].v[1] > 0.0);
    assert!(f.balls[0].v[1] > 0.0);
    // the far rope is an ordinary bounce: nothing is armed, so a rope it meets next brings no second impact
    assert!(f.swallow.cannon[0].is_none());
    f.t += dt;
    let far = vec![Value::Int(1), Value::Int(1), fv(me[0]), fv(lim), fv(5.0)];
    f.ev("rope", 1, far);
    step(&mut f, 0, dt);
    assert_eq!(hits(&f.events, "cannon").len(), 1, "one big impact a spit");
}

#[test]
fn the_pens_door_opens_only_while_the_tuba_breathes_in() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let dt = f.rules.dt;
    let pen = |f: &mut Fight| {
        f.brain.tuba[0].pen = Some(Pen {
            c: [0.0, 0.0],
            t0: f.t,
            t_end: f.t + 3.0,
            t_hit: f64::NEG_INFINITY,
        });
    };
    // the enemy pushes out on the tuba's side, the tuba to the left of the pen
    let out = [-(PEN_R + 0.1), 0.0];
    let leaving = |f: &mut Fight, at: V2| {
        place(f, [-2.0, 0.0], 0.0, at);
        f.balls[1].v = geom::scale(unit(at), 1.0);
    };
    // no breath: the bars hold, and hurt
    pen(&mut f);
    leaving(&mut f, out);
    tick(&mut f, 0, dt);
    assert!((geom::norm(f.balls[1].p) - PEN_R).abs() < 1e-9);
    assert!(f.balls[1].v[0] > 0.0, "turned back in");
    assert_eq!(hits(&f.events, "pen").len(), 1);
    // a breath: the door on the tuba's side is open
    pen(&mut f);
    breathe(&mut f);
    leaving(&mut f, out);
    tick(&mut f, 0, dt);
    assert_eq!(f.balls[1].p, out);
    assert!(f.brain.tuba[0].pen.is_some());
    // and only on the tuba's side
    leaving(&mut f, [PEN_R + 0.1, 0.0]);
    tick(&mut f, 0, dt);
    assert!((geom::norm(f.balls[1].p) - PEN_R).abs() < 1e-9);
    // a breath from before the pen opens nothing, nor does a full belly
    f.swallow.sw[0].as_mut().unwrap().t0 = f.t - 1.0;
    leaving(&mut f, out);
    tick(&mut f, 0, dt);
    assert!((geom::norm(f.balls[1].p) - PEN_R).abs() < 1e-9);
    // once it is through, the pen falls
    breathe(&mut f);
    leaving(&mut f, [-(PEN_R + 0.5), 0.0]);
    tick(&mut f, 0, dt);
    assert!(f.brain.tuba[0].pen.is_none());
    assert!(f.events.iter().any(|e| e.kind == "fx_pen_end"));
}

#[test]
fn the_belly_flop_only_comes_under_25_hp() {
    // 25 of the engine's 100: the 250 HP the app shows
    let p = pair("TRUMPET");
    let mut flops = 0;
    for seed in 1..=4 {
        let mut f = testing::fight(&form2(&p, seed), false);
        let mut sched = Schedule::new(&mut f);
        let mut seen = 0;
        for _ in 0..(60.0 / f.rules.dt) as usize {
            sched.step(&mut f);
            for e in &f.events[seen..] {
                if e.kind == "fx_hop" && e.fields[0] == Value::Int(0) {
                    flops += 1;
                    assert!(f.balls[0].hp < 25.0, "seed {seed}: a flop at {} HP", f.balls[0].hp);
                }
            }
            seen = f.events.len();
            if f.balls.iter().any(|b| b.hp <= 0.0) {
                break;
            }
        }
    }
    assert!(flops > 0, "no fight came to a belly flop");
}

#[test]
fn small_knocks_are_shrugged_off_at_most_once_a_beat() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&form2(&p, 1), false);
    let _sched = Schedule::new(&mut f);
    let (dt, beat) = (f.rules.dt, f.rules.beat);
    place(&mut f, [0.0, 0.0], 0.0, [2.0, 2.0]);
    // a small knock every step, for five beats
    let steps = (5.0 * beat / dt).round() as usize;
    for _ in 0..steps {
        f.balls[0].boost = 1.0;
        heavy(&mut f, 0);
        assert_eq!(f.balls[0].boost, 0.0, "it does not move");
        f.t += dt;
    }
    let shrugs: Vec<f64> = f.events.iter().filter(|e| e.kind == "shrug").map(|e| e.t).collect();
    assert!((3..=5).contains(&shrugs.len()), "{shrugs:?}");
    assert!(shrugs.windows(2).all(|w| w[1] - w[0] > beat), "{shrugs:?}");
    // a heavy one still sends it flying, half as far
    f.balls[0].boost = 2.0;
    heavy(&mut f, 0);
    assert_eq!(f.balls[0].boost, 1.0);
}

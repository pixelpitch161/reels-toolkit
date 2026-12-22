//! Fights for THE WORKS: its quarter beats, the enemy inside the ropes on both sides of the ring, the knock that frees
//! it, and what is left when something else breaks it off.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::ball::Slot;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Bass Oboe in corner `k` and an opponent from the rosters.
fn pair(k: usize, other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    let find = |name: &str| {
        let f = all.iter().find(|f| f.name == name);
        f.unwrap_or_else(|| panic!("{name} is not in the rosters")).clone()
    };
    let mut p = [find(super::super::NAME), find(other)];
    p.rotate_left(k);
    p
}

/// Field `i` of an event after its kind: 0 is the fighter.
fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

/// A fight of 20 s with the Bass Oboe in corner `k`, whose special starts by itself or (`at`) then; `each` sees and may
/// change the fight after every step.
fn fight(k: usize, other: &str, seed: u64, at: Option<f64>, mut each: impl FnMut(&mut Fight)) -> (Vec<Event>, f64) {
    let p = pair(k, other);
    let mut setup = testing::bare_setup(&p, seed);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            (
                "forms".to_string(),
                Value::List(vec![Value::Int(FORM.load(std::sync::atomic::Ordering::Relaxed)); 2]),
            ),
        ]))
        .unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    let mut due = at;
    while f.t < 20.0 && f.t_ko.is_none() {
        sched.step(&mut f);
        if due.is_some_and(|t| f.t >= t) {
            due = None;
            crate::abilities::trigger(&mut f, k, Slot::Unlock1);
        }
        each(&mut f);
    }
    (f.events.clone(), f.rules.beat)
}

fn kinds<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

/// Every thing of it at its quarter beat after the clap or the blow, on both sides.
#[test]
fn it_runs_on_quarter_beats() {
    for k in 0..2 {
        let (events, beat) = fight(k, "TARGET DUMMY", 1, None, |_| {});
        let start = kinds(&events, "bow_start")[0];
        assert_eq!(num(start, 2), 1.0, "the clap throws the enemy");
        let at = |kind: &str, i: usize| (kinds(&events, kind)[i].t - start.t) * 4.0 / beat;
        let near = |q: f64, want: f64| assert!((q - want).abs() < 0.08, "{q} for {want}");
        near(at("bow_clank", 0), CLANK);
        for (i, want) in TEETH.into_iter().enumerate() {
            near(at("bow_tooth", i), want);
        }
        near(at("bow_crunch", 0), JAM);
        near(at("bow_crunch", 1), LAST);
        near(at("bow_mesh", 0), MESH);
        near(at("bow_shut", 0), SHUT);
        near(at("bow_end", 0), END);
        assert_eq!(num(kinds(&events, "bow_end")[0], 1), 0.0);
        let hits: Vec<&Event> = kinds(&events, "hit")
            .into_iter()
            .filter(|e| matches!(&e.fields[5], Value::Str(s) if s == "works" || s == "crunch"))
            .take(5)
            .collect();
        assert_eq!(hits.len(), 5);
    }
}

/// Both balls inside the ropes all the time, the enemy where the picture's gears are, on both sides; never a jump.
#[test]
fn nobody_leaves_the_ring() {
    let mut sides = [false; 2];
    for (k, seed) in [(0, 1), (0, 2), (0, 3), (1, 1), (1, 2), (1, 3)] {
        let mut was: Option<V2> = None;
        fight(k, "TARGET DUMMY", seed, Some(4.0), |f| {
            let Some(s) = f.brain.boboe[k].works.clone().filter(|s| s.holds) else {
                was = None;
                return;
            };
            sides[usize::from(s.side < 0.0)] = true;
            for b in &f.balls {
                let lim = f.rules.a - f.rules.r + 1e-6;
                assert!(b.p[0].abs() <= lim && b.p[1].abs() <= lim, "{:?}", b.p);
            }
            let p = f.balls[1 - k].p;
            if let Some(was) = was {
                assert!(geom::norm(geom::sub(p, was)) < 0.2, "from {was:?} to {p:?}");
            }
            was = Some(p);
            if s.q(f) > CLANK {
                let on = to_screen(p);
                assert!(
                    (on[0] * s.side - NIP).abs() < 0.1 && on[1].abs() < CRADLE + 0.05,
                    "{on:?}"
                );
            }
        });
    }
    assert!(sides[0] && sides[1], "only on one side");
}

/// A hard knock on the fighter before the crunch frees the enemy, which loses what the teeth hold of its beard.
#[test]
fn a_hard_knock_frees_the_enemy() {
    for (after, teeth) in [(3.0, 0.0), (9.0, 2.0)] {
        let mut hit = false;
        let (events, _) = fight(0, "TARGET DUMMY", 1, None, |f| {
            let q = f.brain.boboe[0].works.as_ref().filter(|s| s.holds).map(|s| s.q(f));
            if !hit && q.is_some_and(|q| q >= after) {
                hit = true;
                f.balls[0].boost = 1.2;
            }
        });
        let freed = kinds(&events, "bow_free");
        assert_eq!(num(freed[0], 1), teeth);
        assert!(
            kinds(&events, "bow_crunch")
                .iter()
                .all(|e| e.t < freed[0].t || e.t > freed[0].t + 5.0)
        );
        let ripped = events
            .iter()
            .any(|e| e.kind == "hit" && e.t == freed[0].t && matches!(&e.fields[5], Value::Str(s) if s == "rip"));
        assert_eq!(ripped, teeth > 0.0);
        let end = kinds(&events, "bow_end")
            .into_iter()
            .find(|e| e.t >= freed[0].t)
            .unwrap();
        assert_eq!(num(end, 1), 0.0);
    }
}

/// Something else takes the enemy: the machine lets go of it at once and is done.
#[test]
fn it_lets_go_of_what_something_else_takes() {
    let mut taken = None;
    let (events, _) = fight(0, "TARGET DUMMY", 1, None, |f| {
        let q = f.brain.boboe[0].works.as_ref().filter(|s| s.holds).map(|s| s.q(f));
        if taken.is_none() && q.is_some_and(|q| q >= 13.0) {
            taken = Some(f.t);
            f.balls[1].grabbed = true;
        } else if let Some(t) = taken
            && f.t > t + 0.02
            && f.balls[1].grabbed
        {
            assert!(f.brain.boboe[0].works.is_none() && !f.balls[1].held);
            f.balls[1].grabbed = false;
        }
    });
    let end = kinds(&events, "bow_end")[0];
    assert_eq!(num(end, 1), 1.0);
    assert!((end.t - taken.unwrap()).abs() < 0.02);
}

static FORM: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);
#[test]
#[ignore]
fn survey() {
    if std::env::var("FORM2").is_ok() {
        FORM.store(2, std::sync::atomic::Ordering::Relaxed);
    }
    let names: Vec<String> = parse_roster(include_str!("../../../../../bf-content/data/roster.json"))
        .unwrap()
        .into_iter()
        .chain(parse_roster(include_str!("../../../../../bf-content/data/roster_new.json")).unwrap())
        .map(|f| f.name)
        .collect();
    for name in names {
        if name == super::super::NAME {
            continue;
        }
        let (mut off, mut worst, mut at) = (0, 0.0_f64, 0.0);
        let mut n = [0; 6];
        let mut lost = Vec::new();
        let mut why = String::new();
        for (k, seed) in [(0, 1), (0, 2), (0, 3), (1, 1), (1, 2), (1, 3)] {
            let (ev, _) = fight(k, &name, seed, Some(4.0), |f| {
                if let Some(s) = f.brain.boboe[k].works.clone().filter(|s| s.holds) {
                    let q = s.q(f);
                    let b = &f.balls[k];
                    if q < JAM && (hindered(f, k) || b.boost >= TORN_OFF) {
                        why += &format!(
                            "{q:.1}:b{:.1}/s{:.1}/h{}g{} ",
                            b.boost,
                            b.stun,
                            u8::from(b.held),
                            u8::from(b.grabbed)
                        );
                    }
                    let d = geom::norm(geom::sub(f.balls[1 - k].p, s.feed(q)));
                    if d > 0.15 {
                        off += 1;
                        if d > worst {
                            (worst, at) = (d, q);
                        }
                    }
                }
            });
            n[0] += kinds(&ev, "bow_wind").len();
            n[1] += kinds(&ev, "bow_start").len();
            n[2] += kinds(&ev, "bow_mesh").len();
            n[3] += kinds(&ev, "bow_free").len();
            for e in kinds(&ev, "bow_end") {
                if num(e, 1) != 0.0 {
                    n[4] += 1;
                    lost.push((num(e, 2) * 10.0).round() / 10.0);
                }
            }
        }
        println!(
            "{name:24} wind {:2} start {:2} done {:2} freed {:2} broken {:2} {lost:?}  off {off} steps, worst {worst:.2} at {at:.1} {why}",
            n[0], n[1], n[2], n[3], n[4]
        );
    }
}

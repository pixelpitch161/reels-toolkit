//! Fights for the Accordion's second form, the hug: its beats, what a clap does to a round, a folded and a sprung
//! enemy, its three specials, and that the starter Accordion is left alone.
use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// ACCORDION and an opponent from the rosters.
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

/// A rework fight with the Accordion (left) in the form `form`.
fn rework(pair: &[FighterCfg; 2], seed: u64, form: i64) -> Setup<'_> {
    with_forms(pair, seed, form, 1)
}

/// The same, and the enemy in the form `his`.
fn with_forms(pair: &[FighterCfg; 2], seed: u64, form: i64, his: i64) -> Setup<'_> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(form), Value::Int(his)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .expect("rules");
    setup
}

/// Steps a fight against `other` for `secs`, hands it to `look` after every step, and gives its events and the length
/// of a beat.
fn play(other: &str, seed: u64, secs: f64, look: impl FnMut(&mut Fight)) -> (Vec<Event>, f64) {
    against(other, 1, seed, secs, look)
}

/// The same against `other` in the form `his`.
fn against(other: &str, his: i64, seed: u64, secs: f64, mut look: impl FnMut(&mut Fight)) -> (Vec<Event>, f64) {
    let p = pair(other);
    let setup = with_forms(&p, seed, FORM, his);
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(secs / f.rules.dt) as usize {
        sched.step(&mut f);
        look(&mut f);
    }
    (f.events.clone(), f.rules.beat)
}

fn of<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

/// The one event of its kind after `t`, if there is one.
fn next<'e>(events: &'e [Event], kind: &str, t: f64) -> Option<&'e Event> {
    events.iter().find(|e| e.kind == kind && e.t > t - 1e-9)
}

/// Makes it low after three seconds.
fn low(f: &mut Fight) {
    if f.t > f.rules.t_fight + 3.0 {
        f.balls[0].hp = f.balls[0].hp.min(20.0);
    }
}

/// Keeps both of them alive.
fn alive(f: &mut Fight) {
    f.balls[1].hp = f.balls[1].hp.max(60.0);
    f.balls[0].hp = f.balls[0].hp.max(40.0);
}

/// Everybody else in the rosters, in the form a new fight gives them.
fn others() -> Vec<(String, i64)> {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(
        parse_roster(include_str!("../../../../bf-content/data/roster_new.json")).expect("the roster loads"),
    );
    all.iter()
        .filter(|c| c.name != NAME)
        .map(|c| (c.name.clone(), crate::brain::starter::latest_form(&c.name)))
        .collect()
}

/// Once THE BIG SQUEEZE has begun nobody takes the Accordion out of it: the video cannot be an accordion without one.
#[test]
fn nobody_takes_it_out_of_the_big_squeeze() {
    let mut wrong = BTreeMap::new();
    for (other, form) in others() {
        for seed in 1..=2 {
            against(&other, form, seed, 40.0, |f| {
                alive(f);
                low(f);
                let on = f.brain.accordion[0].big.is_some();
                if on && lost(f, 0) {
                    *wrong.entry(other.clone()).or_insert(0) += 1;
                }
            });
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Every clap is on the beat it was announced for, and the glad ones on a half.
#[test]
fn it_claps_on_the_beat() {
    for (other, seed) in [("TRUMPET", 3), ("CLARINET", 2), ("TUBA", 4)] {
        let (events, beat) = play(other, seed, 34.0, alive);
        let opens = of(&events, "acc_open");
        let zero = opens[0].f(3);
        let mut whole = 0;
        for o in &opens {
            let on = (o.f(3) - zero) / beat;
            assert!((on - on.round()).abs() < 0.03, "{other}: it opens off the beat");
            assert!((o.f(6) - o.f(3) - CLAP * beat).abs() < 1e-6);
            let done = next(&events, "acc_clap", o.t).or_else(|| next(&events, "acc_miss", o.t));
            let Some(c) = done.filter(|c| c.t < o.f(6) + 0.05) else {
                continue;
            };
            let half = (c.t - o.f(3)) / (0.5 * beat);
            assert!(
                (half - half.round()).abs() < 0.05,
                "{other}: a clap {half} halves after"
            );
            whole += 1;
        }
        assert!(whole >= 4, "{other}: {whole} whole squeezes");
    }
}

/// Round he folds, folded he springs, sprung he is played; and then from the start.
#[test]
fn a_clap_reads_how_he_is() {
    let (events, _) = play("TARGET DUMMY", 2, 40.0, alive);
    let mut fold = 0;
    let mut seen = [0; 3];
    for e in &events {
        match e.kind.as_str() {
            "acc_clap" => {
                let did = e.i(5);
                assert!(did == fold || (fold == 2 && did == 0), "{did} on {fold} at {}", e.t);
                seen[did as usize] += 1;
                if did < 2 {
                    fold = did + 1;
                }
            }
            "acc_round" => fold = 0,
            "accb_throw" | "accd_burst" => fold = 1,
            "accc_post" => fold = 2,
            _ => {}
        }
    }
    assert!(seen.iter().all(|n| *n >= 1), "{seen:?}");
}

/// Whoever stands still is hugged nearly every time, and no two claps one after the other are the same kind.
#[test]
fn no_two_claps_alike() {
    let (events, _) = play("TARGET DUMMY", 5, 44.0, alive);
    let opens = of(&events, "acc_open");
    let claps = of(&events, "acc_clap");
    assert!(
        claps.len() * 10 >= opens.len() * 9,
        "{} claps of {}",
        claps.len(),
        opens.len()
    );
    let kinds: Vec<i64> = claps.iter().map(|c| c.i(7)).collect();
    assert!(kinds.windows(2).all(|w| w[0] != w[1]), "{kinds:?}");
}

/// It has its enemy in its hands for less than about a third of a fight.
#[test]
fn it_never_holds_anyone_for_long() {
    for (other, seed) in [("TARGET DUMMY", 3), ("TUBA", 1), ("TRUMPET", 2), ("CLARINET", 6)] {
        let (mut held, mut n) = (0.0, 0.0);
        play(other, seed, 40.0, |f| {
            alive(f);
            if f.t > f.rules.t_fight {
                n += 1.0;
                held += f64::from(f.brain.accordion[0].foe.is_some() && f.brain.accordion[0].flight.is_none());
            }
        });
        assert!(held / n < 0.34, "{other}: {}", held / n);
    }
}

/// PAPER DOLLS and DOWNSTAIRS keep their beats, and nobody is killed in the middle of the joke.
#[test]
fn the_earned_specials_keep_their_beats() {
    let (events, beat) = play("TARGET DUMMY", 2, 44.0, |f| {
        f.balls[0].hp = f.balls[0].hp.max(60.0);
        let s = &f.brain.accordion[0];
        if s.dolls.is_some() || s.stairs.is_some() {
            f.balls[1].hp = f.balls[1].hp.min(2.0);
        } else {
            f.balls[1].hp = f.balls[1].hp.max(60.0);
        }
    });
    for (start, marks) in [
        (
            "accb_start",
            vec![
                ("accb_clap", dolls::CLAP),
                ("accb_pull", dolls::PULL),
                ("accb_still", dolls::STILL),
                ("accb_shut", dolls::SHUT),
                ("accb_throw", dolls::THROW),
            ],
        ),
        (
            "accc_start",
            vec![
                ("accc_top", stairs::TOP),
                ("accc_tip", stairs::TIP),
                ("accc_flop", stairs::FLOPS[0]),
                ("accc_up", stairs::UP),
                ("accc_tick", stairs::TICKS[0]),
                ("accc_flat", stairs::FLAT),
                ("accc_through", stairs::THROUGH),
                ("accc_post", stairs::POST),
            ],
        ),
    ] {
        let s = of(&events, start);
        assert!(!s.is_empty(), "no {start}");
        for (kind, at) in marks {
            let e = next(&events, kind, s[0].t).unwrap_or_else(|| panic!("no {kind}"));
            let b = (e.t - s[0].f(3)) / beat;
            assert!((b - at).abs() < 0.05, "{kind} at {b}, not {at}");
        }
    }
}

/// THE BIG SQUEEZE comes once, when it is low, and nothing hurts it while it is shut.
#[test]
fn the_big_squeeze_comes_once() {
    for (other, seed) in [("TARGET DUMMY", 2), ("CLARINET", 3), ("TUBA", 4)] {
        let mut was = None;
        let (events, beat) = play(other, seed, 34.0, |f| {
            low(f);
            f.balls[1].hp = f.balls[1].hp.max(40.0);
            f.balls[0].hp = f.balls[0].hp.max(5.0);
            let hp = f.balls[0].hp;
            let shut = f.brain.accordion[0]
                .big
                .is_some_and(|c| f.t > c.t0 + (big::SHUT + 0.05) * f.rules.beat);
            assert!(!shut || was.is_none_or(|w| hp >= w), "{other}: hurt while it is shut");
            was = shut.then_some(hp);
        });
        let start = of(&events, "accd_start");
        assert_eq!(start.len(), 1, "{other}");
        for (kind, at) in [
            ("accd_flat", big::FLAT),
            ("accd_hands", big::HANDS),
            ("accd_squeeze", big::SQUEEZES[0] + 0.6),
            ("accd_shut", big::SHUT + 0.45),
            ("accd_click", big::CLICK),
            ("accd_burst", big::BURST),
        ] {
            let e = next(&events, kind, start[0].t).unwrap_or_else(|| panic!("{other}: no {kind}"));
            let b = (e.t - start[0].f(3)) / beat;
            assert!((b - at).abs() < 0.05, "{other}: {kind} at {b}");
        }
    }
}

/// Nobody jumps: between two steps of the engine a ball it moves goes a little way only, stays inside the ropes, and
/// is let go in the end.
#[test]
fn nobody_jumps() {
    for (other, seed) in [
        ("TRUMPET", 3),
        ("TUBA", 5),
        ("CELLO", 2),
        ("BASSOON", 4),
        ("GLOCKENSPIEL", 1),
        ("VIOLIN", 2),
        ("BARITONE HORN", 2),
        ("OBOE", 6),
    ] {
        let mut was: Option<([V2; 2], [bool; 2])> = None;
        play(other, seed, 36.0, |f| {
            alive(f);
            if f.t > f.rules.t_fight + 14.0 {
                low(f);
            }
            let s = &f.brain.accordion[0];
            let mine = [s.me.is_some() && s.big.is_none(), s.foe.is_some()];
            let p = [f.balls[0].p, f.balls[1].p];
            for i in 0..2 {
                assert!(p[i][0].is_finite() && p[i][1].is_finite());
                let lim = f.rules.a - radius(f, i);
                assert!(
                    !mine[i] || p[i][0].abs().max(p[i][1].abs()) < lim + 0.45,
                    "{other}: {i} at {:?}, {}",
                    p[i],
                    f.t
                );
                if let Some((q, m)) = was
                    && mine[i]
                    && m[i]
                {
                    let step = geom::norm(geom::sub(p[i], q[i]));
                    let speed = step / f.rules.dt;
                    assert!(
                        speed < 45.0,
                        "{other}: {i} moves {step} in a step at {}, {:?}",
                        f.t,
                        s.mode
                    );
                }
            }
            if s.foe.is_none() && idle(s) {
                assert!(
                    matches!(s.is, Is::Round | Is::Walks | Is::Wobbles),
                    "{other} at {}",
                    f.t
                );
            }
            was = Some((p, mine));
        });
    }
}

/// In a ring too small for them its specials wait.
#[test]
fn a_small_ring_has_no_room_for_its_specials() {
    let (events, _) = play("TARGET DUMMY", 2, 24.0, |f| {
        f.rules.a = ROOM - 0.1;
        low(f);
    });
    for kind in ["accb_start", "accc_start", "accd_start"] {
        assert!(of(&events, kind).is_empty(), "{kind}");
    }
    assert!(of(&events, "acc_clap").len() >= 3, "but it goes on hugging");
}

/// The starter Accordion, its first form, still bites.
#[test]
fn the_first_form_is_left_alone() {
    let p = pair("CLARINET");
    let setup = rework(&p, 3, 1);
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(12.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(!on(&f, 0));
    assert!(
        f.events.iter().all(|e| !e.kind.starts_with("acc")),
        "the hug is a second form"
    );
}

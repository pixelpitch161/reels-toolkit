//! Scripted fights for the BARITONE HORN's second form: a pass and its beats, the ladder up to the toss, the calls that come
//! to nothing, POINT TAKEN, LOVE AT FIRST SIGHT and THE ROSE; and that whatever happens nobody stays led or outside the ropes,
//! and that form 1 is still there.

use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Baritone Horn and an opponent from the rosters.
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

/// A rework fight with the Baritone Horn on the left in `form`, at the damage of a balanced fight.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64, form: i64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    let theirs = crate::brain::starter::latest_form(&pair[1].name);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            (
                "forms".to_string(),
                Value::List(vec![Value::Int(form), Value::Int(theirs)]),
            ),
        ]))
        .unwrap();
    setup.rules.dmg_scale = 0.45;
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
fn until(f: &mut Fight, sched: &mut Schedule, kind: &str, n: usize, limit: usize, mut each: impl FnMut(&mut Fight)) {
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

fn in_the_ring(f: &Fight) -> bool {
    f.balls
        .iter()
        .all(|b| b.p[0].abs() <= f.rules.a && b.p[1].abs() <= f.rules.a)
}

fn inside_the_ring(f: &mut Fight) {
    assert!(in_the_ring(f), "at {:.2} s: {:?} {:?}", f.t, f.balls[0].p, f.balls[1].p);
}

/// Keeps both alive and well: a scripted fight goes on as long as it is watched.
fn healthy(f: &mut Fight) {
    inside_the_ring(f);
    for b in &mut f.balls {
        b.hp = 95.0;
    }
}

/// Keeps his specials away too, for a fight of passes only.
fn passes_only(f: &mut Fight) {
    healthy(f);
    f.brain.baritone[0].owed = i64::MAX;
}

#[test]
fn form_two_is_the_toreador_and_form_one_is_as_it_was() {
    let p = pair("TARGET DUMMY");
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
    let mut f = testing::fight(&rework(&p, 1, 2), false);
    assert!(on(&f, 0) && !on(&f, 1));
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bh_crash", 1, 4_000, inside_the_ring);
    assert!(
        seen(&f.events, "cap_land").is_empty(),
        "no valve caps in the second form"
    );
    let mut f = testing::fight(&rework(&p, 1, 1), false);
    assert!(!on(&f, 0));
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "cap_land", 1, 4_000, inside_the_ring);
    assert!(f.events.iter().all(|e| !e.kind.starts_with("bh")));
    // and in a fight from before the rework it is form 1 whatever happens
    assert!(!on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
}

/// The first pass is by the book: two beats of call, LOCK on an even beat, and every moment of it on its own.
#[test]
fn a_pass_is_one_bar() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bh_ole", 1, 4_000, inside_the_ring);
    let beat = f.rules.beat;
    let first = |kind: &str| seen(&f.events, kind)[0].clone();
    let (call, lock) = (first("bh_call"), first("bh_lock"));
    assert_eq!((call.i(4), lock.i(3), lock.i(4)), (2, 1, 0));
    let zero = f.brain.baritone[0].zero.expect("a first beat");
    let kb = (lock.t - zero) / beat;
    assert!((kb / 2.0 - (kb / 2.0).round()).abs() < 0.02, "LOCK on beat {kb}");
    for (kind, at) in [
        ("bh_call", -2.0),
        ("bh_go", GO),
        ("bh_cloth", CLOTH),
        ("bh_yank", YANK),
        ("bh_crash", CRASH),
        ("bh_ole", OLE),
    ] {
        let t = (first(kind).t - lock.t) / beat;
        assert!((t - at).abs() < 0.03, "{kind} at {t}");
    }
    let crash = first("bh_crash");
    let lim = f.rules.a - radius(&f, 1);
    assert!(
        (crash.f(3).abs().max(crash.f(4).abs()) - lim).abs() < 1e-6,
        "in the ropes"
    );
    assert_eq!(hits(&f.events, "yank"), 1);
    assert_eq!(hits(&f.events, "crash") + hits(&f.events, "dong"), 1);
}

/// Left alone he climbs the whole ladder, a rung a pass, and on the twelfth it is he who goes up: the enemy has him on its
/// horns, he lands on his feet, and it begins again.
#[test]
fn the_ladder_ends_with_a_toss() {
    let p = pair("TARGET DUMMY");
    for seed in [1, 2, 3] {
        let mut f = testing::fight(&rework(&p, seed, 2), false);
        let mut sched = Schedule::new(&mut f);
        until(&mut f, &mut sched, "bh_land", 1, 40_000, passes_only);
        let rungs: Vec<i64> = seen(&f.events, "bh_lock")
            .iter()
            .filter(|e| e.fields.last() == Some(&Value::Int(0)))
            .map(|e| e.i(3))
            .collect();
        for w in rungs.windows(2) {
            let up = w[1] - w[0];
            assert!(
                up == 1 || (w[0] == 9 && up == 2) || w == [12, 12],
                "seed {seed}: {rungs:?}"
            );
        }
        assert_eq!((rungs[0], rungs[rungs.len() - 1]), (1, 12));
        assert_eq!(hits(&f.events, "horned"), 1);
        let s = &f.brain.baritone[0];
        assert_eq!((s.rung, s.link), (1, 0));
        assert!(!f.balls[0].carried && !f.balls[1].carried);
        until(&mut f, &mut sched, "bh_lock", rungs.len() + 3, 4_000, passes_only);
    }
}

/// The toss never knocks him out.
#[test]
fn he_does_not_go_by_the_horns() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 4, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bh_lock", 1, 4_000, passes_only);
    until(&mut f, &mut sched, "bh_free", 1, 4_000, passes_only);
    f.brain.baritone[0].rung = RUNGS;
    f.brain.baritone[0].link = 2;
    until(&mut f, &mut sched, "bh_toss", 1, 6_000, |f| {
        f.balls[1].hp = 95.0;
        f.balls[0].hp = 3.0;
        // (and no rose just now)
        f.balls[0].low_done = true;
        f.brain.baritone[0].owed = i64::MAX;
    });
    assert_eq!(hits(&f.events, "horned"), 1);
    for _ in 0..240 {
        sched.step(&mut f);
    }
    assert!(f.winner.is_none() && f.balls[0].hp > 0.0);
}

/// A real blow between call and LOCK calls the pass off, the next call is short, and it takes a harder blow each time.
#[test]
fn a_blow_spoils_the_call() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bh_call", 1, 4_000, passes_only);
    let at = f.balls[0].p;
    f.damage(1, 0, SPOIL + 1.0, "test", at, 0);
    until(&mut f, &mut sched, "bh_drop", 1, 30, passes_only);
    assert!(seen(&f.events, "bh_lock").is_empty());
    until(&mut f, &mut sched, "bh_call", 2, 1_000, passes_only);
    assert_eq!(seen(&f.events, "bh_call")[1].i(4), 1, "a short call");
    // the same blow again is not enough now
    let at = f.balls[0].p;
    f.damage(1, 0, SPOIL + 1.0, "test", at, 0);
    until(&mut f, &mut sched, "bh_crash", 1, 1_000, passes_only);
    assert_eq!(seen(&f.events, "bh_drop").len(), 1);
    assert_eq!(f.brain.baritone[0].spoilt, 0);
}

/// The two earned specials come in turns between the passes, on an even beat, and everything of them is on its beat.
#[test]
fn the_fence_and_the_bull_take_turns() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bhp_end", 2, 40_000, healthy);
    let starts: Vec<&str> = f
        .events
        .iter()
        .filter(|e| e.kind == "bhp_start" || e.kind == "bhl_start")
        .map(|e| e.kind.as_str())
        .collect();
    assert_eq!(starts, ["bhp_start", "bhl_start", "bhp_start"]);
    let (beat, zero) = (f.rules.beat, f.brain.baritone[0].zero.expect("a first beat"));
    for (start, kinds) in [
        ("bhp_start", [("bhp_thunk", 2.0), ("bhp_crack", 4.0), ("bhp_bonk", 6.0)]),
        ("bhl_start", [("bhl_bolt", 3.0), ("bhl_slurp", 5.0), ("bhl_sit", 7.0)]),
    ] {
        let t0 = seen(&f.events, start)[0].t;
        let kb = (t0 - zero) / beat;
        assert!((kb / 2.0 - (kb / 2.0).round()).abs() < 0.02, "{start} on beat {kb}");
        for (kind, at) in kinds {
            let t = (seen(&f.events, kind)[0].t - t0) / beat;
            assert!((t - at).abs() < 0.05, "{kind} at {t}");
        }
    }
    for how in ["thunk", "bonk", "slurp", "whump"] {
        assert!(hits(&f.events, how) >= 1, "no {how}");
    }
    assert!(!f.balls[0].carried && !f.balls[1].carried);
}

/// THE ROSE comes once, below a quarter of his health, and can be the end of it.
#[test]
fn the_rose_comes_once() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bh_crash", 1, 4_000, inside_the_ring);
    f.balls[0].hp = 20.0;
    until(&mut f, &mut sched, "bhr_end", 1, 4_000, inside_the_ring);
    for how in ["canvas", "ram", "spin", "rose"] {
        assert_eq!(hits(&f.events, how), 1, "{how}");
    }
    assert!(!f.balls[0].carried && !f.balls[1].carried);
    until(&mut f, &mut sched, "bh_crash", 4, 8_000, |f| f.balls[1].hp = 90.0);
    assert_eq!(seen(&f.events, "bhr_start").len(), 1);
    // and with little left of the enemy the post is the knock-out
    let mut f = testing::fight(&rework(&p, 3, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "bh_crash", 1, 4_000, inside_the_ring);
    f.balls[0].hp = 20.0;
    until(&mut f, &mut sched, "bhr_shut", 1, 4_000, inside_the_ring);
    f.balls[1].hp = 2.0;
    until(&mut f, &mut sched, "bhr_post", 1, 400, inside_the_ring);
    assert!(f.balls[1].hp <= 0.0);
}

/// Whole fights with fighters that grab, throw, fly, hop, leash and lead of their own: nobody ends up outside, nobody is
/// led when nothing leads him, and what he begins he finishes, unless one of the two is knocked out first.
#[test]
fn nobody_stays_led_and_every_special_ends() {
    for other in [
        "CELLO",
        "TUBA",
        "SYNTH",
        "VIOLIN",
        "CIMBASSO",
        "VIBRAPHONE",
        "SOPRILLO SAX",
        "CONTRA-ALTO CLARINET",
    ] {
        let p = pair(other);
        for seed in [1, 2, 3] {
            let mut f = testing::fight(&rework(&p, seed, 2), false);
            let mut sched = Schedule::new(&mut f);
            let mut out = 0usize;
            while f.winner.is_none() && f.t < 60.0 {
                sched.step(&mut f);
                // (a clash may push a ball past the ropes for a step or two: the next ones bring it back)
                out = if in_the_ring(&f) { 0 } else { out + 1 };
                assert!(out < 200, "{other} seed {seed}: out of the ring at {:.2} s", f.t);
                let s = &f.brain.baritone[0];
                assert!(!idle(s) || (s.foe.is_none() && s.me.is_none()), "{other} seed {seed}");
                assert!(s.foe.is_none() || f.balls[1].carried, "{other} seed {seed}");
                assert!(s.me.is_none() || f.balls[0].carried, "{other} seed {seed}");
            }
            for (starts, ends, beats) in [
                ("bhp_start", "bhp_end", 7.0),
                ("bhl_start", "bhl_end", 9.0),
                ("bhr_start", "bhr_end", 10.5),
            ] {
                for e in seen(&f.events, starts) {
                    let by = e.t + (beats + 0.2) * f.rules.beat;
                    let came = seen(&f.events, ends).iter().any(|c| c.t > e.t && c.t <= by);
                    assert!(
                        came || by > f.t,
                        "{other} seed {seed}: {starts} at {:.2} without {ends}",
                        e.t
                    );
                }
            }
        }
    }
}

/// Two of them in one ring take turns, and neither is ever in two places.
#[test]
fn two_of_them_take_turns() {
    let [a, _] = pair("TARGET DUMMY");
    let p = [a.clone(), a];
    for seed in [1, 2] {
        let mut f = testing::fight(&rework(&p, seed, 2), false);
        let mut sched = Schedule::new(&mut f);
        while f.winner.is_none() && f.t < 60.0 {
            sched.step(&mut f);
            let led = [0, 1].map(|k| f.brain.baritone[k].foe.is_some());
            assert!(!(led[0] && led[1]), "seed {seed}: at {:.2} s", f.t);
        }
        for k in [0, 1] {
            let n = seen(&f.events, "bh_crash")
                .iter()
                .filter(|e| e.who() == Some(k))
                .count();
            assert!(n > 2, "seed {seed}: fighter {k} had {n} passes");
        }
    }
}

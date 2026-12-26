//! Scripted fights for the CONTRA-ALTO CLARINET: the chain of clips and the yank over its head, the three blows of
//! TAKE A NUMBER, the magnet of PULLED INTO A MEETING and the shredder of NO PAPERCLIPS; and that whatever happens
//! nobody stays held, in the air or outside the ropes.

use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Contra-alto Clarinet and an opponent from the rosters.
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

/// A rework fight with the Contra-alto Clarinet on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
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

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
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

/// Whether both balls are inside the ropes (the shredder takes them past them).
fn in_the_ring(f: &Fight) -> bool {
    let shreds = f.brain.contralto[0].shredder.is_some();
    let most = if shreds { f.rules.a + 1.2 } else { f.rules.a };
    f.balls.iter().all(|b| b.p[0].abs() <= most && b.p[1].abs() <= most)
}

fn inside_the_ring(f: &Fight) {
    assert!(in_the_ring(f), "at {:.2} s: {:?} {:?}", f.t, f.balls[0].p, f.balls[1].p);
}

#[test]
fn a_contra_alto_clarinet_is_on_in_every_fight_and_frail() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no Contra-alto Clarinet");
    assert!(on(&testing::fight(&testing::bare_setup(&p, 1), false), 0));
    // it is a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..200 {
        sched.step(&mut f);
    }
    assert!(f.balls[0].resting && (f.balls[0].guard - FRAIL).abs() < 1e-12);
    assert!(!f.balls[1].resting);
}

/// Three clips bite, it jumps on the chain's end, the chain goes tight, and the enemy goes over its head and down
/// behind it; every clip then lies on the floor. The chain is never longer than its links.
#[test]
fn clips_make_a_chain_and_the_chain_makes_a_yank() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 1), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "ca_land", 3, 20_000, |f| {
        inside_the_ring(f);
        let q = &f.brain.contralto[0].chain.q;
        assert!(q.len() <= CAP, "{} clips on the enemy", q.len());
        for w in q.windows(2) {
            let d = geom::norm(geom::sub(w[1], w[0]));
            // (a clip that is flicked hard gives a little before it swings back)
            assert!(d < LINK * 1.6, "a link of {d}");
        }
    });
    let order: Vec<&str> = f
        .events
        .iter()
        .map(|e| e.kind.as_str())
        .filter(|k| {
            matches!(
                *k,
                "ca_jump" | "ca_stomp" | "ca_taut" | "ca_yank" | "ca_land" | "ca_break"
            )
        })
        .collect();
    let mut last = "";
    for k in order {
        let before: &[&str] = match k {
            "ca_jump" => &["", "ca_land", "ca_break"],
            "ca_stomp" => &["ca_jump"],
            "ca_taut" => &["ca_stomp"],
            "ca_yank" => &["ca_taut"],
            "ca_land" => &["ca_yank"],
            _ => &["ca_jump", "ca_stomp", "ca_taut", "ca_yank"],
        };
        assert!(before.contains(&last), "{k} after {last}");
        last = k;
    }
    for e in seen(&f.events, "ca_yank") {
        assert!(num(e, 8) >= NEED as f64 && num(e, 7) > 0.6, "{:?}", e.fields);
    }
    assert!(
        f.brain.contralto[0].chain.q.is_empty(),
        "the clips fly off with the slam"
    );
    assert!(!f.balls[1].held && hits(&f.events, "yankland") >= 3);
}

/// It comes down inside the ropes from every place, never on top of the fighter, and straight over its head where there
/// is room.
#[test]
fn the_way_over_stays_in_the_ring() {
    let lim = 2.38;
    for i in 0..9 {
        for j in 0..9 {
            let me = [-2.38 + 0.595 * f64::from(i), -2.38 + 0.595 * f64::from(j)];
            for n in 0..16 {
                let u = dirv(f64::from(n) * PI / 8.0);
                let (w, down) = over_way(me, u, 2.4, lim);
                let to = geom::add(me, geom::scale(w, down));
                assert!(
                    to[0].abs() <= lim + 1e-9 && to[1].abs() <= lim + 1e-9,
                    "{me:?} {u:?} {to:?}"
                );
                assert!(down >= DOWN_MIN - 1e-9, "{me:?} {u:?}: {down}");
                let (p0, h0) = over_at(me, u, 2.0, w, down, 0.0);
                let (p1, h1) = over_at(me, u, 2.0, w, down, 1.0);
                assert!(geom::norm(geom::sub(p0, geom::add(me, geom::scale(u, 2.0)))) < 1e-9 && h0.abs() < 1e-9);
                assert!(geom::norm(geom::sub(p1, to)) < 1e-9 && h1.abs() < 1e-9);
                let (_, top) = over_at(me, u, 2.0, w, down, 0.5);
                assert!(top > 1.6, "it goes over at {top}");
            }
        }
    }
    // in the middle of the ring with the enemy at the back it goes straight over
    let (w, _) = over_way([0.0, 0.0], [-S2, -S2], 2.4, lim);
    assert!(geom::dot(w, D2) > 0.99);
}

/// The chain hauls the enemy round the spot where the fighter sits, whatever pulls at the fighter meanwhile: the SYNTH's
/// cable once pulled it along behind the enemy, the enemy was put a chain's length further on, and both left the ring.
#[test]
fn it_sits_fast_while_the_chain_is_taut() {
    let p = pair("SYNTH");
    let (mut yanks, mut snaps) = (0, 0);
    for seed in 0..12 {
        for bpm in [84.0, 120.0, 174.0] {
            let mut setup = rework(&p, seed);
            setup.rules = crate::Rules::new(bpm, 3.5);
            setup
                .rules
                .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
                .unwrap();
            let mut f = testing::fight(&setup, false);
            let mut sched = Schedule::new(&mut f);
            let mut sat: Option<V2> = None;
            for _ in 0..12_000 {
                sched.step(&mut f);
                inside_the_ring(&f);
                let at = hauls(&f, 0).then_some(f.balls[0].p);
                if let (Some(was), Some(now)) = (sat, at) {
                    assert_eq!(was, now, "seed {seed} at {bpm} bpm, {:.2} s", f.t);
                }
                sat = at;
            }
            yanks += seen(&f.events, "ca_yank").len();
            snaps += seen(&f.events, "snap").len();
        }
    }
    assert!(yanks >= 20, "{yanks} yanks");
    assert!(snaps > 0, "no cable ever gave way");
}

/// TAKE A NUMBER: three blows on their beats, No. 1, No. 3 and DENIED, each where the shadow stopped; the enemy's next
/// special is refused only after a DENIED that hit.
#[test]
fn the_stamp_comes_down_three_times() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 2), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "cs_end", 1, 30_000, inside_the_ring);
    let t0 = seen(&f.events, "cs_start")[0].t;
    let beat = f.rules.beat;
    let blows = seen(&f.events, "cs_stamp");
    assert_eq!(blows.len(), 3);
    for (i, (e, at)) in blows.iter().zip(stamp::AT).enumerate() {
        assert_eq!(num(e, 1) as usize, i);
        assert!((e.t - t0 - at * beat).abs() < 0.05, "blow {i} at {}", (e.t - t0) / beat);
    }
    assert!(stamp::under([0.0, 0.0], [0.1, 0.1]));
    assert!(!stamp::under([0.0, 0.0], [1.6, 0.0]));
}

/// PULLED INTO A MEETING: the magnet stands on a rope behind, the enemy flies to it and hangs there, the fighter is
/// dragged in after it, and both are let go.
#[test]
fn the_magnet_takes_both_and_lets_both_go() {
    for foe in [[2.0, 1.0], [1.0, 2.0], [-2.0, 0.5], [0.0, 0.0]] {
        let (at, out) = meeting::place(foe, 3.0);
        assert!(at == [-3.0, 0.0] || at == [0.0, -3.0], "the two ropes at the back");
        assert!(geom::dot(at, out) < 0.0, "it faces the ring");
    }
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    until(&mut f, &mut sched, "cm_clonk", 1, 60_000, inside_the_ring);
    until(&mut f, &mut sched, "cm_end", 1, 2_000, inside_the_ring);
    for _ in 0..60 {
        sched.step(&mut f);
    }
    let s = &f.brain.contralto[0];
    assert!(s.meeting.is_none());
    assert!(!f.balls[1].held && !f.balls[0].held);
    for kind in ["cm_start", "cm_box", "cm_fly", "cm_clang", "cm_drag"] {
        assert!(!seen(&f.events, kind).is_empty(), "no {kind}");
    }
}

/// An enemy that got away from the box does not get away from the magnet: the clips of the floor leap at it first.
#[test]
fn the_magnet_nearly_always_has_the_enemy() {
    let (mut points, mut had, mut leapt) = (0, 0, 0);
    for other in ["TRUMPET", "CLARINET", "FLUTE"] {
        let p = pair(other);
        for seed in 0..6 {
            let mut f = testing::fight(&rework(&p, seed), false);
            let mut sched = Schedule::new(&mut f);
            for _ in 0..9_000 {
                sched.step(&mut f);
            }
            for e in seen(&f.events, "cm_point") {
                points += 1;
                had += usize::from(num(e, 1) > 0.0);
            }
            leapt += seen(&f.events, "ca_pick").iter().filter(|e| num(e, 2) == 4.0).count();
        }
    }
    assert!(points >= 10, "the magnet came {points} times");
    assert!(
        10 * had >= 9 * points,
        "the magnet had the enemy {had} times of {points}"
    );
    assert!(leapt > 0, "no clip ever leapt");
}

/// A special the enemy breaks off before it has done anything (both can start on one beat) comes again when the fighter
/// is let go, and only once.
#[test]
fn a_special_broken_off_at_its_start_comes_once_more() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    let mut sched = Schedule::new(&mut f);
    for times in 1..=2 {
        until(&mut f, &mut sched, "cm_start", times, 60_000, |_| {});
        f.balls[0].held = true;
        until(&mut f, &mut sched, "cm_end", times, 10, |_| {});
        let waits = f.brain.contralto[0].wait.contains(&Special::Meeting);
        assert_eq!(waits, times == 1, "after {times}");
        f.balls[0].held = false;
    }
}

/// NO PAPERCLIPS: the belt runs up and never back, and a whole one feeds the enemy in, six strips out, jams, coughs and
/// slaps it together, and leaves both in the ring.
#[test]
fn the_shredder_gives_both_back() {
    assert!(shredder::belt(0.5).abs() < 1e-12);
    let mut last = 0.0;
    for i in 0..60 {
        let v = shredder::belt(f64::from(i) * 0.1);
        assert!(v >= last);
        last = v;
    }
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 4), false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..400 {
        sched.step(&mut f);
    }
    f.balls[0].hp = 20.0;
    until(&mut f, &mut sched, "cp_end", 1, 20_000, inside_the_ring);
    assert_eq!(seen(&f.events, "cp_strip").len(), shredder::STRIPS);
    let at = |kind: &str| seen(&f.events, kind)[0].t;
    let order = ["cp_start", "cp_lip", "cp_in", "cp_jam", "cp_cough", "cp_slap", "cp_end"].map(at);
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    assert!(
        f.brain.contralto[0].loose.iter().all(|l| l.t0 > order[1]),
        "the paper took the old clips off"
    );
    for _ in 0..30 {
        sched.step(&mut f);
    }
    assert!(!f.balls[1].held && !f.balls[0].air);
    for b in &f.balls {
        assert!(b.p[0].abs() <= f.rules.a && b.p[1].abs() <= f.rules.a);
    }
}

/// Whole fights with fighters that grab, throw, fly and hold of their own: nobody ends up outside, and nobody is held
/// by it for longer than its longest hold.
#[test]
fn nobody_stays_held() {
    for other in ["CELLO", "TUBA", "BASS TRUMPET", "VOICE", "BASS DRUM", "HARP"] {
        let p = pair(other);
        for seed in [1, 2] {
            let mut f = testing::fight(&rework(&p, seed), false);
            let mut sched = Schedule::new(&mut f);
            let (mut held, mut most, mut out) = (0usize, 0usize, 0usize);
            for _ in 0..7_000 {
                if f.winner.is_some() {
                    break;
                }
                sched.step(&mut f);
                // (a clash may push a ball past the ropes for a step or two: the next ones bring it back)
                out = if in_the_ring(&f) { 0 } else { out + 1 };
                assert!(out < 6, "{other} seed {seed}: out of the ring at {:.2} s", f.t);
                let busy = f.brain.contralto[0].mode != Mode::Free || special(&f.brain.contralto[0]);
                held = if f.balls[1].held && !busy { held + 1 } else { 0 };
                most = most.max(held);
            }
            assert!(
                most < 600,
                "{other} seed {seed}: held {most} steps with nothing of its own holding it"
            );
        }
    }
}

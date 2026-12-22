//! The BASS TROMBONE's own tests.
use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The trombone and an opponent from the rosters.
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

/// Steps a rework fight against `other` for `secs`, hands it to `look` after every step, and gives the trombone's own
/// events back.
fn play(other: &str, seed: u64, secs: f64, mut look: impl FnMut(&mut Fight)) -> (Vec<Event>, f64) {
    let p = pair(other);
    let mut setup = testing::bare_setup(&p, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
        .unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(secs * 120.0) as usize {
        sched.step(&mut f);
        look(&mut f);
    }
    let beat = f.rules.beat;
    let mine = f.events.iter().filter(|e| e.kind.starts_with("gs_"));
    (mine.cloned().collect(), beat)
}

/// A row that locked falls on the beat it was announced for, and what it falls on is inside the ropes.
#[test]
fn the_big_stone_falls_on_its_beat() {
    for (other, seed) in [("CLARINET", 3), ("TRUMPET", 2), ("PICCOLO", 4)] {
        let (events, beat) = play(other, seed, 20.0, |_| {});
        let mut due = None;
        let mut fell = 0;
        for e in &events {
            match e.kind.as_str() {
                "gs_plot" => {
                    let wide = beat * HIT;
                    assert!((e.f(5) - e.t - wide).abs() < 0.35 * beat, "{} after {}", e.f(5), e.t);
                }
                "gs_lock" => {
                    let ropes = 3.0;
                    assert!(e.f(3).abs() < ropes && e.f(4).abs() < ropes, "{} {}", e.f(3), e.f(4));
                    due = Some(e.f(12));
                }
                "gs_fall" => {
                    let due = due.take().expect("a row locks before it falls");
                    assert!((e.t - due).abs() < 0.03, "{other}: fell at {}, due at {due}", e.t);
                    fell += 1;
                }
                _ => {}
            }
        }
        assert!(fell >= 3, "{other}: {fell} rows fell");
    }
}

/// Every row has room for all its stones, its near end is inside the ropes, and the ball is there when it taps it.
#[test]
fn a_row_always_has_room() {
    for (other, seed) in [("CLARINET", 3), ("BASS DRUM", 2), ("PICCOLO", 4), ("SNARE DRUM", 1)] {
        let (events, _) = play(other, seed, 24.0, |_| {});
        let mut post = None;
        for e in &events {
            match e.kind.as_str() {
                "gs_lock" => {
                    let (n, h, len, way) = (e.i(7), e.f(9), e.f(10), [e.f(5), e.f(6)]);
                    let least = APART * TIGHT[2] * (n - 1) as f64;
                    assert!(n >= 5 && len >= least - 1e-9, "{other}: {n} stones in {len}");
                    let foot = geom::sub([e.f(3), e.f(4)], geom::scale(way, 0.5 * h + GAP));
                    let (pebble, dir) = place(foot, way, e.f(15), len, len);
                    let at = geom::sub(pebble, geom::scale(dir, REACH));
                    assert!(
                        at[0].abs() < 3.0 && at[1].abs() < 3.0,
                        "{other}: the ball would stand at {at:?}"
                    );
                    post = Some(at);
                }
                "gs_tap" => {
                    let at = post.take().expect("it locks before it taps");
                    let off = geom::norm([e.f(3) - at[0], e.f(4) - at[1]]);
                    assert!(off < 0.35, "{other}: it taps {off} from the pebble");
                }
                _ => {}
            }
        }
    }
}

/// The slab at the door throws a close enemy off, at most once in three bars, and the row comes all the same.
#[test]
fn the_door_only_makes_room() {
    let mut doors = 0;
    for (other, seed) in [("CLARINET", 3), ("BASS DRUM", 2), ("SNARE DRUM", 1), ("CELLO", 5)] {
        let (events, beat) = play(other, seed, 24.0, |_| {});
        let at: Vec<f64> = events.iter().filter(|e| e.kind == "gs_door").map(|e| e.t).collect();
        assert!(at.windows(2).all(|w| w[1] - w[0] > 11.9 * beat), "{other}: {at:?}");
        doors += at.len();
        for t in at {
            // the row under way goes on: it locks (or a special takes its place)
            let row = ["gs_lock", "gs_off", "gs_wait", "gs_fall"];
            let next = events.iter().find(|e| e.t > t && row.contains(&e.kind.as_str()));
            assert!(next.is_some_and(|e| e.kind != "gs_fall"), "{other} at {t}");
        }
    }
    assert!(doors >= 2, "{doors} doors");
}

/// Whoever stands still is buried by nearly every row, and the rows grow with it.
#[test]
fn standing_still_is_a_mistake() {
    let (events, _) = play("TARGET DUMMY", 2, 34.0, |_| {});
    let falls: Vec<&Event> = events.iter().filter(|e| e.kind == "gs_fall").collect();
    let hit = falls.iter().filter(|e| e.i(9) != 0).count();
    assert!(
        falls.len() >= 6 && hit * 10 >= falls.len() * 8,
        "{hit} of {}",
        falls.len()
    );
    let first = falls[0].f(8);
    assert!(falls.last().unwrap().f(8) > first, "the stones grow with the hits");
}

/// Its specials come one at a time.
#[test]
fn one_thing_at_a_time() {
    for (other, seed) in [("CLARINET", 3), ("BASS DRUM", 5)] {
        play(other, seed, 26.0, |f| {
            let s = &f.brain.btrombone[0];
            // (a wreath that has done its work may still lie there)
            let wreath = s.wreath.as_ref().is_some_and(|w| w.flying(f.t));
            let up = usize::from(wreath) + usize::from(s.monument.is_some());
            assert!(up + usize::from(s.laugh.is_some()) <= 1, "{other} at {}", f.t);
        });
    }
}

/// LAST LAUGH! comes once, when it is low, and plays its beats: two rows of dominoes, the rock, the nod, the hand.
#[test]
fn the_last_laugh_comes_once() {
    let (events, beat) = play("TARGET DUMMY", 2, 22.0, |f| {
        if f.t > f.rules.t_fight + 3.0 {
            f.balls[0].hp = f.balls[0].hp.min(20.0);
        }
    });
    let at = |kind: &str| {
        events
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.t)
            .collect::<Vec<_>>()
    };
    let laugh = at("gs_laugh");
    assert_eq!(laugh.len(), 1, "{laugh:?}");
    for (kind, beats) in [("gs_rock", 4.0), ("gs_nod", 7.25), ("gs_slam", 8.0), ("gs_ldone", 10.5)] {
        let t = at(kind);
        assert_eq!(t.len(), 1, "{kind}");
        assert!(
            (t[0] - laugh[0] - beats * beat).abs() < 0.05,
            "{kind} at {}",
            t[0] - laugh[0]
        );
    }
    assert_eq!(at("gs_row").len(), 2);
}

//! Fights for the Marimba's second form, NO PEEKING: its beats, its cones, its three specials, and that the starter Marimba is
//! left alone.
use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// MARIMBA and an opponent from the rosters.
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

/// A rework fight with the Marimba (left) in the form `form`, and the opponent's newest.
fn rework(pair: &[FighterCfg; 2], seed: u64, form: i64) -> Setup<'_> {
    let mut setup = testing::bare_setup(pair, seed);
    let theirs = crate::brain::starter::latest_form(&pair[1].name);
    let forms = Value::List(vec![Value::Int(form), Value::Int(theirs)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .expect("rules");
    setup
}

/// Steps a fight against `other` for `secs`, hands it to `look` after every step, and gives its events and the length of a
/// beat.
fn play(other: &str, seed: u64, secs: f64, mut look: impl FnMut(&mut Fight)) -> (Vec<Event>, f64) {
    let p = pair(other);
    let setup = rework(&p, seed, FORM);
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

/// Makes it low after three seconds, and keeps the enemy on its feet.
fn low(f: &mut Fight) {
    if f.t > f.rules.t_fight + 3.0 {
        f.balls[0].hp = f.balls[0].hp.clamp(8.0, 20.0);
    }
    f.balls[1].hp = f.balls[1].hp.max(60.0);
}

/// Every whack of the standard attack is on a beat, or on the half of one.
#[test]
fn every_whack_is_on_the_beat() {
    for (other, seed) in [("CLARINET", 3), ("TRUMPET", 2), ("PICCOLO", 4), ("TARGET DUMMY", 1)] {
        let (events, beat) = play(other, seed, 40.0, |f| {
            for k in 0..2 {
                f.balls[k].hp = f.balls[k].hp.max(60.0);
            }
        });
        let zero = of(&events, "mb_bar")[0].f(5);
        let whacks: Vec<&Event> = of(&events, "mb_whack")
            .into_iter()
            .filter(|e| !matches!(e.i(5), 7 | 12))
            .collect();
        for w in &whacks {
            let on = 2.0 * (w.t - zero) / beat;
            // (two steps of the engine, which nobody hears)
            assert!((on - on.round()).abs() < 0.09, "{other}: whack {} at {}", w.i(5), w.t);
        }
        assert!(whacks.len() >= 8, "{other}: {} whacks", whacks.len());
    }
}

/// Whoever is too quick for it makes it hit the floor once; the second time in a row it comes round with the back of the
/// mallet, half a beat later.
#[test]
fn the_second_miss_in_a_row_comes_round() {
    let (events, beat) = play("CLARINET", 3, 40.0, |f| {
        for k in 0..2 {
            f.balls[k].hp = f.balls[k].hp.max(60.0);
        }
    });
    let whacks = of(&events, "mb_whack");
    let rounds = whacks
        .windows(3)
        .filter(|w| w[0].i(5) == 0 && w[1].i(5) == 0 && matches!(w[2].i(5), 2 | 8))
        .filter(|w| (w[2].t - w[1].t - 0.5 * beat).abs() < 0.03)
        .count();
    assert!(
        rounds >= 1,
        "{:?}",
        whacks.iter().map(|e| (e.t, e.i(5))).collect::<Vec<_>>()
    );
}

/// Every hit with the head puts one cone on the enemy; the one after the fifth bursts it, the head grows, and the next bar is
/// the one with four mallets.
#[test]
fn the_sixth_whack_bursts_it() {
    let (events, _) = play("TARGET DUMMY", 2, 60.0, |f| f.balls[1].hp = 100.0);
    let bursts = of(&events, "mb_burst");
    assert!(bursts.len() >= 2, "{} bursts", bursts.len());
    for (i, b) in bursts.iter().enumerate() {
        assert_eq!(b.i(5), i as i64 + 1);
        assert_eq!(b.i(6), (i as i64 + 1).min(2));
        let last = of(&events, "mb_cone").into_iter().rfind(|e| e.t < b.t && e.i(6) == 0);
        assert_eq!(last.map(|e| e.i(3)), Some(CONES), "burst {i}");
        let next = events.iter().find(|e| e.kind == "mb_bar" && e.t > b.t);
        assert!(next.is_none_or(|e| e.i(4) == 2 || e.i(4) == 3), "after burst {i}");
    }
}

/// It misses now and then, and then the mallet is stuck; but most of its whacks land.
#[test]
fn it_misses_and_is_stuck() {
    let (mut hits, mut misses, mut tugs) = (0, 0, 0);
    for (other, seed) in [
        ("CLARINET", 3),
        ("TRUMPET", 2),
        ("OBOE", 4),
        ("DRUMS", 1),
        ("VIOLA", 5),
        ("PIANO", 6),
    ] {
        let (events, _) = play(other, seed, 50.0, |f| {
            for k in 0..2 {
                f.balls[k].hp = f.balls[k].hp.max(60.0);
            }
        });
        for w in of(&events, "mb_whack") {
            match w.i(5) {
                0 => misses += 1,
                1 | 2 => hits += 1,
                _ => {}
            }
        }
        tugs += of(&events, "mb_tug").len();
    }
    assert!(hits > 2 * misses, "{hits} hits, {misses} misses");
    assert!(misses >= 3 && tugs >= 2, "{misses} misses, {tugs} tugs");
}

/// It is certain of a corner post now and then, and of the Dad, whose state only ever goes up, one at a time.
#[test]
fn the_wrong_customer() {
    let (mut posts, mut dads) = (0, 0);
    for (other, seed) in [
        ("CLARINET", 3),
        ("TRUMPET", 2),
        ("PICCOLO", 4),
        ("TUBA", 6),
        ("HARP", 7),
    ] {
        let (events, _) = play(other, seed, 50.0, |f| {
            for k in 0..2 {
                f.balls[k].hp = f.balls[k].hp.max(60.0);
            }
        });
        posts += of(&events, "mb_boing").len();
        let states: Vec<i64> = of(&events, "mb_dad").iter().map(|e| e.i(3)).collect();
        assert!(
            states.windows(2).all(|w| w[1] == w[0] + 1 || w[0] == MUMMY),
            "{other}: {states:?}"
        );
        dads += states.len();
    }
    assert!(posts >= 2, "{posts} posts");
    assert!(dads >= 5, "the Dad was hit {dads} times");
}

/// YOUR TURN: the long one first, then the short ones; both ways it can go keep their beats, and nothing of it is lethal
/// before the BONK.
#[test]
fn everybody_gets_a_turn() {
    let (mut posts, mut heads) = (0, 0);
    for (other, seed) in [
        ("TARGET DUMMY", 2),
        ("CLARINET", 3),
        ("TRUMPET", 2),
        ("TUBA", 4),
        ("CELLO", 5),
    ] {
        let (events, beat) = play(other, seed, 60.0, |f| {
            for k in 0..2 {
                f.balls[k].hp = f.balls[k].hp.max(60.0);
            }
        });
        let starts = of(&events, "mba_start");
        assert!(!starts.is_empty(), "{other}");
        for (i, s) in starts.iter().enumerate() {
            assert_eq!(s.i(3), i64::from(i > 0), "{other}");
            let until = events
                .iter()
                .find(|e| e.kind == "mba_end" && e.t > s.t)
                .map_or(f64::MAX, |e| e.t);
            let at = |kind: &str| {
                events
                    .iter()
                    .find(|e| e.kind == kind && e.t >= s.t && e.t < until)
                    .map(|e| (e.t - s.t) / beat)
            };
            let (bonk, spring) = (if i > 0 { 5.0 } else { 10.0 }, 4.0);
            if let Some(b) = at("mba_bonk") {
                assert!((b - bonk).abs() < 0.06, "{other}: BONK at {b}");
                heads += 1;
            }
            if let Some(b) = at("mba_spring") {
                assert!((b - spring).abs() < 0.06, "{other}: the post lets go at {b}");
                posts += 1;
            }
        }
    }
    assert!(heads >= 4 && posts >= 1, "{heads} heads, {posts} posts");
}

/// GRANDMA'S TURN: she waits, and her whack is on the ninth beat; if the loop was empty, the slipper finds the enemy.
#[test]
fn grandma_never_misses() {
    let (mut bonks, mut slaps) = (0, 0);
    for (other, seed) in [
        ("TARGET DUMMY", 2),
        ("CLARINET", 3),
        ("TRUMPET", 2),
        ("TUBA", 4),
        ("PICCOLO", 5),
        ("FLUTE", 6),
        ("VIOLIN", 7),
    ] {
        let (events, beat) = play(other, seed, 60.0, |f| {
            for k in 0..2 {
                f.balls[k].hp = f.balls[k].hp.max(60.0);
            }
        });
        for s in of(&events, "mbb_start") {
            let end = events.iter().find(|e| e.kind == "mbb_end" && e.t > s.t);
            let Some(end) = end else { continue };
            let at = |kind: &str| {
                events
                    .iter()
                    .find(|e| e.kind == kind && e.t >= s.t && e.t <= end.t)
                    .map(|e| (e.t - s.t) / beat)
            };
            assert!(at("mbb_whiff").is_none_or(|b| (b - 2.0).abs() < 0.06), "{other}");
            if let Some(b) = at("mbb_bonk") {
                assert!((b - 9.0).abs() < 0.06, "{other}: BONK at {b}");
                bonks += 1;
            } else if at("mbb_empty").is_some() && at("mbb_throw").is_some() {
                assert!(at("mbb_slap").is_some_and(|b| b < 11.0), "{other}: no slap");
                slaps += 1;
            }
            assert!(at("mbb_in").is_none() || at("mbb_out").is_some(), "{other}: she stays");
        }
    }
    assert!(bonks >= 4 && slaps >= 1, "{bonks} whacks, {slaps} slippers");
}

/// EVERYBODY'S TURN comes once, when it is low; from then on it fights with open eyes, and the floor is bare after the children.
#[test]
fn everybodys_turn_comes_once() {
    for (other, seed) in [("TARGET DUMMY", 2), ("CLARINET", 3), ("TUBA", 4), ("TROMBONE", 5)] {
        let (events, beat) = play(other, seed, 34.0, low);
        let start = of(&events, "mbc_start");
        assert_eq!(start.len(), 1, "{other}");
        for (kind, beats) in [
            ("mbc_tik", 1.5),
            ("mbc_crack", 8.0),
            ("mbc_bare", 13.0),
            ("mbc_end", 14.0),
        ] {
            let e = of(&events, kind);
            assert_eq!(e.len(), 1, "{other}: {kind}");
            let b = (e[0].t - start[0].t) / beat;
            assert!((b - beats).abs() < 0.06, "{other}: {kind} at {b}");
        }
        let bars: Vec<i64> = of(&events, "mb_bar")
            .iter()
            .filter(|e| e.t > start[0].t)
            .map(|e| e.i(4))
            .collect();
        assert!(!bars.is_empty() && !bars.contains(&0), "{other}: {bars:?}");
    }
}

/// Nobody jumps: neither ball while it is carried, nor the mallet's head, from one step to the next; whoever it carries stays
/// inside the ropes; its specials come one at a time; and it lets go of everybody in the end.
#[test]
fn nothing_jumps() {
    let mut worst: Vec<(f64, String)> = Vec::new();
    for (other, seed) in [
        ("CLARINET", 3),
        ("TUBA", 5),
        ("CELLO", 2),
        ("BASSOON", 4),
        ("VIOLIN", 1),
        ("SOPRILLO SAX", 2),
        ("UKULELE", 3),
        ("GLOCKENSPIEL", 1),
    ] {
        let mut was: Option<([V2; 2], [bool; 2], [f64; 3])> = None;
        play(other, seed, 44.0, |f| {
            low(f);
            let s = &f.brain.marimba[0];
            let n = usize::from(s.turn.is_some()) + usize::from(s.gran.is_some()) + usize::from(s.every.is_some());
            assert!(n <= 1, "{other} at {}", f.t);
            if s.foe.is_none() && n == 0 && s.flight.is_none() {
                assert_eq!(s.does, 0, "{other} at {}", f.t);
            }
            let now = [f.balls[0].p, f.balls[1].p];
            let mine = [s.me.is_some(), s.foe.is_some()];
            for k in 0..2 {
                let lim = f.rules.a - radius(f, k) + 0.25;
                assert!(now[k][0].is_finite() && now[k][1].is_finite());
                assert!(
                    !mine[k] || now[k][0].abs().max(now[k][1].abs()) < lim,
                    "{other}: {k} at {:?}, {}",
                    now[k],
                    f.t
                );
            }
            let doing = || format!("{other} {:.2} bar {} n {n} does {}", f.t, s.bar.is_some(), s.does);
            if let Some((p, held, h)) = was {
                for k in 0..2 {
                    if held[k] && mine[k] {
                        worst.push((gap(p[k], now[k]), format!("ball {k} {}", doing())));
                    }
                }
                let d = gap([h[0], h[1]], [s.head[0], s.head[1]]).max((h[2] - s.head[2]).abs());
                worst.push((
                    0.4 * d,
                    format!(
                        "head by {d:.2} from {h:.1?} to {:.1?} me {:.1?} {:?} {}",
                        s.head,
                        now[0],
                        (
                            s.bar.map(|q| q.at(f)),
                            s.turn.map(|q| q.at(f)),
                            s.gran.map(|q| q.at(f)),
                            s.every.map(|q| q.at(f))
                        ),
                        doing()
                    ),
                ));
            }
            was = Some((now, mine, s.head));
        });
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!(worst[0].0 < 0.6, "{:#?}", &worst[..30.min(worst.len())]);
}

/// In a ring too small for them its specials wait.
#[test]
fn a_small_ring_has_no_room_for_its_specials() {
    let (events, _) = play("TARGET DUMMY", 2, 24.0, |f| {
        f.rules.a = ROOM - 0.1;
        low(f);
    });
    for kind in ["mba_start", "mbb_start", "mbc_start"] {
        assert!(of(&events, kind).is_empty(), "{kind}");
    }
    assert!(of(&events, "mb_whack").len() >= 3, "but it goes on whacking");
}

/// The starter Marimba, its first form, still throws its mallets.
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
        f.events.iter().all(|e| !e.kind.starts_with("mb")),
        "the party is a second form"
    );
}

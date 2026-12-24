//! The cue list's tests: the table knows every attack, and a real match's lists keep the rules.

use bf_core::fightfile::BarSettings;

use super::*;
use crate::kit::KITS;
use crate::setup::Setup;
use crate::time::Clock;

/// A match of the fighters `a` and `b`, `balls` a side, with its shots' paths.
fn played(a: &str, b: &str, balls: u8, seed: u64) -> Match {
    let kit = |name: &str| kit::kit(name).expect("a fighter");
    crate::run(
        &Setup {
            names: [a.to_string(), b.to_string()],
            kits: [kit(a), kit(b)],
            bar: BarSettings {
                balls,
                ..BarSettings::DEFAULT
            },
            clock: Clock::of_tempo(118.0),
            handicap: [1.0, 1.0],
            dmg_scale: 1.0,
            seed,
        },
        true,
    )
}

/// Every fighter has its row, in the kits' order; every gesture lies on the aim bar before the breath, in order.
#[test]
fn the_table_knows_every_attack() {
    let names: Vec<&str> = winds::WINDS.iter().map(|r| r.fighter).collect();
    let kits: Vec<&str> = KITS.iter().map(|k| k.fighter).collect();
    assert_eq!(names, kits);
    for name in names {
        for (attack, nth) in [(0, 0), (0, 1), (0, 2), (1, 0), (2, 0), (3, 0)] {
            let beats = gestures(name, attack, nth);
            assert!(!beats.is_empty(), "{name} {attack} {nth}: nothing is seen of it");
            assert!(
                beats.windows(2).all(|w| w[0] < w[1]),
                "{name} {attack} {nth}: {beats:?}"
            );
            assert!(
                beats.iter().all(|b| (A1..=A4).contains(b)),
                "{name} {attack} {nth}: {beats:?}"
            );
        }
    }
}

/// An ordinary attack's endings that wind up another way are a kit's, one row an ending, and they come round again; a
/// special has none.
#[test]
fn an_ending_has_its_own_wind_up() {
    for (i, (who, nth, _)) in winds::AGAIN.iter().enumerate() {
        assert!(KITS.iter().any(|k| k.fighter == *who), "{who} is nobody");
        assert!((1..ENDINGS).contains(nth), "{who} {nth}");
        let twice = winds::AGAIN[i + 1..].iter().any(|(w, n, _)| (w, n) == (who, nth));
        assert!(!twice, "{who} {nth} is there twice");
    }
    let harp = |attack: usize, nth: usize| gestures("HARP", attack, nth);
    assert_eq!(harp(0, 1), [A1N, A2, A2N, A3]);
    assert_eq!(harp(0, 4), harp(0, 1));
    assert_eq!(harp(0, 3), harp(0, 0));
    assert_eq!(harp(2, 1), harp(2, 0));
    assert_eq!(leaves("HARP", 0, 1, Flight::Straight), A2);
    assert_eq!(leaves("HARP", 0, 2, Flight::Straight), A4);
}

/// A turn that fires something has one leaving between `a2` and `a4&`; its bounces and steps lie on sixteenths between
/// that and the breath; its strikes are the record's moments, each once.
#[test]
fn a_turns_list_keeps_the_rules() {
    let mut ways = [0, 0];
    for (a, b, seed) in [
        ("PICCOLO", "CLARINET", 3),
        ("TUBA", "EUPHONIUM", 5),
        ("MARIMBA", "PIANO", 7),
    ] {
        let m = played(a, b, 3, seed);
        for (k, turn) in m.turns.iter().enumerate() {
            let list = of_turn(&m, k);
            assert!(list.windows(2).all(|w| w[0].beat <= w[1].beat), "{list:?}");
            assert!(list.iter().all(|c| 0.0 < c.force && c.force <= 1.0), "{list:?}");
            let leaves: Vec<f64> = (list.iter().filter(|c| c.what == What::Leave))
                .map(|c| c.beat)
                .collect();
            assert_eq!(leaves.len(), usize::from(shown(&m, k).is_some()), "turn {}", turn.n);
            for c in list.iter().filter(|c| matches!(c.what, What::Bounce | What::Step)) {
                ways[usize::from(c.what == What::Step)] += 1;
                assert!(leaves[0] < c.beat && c.beat < A4N, "turn {}: {c:?}", turn.n);
                assert_eq!(c.beat, (c.beat / SIXTEENTH).round() * SIXTEENTH);
            }
            let mut struck: Vec<f64> = (turn.hits.iter().map(|h| h.t))
                .chain(turn.bites.iter().filter(|b| !b.on_way).map(|b| b.t))
                .map(|t| (t - turn.t_one) / (m.clock.bar / 4.0))
                .collect();
            struck.sort_by(f64::total_cmp);
            struck.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            let strikes: Vec<f64> = (list.iter().filter(|c| c.what == What::Strike))
                .map(|c| c.beat)
                .collect();
            assert_eq!(strikes, struck, "turn {}", turn.n);
        }
    }
    assert!(ways[0] > 0 && ways[1] > 0, "a bounce and a step were seen: {ways:?}");
}

/// A special that fires the enemy's last one back shows that one.
#[test]
fn a_copy_shows_what_it_copied() {
    let copies = (0..40).find_map(|seed| {
        let m = played("EUPHONIUM", "SYNTH", 3, seed);
        (0..m.turns.len()).find_map(|k| shown(&m, k).filter(|s| s.copied))
    });
    let copy = copies.expect("a match in which it copies");
    assert_eq!(copy.fighter, "SYNTH");
    assert!(copy.attack > 0);
}

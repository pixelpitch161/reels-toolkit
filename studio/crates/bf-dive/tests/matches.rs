//! The recorded fights in `tests/matches`: whoever builds on the record (picture, music, story) can work with them.

use bf_dive::record::{Match, Play, What};

/// A recorded fight.
fn recorded(name: &str) -> Match {
    let path = format!("{}/tests/matches/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn they_read_and_hang_together() {
    for name in ["duel", "teams", "squads", "four", "free_for_all", "six"] {
        let m = recorded(name);
        let ko = m.t_ko().expect("a knock-out");
        assert!((49.0..=53.0).contains(&ko), "{name}: {ko}");
        assert!(m.log.windows(2).all(|w| w[0].beat <= w[1].beat), "{name}");
        assert!(
            m.turns.iter().enumerate().all(|(i, t)| t.sn as usize == i + 1),
            "{name}"
        );
        for t in &m.turns {
            let strikes = m
                .log
                .iter()
                .filter(|e| e.sn == t.sn && matches!(e.what, What::Strike { .. }))
                .count();
            assert_eq!(
                strikes,
                usize::from(matches!(t.play, Play::Move(_) | Play::Spoilt(_))),
                "{name} turn {}",
                t.sn
            );
        }
        let last = m.winner.expect("a winner");
        assert!(m.of_side(last).any(|f| m.hp[f] > 0), "{name}");
        assert!(
            (0..m.fighters.len()).all(|f| (m.hp[f] == 0) == m.outs.iter().any(|o| o.who == f)),
            "{name}"
        );
    }
}

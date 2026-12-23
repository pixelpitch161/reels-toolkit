//! Stage Dive's table against the fighters this app offers (design Appendix A): every row is a fighter's of the app.
//! Not every fighter has one: a fighter joins Boxing first and gets its Stage Dive moves only when they are asked for
//! (Aedan, 2026-12-22), and until then a match with it is refused in words.

use std::collections::BTreeSet;

use bf_content::{PORTED, dive_match, offered};
use bf_core::fightfile::{FightFile, Game};
use bf_stagedive::kit::{KITS, kit, no_moves};

#[test]
fn every_row_is_a_ported_fighters() {
    let rows: BTreeSet<&str> = KITS.iter().map(|k| k.fighter).collect();
    assert!(rows.len() >= 49, "the 49 fighters of December 2026: {}", rows.len());
    let strangers: Vec<&&str> = rows.iter().filter(|name| !PORTED.contains(*name)).collect();
    assert!(strangers.is_empty(), "not fighters of this app: {strangers:?}");
    let offered: BTreeSet<&str> = offered(Game::StageDive).into_iter().collect();
    assert_eq!(
        offered, rows,
        "Stage Dive offers the fighters of its table and no others"
    );
}

/// The squads sample with a fighter that has no moves for its flutes: words, not a panic.
#[test]
fn a_fighter_without_moves_is_refused_in_words() {
    let sample = include_str!("../../../fights/dive/flutes_vs_euphoniums.toml");
    for name in PORTED.iter().filter(|name| kit(name).is_none()) {
        let text = sample
            .replace("\"FLUTE\"", &format!("\"{name}\""))
            .replace("\nFLUTE = ", &format!("\n\"{name}\" = "));
        let ff = FightFile::parse(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let said = dive_match(&ff, 1).expect_err(name).to_string();
        assert!(said.contains(&no_moves(name)), "{said}");
    }
}

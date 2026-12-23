//! Every Bar Fight kit is a fighter's that the app offers (the Bar Fight plan's Task 4). Never the other way round: a
//! new fighter comes to Boxing first, and Bar Fight leaves it out until its moves there are asked for.

use std::collections::BTreeSet;

use bf_barfight::kit::KITS;
use bf_content::{PORTED, offered};
use bf_core::fightfile::Game;

/// Every kit is a ported fighter's, each once, and the fighters that Bar Fight offers are the kits' and no others.
#[test]
fn every_kit_is_a_ported_fighters() {
    let strays: Vec<&str> = KITS.iter().map(|k| k.fighter).filter(|f| !PORTED.contains(f)).collect();
    assert!(strays.is_empty(), "kits of fighters that are not ported: {strays:?}");
    let kits: BTreeSet<&str> = KITS.iter().map(|k| k.fighter).collect();
    assert_eq!(kits.len(), KITS.len(), "a fighter with two kits");
    let offered: BTreeSet<&str> = offered(Game::BarFight).into_iter().collect();
    assert_eq!(offered, kits);
}

//! Every fighter this app has ported plays Bar Fight (the Bar Fight plan's Task 4): its roster key has a kit in
//! `bf_barfight`'s table, so a fighter ported without one is caught here, before a desk offers it for a Bar Fight.

use bf_barfight::kit::{KITS, kit};
use bf_content::PORTED;

/// Every ported fighter has a Bar Fight kit, and every kit is a ported fighter's, one each.
#[test]
fn every_ported_fighter_has_a_kit() {
    let missing: Vec<&str> = PORTED.iter().copied().filter(|name| kit(name).is_none()).collect();
    assert!(missing.is_empty(), "ported fighters with no Bar Fight kit: {missing:?}");
    let strays: Vec<&str> = KITS.iter().map(|k| k.fighter).filter(|f| !PORTED.contains(f)).collect();
    assert!(strays.is_empty(), "kits of fighters that are not ported: {strays:?}");
    assert_eq!(KITS.len(), PORTED.len(), "a fighter with two kits");
}

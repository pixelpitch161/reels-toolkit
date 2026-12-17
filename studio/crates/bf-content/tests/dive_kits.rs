//! Stage Dive's table against the fighters this app offers: every ported fighter has a Stage Dive row, so the
//! desk and autopilot can put any of them on the stage (design Appendix A).

use bf_content::PORTED;

#[test]
fn every_ported_fighter_has_a_row() {
    let missing: Vec<&str> = PORTED
        .iter()
        .copied()
        .filter(|name| bf_stagedive::kit::kit(name).is_none())
        .collect();
    assert!(missing.is_empty(), "no Stage Dive row for {missing:?}");
}

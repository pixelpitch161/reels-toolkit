//! Ability kind `inversion`, BARITONE HORN's INVERSION: its three valve caps land at once round the enemy, `size` ball radii out, after `land_beats` beats; then each fires through the middle to the opposite point, one every `gap_beats` beats, taking `cross_beats`, and hits an enemy it passes for `dmg_cross`; `ring_beats` after the last crossing the flipped triangle rings for `dmg` and a knock of `knock` (an enemy within `pad` ball radii of its edge is still caught; 0.5 when left out) (a Studio kind; the engine's `bf_sim::kinds::triad` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `inversion`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["land_beats"],
    &["size"],
    &["gap_beats"],
    &["cross_beats"],
    &["dmg_cross"],
    &["ring_beats"],
    &["dmg"],
    &["knock"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "land_beats",
    "size",
    "gap_beats",
    "cross_beats",
    "dmg_cross",
    "ring_beats",
    "dmg",
    "knock",
    "pad",
];

/// What an ability of kind `inversion` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InversionCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<InversionCfg, RosterError> {
    Ok(InversionCfg {})
}

/// Its numbers must be finite and not negative.
pub(crate) fn check(e: &Entry, prefix: &str, ab: &AbilityCfg) -> Result<(), RosterError> {
    for key in ALLOWED.iter().skip(3) {
        if let Some(x) = ab.get(key)
            && !(x.is_finite() && x >= 0.0)
        {
            return Err(e.err(&format!("{prefix}.{key}"), "must be a finite number, not negative"));
        }
    }
    Ok(())
}

//! Ability kind `constrict`, OPHICLEIDE's CONSTRICT: the head strikes for `dmg_catch`; a caught enemy is held and drawn off the ropes while the head runs a turn and a quarter round it over `coil_beats` beats, then the loop pulls tight for `dmg`, squeezes for `dmg_beat` on each of the next `hold_beats` beats and lets go with a knock of `knock` (a Studio kind; the engine's `bf_sim::kinds::serpent` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `constrict`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["dmg_catch"],
    &["coil_beats"],
    &["dmg"],
    &["hold_beats"],
    &["dmg_beat"],
    &["knock"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "dmg_catch",
    "coil_beats",
    "dmg",
    "hold_beats",
    "dmg_beat",
    "knock",
];

/// What an ability of kind `constrict` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstrictCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<ConstrictCfg, RosterError> {
    Ok(ConstrictCfg {})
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

//! Ability kind `flippers`, BASS SAX's FLIPPERS: for `dur_beats` beats two key levers of `len` ball radii are hinged on the two ropes that meet at the corner nearest the enemy, `inset` of a rope's length from the corner; the enemy's heading is bent toward that corner by `drain` radians a second, and on every beat both levers flip up through `sweep` degrees: an enemy inside a sweep takes `dmg` and a knock of `knock` toward the owner's nearest pad, or the ring's centre (a Studio kind; the engine's `bf_sim::kinds::bumpers` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `flippers`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["dur_beats"],
    &["inset"],
    &["len"],
    &["sweep"],
    &["drain"],
    &["dmg"],
    &["knock"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "dur_beats",
    "inset",
    "len",
    "sweep",
    "drain",
    "dmg",
    "knock",
];

/// What an ability of kind `flippers` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlippersCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<FlippersCfg, RosterError> {
    Ok(FlippersCfg {})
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

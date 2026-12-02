//! Ability kind `multiball`, BASS SAX's MULTIBALL: three pearl buttons of radius `r` ball radii fire `gap16` sixteenths apart, fanned `fan` degrees round the line to the enemy, at `speed` x the shared speed, and live `dur_beats` beats; a pearl bounces off the ropes, off the owner's pads (its speed x `boost` each time, up to `speed_max`) and off the enemy, which it stings for `dmg` and a knock of `knock`, at most once every `cool` seconds (a Studio kind; the engine's `bf_sim::kinds::bumpers` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `multiball`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["gap16"],
    &["fan"],
    &["speed"],
    &["boost"],
    &["speed_max"],
    &["dur_beats"],
    &["dmg"],
    &["knock"],
    &["cool"],
    &["r"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "gap16",
    "fan",
    "speed",
    "boost",
    "speed_max",
    "dur_beats",
    "dmg",
    "knock",
    "cool",
    "r",
];

/// What an ability of kind `multiball` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiballCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<MultiballCfg, RosterError> {
    Ok(MultiballCfg {})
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

//! Ability kind `suspension`, BARITONE HORN's SUSPENSION: its three valve caps land wide round the enemy, `size` ball radii out, after `land_beats` beats; an enemy still inside the triangle then (or within `pad` ball radii of its edge; 0.5 when left out) takes a small hit of `dmg_pin` (0.5 when left out) and is held still for `hold_beats` beats, and when the hold ends the chord resolves for `dmg` and a knock of `knock` away from the baritone (a Studio kind; the engine's `bf_sim::kinds::triad` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `suspension`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[&["land_beats"], &["size"], &["hold_beats"], &["dmg"], &["knock"]];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "land_beats",
    "size",
    "hold_beats",
    "dmg",
    "knock",
    "pad",
    "dmg_pin",
];

/// What an ability of kind `suspension` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SuspensionCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<SuspensionCfg, RosterError> {
    Ok(SuspensionCfg {})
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

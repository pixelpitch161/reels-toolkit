//! Ability kind `river`, ENGLISH HORN's RIVER OF TUONELA: after `open_beats` a river `width` ball radii wide runs across the whole ring along the line from the fighter through the enemy, for `flow_beats`; an enemy in it is carried downstream at `current` ring units a second and cannot swim against it, and each beat it spends in the water is a cold hit of `dmg_tick` (a Studio kind; the engine's `bf_sim::kinds::tuonela` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `river`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["open_beats"],
    &["flow_beats"],
    &["width"],
    &["current"],
    &["dmg_tick"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "open_beats",
    "flow_beats",
    "width",
    "current",
    "dmg_tick",
];

/// What an ability of kind `river` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RiverCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<RiverCfg, RosterError> {
    Ok(RiverCfg {})
}

/// Its numbers must be finite and not negative, with a river that is open for some time and has some width.
pub(crate) fn check(e: &Entry, prefix: &str, ab: &AbilityCfg) -> Result<(), RosterError> {
    for key in ALLOWED.iter().skip(3) {
        if let Some(x) = ab.get(key)
            && !(x.is_finite() && x >= 0.0)
        {
            return Err(e.err(&format!("{prefix}.{key}"), "must be a finite number, not negative"));
        }
    }
    if ab.get("flow_beats").is_some_and(|x| x <= 0.0) || ab.get("width").is_some_and(|x| x <= 0.0) {
        return Err(e.err(
            &format!("{prefix}.flow_beats"),
            "a river must flow for some time and have some width",
        ));
    }
    Ok(())
}

//! Ability kind `still_water`, ENGLISH HORN's STILL WATER: a pool `pool` ball radii across spreads under the enemy where it stands and slows it to `pool_slow` of its speed; after `still_beats` its reflection bursts up, and an enemy still in the pool takes `dmg` and a knock of `knock` away from the pool's centre (a Studio kind; the engine's `bf_sim::kinds::tuonela` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `still_water`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[&["pool"], &["pool_slow"], &["still_beats"], &["dmg"], &["knock"]];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "pool",
    "pool_slow",
    "still_beats",
    "dmg",
    "knock",
];

/// What an ability of kind `still_water` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StillWaterCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<StillWaterCfg, RosterError> {
    Ok(StillWaterCfg {})
}

/// Its numbers must be finite and not negative, a pool with some size and a pool_slow from 0 to 1.
pub(crate) fn check(e: &Entry, prefix: &str, ab: &AbilityCfg) -> Result<(), RosterError> {
    for key in ALLOWED.iter().skip(3) {
        if let Some(x) = ab.get(key)
            && !(x.is_finite() && x >= 0.0)
        {
            return Err(e.err(&format!("{prefix}.{key}"), "must be a finite number, not negative"));
        }
    }
    if ab.get("pool").is_some_and(|x| x <= 0.0) || ab.get("pool_slow").is_some_and(|x| x > 1.0) {
        return Err(e.err(
            &format!("{prefix}.pool"),
            "a pool must have some size, and its pool_slow be from 0 to 1",
        ));
    }
    Ok(())
}

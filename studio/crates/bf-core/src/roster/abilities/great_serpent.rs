//! Ability kind `great_serpent`, OPHICLEIDE's THE SERPENT: after `tele` beats a giant serpent comes in from the ropes behind the ball at `speed` times the shared speed, winding `wiggle` degrees and turning toward the enemy at up to `turn` degrees a second; its head (`head_r` ball radii) butts the enemy for `dmg` and a knock of `knock`, up to `hits_max` times at least `rehit_beats` beats apart, and it is gone after `life_beats` beats at the latest (a Studio kind; the engine's `bf_sim::kinds::serpent` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `great_serpent`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["tele"],
    &["speed"],
    &["head_r"],
    &["turn"],
    &["wiggle"],
    &["dmg"],
    &["knock"],
    &["hits_max"],
    &["rehit_beats"],
    &["life_beats"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "tele",
    "speed",
    "head_r",
    "turn",
    "wiggle",
    "dmg",
    "knock",
    "hits_max",
    "rehit_beats",
    "life_beats",
];

/// What an ability of kind `great_serpent` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreatSerpentCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<GreatSerpentCfg, RosterError> {
    Ok(GreatSerpentCfg {})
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

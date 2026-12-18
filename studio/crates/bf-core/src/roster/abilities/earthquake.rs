//! Ability kind `earthquake`, VOICE's EARTHQUAKE, its low-HP special: its mic jumps out of the ball, flies over
//! the enemy and drops on it head first so hard that the whole ring shakes, and the enemy bounces and is hurt on
//! every bounce (a Studio kind; the fighter's brain file, `bf_sim::brain::voice`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `earthquake`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `earthquake` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EarthquakeCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<EarthquakeCfg, RosterError> {
    Ok(EarthquakeCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

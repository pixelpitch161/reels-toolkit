//! Ability kind `greatest_hits`, BASS RECORDER's GREATEST HITS, its low-HP special: tape bursts out of it and wraps
//! the enemy, a giant pencil winds it up like a cassette, and the three biggest hits of the fight land again, each
//! with its own number (a Studio kind; the fighter's brain file, `bf_sim::brain::recorder`, runs it and holds its
//! numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `greatest_hits`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `greatest_hits` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreatestHitsCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<GreatestHitsCfg, RosterError> {
    Ok(GreatestHitsCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

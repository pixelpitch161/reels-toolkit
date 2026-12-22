//! Ability kind `magnet`, CONTRA-ALTO CLARINET's PULLED INTO A MEETING: a box of paperclips tips over the enemy, and a red horseshoe magnet pulls it in by its own
//! chain, and then the fighter after it (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::contralto`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `magnet`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `magnet` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MagnetCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<MagnetCfg, RosterError> {
    Ok(MagnetCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

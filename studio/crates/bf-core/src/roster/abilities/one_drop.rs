//! Ability kind `one_drop`, BASS FLUTE's ONE DROP, its low-HP special: one drop of rain touches it; the whole crowd's
//! umbrellas open, and eight of them come down as one wall that sweeps the enemy from rope to rope, close round it and
//! burst open at once (a Studio kind; the fighter's brain file, `bf_sim::brain::bflute`, runs it and holds its
//! numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `one_drop`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `one_drop` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OneDropCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<OneDropCfg, RosterError> {
    Ok(OneDropCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

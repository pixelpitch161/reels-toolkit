//! Ability kind `vibe_check`, VIBRAPHONE's VIBE CHECK: the floor is a plate, a bow draws the sand on it into figures, and whoever
//! is not on a line when the plate heaves is thrown up (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::vibraphone`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `vibe_check`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `vibe_check` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VibeCheckCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<VibeCheckCfg, RosterError> {
    Ok(VibeCheckCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

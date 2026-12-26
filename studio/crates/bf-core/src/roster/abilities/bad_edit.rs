//! Ability kind `bad_edit`, BASS RECORDER's BAD EDIT: giant scissors cut the enemy in two, its halves hop about
//! looking for each other, and splicing tape slaps them back together crooked, so it skips for a while (a Studio
//! kind; the fighter's brain file, `bf_sim::brain::recorder`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `bad_edit`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `bad_edit` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BadEditCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<BadEditCfg, RosterError> {
    Ok(BadEditCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

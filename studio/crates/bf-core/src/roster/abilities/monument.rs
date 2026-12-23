//! Ability kind `monument`, BASS TROMBONE's MIND THE STEP., its level 3 special: stone drums shoot up under the enemy and carry it up, then are
//! knocked out from under it one by one
//! (a Studio kind; the fighter's brain file, `bf_sim::brain::btrombone`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `monument`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `monument` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonumentCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<MonumentCfg, RosterError> {
    Ok(MonumentCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

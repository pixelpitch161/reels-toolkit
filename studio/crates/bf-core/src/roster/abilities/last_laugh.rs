//! Ability kind `last_laugh`, BASS TROMBONE's LAST LAUGH!, its low-HP special: two rows of gravestones wake a giant of stone behind the ring, which
//! nods and brings its hand down on the enemy
//! (a Studio kind; the fighter's brain file, `bf_sim::brain::btrombone`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `last_laugh`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `last_laugh` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LastLaughCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<LastLaughCfg, RosterError> {
    Ok(LastLaughCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

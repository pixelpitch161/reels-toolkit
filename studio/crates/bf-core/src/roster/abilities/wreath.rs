//! Ability kind `wreath`, BASS TROMBONE's CONDOLENCES., its level 2 special: a stone funeral wreath is thrown over the enemy like a quoit,
//! wobbles round it like a coin on a table and claps flat
//! (a Studio kind; the fighter's brain file, `bf_sim::brain::btrombone`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `wreath`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `wreath` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WreathCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<WreathCfg, RosterError> {
    Ok(WreathCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

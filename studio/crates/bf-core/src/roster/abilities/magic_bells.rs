//! Ability kind `magic_bells`, GLOCKENSPIEL's MAGIC BELLS: three bells, two red shoes, and the enemy has to dance to the ropes
//! and off them (a Studio kind; the fighter's brain file, `bf_sim::brain::glockenspiel`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `magic_bells`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `magic_bells` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MagicBellsCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<MagicBellsCfg, RosterError> {
    Ok(MagicBellsCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

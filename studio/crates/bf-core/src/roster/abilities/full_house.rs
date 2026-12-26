//! Ability kind `full_house`, CIMBASSO's FULL HOUSE: its low-HP special: a whole theatre front rises
//! behind the far ropes and falls over the ring; only the spot where its one open window lands is safe (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::cimbasso`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `full_house`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `full_house` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FullHouseCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<FullHouseCfg, RosterError> {
    Ok(FullHouseCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

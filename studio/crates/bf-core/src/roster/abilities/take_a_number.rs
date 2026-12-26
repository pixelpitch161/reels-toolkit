//! Ability kind `take_a_number`, CONTRA-ALTO CLARINET's TAKE A NUMBER: a ticket, No. 2, slaps onto the enemy and a giant rubber stamp prints No. 1, No. 3 and
//! DENIED on it (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::contralto`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `take_a_number`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `take_a_number` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TakeANumberCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<TakeANumberCfg, RosterError> {
    Ok(TakeANumberCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

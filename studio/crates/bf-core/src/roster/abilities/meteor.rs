//! Ability kind `meteor`, SARRUSOPHONE's METEOR SNACK, its low-HP special: it catches the meteor in its jaws, eats it, and its bones grow
//! back into a living T. rex, which it stays until the end (a Studio kind; the
//! fighter's brain file, `bf_sim::brain::sarrus`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `meteor`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `meteor` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeteorCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<MeteorCfg, RosterError> {
    Ok(MeteorCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

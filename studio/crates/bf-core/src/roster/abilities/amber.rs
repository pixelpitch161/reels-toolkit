//! Ability kind `amber`, SARRUSOPHONE's STUCK IN AMBER, its level 3 special: it slings a drop of amber that sets round the enemy, and its
//! arms being too short to push the block, it whacks it across the ring with its tail (a Studio kind; the
//! fighter's brain file, `bf_sim::brain::sarrus`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `amber`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `amber` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AmberCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<AmberCfg, RosterError> {
    Ok(AmberCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

//! Ability kind `hatchling`, SARRUSOPHONE's BABY TEETH, its level 2 special: it lays an egg, a baby T. rex hatches, sprints at the enemy
//! and hangs on its rim by its teeth, and then parent and baby pull the enemy from both sides (a Studio kind; the
//! fighter's brain file, `bf_sim::brain::sarrus`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `hatchling`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `hatchling` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HatchlingCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<HatchlingCfg, RosterError> {
    Ok(HatchlingCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

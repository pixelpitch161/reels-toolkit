//! Ability kind `last_grain`, BASS OBOE's THE LAST GRAIN, its low-HP special: the ring turns into an hourglass with the enemy stuck in its neck, and
//! one last grain of sand brings the whole thing down on it (a Studio kind; the
//! fighter's brain file, `bf_sim::brain::boboe`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `last_grain`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `last_grain` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LastGrainCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<LastGrainCfg, RosterError> {
    Ok(LastGrainCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

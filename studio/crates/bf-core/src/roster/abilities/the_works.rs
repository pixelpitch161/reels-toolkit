//! Ability kind `the_works`, BASS OBOE's THE WORKS, its level 2 special: the floor opens on the clock's own gears, and the enemy is fed between
//! two wheels a tooth at a time until they jam and one last heave pops it out the other side (a Studio kind; the
//! fighter's brain file, `bf_sim::brain::boboe`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `the_works`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `the_works` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TheWorksCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<TheWorksCfg, RosterError> {
    Ok(TheWorksCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

//! Ability kind `up_and_away`, BASS FLUTE's UP AND AWAY: a gust takes the open umbrella with the enemy hooked under it,
//! bangs it into a corner post, carries both out of the picture and back in over the other side, and turns the canopy
//! inside out above the ring (a Studio kind; the fighter's brain file, `bf_sim::brain::bflute`, runs it and holds its
//! numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `up_and_away`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `up_and_away` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpAndAwayCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<UpAndAwayCfg, RosterError> {
    Ok(UpAndAwayCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

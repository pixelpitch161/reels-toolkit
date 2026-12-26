//! Ability kind `happy_returns`, BASS OBOE's HAPPY RETURNS, its level 3 special: a birthday cake heaves up under the enemy with a candle for every ten
//! years of its age; one breath puts them out, and they all relight at once and blow the enemy into the ropes (a Studio kind; the
//! fighter's brain file, `bf_sim::brain::boboe`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `happy_returns`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `happy_returns` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HappyReturnsCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<HappyReturnsCfg, RosterError> {
    Ok(HappyReturnsCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

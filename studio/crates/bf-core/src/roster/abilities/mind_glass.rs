//! Ability kind `mind_glass`, CIMBASSO's MIND THE GLASS: two workmen carry a big pane of glass into the
//! ring behind the enemy, and it charges the enemy through it; then a bigger one, then a tiny one (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::cimbasso`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `mind_glass`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `mind_glass` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MindGlassCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<MindGlassCfg, RosterError> {
    Ok(MindGlassCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

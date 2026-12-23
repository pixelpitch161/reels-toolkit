//! Ability kind `chair_reaction`, ALTO CLARINET's CHAIR REACTION: nine folding chairs, each bigger than the last, open in
//! a row round the ring and topple like dominoes until the biggest falls on the enemy (a Studio kind; the fighter's
//! brain file, `bf_sim::brain::alto_clarinet`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `chair_reaction`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `chair_reaction` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChairReactionCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<ChairReactionCfg, RosterError> {
    Ok(ChairReactionCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

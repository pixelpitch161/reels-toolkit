//! Ability kind `first_chair`, ALTO CLARINET's FIRST CHAIR: a folding chair as big as the ring lands under the enemy and
//! snaps shut on it, the music stops, the clarinet plays its solo on top, and the chair springs open and throws the
//! enemy at the phone's glass (a Studio kind; the fighter's brain file, `bf_sim::brain::alto_clarinet`, runs it and
//! holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `first_chair`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `first_chair` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirstChairCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<FirstChairCfg, RosterError> {
    Ok(FirstChairCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

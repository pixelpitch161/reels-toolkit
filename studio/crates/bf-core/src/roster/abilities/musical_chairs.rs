//! Ability kind `musical_chairs`, ALTO CLARINET's MUSICAL CHAIRS: the floor turns into a school gym's, both fighters run
//! round two chairs, one goes, ALTO! stops the music and the nearer one gets the last chair, or thinks so (a Studio
//! kind; the fighter's brain file, `bf_sim::brain::alto_clarinet`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `musical_chairs`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `musical_chairs` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MusicalChairsCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<MusicalChairsCfg, RosterError> {
    Ok(MusicalChairsCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

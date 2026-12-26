//! Ability kind `private_cloud`, BASS FLUTE's JUST YOU: it breathes a little raincloud out of its lip plate, which
//! follows the enemy and rains on nobody else; then it lends the enemy its umbrella, takes it back, and the cloud
//! wrings itself out in one drop as big as a ball (a Studio kind; the fighter's brain file, `bf_sim::brain::bflute`,
//! runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `private_cloud`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `private_cloud` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrivateCloudCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<PrivateCloudCfg, RosterError> {
    Ok(PrivateCloudCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

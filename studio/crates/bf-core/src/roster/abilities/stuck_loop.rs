//! Ability kind `stuck_loop`, BASS RECORDER's STUCK ON REPEAT: two reels rise beside the enemy, a loop of tape
//! snaps taut round them, and one hit of the enemy's own double plays over and over, the same every time, until the
//! belt snaps and every knock it stored goes off at once (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::recorder`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `stuck_loop`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `stuck_loop` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StuckLoopCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<StuckLoopCfg, RosterError> {
    Ok(StuckLoopCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

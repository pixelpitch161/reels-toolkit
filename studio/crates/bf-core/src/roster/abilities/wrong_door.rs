//! Ability kind `wrong_door`, CIMBASSO's WRONG DOOR: five doors clack up along the far ropes, the enemy is
//! knocked in through one, shot out of another and batted into the next; the last door falls on it (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::cimbasso`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `wrong_door`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `wrong_door` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WrongDoorCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<WrongDoorCfg, RosterError> {
    Ok(WrongDoorCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

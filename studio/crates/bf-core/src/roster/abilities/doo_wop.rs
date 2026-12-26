//! Ability kind `doo_wop`, VOICE's DOO-WOP: three backing singers slide in behind it and fire DOO and WOP at the
//! enemy like bullets, two to a beat, then SH-BOOM! all together (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::voice`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `doo_wop`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `doo_wop` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DooWopCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<DooWopCfg, RosterError> {
    Ok(DooWopCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

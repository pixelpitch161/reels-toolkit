//! Ability kind `sweet_dreams`, VIBRAPHONE's SWEET DREAMS: the enemy dreams that it is the mallet, and plays two bits' worth of a
//! tune with its head (a Studio kind; the fighter's brain file,
//! `bf_sim::brain::vibraphone`, runs it and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `sweet_dreams`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `sweet_dreams` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SweetDreamsCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<SweetDreamsCfg, RosterError> {
    Ok(SweetDreamsCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

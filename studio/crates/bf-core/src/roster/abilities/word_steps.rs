//! Ability kind `word_steps`, VOICE's WORD STEPS: it sings up the scale, and each note drops a karaoke word block
//! in front of the enemy, one higher than the last, so the enemy is pushed up a stair of words; on the high DO! the
//! blocks burst into letters and it falls (a Studio kind; the fighter's brain file, `bf_sim::brain::voice`, runs it
//! and holds its numbers).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `word_steps`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind: none (they are the brain file's).
pub const REQUIRED: &[&[&str]] = &[];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars"];

/// What an ability of kind `word_steps` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WordStepsCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<WordStepsCfg, RosterError> {
    Ok(WordStepsCfg {})
}

/// Nothing to check: the entry holds no numbers of its own.
pub(crate) fn check(_e: &Entry, _prefix: &str, _ab: &AbilityCfg) -> Result<(), RosterError> {
    Ok(())
}

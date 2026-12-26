//! Ability kind `neither`, ENGLISH HORN's NEITHER ENGLISH NOR A HORN: after `wind_beats` a stamp hits the enemy wherever it is for `dmg_stamp` (NOT ENGLISH), and `gap_beats` later another (NOT A HORN); then a mark follows the enemy for `aim_beats`, holds for `drop_beats`, and a giant pear bell drops on it: an enemy within `drop_r` ball radii takes `dmg` and a knock of `knock` away from the mark (a Studio kind; the engine's `bf_sim::kinds::tuonela` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `neither`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["wind_beats"],
    &["gap_beats"],
    &["dmg_stamp"],
    &["aim_beats"],
    &["drop_beats"],
    &["drop_r"],
    &["dmg"],
    &["knock"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "wind_beats",
    "gap_beats",
    "dmg_stamp",
    "aim_beats",
    "drop_beats",
    "drop_r",
    "dmg",
    "knock",
];

/// What an ability of kind `neither` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NeitherCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<NeitherCfg, RosterError> {
    Ok(NeitherCfg {})
}

/// Its numbers must be finite and not negative.
pub(crate) fn check(e: &Entry, prefix: &str, ab: &AbilityCfg) -> Result<(), RosterError> {
    for key in ALLOWED.iter().skip(3) {
        if let Some(x) = ab.get(key)
            && !(x.is_finite() && x >= 0.0)
        {
            return Err(e.err(&format!("{prefix}.{key}"), "must be a finite number, not negative"));
        }
    }
    Ok(())
}

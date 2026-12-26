//! Ability kind `not_a_euphonium`, BARITONE HORN's NOT A EUPHONIUM: after `wind_beats` beats a rope of ribbons runs from its bell to the enemy wherever it is and taps it for `dmg_tap` every `gap16` sixteenths, once for every hit the baritone has taken this fight (at least `n_min`, at most `n_max`); one beat after the last tap a final note hits for `dmg` and a knock of `knock` away from the baritone (a Studio kind; the engine's `bf_sim::kinds::triad` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `not_a_euphonium`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["wind_beats"],
    &["gap16"],
    &["n_min"],
    &["n_max"],
    &["dmg_tap"],
    &["dmg"],
    &["knock"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "wind_beats",
    "gap16",
    "n_min",
    "n_max",
    "dmg_tap",
    "dmg",
    "knock",
];

/// What an ability of kind `not_a_euphonium` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NotAEuphoniumCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<NotAEuphoniumCfg, RosterError> {
    Ok(NotAEuphoniumCfg {})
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

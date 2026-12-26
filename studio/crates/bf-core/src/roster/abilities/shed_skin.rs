//! Ability kind `shed_skin`, OPHICLEIDE's SHED SKIN: the body is left where it lies as a husk for `beats` beats while a new one grows; the husk's keys clap once as it is shed and then on every beat, and an enemy touching it then takes `dmg` and a knock of `knock`. A ball without a serpent's body sheds one `len` ball radii long (4 when left out) (a Studio kind; the engine's `bf_sim::kinds::serpent` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `shed_skin`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[&["beats"], &["dmg"], &["knock"]];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &["name", "kind", "every_bars", "beats", "dmg", "knock", "len"];

/// What an ability of kind `shed_skin` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShedSkinCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<ShedSkinCfg, RosterError> {
    Ok(ShedSkinCfg {})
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

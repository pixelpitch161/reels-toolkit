//! Ability kind `tilt`, BASS SAX's TILT: the ball plants itself for `tele_beats` beats and cannot be knocked until the move ends; every pad it has, and new ones up to `pads` (radius `pad_r` ball radii), hop into a lane from `lane0` ball radii in front of the enemy to `lane_end` short of the corner farthest from it, stepped `zig` ball radii to alternate sides; then for `dur_beats` beats the enemy's heading is bent downhill by `slide` radians a second and each pad pops it once (`dmg` x (1 + `chain_k` x (n - 1)), n up to `tilt_chain_max`, a knock of `kick`, pops within `chain_t` seconds chain); at the downhill ropes or the end it is slammed for `slam_dmg` and stunned `stun_beats` beats (a Studio kind; the engine's `bf_sim::kinds::bumpers` runs it).

use serde_json::Value as Json;

use crate::roster::{AbilityCfg, Entry, RosterError};

/// Whether the engine runs ability kind `tilt`.
pub const PORTED: bool = true;

/// The numbers the engine reads for this kind.
pub const REQUIRED: &[&[&str]] = &[
    &["tele_beats"],
    &["dur_beats"],
    &["lane0"],
    &["lane_end"],
    &["zig"],
    &["slide"],
    &["pads"],
    &["pad_r"],
    &["dmg"],
    &["kick"],
    &["chain_k"],
    &["chain_t"],
    &["tilt_chain_max"],
    &["slam_dmg"],
    &["stun_beats"],
];

/// Every key an ability of this kind may hold.
pub const ALLOWED: &[&str] = &[
    "name",
    "kind",
    "every_bars",
    "tele_beats",
    "dur_beats",
    "lane0",
    "lane_end",
    "zig",
    "slide",
    "pads",
    "pad_r",
    "dmg",
    "kick",
    "chain_k",
    "chain_t",
    "tilt_chain_max",
    "slam_dmg",
    "stun_beats",
];

/// What an ability of kind `tilt` holds besides its numbers: nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiltCfg {}

/// Reads what is not a number from an ability entry of this kind.
pub(crate) fn parse(_e: &Entry, _prefix: &str, _ab: &Json) -> Result<TiltCfg, RosterError> {
    Ok(TiltCfg {})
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

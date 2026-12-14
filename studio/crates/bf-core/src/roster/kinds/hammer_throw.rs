//! Weapon kind `hammer_throw`, BASS TRUMPET's HAMMER THROW (a sword on a chain, spun up by its motif and thrown at
//! the enemy): its roster settings. A Studio kind (the Python kit never had it). The fighter is a rework fighter from
//! the start: everything it does, and every number of it, is in its brain file, `bf_sim::brain::btrumpet`, so this
//! entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `hammer_throw`.
pub const PORTED: bool = true;

/// Weapon kind `hammer_throw`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HammerThrowCfg {
    /// The picture's style (default `hammer_throw`).
    pub style: String,
    /// The weapon's name (default `HAMMER THROW`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `hammer_throw` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<HammerThrowCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a hammer_throw weapon", &KEYS)?;
    let cfg = HammerThrowCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "hammer_throw".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "HAMMER THROW".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &HammerThrowCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &HammerThrowCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &HammerThrowCfg) -> Option<f64> {
    None
}

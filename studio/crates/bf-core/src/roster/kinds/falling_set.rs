//! Weapon kind `falling_set`, CIMBASSO's HOUSE DOWN (every bar a painted house front flips up out of the floor, and its
//! note knocks it down on the enemy; whoever stands where the open window lands is spared): its roster settings. A Studio
//! kind (the Python kit never had it). The fighter is a rework fighter from the start: everything it does, and every
//! number of it, is in its brain file, `bf_sim::brain::cimbasso`, so this entry holds only the weapon's name and the
//! picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `falling_set`.
pub const PORTED: bool = true;

/// Weapon kind `falling_set`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FallingSetCfg {
    /// The picture's style (default `falling_set`).
    pub style: String,
    /// The weapon's name (default `HOUSE DOWN`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `falling_set` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<FallingSetCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a falling_set weapon", &KEYS)?;
    let cfg = FallingSetCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "falling_set".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "HOUSE DOWN".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &FallingSetCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &FallingSetCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &FallingSetCfg) -> Option<f64> {
    None
}

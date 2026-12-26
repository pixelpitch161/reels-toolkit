//! Weapon kind `ricochet`, GLOCKENSPIEL's RICOCHET (its ball is a mallet head that bounces off steel bars, mirror-true and in
//! time, into the enemy): its roster settings. A Studio kind (the Python kit never had it). The fighter is a rework fighter
//! from the start: everything it does, and every number of it, is in its brain file, `bf_sim::brain::glockenspiel`, so this
//! entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `ricochet`.
pub const PORTED: bool = true;

/// Weapon kind `ricochet`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RicochetCfg {
    /// The picture's style (default `ricochet`).
    pub style: String,
    /// The weapon's name (default `RICOCHET`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `ricochet` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<RicochetCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a ricochet weapon", &KEYS)?;
    let cfg = RicochetCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "ricochet".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "RICOCHET".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &RicochetCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &RicochetCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &RicochetCfg) -> Option<f64> {
    None
}

//! Weapon kind `rings`, SOPRILLO SAX's RUN RINGS: its roster settings. A Studio kind (the Python kit
//! never had it). The fighter is a rework fighter from the start: everything it does, and every number of it, is in
//! its brain file, `bf_sim::brain::soprillo`, so this entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `rings`.
pub const PORTED: bool = true;

/// Weapon kind `rings`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RingsCfg {
    /// The picture's style (default `rings`).
    pub style: String,
    /// The weapon's name (default `RUN RINGS`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `rings` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<RingsCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a rings weapon", &KEYS)?;
    let cfg = RingsCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "rings".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "RUN RINGS".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &RingsCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &RingsCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its laps start on the brain's beats.
pub(crate) fn main16(_w: &RingsCfg) -> Option<f64> {
    None
}

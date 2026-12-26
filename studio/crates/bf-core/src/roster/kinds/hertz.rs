//! Weapon kind `hertz`, SUB-CONTRABASS SAX's 26 HERTZ and TIMBER: its roster settings. A Studio kind (the Python kit
//! never had it). The fighter is a rework fighter from the start: everything it does, and every number of it, is in
//! its brain file, `bf_sim::brain::subsax`, so this entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `hertz`.
pub const PORTED: bool = true;

/// Weapon kind `hertz`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HertzCfg {
    /// The picture's style (default `hertz`).
    pub style: String,
    /// The weapon's name (default `26 HERTZ`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `hertz` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<HertzCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a hertz weapon", &KEYS)?;
    let cfg = HertzCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "hertz".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "26 HERTZ".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &HertzCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &HertzCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its volleys start on the brain's beats.
pub(crate) fn main16(_w: &HertzCfg) -> Option<f64> {
    None
}

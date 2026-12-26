//! Weapon kind `trex`, SARRUSOPHONE's STOMP STOMP CHOMP (a T. rex skeleton with the ball in its ribs: two steps on
//! the beat, a bite, and the swing of its tail). A Studio kind (the Python kit never had it). The fighter is a rework
//! fighter from the start: everything it does, and every number of it, is in its brain file, `bf_sim::brain::sarrus`,
//! so this entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `trex`.
pub const PORTED: bool = true;

/// Weapon kind `trex`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrexCfg {
    /// The picture's style (default `trex`).
    pub style: String,
    /// The weapon's name (default `STOMP STOMP CHOMP`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `trex` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<TrexCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a trex weapon", &KEYS)?;
    let cfg = TrexCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "trex".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "STOMP STOMP CHOMP".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &TrexCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &TrexCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its steps and bites come on the brain's beats.
pub(crate) fn main16(_w: &TrexCfg) -> Option<f64> {
    None
}

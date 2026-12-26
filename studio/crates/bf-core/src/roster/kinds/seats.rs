//! Weapon kind `seats`, ALTO CLARINET's TAKE A SEAT (it hits the enemy with a chair, sits it down in it, and the chair
//! throws it out; every hit gets it a better seat, from a folding chair to a sofa): its roster settings. A Studio kind
//! (the Python kit never had it). The fighter is a rework fighter from the start: everything it does, and every number
//! of it, is in its brain file, `bf_sim::brain::alto_clarinet`, so this entry holds only the weapon's name and the
//! picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `seats`.
pub const PORTED: bool = true;

/// Weapon kind `seats`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeatsCfg {
    /// The picture's style (default `seats`).
    pub style: String,
    /// The weapon's name (default `TAKE A SEAT`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `seats` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<SeatsCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a seats weapon", &KEYS)?;
    let cfg = SeatsCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "seats".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "TAKE A SEAT".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &SeatsCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &SeatsCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &SeatsCfg) -> Option<f64> {
    None
}

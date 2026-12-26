//! Weapon kind `closing_time`, BASS OBOE's CLOSING TIME (the instrument comes apart into the two hands of a clock, which
//! snap shut round the enemy on the beat): its roster settings. A Studio kind (the Python kit never had it). The
//! fighter is a rework fighter from the start: everything it does, and every number of it, is in its brain file,
//! `bf_sim::brain::boboe`, so this entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `closing_time`.
pub const PORTED: bool = true;

/// Weapon kind `closing_time`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClosingTimeCfg {
    /// The picture's style (default `closing_time`).
    pub style: String,
    /// The weapon's name (default `CLOSING TIME`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `closing_time` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<ClosingTimeCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a closing_time weapon", &KEYS)?;
    let cfg = ClosingTimeCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "closing_time".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "CLOSING TIME".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &ClosingTimeCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &ClosingTimeCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &ClosingTimeCfg) -> Option<f64> {
    None
}

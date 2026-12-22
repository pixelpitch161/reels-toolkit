//! Weapon kind `playback`, BASS RECORDER's PLAYBACK (it tapes the enemy's own path and plays it back at it: a double
//! of the enemy, wound out of tape, runs the path and rams it from behind): its roster settings. A Studio kind (the
//! Python kit never had it). The fighter is a rework fighter from the start: everything it does, and every number of
//! it, is in its brain file, `bf_sim::brain::recorder`, so this entry holds only the weapon's name and the picture's
//! style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `playback`.
pub const PORTED: bool = true;

/// Weapon kind `playback`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaybackCfg {
    /// The picture's style (default `playback`).
    pub style: String,
    /// The weapon's name (default `PLAYBACK`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `playback` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<PlaybackCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a playback weapon", &KEYS)?;
    let cfg = PlaybackCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "playback".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "PLAYBACK".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &PlaybackCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &PlaybackCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &PlaybackCfg) -> Option<f64> {
    None
}

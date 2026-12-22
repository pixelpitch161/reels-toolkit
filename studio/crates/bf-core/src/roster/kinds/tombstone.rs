//! Weapon kind `tombstone`, BASS TROMBONE's TOMBSTONES (the enemy's own grave slides over the floor after it, locks, and a
//! row of gravestones falls like dominoes, the last and biggest one on the enemy): its roster settings. A Studio kind
//! (the Python kit never had it). The fighter is a rework fighter from the start: everything it does, and every number of
//! it, is in its brain file, `bf_sim::brain::btrombone`, so this entry holds only the weapon's name and the picture's
//! style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `tombstone`.
pub const PORTED: bool = true;

/// Weapon kind `tombstone`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TombstoneCfg {
    /// The picture's style (default `tombstone`).
    pub style: String,
    /// The weapon's name (default `TOMBSTONES`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `tombstone` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<TombstoneCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a tombstone weapon", &KEYS)?;
    let cfg = TombstoneCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "tombstone".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "TOMBSTONES".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &TombstoneCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &TombstoneCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &TombstoneCfg) -> Option<f64> {
    None
}

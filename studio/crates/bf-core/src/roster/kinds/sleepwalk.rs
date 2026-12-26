//! Weapon kind `sleepwalk`, VIBRAPHONE's SLEEPWALK (a road of bars under the enemy, a nightcap on its head, and it walks
//! up the road in its sleep to where the mallet waits): its roster settings. A Studio kind (the Python kit never had
//! it). The fighter is a rework fighter from the start: everything it does, and every number of it, is in its brain
//! file, `bf_sim::brain::vibraphone`, so this entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `sleepwalk`.
pub const PORTED: bool = true;

/// Weapon kind `sleepwalk`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SleepwalkCfg {
    /// The picture's style (default `sleepwalk`).
    pub style: String,
    /// The weapon's name (default `SLEEPWALK`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `sleepwalk` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<SleepwalkCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a sleepwalk weapon", &KEYS)?;
    let cfg = SleepwalkCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "sleepwalk".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "SLEEPWALK".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &SleepwalkCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &SleepwalkCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come with the brain's roads, steps and swings.
pub(crate) fn main16(_w: &SleepwalkCfg) -> Option<f64> {
    None
}

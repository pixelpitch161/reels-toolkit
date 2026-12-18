//! Weapon kind `karaoke`, VOICE's KARAOKE (it lays a line of lyrics on the floor toward the enemy and hops along
//! it, singing each word it lands on; lit words burn whoever touches them): its roster settings. A Studio kind (the
//! Python kit never had it). The fighter is a rework fighter from the start: everything it does, and every number of
//! it, is in its brain file, `bf_sim::brain::voice`, so this entry holds only the weapon's name and the picture's
//! style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `karaoke`.
pub const PORTED: bool = true;

/// Weapon kind `karaoke`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KaraokeCfg {
    /// The picture's style (default `karaoke`).
    pub style: String,
    /// The weapon's name (default `KARAOKE`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `karaoke` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<KaraokeCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a karaoke weapon", &KEYS)?;
    let cfg = KaraokeCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "karaoke".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "KARAOKE".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &KaraokeCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &KaraokeCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &KaraokeCfg) -> Option<f64> {
    None
}

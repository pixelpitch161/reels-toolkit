//! Weapon kind `umbrella`, BASS FLUTE's HOOK AND POP (its J-shaped head joint shoots out like an umbrella's handle,
//! hooks the enemy and drags it in, and the canopy opens in its face on the bar's first beat): its roster settings. A
//! Studio kind (the Python kit never had it). The fighter is a rework fighter from the start: everything it does, and
//! every number of it, is in its brain file, `bf_sim::brain::bflute`, so this entry holds only the weapon's name and
//! the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `umbrella`.
pub const PORTED: bool = true;

/// Weapon kind `umbrella`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UmbrellaCfg {
    /// The picture's style (default `umbrella`).
    pub style: String,
    /// The weapon's name (default `HOOK AND POP`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads an `umbrella` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<UmbrellaCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "an umbrella weapon", &KEYS)?;
    let cfg = UmbrellaCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "umbrella".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "HOOK AND POP".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &UmbrellaCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &UmbrellaCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come on the brain's beats.
pub(crate) fn main16(_w: &UmbrellaCfg) -> Option<f64> {
    None
}

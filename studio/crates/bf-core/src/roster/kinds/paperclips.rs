//! Weapon kind `paperclips`, CONTRA-ALTO CLARINET's SEE ATTACHED (it flicks paperclips that hang on the enemy in a
//! chain, jumps on the chain's end and yanks the enemy over itself): its roster settings. A Studio kind (the Python kit
//! never had it). The fighter is a rework fighter from the start: everything it does, and every number of it, is in its
//! brain file, `bf_sim::brain::contralto`, so this entry holds only the weapon's name and the picture's style.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `paperclips`.
pub const PORTED: bool = true;

/// Weapon kind `paperclips`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaperclipsCfg {
    /// The picture's style (default `paperclips`).
    pub style: String,
    /// The weapon's name (default `SEE ATTACHED`).
    pub name: String,
}

const KEYS: [&str; 3] = ["kind", "style", "name"];

/// Reads a `paperclips` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<PaperclipsCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a paperclips weapon", &KEYS)?;
    let cfg = PaperclipsCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "paperclips".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "SEE ATTACHED".to_string(),
        },
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// Nothing the engine cannot run: the entry holds no numbers.
pub(crate) fn check(_e: &Entry, _w: &PaperclipsCfg) -> Result<(), RosterError> {
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &PaperclipsCfg) -> BallStart {
    BallStart::default()
}

/// The weapon has no 16th grid of its own: its notes come with the brain's flicks and yanks.
pub(crate) fn main16(_w: &PaperclipsCfg) -> Option<f64> {
    None
}

//! Weapon kind `serpent`, OPHICLEIDE's KEYED SERPENT: its roster settings. A Studio kind (the Python kit never had
//! it), so the engine's `bf_sim::kinds::serpent` is its source of truth.
//!
//! The ball is the head of a snake: a body `len` ball radii long follows the exact path the head took, starting
//! `neck` ball radii behind the ball's edge. Every `every16` sixteenths (haste shortens it) the keys along the body
//! clap shut for `bite16` sixteenths, and an enemy near the body in that window (a key snaps out on its lever up to
//! `reach` ball radii from the body, which is `body_r` ball radii either side of its line) is hit once for `dmg` and knocked `knock` away from it. A landed bite lengthens the body by `grow`
//! ball radii, from `len0` up to `len_max`. The head slithers: its heading swings `slither` degrees either side
//! over `slither_beats` beats. It hunts, too: it turns by up to `hunt` degrees a second toward where the enemy will be
//! in `lead` beats, so it crosses the enemy's path and lays its body across it.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `serpent`.
pub const PORTED: bool = true;

/// Weapon kind `serpent`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SerpentCfg {
    /// The picture's style (default `serpent`).
    pub style: String,
    /// The weapon's name (default `SERPENT`).
    pub name: String,
    /// Sixteenths between two claps.
    pub every16: f64,
    /// The body's length at the start, in ball radii.
    pub len0: f64,
    /// Ball radii of body added per landed bite.
    pub grow: f64,
    /// The body never gets longer than this, in ball radii.
    pub len_max: f64,
    /// The gap between the ball's edge and where the body starts, in ball radii (the head never bites).
    pub neck: f64,
    /// Half the body's width, in ball radii.
    pub body_r: f64,
    /// How far a key snaps out from the body on its lever to bite, in ball radii.
    pub reach: f64,
    /// Sixteenths the keys stay shut (the window a touch counts in).
    pub bite16: f64,
    /// Damage of a bite.
    pub dmg: f64,
    /// Knockback of a bite.
    pub knock: f64,
    /// Degrees the heading swings either side.
    pub slither: f64,
    /// Beats one swing left and right takes.
    pub slither_beats: f64,
    /// Degrees a second the head turns toward the point it hunts (0: it does not hunt).
    pub hunt: f64,
    /// Beats ahead of the enemy that point is, along the enemy's own heading.
    pub lead: f64,
}

const KEYS: [&str; 17] = [
    "kind",
    "style",
    "name",
    "every16",
    "len0",
    "grow",
    "len_max",
    "neck",
    "body_r",
    "reach",
    "bite16",
    "dmg",
    "knock",
    "slither",
    "slither_beats",
    "hunt",
    "lead",
];

/// Reads a `serpent` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<SerpentCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a serpent weapon", &KEYS)?;
    let cfg = SerpentCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "serpent".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "SERPENT".to_string(),
        },
        every16: e.f64(w, p, "every16")?,
        len0: e.f64(w, p, "len0")?,
        grow: e.f64(w, p, "grow")?,
        len_max: e.f64(w, p, "len_max")?,
        neck: e.f64(w, p, "neck")?,
        body_r: e.f64(w, p, "body_r")?,
        reach: e.f64(w, p, "reach")?,
        bite16: e.f64(w, p, "bite16")?,
        dmg: e.f64(w, p, "dmg")?,
        knock: e.f64(w, p, "knock")?,
        slither: e.f64(w, p, "slither")?,
        slither_beats: e.f64(w, p, "slither_beats")?,
        hunt: e.f64(w, p, "hunt")?,
        lead: e.f64(w, p, "lead")?,
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// What the engine cannot run: a clap grid below one sixteenth, a body with no length or longer than the ring can
/// hold, a swing wider than a quarter turn, numbers that are not finite or are negative.
pub(crate) fn check(e: &Entry, w: &SerpentCfg) -> Result<(), RosterError> {
    let p = "weapon";
    if !(w.every16.is_finite() && (1.0..=64.0).contains(&w.every16)) {
        return Err(e.err(&format!("{p}.every16"), "must be a number from 1 to 64"));
    }
    if !(w.len0.is_finite() && w.len0 > 0.0 && w.len_max >= w.len0 && w.len_max <= 24.0) {
        return Err(e.err(&format!("{p}.len0"), "must be above 0, with len_max from len0 to 24"));
    }
    if !(w.body_r.is_finite() && w.body_r > 0.0 && w.body_r <= 1.0) {
        return Err(e.err(&format!("{p}.body_r"), "must be above 0 and at most 1"));
    }
    if !(w.slither.is_finite() && (0.0..=90.0).contains(&w.slither)) {
        return Err(e.err(&format!("{p}.slither"), "must be a number from 0 to 90"));
    }
    if !(w.slither_beats.is_finite() && w.slither_beats > 0.0) {
        return Err(e.err(&format!("{p}.slither_beats"), "must be above 0"));
    }
    if !(w.hunt.is_finite() && (0.0..=720.0).contains(&w.hunt)) {
        return Err(e.err(
            &format!("{p}.hunt"),
            "must be a number of degrees a second from 0 to 720",
        ));
    }
    if !(w.lead.is_finite() && (0.0..=8.0).contains(&w.lead)) {
        return Err(e.err(&format!("{p}.lead"), "must be a number of beats from 0 to 8"));
    }
    for (key, x) in [
        ("grow", w.grow),
        ("neck", w.neck),
        ("reach", w.reach),
        ("bite16", w.bite16),
        ("dmg", w.dmg),
        ("knock", w.knock),
    ] {
        if !x.is_finite() || x < 0.0 {
            return Err(e.err(&format!("{p}.{key}"), "must be a finite number, not negative"));
        }
    }
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &SerpentCfg) -> BallStart {
    BallStart::default()
}

/// The weapon's own 16th grid before any haste.
pub(crate) fn main16(w: &SerpentCfg) -> Option<f64> {
    Some(crate::py::round_half_even(w.every16))
}

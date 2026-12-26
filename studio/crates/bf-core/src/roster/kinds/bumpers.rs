//! Weapon kind `bumpers`, BASS SAX's PAD BUMPERS: its roster settings. A Studio kind (the Python kit never had it),
//! so the engine's `bf_sim::kinds::bumpers` is its source of truth.
//!
//! Every `every` beats (haste shortens it) the bass sax tosses one key pad. It lands `air16` sixteenths later,
//! `ahead` ball radii in front of the enemy along its heading, at least `gap` ball radii from every other pad and
//! from both balls, and sits there as a round bumper of `r` ball radii. An enemy that touches it is popped: `dmg` and
//! a knock of `kick` away from the pad, bent up to `aim` degrees toward the nearest other pad; the pad then sleeps
//! `cool` seconds. A pop within `chain_t` seconds of the last one continues a chain, and pop number n of a chain does
//! `dmg` x (1 + `chain_k` x (n - 1)), n counted up to `chain_max`. The bass sax keeps `n0` pads at first; a chain of
//! `chain_min` pops or more lets it keep one more, up to `n_max`.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `bumpers`.
pub const PORTED: bool = true;

/// Weapon kind `bumpers`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BumpersCfg {
    /// The picture's style (default `bumpers`).
    pub style: String,
    /// The weapon's name (default `BUMPERS`).
    pub name: String,
    /// Beats between two tosses.
    pub every: f64,
    /// Sixteenths a tossed pad is in the air.
    pub air16: f64,
    /// Ball radii in front of the enemy a pad is aimed at.
    pub ahead: f64,
    /// Ball radii a new pad keeps from every other pad and from both balls.
    pub gap: f64,
    /// A pad's radius, in ball radii.
    pub r: f64,
    /// Damage of a chain's first pop.
    pub dmg: f64,
    /// Knockback of a pop.
    pub kick: f64,
    /// Degrees a pop's direction may bend toward the nearest other pad.
    pub aim: f64,
    /// Seconds a pad sleeps after a pop.
    pub cool: f64,
    /// Seconds after a pop within which the next one continues the chain.
    pub chain_t: f64,
    /// Damage added per further pop of a chain, as a share of `dmg`.
    pub chain_k: f64,
    /// The chain number the damage stops growing at.
    pub chain_max: f64,
    /// Pops a chain needs to add a kept pad.
    pub chain_min: f64,
    /// Pads kept at the start.
    pub n0: f64,
    /// Pads kept at most.
    pub n_max: f64,
}

const KEYS: [&str; 18] = [
    "kind",
    "style",
    "name",
    "every",
    "air16",
    "ahead",
    "gap",
    "r",
    "dmg",
    "kick",
    "aim",
    "cool",
    "chain_t",
    "chain_k",
    "chain_max",
    "chain_min",
    "n0",
    "n_max",
];

/// Reads a `bumpers` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<BumpersCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a bumpers weapon", &KEYS)?;
    let cfg = BumpersCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "bumpers".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "BUMPERS".to_string(),
        },
        every: e.f64(w, p, "every")?,
        air16: e.f64(w, p, "air16")?,
        ahead: e.f64(w, p, "ahead")?,
        gap: e.f64(w, p, "gap")?,
        r: e.f64(w, p, "r")?,
        dmg: e.f64(w, p, "dmg")?,
        kick: e.f64(w, p, "kick")?,
        aim: e.f64(w, p, "aim")?,
        cool: e.f64(w, p, "cool")?,
        chain_t: e.f64(w, p, "chain_t")?,
        chain_k: e.f64(w, p, "chain_k")?,
        chain_max: e.f64(w, p, "chain_max")?,
        chain_min: e.f64(w, p, "chain_min")?,
        n0: e.f64(w, p, "n0")?,
        n_max: e.f64(w, p, "n_max")?,
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// What the engine cannot run: a toss grid below a sixteenth, no pads or more than eight, a pad with no size, numbers
/// that are not finite or are negative.
pub(crate) fn check(e: &Entry, w: &BumpersCfg) -> Result<(), RosterError> {
    let p = "weapon";
    if !(w.every.is_finite() && (0.25..=16.0).contains(&w.every)) {
        return Err(e.err(&format!("{p}.every"), "must be a number from 0.25 to 16"));
    }
    if !(w.n0.is_finite() && w.n0 >= 1.0 && w.n_max >= w.n0 && w.n_max <= 8.0) {
        return Err(e.err(&format!("{p}.n0"), "must be at least 1, with n_max from n0 to 8"));
    }
    if !(w.r.is_finite() && w.r > 0.0 && w.r <= 2.0) {
        return Err(e.err(&format!("{p}.r"), "must be above 0 and at most 2"));
    }
    if !(w.chain_min.is_finite() && w.chain_min >= 1.0 && w.chain_max.is_finite() && w.chain_max >= 1.0) {
        return Err(e.err(&format!("{p}.chain_min"), "chain_min and chain_max must be at least 1"));
    }
    for (key, x) in [
        ("air16", w.air16),
        ("ahead", w.ahead),
        ("gap", w.gap),
        ("dmg", w.dmg),
        ("kick", w.kick),
        ("aim", w.aim),
        ("cool", w.cool),
        ("chain_t", w.chain_t),
        ("chain_k", w.chain_k),
    ] {
        if !x.is_finite() || x < 0.0 {
            return Err(e.err(&format!("{p}.{key}"), "must be a finite number, not negative"));
        }
    }
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &BumpersCfg) -> BallStart {
    BallStart::default()
}

/// The weapon's own 16th grid before any haste.
pub(crate) fn main16(w: &BumpersCfg) -> Option<f64> {
    Some(crate::py::round_half_even(4.0 * w.every))
}

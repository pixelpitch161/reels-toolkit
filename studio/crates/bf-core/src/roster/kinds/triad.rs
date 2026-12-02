//! Weapon kind `triad`, BARITONE HORN's TRIAD: its roster settings. A Studio kind (the Python kit never had it), so
//! the engine's `bf_sim::kinds::triad` is its source of truth.
//!
//! A chord takes one cycle of `cycle16` sixteenths (haste shortens it). On the cycle's first sixteenth the baritone
//! locks an aim point (the enemy's position led by `lead` of the way it will travel until the chord rings) and its
//! three valve caps pop off one every `gap16` sixteenths, each flying `fly16` sixteenths to a corner of a triangle
//! `size` ball radii round that point. At sixteenth `ring16` the chord rings: an enemy inside the triangle, or within
//! `pad` ball radii of its edge, takes `dmg` and a knock of `knock` away from the triangle's centre. `size` starts at
//! `size0` and grows by `grow` per chord that lands, up to `size_max`.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `triad`.
pub const PORTED: bool = true;

/// Weapon kind `triad`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TriadCfg {
    /// The picture's style (default `triad`).
    pub style: String,
    /// The weapon's name (default `TRIAD`).
    pub name: String,
    /// Sixteenths one chord takes from its first cap to the next chord's first cap.
    pub cycle16: f64,
    /// Sixteenths between two caps popping off.
    pub gap16: f64,
    /// Sixteenths a cap flies to its corner.
    pub fly16: f64,
    /// The sixteenth of the cycle the chord rings on.
    pub ring16: f64,
    /// How far the aim leads the enemy: the share of its travel until the chord rings.
    pub lead: f64,
    /// The triangle's size at the start: its corners' distance from its centre, in ball radii.
    pub size0: f64,
    /// Size added per chord that lands.
    pub grow: f64,
    /// The triangle never grows beyond this.
    pub size_max: f64,
    /// An enemy within this many ball radii outside the triangle's edge is still caught.
    pub pad: f64,
    /// Damage of a chord.
    pub dmg: f64,
    /// Knockback of a chord.
    pub knock: f64,
}

const KEYS: [&str; 14] = [
    "kind", "style", "name", "cycle16", "gap16", "fly16", "ring16", "lead", "size0", "grow", "size_max", "pad", "dmg",
    "knock",
];

/// Reads a `triad` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<TriadCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a triad weapon", &KEYS)?;
    let cfg = TriadCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "triad".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "TRIAD".to_string(),
        },
        cycle16: e.f64(w, p, "cycle16")?,
        gap16: e.f64(w, p, "gap16")?,
        fly16: e.f64(w, p, "fly16")?,
        ring16: e.f64(w, p, "ring16")?,
        lead: e.f64(w, p, "lead")?,
        size0: e.f64(w, p, "size0")?,
        grow: e.f64(w, p, "grow")?,
        size_max: e.f64(w, p, "size_max")?,
        pad: e.f64(w, p, "pad")?,
        dmg: e.f64(w, p, "dmg")?,
        knock: e.f64(w, p, "knock")?,
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// What the engine cannot run: a cycle off the sixteenth grid's range, a chord that rings before its third cap has
/// landed or after its cycle has ended, a triangle with no size, numbers that are not finite or are negative.
pub(crate) fn check(e: &Entry, w: &TriadCfg) -> Result<(), RosterError> {
    let p = "weapon";
    if !(w.cycle16.is_finite() && (4.0..=64.0).contains(&w.cycle16)) {
        return Err(e.err(&format!("{p}.cycle16"), "must be a number from 4 to 64"));
    }
    for (key, x) in [
        ("gap16", w.gap16),
        ("fly16", w.fly16),
        ("ring16", w.ring16),
        ("lead", w.lead),
        ("size0", w.size0),
        ("grow", w.grow),
        ("size_max", w.size_max),
        ("pad", w.pad),
        ("dmg", w.dmg),
        ("knock", w.knock),
    ] {
        if !x.is_finite() || x < 0.0 {
            return Err(e.err(&format!("{p}.{key}"), "must be a finite number, not negative"));
        }
    }
    if !(w.fly16 > 0.0 && 2.0 * w.gap16 + w.fly16 <= w.ring16 && w.ring16 < w.cycle16) {
        return Err(e.err(
            &format!("{p}.ring16"),
            "the chord must ring after the third cap has landed (2 gap16 + fly16) and before the cycle ends",
        ));
    }
    if !(w.size0 > 0.0 && w.size_max >= w.size0) {
        return Err(e.err(&format!("{p}.size0"), "must be above 0, with size_max at least size0"));
    }
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &TriadCfg) -> BallStart {
    BallStart::default()
}

/// The weapon's own 16th grid before any haste.
pub(crate) fn main16(w: &TriadCfg) -> Option<f64> {
    Some(crate::py::round_half_even(w.cycle16))
}

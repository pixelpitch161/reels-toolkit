//! Weapon kind `tuonela`, ENGLISH HORN's THE SWAN: its roster settings. A Studio kind (the Python kit never had it),
//! so the engine's `bf_sim::kinds::tuonela` is its source of truth.
//!
//! A glide takes one cycle of `cycle16` sixteenths (haste shortens it). On the cycle's first sixteenth black water runs
//! out along a gentle curve from the fighter toward an aim point (the enemy's position led by `lead` of the way it will
//! travel until the swan strikes), no further than `reach` ball radii, over `run16` sixteenths; the swan glides down it
//! and strikes at sixteenth `strike16`: an enemy within `neck` ball radii of its head takes `dmg` and a knock of `knock`.
//! While the enemy stands in the water (within `wide` ball radii of the curve) it moves at `slow` of its speed. `reach`
//! starts at `reach0` and grows by `grow` per strike that lands, up to `reach_max`.

use serde_json::Value as Json;

use crate::roster::{BallStart, Entry, RosterError};

/// Whether the engine runs weapon kind `tuonela`.
pub const PORTED: bool = true;

/// Weapon kind `tuonela`'s typed settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TuonelaCfg {
    /// The picture's style (default `tuonela`).
    pub style: String,
    /// The weapon's name (default `THE SWAN`).
    pub name: String,
    /// Sixteenths one glide takes, from the water running out to the next glide.
    pub cycle16: f64,
    /// Sixteenths the water takes to run out to its end.
    pub run16: f64,
    /// The sixteenth of the cycle the swan strikes on.
    pub strike16: f64,
    /// How far the aim leads the enemy: the share of its travel until the strike.
    pub lead: f64,
    /// How far the swan can glide at the start, in ball radii.
    pub reach0: f64,
    /// Reach added per strike that lands.
    pub grow: f64,
    /// The reach never grows beyond this.
    pub reach_max: f64,
    /// An enemy within this many ball radii of the swan's head is struck.
    pub neck: f64,
    /// The water's half width, in ball radii.
    pub wide: f64,
    /// An enemy in the water moves at this share of its speed.
    pub slow: f64,
    /// Damage of a strike.
    pub dmg: f64,
    /// Knockback of a strike.
    pub knock: f64,
}

const KEYS: [&str; 15] = [
    "kind",
    "style",
    "name",
    "cycle16",
    "run16",
    "strike16",
    "lead",
    "reach0",
    "grow",
    "reach_max",
    "neck",
    "wide",
    "slow",
    "dmg",
    "knock",
];

/// Reads a `tuonela` weapon entry.
pub(crate) fn parse(e: &Entry, w: &Json) -> Result<TuonelaCfg, RosterError> {
    let p = "weapon";
    e.only(w, p, "a tuonela weapon", &KEYS)?;
    let cfg = TuonelaCfg {
        style: match w.get("style") {
            Some(_) => e.string(w, p, "style")?,
            None => "tuonela".to_string(),
        },
        name: match w.get("name") {
            Some(_) => e.string(w, p, "name")?,
            None => "THE SWAN".to_string(),
        },
        cycle16: e.f64(w, p, "cycle16")?,
        run16: e.f64(w, p, "run16")?,
        strike16: e.f64(w, p, "strike16")?,
        lead: e.f64(w, p, "lead")?,
        reach0: e.f64(w, p, "reach0")?,
        grow: e.f64(w, p, "grow")?,
        reach_max: e.f64(w, p, "reach_max")?,
        neck: e.f64(w, p, "neck")?,
        wide: e.f64(w, p, "wide")?,
        slow: e.f64(w, p, "slow")?,
        dmg: e.f64(w, p, "dmg")?,
        knock: e.f64(w, p, "knock")?,
    };
    check(e, &cfg)?;
    Ok(cfg)
}

/// What the engine cannot run: a cycle off the sixteenth grid's range, a swan that strikes before its water has run
/// out or after its cycle has ended, no reach, a slow outside 0 to 1, numbers that are not finite or are negative.
pub(crate) fn check(e: &Entry, w: &TuonelaCfg) -> Result<(), RosterError> {
    let p = "weapon";
    if !(w.cycle16.is_finite() && (4.0..=64.0).contains(&w.cycle16)) {
        return Err(e.err(&format!("{p}.cycle16"), "must be a number from 4 to 64"));
    }
    for (key, x) in [
        ("run16", w.run16),
        ("strike16", w.strike16),
        ("lead", w.lead),
        ("reach0", w.reach0),
        ("grow", w.grow),
        ("reach_max", w.reach_max),
        ("neck", w.neck),
        ("wide", w.wide),
        ("slow", w.slow),
        ("dmg", w.dmg),
        ("knock", w.knock),
    ] {
        if !x.is_finite() || x < 0.0 {
            return Err(e.err(&format!("{p}.{key}"), "must be a finite number, not negative"));
        }
    }
    if !(w.run16 > 0.0 && w.run16 <= w.strike16 && w.strike16 < w.cycle16) {
        return Err(e.err(
            &format!("{p}.strike16"),
            "the swan must strike after its water has run out (run16) and before the cycle ends",
        ));
    }
    if !(w.reach0 > 0.0 && w.reach_max >= w.reach0) {
        return Err(e.err(
            &format!("{p}.reach0"),
            "must be above 0, with reach_max at least reach0",
        ));
    }
    if w.slow > 1.0 {
        return Err(e.err(&format!("{p}.slow"), "must be from 0 to 1"));
    }
    Ok(())
}

/// What `Ball::new` reads from this weapon: nothing of its own.
pub fn ball_start(_w: &TuonelaCfg) -> BallStart {
    BallStart::default()
}

/// The weapon's own 16th grid before any haste.
pub(crate) fn main16(w: &TuonelaCfg) -> Option<f64> {
    Some(crate::py::round_half_even(w.cycle16))
}

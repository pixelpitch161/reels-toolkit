//! PIANO's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Piano roll (steps, plain hit).
//! - LV2, SUSTAIN (trap): the pedal holds: notes hang over a ball and fall next turn.
//! - LV3, GLISSANDO (fan): fifteen notes sweep in an arc.
//! - LOW, 88 KEYS (wave): all 88 keys fly across the enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

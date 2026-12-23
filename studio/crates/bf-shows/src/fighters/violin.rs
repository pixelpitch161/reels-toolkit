//! VIOLIN's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Bow blade (curve, plain hit): the bow arc.
//! - LV2, PIZZICATO (fan): five plucked notes in a fan.
//! - LV3, TREMOLO (3 shots): three quick bow strokes.
//! - LOW, SCREECH (wave): a screech across the enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

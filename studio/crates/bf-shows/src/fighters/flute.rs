//! FLUTE's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Crystal cobra (homing, plain hit).
//! - LV2, FLUTTER TONGUE (2 shots): two cobras strike, on the one and on two.
//! - LV3, SNAKE DANCE (swarm): the cobras leave the basket and chase two balls.
//! - LOW, PICCOLO (wave): a piercing note cracks across the enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

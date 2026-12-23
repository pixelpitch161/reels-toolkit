//! UKULELE's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Surf's up (wave, area (small)): a splash.
//! - LV2, CHUNK (big ring): a splash ring where it lands.
//! - LV3, SPEED STRUM (2 shots): two waves, on the one and on two.
//! - LOW, UKE-NADO (wave): a waterspout winds across the enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

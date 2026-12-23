//! DRUMS's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Drumhead rings (straight, area): rings out.
//! - LV2, DRUM ROLL (3 shots): a roll: three rings, one a beat.
//! - LV3, CRASH CYMBAL (shield): a cymbal held up as a shield.
//! - LOW, DOUBLE KICK (crash): a marked spot, then two kicks crash down.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

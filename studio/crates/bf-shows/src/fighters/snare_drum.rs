//! SNARE DRUM's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Paradiddle (straight, plain hit): four quick sticks.
//! - LV2, FLAM (2 shots): two sticks a hair apart.
//! - LV3, RIMSHOT (freeze): a big crack: the ball skips its next turn.
//! - LOW, BUZZ ROLL (big ring): a buzzing ring that ticks four times.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

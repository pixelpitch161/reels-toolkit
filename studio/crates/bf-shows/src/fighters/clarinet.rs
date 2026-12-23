//! CLARINET's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Twelfth jump (steps, plain hit): one big step up.
//! - LV2, SQUEAK (freeze): a shrill squeak; the ball it hits skips its next turn.
//! - LV3, CLARION (2 shots): two big steps up, on the one and on two.
//! - LOW, RHAPSODY (chain): the famous run zig-zags from ball to ball.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

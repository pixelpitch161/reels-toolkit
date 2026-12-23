//! OBOE's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Tuning A (homing, plain hit): tunes in on its target.
//! - LV2, DOUBLE REED (2 shots): two blades scissor in from both sides.
//! - LV3, ENDLESS NOTE (beam): the A held a whole bar: a thin beam that follows its ball.
//! - LOW, ILL WIND (wave): an out-of-tune wave; balls it hits shoot weaker next turn.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

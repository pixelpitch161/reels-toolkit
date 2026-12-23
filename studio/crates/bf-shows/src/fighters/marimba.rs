//! MARIMBA's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Mallet run (bank, plain hit): mallets bounce.
//! - LV2, TREMOLO (3 shots): a rolled note: three mallets.
//! - LV3, DEAD STROKE (freeze): pins the ball: it skips its next turn.
//! - LOW, FIVE OCTAVES (fan): 61 mallets spray over the enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

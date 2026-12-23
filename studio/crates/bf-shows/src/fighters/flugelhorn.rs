//! FLUGELHORN's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Wingbeat (wave, area (small)): a gust.
//! - LV2, FLANKING CALL (2 shots): two gusts curve in from above and below.
//! - LV3, FEATHER SHOWER (fan): nine feathers drift over an area.
//! - LOW, TAKE WING (giant): soars over all cover and dives on one ball.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

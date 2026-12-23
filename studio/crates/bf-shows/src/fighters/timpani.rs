//! TIMPANI's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Two kettles (curve, area): two at once.
//! - LV2, PEDAL SLIDE (big ring): the pitch slides up and the ring grows as it goes.
//! - LV3, CROSS-STICKING (2 shots): crossed sticks: two kettles at once.
//! - LOW, FULL SET (every ball): every kettle: a boom on every enemy ball.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

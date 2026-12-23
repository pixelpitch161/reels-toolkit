//! TURNTABLES's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, The ring is the record (boomerang, plain hit): a scratch, back and forth.
//! - LV2, SCRATCH (2 shots): the record scratches out and back: two passes.
//! - LV3, REWIND (trick): undoes the damage its side took last turn.
//! - LOW, BASS DROP (crash): a giant record crashes down on a marked spot.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

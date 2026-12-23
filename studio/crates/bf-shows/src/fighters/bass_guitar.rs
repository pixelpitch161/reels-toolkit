//! BASS GUITAR's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Pick toss (bank, plain hit): the pick ricochets.
//! - LV2, FRET SLIDE (beam): slides along a fret line, cutting through cover.
//! - LV3, HEADSTOCK SWING (fan): a wide headstock swing over an area.
//! - LOW, SLINGSHOT (giant): pulls back two beats, then one huge pick.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

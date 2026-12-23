//! MELLOPHONE's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Slapback (bank, plain hit): the echo off the page edge.
//! - LV2, HORNS UP (3 shots): three fast blasts with the bells up.
//! - LV3, PRESS BOX (fan): plays to the stands: a wide spread of echoes.
//! - LOW, STADIUM ECHO (wave): the echo rolls back off the far edge across the enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

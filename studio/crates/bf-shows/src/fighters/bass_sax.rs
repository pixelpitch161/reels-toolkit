//! BASS SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Pad bumpers (bank, plain hit): bumpers.
//! - LV2, FLIPPERS (shield): pinball flippers bat the next shot back at its shooter.
//! - LV3, MULTIBALL (swarm): five pinballs bank off the edges at several balls.
//! - LOW, TILT (every ball): the page shakes like a tilted table: every enemy ball is hit.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

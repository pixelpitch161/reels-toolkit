//! CONTRABASS's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Walking bass (steps, plain hit): a walking line.
//! - LV2, SLAP BASS (big ring): a slap that rings out where it lands.
//! - LV3, DOUBLE TIME (2 shots): the walking line doubles: two steps on one and two.
//! - LOW, THE ELEPHANT (wave): an elephant stampedes across the enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

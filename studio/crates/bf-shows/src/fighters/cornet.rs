//! CORNET's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Plunger mute (straight, sticky): pops at the start of the next turn.
//! - LV2, WA-WA (shield): the plunger cups the bell.
//! - LV3, DERBY HAT (trap): a derby hat drops over a ball and slams shut next turn.
//! - LOW, STOP-TIME (freeze): four stabs; a ball it hits skips its next turn.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

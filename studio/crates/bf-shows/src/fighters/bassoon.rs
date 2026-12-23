//! BASSOON's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Tiptoe (steps, plain hit): small steps.
//! - LV2, STACCATO (3 shots): three short steps, one a beat.
//! - LV3, BOCAL HOOK (freeze): the hook catches a ball: it skips its next turn.
//! - LOW, MOUNTAIN KING (many shots): a run of notes that speeds up to the end of the bar.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

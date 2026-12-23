//! HORN's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Flamethrower (straight, area): bursts into flame.
//! - LV2, STOPPED HORN (shield): a copper hand plugs the bell.
//! - LV3, HORN RIP (2 shots): two flame bursts, on the one and on two.
//! - LOW, FLASHOVER (wave): the flame rolls across the whole enemy side.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

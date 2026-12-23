//! BASS DRUM's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Steamroller (straight, dig): rolls through.
//! - LV2, HEARTBEAT (2 shots): lub-dub: two thumps.
//! - LV3, DRUM ROLL (wave): rolls across the enemy side in a zig-zag.
//! - LOW, 1812 OVERTURE (crash): five cannon shots at marked spots, one a beat.
//!
//! Not drawn yet: each attack is drawn by its form, as before there were shows. How one is written, with a picture of
//! every verb: `docs/studio/bar-fight/shows.md`; `trumpet.rs` and `tuba.rs` are the pattern.

use bf_picture::page::strike::Show;

/// The show.
pub const SHOW: Show = Show::STUB;

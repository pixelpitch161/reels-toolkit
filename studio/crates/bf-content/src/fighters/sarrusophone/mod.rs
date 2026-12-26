//! SARRUSOPHONE, the 51st fighter, born reworked (brainstorm of Dec 22, 2026,
//! `docs/studio/2026-12-22-sarrusophone-design.md`). Hardly anyone has built a sarrusophone since about 1930, so here
//! it is extinct: a T. rex SKELETON with the glass ball in its ribs. Its moves are the engine's
//! (`bf_sim::brain::sarrus`): the standard attack STOMP STOMP CHOMP, the level 2 special BABY TEETH, the level 3
//! special STUCK IN AMBER and the low special METEOR SNACK, which ends with the T. rex alive.
//!
//! `look.rs` is its `Look`, `sound.rs` its part, `voice.rs` its instrument, `card.rs` its card, `personality.rs` its
//! musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod amber;
/// Its little pixel canvas (TENOR SAX's second form draws its goose on it too).
pub(crate) mod canvas;
pub mod card;
mod hatch;
pub mod look;
mod meteor;
pub mod personality;
mod poses;
/// Its comic words are drawn by TENOR SAX's second form too.
pub(crate) mod props;
mod rig;
pub mod sound;
pub(crate) mod track;
pub mod voice;

pub use card::{CARD, card};
pub use look::SarrusophoneLook;
pub use sound::SarrusophoneSound;
pub use voice::SarrusophoneVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(SarrusophoneLook::default()))
}

/// Its instrument voice: a wide metal cone on a double reed.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(SarrusophoneVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(SarrusophoneSound::new(k)))
}

/// Its model (`data/models/SARRUSOPHONE.json`, a French-style E flat contrabass sarrusophone made from photos:
/// `reference/models/sarrusophone/NOTES.md`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/SARRUSOPHONE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

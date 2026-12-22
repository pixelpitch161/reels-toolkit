//! CONTRA-ALTO CLARINET, the 52nd fighter, born reworked (design `docs/studio/2026-12-22-contra-alto-clarinet-
//! design.md`): THE PAPERCLIP, the real nickname of the folded metal instrument, as the office worker nobody knows by
//! name. A pale pink ball with the folded silver clarinet in it. Its moves are the engine's
//! (`bf_sim::brain::contralto`): the standard attack SEE ATTACHED (paperclips that hang on the enemy in a chain, and
//! the yank at the chain's end), the level 2 special TAKE A NUMBER (`stamp.rs` draws it), the level 3 special PULLED
//! INTO A MEETING (`meeting.rs`) and the low special NO PAPERCLIPS (`shredder.rs`).
//!
//! `look.rs` is its `Look`; `clips.rs` reads the chain off the fight's events and draws every paperclip; `sound.rs` is
//! its part, `voice.rs` its instrument, `card.rs` its card, `personality.rs` its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod clips;
mod draw;
mod finale;
pub mod look;
mod meeting;
pub mod personality;
mod shredder;
pub mod sound;
mod stamp;
pub mod voice;

pub use card::{CARD, card};
pub use look::ContraAltoLook;
pub use sound::ContraAltoSound;
pub use voice::ContraAltoVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(ContraAltoLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(ContraAltoVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(ContraAltoSound::new(k)))
}

/// Its model (`data/models/CONTRA-ALTO CLARINET.json`, the folded metal contra-alto made from photos:
/// `reference/models/contra_alto_clarinet/NOTES.md`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/CONTRA-ALTO CLARINET.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

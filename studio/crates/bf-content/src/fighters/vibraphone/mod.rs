//! VIBRAPHONE, the 54th fighter, born reworked (design `docs/studio/2026-12-22-vibraphone-design.md`): THE SANDMAN, the
//! calmest thing in the ring. A rose-gold ball with the vibraphone in it, two mallets in one hand like its players, and a
//! striped nightcap on the second. Its moves are the engine's (`bf_sim::brain::vibraphone`): the standard attack
//! SLEEPWALK, the level 2 special COUNTING SHEEP, the level 3 special VIBE CHECK and the low special SWEET DREAMS.
//!
//! `look.rs` is its `Look`, `act.rs` what a move tells it, `road.rs`, `sheep.rs`, `plate.rs` and `dream.rs` the four moves,
//! `hands.rs` what it holds, `finale.rs` the end, `draw.rs` its drawing kit with `sprites.txt`; `sound.rs` is its part, `voice.rs` its instrument, `bars.rs` its bars as its moves strike, bow
//! and bend them, `card.rs` its card, `personality.rs` its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod act;
pub mod bars;
pub mod card;
mod draw;
mod dream;
mod finale;
mod hands;
pub mod look;
pub mod personality;
mod plate;
mod road;
mod sheep;
pub mod sound;
pub mod voice;

pub use card::{CARD, card};
pub use look::VibraphoneLook;
pub use sound::VibraphoneSound;
pub use voice::VibraphoneVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(VibraphoneLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(VibraphoneVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(VibraphoneSound::new(k)))
}

/// Its model (`data/models/VIBRAPHONE.json`, made from photos: `reference/models/vibraphone/NOTES.md`), compiled in.
/// It is made for the usual size in the ball (`sprite_k` 0.80), where it just clears the glass's rim.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/VIBRAPHONE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

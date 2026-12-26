//! CELLO: its look, instrument voice, part in the score and card (`kit/fighters/cello.py`, ported in milestone 3's
//! Task 24). The app does not offer it until a register task adds it to the registry's `PORTED`.
//!
//! This folder holds everything of it outside the engine: `look.rs`, `sound.rs`, `voice.rs`, `card.rs`, `state.rs`
//! and the entry points below. Nothing outside it names CELLO's types.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod form2;
pub mod look;
pub mod sound;
pub mod state;
pub mod voice;

pub use card::{CARD, card};
pub use look::CelloLook;
pub use sound::CelloSound;
pub use voice::CelloVoice;

/// `fighters.look('CELLO', P, k)`.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(CelloLook::new()))
}

/// Its instrument voice (`pp_bridge`'s entry).
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(CelloVoice))
}

/// `fighters.sound('CELLO', M, k)`: its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(CelloSound::new(k)))
}

/// Its model (`data/models/CELLO.json`, written by its export), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/CELLO.json"));

/// Whether its music settings (key, chord loop, its line) feed its fight. True only for PIANO, once ported.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// The extra lines its part declares beside its own (HORN: `HORN THEME`).
pub const EXTRA_LINES: &[&str] = &[];

/// Its musical personality (milestone 5).
pub mod personality;

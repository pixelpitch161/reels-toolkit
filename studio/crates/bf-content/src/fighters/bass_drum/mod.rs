//! BASS DRUM: its look, instrument voice, part in the score and card (`kit/fighters/bass_drum.py`, ported in
//! milestone 3's Task 25). The app does not offer it until a register task adds it to the registry's `PORTED`.
//!
//! This folder holds everything of it outside the engine: `look.rs`, `sound.rs`, `voice.rs`, `card.rs`, `state.rs`
//! (what the look and the part both derive from the recording) and the entry points below. Nothing outside it
//! names BASS DRUM's types.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod kick;
pub mod look;
pub mod sound;
pub mod state;
pub mod voice;

pub use card::{CARD, card};
pub use look::BassDrumLook;
pub use sound::BassDrumSound;
pub use voice::BassDrumVoice;

/// `fighters.look('BASS DRUM', P, k)`.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassDrumLook::new()))
}

/// Its instrument voice (`pp_bridge`'s entry).
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BassDrumVoice))
}

/// `fighters.sound('BASS DRUM', M, k)`: its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BassDrumSound::new(k)))
}

/// Its model (`data/models/BASS DRUM.json`, written by its export), compiled in. The rolling drum is its first
/// faces ([`look::NOMALLET_FACES`]).
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BASS DRUM.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

/// Its musical personality (milestone 5).
pub mod personality;

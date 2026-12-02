//! BARITONE HORN: a Studio fighter (no Python kit reference; spec
//! `docs/superpowers/specs/2026-12-02-baritone-horn-fighter-design.md`). Its three valve caps are its three notes:
//! its weapon TRIAD lands them round the enemy as a triangle and the chord rings inside it; INVERSION, SUSPENSION
//! and NOT A EUPHONIUM are its moves (`bf_sim::kinds::triad`).
//!
//! `look.rs` is its `Look` (the model as the ball, the caps, the triangle, SUSPENSION's strings, the rope, the
//! pieces) with the bold effects in `bold.rs`, `sound.rs` its part in the score, `voice.rs` its brass voice and its
//! articulations, `card.rs` its card, `state.rs` what the look and the part both read from the recording,
//! `personality.rs` its musical personality. Its model was built from web photos of real baritone horns
//! (`studio/reference/models/baritone_horn/`).

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
pub mod look;
pub mod personality;
pub mod sound;
pub mod state;
pub mod voice;

pub use card::{CARD, card};
pub use look::BaritoneHornLook;
pub use sound::BaritoneHornSound;
pub use voice::BaritoneHornVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BaritoneHornLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BaritoneHornVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BaritoneHornSound::new(k)))
}

/// Its model (`data/models/BARITONE HORN.json`, made by `studio/scripts/models/baritone_horn_model.py`), compiled
/// in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BARITONE HORN.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

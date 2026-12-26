//! ENGLISH HORN: a Studio fighter (no Python kit reference; spec
//! `docs/superpowers/specs/2026-12-03-english-horn-fighter-design.md`). The cor anglais's great solo is Sibelius's The
//! Swan of Tuonela, the voice of a swan on the black river round the land of the dead: its weapon THE SWAN sends black
//! water across the floor and a white swan glides down it to strike; RIVER OF TUONELA, STILL WATER and NEITHER ENGLISH
//! NOR A HORN are its moves (`bf_sim::kinds::tuonela`).
//!
//! `look.rs` is its `Look` (the model as the ball, the water, the swan, the river, the still pool, the stamps and the
//! pear bell, the pieces) with the bold effects in `bold.rs`, `sound.rs` its part in the score, `voice.rs` its double
//! reed voice, `card.rs` its card, `state.rs` what the look and the part both read from the recording,
//! `personality.rs` its musical personality. Its model was built from web photos of real English horns
//! (`studio/reference/models/english_horn/`).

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
pub use look::EnglishHornLook;
pub use sound::EnglishHornSound;
pub use voice::EnglishHornVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(EnglishHornLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(EnglishHornVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(EnglishHornSound::new(k)))
}

/// Its model (`data/models/ENGLISH HORN.json`, made by `studio/scripts/models/english_horn_model.py`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/ENGLISH HORN.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

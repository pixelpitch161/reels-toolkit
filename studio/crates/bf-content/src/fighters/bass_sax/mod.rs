//! BASS SAX: a Studio fighter (no Python kit reference; spec `docs/superpowers/specs/2026-12-02-bass-sax-fighter-design.md`).
//! It is a pinball machine: its weapon PAD BUMPERS tosses its big key pads onto the floor as pop bumpers that pop
//! the enemy away, pop after pop; FLIPPERS, MULTIBALL and TILT are its moves (`bf_sim::kinds::bumpers`).
//!
//! `look.rs` is its `Look` (the model as the ball, the pads on the floor and in the air, the two key levers, the
//! pearl buttons, the tilted floor, the pieces), `bold.rs` the same moves in the bold look, `sound.rs` its part in
//! the score, `voice.rs` its reed voice, `card.rs` its card, `state.rs` what the look and the part both read from
//! the recording, `personality.rs` its musical personality. Its model was built from web photos of real bass
//! saxophones (`studio/reference/models/bass_sax/`).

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
pub use look::BassSaxLook;
pub use sound::BassSaxSound;
pub use voice::BassSaxVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassSaxLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BassSaxVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BassSaxSound::new(k)))
}

/// Its model (`data/models/BASS SAX.json`, made by `studio/scripts/models/bass_sax_model.py`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BASS SAX.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

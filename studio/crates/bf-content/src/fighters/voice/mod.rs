//! VOICE: a new fighter on the try-out workbench (brainstorm of Dec 17, 2026), a developer fighter until its move
//! set is picked: never offered in the app (not in `PORTED`, no place in the score order). A pale ball with a stage
//! mic standing in it. Its moves are the engine's workbench file (`bf_sim::brain::voice`): for now the standard
//! attack VM26, karaoke.
//!
//! `look.rs` is its `Look` (the model as the ball, the hops; `lab.rs` draws the lyrics on the floor from the
//! workbench's events), `sound.rs` its part (a sung syllable on every word it lands on, the big word held;
//! `sing.rs` is the singer), `card.rs` its card, `personality.rs` its musical personality. Until its own voice and
//! model are built it lends its score to ALTO SAX's voice and wears a stand-in stage mic.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod lab;
pub mod look;
pub mod personality;
mod sing;
pub mod sound;

pub use card::{CARD, card};
pub use look::VoiceLook;
pub use sound::VoiceSound;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(VoiceLook::default()))
}

/// Its instrument voice: ALTO SAX's for now (the roster's `pp`; its singing is `sing.rs`, in its part).
pub fn voice() -> Option<Arc<dyn Voice>> {
    crate::fighters::alto_sax::voice()
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(VoiceSound::new(k)))
}

/// Its model (`data/models/VOICE.json`, a stand-in stage mic), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/VOICE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

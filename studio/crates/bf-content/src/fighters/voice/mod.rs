//! VOICE, the 50th fighter, born reworked (brainstorm of Dec 17, 2026; the owner's picks VF2 without the speakers,
//! VM26K, BV7K, DR4K and MIC30, all in karaoke neon). A pale rose ball with a stage mic standing in it. Its moves are
//! the engine's (`bf_sim::brain::voice`): the standard attack KARAOKE (lyrics light up on the floor and it hops along
//! them), the level 2 special DOO-WOP (`lab/doowop.rs` draws it), the level 3 special WORD STEPS (`lab/steps.rs`)
//! and the low special MIC DROP (`lab/quake.rs`).
//!
//! `look.rs` is its `Look` (the model as the ball, the hops; `lab.rs` draws the lyrics on the floor from the fight's
//! events), `sound.rs` its part (a sung syllable on every word it lands on, the big word held; `sing.rs` is the
//! syllables' singer) and `singer.rs` its instrument, `card.rs` its card, `personality.rs` its musical personality.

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
pub mod singer;
pub mod sound;

pub use card::{CARD, card};
pub use look::VoiceLook;
pub use singer::VoiceVoice;
pub use sound::VoiceSound;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(VoiceLook::default()))
}

/// Its instrument voice: the singer.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(VoiceVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(VoiceSound::new(k)))
}

/// Its model (`data/models/VOICE.json`, a handheld stage mic made from photos: `reference/models/voice/NOTES.md`),
/// compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/VOICE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

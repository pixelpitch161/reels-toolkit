//! BASS RECORDER, the 51st fighter, born reworked (design: `docs/studio/2026-12-22-bass-recorder-design.md`). A bass recorder in
//! pearwood that is also, as the name says, a recorder: it tapes whatever the enemy does and plays it back at it, to the
//! only tune it knows, Hot Cross Buns. Its moves are the engine's (`bf_sim::brain::recorder`): the standard attack PLAYBACK
//! (`playback.rs` draws it), the level 2 special STUCK ON REPEAT (`stuck.rs`), the level 3 special BAD EDIT (`edit.rs`) and the
//! low special GREATEST HITS (`hits.rs`).
//!
//! `tape.rs` is what all of it is made of: tape standing on its edge, doubles wound out of it, curls, reels, words pressed into a strip.
//! `look.rs` is its `Look`, `sound.rs` its part, `voice.rs` its instrument, `card.rs` its card, `personality.rs` its musical
//! personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod edit;
mod end;
mod hits;
pub mod look;
pub mod personality;
mod playback;
pub mod sound;
mod stuck;
mod tape;
pub mod voice;

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

pub use card::{CARD, card};
pub use look::BassRecorderLook;
pub use sound::BassRecorderSound;
pub use voice::BassRecorderVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassRecorderLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BassRecorderVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BassRecorderSound::new(k)))
}

/// Its model (`data/models/BASS RECORDER.json`, made from photos: `reference/models/bass_recorder/NOTES.md`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BASS RECORDER.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

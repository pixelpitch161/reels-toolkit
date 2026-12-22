//! BASS TROMBONE, the 52nd fighter: the Stone Guest (brainstorm of Dec 22, 2026; design:
//! `docs/studio/2026-12-22-bass-trombone-design.md`). Its moves are the engine's (`bf_sim::brain::btrombone`): the
//! standard attack TOMBSTONES, the level 2 special CONDOLENCES., the level 3 special MIND THE STEP. and the low special
//! LAST LAUGH!.
//!
//! `look.rs` is its `Look` (the model as the ball), `stone.rs` the kit its marble is cut from, and `row.rs`,
//! `wreath.rs`, `monument.rs` and `laugh.rs` draw its moves from the fight's events and `finale.rs` how it ends; `sound.rs` is its part and
//! `voice.rs` its instrument, `card.rs` its card, `personality.rs` its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod finale;
mod laugh;
pub mod look;
mod monument;
pub mod personality;
mod portrait;
mod row;
mod skyline;
pub mod sound;
mod stone;
#[allow(dead_code)]
#[path = "../horn/vfx.rs"]
#[allow(clippy::duplicate_mod)]
mod vfx;
pub mod voice;
mod words;
mod wreath;

pub use card::{CARD, card};
pub use look::BassTromboneLook;
pub use sound::BassTromboneSound;
pub use voice::BassTromboneVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassTromboneLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BassTromboneVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BassTromboneSound::new(k)))
}

/// Its model (`data/models/BASS TROMBONE.json`, made from photos: `reference/models/bass_trombone/NOTES.md`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BASS TROMBONE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

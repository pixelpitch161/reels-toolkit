//! BASS TRUMPET: a new fighter on the try-out workbench (brainstorm of Dec 10, 2026), a developer fighter until its
//! move set is picked: never offered in the app (not in `PORTED`, no place in the score order). Its moves are the
//! engine's workbench file (`bf_sim::brain::btrumpet`): for now the standard attack CH13, the hammer throw, the level
//! 2 special VALKYRIE RIDE (`ride.rs` draws it) and the level 3 special SHIELD CHARGE (`charge.rs` draws it).
//!
//! `look.rs` is its `Look` (the model as the ball; `lab.rs` draws the chain and the blade from the workbench's
//! events), `sound.rs` its part (the sword motif's three notes, the chain and the cuts), `card.rs` its card,
//! `personality.rs` its musical personality. Until its own voice and model are built it plays TROMBONE's voice
//! (bass trumpets are played by trombonists) and wears the TRUMPET's model.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod anvil;
pub mod card;
mod charge;
mod lab;
pub mod look;
pub mod personality;
mod ride;
pub mod sound;

pub use card::{CARD, card};
pub use look::BassTrumpetLook;
pub use sound::BassTrumpetSound;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassTrumpetLook::default()))
}

/// Its instrument voice: TROMBONE's for now (the roster's `pp`).
pub fn voice() -> Option<Arc<dyn Voice>> {
    crate::fighters::trombone::voice()
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BassTrumpetSound::new(k)))
}

/// Its model (`data/models/BASS TRUMPET.json`, the TRUMPET's for now), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BASS TRUMPET.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

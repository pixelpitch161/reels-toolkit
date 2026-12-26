//! BASS TRUMPET, the 49th fighter, born reworked (brainstorm of Dec 10, 2026; the owner's picks CH13E, VK1E, SL2E
//! and AV1E, all in ember). Its moves are the engine's (`bf_sim::brain::btrumpet`): the standard attack HAMMER
//! THROW, the level 2 special VALKYRIE RIDE (`ride.rs` draws it), the level 3 special SHIELD CHARGE (`charge.rs`)
//! and the low special SPLITTING THE ANVIL (`anvil.rs`).
//!
//! `look.rs` is its `Look` (the model as the ball; `lab.rs` draws the chain and the red-hot blade from the fight's
//! events), `sound.rs` its part (the sword motif's three notes, the chain and the cuts) and `voice.rs` its
//! instrument, `card.rs` its card, `personality.rs` its musical personality.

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
pub mod voice;

pub use card::{CARD, card};
pub use look::BassTrumpetLook;
pub use sound::BassTrumpetSound;
pub use voice::BassTrumpetVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassTrumpetLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BassTrumpetVoice))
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

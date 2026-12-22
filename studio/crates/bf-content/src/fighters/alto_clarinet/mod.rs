//! ALTO CLARINET, the 56th fighter (Dec 22, 2026; `docs/studio/2026-12-22-alto-clarinet-design.md`): MUSICAL CHAIRS. Its
//! moves are the engine's (`bf_sim::brain::alto_clarinet`): the standard attack TAKE A SEAT (it hits the enemy with a
//! chair, sits them down in it and the chair throws them out, a better seat each time), the level 2 special MUSICAL
//! CHAIRS, the level 3 special CHAIR REACTION and the low special FIRST CHAIR.
//!
//! Its seats are real low-poly models that swing, tumble, fold and open: `mesh.rs` is the small painter that draws them,
//! `seats.rs` the seats. `lab.rs` reads the fight's events and says what is where on every frame, with a file for each
//! special (`lab/musical.rs`, `lab/reaction.rs`, `lab/giant.rs`); `look.rs` is its `Look`, `scenes.rs` what it does at
//! the end of a fight. `sound.rs` is its part, `voice.rs` its instrument, `card.rs` its card, `personality.rs` its musical
//! personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod lab;
pub mod look;
mod mesh;
mod paint;
pub mod personality;
mod scenes;
mod seats;
pub mod sound;
pub mod voice;

pub use card::{CARD, card};
pub use look::AltoClarinetLook;
pub use sound::AltoClarinetSound;
pub use voice::AltoClarinetVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(AltoClarinetLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(AltoClarinetVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(AltoClarinetSound::new(k)))
}

/// Its model (`data/models/ALTO CLARINET.json`, made from photos: `reference/models/alto_clarinet/NOTES.md`), compiled
/// in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/ALTO CLARINET.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

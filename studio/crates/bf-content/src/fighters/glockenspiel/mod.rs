//! GLOCKENSPIEL, born reworked (Dec 22, 2026; `docs/studio/2026-12-22-glockenspiel-design.md`): one small, pretty tap on steel,
//! and something far too big happens to you. Its ball is the head of a mallet, its blue and white striped stick behind it.
//! Its moves are the engine's (`bf_sim::brain::glockenspiel`): the standard attack RICOCHET (it flies off steel bars, mirror-true
//! and in time, into the enemy), the level 2 special MAGIC BELLS, the level 3 special JOUST and the low special RING THE BELL.
//!
//! `look.rs` is its `Look` (the model as the ball, the stick, the winning rooster) and hands each move to its own file:
//! `ricochet.rs`, `bells.rs`, `joust.rs` and `tower.rs` (each a `Scene`, `scene.rs`), each reading the fight's events; `stick.rs`
//! is the stick, `steel.rs` draws the steel bars and holds the pens they all share. `sound.rs` is its part, `voice.rs` its instrument, `card.rs` its card, `personality.rs`
//! its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod bells;
pub mod card;
mod joust;
pub mod look;
pub mod personality;
mod ricochet;
// (its specials' pictures use the rest)
#[allow(dead_code)]
mod scene;
pub mod sound;
#[allow(dead_code)]
mod steel;
mod stick;
mod tower;
pub mod voice;

pub use card::{CARD, card};
pub use look::GlockenspielLook;
pub use sound::GlockenspielSound;
pub use voice::GlockenspielVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(GlockenspielLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(GlockenspielVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(GlockenspielSound::new(k)))
}

/// Its model (`data/models/GLOCKENSPIEL.json`, made by `studio/scripts/models/glockenspiel_model.py` from photos:
/// `reference/models/glockenspiel/NOTES.md`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/GLOCKENSPIEL.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

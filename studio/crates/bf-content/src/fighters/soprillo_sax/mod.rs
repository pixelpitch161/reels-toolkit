//! SOPRILLO SAX: the smallest saxophone, a fighter born on the rework rules (designed Dec 9, 2026, see
//! `docs/studio/2026-12-09-soprillo-sax-design.md`). Its whole fight is the engine's brain file
//! (`bf_sim::brain::soprillo`): RUN RINGS, the flyweight footwork with the teleport, the ropes that fire it back,
//! YOUR OWN SIZE, SMALL WORLD and 33 CENTIMETRES.
//!
//! `look.rs` is its `Look` (the model as the ball), `attacks.rs`, `wire.rs`, `world.rs` and `specials.rs` draw its moves from the fight's
//! events, `sound.rs` is its part and `voice.rs` its instrument, `card.rs` its card, `personality.rs` its musical personality. Its model is
//! Benedikt Eppelsheim's 33 cm soprillo (`studio/reference/models/soprillo_sax/`).

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod attacks;
pub mod card;
pub mod look;
pub mod personality;
pub mod sound;
mod specials;
pub mod voice;
mod wire;
mod world;

pub use card::{CARD, card};
pub use look::SoprilloSaxLook;
pub use sound::SoprilloSaxSound;
pub use voice::SoprilloSaxVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(SoprilloSaxLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(SoprilloSaxVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(SoprilloSaxSound::new(k)))
}

/// Its model (`data/models/SOPRILLO SAX.json`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/SOPRILLO SAX.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

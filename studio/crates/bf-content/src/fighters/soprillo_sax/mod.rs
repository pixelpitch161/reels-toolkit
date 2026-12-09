//! SOPRILLO SAX: a fighter on the try-out workbench (brainstorm of Dec 9, 2026), a developer fighter until its
//! move set is picked: never offered in the app (not in `PORTED`, no place in the score order). Its moves are the
//! engine's workbench file (`bf_sim::brain::soprillo`), switched by a fight's pair rule `lab`.
//!
//! `look.rs` is its `Look` (the model as the ball; `lab.rs` draws the try-outs' events), `sound.rs` its part (a
//! high note or noise for every move), `card.rs` its card, `personality.rs` its musical personality. Until its own
//! voice is built it plays SOPRANO SAX's, at the top of that horn's register. Its model is Benedikt Eppelsheim's
//! 33 cm soprillo (`studio/scripts/models/soprillo_sax_model.py`).

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod lab;
pub mod look;
pub mod personality;
pub mod sound;
mod vis;
mod vis2;

pub use card::{CARD, card};
pub use look::SoprilloSaxLook;
pub use sound::SoprilloSaxSound;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(SoprilloSaxLook::default()))
}

/// Its instrument voice: SOPRANO SAX's for now (the roster's `pp`).
pub fn voice() -> Option<Arc<dyn Voice>> {
    crate::fighters::soprano_sax::voice()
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

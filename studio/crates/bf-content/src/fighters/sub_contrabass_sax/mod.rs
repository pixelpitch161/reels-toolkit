//! SUB-CONTRABASS SAX: a Studio fighter (no Python kit reference; design
//! `docs/studio/2026-12-09-sub-contrabass-sax-design.md`), the lowest saxophone there is, and the first fighter
//! designed as a rework fighter from the start: everything it does is its brain file (`bf_sim::brain::subsax`).
//! 26 HERTZ (four wavefronts out of the bell) and TIMBER (the whole horn falls on a near enemy) are its attacks,
//! it walks in giant steps and the ropes hum after its notes; 13 METRES, WORLD RECORD and 164 YEARS are its moves.
//!
//! `look.rs` is its `Look` (the model as the ball, and the order its attacks are drawn in); `lacquer.rs` (its
//! standard attack in liquid lacquer), `flood.rs` (13 METRES in lacquer), `record.rs` (WORLD RECORD), `attacks.rs`
//! (the humming ropes), `specials.rs` (164 YEARS) and `finale.rs` (its victory stomp, confetti and melt) draw them
//! with the tools
//! of `shared.rs`. `sound.rs` is its part (a low note or noise for every move), `voice.rs` its single reed voice,
//! `card.rs` its card, `personality.rs` its musical personality. Its model is the full-size B flat subcontrabass
//! saxophone (`studio/scripts/models/sub_contrabass_sax_model.py`, from the web photos in
//! `studio/reference/models/sub_contrabass_sax/`).

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod attacks;
pub mod card;
mod finale;
mod flood;
mod lacquer;
pub mod look;
pub mod personality;
mod record;
mod shared;
pub mod sound;
mod specials;
pub mod voice;

pub use card::{CARD, card};
pub use look::SubContrabassSaxLook;
pub use sound::SubContrabassSaxSound;
pub use voice::SubContrabassSaxVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(SubContrabassSaxLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(SubContrabassSaxVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(SubContrabassSaxSound::new(k)))
}

/// Its model (`data/models/SUB-CONTRABASS SAX.json`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/SUB-CONTRABASS SAX.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

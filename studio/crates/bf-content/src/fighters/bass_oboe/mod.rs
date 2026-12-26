//! BASS OBOE, a fighter born reworked (brainstormed by four designers and a critic on Dec 22, 2026; design
//! `docs/superpowers/specs/2026-12-22-bass-oboe-fighter-design.md`): Holst's Saturn, the Bringer of Old Age. The enemy
//! grows old as it loses, beard and all, and everything the fighter uses is a part of a clock or of a birthday. Its
//! moves are the engine's (`bf_sim::brain::boboe`): the standard attack CLOSING TIME, the level 2 special THE WORKS,
//! the level 3 special HAPPY RETURNS and the low special THE LAST GRAIN.
//!
//! `look.rs` is its `Look`: it hands every hook to the parts, which each read the fight's events and draw one thing
//! ([`part::Part`]): `clock.rs` the instrument itself, whole or taken apart into a clock's two hands (the parts draw it
//! through this file); `closing.rs` the standard attack, `dial.rs` its clock face on the canvas; `age.rs` the enemy's age and its glass, `beard.rs` its beard,
//! `dust.rs` the sand every hit knocks out of it, `ash.rs` its end at a hundred, `cel.rs` the tools they are drawn with;
//! `works.rs` (with the pit in the floor, `pit.rs`), `returns.rs` (with its `cake.rs` and `fire.rs`) and `grain.rs` the
//! specials, the last with its hourglass (`hourglass.rs`), old Saturn's hands (`hands.rs`) and the sand it leaves
//! (`dunes.rs`); `kit.rs` what they share.
//!
//! `sound.rs` is its part, `voice.rs` its instrument, `card.rs` its card, `personality.rs` its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod age;
mod ash;
mod beard;
mod cake;
pub mod card;
mod cel;
mod clock;
mod closing;
mod dial;
mod dunes;
mod dust;
mod fire;
mod grain;
mod hands;
mod hourglass;
mod kit;
pub mod look;
mod part;
pub mod personality;
mod pit;
mod returns;
pub mod sound;
#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;
pub mod voice;
mod works;

pub use card::{CARD, card};
pub use look::BassOboeLook;
pub use sound::BassOboeSound;
pub use voice::BassOboeVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassOboeLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BassOboeVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BassOboeSound::new(k)))
}

/// Its model (`data/models/BASS OBOE.json`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BASS OBOE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

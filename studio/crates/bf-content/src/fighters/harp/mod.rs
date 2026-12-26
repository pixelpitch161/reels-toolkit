//! HARP: one of the older fighters (milestone 4), ported in its Task 15 against its reference kit module
//! (`tools/studio_export/older/fighters/harp.py`, the reference kit module moved from
//! `projects/ballfight_organ_vs_harp/` (#35 v4)), quick-ported close enough for the eye (ruling M4-R16). It has no
//! model yet (`MESH` is `None`), and the app does not offer it until the registry's `PORTED` lists it (a register
//! task).
//!
//! The port fills this folder only: `look.rs`, `sound.rs`, `voice.rs`, `card.rs`, `state.rs` (what the look and the
//! part both derive from the recording) and the entry points below. Nothing outside it names HARP's types, so
//! nothing outside it changes. Its music settings do not feed its fight (`MUSIC_FEEDS_FIGHT` stays false: none of
//! the older ten reads the music, checked against `kit/story.py`).

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
/// Its second form: the harp seal.
mod form2;
pub mod look;
pub mod sound;
pub mod state;
pub mod voice;

pub use card::{CARD, card};

/// `fighters.look('HARP', P, k)`: its look, or `None` while it is not ported (the bare ball is drawn then).
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(look::HarpLook::default()))
}

/// Its instrument voice (its `pp_bridge` entry, or its episode's own synth), or `None` while it is not ported.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(voice::HarpVoice))
}

/// `fighters.sound('HARP', M, k)`: its part on side `k` of the fight `ff`, or `None` while it is not ported.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(sound::HarpSound::new(k)))
}

/// Its model (`data/models/HARP.json`, written by the export tool's `models` for one roster name), compiled in:
/// `Some(include_str!("../../../data/models/HARP.json"))` once ported, `None` until then.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/HARP.json"));

/// Whether its music settings (key, chord loop, its line) feed its fight: false for every older fighter.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// The extra lines its part declares beside its own (HORN: `HORN THEME`).
pub const EXTRA_LINES: &[&str] = &[];

/// Its musical personality (milestone 5).
pub mod personality;

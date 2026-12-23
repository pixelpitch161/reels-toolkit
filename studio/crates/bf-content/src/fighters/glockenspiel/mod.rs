//! GLOCKENSPIEL, born reworked (Dec 22, 2026; `docs/studio/2026-12-22-glockenspiel-design.md`): one small, pretty tap on steel,
//! and something far too big happens to you. Its ball holds a mallet: a blue and white striped stick with a round brass head.
//! Its moves are the engine's (`bf_sim::brain::glockenspiel`): the standard attack RICOCHET (it flies off steel bars, mirror-true
//! and in time, into the enemy), the level 2 special MAGIC BELLS, the level 3 special JOUST and the low special RING THE BELL.
//!
//! `look.rs` is its `Look` (the model as the ball, the stick, the winning rooster) and hands each move to its own file:
//! `ricochet.rs` (the blow at its end in `strike.rs`), and the specials (each a `Scene`, `scene.rs`) `bells.rs` (with `bells_dance.rs`, `bells_kick.rs`,
//! `bells_art.rs` and `bells_marks.rs`), `joust.rs` (with `joust_art.rs`, `joust_lance.rs`, `joust_fx.rs` and
//! `joust_sign.rs`) and `tower.rs` (with `tower_run.rs` and `tower_art.rs`), each reading the fight's events; `stick.rs` is
//! the mallet, `steel.rs` draws the steel bars and holds the pens they all share, `panel.rs` is its half of the VS card,
//! `rooster.rs` the clock house and the rooster that crows when it wins. `sound.rs` is its part, `voice.rs` its instrument,
//! `card.rs` its card, `personality.rs` its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod bells;
mod bells_art;
mod bells_dance;
mod bells_kick;
mod bells_marks;
pub mod card;
mod joust;
mod joust_art;
mod joust_fx;
mod joust_lance;
mod joust_sign;
pub mod look;
mod panel;
pub mod personality;
mod ricochet;
pub mod rooster;
mod scene;
pub mod sound;
mod steel;
mod stick;
mod strike;
mod tower;
mod tower_art;
mod tower_run;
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

//! OPHICLEIDE: a Studio fighter (no Python kit reference; spec
//! `docs/superpowers/specs/2026-12-02-ophicleide-fighter-design.md`). Its name is Greek for "serpent with keys": the
//! ball is the serpent's head, and its weapon KEYED SERPENT is a brass body that follows the path the head took, its
//! key cups clapping shut on every beat. SHED SKIN, CONSTRICT and THE SERPENT are its moves
//! (`bf_sim::kinds::serpent`).
//!
//! From its second form on it is THE MOST FAMOUS SNAKE IN THE WORLD (`bf_sim::brain::ophi`,
//! `docs/studio/2026-12-23-ophicleide-rework-design.md`): `form2.rs` draws that.
//!
//! `look.rs` is its `Look` (the model as the ball, the body, the husk, the coil, the great serpent, the pieces),
//! `bold.rs` its bold effects, `sound.rs` its part in the score (`sound_form2.rs` its second form's, `ending.rs` when
//! everything happens in how that one wins and loses), `voice.rs` its keyed-brass voice, `card.rs` its
//! card, `state.rs` what the look and the part both read from the recording, `personality.rs` its musical
//! personality. Its model was built from web photos of real ophicleides (`studio/reference/models/ophicleide/`).

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
pub mod ending;
mod form2;
pub mod look;
pub mod personality;
pub mod sound;
mod sound_form2;
pub mod state;
pub mod voice;

pub use card::{CARD, card};
pub use look::OphicleideLook;
pub use sound::OphicleideSound;
pub use voice::OphicleideVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(OphicleideLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(OphicleideVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(OphicleideSound::new(k)))
}

/// Its model (`data/models/OPHICLEIDE.json`, made by `studio/scripts/models/ophicleide_model.py`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/OPHICLEIDE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

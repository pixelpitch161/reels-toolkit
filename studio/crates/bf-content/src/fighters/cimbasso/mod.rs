//! CIMBASSO, the 51st fighter, born reworked (brainstorm of Dec 22, 2026: the set falls down). A limelight ball with a
//! cimbasso in it: a contrabass trombone on valves, which spent its first century in front of painted scenery in the
//! opera pit and the last forty years in film studios. Its moves are the engine's (`bf_sim::brain::cimbasso`): the
//! standard attack HOUSE DOWN (a painted house front falls flat, and only its open window spares what stands there),
//! the level 2 special MIND THE GLASS, the level 3 special WRONG DOOR and the low special FULL HOUSE.
//!
//! `look.rs` is its `Look`. `flat.rs` is the one tool that draws every piece of scenery (a painted board at any lean,
//! with thickness and holes) and `art.rs` paints the boards; `fronts.rs`, `glass.rs`, `doors.rs` and `theatre.rs` read
//! the fight's events and put the scenery up. `sound.rs` is its part, `voice.rs` its instrument, `braaam.rs` its one-shot sounds
//! (the BRAAAM and the half-valve smear), `card.rs` its card, `personality.rs` its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

mod art;
mod bits;
pub mod braaam;
pub mod card;
mod doors;
mod flat;
mod fronts;
mod glass;
pub mod look;
mod men;
mod noises;
pub mod nums;
pub mod personality;
pub mod sound;
mod theatre;
pub mod voice;

pub use card::{CARD, card};
pub use look::CimbassoLook;
pub use sound::CimbassoSound;
pub use voice::CimbassoVoice;

/// Half the square root of two: the ring's axes stand at 45 degrees to the screen's.
const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(CimbassoLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(CimbassoVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(CimbassoSound::new(k)))
}

/// Its model (`data/models/CIMBASSO.json`, made from photos: `reference/models/cimbasso/NOTES.md`), compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/CIMBASSO.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

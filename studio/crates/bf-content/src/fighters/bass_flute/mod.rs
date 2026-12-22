//! BASS FLUTE, the 51st fighter, born reworked (Dec 22, 2026; `docs/studio/2026-12-22-bass-flute-design.md`). Turn a
//! bass flute over and it is an umbrella: a long silver shaft and a J handle. A polite gentleman in a bowler hat
//! catches the enemy with the J, pulls it close as if to share, and opens the umbrella in its face. Its moves are the
//! engine's (`bf_sim::brain::bflute`): the standard attack HOOK AND POP, the level 2 special JUST YOU, the level 3
//! special UP AND AWAY and the low special ONE DROP.
//!
//! `look.rs` is its `Look`: the ball and what is drawn when. `track.rs` reads the fight's events into what the umbrella
//! is doing, `scene.rs` holds one frame of the fight, `hold.rs` is how it holds the umbrella then (from the shoulder to
//! the win pose), `kit.rs` draws it (the canopy, the flute as its shaft) and `hat.rs` the hat. One file a move draws
//! the rest: `pop.rs`, `cloud.rs`, `flight.rs`, `storm.rs`, with `weather.rs` for the wet floor, the rain and the
//! crowd's umbrellas, and `wreck.rs` for what its own K.O. leaves behind. `sound.rs` is its part, `voice.rs` its
//! instrument, `card.rs` its card, `personality.rs` its musical personality.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_sound::traits::Sound;
use bf_sound::voice::Voice;

pub mod card;
mod cloud;
mod flight;
mod hat;
mod hold;
mod kit;
pub mod look;
pub mod personality;
mod pop;
mod scene;
pub mod sound;
mod storm;
mod track;
pub mod voice;
mod weather;
mod wreck;

pub use card::{CARD, card};
pub use look::BassFluteLook;
pub use sound::BassFluteSound;
pub use voice::BassFluteVoice;

/// Its look.
pub fn look() -> Option<Box<dyn Look>> {
    Some(Box::new(BassFluteLook::default()))
}

/// Its instrument voice.
pub fn voice() -> Option<Arc<dyn Voice>> {
    Some(Arc::new(BassFluteVoice))
}

/// Its part on side `k` of the fight `ff`.
pub fn sound(k: usize, ff: &FightFile) -> Option<Box<dyn Sound>> {
    let _ = ff;
    Some(Box::new(BassFluteSound::new(k)))
}

/// Its model (`data/models/BASS FLUTE.json`, a bass flute made from photos: `reference/models/bass_flute/NOTES.md`),
/// compiled in.
pub const MESH: Option<&str> = Some(include_str!("../../../data/models/BASS FLUTE.json"));

/// Its music does not feed its fight.
pub const MUSIC_FEEDS_FIGHT: bool = false;

/// No extra lines.
pub const EXTRA_LINES: &[&str] = &[];

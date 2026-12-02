//! Composer 2 (design `docs/studio/2026-12-02-composer-2-design.md`): the Composed arrangement's composer. It reads
//! the whole recorded fight first and then writes both fighters' parts together, in five steps:
//!
//! 1. [`fight_map`]: the fight on the song's sixteenths (hits, heavy hits, light moments, special moves, the K.O.);
//! 2. [`plan`]: the song plan (the ramp, who has the tune in which bars, the middle section), steered by the
//!    theme family's style [`guide`];
//! 3. the writer: two parts of notes, written together;
//! 4. the performer: how each note is played, from the instrument's idiom sheet;
//! 5. the player (`bf_sound::music::player`): one player for every fighter.
//!
//! The Classic arrangement reads none of this.

pub mod fight_map;
pub mod guide;
pub mod idiom;
pub mod performer;
pub mod plan;
pub mod writer;

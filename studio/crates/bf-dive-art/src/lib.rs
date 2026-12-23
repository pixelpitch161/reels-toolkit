//! How the fighters' own moves look in Stage Dive: a file of drawings for each fighter ([`art`]), and the picture of a fight
//! made with them ([`build_dive_picture`]).
//!
//! What a drawing is, what it is told and what it can do is in [`bf_picture::dive::moves`]; what happens in a move, and what it
//! tells of by which name, is in the fighter's file of the rules (`bf-dive/src/fighters`). A fighter's drawings are in the file
//! of the same name here. They are in a crate of their own, over all the others, so a changed drawing is seen quickly.
//!
//! To look at a move: `tests/look.rs`.

mod fighters;
mod shapes;

use std::sync::Arc;

use bf_content::ContentError;
use bf_core::fightfile::FightFile;
use bf_dive::record::Match;
use bf_picture::dive::DivePicture;
use bf_picture::dive::moves::Arts;

pub use fighters::art;

/// The picture of the recorded Stage Dive match `m` under the fight file `ff` at `fps` frames a second (30 or 60), with every
/// fighter's own drawings: [`bf_content::build_dive_picture`].
///
/// # Errors
/// As that one.
pub fn build_dive_picture(m: Arc<Match>, ff: &FightFile, fps: u32) -> Result<DivePicture, ContentError> {
    bf_content::build_dive_picture(m, ff, fps, Arts(art))
}

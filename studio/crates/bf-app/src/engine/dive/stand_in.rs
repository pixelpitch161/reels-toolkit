//! STAND-IN for the picture, the sound and the video of the new Stage Dive.
//!
//! The desk plays, judges and tells the new fights ([`bf_dive::record::Match`]) already. What draws them, scores them and
//! makes their video still takes the first version's match in this tree: the picture comes with Task 4 (`bf-content`'s
//! `build_dive_picture`), the soundtrack with Task 6 (`build_dive_soundtrack`, `dive_levels`, `dive_buses`) and the
//! video with Task 8 (`bf-export`'s `run_dive_job` and its checks). Until then each of these answers in words, and the
//! desk shows a card without pictures, a take that can't be played and a video that wasn't made.
//!
//! To take it away: [`picture`] is called by `frames.rs` and `take.rs`, [`sound`] by `take.rs`, [`run_dive_job`] by
//! `engine/jobs.rs` in place of `bf_export`'s, with the same arguments.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use bf_core::fightfile::FightFile;
use bf_dive::record::Match;
use bf_export::{ExportError, JobEvent, JobOpts};

use crate::model::take::{AudioTake, FrameSource, MusicView};

/// What is said where the picture, the sound or the video would be.
pub const NOT_YET: &str = "The new Stage Dive has no picture and sound in this version yet.";

/// The picture of a fight, drawn on demand (Task 4).
pub(crate) fn picture(_m: &Arc<Match>, _ff: &FightFile) -> Result<Arc<dyn FrameSource>, String> {
    Err(NOT_YET.to_string())
}

/// The soundtrack of a fight and what the Music screen shows of it (Task 6).
pub(crate) fn sound(_m: &Match, _ff: &FightFile) -> Result<(AudioTake, MusicView), String> {
    Err(NOT_YET.to_string())
}

/// The video of a fight (Task 8: `bf_export::run_dive_job` with this match).
pub(crate) fn run_dive_job(
    _ff: &FightFile,
    _m: Arc<Match>,
    _opts: &JobOpts,
    _on: &(dyn Fn(JobEvent) + Sync),
    _cancel: &AtomicBool,
) -> Result<PathBuf, ExportError> {
    Err(ExportError::Content(NOT_YET.to_string()))
}

//! The fight a Stage Dive's video is made of: the job's fight file played again from its seed. The job's events, progress,
//! cancel and output are boxing's ([`crate::engine::jobs`]).

use bf_core::fightfile::FightFile;
use bf_dive::record::Match;

use crate::engine::jobs::{NOT_MADE, not_made};
use crate::model::queue::{FailHint, JobUpdate};

/// The fight of seed `seed` under the Stage Dive `ff`, or why it has no video (as the job's failure).
pub(crate) fn fight(ff: &FightFile, seed: u64) -> Result<Match, JobUpdate> {
    let m = super::fight_of(ff, seed).map_err(|why| not_made(&format!("This fight can't be played: {why}")))?;
    if m.t_ko().is_none() {
        return Err(JobUpdate::Failed {
            headline: NOT_MADE.to_string(),
            detail: format!(
                "Seed {seed} has no winner before the video ends, so it has no video. Nothing was saved. Try another \
                 seed, then queue it again."
            ),
            hint: FailHint::OpenInSeeds,
        });
    }
    Ok(m)
}

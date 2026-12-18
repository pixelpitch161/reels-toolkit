//! The match a Stage Dive job renders: the job's fight file played again from its seed, recorded
//! ([`bf_content::dive_match`]), for `bf_export::run_dive_job`. The job's events, progress, cancel and output are
//! boxing's ([`crate::engine::jobs`]).

use bf_core::fightfile::FightFile;
use bf_stagedive::record::Match;

use crate::engine::jobs::{NOT_MADE, not_made};
use crate::model::queue::{FailHint, JobUpdate};

/// The match of seed `seed` under the Stage Dive `ff`, or why it has no video (as the job's failure).
pub(crate) fn fight(ff: &FightFile, seed: u64) -> Result<Match, JobUpdate> {
    let m = bf_content::dive_match(ff, seed).map_err(|e| not_made(&format!("This match cannot be played: {e}")))?;
    if m.winner.is_none() || m.t_ko.is_none() {
        return Err(JobUpdate::Failed {
            headline: NOT_MADE.to_string(),
            detail: format!(
                "Seed {seed} has no K.O. before the turns run out, so it has no video. Nothing was saved. Try \
                 another seed, then queue it again."
            ),
            hint: FailHint::OpenInSeeds,
        });
    }
    Ok(m)
}

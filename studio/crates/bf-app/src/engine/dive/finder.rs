//! The autopilot's finder for a Stage Dive: its match gets its dials ([`super::balance`]), and where its stage doesn't do,
//! the stage Balance offers, by itself. The find hands the match back as it was fought.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::balance::{Ask, judge, moved_to, with_dials};
use crate::model::draft::{DiveDraft, Draft};

/// How a find's Stage Dive balance ended when it found no match to fight.
#[derive(Debug, PartialEq)]
pub enum NotFair {
    /// The find was stopped.
    Stopped,
    /// It can't be made: why, as a sentence.
    Failed(String),
}

/// The match of `draft` with its dials, on the stage it has or, where that doesn't do, on the one offered. `go_on` waits
/// while finding is paused and gives the flag that cuts the test (a pause or a stop), or `None` once the find is stopped;
/// a test cut by a pause runs again from the start.
pub fn balance(draft: &Draft, go_on: &dyn Fn() -> Option<Arc<AtomicBool>>) -> Result<DiveDraft, NotFair> {
    let test = |draft: &Draft| loop {
        let Some(cut) = go_on() else {
            return Err(NotFair::Stopped);
        };
        let stop = || cut.load(Ordering::SeqCst);
        let judged = judge(draft, Ask::Dial, &stop);
        // paused or stopped: `go_on` says which
        if !stop() {
            return judged.map_err(NotFair::Failed);
        }
    };
    let found = test(draft)?;
    let Some(why) = found.trouble.clone() else {
        return Ok(with_dials(&draft.dive, &found));
    };
    let Some(stage) = found.offer else {
        return Err(NotFair::Failed(why));
    };
    let there = moved_to(draft, &stage);
    let found = test(&there)?;
    match found.trouble.clone() {
        None => Ok(with_dials(&there.dive, &found)),
        Some(why) => Err(NotFair::Failed(why)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::dive::teams_sample;
    use crate::engine::{test_engine, wait_for};
    use crate::model::shortlist::FilterSpec;
    use crate::model::stages::StageChoice;
    use crate::seam::{Command, Event};

    /// The finder handed a Stage Dive on a stage it doesn't fit on finds its fights on another by itself, and hands the
    /// match back with that stage and its dials: the seeds it found are fights of that match.
    #[test]
    fn a_find_takes_the_stage_that_works() {
        let mut draft = teams_sample();
        draft.dive.a_side = 4;
        draft.dive.stage = StageChoice::of_key("club");
        draft.dive.settle(1);
        let (engine, root) = test_engine();
        engine.send(Command::FindFights {
            run: 1,
            pair: 0,
            draft: draft.clone(),
            balance: true,
            filters: FilterSpec::default(),
            threads: 4,
            seeds: 512,
        });
        let end = wait_for(&engine, 300.0, |e| {
            matches!(
                e,
                Event::Found { .. } | Event::FindFailed { .. } | Event::FindStopped { .. }
            )
        });
        let Event::Found {
            dive: Some(dive), fits, ..
        } = end
        else {
            panic!("found: {end:?}");
        };
        assert_ne!(dive.stage, draft.dive.stage);
        assert!(dive.pace > 0.0 && dive.home.len() == 2);
        assert_eq!(dive.kind, draft.dive.kind);
        assert!(!fits.is_empty());
        draft.dive = *dive;
        let s = crate::engine::search::seeded(&draft, &FilterSpec::default()).expect("searchable");
        for f in &fits {
            let c = (s.fight)(f.seed).expect("fought");
            assert!(c.verdict.fits && c.verdict.score == f.score, "{f:?}");
        }
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_stopped_find_says_so() {
        assert_eq!(balance(&teams_sample(), &|| None), Err(NotFair::Stopped));
        let mut open = teams_sample();
        open.fighters[0] = "NOBODY".to_string();
        let go_on = || Some(Arc::new(AtomicBool::new(false)));
        assert!(matches!(balance(&open, &go_on), Err(NotFair::Failed(_))));
    }
}

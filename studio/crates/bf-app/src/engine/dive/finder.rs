//! The autopilot's finder for a Stage Dive draft (Task 21b): its balance step is Balance's test of the match
//! ([`super::balance::judge`]) with no step, since a find has no way to hand a changed match back (an unfair squad is
//! balanced on the desk). A fair match goes on to the search (`super::search`); an unfair one ends the find in
//! words.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bf_story::Halt;

use super::balance::{TESTS, judge};
use crate::engine::fill::Tests;
use crate::model::draft::Draft;

/// How a find's Stage Dive balance ended, when not fair.
#[derive(Debug, PartialEq)]
pub enum NotFair {
    /// The find was stopped.
    Stopped,
    /// It can't be made, or the test could not be played: why, as a sentence.
    Failed(String),
}

/// The test of `draft`'s match on `workers` threads. `go_on` waits while finding is paused and gives the flag that
/// cuts the test (a pause or a stop), or `None` once the find is stopped; a test cut by a pause runs again from the
/// start.
pub fn balance(draft: &Draft, workers: usize, go_on: &dyn Fn() -> Option<Arc<AtomicBool>>) -> Result<(), NotFair> {
    loop {
        let Some(cut) = go_on() else {
            return Err(NotFair::Stopped);
        };
        let tests = Tests {
            count: TESTS,
            workers,
            cancel: &cut,
        };
        match judge(draft, &tests, false) {
            // paused or stopped: `go_on` says which
            _ if cut.load(Ordering::SeqCst) => {}
            Ok(b) if b.fair => return Ok(()),
            Ok(b) => {
                let why = b.why.unwrap_or_else(|| "it isn't fair".to_string());
                return Err(NotFair::Failed(format!("Can't make as Stage Dive: {why}.")));
            }
            Err(Halt::Cancelled) => {}
            Err(Halt::Failed(words)) => return Err(NotFair::Failed(words)),
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_core::fightfile::Game;

    use super::*;
    use crate::engine::fill::offered;
    use crate::engine::tests::starting_draft;
    use crate::engine::{test_engine, wait_for};
    use crate::model::draft::Kind;
    use crate::model::shortlist::FilterSpec;
    use crate::seam::{Command, Event};

    /// The finder handed a Stage Dive draft finds Stage Dive fits: its balance is the fairness test (a fair one on
    /// one goes on to the search, every fit a Stage Dive fit); an unfair one ends the find as Can't make as Stage Dive.
    #[test]
    fn a_stage_dive_draft_finds_stage_dive_fits() {
        let cancel = AtomicBool::new(false);
        let tests = Tests {
            count: TESTS,
            workers: 4,
            cancel: &cancel,
        };
        let mut d = starting_draft();
        d.game = Game::StageDive;
        d.dive.kind = Kind::Duel;
        // a fair and an unfair one on one with the Flute, from the fighters with a Stage Dive row
        let (mut fair, mut unfair) = (None, None);
        for name in offered().into_iter().filter(|n| n != "FLUTE") {
            d.fighters[1] = name;
            let b = judge(&d, &tests, false).expect("judged");
            let slot = if b.fair { &mut fair } else { &mut unfair };
            slot.get_or_insert_with(|| d.clone());
            if fair.is_some() && unfair.is_some() {
                break;
            }
        }
        let (fair, unfair) = (fair.expect("a fair one on one"), unfair.expect("an unfair one"));
        let (engine, root) = test_engine();
        let find = |pair: usize, draft: &Draft| {
            engine.send(Command::FindFights {
                run: 1,
                pair,
                draft: draft.clone(),
                balance: true,
                filters: FilterSpec {
                    min_lead_changes: 0,
                    ..FilterSpec::default()
                },
                threads: 4,
                seeds: 1_024,
            });
        };
        let done = |e: &Event| {
            matches!(
                e,
                Event::Found { .. } | Event::FindFailed { .. } | Event::FindStopped { .. }
            )
        };
        find(0, &fair);
        let Event::Found { fits, checked, .. } = wait_for(&engine, 300.0, done) else {
            panic!("a fair one on one is found");
        };
        assert_eq!(checked, 1_024);
        let s = crate::engine::search::seeded(&fair).unwrap();
        for f in &fits {
            let c = (s.fight)(f.seed).unwrap();
            assert!(f.fits && c.verdict.fits && c.verdict.score == f.score, "{f:?}");
        }
        find(1, &unfair);
        let Event::FindFailed { pair, text, .. } = wait_for(&engine, 300.0, done) else {
            panic!("an unfair one on one can't be made");
        };
        assert_eq!(pair, 1);
        assert_eq!(
            text,
            "Can't make as Stage Dive: the one on one isn't fair, so the request waits for boxing or Bar Fight."
        );
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }
}

//! A Stage Dive request's health (Task 21b), and an autopilot pair's for each kind of match (Task 23c): the same test
//! as Balance ([`super::balance::judge`]; BL2's squad step is the desk's, so not taken) on the match, its auto fill's
//! places filled first, on the health lane's threads. Fair: `Event::DiveHealth` with the shares. Not
//! fair: `Event::HealthFailed` with why, so the request is Can't make. Stopped: `Event::HealthStopped`.

use std::sync::atomic::{AtomicBool, Ordering};

use bf_story::Halt;

use super::balance::{TESTS, judge};
use crate::engine::fill::{FILL_TESTS, Tests, needs_fill, places_for};
use crate::model::draft::Draft;
use crate::seam::Event;

/// The check of `pair`'s Stage Dive request, whose match is `draft`'s, on `workers` threads. An autopilot pair's kind
/// of match (Task 23c) has its places filled by its auto fill first (`fill::needs_fill`), as its videos will be.
pub fn check(pair: [String; 2], draft: &Draft, workers: usize, cancel: &AtomicBool) -> Event {
    let fill_tests = Tests {
        count: FILL_TESTS,
        workers,
        cancel,
    };
    let mut draft = draft.clone();
    if needs_fill(&draft) {
        match places_for(&draft, &fill_tests) {
            _ if cancel.load(Ordering::SeqCst) => return Event::HealthStopped { pair },
            Ok(places) => draft.dive.put_places(&places),
            Err(Halt::Cancelled) => return Event::HealthStopped { pair },
            Err(Halt::Failed(text)) => return Event::HealthFailed { pair, text },
        }
    }
    let tests = Tests {
        count: TESTS,
        workers,
        cancel,
    };
    // no BL2 step: a request is never squads, and an autopilot squad is made as it was tested
    match judge(&draft, &tests, false) {
        _ if cancel.load(Ordering::SeqCst) => Event::HealthStopped { pair },
        Ok(b) if b.fair => Event::DiveHealth { pair, shares: b.shares },
        Ok(b) => Event::HealthFailed {
            pair,
            text: reason(b.why.as_deref().unwrap_or("it isn't fair")),
        },
        Err(Halt::Cancelled) => Event::HealthStopped { pair },
        Err(Halt::Failed(text)) => Event::HealthFailed { pair, text },
    }
}

/// A request's Can't make reason from Balance's clause: "Not fair as Stage Dive: {why}."
pub fn reason(why: &str) -> String {
    format!("Not fair as Stage Dive: {why}.")
}

#[cfg(test)]
mod tests {
    use bf_core::fightfile::Game;

    use super::*;
    use crate::engine::tests::starting_draft;
    use crate::engine::{test_engine, wait_for};
    use crate::model::draft::{Kind, Place};
    use crate::seam::Command;

    /// A team request's match: FLUTE and OBOE vs TROMBONE and TUBA, its partners locked.
    fn team() -> Draft {
        let mut d = starting_draft();
        d.game = Game::StageDive;
        d.dive.kind = Kind::Pairs;
        let locked = |name: &str| Place {
            name: Some(name.to_string()),
            locked: true,
        };
        d.dive.places = vec![locked("OBOE"), locked("TUBA")];
        d
    }

    /// The engine checks a Stage Dive draft by Balance's test of its match: `DiveHealth` with Balance's shares when
    /// fair, else `HealthFailed` with why; never a boxing check of the pair.
    #[test]
    fn a_stage_dive_request_is_checked_by_its_match() {
        let (engine, root) = test_engine();
        let pair = ["FLUTE".to_string(), "TROMBONE".to_string()];
        engine.send(Command::CheckHealth {
            pair: pair.clone(),
            draft: team(),
        });
        let answer = wait_for(&engine, 120.0, |e| {
            assert!(!matches!(e, Event::Health { .. } | Event::Problem { .. }), "{e:?}");
            matches!(e, Event::DiveHealth { .. } | Event::HealthFailed { .. })
        });
        let cancel = AtomicBool::new(false);
        let tests = Tests {
            count: TESTS,
            workers: 1,
            cancel: &cancel,
        };
        let b = judge(&team(), &tests, false).expect("judged");
        match answer {
            Event::DiveHealth { pair: p, shares } => {
                assert!(b.fair);
                assert_eq!((p, shares), (pair, b.shares));
            }
            Event::HealthFailed { pair: p, text } => {
                assert!(!b.fair);
                assert_eq!((p, text), (pair, reason(b.why.as_deref().unwrap())));
            }
            other => panic!("{other:?}"),
        }
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    #[test]
    fn the_reason_reads_as_a_sentence() {
        assert_eq!(
            reason("the Free For All isn't fair until its places change"),
            "Not fair as Stage Dive: the Free For All isn't fair until its places change."
        );
    }
}

//! A Stage Dive request's health, and an autopilot row's: Balance of its match ([`super::balance`]). Where that finds
//! nothing wrong, `Event::DiveHealth` with how often each side wins; else `Event::HealthFailed` with what is.

use std::sync::atomic::{AtomicBool, Ordering};

use super::balance::{Ask, judge};
use crate::model::draft::Draft;
use crate::seam::Event;

/// The check of `pair`'s Stage Dive, whose match is `draft`'s.
pub fn check(pair: [String; 2], draft: &Draft, cancel: &AtomicBool) -> Event {
    let stop = || cancel.load(Ordering::SeqCst);
    match judge(draft, Ask::Dial, &stop) {
        _ if stop() => Event::HealthStopped { pair },
        Ok(b) => match b.trouble {
            None => Event::DiveHealth { pair, shares: b.shares },
            Some(text) => Event::HealthFailed { pair, text },
        },
        Err(text) => Event::HealthFailed { pair, text },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::dive::teams_sample;
    use crate::engine::{test_engine, wait_for};
    use crate::model::stages::StageChoice;
    use crate::seam::Command;

    /// The engine checks a Stage Dive draft by its own match, never by a boxing check of the pair.
    #[test]
    fn a_stage_dive_request_is_checked_by_its_match() {
        let (engine, root) = test_engine();
        let good = teams_sample();
        let mut bad = good.clone();
        bad.dive.a_side = 4;
        bad.dive.stage = StageChoice::of_key("club");
        bad.dive.settle(1);
        for (draft, fair) in [(good, true), (bad, false)] {
            let pair = draft.fighters.clone();
            engine.send(Command::CheckHealth {
                pair: pair.clone(),
                draft,
            });
            let answer = wait_for(&engine, 120.0, |e| {
                assert!(!matches!(e, Event::Health { .. } | Event::Problem { .. }), "{e:?}");
                matches!(e, Event::DiveHealth { .. } | Event::HealthFailed { .. })
            });
            match answer {
                Event::DiveHealth { pair: p, shares } if fair => assert_eq!((p, shares.len()), (pair, 2)),
                Event::HealthFailed { pair: p, text } if !fair => {
                    assert_eq!((p, text.as_str()), (pair, "This stage is too small for a 4 v 4."));
                }
                other => panic!("{other:?}"),
            }
        }
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_stopped_check_says_so() {
        let draft = teams_sample();
        let stopped = check(draft.fighters.clone(), &draft, &AtomicBool::new(true));
        assert!(matches!(stopped, Event::HealthStopped { .. }));
    }
}

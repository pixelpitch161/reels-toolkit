//! Request health (UF24): `CheckHealth` and `StopHealth`.
//!
//! The coordinator (`super`) routes these commands here. A check runs the same auto-balance as `AutoBalance`
//! (`balance.rs`) on the request's draft, from its handicap, on a thread of its own with its own cancel flag and on
//! half the engine's threads ([`health_workers`]), so it never touches a balance the owner started. It answers
//! once: `Event::Health` with the handicap found and the figures of its confirmation, `Event::HealthFailed` with a
//! sentence when the draft is no fight or the fight broke off (or the thread could not run), or
//! `Event::HealthStopped` when `StopHealth`, a newer check or the engine's end stopped it (within a fight or two).
//! The interface waits for that answer before it asks about the next pair.
//!
//! A Stage Dive draft (a request for two teams or many fighters, Task 21b) is checked by [`dive::health::check`]:
//! Balance's test of its match, `Event::DiveHealth` when fair, else `Event::HealthFailed` with why.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use bf_core::fightfile::Game;
use bf_story::Halt;

use super::balance::{failed, fight_of, stats_view, under};
use super::{Ctx, dive};
use crate::model::draft::Draft;
use crate::seam::{Command, Event};

/// What this handler keeps between commands: the cancel flag of the check running now, if any.
#[derive(Default)]
pub struct State {
    running: Option<Arc<AtomicBool>>,
}

/// The threads a check uses when the engine may use `workers`: half of them, at least 1.
pub fn health_workers(workers: usize) -> usize {
    (workers / 2).max(1)
}

/// Takes one command and returns at once; the check goes to its own thread (`Ctx::spawn`).
pub fn handle(state: &mut State, ctx: &Ctx, command: Command) {
    let (pair, draft) = match command {
        Command::CheckHealth { pair, draft } => (pair, draft),
        Command::StopHealth => {
            stop(state);
            return;
        }
        _ => return,
    };
    // A newer check stops the older one.
    stop(state);
    let cancel = ctx.cancel_flag();
    let flag = cancel.clone();
    let named = pair.clone();
    let started = ctx.spawn(
        "engine: health",
        "checking a request's health",
        move |ctx| ctx.emit(check(&ctx, pair, &draft, &flag)),
        move |text| Event::HealthFailed { pair: named, text },
    );
    if started {
        state.running = Some(cancel);
    }
}

/// Stops the check running now, if any.
fn stop(state: &mut State) {
    if let Some(flag) = state.running.take() {
        flag.store(true, Ordering::SeqCst);
    }
}

/// The check of `pair` and its answer.
fn check(ctx: &Ctx, pair: [String; 2], draft: &Draft, cancel: &AtomicBool) -> Event {
    // a Stage Dive request's match: Balance's test of it (`dive::health`)
    if draft.game == Game::StageDive {
        return dive::health::check(pair, draft, health_workers(ctx.workers()), cancel);
    }
    let t0 = Instant::now();
    let (base, sheet) = match fight_of(draft, "checked") {
        Ok(f) => f,
        Err(text) => return Event::HealthFailed { pair, text },
    };
    let setup_for = |h: [f64; 2], seed: u64| under(&base, h, seed);
    let workers = health_workers(ctx.workers());
    match bf_story::auto_balance(&setup_for, &sheet, draft.handicap, workers, &|_| {}, cancel) {
        Ok(found) => Event::Health {
            pair,
            handicap: found.handicap,
            stats: stats_view(&found.confirm, t0.elapsed().as_secs_f64()),
        },
        Err(Halt::Failed(_)) | Err(Halt::Cancelled) if cancel.load(Ordering::SeqCst) => Event::HealthStopped { pair },
        Err(Halt::Cancelled) => Event::HealthStopped { pair },
        Err(Halt::Failed(why)) => Event::HealthFailed {
            pair,
            text: failed("health check", &why),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::engine::tests::posted_draft;
    use crate::engine::{test_engine, wait_for};
    use crate::model::draft::Draft;
    use crate::seam::{Command, Event};

    fn pair() -> [String; 2] {
        ["FLUTE".to_string(), "TROMBONE".to_string()]
    }

    #[test]
    fn health_workers_are_half_and_at_least_one() {
        assert_eq!(health_workers(0), 1);
        assert_eq!(health_workers(1), 1);
        assert_eq!(health_workers(2), 1);
        assert_eq!(health_workers(3), 1);
        assert_eq!(health_workers(8), 4);
        assert_eq!(health_workers(15), 7);
    }

    #[test]
    fn a_stopped_check_says_so_and_the_next_one_runs() {
        let (engine, root) = test_engine();
        engine.send(Command::CheckHealth {
            pair: pair(),
            draft: posted_draft(),
        });
        engine.send(Command::StopHealth);
        let stopped = wait_for(&engine, 30.0, |e| {
            assert!(!matches!(e, Event::Health { .. } | Event::Problem { .. }), "{e:?}");
            matches!(e, Event::HealthStopped { .. } | Event::HealthFailed { .. })
        });
        assert!(
            matches!(&stopped, Event::HealthStopped { pair: p } if *p == pair()),
            "{stopped:?}"
        );
        // A check that cannot be fought says why, as words.
        engine.send(Command::CheckHealth {
            pair: pair(),
            draft: Draft {
                handicap: [0.0, 1.0],
                ..posted_draft()
            },
        });
        let started = Instant::now();
        let Event::HealthFailed { pair: p, text } = wait_for(&engine, 10.0, |e| {
            matches!(e, Event::HealthFailed { .. } | Event::Problem { .. })
        }) else {
            panic!("a check that cannot run is answered HealthFailed")
        };
        assert_eq!(p, pair());
        assert!(
            text.ends_with("each fighter's handicap must be a number above 0."),
            "{text}"
        );
        assert!(started.elapsed() < Duration::from_secs(10));
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }
}

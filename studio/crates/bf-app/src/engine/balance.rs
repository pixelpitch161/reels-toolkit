//! Balancing: `AutoBalance`, `Measure` and `StopBalance`.
//!
//! The coordinator (`super`) routes these commands here. Both kinds of work run on a thread of their own:
//!
//! - `AutoBalance` runs `bf_story::auto_balance_by` from the draft's handicap for the draft's game ([`Fought`]),
//!   sends `BalanceProgress` after each of its measurements (boxing: 28 steps and the confirmation, 29; a Bar Fight:
//!   42 steps, the confirmation and six measurements of its pick, 49), then `Balanced` with the handicap found and the
//!   figures of its confirmation;
//! - `Measure` fights the draft's handicap as it stands on the confirmation seeds (3,000 from
//!   `BALANCE_SEED0 + CONFIRM_OFFSET`), the same fights a balance run is confirmed on, and sends `Measured`.
//!
//! **Each game its own.** A boxing fight is fought by `bf_sim` and judged against its beat sheet, for boxing's
//! target, exactly as `bf_story::auto_balance` and `bf_story::stats_until` fight it; a Bar Fight by `bf_barfight`,
//! judged against Bar Fight's beat sheet (`bf_story::fight_bar`), for Bar Fight's target at its clock
//! (`bf_story::bar_balance_target`: half the wins and the mean K.O. at the K.O. turns' time, in the band at 40 to
//! 60 % and within a bar of it). The Balance screen's Fair is the win share alone, 40 to 60 %, in either game. A
//! Stage Dive has two dials in place of the handicap, which its `AutoBalance` finds and its `Measure` tries out
//! (`dive::balance`).
//!
//! Only one of them runs at a time: a newer `AutoBalance` or `Measure`, or `StopBalance`, sets the running one's
//! cancel flag. The engine tests it before every fight, so a stopped run ends within a fight or two (well under a
//! second), and a stopped run sends nothing more: the flag is checked right before each event. Nothing restarts a
//! stopped run: only a new command starts one.
//!
//! The worker count is read once, when the work starts (`Ctx::workers`); the figures do not depend on it.
//!
//! A run that cannot be made (the draft is no fight, a handicap that is not a number above 0, a fight that broke
//! off) sends `Event::BalanceFailed` for its generation with a plain sentence; so does a panic on the worker. The
//! interface then shows the run as ended (ruling M2-R29).

use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use bf_core::fightfile::{FightFile, Game};
use bf_sim::{Setup, SimError};
use bf_story::balance::CONFIRM_OFFSET;
use bf_story::{
    BALANCE_SEED0, BalancePlan, BalanceProgress, BalanceResult, BalanceTarget, BarSheet, BeatSheet, Candidate, Halt,
    Stats,
};

use super::dive::balance::Ask;
use super::{Ctx, convert, dive};
use crate::model::Gen;
use crate::model::balance::BalanceStats;
use crate::model::draft::Draft;
use crate::seam::{Command, Event};

/// What this handler keeps between commands: the cancel flag of the run going now, if any.
#[derive(Default)]
pub struct State {
    running: Option<Arc<AtomicBool>>,
}

/// The two kinds of work.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Work {
    Balance,
    Measure,
}

/// Takes one command and returns at once; long work goes to its own thread (`Ctx::spawn`).
pub fn handle(state: &mut State, ctx: &Ctx, command: Command) {
    let (work, r#gen, draft) = match command {
        Command::AutoBalance { r#gen, draft } => (Work::Balance, r#gen, draft),
        Command::Measure { r#gen, draft } => (Work::Measure, r#gen, draft),
        Command::StopBalance => {
            stop(state);
            return;
        }
        _ => return,
    };
    // A newer request stops the older one, whether or not the newer one starts.
    stop(state);
    let cancel = ctx.cancel_flag();
    let flag = cancel.clone();
    let (name, what) = match work {
        Work::Balance => ("engine: balance", "balancing the fight"),
        Work::Measure => ("engine: measure", "measuring the handicap"),
    };
    let started = ctx.spawn(
        name,
        what,
        move |ctx| match work {
            // a Stage Dive has dials in place of a handicap (`dive::balance`)
            Work::Balance if draft.game == Game::StageDive => dive::balance::run(&ctx, r#gen, &draft, &flag, Ask::Dial),
            Work::Measure if draft.game == Game::StageDive => dive::balance::run(&ctx, r#gen, &draft, &flag, Ask::Keep),
            Work::Balance => balance(&ctx, r#gen, &draft, &flag),
            Work::Measure => measure(&ctx, r#gen, &draft, &flag),
        },
        move |text| Event::BalanceFailed { r#gen, text },
    );
    if started {
        state.running = Some(cancel);
    }
}

/// Stops the run going now, if any.
fn stop(state: &mut State) {
    if let Some(flag) = state.running.take() {
        flag.store(true, Ordering::SeqCst);
    }
}

/// The confirmation seeds: 3,000 from `BALANCE_SEED0 + CONFIRM_OFFSET`, which no balance step and no search uses.
fn confirm_seeds() -> Range<u64> {
    let from = BALANCE_SEED0 + CONFIRM_OFFSET;
    from..from + BalancePlan::default().confirm_seeds
}

/// The figures of a set of fights as the Balance screen shows them, with the seconds the run took.
///
/// `Stats::win_share` is already the left fighter's share of decided fights. The histogram's 28 bins are copied as
/// they are (K.O.s before 30 s or from 58 s on are in no bin). A time that is not a number above 0 counts as 0.
pub fn stats_view(s: &Stats, seconds: f64) -> BalanceStats {
    BalanceStats {
        fights: u32::try_from(s.n).unwrap_or(u32::MAX),
        win_share: s.win_share,
        ko_median: s.ko_median,
        ko_p10: s.ko_p10,
        ko_p90: s.ko_p90,
        no_ko_share: s.no_ko_share,
        lead_changes_mean: s.lead_changes_mean,
        fit_rate: s.fit_rate,
        ko_hist: s.ko_hist.to_vec(),
        seconds: if seconds.is_finite() { seconds.max(0.0) } else { 0.0 },
    }
}

/// Sends `e` unless the run was stopped.
fn send(ctx: &Ctx, cancel: &AtomicBool, e: Event) {
    if !cancel.load(Ordering::SeqCst) {
        ctx.emit(e);
    }
}

/// A fight of either game as balancing, measuring, the health check, the search and the finder fight it: its set-up
/// at seed 0 and the beat sheet its fights are judged against.
pub(crate) enum Fought {
    /// A boxing fight, fought by `bf_sim` and judged against its beat sheet (`bf_story::fight`). Its set-up is boxed:
    /// inline it made this variant about 250 bytes bigger than the Bar Fight's (clippy's `large_enum_variant`).
    Boxing {
        base: Box<Setup<'static>>,
        sheet: BeatSheet,
    },
    /// A Bar Fight, played by `bf_barfight` and judged against Bar Fight's beat sheet (`bf_story::fight_bar`).
    BarFight { base: bf_barfight::Setup, sheet: BarSheet },
}

impl Fought {
    /// The fight of the fight file `ff` at seed 0, by its game. A Bar Fight is judged against `bar_sheet`; `refused`
    /// says in words why the engine refuses a boxing set-up, and a fight file that cannot be a Bar Fight is said in
    /// [`convert::bar_problem`]'s words.
    pub(crate) fn of_file(
        ff: &FightFile,
        bar_sheet: BarSheet,
        refused: impl FnOnce(&SimError) -> String,
    ) -> Result<Fought, String> {
        match ff.game {
            Game::Boxing => {
                let base = bf_sim::setup_from(ff, bf_content::roster(), 0).map_err(|e| refused(&e))?;
                let sheet = BeatSheet::for_fight(base.fighters, ff.bold()).shown_hp(ff.hp_shown());
                Ok(Fought::Boxing {
                    base: Box::new(base),
                    sheet,
                })
            }
            Game::BarFight => {
                let base = bf_barfight::Setup::from_fight_file(ff, 0).map_err(|e| convert::bar_problem(&e))?;
                Ok(Fought::BarFight { base, sheet: bar_sheet })
            }
            // never asked for: a Stage Dive's Balance, finder and health are its own (`dive`)
            Game::StageDive => Err(convert::plain(
                &"a Stage Dive has no handicap, so its dials are set instead",
            )),
        }
    }

    /// The fight of `seed` under handicap `h` (left side first): only the handicap and the seed change. Boxing's is
    /// the fight `bf_story::auto_balance` and `bf_story::stats_until` fight ([`under`]), so its figures are theirs.
    pub(crate) fn under(&self, h: [f64; 2], seed: u64) -> Result<Candidate, String> {
        match self {
            Fought::Boxing { base, sheet } => bf_story::fight(&under(base, h, seed), sheet).map_err(|e| e.to_string()),
            Fought::BarFight { base, sheet } => bf_story::fight_bar(
                &bf_barfight::Setup {
                    seed,
                    handicap: h,
                    ..base.clone()
                },
                sheet,
            ),
        }
    }

    /// What a balance of it aims at: boxing's target, or Bar Fight's at the match's clock.
    pub(crate) fn target(&self) -> BalanceTarget {
        match self {
            Fought::Boxing { .. } => BalanceTarget::BOXING,
            Fought::BarFight { base, .. } => bf_story::bar_balance_target(&base.clock),
        }
    }

    /// Its auto-balance with `plan` from `start`, as `AutoBalance` runs it (`BalancePlan::default()`): for boxing
    /// exactly `bf_story::auto_balance`.
    pub(crate) fn balance(
        &self,
        plan: &BalancePlan,
        start: [f64; 2],
        workers: usize,
        progress: &(dyn Fn(BalanceProgress) + Sync),
        cancel: &AtomicBool,
    ) -> Result<BalanceResult, Halt> {
        let fight = |h: [f64; 2], seed: u64| self.under(h, seed);
        bf_story::auto_balance_by(plan, &self.target(), &fight, start, workers, progress, cancel)
    }

    /// The figures of its fights of `seeds` under handicap `h`: for boxing exactly `bf_story::stats_until`.
    pub(crate) fn stats(
        &self,
        h: [f64; 2],
        seeds: Range<u64>,
        workers: usize,
        cancel: &AtomicBool,
    ) -> Result<Stats, Halt> {
        bf_story::stats_by(&|seed| self.under(h, seed), seeds, workers, cancel)
    }
}

/// The fight of the draft by its game, as `bf-cli`'s `balance` builds it (a Bar Fight judged against the design's
/// beat sheet); or why there is none, as a sentence.
pub(super) fn fight_of(draft: &Draft, what: &str) -> Result<Fought, String> {
    if !draft.handicap.iter().all(|x| x.is_finite() && *x > 0.0) {
        return Err(format!(
            "This handicap cannot be {what}: each fighter's handicap must be a number above 0."
        ));
    }
    let ff = convert::fight_file(draft)?;
    Fought::of_file(&ff, BarSheet::new(), |e| {
        convert::plain(&format!("this fight cannot be {what}: {e}"))
    })
}

/// The boxing fight of `seed` under handicap `h`: only the damage handicap and the seed change.
pub(super) fn under(base: &Setup<'static>, h: [f64; 2], seed: u64) -> Setup<'static> {
    let mut s = Setup { seed, ..base.clone() };
    s.rules.dmg_side = Some(h);
    s
}

/// Why a run that was not stopped gave no figures, as a sentence.
pub(super) fn failed(what: &str, why: &str) -> String {
    convert::plain(&format!("the {what} could not finish: {why}"))
}

fn balance(ctx: &Ctx, r#gen: Gen, draft: &Draft, cancel: &AtomicBool) {
    let t0 = Instant::now();
    let fought = match fight_of(draft, "balanced") {
        Ok(f) => f,
        Err(text) => return send(ctx, cancel, Event::BalanceFailed { r#gen, text }),
    };
    let progress = |p: BalanceProgress| {
        send(
            ctx,
            cancel,
            Event::BalanceProgress {
                r#gen,
                done: u32::try_from(p.done).unwrap_or(u32::MAX),
                total: u32::try_from(p.total).unwrap_or(u32::MAX),
            },
        );
    };
    match fought.balance(
        &BalancePlan::default(),
        draft.handicap,
        ctx.workers(),
        &progress,
        cancel,
    ) {
        Ok(found) => send(
            ctx,
            cancel,
            Event::Balanced {
                r#gen,
                handicap: found.handicap,
                stats: stats_view(&found.confirm, t0.elapsed().as_secs_f64()),
            },
        ),
        Err(Halt::Cancelled) => {}
        Err(Halt::Failed(why)) => send(
            ctx,
            cancel,
            Event::BalanceFailed {
                r#gen,
                text: failed("balance", &why),
            },
        ),
    }
}

fn measure(ctx: &Ctx, r#gen: Gen, draft: &Draft, cancel: &AtomicBool) {
    let t0 = Instant::now();
    let fought = match fight_of(draft, "measured") {
        Ok(f) => f,
        Err(text) => return send(ctx, cancel, Event::BalanceFailed { r#gen, text }),
    };
    match fought.stats(draft.handicap, confirm_seeds(), ctx.workers(), cancel) {
        Ok(s) => send(
            ctx,
            cancel,
            Event::Measured {
                r#gen,
                stats: stats_view(&s, t0.elapsed().as_secs_f64()),
            },
        ),
        Err(Halt::Cancelled) => {}
        Err(Halt::Failed(why)) => send(
            ctx,
            cancel,
            Event::BalanceFailed {
                r#gen,
                text: failed("measurement", &why),
            },
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::engine::tests::posted_draft;
    use crate::engine::{test_engine, wait_for};
    use crate::seam::EngineHandle;

    /// Every event that arrives within `seconds`, polling every 10 ms (for "nothing more comes").
    fn events_for(handle: &EngineHandle, seconds: f64) -> Vec<Event> {
        let until = Instant::now() + Duration::from_secs_f64(seconds);
        let mut seen = Vec::new();
        while Instant::now() < until {
            while let Some(e) = handle.poll() {
                seen.push(e);
            }
            thread::sleep(Duration::from_millis(10));
        }
        seen
    }

    fn is_balance_event(e: &Event) -> bool {
        matches!(
            e,
            Event::BalanceProgress { .. } | Event::Balanced { .. } | Event::Measured { .. }
        )
    }

    fn draft_with(handicap: [f64; 2]) -> Draft {
        Draft {
            handicap,
            ..posted_draft()
        }
    }

    #[test]
    fn stats_view_carries_every_number() {
        let mut ko_hist = [0u32; bf_story::KO_BINS];
        for (i, b) in ko_hist.iter_mut().enumerate() {
            *b = 3 * i as u32 + 1;
        }
        let s = Stats {
            n: 3_000,
            decided: 2_950,
            win_share: 0.47,
            ko_median: 50.6,
            // not on the Balance screen, which shows boxing's median
            ko_mean: 51.9,
            ko_p10: 44.2,
            ko_p90: 56.9,
            no_ko_share: 0.0167,
            lead_changes_mean: 2.6,
            fit_rate: 0.08,
            ko_hist,
        };
        let v = stats_view(&s, 1.4);
        assert_eq!(
            v,
            BalanceStats {
                fights: 3_000,
                win_share: 0.47,
                ko_median: 50.6,
                ko_p10: 44.2,
                ko_p90: 56.9,
                no_ko_share: 0.0167,
                lead_changes_mean: 2.6,
                fit_rate: 0.08,
                ko_hist: ko_hist.to_vec(),
                seconds: 1.4,
            }
        );
        assert_eq!(v.ko_hist.len(), 28);
        // no time on screen is negative or not a number
        assert_eq!(stats_view(&s, f64::NAN).seconds, 0.0);
        assert_eq!(stats_view(&s, -1.0).seconds, 0.0);
    }

    #[test]
    fn the_confirmation_seeds_are_the_balances() {
        let seeds = confirm_seeds();
        assert_eq!(seeds.start, (1 << 40) + 1_000_000);
        assert_eq!(seeds.end - seeds.start, 3_000);
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::"
    )]
    fn the_episodes_handicap_measures_in_range() {
        let (engine, root) = test_engine();
        engine.send(Command::Measure {
            r#gen: 3,
            draft: draft_with([2.0, 0.4]),
        });
        let Event::Measured { r#gen, stats } = wait_for(&engine, 120.0, |e| {
            assert!(
                !matches!(e, Event::Problem { .. } | Event::BalanceFailed { .. }),
                "{e:?}"
            );
            matches!(e, Event::Measured { .. })
        }) else {
            unreachable!()
        };
        eprintln!("measure: {:.2} s, {stats:?}", stats.seconds);
        assert_eq!(r#gen, 3);
        assert_eq!(stats.fights, 3_000);
        assert!(stats.in_range(), "{stats:?}");
        assert_eq!(stats.ko_hist.len(), 28);
        assert!(stats.seconds > 0.0);
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::"
    )]
    fn auto_balance_reports_and_lands() {
        let (engine, root) = test_engine();
        engine.send(Command::AutoBalance {
            r#gen: 5,
            draft: draft_with([1.0, 1.0]),
        });
        let progress = RefCell::new(Vec::new());
        let Event::Balanced { r#gen, handicap, stats } = wait_for(&engine, 300.0, |e| {
            assert!(
                !matches!(e, Event::Problem { .. } | Event::BalanceFailed { .. }),
                "{e:?}"
            );
            if let Event::BalanceProgress { r#gen, done, total } = e {
                assert_eq!(*r#gen, 5);
                progress.borrow_mut().push((*done, *total));
            }
            matches!(e, Event::Balanced { .. })
        }) else {
            unreachable!()
        };
        eprintln!("auto-balance: {:.2} s, {handicap:?}, {stats:?}", stats.seconds);
        let progress = progress.into_inner();
        assert!(!progress.is_empty());
        assert!(progress.iter().all(|&(_, total)| total == 29), "{progress:?}");
        assert!(progress.windows(2).all(|w| w[0].0 < w[1].0), "{progress:?}");
        assert_eq!(progress.last(), Some(&(29, 29)));
        assert_eq!(r#gen, 5);
        assert_eq!(stats.fights, 3_000);
        assert!(stats.in_range(), "{stats:?}");
        let ratio = handicap[0] / handicap[1];
        assert!((2.5..=10.0).contains(&ratio), "{handicap:?}");
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::"
    )]
    fn a_newer_request_silences_the_older() {
        let (engine, root) = test_engine();
        engine.send(Command::AutoBalance {
            r#gen: 1,
            draft: draft_with([1.0, 1.0]),
        });
        engine.send(Command::Measure {
            r#gen: 2,
            draft: draft_with([2.0, 0.4]),
        });
        wait_for(&engine, 120.0, |e| {
            assert!(
                !matches!(e, Event::Problem { .. } | Event::BalanceFailed { .. }),
                "{e:?}"
            );
            assert!(!matches!(e, Event::Balanced { .. }), "the older run answered");
            matches!(e, Event::Measured { r#gen: 2, .. })
        });
        for e in events_for(&engine, 3.0) {
            assert!(!is_balance_event(&e), "a late answer: {e:?}");
        }
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::"
    )]
    fn stop_silences_it() {
        let (engine, root) = test_engine();
        engine.send(Command::AutoBalance {
            r#gen: 1,
            draft: draft_with([1.0, 1.0]),
        });
        wait_for(&engine, 120.0, |e| matches!(e, Event::BalanceProgress { .. }));
        engine.send(Command::StopBalance);
        // what was already on its way may still arrive; after that, nothing more (a step takes well under 4 s)
        let _ = events_for(&engine, 1.0);
        for e in events_for(&engine, 4.0) {
            assert!(!is_balance_event(&e), "the stopped run answered: {e:?}");
        }
        // the handler takes the next request as usual
        engine.send(Command::Measure {
            r#gen: 2,
            draft: draft_with([2.0, 0.4]),
        });
        wait_for(&engine, 120.0, |e| matches!(e, Event::Measured { r#gen: 2, .. }));
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    #[test]
    fn a_handicap_that_cannot_fight_ends_the_run_in_words() {
        let (engine, root) = test_engine();
        engine.send(Command::Measure {
            r#gen: 1,
            draft: draft_with([0.0, 1.0]),
        });
        let failed = |e: &Event| matches!(e, Event::BalanceFailed { .. } | Event::Problem { .. });
        let Event::BalanceFailed { r#gen, text } = wait_for(&engine, 10.0, failed) else {
            panic!("a failed run is answered BalanceFailed, not Problem");
        };
        assert_eq!(r#gen, 1);
        assert_eq!(
            text,
            "This handicap cannot be measured: each fighter's handicap must be a number above 0."
        );
        engine.send(Command::AutoBalance {
            r#gen: 2,
            draft: draft_with([1.0, f64::INFINITY]),
        });
        let Event::BalanceFailed { r#gen, text } = wait_for(&engine, 10.0, failed) else {
            panic!("a failed run is answered BalanceFailed, not Problem");
        };
        assert_eq!(r#gen, 2);
        assert_eq!(
            text,
            "This handicap cannot be balanced: each fighter's handicap must be a number above 0."
        );
        // a draft that is no fight at all ends the run the same way
        let mut lost = draft_with([1.0, 1.0]);
        lost.fighters[1] = "FLUTE".to_string(); // every pair of two kit fighters has music now; a mirror has none
        engine.send(Command::AutoBalance { r#gen: 3, draft: lost });
        let Event::BalanceFailed { r#gen, text } = wait_for(&engine, 10.0, failed) else {
            panic!("a failed run is answered BalanceFailed, not Problem");
        };
        assert_eq!(
            (r#gen, text.as_str()),
            (3, "No music is written for Flute vs Flute yet.")
        );
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    /// The sample Bar Fight at an even handicap.
    fn bar_even() -> Draft {
        Draft {
            handicap: [1.0, 1.0],
            ..crate::engine::tests::bar_draft()
        }
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::"
    )]
    fn bar_balance_runs() {
        // a small plan: two halvings a round on 40 matches a step, confirmed on 200 matches
        let plan = BalancePlan {
            eval_seeds: 40,
            steps: 2,
            confirm_seeds: 200,
        };
        let d = bar_even();
        let fought = fight_of(&d, "balanced").expect("a Bar Fight");
        let Fought::BarFight { base, .. } = &fought else {
            panic!("a Bar Fight is balanced as one");
        };
        assert_eq!(fought.target(), bf_story::bar_balance_target(&base.clock));
        let steps = std::sync::Mutex::new(Vec::new());
        let progress = |p: BalanceProgress| steps.lock().expect("the steps").push((p.done, p.total));
        let cancel = AtomicBool::new(false);
        let found = fought
            .balance(&plan, d.handicap, 4, &progress, &cancel)
            .expect("a balance");
        let steps = steps.into_inner().expect("the steps");
        // six rounds of two steps, the confirmation and up to six measurements of its pick (ruling R44)
        assert!(steps.iter().all(|&(_, total)| total == 6 * 2 + 1 + 6), "{steps:?}");
        assert_eq!(found.confirm.n, 200);
        assert!(found.handicap.iter().all(|h| h.is_finite() && *h > 0.0), "{found:?}");
        // the balance `bf-cli` makes of the file: `auto_balance_by` with Bar Fight's own fight and target
        let fight = |h: [f64; 2], seed: u64| {
            bf_story::fight_bar(
                &bf_barfight::Setup {
                    seed,
                    handicap: h,
                    ..base.clone()
                },
                &bf_story::BarSheet::new(),
            )
        };
        let target = bf_story::bar_balance_target(&base.clock);
        let cli =
            bf_story::auto_balance_by(&plan, &target, &fight, d.handicap, 4, &|_| {}, &cancel).expect("a balance");
        assert_eq!(found.handicap, cli.handicap);
        assert_eq!(stats_view(&found.confirm, 0.0), stats_view(&cli.confirm, 0.0));
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::"
    )]
    fn a_bar_fight_is_balanced_and_measured_as_one() {
        let (engine, root) = test_engine();
        let d = bar_even();
        engine.send(Command::AutoBalance {
            r#gen: 2,
            draft: d.clone(),
        });
        let progress = RefCell::new(Vec::new());
        let Event::Balanced { handicap, stats, .. } = wait_for(&engine, 300.0, |e| {
            assert!(
                !matches!(e, Event::Problem { .. } | Event::BalanceFailed { .. }),
                "{e:?}"
            );
            if let Event::BalanceProgress { done, total, .. } = e {
                // Bar Fight's six rounds of seven steps, the confirmation and up to six measurements of its pick
                assert_eq!(*total, 49, "{e:?}");
                progress.borrow_mut().push((*done, *total));
            }
            matches!(e, Event::Balanced { .. })
        }) else {
            unreachable!()
        };
        eprintln!(
            "Bar Fight auto-balance: {:.2} s, {handicap:?}, {stats:?}",
            stats.seconds
        );
        let progress = progress.into_inner();
        assert!(progress.windows(2).all(|w| w[0].0 < w[1].0), "{progress:?}");
        assert_eq!(stats.fights, 3_000);
        // the handicap found, measured: the figures of Bar Fight's own matches on the confirmation seeds
        engine.send(Command::Measure {
            r#gen: 3,
            draft: Draft { handicap, ..d },
        });
        let Event::Measured { stats: measured, .. } = wait_for(&engine, 120.0, |e| matches!(e, Event::Measured { .. }))
        else {
            unreachable!()
        };
        let ff = convert::fight_file(&bar_even()).expect("a fight file");
        let base = bf_barfight::Setup::from_fight_file(&ff, 0).expect("a Bar Fight");
        let sheet = bf_story::BarSheet::new();
        let fight = |seed: u64| {
            bf_story::fight_bar(
                &bf_barfight::Setup {
                    seed,
                    handicap,
                    ..base.clone()
                },
                &sheet,
            )
        };
        let own = bf_story::stats_by(&fight, confirm_seeds(), 4, &AtomicBool::new(false)).expect("the figures");
        assert_eq!(
            BalanceStats {
                seconds: 0.0,
                ..measured
            },
            stats_view(&own, 0.0)
        );
        assert_eq!(BalanceStats { seconds: 0.0, ..stats }, stats_view(&own, 0.0));
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }
}

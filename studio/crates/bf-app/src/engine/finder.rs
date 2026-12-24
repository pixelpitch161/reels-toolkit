//! The autopilot's finding lane (UR3): `FindFights`, `PauseFinding`, `StopFinding` and `PlanCard`.
//!
//! **One find at a time**, on a thread of its own with its own stop flag and on the threads the command names (the
//! plan's "Finding" slider; half the engine's threads by default), beside any other work, as the health lane (`health.rs`) checks a pair. A newer
//! `FindFights` stops the older one, which answers `FindStopped`; the newer waits (up to `STOP_WAIT`) for that
//! answer before it starts, so nothing of the older comes after the newer's first event.
//!
//! **A find.** With `balance`, the auto-balance runs first from the draft's handicap (`FindProgress { step:
//! Balance }` after each measurement), else the draft's handicap stands and `Found.stats` is `None`. Then the
//! search: it starts from the cached shortlist of the same search key (the desk's cache: its seeds are fought again,
//! as the desk's search resumes) and runs `bf_story::search` a [`CHUNK`] at a time until the command's seeds are
//! checked (the plan's other slider, [`FIND_SEEDS`] by default), with `FindProgress { step: Search, done: fits, total: checked }`
//! after each chunk. It saves the cache when it ends (never over a cache that got further). `Found.fits` are the
//! rows the desk's list shows with these filters ([`search::rows`], `show_outside` off), best first, every one
//! found (no cap: the owner, Dec 18, 2026, "the autopilot still stops at 60"); its captions are the app's own for the pair, as `DescribeFight` drafts them.
//!
//! **Pausing.** `PauseFinding(true)` cuts a running balance (it runs again from the start when the find goes on) or
//! the running chunk (what it checked is kept, so nothing is lost), and the find waits; `PauseFinding(false)` lets
//! it go on. The pause outlives the find: a find asked for while paused waits from the start. `StopFinding` ends the
//! find (`FindStopped`). A draft that is no fight answers `FindFailed` in words.
//!
//! **A Stage Dive** gets its dials instead of a handicap, and another stage where its own doesn't do
//! (`dive::finder::balance`, paused and stopped as the balance is); `Found.dive` hands the match back for its video.
//!
//! **Plan cards.** `PlanCard` is answered on a thread of its own with the pair's title card, made as `DescribeFight`
//! makes it (`None` when the draft is no fight).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use bf_core::fightfile::Game;
use bf_story::{BalancePlan, BalanceProgress, Halt, SearchEnd, SearchOpts};

use super::balance::{failed, fight_of, stats_view};
use super::search::{
    APP_VERSION, CHUNK, Seeded, applied, cached_of, failed_sentence, fresher_than_disk, refight, rows, seeded, sound,
};
use super::{Ctx, STOP_WAIT, content, convert, dive, lock};
use crate::model::balance::BalanceStats;
use crate::model::draft::{DiveDraft, Draft};
use crate::model::shortlist::FilterSpec;
use crate::model::take::Frame;
use crate::seam::{Command, Event, FindStep, IntroPlan};
use crate::store::shortlist_cache::{load_shortlist, save_shortlist};

/// The seeds a find checks by default (from seed 1, the cached ones included).
pub const FIND_SEEDS: u64 = 8_192;

/// How hard a find works: its threads and the seeds it checks.
#[derive(Clone, Copy)]
struct Limits {
    threads: usize,
    seeds: u64,
}
/// How often a paused find looks at its stop flag (the engine's ending sets it without waking the find).
const PAUSE_LOOK: Duration = Duration::from_millis(50);

/// What the handler and a find's worker share: whether finding is paused, and the flag that cuts the balance or the
/// chunk running now.
#[derive(Default)]
struct Control {
    paused: bool,
    cut: Option<Arc<AtomicBool>>,
}

/// The find running (or last run).
struct Find {
    stop: Arc<AtomicBool>,
    control: Arc<(Mutex<Control>, Condvar)>,
    /// Set by the worker as it ends (even by a panic).
    done: Arc<AtomicBool>,
}

impl Find {
    /// Ends it: the stop flag, then whatever runs is cut and a waiting worker woken.
    fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        let (control, bell) = &*self.control;
        if let Some(cut) = &lock(control).cut {
            cut.store(true, Ordering::SeqCst);
        }
        bell.notify_all();
    }

    /// Holds it (`true`: what runs is cut and it waits) or lets it go on.
    fn pause(&self, paused: bool) {
        let (control, bell) = &*self.control;
        let mut c = lock(control);
        c.paused = paused;
        if paused && let Some(cut) = &c.cut {
            cut.store(true, Ordering::SeqCst);
        }
        bell.notify_all();
    }
}

/// What the finding lane keeps between commands: the newest find, and whether finding is paused.
#[derive(Default)]
pub struct State {
    find: Option<Find>,
    paused: bool,
}

/// Takes one of the finding lane's commands and returns at once.
pub fn handle(state: &mut State, ctx: &Ctx, command: Command) {
    match command {
        Command::FindFights {
            run,
            pair,
            draft,
            balance,
            filters,
            threads,
            seeds,
        } => start(
            state,
            ctx,
            run,
            pair,
            draft,
            balance,
            filters,
            Limits { threads, seeds },
        ),
        Command::PauseFinding(paused) => {
            state.paused = paused;
            if let Some(find) = &state.find {
                find.pause(paused);
            }
        }
        Command::StopFinding => {
            if let Some(find) = &state.find {
                find.stop();
            }
        }
        Command::PlanCard {
            key,
            draft,
            rematch,
            intro,
        } => {
            ctx.spawn(
                "engine: plan card",
                "drawing the pair's title card",
                move |ctx| {
                    ctx.emit(Event::PlanCard {
                        key,
                        frame: plan_card(&draft, rematch, &intro),
                    });
                },
                move |_| Event::PlanCard { key, frame: None },
            );
        }
        _ => {}
    }
}

/// The title card of `draft` in its game, as `DescribeFight` draws it; `None` when the draft is no fight.
fn plan_card(draft: &Draft, rematch: bool, intro: &IntroPlan) -> Option<Frame> {
    let ff = convert::build(draft).ok()?;
    content::title_card(&convert::with_intro(&ff, intro), rematch).map(|img| Frame {
        w: u32::try_from(img.w).unwrap_or(u32::MAX),
        h: u32::try_from(img.h).unwrap_or(u32::MAX),
        rgb: Arc::from(img.data),
    })
}

/// Starts the find of pair `pair` of run `run`, stopping the one before it.
#[allow(clippy::too_many_arguments)]
fn start(
    state: &mut State,
    ctx: &Ctx,
    run: u64,
    pair: usize,
    draft: Draft,
    balance: bool,
    filters: FilterSpec,
    limits: Limits,
) {
    let older = state.find.as_ref().map(|old| {
        old.stop();
        old.done.clone()
    });
    let find = Find {
        stop: ctx.cancel_flag(),
        control: Arc::new((
            Mutex::new(Control {
                paused: state.paused,
                cut: None,
            }),
            Condvar::new(),
        )),
        done: Arc::new(AtomicBool::new(false)),
    };
    let me = Worker {
        run,
        pair,
        stop: find.stop.clone(),
        control: find.control.clone(),
        done: find.done.clone(),
    };
    let started = ctx.spawn(
        "engine: find",
        "finding the pair's fights",
        move |ctx| {
            let _done = Done(&me.done);
            if let Some(done) = older {
                let deadline = Instant::now() + STOP_WAIT;
                while !done.load(Ordering::SeqCst) && Instant::now() < deadline && !me.stopped(&ctx) {
                    std::thread::sleep(Duration::from_millis(2));
                }
            }
            let answer = me.find(&ctx, draft, balance, &filters, limits);
            ctx.emit(answer);
        },
        move |text| Event::FindFailed { run, pair, text },
    );
    if started {
        state.find = Some(find);
    }
}

/// Sets the flag when the worker ends, even by a panic.
struct Done<'a>(&'a AtomicBool);

impl Drop for Done<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// A find's worker.
struct Worker {
    run: u64,
    pair: usize,
    stop: Arc<AtomicBool>,
    control: Arc<(Mutex<Control>, Condvar)>,
    done: Arc<AtomicBool>,
}

impl Worker {
    /// Whether the find was stopped (or the engine is ending).
    fn stopped(&self, ctx: &Ctx) -> bool {
        self.stop.load(Ordering::SeqCst) || ctx.stopping()
    }

    /// Waits while finding is paused; then the flag that cuts the next piece of work (set by a pause, a stop or
    /// the engine's ending), or `None` once the find is stopped.
    fn go_on(&self, ctx: &Ctx) -> Option<Arc<AtomicBool>> {
        let (control, bell) = &*self.control;
        let mut c = lock(control);
        loop {
            if self.stopped(ctx) {
                return None;
            }
            if !c.paused {
                break;
            }
            c = bell.wait_timeout(c, PAUSE_LOOK).unwrap_or_else(|e| e.into_inner()).0;
        }
        let cut = ctx.cancel_flag();
        c.cut = Some(cut.clone());
        Some(cut)
    }

    /// Sends `e` unless the find was stopped.
    fn say(&self, ctx: &Ctx, e: Event) {
        if !self.stopped(ctx) {
            ctx.emit(e);
        }
    }

    fn progress(&self, ctx: &Ctx, step: FindStep, done: u64, total: u64) {
        let (run, pair) = (self.run, self.pair);
        self.say(
            ctx,
            Event::FindProgress {
                run,
                pair,
                step,
                done,
                total,
            },
        );
    }

    fn stopped_event(&self) -> Event {
        Event::FindStopped {
            run: self.run,
            pair: self.pair,
        }
    }

    fn failed_event(&self, text: String) -> Event {
        Event::FindFailed {
            run: self.run,
            pair: self.pair,
            text,
        }
    }

    /// The handicap of a boxing fight or a Bar Fight: with `balance`, the auto-balance from the draft's handicap (the
    /// handicap found goes into `draft`, its figures are returned), else the draft's handicap stands and there are no
    /// figures; or the find's answer when it ends here (boxed: an event is big).
    fn handicap(
        &self,
        ctx: &Ctx,
        draft: &mut Draft,
        balance: bool,
        workers: usize,
    ) -> Result<Option<BalanceStats>, Box<Event>> {
        let what = if balance { "balanced" } else { "searched" };
        let fought = match fight_of(draft, what) {
            Ok(f) => f,
            Err(text) => return Err(Box::new(self.failed_event(text))),
        };
        let mut stats = None;
        if balance {
            loop {
                let Some(cut) = self.go_on(ctx) else {
                    return Err(Box::new(self.stopped_event()));
                };
                let t0 = Instant::now();
                let progress = |p: BalanceProgress| {
                    if !cut.load(Ordering::SeqCst) {
                        self.progress(ctx, FindStep::Balance, p.done as u64, p.total as u64);
                    }
                };
                match fought.balance(&BalancePlan::default(), draft.handicap, workers, &progress, &cut) {
                    Ok(found) => {
                        draft.handicap = found.handicap;
                        stats = Some(stats_view(&found.confirm, t0.elapsed().as_secs_f64()));
                        break;
                    }
                    // paused or stopped: `go_on` says which
                    Err(_) if cut.load(Ordering::SeqCst) => {}
                    Err(Halt::Cancelled) => {}
                    Err(Halt::Failed(why)) => return Err(Box::new(self.failed_event(failed("balance", &why)))),
                }
            }
        }
        Ok(stats)
    }

    /// A Stage Dive's balance step: its match with its dials, on another stage where its own doesn't do
    /// (`dive::finder::balance`); or the find's answer when it ends here (stopped, or what is wrong in words).
    fn dive_balance(&self, ctx: &Ctx, draft: &Draft) -> Result<DiveDraft, Box<Event>> {
        let go_on = || self.go_on(ctx);
        match dive::finder::balance(draft, &go_on) {
            Ok(dive) => {
                self.progress(ctx, FindStep::Balance, 1, 1);
                Ok(dive)
            }
            Err(dive::finder::NotFair::Stopped) => Err(Box::new(self.stopped_event())),
            Err(dive::finder::NotFair::Failed(text)) => Err(Box::new(self.failed_event(text))),
        }
    }

    /// The find, and its answer.
    fn find(&self, ctx: &Ctx, mut draft: Draft, balance: bool, filters: &FilterSpec, limits: Limits) -> Event {
        let workers = || limits.threads.max(1);
        let seeds = limits.seeds.max(1);

        // the handicap: found, or the draft's; a Stage Dive has its dials (`dive::finder`)
        let found = if draft.game == Game::StageDive {
            self.dive_balance(ctx, &draft).map(|dive| {
                draft.dive = dive;
                None
            })
        } else {
            self.handicap(ctx, &mut draft, balance, workers())
        };
        let stats = match found {
            Ok(stats) => stats,
            Err(answer) => return *answer,
        };

        // the search, from where the cache got to
        let Seeded { fight, key, shown } = match seeded(&draft, filters) {
            Ok(found) => found,
            Err(text) => return self.failed_event(text),
        };
        let filters = &applied(filters, shown.game);
        let dir = ctx.config.paths.shortlists();
        let mut candidates = Vec::new();
        let mut next_seed = 1;
        if let Some(cached) = load_shortlist(&dir, APP_VERSION, &key).filter(sound) {
            let gone = || self.stopped(ctx);
            match refight(workers(), &gone, &*fight, &cached) {
                Some(found) => {
                    candidates = found;
                    bf_story::shortlist(&mut candidates);
                    next_seed = cached.next_seed;
                }
                None if self.stopped(ctx) => return self.stopped_event(),
                // a cached fight that cannot be fought again: searched from the start
                None => {}
            }
        }
        let fitting = |candidates: &[bf_story::Candidate]| rows(candidates, filters, &shown).len();
        let save = |candidates: &[bf_story::Candidate], next_seed: u64| {
            if next_seed > 1 {
                let ours = cached_of(candidates, next_seed);
                if fresher_than_disk(&ours, load_shortlist(&dir, APP_VERSION, &key)) {
                    // the cache is a convenience: a find that cannot save it still found its fights
                    _ = save_shortlist(&dir, APP_VERSION, &key, &ours);
                }
            }
        };
        loop {
            let checked = next_seed - 1;
            if checked >= seeds {
                break;
            }
            let Some(cut) = self.go_on(ctx) else {
                save(&candidates, next_seed);
                return self.stopped_event();
            };
            let opts = SearchOpts {
                from: next_seed,
                stop_fits: usize::MAX,
                max_seeds: Some(CHUNK.min(seeds - checked)),
                workers: workers(),
            };
            let result = bf_story::search_by(&*fight, &opts, &|_| {}, &cut);
            candidates.extend(result.candidates);
            bf_story::shortlist(&mut candidates);
            next_seed += result.checked;
            match result.end {
                SearchEnd::Failed(words) => {
                    save(&candidates, next_seed);
                    return self.failed_event(failed_sentence(&words, draft.game));
                }
                // cut by a pause or a stop: `go_on` says which; nothing is said of a chunk cut short
                SearchEnd::Stopped => {}
                SearchEnd::Full | SearchEnd::OutOfSeeds => {
                    let fits = fitting(&candidates) as u64;
                    self.progress(ctx, FindStep::Search, fits, next_seed - 1);
                }
            }
        }
        save(&candidates, next_seed);
        if self.stopped(ctx) {
            return self.stopped_event();
        }
        let fits = rows(&candidates, filters, &shown);
        Event::Found {
            run: self.run,
            pair: self.pair,
            handicap: draft.handicap,
            stats,
            fits,
            checked: next_seed - 1,
            captions: convert::caption_texts(&super::content::drafted_captions(&draft)),
            dive: (draft.game == Game::StageDive).then(|| Box::new(draft.dive)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use bf_sim::Setup;

    use super::*;
    use crate::engine::search::{Shown, searchable};
    use crate::engine::tests::posted_draft;
    use crate::engine::{test_engine, wait_for};
    use crate::seam::EngineHandle;

    /// The kit's handicap for the pair, 2.0 and 0.4, finds its fights
    /// within a few chunks; at 0.45 and 1.0 (the plan's figure) no fight fits, so a find there runs all its chunks
    /// and ends with none.
    const KIT: [f64; 2] = [2.0, 0.4];
    const NONE_FIT: [f64; 2] = [0.45, 1.0];

    /// FLUTE v TROMBONE as posted, at `handicap`.
    fn draft(handicap: [f64; 2]) -> Draft {
        Draft {
            handicap,
            ..posted_draft()
        }
    }

    fn find(engine: &EngineHandle, pair: usize, d: &Draft, balance: bool) {
        engine.send(Command::FindFights {
            run: 3,
            pair,
            draft: d.clone(),
            balance,
            filters: FilterSpec::default(),
            threads: 2,
            seeds: TEST_SEEDS,
        });
    }

    /// The seeds a test's find checks: four chunks.
    const TEST_SEEDS: u64 = 4 * CHUNK;

    fn is_end(e: &Event) -> bool {
        matches!(
            e,
            Event::Found { .. } | Event::FindFailed { .. } | Event::FindStopped { .. } | Event::Problem { .. }
        )
    }

    /// Ends the engine and removes its folder (a find leaves its cache there).
    fn close(engine: EngineHandle, root: &std::path::Path) {
        engine.send(Command::Shutdown);
        drop(engine);
        std::thread::sleep(Duration::from_millis(50));
        _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_find_with_a_handicap_skips_the_balance() {
        let (engine, root) = test_engine();
        let d = draft(KIT);
        find(&engine, 1, &d, false);
        let steps = std::cell::RefCell::new(Vec::new());
        let end = wait_for(&engine, 240.0, |e| {
            if let Event::FindProgress { step, run, pair, .. } = e {
                assert_eq!((*run, *pair), (3, 1));
                steps.borrow_mut().push(*step);
            }
            is_end(e)
        });
        assert!(!steps.borrow().contains(&FindStep::Balance), "no balance");
        assert!(steps.borrow().contains(&FindStep::Search));
        let Event::Found {
            run,
            pair,
            handicap,
            stats,
            fits,
            checked,
            captions,
            dive,
        } = end
        else {
            panic!("not found: {end:?}")
        };
        assert_eq!((run, pair, handicap, stats), (3, 1, KIT, None));
        assert_eq!(dive, None, "only a Stage Dive's find hands a match back");
        assert!(!fits.is_empty(), "{}", fits.len());
        // the find checks the seeds it was given, however many fit before
        assert_eq!(checked, TEST_SEEDS, "{} fit", fits.len());
        for f in &fits {
            let ko = f.t_ko.expect("a K.O.");
            assert!(f.fits && (49.0..=53.0).contains(&ko) && f.lead_changes >= 2, "{f:?}");
        }
        // the desk's order: what the desk's list shows of the same seeds, best first
        let (ff, base, sheet, _) = searchable(&d).unwrap();
        let all = bf_story::search(
            &|seed| Setup { seed, ..base.clone() },
            &sheet,
            &SearchOpts {
                from: 1,
                stop_fits: usize::MAX,
                max_seeds: Some(checked),
                workers: 4,
            },
            &|_| {},
            &AtomicBool::new(false),
        );
        let shown = Shown {
            t_fight: ff.grid().t_fight,
            hp_x: ff.hp_shown(),
            game: ff.game,
            fighters: d.fighters.clone(),
            told: None,
        };
        let desk = rows(&all.candidates, &FilterSpec::default(), &shown);
        let seeds = |rows: &[crate::model::story::StoryView]| rows.iter().map(|r| r.seed).collect::<Vec<_>>();
        assert_eq!(seeds(&fits), seeds(&desk[..fits.len()]));
        assert!(fits.windows(2).all(|w| w[0].score >= w[1].score));
        assert_eq!(
            captions,
            convert::caption_texts(&bf_content::draft_captions("FLUTE", "TROMBONE"))
        );
        close(engine, &root);
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::"
    )]
    fn a_bar_fight_is_found_as_one() {
        let (engine, root) = test_engine();
        let d = Draft {
            seed: None,
            handicap: [1.0, 1.0],
            ..crate::engine::tests::bar_draft()
        };
        find(&engine, 2, &d, true);
        let end = wait_for(&engine, 300.0, |e| {
            if let Event::FindProgress {
                step: FindStep::Balance,
                total,
                ..
            } = e
            {
                // Bar Fight's balance: six rounds of seven steps, the confirmation and six measurements of its pick
                assert_eq!(*total, 49, "{e:?}");
            }
            is_end(e)
        });
        let Event::Found {
            handicap,
            stats,
            fits,
            checked,
            captions,
            ..
        } = end
        else {
            panic!("not found: {end:?}")
        };
        assert_eq!(checked, TEST_SEEDS);
        assert_eq!(stats.expect("balanced").fights, 3_000);
        assert!(!fits.is_empty());
        // the Bar Fight's matches at the handicap found, as the desk's search shows them
        let ff = convert::fight_file(&Draft { handicap, ..d.clone() }).expect("a fight file");
        let base = bf_barfight::Setup::from_fight_file(&ff, 0).expect("a Bar Fight");
        for f in &fits {
            let c = bf_story::fight_bar(
                &bf_barfight::Setup {
                    seed: f.seed,
                    ..base.clone()
                },
                &bf_story::BarSheet::new(),
            )
            .expect("the match");
            assert_eq!(
                *f,
                super::super::search::story_view(&c, base.clock.t_aim(1), 10.0, ff.game, None)
            );
            assert!(f.fits, "{f:?}");
        }
        // the captions are Bar Fight's
        let bar = bf_content::draft_captions_in("TRUMPET", "TUBA", bf_core::fightfile::Game::BarFight);
        assert_eq!(captions, convert::caption_texts(&bar));
        // the desk, from the same draft: its balance finds the same handicap, and its search begins with the same fights
        engine.send(Command::AutoBalance {
            r#gen: 7,
            draft: d.clone(),
        });
        let balanced = wait_for(&engine, 300.0, |e| {
            matches!(e, Event::Balanced { .. } | Event::BalanceFailed { .. })
        });
        assert!(
            matches!(balanced, Event::Balanced { handicap: desk, .. } if desk == handicap),
            "{balanced:?} for {handicap:?}"
        );
        engine.send(Command::StartSearch {
            r#gen: 7,
            draft: Draft { handicap, ..d },
            filters: FilterSpec::default(),
        });
        let list = wait_for(
            &engine,
            300.0,
            |e| matches!(e, Event::Shortlist { list, .. } if list.checked >= TEST_SEEDS),
        );
        let Event::Shortlist { list, .. } = list else {
            unreachable!()
        };
        assert_eq!(list.checked, TEST_SEEDS, "it goes on where the night stopped");
        assert_eq!(list.rows, fits, "the same fights in the same order");
        close(engine, &root);
    }

    #[test]
    fn a_find_balances_first() {
        let (engine, root) = test_engine();
        find(&engine, 0, &draft([1.0, 1.0]), true);
        let first = wait_for(&engine, 60.0, |e| matches!(e, Event::FindProgress { .. }) || is_end(e));
        assert!(
            matches!(
                first,
                Event::FindProgress {
                    step: FindStep::Balance,
                    run: 3,
                    pair: 0,
                    done: 1,
                    ..
                }
            ),
            "{first:?}"
        );
        engine.send(Command::StopFinding);
        let stopped = Instant::now();
        let end = wait_for(&engine, 10.0, is_end);
        assert!(matches!(end, Event::FindStopped { run: 3, pair: 0 }), "{end:?}");
        assert!(stopped.elapsed() < Duration::from_secs(10));
        close(engine, &root);
    }

    #[test]
    fn a_paused_find_waits() {
        let (engine, root) = test_engine();
        // a find that runs every chunk, so it is still going when the pause comes
        find(&engine, 2, &draft(NONE_FIT), false);
        wait_for(&engine, 60.0, |e| {
            assert!(!is_end(e), "{e:?}");
            matches!(
                e,
                Event::FindProgress {
                    step: FindStep::Search,
                    ..
                }
            )
        });
        engine.send(Command::PauseFinding(true));
        let quiet = Instant::now() + Duration::from_secs(2);
        while Instant::now() < quiet {
            if let Some(e) = engine.poll() {
                panic!("a paused find said {e:?}");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        engine.send(Command::PauseFinding(false));
        let end = wait_for(&engine, 240.0, is_end);
        assert!(matches!(end, Event::Found { pair: 2, .. }), "{end:?}");
        close(engine, &root);
    }

    #[test]
    fn a_find_saves_the_search_cache() {
        let (engine, root) = test_engine();
        let d = draft(KIT);
        find(&engine, 0, &d, false);
        let Event::Found { fits, checked, .. } = wait_for(&engine, 240.0, is_end) else {
            panic!("not found")
        };
        let (_, _, _, key) = searchable(&d).unwrap();
        let shortlists = crate::store::Paths::under(&root).shortlists();
        let cached = load_shortlist(&shortlists, APP_VERSION, &key).expect("a cache");
        assert_eq!(cached.checked, checked);
        assert!(!fits.is_empty());
        assert!(fits.iter().all(|f| cached.fit_seeds.contains(&f.seed)));
        // a second find of the same pair starts from it: the same fights, nothing more checked
        find(&engine, 1, &d, false);
        let Event::Found {
            fits: again,
            checked: again_checked,
            ..
        } = wait_for(&engine, 60.0, is_end)
        else {
            panic!("not found again")
        };
        assert_eq!((again, again_checked), (fits, checked));
        close(engine, &root);
    }

    #[test]
    fn a_find_of_no_fight_fails_in_words() {
        let (engine, root) = test_engine();
        for balance in [false, true] {
            find(&engine, 4, &draft([0.0, 1.0]), balance);
            let Event::FindFailed { run, pair, text } = wait_for(&engine, 10.0, is_end) else {
                panic!("a draft that is no fight fails")
            };
            assert_eq!((run, pair), (3, 4));
            assert!(
                text.ends_with("each fighter's handicap must be a number above 0."),
                "{text}"
            );
        }
        close(engine, &root);
    }

    #[test]
    fn a_plan_card_is_the_title_card() {
        let (engine, root) = test_engine();
        let mut d = posted_draft();
        d.venue = bf_core::fightfile::VENUES[5].to_string();
        engine.send(Command::PlanCard {
            key: 77,
            draft: d.clone(),
            rematch: true,
            intro: IntroPlan::default(),
        });
        let Event::PlanCard { key, frame } = wait_for(&engine, 10.0, |e| matches!(e, Event::PlanCard { .. })) else {
            unreachable!()
        };
        let frame = frame.expect("a card");
        assert_eq!((key, frame.w, frame.h), (77, 360, 640));
        // the card the desk shows for the same fight
        engine.send(Command::DescribeFight {
            r#gen: 1,
            draft: d.clone(),
            rematch: true,
            intro: IntroPlan::default(),
        });
        let Event::FightInfo { title_card, .. } = wait_for(&engine, 10.0, |e| matches!(e, Event::FightInfo { .. }))
        else {
            unreachable!()
        };
        assert_eq!(title_card.expect("the desk's card").rgb, frame.rgb);
        // a draft that is no fight has no card
        d.fighters[1] = "NOBODY".to_string();
        engine.send(Command::PlanCard {
            key: 78,
            draft: d,
            rematch: false,
            intro: IntroPlan::default(),
        });
        let got = wait_for(&engine, 10.0, |e| matches!(e, Event::PlanCard { .. }));
        assert!(matches!(got, Event::PlanCard { key: 78, frame: None }), "{got:?}");
        close(engine, &root);
    }

    /// A Bar Fight's plan card is its line-up card, the card the desk shows for it.
    #[test]
    fn a_bar_fights_plan_card_is_its_line_up() {
        let (engine, root) = test_engine();
        let d = crate::engine::tests::bar_draft();
        engine.send(Command::PlanCard {
            key: 79,
            draft: d.clone(),
            rematch: true,
            intro: IntroPlan::default(),
        });
        let Event::PlanCard { frame, .. } = wait_for(&engine, 10.0, |e| matches!(e, Event::PlanCard { .. })) else {
            unreachable!()
        };
        let ff = convert::fight_file(&d).expect("a fight file");
        let m = bf_content::bar_match(&ff, d.seed.expect("the sample's seed")).expect("the match");
        let cover = bf_shows::build_bar_picture(Arc::new(m), &ff)
            .expect("the picture")
            .cover_frame();
        assert_eq!(&frame.expect("a card").rgb[..], &cover.data[..]);
        close(engine, &root);
    }
}

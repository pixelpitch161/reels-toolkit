//! When held videos may start, the PC's idle time and keeping the PC awake while a run works (UR3).
//!
//! A held video (`model::queue::Hold`) waits in the queue until its time has come (and only at night: one whose
//! night ended at 7:00 AM waits for the same time the next night) or the PC has been idle for [`IDLE_AFTER`] seconds; a video without a hold (the desk's) starts in turn, before any still held. Once started,
//! a video renders to its end even if the owner comes back. A PC that does not say when it is idle counts as idle,
//! so idle-held videos then render as Now. The PC is kept awake while the run finds or has videos picked, queued or
//! rendering (`Run::keeps_awake`); `KeepAwake` is sent only when that changes.

use std::sync::Arc;

use super::{AppState, Effect};
use crate::model::autopilot::{Run, SelfStart};
use crate::model::queue::{Hold, JobState};

/// Seconds with no mouse or keys anywhere on the PC after which it counts as idle: 10 minutes.
pub const IDLE_AFTER: u64 = 600;

/// A reading counts as idle at [`IDLE_AFTER`] seconds, and when the PC does not say (`None`).
fn counts_idle(reading: Option<u64>) -> bool {
    reading.is_none_or(|s| s >= IDLE_AFTER)
}

/// How the state reads the PC's idle time: seconds since the last mouse or key anywhere on the PC, `None` when the
/// PC does not say.
#[derive(Clone)]
pub struct Idle(pub Arc<dyn Fn() -> Option<u64> + Send + Sync>);

impl Idle {
    /// The PC's own reading (`platform::idle_seconds`).
    pub fn system() -> Idle {
        Idle(Arc::new(crate::platform::idle_seconds))
    }

    /// Always this reading (tests, and a PC that does not say).
    pub fn fixed(seconds: Option<u64>) -> Idle {
        Idle(Arc::new(move || seconds))
    }
}

impl std::fmt::Debug for Idle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Idle").field(&(self.0)()).finish()
    }
}

/// What timing keeps beside the view: the idle reading, and whether the PC was last asked to stay awake.
#[derive(Debug)]
pub(crate) struct Timing {
    pub(crate) idle: Idle,
    awake: bool,
}

impl Default for Timing {
    fn default() -> Timing {
        Timing {
            idle: Idle::fixed(None),
            awake: false,
        }
    }
}

impl AppState {
    /// After every action and event, once a frame, from `poll_upkeep`: starts a held video whose time has come,
    /// keeps the PC awake while the run works.
    ///
    /// Only a held video is started here: one without a hold starts as the queue changes (`queue_run.rs`), as
    /// before the autopilot.
    pub(crate) fn timing_tick(&mut self, fx: &mut Vec<Effect>) {
        let reading = self.idle_seconds();
        self.vm.autopilot.idle_known = reading.is_some();
        let idle = counts_idle(reading);
        let queue = &self.vm.queue;
        let released = queue
            .next_to_run_at(self.clock.now(), idle)
            .and_then(|id| queue.job(id))
            .is_some_and(|job| job.spec.hold.is_some());
        if released {
            self.save_and_run_next(fx);
        }
        let awake = self.vm.autopilot.book.run.as_ref().is_some_and(Run::keeps_awake);
        if awake != self.timing.awake {
            self.timing.awake = awake;
            fx.push(Effect::KeepAwake(awake));
        }
    }

    /// Something waits for a time to come, so the app should look again now and then even with no input (the app
    /// repaints at most every 15 s while this holds): a video held for the PC to be idle waits, one held for a time
    /// has a next start (`next_held_start`), or the usual run may start by itself (Start by itself is not Off, and
    /// there is no run or it ended with no pair on the wall: `Run::makes_way`).
    pub fn waiting_for_time(&self) -> bool {
        let idle_held = self
            .vm
            .queue
            .jobs
            .iter()
            .any(|job| job.state == JobState::Waiting && job.spec.hold == Some(Hold::Idle));
        let book = &self.vm.autopilot.book;
        idle_held
            || self.next_held_start().is_some()
            || (book.usual.self_start != SelfStart::Off && book.run.as_ref().is_none_or(Run::makes_way))
    }

    /// When the first video held for a time may start: now when one may, else the start of its next night.
    pub fn next_held_start(&self) -> Option<u64> {
        let now = self.clock.now();
        self.vm
            .queue
            .jobs
            .iter()
            .filter(|job| job.state == JobState::Waiting)
            .filter_map(|job| job.spec.hold.and_then(|hold| hold.next_start(now)))
            .min()
    }

    /// The PC counts as idle now: idle for [`IDLE_AFTER`] seconds, or it does not say.
    pub(crate) fn idle_now(&self) -> bool {
        counts_idle(self.idle_seconds())
    }

    /// How the PC's idle time is read from now on; the Autopilot view knows at once whether the PC says.
    pub fn set_idle(&mut self, idle: Idle) {
        self.vm.autopilot.idle_known = (idle.0)().is_some();
        self.timing.idle = idle;
    }

    /// Seconds since the last mouse or key anywhere on the PC; `None` when the PC does not say.
    pub(crate) fn idle_seconds(&self) -> Option<u64> {
        (self.timing.idle.0)()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::super::tests::{ready, sent};
    use super::*;
    use crate::model::JobId;
    use crate::model::autopilot::{AutopilotBook, PairShow, Run, RunPair, Stage, Trust, When};
    use crate::model::queue::{Hold, JobSpec, JobState, JobUpdate};
    use crate::seam::{Command, Event};
    use crate::state::requests::Clock;

    const NOW: u64 = 1_765_800_000;

    /// A reading the test turns: the clock or the idle seconds.
    fn dial(start: u64) -> Arc<AtomicU64> {
        Arc::new(AtomicU64::new(start))
    }

    /// An app with its roster, the clock at `clock` and the idle reading at `idle` (`u64::MAX`: the PC does not
    /// say).
    fn app(clock: &Arc<AtomicU64>, idle: &Arc<AtomicU64>) -> AppState {
        let mut s = ready();
        let c = clock.clone();
        s.set_clock(Clock::new(move || c.load(Ordering::SeqCst)));
        let i = idle.clone();
        s.set_idle(Idle(Arc::new(move || {
            Some(i.load(Ordering::SeqCst)).filter(|&v| v != u64::MAX)
        })));
        s
    }

    fn spec(title: &str, hold: Option<Hold>) -> JobSpec {
        JobSpec {
            fighters: None,
            title: title.to_string(),
            colors: [[0x68, 0x5c, 0xec], [0x80, 0x80, 0x8c]],
            theme: "Big top".to_string(),
            seed: 9120,
            fight_toml: format!("# {title}\nseed = 9120\n"),
            out_root: std::path::PathBuf::from("Videos"),
            facts: None,
            show: None,
            hold,
        }
    }

    /// A held video joins the queue, as the engine answers a run's `Enqueue`.
    fn enqueued(s: &mut AppState, title: &str, hold: Option<Hold>) -> Vec<Effect> {
        s.apply(Event::Enqueued {
            spec: spec(title, hold),
        })
    }

    /// One frame of the app: its poll and what it gave.
    fn frame(s: &mut AppState) -> Vec<Effect> {
        s.poll_upkeep();
        s.take_later()
    }

    fn runs(effects: &[Effect]) -> Vec<JobId> {
        sent(effects)
            .into_iter()
            .filter_map(|c| match c {
                Command::RunJob { id, .. } => Some(id),
                _ => None,
            })
            .collect()
    }

    fn done() -> JobUpdate {
        JobUpdate::Done {
            winner: None,
            finished_at: NOW,
            folder: "Videos/flute_vs_trombone".into(),
            seconds: 48.0,
        }
    }

    fn awake(effects: &[Effect]) -> Vec<bool> {
        effects
            .iter()
            .filter_map(|e| match e {
                Effect::KeepAwake(on) => Some(*on),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn idle_holds_wait_for_ten_quiet_minutes() {
        let (clock, idle) = (dial(NOW), dial(IDLE_AFTER - 1));
        let mut s = app(&clock, &idle);
        assert!(runs(&enqueued(&mut s, "Flute vs Tuba", Some(Hold::Idle))).is_empty());
        assert!(runs(&frame(&mut s)).is_empty(), "599 s is not idle yet");
        assert_eq!(s.vm.queue.rendering(), None);
        idle.store(IDLE_AFTER, Ordering::SeqCst);
        assert_eq!(runs(&frame(&mut s)), vec![1]);
        assert_eq!(s.vm.queue.rendering(), Some(1));
        assert!(runs(&frame(&mut s)).is_empty(), "started once");
    }

    #[test]
    fn tonight_starts_the_held_videos() {
        let (clock, idle) = (dial(NOW), dial(0));
        let mut s = app(&clock, &idle);
        let at = NOW + 3_600;
        assert!(runs(&enqueued(&mut s, "Flute vs Tuba", Some(Hold::At(at)))).is_empty());
        assert!(runs(&enqueued(&mut s, "Oboe vs Harp", Some(Hold::At(at)))).is_empty());
        assert!(runs(&frame(&mut s)).is_empty());
        clock.store(at - 1, Ordering::SeqCst);
        assert!(runs(&frame(&mut s)).is_empty());
        clock.store(at, Ordering::SeqCst);
        assert_eq!(runs(&frame(&mut s)), vec![1]);
        // The next held video follows the first, its time having come too.
        assert_eq!(runs(&s.apply(Event::Job { id: 1, update: done() })), vec![2]);
    }

    /// The local time of day `d` of December 2026 at `h`:`m`, in seconds since 1970 UTC.
    fn local(d: u32, h: u32, m: u32) -> u64 {
        use chrono::TimeZone as _;
        let t = chrono::NaiveDate::from_ymd_opt(2026, 12, d)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap();
        chrono::Local.from_local_datetime(&t).earliest().unwrap().timestamp() as u64
    }

    // Review Focus 1: held videos stay held, none starts at once.
    #[test]
    fn a_daytime_restart_keeps_tonights_videos_for_the_night() {
        let (clock, idle) = (dial(local(15, 10, 0)), dial(0));
        let mut s = app(&clock, &idle);
        // The app was closed overnight, with two videos held for 2:00 AM on the 15th.
        let night = local(15, 2, 0);
        s.vm.queue.add(spec("Flute vs Tuba", Some(Hold::At(night))));
        s.vm.queue.add(spec("Oboe vs Harp", Some(Hold::At(night))));
        s.after_restart();
        assert!(!s.vm.queue.paused);
        assert!(runs(&frame(&mut s)).is_empty(), "none starts in the day");
        assert_eq!(s.vm.queue.rendering(), None);
        assert!(s.waiting_for_time());
        assert_eq!(s.next_held_start(), Some(local(16, 2, 0)), "the app wakes that night");
        clock.store(local(16, 1, 59), Ordering::SeqCst);
        assert!(runs(&frame(&mut s)).is_empty());
        clock.store(local(16, 2, 0), Ordering::SeqCst);
        assert_eq!(s.next_held_start(), Some(local(16, 2, 0)));
        assert_eq!(runs(&frame(&mut s)), vec![1]);
    }

    // Review Focus 3
    #[test]
    fn coming_back_lets_the_rendering_video_finish() {
        let (clock, idle) = (dial(NOW), dial(700));
        let mut s = app(&clock, &idle);
        assert_eq!(runs(&enqueued(&mut s, "Flute vs Tuba", Some(Hold::Idle))), vec![1]);
        assert!(runs(&enqueued(&mut s, "Oboe vs Harp", Some(Hold::Idle))).is_empty());
        // The owner comes back: the video rendering goes on.
        idle.store(3, Ordering::SeqCst);
        let fx = frame(&mut s);
        assert!(
            !sent(&fx).iter().any(|c| matches!(c, Command::CancelJob { .. })),
            "{fx:?}"
        );
        assert_eq!(s.vm.queue.rendering(), Some(1));
        // It finishes; the next idle-held video waits for the PC to be idle again.
        assert!(runs(&s.apply(Event::Job { id: 1, update: done() })).is_empty());
        assert!(runs(&frame(&mut s)).is_empty());
        assert_eq!(s.vm.queue.job(2).unwrap().state, JobState::Waiting);
        idle.store(IDLE_AFTER, Ordering::SeqCst);
        assert_eq!(runs(&frame(&mut s)), vec![2]);
    }

    // Review Focus 3
    #[test]
    fn no_idle_reading_frees_idle_holds() {
        let (clock, idle) = (dial(NOW), dial(u64::MAX));
        let mut s = app(&clock, &idle);
        assert_eq!(runs(&enqueued(&mut s, "Flute vs Tuba", Some(Hold::Idle))), vec![1]);
        assert!(!s.vm.autopilot.idle_known);
        // A PC that says: When the PC is idle can be chosen.
        idle.store(5, Ordering::SeqCst);
        frame(&mut s);
        assert!(s.vm.autopilot.idle_known);
        // The app's own default says nothing, as on a PC that cannot tell.
        let mut plain = ready();
        enqueued(&mut plain, "Oboe vs Harp", Some(Hold::Idle));
        assert_eq!(plain.vm.queue.rendering(), Some(1));
        assert!(!plain.vm.autopilot.idle_known);
    }

    /// A pair of the desk's fight at `stage` (the run fails a pair with no fight kept, so it has the desk's).
    fn pair(draft: &crate::model::draft::Draft, stage: Stage) -> RunPair {
        RunPair {
            fighters: draft.fighters.clone(),
            request: None,
            show: PairShow {
                venue: bf_core::fightfile::VENUES[0].to_string(),
                mood: bf_core::fightfile::VENUE_MOODS[0].to_string(),
                theme: "big_top".to_string(),
                bars: 32,
                rematch: false,
                game: bf_core::fightfile::Game::Boxing,
                bar: Default::default(),
                dive: None,
            },
            uneven: None,
            stage,
            handicap: None,
            one_lead_change: false,
            draft: Some(draft.clone()),
            order: Vec::new(),
            shown: 0,
            post_day: None,
            fixed: Vec::new(),
        }
    }

    fn run(s: &AppState, stages: Vec<Stage>) -> Run {
        Run {
            id: 1,
            version: crate::version::VERSION.to_string(),
            trust: Trust::FindIPick,
            when: When::Now,
            hold_at: None,
            started: NOW,
            pairs: stages.into_iter().map(|stage| pair(&s.vm.draft, stage)).collect(),
        }
    }

    fn set_stage(s: &mut AppState, stage: Stage) {
        s.vm.autopilot.book.run.as_mut().unwrap().pairs[0].stage = stage;
    }

    #[test]
    fn the_pc_stays_awake_while_the_run_works() {
        let (clock, idle) = (dial(NOW), dial(0));
        let mut s = app(&clock, &idle);
        assert!(awake(&frame(&mut s)).is_empty(), "no run: nothing to say");
        // Start: the run finds.
        s.vm.autopilot.book.run = Some(run(&s, vec![Stage::Waiting]));
        assert_eq!(awake(&frame(&mut s)), vec![true]);
        assert!(awake(&frame(&mut s)).is_empty(), "said once");
        // Only the owner's picks are awaited: the PC may sleep.
        set_stage(&mut s, Stage::OnWall);
        assert_eq!(awake(&frame(&mut s)), vec![false]);
        // A pick keeps it awake (queued and rendering do too: `Run::keeps_awake`; the run follows those stages
        // from real queue jobs).
        set_stage(&mut s, Stage::Picked { seed: 7 });
        assert_eq!(awake(&frame(&mut s)), vec![true]);
        assert!(awake(&frame(&mut s)).is_empty());
        // Ended.
        set_stage(
            &mut s,
            Stage::Done {
                job: 1,
                folder: "Videos/flute_vs_trombone".into(),
            },
        );
        assert_eq!(awake(&frame(&mut s)), vec![false]);
        // A run that comes back finding keeps the PC awake again.
        let mut again = app(&clock, &idle);
        let restored = run(&again, vec![Stage::Searching { fits: 3, checked: 900 }]);
        again.set_autopilot_book(AutopilotBook {
            run: Some(restored),
            ..AutopilotBook::default()
        });
        assert_eq!(awake(&frame(&mut again)), vec![true]);
    }

    #[test]
    fn waiting_for_time_follows_held_videos_and_the_usual_run() {
        let (clock, idle) = (dial(NOW), dial(0));
        let mut s = app(&clock, &idle);
        assert!(!s.waiting_for_time());
        enqueued(&mut s, "Flute vs Tuba", Some(Hold::At(NOW + 60)));
        assert!(s.waiting_for_time());
        clock.store(NOW + 60, Ordering::SeqCst);
        frame(&mut s);
        assert!(!s.waiting_for_time(), "rendering, nothing held waits");
        let mut usual = app(&clock, &idle);
        usual.vm.autopilot.book.usual.self_start = crate::model::autopilot::SelfStart::Nightly;
        assert!(usual.waiting_for_time());
        usual.vm.autopilot.book.run = Some(run(&usual, vec![Stage::OnWall]));
        assert!(!usual.waiting_for_time());
        // An ended run left in the book: the usual run may still start by itself, unless a pair waits on the wall.
        let done = Stage::Done {
            job: 1,
            folder: "Videos/flute_vs_trombone".into(),
        };
        usual.vm.autopilot.book.run = Some(run(&usual, vec![done.clone(), Stage::Skipped]));
        assert!(usual.waiting_for_time());
        usual.vm.autopilot.book.run = Some(run(&usual, vec![done, Stage::OnWall]));
        assert!(!usual.waiting_for_time());
    }
}

//! The seam between the interface and the engine: plain-data commands one way, events the other, over channels.
//!
//! The interface thread never waits on the engine. It sends a [`Command`] with [`EngineHandle::send`], which returns
//! at once, and later takes whatever has arrived with [`EngineHandle::poll`], which never blocks. The engine's
//! threads answer through an [`EventSender`], which also calls the [`Waker`] so the interface repaints and polls.
//!
//! An answer may arrive after the fight has changed. Every command about the fight carries the generation ([`Gen`])
//! it was asked for, every command about a take carries its [`TakeId`], and the answering event echoes them, so the
//! interface recognises a late answer and drops it.
//!
//! `gen` is a reserved word in Rust 2024, so the generation fields are written `r#gen` (in patterns too:
//! `Event::Shortlist { r#gen, list }`); the field's name is still `gen`.

pub mod fake;
pub mod sample;
pub mod upkeep;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use crate::model::balance::{BalanceStats, DiveBalance};
use crate::model::draft::{CaptionTexts, Draft};
use crate::model::library::{FolderState, LibraryEntry};
use crate::model::queue::{Hold, JobSpec, JobUpdate};
use crate::model::roster::Roster;
use crate::model::shortlist::{FilterSpec, Shortlist};
use crate::model::story::StoryView;
use crate::model::take::{AudioTake, Frame, FrameSource, MusicView};
use crate::model::{EncodeChoice, FrameRate, Gen, JobId, TakeId};

/// What a fight's opening shows, worked out by the interface each time a card is drawn or a video starts: the
/// switches of Settings' "Intro card", and each fighter's wins and losses over the uploaded fights (left then
/// right; `None` when the "Records" switch is off).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntroPlan {
    pub together: bool,
    pub question: bool,
    pub records: Option<[[u32; 2]; 2]>,
}

impl Default for IntroPlan {
    /// The opening as a fresh install shows it, with no history to count.
    fn default() -> IntroPlan {
        IntroPlan {
            together: true,
            question: true,
            records: None,
        }
    }
}

/// One take the review wall wants (`Command::WallTakes`): as `Command::LoadTake` asks for the desk's.
#[derive(Clone, Debug, PartialEq)]
pub struct WallTake {
    pub take: TakeId,
    pub draft: Draft,
    pub rematch: bool,
    pub intro: IntroPlan,
    pub number_size: f64,
}

/// Which part of an autopilot pair's finding a `FindProgress` is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FindStep {
    /// Finding its handicap: `done` of `total` test fights.
    Balance,
    /// Finding its fights: `done` fits in `total` seeds checked.
    Search,
}

/// What the interface asks of the engine.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Answered by `Event::Roster`.
    LoadRoster,
    /// The pair rules, drafted captions and title card of the draft's fighters: `Event::FightInfo`.
    /// The description must depend on the fighters and their order only (never on the tempo, the handicap or the
    /// music): the interface keeps it for every generation until the fighters or their order change.
    DescribeFight {
        r#gen: Gen,
        draft: Draft,
        /// The card shows REMATCH in place of VS (Settings' "Rematch intro" is on and the pairing has an
        /// uploaded fight).
        rematch: bool,
        /// The parts of the opening the card shows, from Settings' "Intro card" and the matchup history.
        intro: IntroPlan,
    },
    /// Find a fair handicap: `Event::BalanceProgress`, then `Event::Balanced` (or `Event::BalanceFailed`). A Stage
    /// Dive has no handicap: its Balance tests the match and may take BL2's step, `Event::DiveBalanced`.
    AutoBalance {
        r#gen: Gen,
        draft: Draft,
    },
    /// Measure the handicap as it stands: `Event::Measured` (or `Event::BalanceFailed`). A Stage Dive's match is
    /// tested as it stands, with no step: `Event::DiveBalanced`.
    Measure {
        r#gen: Gen,
        draft: Draft,
    },
    StopBalance,
    /// Search seeds in the background: `Event::Shortlist`, again and again as it grows.
    StartSearch {
        r#gen: Gen,
        draft: Draft,
        filters: FilterSpec,
    },
    StopSearch,
    /// Show the search's results through other filters: `Event::Shortlist`.
    SetFilters {
        r#gen: Gen,
        filters: FilterSpec,
    },
    /// The picture and sound of the draft's seed: `Event::TakePicture`, then `Event::TakeSound`, or
    /// `Event::TakeFailed`.
    /// The take's card shows what the preview card shows: `rematch` puts REMATCH in place of VS, and `intro` lays
    /// Settings' "Intro card" switches, the teams and the records over its opening. `number_size` is Settings'
    /// "Damage numbers" as the fight file's `picture.number_size` (1.0 = today's size).
    LoadTake {
        take: TakeId,
        draft: Draft,
        rematch: bool,
        intro: IntroPlan,
        number_size: f64,
    },
    /// The preview or the review wall is playing (true) or neither is (false), so background work can give way.
    PreviewBusy(bool),
    /// Make the fight file of a draft for the queue: `Event::Enqueued` or `Event::EnqueueFailed`.
    Enqueue {
        draft: Draft,
        out_root: PathBuf,
        /// The video's facts for the history (`JobSpec::facts`), carried as they are (boxed: inline they made this
        /// variant over 200 bytes bigger than the next, clippy's `large_enum_variant`, on Windows).
        facts: Option<Box<crate::model::history::VideoFacts>>,
        /// What the video waits for before it may start (`JobSpec::hold`), carried as it is.
        hold: Option<Hold>,
    },
    /// Render one queued video: a stream of `Event::Job`. `speed` is Settings' "Video encoding" as it stood when the
    /// job started.
    RunJob {
        id: JobId,
        fight_toml: String,
        out_root: PathBuf,
        speed: EncodeChoice,
        /// Settings' "Frame rate" as it stood when the job started.
        fps: FrameRate,
    },
    CancelJob {
        id: JobId,
    },
    /// The videos under the output folder: `Event::Library`, then an `Event::LibraryCover` per video.
    ScanLibrary {
        root: PathBuf,
    },
    /// Open a fight file: `Event::FightOpened`.
    OpenFight {
        path: PathBuf,
    },
    /// Open a fight file's text: `Event::FightOpened`.
    OpenFightText {
        toml: String,
    },
    SetWorkers(usize),
    /// How many fits end a search from the next one on (`None`: no limit): Settings' "Stop the search at".
    SetSearchStop(Option<usize>),
    /// Find ffmpeg: `Event::Tools`.
    CheckTools,
    /// Whether `root` can be written and `name` in it is free: `Event::Folder`.
    CheckFolder {
        root: PathBuf,
        name: String,
    },
    CreateFolder {
        root: PathBuf,
    },
    /// Show the folder dialog: `Event::FolderPicked`.
    PickFolder {
        start: PathBuf,
    },
    /// Show a folder in the PC's file browser.
    RevealFolder {
        path: PathBuf,
    },
    /// Delete a video's folder (Episodes' Delete, Task 15): only a folder holding nothing but what a render leaves,
    /// each file by name, then the empty folder. Answered by `Event::VideoDeleted`.
    DeleteVideo {
        folder: PathBuf,
    },
    /// Show a file selected in its folder in the PC's file browser (Task 13): only a file that is there, else
    /// `Event::Problem`.
    RevealFile {
        path: PathBuf,
    },
    /// Draw one seed's fight card (UM4): the frames at `times` (seconds of the video), 120 x 214: `Event::CardFrames`
    /// or `Event::CardFramesFailed`. `gen` is the pictures' generation.
    CardFrames {
        r#gen: Gen,
        draft: Draft,
        seed: u64,
        times: [f32; 3],
    },
    /// Draw the frame at 20 s of `seed` (or, if it has no K.O., of the first of seeds 1 to 20 that has one) in every
    /// arena, the Main Event in the draft's mood, and in the Main Event's other moods (US15): one
    /// `Event::ArenaPreview` each, 180 x 320.
    ArenaPreviews {
        r#gen: Gen,
        draft: Draft,
        seed: u64,
    },
    /// Draw the page a Bar Fight of `draft`'s settings and pair is fought on with `seed`, before its first turn (design
    /// 8.2): the page as printed, its cover in ink, each side's balls on their spots in its colour. One
    /// `Event::PagePreview`, 360 x 320.
    PagePreview {
        r#gen: Gen,
        draft: Draft,
        seed: u64,
    },
    /// Stop drawing card frames and previews, and drop every one asked for.
    StopPictures,
    /// Fill a Stage Dive's extra places by the draft's auto fill (`DiveDraft::fill`: Fairest or Same family, design
    /// 8.3): a fighter with a Stage Dive row for each place the kind uses, a locked place keeping its fighter.
    /// `Event::PlacesFilled`.
    FillPlaces {
        r#gen: Gen,
        draft: Draft,
    },
    /// The setup sheet's fairness line (design 8.2): test fights of the draft's Stage Dive as set (kind, sides, stage,
    /// start squares), each side's share of the wins. `Event::MatchTested`.
    TestMatch {
        r#gen: Gen,
        draft: Draft,
    },
    /// Check a requested pair's health (UF24): the same balance run as `AutoBalance`, from the draft's handicap, on
    /// half the engine's threads, beside any other work: `Event::Health`, `Event::HealthFailed` or, once stopped,
    /// `Event::HealthStopped`. A newer check stops the one running. A Stage Dive draft (a request for two teams or
    /// many fighters) gets Stage Dive's Balance test of its match: `Event::DiveHealth` when it is fair, else
    /// `Event::HealthFailed`.
    CheckHealth {
        pair: [String; 2],
        draft: Draft,
    },
    /// Stop the health check that runs, if any: it answers `Event::HealthStopped` within a fight or two.
    StopHealth,
    /// Find the fights of pair `pair` of autopilot run `run` (UR3), on `threads` threads: with `balance` its
    /// handicap first, from the draft's, else the draft's handicap stands; then a search from the cached shortlist
    /// until `seeds` seeds are checked, keeping the best that fit `filters`. `Event::FindProgress`, then `Event::Found`, `Event::FindFailed` or,
    /// once stopped, `Event::FindStopped`. A newer find stops the one running.
    FindFights {
        run: u64,
        pair: usize,
        draft: Draft,
        balance: bool,
        filters: FilterSpec,
        threads: usize,
        seeds: u64,
    },
    /// Hold the find that runs (true: its balance stops, to run again from the start; its search waits before its
    /// next chunk) or let it go on (false).
    PauseFinding(bool),
    /// End the find that runs, if any: `Event::FindStopped`.
    StopFinding,
    /// The title card of a pair of the run plan: `Event::PlanCard` with the same `key`.
    PlanCard {
        key: u64,
        draft: Draft,
        rematch: bool,
        intro: IntroPlan,
    },
    /// The takes the review wall wants now, in its order: `Event::TakePicture`, then `Event::TakeSound`, or
    /// `Event::TakeFailed`, for each. A wall take the newest set no longer holds is silenced; wall takes and the
    /// desk's take never silence each other.
    WallTakes {
        takes: Vec<WallTake>,
    },
    /// Open a file (a video) with the PC's own program for it; a file that is not there is `Event::Problem`.
    OpenFile {
        path: PathBuf,
    },
    /// The app is closing: stop everything.
    Shutdown,
}

/// What the engine tells the interface.
#[derive(Clone, Debug)]
pub enum Event {
    Roster(Roster),
    FightInfo {
        r#gen: Gen,
        pair_rules: Vec<String>,
        captions: CaptionTexts,
        title_card: Option<Frame>,
        /// Why this pair cannot fight, in words.
        problem: Option<String>,
        /// What the fight file the draft is laid over says about its music (its parts and theme options), or
        /// `None` when there is none to say (the pair cannot fight, or the sample engine).
        music: Option<crate::model::roster::PairMusic>,
    },
    BalanceProgress {
        r#gen: Gen,
        done: u32,
        total: u32,
    },
    Balanced {
        r#gen: Gen,
        handicap: [f64; 2],
        stats: BalanceStats,
    },
    Measured {
        r#gen: Gen,
        stats: BalanceStats,
    },
    /// A Stage Dive's `AutoBalance` or `Measure` of generation `gen` (design 8.4, Task 21b): its test matches, and
    /// for an unfair squad under `AutoBalance` Balance's one step (BL2), whether or not the match is fair. Nothing
    /// more comes for it.
    DiveBalanced {
        r#gen: Gen,
        balance: DiveBalance,
    },
    /// A balance run or a measurement of generation `gen` could not be made or broke off, in words. It ends that
    /// work on screen (ruling M2-R29): nothing more comes for it.
    BalanceFailed {
        r#gen: Gen,
        text: String,
    },
    Shortlist {
        r#gen: Gen,
        list: Shortlist,
    },
    TakePicture {
        take: TakeId,
        story: StoryView,
        frames: Arc<dyn FrameSource>,
    },
    TakeSound {
        take: TakeId,
        audio: AudioTake,
        music: MusicView,
    },
    TakeFailed {
        take: TakeId,
        problem: String,
    },
    Enqueued {
        spec: JobSpec,
    },
    /// The draft could not be queued: why, in words, and which video it was (the run its facts name, if any, and
    /// the draft's fighters and seed), so the run can fail its pair.
    EnqueueFailed {
        problem: String,
        run: Option<u64>,
        fighters: [String; 2],
        seed: Option<u64>,
    },
    Job {
        id: JobId,
        update: JobUpdate,
    },
    Library {
        root: PathBuf,
        entries: Vec<LibraryEntry>,
        problem: Option<String>,
    },
    LibraryCover {
        folder: PathBuf,
        cover: Frame,
    },
    FightOpened {
        draft: Draft,
        title: String,
    },
    /// ffmpeg's description, or why it was not found.
    Tools {
        ffmpeg: Result<String, String>,
    },
    /// The answer to `CheckFolder` or `CreateFolder`, with the root and name it was asked about.
    Folder {
        root: PathBuf,
        name: String,
        state: FolderState,
    },
    FolderPicked {
        path: Option<PathBuf>,
    },
    /// A fight card's frames, in the order asked; a frame the render would refuse is left out.
    CardFrames {
        r#gen: Gen,
        seed: u64,
        frames: Vec<Frame>,
    },
    /// No card frames for `seed`: it has no K.O., or the fight or its picture broke off.
    CardFramesFailed {
        r#gen: Gen,
        seed: u64,
    },
    /// One arena's preview; `mood` is the Main Event's mood, `None` for the other arenas.
    ArenaPreview {
        r#gen: Gen,
        venue: String,
        mood: Option<String>,
        frame: Frame,
    },
    /// The places of `Command::FillPlaces`: a roster name for each place the kind uses, in order (a locked place's
    /// own), or why they could not be filled, in words. `fill` is the auto fill asked (the draft's `dive.fill`), so
    /// an answer to a fill switched away from in the same generation is told apart.
    PlacesFilled {
        r#gen: Gen,
        fill: crate::model::draft::Fill,
        places: Result<Vec<String>, String>,
    },
    /// The test fights of `Command::TestMatch`: each side's share of the wins in side order (a Free For All's fighter
    /// by fighter; they add up to 1), or why they could not be fought, in words.
    MatchTested {
        r#gen: Gen,
        shares: Result<Vec<f64>, String>,
    },
    /// The page of `seed` (`Command::PagePreview`).
    PagePreview {
        r#gen: Gen,
        seed: u64,
        frame: Frame,
    },
    /// A requested pair's health check found this handicap and these figures at it.
    Health {
        pair: [String; 2],
        handicap: [f64; 2],
        stats: BalanceStats,
    },
    /// A Stage Dive request's health check (Task 21b) found its match fair as Stage Dive: each side's share of the
    /// test matches, in side order (a Free For All's fighter by fighter). A match that is not fair is answered
    /// `HealthFailed`, with why in words.
    DiveHealth {
        pair: [String; 2],
        shares: Vec<f64>,
    },
    /// A requested pair's health check could not finish, with why in words.
    HealthFailed {
        pair: [String; 2],
        text: String,
    },
    /// A requested pair's health check was stopped before it finished.
    HealthStopped {
        pair: [String; 2],
    },
    /// How far the find of pair `pair` of run `run` has got (`FindStep`).
    FindProgress {
        run: u64,
        pair: usize,
        step: FindStep,
        done: u64,
        total: u64,
    },
    /// The find of pair `pair` of run `run` ended: the handicap it used, the balance figures when it balanced, the
    /// fights that fit (as the desk's list would show them, best first), the seeds checked, the pair's captions and a
    /// Stage Dive's filled places.
    Found {
        run: u64,
        pair: usize,
        handicap: [f64; 2],
        stats: Option<BalanceStats>,
        fits: Vec<StoryView>,
        checked: u64,
        captions: CaptionTexts,
        /// The places an autopilot Stage Dive's auto fill put in, in order (Task 23c); empty when it filled none.
        places: Vec<String>,
    },
    /// The find of pair `pair` of run `run` could not be made, with why in words.
    FindFailed {
        run: u64,
        pair: usize,
        text: String,
    },
    /// The find of pair `pair` of run `run` was stopped before it ended.
    FindStopped {
        run: u64,
        pair: usize,
    },
    /// The title card asked for with `key`; `None` when that draft is no fight.
    PlanCard {
        key: u64,
        frame: Option<Frame>,
    },
    /// The answer to `DeleteVideo`: `problem` is `None` when the folder is gone (deleted, or not there to begin
    /// with), else why it is still there, in words (refused, or only partly deleted).
    VideoDeleted {
        folder: PathBuf,
        problem: Option<String>,
    },
    /// Something went wrong that no other event covers, in words.
    Problem {
        text: String,
    },
}

/// Called after every event is sent, from the engine's thread, so the interface wakes up and polls.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// Whether the engine's end of a seam ([`EngineSide`]) has been dropped, which is how an engine says it has
/// stopped: the real engine drops it only after its own threads have ended (or its wait for them ran out), the
/// sample engine when its thread ends.
#[derive(Debug, Default)]
struct Stopped {
    done: Mutex<bool>,
    bell: Condvar,
}

/// Held by the [`EngineSide`]: dropping it marks the engine stopped.
#[derive(Debug)]
struct StopMark(Arc<Stopped>);

impl Drop for StopMark {
    fn drop(&mut self) {
        *self.0.done.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.0.bell.notify_all();
    }
}

/// The interface's end of the seam.
pub struct EngineHandle {
    commands: Sender<Command>,
    events: Receiver<Event>,
    stopped: Arc<Stopped>,
}

impl EngineHandle {
    /// Sends a command and returns at once. A command for an engine that has stopped is dropped.
    pub fn send(&self, c: Command) {
        // The channel has no bound, so this never waits; an error only means the engine has gone.
        _ = self.commands.send(c);
    }

    /// The next event that has arrived, if any; never waits.
    pub fn poll(&self) -> Option<Event> {
        self.events.try_recv().ok()
    }

    /// Whether the engine has stopped (its end of the seam is gone).
    pub fn has_stopped(&self) -> bool {
        *self.stopped.done.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Sends `Shutdown` and waits up to `within` for the engine to stop. Returns whether it stopped in time. The one
    /// call that waits: it is for the app's exit, when nothing is drawn any more.
    pub fn stop(&self, within: Duration) -> bool {
        self.send(Command::Shutdown);
        let deadline = Instant::now() + within;
        let mut done = self.stopped.done.lock().unwrap_or_else(|e| e.into_inner());
        while !*done {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            done = self
                .stopped
                .bell
                .wait_timeout(done, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        true
    }
}

impl std::fmt::Debug for EngineHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EngineHandle").finish_non_exhaustive()
    }
}

/// What an engine thread keeps to answer the interface. Clone it for every thread that answers.
#[derive(Clone)]
pub struct EventSender {
    events: Sender<Event>,
    waker: Waker,
}

impl EventSender {
    /// Sends an event, then calls the waker. An event for an interface that has gone is dropped.
    pub fn emit(&self, e: Event) {
        if self.events.send(e).is_ok() {
            (self.waker)();
        }
    }
}

impl std::fmt::Debug for EventSender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventSender").finish_non_exhaustive()
    }
}

/// The engine's end of the seam. Dropping it tells the interface the engine has stopped
/// ([`EngineHandle::stop`]), so an engine keeps it until all its work has ended.
#[derive(Debug)]
pub struct EngineSide {
    pub commands: Receiver<Command>,
    pub events: EventSender,
    /// Never read: dropping it is what marks the engine stopped.
    _stopped: StopMark,
}

impl EngineSide {
    /// Sends an event through `events`, then calls the waker.
    pub fn emit(&self, e: Event) {
        self.events.emit(e);
    }
}

/// Both ends of a new seam. `waker` is called after every event the engine sends.
pub fn channel(waker: Waker) -> (EngineHandle, EngineSide) {
    let (command_tx, command_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();
    let stopped = Arc::new(Stopped::default());
    (
        EngineHandle {
            commands: command_tx,
            events: event_rx,
            stopped: stopped.clone(),
        },
        EngineSide {
            commands: command_rx,
            events: EventSender {
                events: event_tx,
                waker,
            },
            _stopped: StopMark(stopped),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn counting_waker() -> (Waker, Arc<AtomicUsize>) {
        let count = Arc::new(AtomicUsize::new(0));
        let c = count.clone();
        (Arc::new(move || _ = c.fetch_add(1, Ordering::SeqCst)), count)
    }

    #[test]
    fn events_reach_the_other_side() {
        let (waker, wakes) = counting_waker();
        let (handle, side) = channel(waker);
        assert!(handle.poll().is_none());

        side.emit(Event::Problem {
            text: "one".to_string(),
        });
        match handle.poll() {
            Some(Event::Problem { text }) => assert_eq!(text, "one"),
            other => panic!("expected the problem, got {other:?}"),
        }
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        assert!(handle.poll().is_none());

        let events = side.events.clone();
        std::thread::spawn(move || {
            events.emit(Event::Problem {
                text: "two".to_string(),
            })
        })
        .join()
        .unwrap();
        match handle.poll() {
            Some(Event::Problem { text }) => assert_eq!(text, "two"),
            other => panic!("expected the second problem, got {other:?}"),
        }
        assert_eq!(wakes.load(Ordering::SeqCst), 2);

        handle.send(Command::StopSearch);
        assert_eq!(side.commands.try_recv(), Ok(Command::StopSearch));
    }

    #[test]
    fn stop_waits_until_the_engine_side_is_gone() {
        let (handle, side) = channel(Arc::new(|| {}));
        assert!(!handle.has_stopped());
        // an engine that does not stop: the wait is bounded
        let began = Instant::now();
        assert!(!handle.stop(Duration::from_millis(50)));
        assert!(began.elapsed() >= Duration::from_millis(50));
        assert_eq!(side.commands.try_recv(), Ok(Command::Shutdown));
        // an engine that stops a moment after it is asked
        let engine = std::thread::spawn(move || {
            assert_eq!(side.commands.recv(), Ok(Command::Shutdown));
            std::thread::sleep(Duration::from_millis(30));
            drop(side);
        });
        assert!(handle.stop(Duration::from_secs(10)));
        assert!(handle.has_stopped());
        engine.join().unwrap();
        // once stopped, asking again answers at once
        let began = Instant::now();
        assert!(handle.stop(Duration::from_secs(10)));
        assert!(began.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn a_closed_seam_drops_quietly() {
        let (waker, wakes) = counting_waker();
        let (handle, side) = channel(waker);
        let events = side.events.clone();
        drop(side);
        handle.send(Command::Shutdown);
        drop(handle);
        events.emit(Event::Problem {
            text: "late".to_string(),
        });
        assert_eq!(wakes.load(Ordering::SeqCst), 0);
    }
}

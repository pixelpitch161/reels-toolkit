//! The render queue: the videos waiting, rendering and done, and the updates a rendering job sends.
//!
//! One job renders at a time (§9). The jobs are kept in one list: the waiting jobs' order in it is their order in
//! line, and a job that finishes moves to its end, so the finished jobs' order in it is the order they finished in.

use bf_core::fightfile::Game;
use serde::{Deserialize, Serialize};

use super::{JobId, NF};

/// The eight lines of a boxing job's check list, in the order a job goes through them. Focus and Flashes are no
/// longer checked in either game (the owner, Dec 18, 2026); their keys stay so a queue saved before still reads.
pub const STEP_ORDER: [StepKey; 8] = [
    StepKey::Soundtrack,
    StepKey::SafeZone,
    StepKey::Loudness,
    StepKey::Band,
    StepKey::LoopPoint,
    StepKey::Frames,
    StepKey::Encode,
    StepKey::Verify,
];

/// The ten lines of a Bar Fight or Stage Dive job's check list, in the order it goes through them: a boxing job's,
/// with the beat grid and the K.O. window after the loop point, the last of the checks before the render (Ruling 82).
pub const BAR_STEP_ORDER: [StepKey; 10] = [
    StepKey::Soundtrack,
    StepKey::SafeZone,
    StepKey::Loudness,
    StepKey::Band,
    StepKey::LoopPoint,
    StepKey::BeatGrid,
    StepKey::KoWindow,
    StepKey::Frames,
    StepKey::Encode,
    StepKey::Verify,
];

/// The lines of the check list of a job of `game`, in order.
pub fn step_order(game: Game) -> &'static [StepKey] {
    match game {
        Game::Boxing => &STEP_ORDER,
        Game::BarFight | Game::StageDive => &BAR_STEP_ORDER,
    }
}

/// How many finished jobs the queue keeps.
const KEEP_FINISHED: usize = 20;

/// What a queued video waits for before it may start (an autopilot run's When): a time, or the PC being idle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hold {
    /// Until this time, in seconds since 1970 UTC.
    At(u64),
    /// Until the PC has been idle for 10 minutes.
    Idle,
}

impl Hold {
    /// The hold lets its video start at `now` (seconds since 1970 UTC): for a time, it has come and it is still
    /// night on this PC's clock (until 7:00 AM; a video still waiting then waits for the same time the next night,
    /// `autopilot::night_lets_go`); for `Idle`, the PC is idle.
    pub fn lets_go(&self, now: u64, idle: bool) -> bool {
        use super::autopilot::{local_of, night_lets_go};
        match self {
            Hold::At(at) => night_lets_go(local_of(*at), local_of(now)),
            Hold::Idle => idle,
        }
    }

    /// When a hold for a time lets its video start, seen at `now`: `now` when it does, else the start of its next
    /// night (`autopilot::night_start`). `None` for `Idle`.
    pub fn next_start(&self, now: u64) -> Option<u64> {
        use super::autopilot::{local_of, night_start, utc_of};
        match self {
            Hold::At(_) if self.lets_go(now, false) => Some(now),
            Hold::At(at) => Some(utc_of(night_start(local_of(*at), local_of(now)))),
            Hold::Idle => None,
        }
    }
}

/// What a held video waits for, in words, for its queue row: "Waits for 2:00 AM" (this PC's time of day),
/// "Waits until the PC is idle".
pub fn hold_words(hold: &Hold) -> String {
    use chrono::Timelike as _;
    match hold {
        Hold::At(at) => {
            let local = i64::try_from(*at)
                .ok()
                .and_then(|at| chrono::DateTime::from_timestamp(at, 0))
                .map(|t| t.with_timezone(&chrono::Local));
            match local {
                Some(t) => format!(
                    "Waits for {}",
                    super::autopilot::clock_words(t.hour() as u8, t.minute() as u8)
                ),
                None => "Waits for its time".to_string(),
            }
        }
        Hold::Idle => "Waits until the PC is idle".to_string(),
    }
}

/// Everything a job needs to render one video, fixed when it is queued.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JobSpec {
    /// "Flute vs Trombone".
    pub title: String,
    /// The two fighters' colours, left then right.
    pub colors: [[u8; 3]; 2],
    /// The theme's shown name.
    pub theme: String,
    pub seed: u64,
    /// The whole fight file, as TOML: the job fights it again when it runs.
    pub fight_toml: String,
    /// The output folder the video's own folder goes in.
    pub out_root: std::path::PathBuf,
    /// The two fighters' roster names, left then right, for the matchup history. Missing in a job queued before
    /// the history was kept; such a job records nothing when it finishes.
    #[serde(default)]
    pub fighters: Option<[String; 2]>,
    /// The video's arena, story and request, fixed when it was queued (its folder comes when it is done). Missing
    /// in a job queued before the desk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facts: Option<crate::model::history::VideoFacts>,
    /// The video's own show choices, as its draft had them when it was queued; `None` takes Settings' as they
    /// stand when it starts (and in a job queued before the desk).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<crate::model::draft::ShowChoices>,
    /// What it waits for before it may start (an autopilot run's videos); `None` starts in turn, as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<Hold>,
}

impl JobSpec {
    /// The game the video is, as its facts say (boxing for a job queued before the desk kept them, which is before Bar
    /// Fight): its check list's lines are that game's ([`step_order`]).
    pub fn game(&self) -> Game {
        self.facts.as_ref().map_or(Game::Boxing, |f| f.game)
    }
}

/// One line of a job's check list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StepKey {
    Soundtrack,
    SafeZone,
    /// No longer checked (Dec 18, 2026); kept for queues saved before.
    Focus,
    Loudness,
    Band,
    /// No longer checked (Dec 18, 2026); kept for queues saved before.
    Flashes,
    LoopPoint,
    Frames,
    Encode,
    Verify,
    /// A Bar Fight's or a Stage Dive's beat grid: every hit (a Stage Dive's every step, push and dive) on its place on
    /// the music's grid (`bf_export`'s `hits_on_grid`, a Stage Dive's `pushes_on_grid`).
    BeatGrid,
    /// A Bar Fight's or a Stage Dive's K.O. window: the K.O. counts between 0:48.5 and 0:53.5 in a Bar Fight, between
    /// 0:49 and 0:53 in a Stage Dive (`bf_export`'s `ko_in_window`, each game's own).
    KoWindow,
}

impl StepKey {
    /// The queue file's format that first holds this line (`store::queue_file::QUEUE_FORMAT`): 2 for a Bar Fight's
    /// own lines, 1 for the rest.
    pub fn format(self) -> u32 {
        match self {
            StepKey::BeatGrid | StepKey::KoWindow => 2,
            _ => 1,
        }
    }
}

/// Where one line of the check list is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StepState {
    Todo,
    Now,
    Done,
    Failed,
}

/// One line of a job's check list, with an optional note ("1,171 of 1,830").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StepLine {
    pub key: StepKey,
    pub state: StepState,
    pub note: Option<String>,
}

/// What a failed job offers the owner to do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FailHint {
    OpenInSeeds,
    OpenInMusic,
    CheckFolder,
    InstallFfmpeg,
    None,
}

/// Where a job is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum JobState {
    Waiting,
    /// Frames drawn so far, of `total`.
    Rendering {
        done: u32,
        total: u32,
    },
    /// Saved in `folder`, in `seconds`; `winner` is the winning side (0 left, 1 right) and `finished_at` the
    /// time it finished, in seconds since 1970 UTC (both missing in a job saved before they were kept).
    Done {
        folder: std::path::PathBuf,
        seconds: f64,
        #[serde(default)]
        winner: Option<usize>,
        #[serde(default)]
        finished_at: u64,
    },
    /// Stopped: `headline` names the step, `detail` gives the numbers and what to do.
    Failed {
        headline: String,
        detail: String,
        hint: FailHint,
    },
    Cancelled,
}

/// One video in the queue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub id: JobId,
    pub spec: JobSpec,
    pub state: JobState,
    pub steps: Vec<StepLine>,
    /// The app closed while this job was rendering; it starts over.
    pub interrupted: bool,
}

/// The render queue, in order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Queue {
    pub jobs: Vec<Job>,
    /// Holds the next waiting job; the one rendering finishes.
    pub paused: bool,
    /// The id the next queued job gets.
    pub next_id: JobId,
}

impl Default for Queue {
    fn default() -> Queue {
        Queue::new()
    }
}

impl Queue {
    /// An empty queue, not paused, whose first job gets id 1.
    pub fn new() -> Queue {
        Queue {
            jobs: Vec::new(),
            paused: false,
            next_id: 1,
        }
    }

    /// Queues a video: it waits, last in line. Its id is `next_id`, which then counts up. Ids never run out in
    /// practice (`load_queue` refuses a file whose ids are near the top), but if `next_id` has reached the top, or a
    /// job already holds it, the lowest id no job holds is used instead, so an id is never given twice and nothing
    /// overflows.
    pub fn add(&mut self, spec: JobSpec) -> JobId {
        let id = match self.next_id {
            next if next < JobId::MAX && self.job(next).is_none() => {
                self.next_id = next + 1;
                next
            }
            _ => (1..JobId::MAX).find(|&id| self.job(id).is_none()).unwrap_or(JobId::MAX),
        };
        self.jobs.push(Job {
            id,
            spec,
            state: JobState::Waiting,
            steps: Vec::new(),
            interrupted: false,
        });
        id
    }

    pub fn job(&self, id: JobId) -> Option<&Job> {
        self.jobs.iter().find(|job| job.id == id)
    }

    fn index(&self, id: JobId) -> Option<usize> {
        self.jobs.iter().position(|job| job.id == id)
    }

    /// Takes a job out of the queue. Refused (false) for the job being rendered, which is cancelled instead, and for
    /// an id the queue does not hold.
    pub fn remove(&mut self, id: JobId) -> bool {
        match self.index(id) {
            Some(i) if !is_rendering(&self.jobs[i]) => {
                self.jobs.remove(i);
                true
            }
            _ => false,
        }
    }

    /// Moves a waiting job to place `to` among the waiting jobs (0 is next; a place past the end is last). Refused
    /// (false) for a job that is not waiting.
    pub fn move_to(&mut self, id: JobId, to: usize) -> bool {
        let Some(from) = self.index(id).filter(|&i| self.jobs[i].state == JobState::Waiting) else {
            return false;
        };
        let job = self.jobs.remove(from);
        let waiting: Vec<usize> = (0..self.jobs.len())
            .filter(|&i| self.jobs[i].state == JobState::Waiting)
            .collect();
        let at = match (waiting.get(to), waiting.last()) {
            (Some(&i), _) => i,
            (None, Some(&last)) => last + 1,
            (None, None) => from,
        };
        self.jobs.insert(at, job);
        true
    }

    /// Queues a failed or cancelled job again: it waits, last in line, with its check list cleared. Refused (false)
    /// for any other job.
    pub fn requeue(&mut self, id: JobId) -> bool {
        let Some(i) = self
            .index(id)
            .filter(|&i| matches!(self.jobs[i].state, JobState::Failed { .. } | JobState::Cancelled))
        else {
            return false;
        };
        let mut job = self.jobs.remove(i);
        job.state = JobState::Waiting;
        job.steps.clear();
        job.interrupted = false;
        self.jobs.push(job);
        true
    }

    /// The job being rendered, if any.
    pub fn rendering(&self) -> Option<JobId> {
        self.jobs.iter().find(|job| is_rendering(job)).map(|job| job.id)
    }

    /// The job to start next among those that wait for nothing (`waiting_free`): the first waiting one with no hold,
    /// or interrupted when the app closed. None while the queue is paused or a job is rendering.
    pub fn next_to_run(&self) -> Option<JobId> {
        self.next_where(|hold| hold.is_none())
    }

    /// The job to start next at `now` (seconds since 1970 UTC), with the PC `idle` or not: the first waiting one
    /// that waits for nothing (as `next_to_run`), whose time has come in its night (`Hold::lets_go`), or held for
    /// `Hold::Idle` while idle. A video queued from the desk (no hold) thus starts before run videos still held,
    /// wherever it is in line. None while the queue is paused or a job is rendering.
    pub fn next_to_run_at(&self, now: u64, idle: bool) -> Option<JobId> {
        self.next_where(|hold| hold.is_none_or(|h| h.lets_go(now, idle)))
    }

    fn next_where(&self, free: impl Fn(Option<&Hold>) -> bool) -> Option<JobId> {
        if self.paused || self.rendering().is_some() {
            return None;
        }
        self.jobs
            .iter()
            .find(|job| job.state == JobState::Waiting && (job.interrupted || free(job.spec.hold.as_ref())))
            .map(|job| job.id)
    }

    /// Waiting jobs that wait for nothing but their turn: no hold, or interrupted when the app closed (it was
    /// rendering, so its hold had let it go).
    pub fn waiting_free(&self) -> usize {
        self.jobs
            .iter()
            .filter(|job| job.state == JobState::Waiting && (job.spec.hold.is_none() || job.interrupted))
            .count()
    }

    /// Starts a job: it renders from frame 0 of 1,830, its game's check lines are to do, and it is no longer marked as
    /// interrupted. Only a waiting job starts, and only while no other job renders; otherwise nothing changes.
    pub fn start(&mut self, id: JobId) {
        if self.rendering().is_some() {
            return;
        }
        let Some(job) = self.jobs.iter_mut().find(|job| job.id == id) else {
            return;
        };
        if job.state != JobState::Waiting {
            return;
        }
        job.state = JobState::Rendering { done: 0, total: NF };
        job.steps = step_order(job.spec.game())
            .iter()
            .map(|&key| StepLine {
                key,
                state: StepState::Todo,
                note: None,
            })
            .collect();
        job.interrupted = false;
    }

    /// Takes in what the rendering job reports. An update for a job that is not rendering (one that arrives after a
    /// cancel, say) is late and changes nothing. A job that finishes moves to the end of the list, so it is the
    /// newest finished one.
    pub fn apply(&mut self, id: JobId, update: JobUpdate) {
        let Some(i) = self.index(id).filter(|&i| is_rendering(&self.jobs[i])) else {
            return;
        };
        let job = &mut self.jobs[i];
        let finished = match update {
            JobUpdate::Step { key, state, note } => {
                match job.steps.iter_mut().find(|line| line.key == key) {
                    Some(line) => {
                        line.state = state;
                        line.note = note;
                    }
                    None => job.steps.push(StepLine { key, state, note }),
                }
                false
            }
            JobUpdate::Frames { done, total, .. } => {
                job.state = JobState::Rendering { done, total };
                false
            }
            JobUpdate::Done {
                folder,
                seconds,
                winner,
                finished_at,
            } => {
                job.state = JobState::Done {
                    folder,
                    seconds,
                    winner,
                    finished_at,
                };
                true
            }
            JobUpdate::Failed { headline, detail, hint } => {
                job.state = JobState::Failed { headline, detail, hint };
                true
            }
            JobUpdate::Cancelled => {
                job.state = JobState::Cancelled;
                true
            }
        };
        if finished {
            let job = self.jobs.remove(i);
            self.jobs.push(job);
        }
    }

    /// How many jobs are rendering and how many wait.
    pub fn counts(&self) -> (usize, usize) {
        let rendering = self.jobs.iter().filter(|job| is_rendering(job)).count();
        let waiting = self.jobs.iter().filter(|job| job.state == JobState::Waiting).count();
        (rendering, waiting)
    }

    /// The jobs in the order the queue shows them: the one rendering, then the waiting ones in line, then the
    /// finished ones, newest first.
    pub fn shown(&self) -> Vec<JobId> {
        let ids = |keep: fn(&Job) -> bool| self.jobs.iter().filter(move |job| keep(job)).map(|job| job.id);
        ids(is_rendering)
            .chain(ids(|job| job.state == JobState::Waiting))
            .chain(ids(is_finished).collect::<Vec<_>>().into_iter().rev())
            .collect()
    }

    /// A job marked as rendering waits again, first in line, marked as interrupted and with its check list cleared:
    /// it starts over. What `after_restart` does to such a job, and what the queue file holds for it.
    /// More than one such job (a hand-edited file) all go first in line, in the order the list held them.
    pub(crate) fn rendering_waits_again(&mut self) {
        let Some(first) = self.jobs.iter().position(is_rendering) else {
            return;
        };
        let (mut again, rest): (Vec<Job>, Vec<Job>) =
            std::mem::take(&mut self.jobs).into_iter().partition(is_rendering);
        self.jobs = rest;
        for job in &mut again {
            job.state = JobState::Waiting;
            job.steps.clear();
            job.interrupted = true;
        }
        // The jobs before `first` are where they were, so `first` is still a place in the shorter list.
        let first_waiting = self
            .jobs
            .iter()
            .position(|job| job.state == JobState::Waiting)
            .unwrap_or(self.jobs.len());
        let at = first_waiting.min(first);
        self.jobs.splice(at..at, again);
    }

    /// After the app starts with a saved queue: a job still marked as rendering waits again, first in line and marked
    /// as interrupted, and the queue is paused if anything waits for nothing but its turn, so nothing starts before
    /// the owner says so. Held videos alone do not pause it: they still wait for their own time (an autopilot run's
    /// Tonight goes on after the app was closed and opened again). Returns how many waiting jobs are marked as
    /// interrupted, by this call or by the file.
    pub fn after_restart(&mut self) -> usize {
        self.rendering_waits_again();
        if self.waiting_free() > 0 {
            self.paused = true;
        }
        self.jobs
            .iter()
            .filter(|job| job.state == JobState::Waiting && job.interrupted)
            .count()
    }

    /// Keeps the 20 newest finished jobs and drops older ones.
    pub fn trim(&mut self) {
        let finished = self.jobs.iter().filter(|job| is_finished(job)).count();
        let mut drop = finished.saturating_sub(KEEP_FINISHED);
        self.jobs.retain(|job| {
            if drop > 0 && is_finished(job) {
                drop -= 1;
                false
            } else {
                true
            }
        });
    }
}

fn is_rendering(job: &Job) -> bool {
    matches!(job.state, JobState::Rendering { .. })
}

fn is_finished(job: &Job) -> bool {
    matches!(
        job.state,
        JobState::Done { .. } | JobState::Failed { .. } | JobState::Cancelled
    )
}

/// What a rendering job reports, through `seam::Event::Job`.
#[derive(Clone, Debug, PartialEq)]
pub enum JobUpdate {
    /// A line of the check list moved on.
    Step {
        key: StepKey,
        state: StepState,
        note: Option<String>,
    },
    /// Frames drawn so far; `seconds` since the first frame was drawn.
    Frames {
        done: u32,
        total: u32,
        seconds: f32,
    },
    /// Saved in `folder`, in `seconds`; `winner` is the winning side, `finished_at` seconds since 1970 UTC.
    Done {
        folder: std::path::PathBuf,
        seconds: f64,
        winner: Option<usize>,
        finished_at: u64,
    },
    Failed {
        headline: String,
        detail: String,
        hint: FailHint,
    },
    Cancelled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_queue_saved_before_fighters_were_kept_still_loads() {
        let text = r#"{"jobs":[{"id":1,"spec":{"title":"Flute vs Trombone","colors":[[1,2,3],[4,5,6]],
            "theme":"Big top","seed":18433,"fight_toml":"seed = 18433","out_root":"Videos"},
            "state":{"Done":{"folder":"Videos/flute_vs_trombone","seconds":48.0}},"steps":[],"interrupted":false}],
            "paused":false,"next_id":2}"#;
        let queue: Queue = serde_json::from_str(text).unwrap();
        let job = &queue.jobs[0];
        assert_eq!(job.spec.fighters, None);
        assert!(matches!(
            job.state,
            JobState::Done {
                winner: None,
                finished_at: 0,
                ..
            }
        ));
    }

    #[test]
    fn a_queue_round_trips_through_serde() {
        let spec = JobSpec {
            fighters: None,
            title: "Flute vs Trombone".to_string(),
            colors: [[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]],
            theme: "Big top".to_string(),
            seed: 18433,
            fight_toml: "seed = 18433\n".to_string(),
            out_root: std::path::PathBuf::from("Videos/BALLFIGHT"),
            facts: None,
            show: None,
            hold: None,
        };
        let job = |id, state| Job {
            id,
            spec: spec.clone(),
            state,
            steps: vec![StepLine {
                key: StepKey::Encode,
                state: StepState::Failed,
                note: Some("ffmpeg stopped".to_string()),
            }],
            interrupted: id == 2,
        };
        let queue = Queue {
            jobs: vec![
                job(1, JobState::Waiting),
                job(
                    2,
                    JobState::Rendering {
                        done: 1_171,
                        total: 1_830,
                    },
                ),
                job(
                    3,
                    JobState::Done {
                        winner: None,
                        finished_at: 0,
                        folder: "Videos/BALLFIGHT/flute_vs_trombone".into(),
                        seconds: 48.0,
                    },
                ),
                job(
                    4,
                    JobState::Failed {
                        headline: "The video could not be made".to_string(),
                        detail: "Nothing was saved.".to_string(),
                        hint: FailHint::None,
                    },
                ),
                job(5, JobState::Cancelled),
            ],
            paused: true,
            next_id: 6,
        };
        let text = serde_json::to_string(&queue).unwrap();
        assert_eq!(serde_json::from_str::<Queue>(&text).unwrap(), queue);
    }

    #[test]
    fn a_held_job_round_trips() {
        let facts = crate::model::history::VideoFacts {
            venue: "concert_hall".to_string(),
            run: Some(4),
            post_day: chrono::NaiveDate::from_ymd_opt(2026, 12, 16),
            ..Default::default()
        };
        for hold in [Hold::At(1_765_800_000), Hold::Idle] {
            let held = JobSpec {
                hold: Some(hold),
                facts: Some(facts.clone()),
                ..spec("Flute vs Tuba")
            };
            let text = serde_json::to_string(&held).unwrap();
            assert!(text.contains("\"post_day\":\"2026-12-16\""), "{text}");
            assert_eq!(serde_json::from_str::<JobSpec>(&text).unwrap(), held, "{text}");
        }
        let free = spec("Flute vs Tuba");
        let text = serde_json::to_string(&free).unwrap();
        assert!(!text.contains("hold"), "{text}");
        assert_eq!(serde_json::from_str::<JobSpec>(&text).unwrap(), free);
    }

    fn spec(title: &str) -> JobSpec {
        JobSpec {
            fighters: None,
            title: title.to_string(),
            colors: [[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]],
            theme: "Big top".to_string(),
            seed: 18433,
            fight_toml: "seed = 18433\n".to_string(),
            out_root: std::path::PathBuf::from("Videos/BALLFIGHT"),
            facts: None,
            show: None,
            hold: None,
        }
    }

    fn done() -> JobUpdate {
        JobUpdate::Done {
            winner: None,
            finished_at: 0,
            folder: "Videos/BALLFIGHT/flute_vs_trombone".into(),
            seconds: 48.0,
        }
    }

    fn failed() -> JobUpdate {
        JobUpdate::Failed {
            headline: "The video could not be made".to_string(),
            detail: "ffmpeg stopped while it encoded the video, so nothing was saved.".to_string(),
            hint: FailHint::None,
        }
    }

    fn encode_failed() -> JobUpdate {
        JobUpdate::Step {
            key: StepKey::Encode,
            state: StepState::Failed,
            note: Some("ffmpeg stopped".to_string()),
        }
    }

    fn state(q: &Queue, id: JobId) -> JobState {
        q.job(id).unwrap().state.clone()
    }

    #[test]
    fn a_new_queue_is_empty() {
        let q = Queue::new();
        assert!(q.jobs.is_empty());
        assert!(!q.paused);
        assert_eq!(q.next_id, 1);
        assert_eq!(Queue::default(), q);
        assert_eq!(q.counts(), (0, 0));
        assert_eq!(q.next_to_run(), None);
    }

    #[test]
    fn ids_count_up() {
        let mut q = Queue::new();
        assert_eq!(q.add(spec("Flute vs Trombone")), 1);
        assert_eq!(q.add(spec("Tuba vs Bass drum")), 2);
        assert_eq!(q.add(spec("Oboe vs Harp")), 3);
        assert!(q.remove(3));
        // An id is never given out twice, even after its job is gone.
        assert_eq!(q.add(spec("Oboe vs Harp")), 4);
        assert_eq!(q.next_id, 5);
        assert_eq!(q.job(1).unwrap().spec.title, "Flute vs Trombone");
        assert_eq!(q.job(3), None);
        let job = q.job(4).unwrap();
        assert_eq!(job.state, JobState::Waiting);
        assert!(job.steps.is_empty());
        assert!(!job.interrupted);
        assert_eq!(q.shown(), vec![1, 2, 4]);
    }

    #[test]
    fn ids_at_the_top_never_overflow_or_repeat() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        q.next_id = JobId::MAX;
        // The top is not given out; the lowest free id is, and nothing panics.
        assert_eq!(q.add(spec("B")), 2);
        assert_eq!(q.add(spec("C")), 3);
        assert_eq!(q.next_id, JobId::MAX);
        assert!(q.remove(a));
        assert_eq!(q.add(spec("D")), 1);
        // A next id that a job already holds is not given twice either.
        let mut odd = Queue::new();
        odd.add(spec("E"));
        odd.next_id = 1;
        assert_eq!(odd.add(spec("F")), 2);
        let ids: Vec<JobId> = odd.jobs.iter().map(|job| job.id).collect();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn one_job_at_a_time() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        assert_eq!(q.next_to_run(), Some(a));
        q.start(a);
        assert_eq!(q.rendering(), Some(a));
        assert_eq!(q.next_to_run(), None);
        assert_eq!(q.counts(), (1, 1));
        q.apply(a, done());
        assert_eq!(q.rendering(), None);
        assert_eq!(q.next_to_run(), Some(b));
        q.paused = true;
        assert_eq!(q.next_to_run(), None);
        q.paused = false;
        assert_eq!(q.next_to_run(), Some(b));
    }

    #[test]
    fn the_running_job_cannot_be_removed() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        q.start(a);
        assert!(!q.remove(a));
        assert_eq!(q.rendering(), Some(a));
        assert!(q.remove(b));
        assert!(!q.remove(b));
        assert_eq!(q.shown(), vec![a]);
        // Once it has finished it can go.
        q.apply(a, done());
        assert!(q.remove(a));
        assert!(q.jobs.is_empty());
    }

    #[test]
    fn moving_reorders_waiting_jobs_only() {
        let mut q = Queue::new();
        let d = q.add(spec("D"));
        let r = q.add(spec("R"));
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        let c = q.add(spec("C"));
        q.start(d);
        q.apply(d, done());
        q.start(r);
        assert!(q.move_to(c, 0));
        assert_eq!(q.shown(), vec![r, c, a, b, d]);
        assert!(q.move_to(c, 99));
        assert_eq!(q.shown(), vec![r, a, b, c, d]);
        assert!(q.move_to(c, 1));
        assert_eq!(q.shown(), vec![r, a, c, b, d]);
        // A finished job, the rendering job and an unknown id stay where they are.
        assert!(!q.move_to(d, 0));
        assert!(!q.move_to(r, 2));
        assert!(!q.move_to(77, 0));
        assert_eq!(q.shown(), vec![r, a, c, b, d]);
    }

    #[test]
    fn requeue_goes_last_with_clean_steps() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        let c = q.add(spec("C"));
        q.start(a);
        q.apply(a, encode_failed());
        q.apply(a, failed());
        assert!(q.requeue(a));
        let job = q.job(a).unwrap();
        assert_eq!(job.state, JobState::Waiting);
        assert!(job.steps.is_empty());
        assert_eq!(q.shown(), vec![b, c, a]);
        // A cancelled job can be queued again too.
        q.start(b);
        q.apply(b, JobUpdate::Cancelled);
        assert!(q.requeue(b));
        assert_eq!(q.shown(), vec![c, a, b]);
        // A waiting, rendering or finished job cannot.
        assert!(!q.requeue(c));
        q.start(c);
        assert!(!q.requeue(c));
        q.apply(c, done());
        assert!(!q.requeue(c));
        assert!(!q.requeue(77));
    }

    /// A job's check list is its game's: a Bar Fight's has the beat grid and the K.O. window after the loop point
    /// (final review C, Task 21 #1); a boxing job's is as it was. Neither has the Focus or the Flashes line, which are
    /// no longer checked.
    #[test]
    fn a_job_starts_with_its_games_lines() {
        let mut q = Queue::new();
        let bar = q.add(JobSpec {
            facts: Some(crate::model::history::VideoFacts {
                game: Game::BarFight,
                ..Default::default()
            }),
            ..spec("Trumpet vs Tuba")
        });
        let boxing = q.add(spec("Flute vs Trombone"));
        let keys = |q: &Queue, id: JobId| q.job(id).unwrap().steps.iter().map(|l| l.key).collect::<Vec<_>>();
        assert_eq!(q.job(bar).unwrap().spec.game(), Game::BarFight);
        assert_eq!(q.job(boxing).unwrap().spec.game(), Game::Boxing);
        q.start(bar);
        assert_eq!(keys(&q, bar), BAR_STEP_ORDER.to_vec());
        assert_eq!(step_order(Game::BarFight), BAR_STEP_ORDER);
        for gone in [StepKey::Focus, StepKey::Flashes] {
            assert!(
                !STEP_ORDER.contains(&gone) && !BAR_STEP_ORDER.contains(&gone),
                "{gone:?}"
            );
        }
        q.apply(bar, done());
        q.start(boxing);
        assert_eq!(keys(&q, boxing), STEP_ORDER.to_vec());
        assert_eq!(step_order(Game::Boxing), STEP_ORDER);
    }

    #[test]
    fn updates_change_the_job() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        q.start(a);
        assert_eq!(state(&q, a), JobState::Rendering { done: 0, total: NF });
        let lines = &q.job(a).unwrap().steps;
        assert_eq!(lines.iter().map(|l| l.key).collect::<Vec<_>>(), STEP_ORDER.to_vec());
        assert!(lines.iter().all(|l| l.state == StepState::Todo && l.note.is_none()));

        q.apply(
            a,
            JobUpdate::Step {
                key: StepKey::Frames,
                state: StepState::Now,
                note: Some("1,171 of 1,830".to_string()),
            },
        );
        let frames = q.job(a).unwrap().steps[5].clone();
        assert_eq!(
            frames,
            StepLine {
                key: StepKey::Frames,
                state: StepState::Now,
                note: Some("1,171 of 1,830".to_string()),
            }
        );
        q.apply(
            a,
            JobUpdate::Frames {
                done: 1_171,
                total: 1_830,
                seconds: 40.5,
            },
        );
        assert_eq!(
            state(&q, a),
            JobState::Rendering {
                done: 1_171,
                total: 1_830
            }
        );
        q.apply(a, done());
        assert_eq!(
            state(&q, a),
            JobState::Done {
                winner: None,
                finished_at: 0,
                folder: "Videos/BALLFIGHT/flute_vs_trombone".into(),
                seconds: 48.0,
            }
        );

        let b = q.add(spec("B"));
        q.start(b);
        q.apply(b, encode_failed());
        q.apply(b, failed());
        let JobState::Failed { headline, hint, .. } = state(&q, b) else {
            panic!("{:?}", state(&q, b));
        };
        assert_eq!(headline, "The video could not be made");
        assert_eq!(hint, FailHint::None);
        // The failed step keeps its line.
        let encode = &q.job(b).unwrap().steps[6];
        assert_eq!(encode.key, StepKey::Encode);
        assert_eq!(encode.state, StepState::Failed);
        assert_eq!(encode.note.as_deref(), Some("ffmpeg stopped"));

        let c = q.add(spec("C"));
        q.start(c);
        q.apply(c, JobUpdate::Cancelled);
        assert_eq!(state(&q, c), JobState::Cancelled);
    }

    #[test]
    fn a_late_update_does_not_bring_a_job_back() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        q.start(a);
        q.apply(a, JobUpdate::Cancelled);
        // The engine's last frame count arrives after the cancel; the job stays cancelled and the next one may run.
        q.apply(
            a,
            JobUpdate::Frames {
                done: 12,
                total: 1_830,
                seconds: 0.4,
            },
        );
        q.apply(a, encode_failed());
        q.apply(a, done());
        assert_eq!(state(&q, a), JobState::Cancelled);
        assert!(q.job(a).unwrap().steps.iter().all(|l| l.state == StepState::Todo));
        // A waiting job is not touched by updates either.
        q.apply(b, done());
        assert_eq!(state(&q, b), JobState::Waiting);
        assert_eq!(q.next_to_run(), Some(b));
    }

    // Review Focus 4
    #[test]
    fn a_failed_job_lets_the_next_one_run() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        let c = q.add(spec("C"));
        q.start(a);
        q.apply(a, encode_failed());
        q.apply(a, failed());
        assert_eq!(q.rendering(), None);
        assert_eq!(q.next_to_run(), Some(b));
        q.start(b);
        q.apply(b, JobUpdate::Cancelled);
        assert_eq!(q.next_to_run(), Some(c));
        assert_eq!(q.counts(), (0, 1));
    }

    // Review Focus 4
    #[test]
    fn after_a_restart_the_interrupted_job_waits() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        let c = q.add(spec("C"));
        q.start(a);
        // C was moved to the front of the line while A rendered.
        assert!(q.move_to(c, 0));
        q.apply(
            a,
            JobUpdate::Frames {
                done: 600,
                total: 1_830,
                seconds: 20.0,
            },
        );
        assert_eq!(q.after_restart(), 1);
        let job = q.job(a).unwrap();
        assert_eq!(job.state, JobState::Waiting);
        assert!(job.interrupted);
        assert!(job.steps.is_empty());
        assert!(q.paused);
        assert_eq!(q.rendering(), None);
        // It was the one rendering, so it is first in line again.
        assert_eq!(q.shown(), vec![a, c, b]);
        // Paused: nothing starts until the owner says so.
        assert_eq!(q.next_to_run(), None);
        q.paused = false;
        assert_eq!(q.next_to_run(), Some(a));
        // Asking again counts the mark already there.
        assert_eq!(q.after_restart(), 1);
        q.start(a);
        assert!(!q.job(a).unwrap().interrupted);

        // With nothing waiting the queue is not paused.
        let mut idle = Queue::new();
        let d = idle.add(spec("D"));
        idle.start(d);
        idle.apply(d, done());
        assert_eq!(idle.after_restart(), 0);
        assert!(!idle.paused);
        assert_eq!(Queue::new().after_restart(), 0);
        assert!(!Queue::new().paused);

        // Jobs that simply wait pause the queue but are not counted as interrupted.
        let mut waiting = Queue::new();
        waiting.add(spec("E"));
        assert_eq!(waiting.after_restart(), 0);
        assert!(waiting.paused);
    }

    #[test]
    fn shown_order() {
        let mut q = Queue::new();
        let a = q.add(spec("A"));
        let b = q.add(spec("B"));
        let c = q.add(spec("C"));
        let d = q.add(spec("D"));
        let e = q.add(spec("E"));
        q.start(b);
        q.apply(b, failed());
        q.start(a);
        q.apply(a, done());
        q.start(c);
        assert!(q.move_to(e, 0));
        // Rendering, then waiting in line, then finished newest first (A finished after B).
        assert_eq!(q.shown(), vec![c, e, d, a, b]);
        assert_eq!(q.counts(), (1, 2));
    }

    #[test]
    fn trim_keeps_20_finished() {
        let mut q = Queue::new();
        for n in 1..=25 {
            let id = q.add(spec(&format!("Job {n}")));
            q.start(id);
            q.apply(id, if n % 3 == 0 { failed() } else { done() });
        }
        let w = q.add(spec("Waiting"));
        let r = q.add(spec("Rendering"));
        q.start(r);
        q.trim();
        let mut expected = vec![r, w];
        expected.extend((6..=25).rev());
        assert_eq!(q.shown(), expected);
        assert_eq!(q.jobs.len(), 22);
        // Trimming again changes nothing.
        let before = q.clone();
        q.trim();
        assert_eq!(q, before);
    }

    fn held(title: &str, hold: Hold) -> JobSpec {
        JobSpec {
            hold: Some(hold),
            ..spec(title)
        }
    }

    #[test]
    fn held_jobs_wait_and_free_jobs_go_first() {
        let mut q = Queue::new();
        let tonight = q.add(held("Tonight", Hold::At(10_000)));
        let idle = q.add(held("Idle", Hold::Idle));
        let free = q.add(spec("Free"));
        // Before the time and with the PC in use, only the free job may start, though it is last in line.
        assert_eq!(q.next_to_run_at(9_999, false), Some(free));
        assert_eq!(q.next_to_run(), Some(free));
        q.start(free);
        assert_eq!(q.next_to_run_at(9_999, false), None);
        q.apply(free, done());
        assert_eq!(q.next_to_run_at(9_999, false), None);
        assert_eq!(q.next_to_run(), None);
        // The PC idle frees the idle hold; the time come frees the timed one, first in line.
        assert_eq!(q.next_to_run_at(9_999, true), Some(idle));
        assert_eq!(q.next_to_run_at(10_000, false), Some(tonight));
        assert_eq!(q.next_to_run_at(10_000, true), Some(tonight));
        // A paused queue starts nothing, held or not.
        q.paused = true;
        assert_eq!(q.next_to_run_at(10_000, true), None);
        q.paused = false;
        // One at a time still.
        q.start(tonight);
        assert_eq!(q.next_to_run_at(10_000, true), None);
    }

    #[test]
    fn held_jobs_do_not_pause_the_queue_after_a_restart() {
        let mut q = Queue::new();
        q.add(held("Tonight", Hold::At(10_000)));
        q.add(held("Idle", Hold::Idle));
        assert_eq!(q.after_restart(), 0);
        assert!(!q.paused, "held videos wait for their own time, not for Resume");
        // A free waiting job, or an interrupted held one, still pauses it.
        let mut free = q.clone();
        free.add(spec("Free"));
        free.after_restart();
        assert!(free.paused);
        let mut cut = q.clone();
        let id = cut.jobs[0].id;
        cut.start(id);
        assert_eq!(cut.after_restart(), 1);
        assert!(cut.paused);
    }

    /// The app closed while a night's video was rendering and opened again the next day: "Resume the queue to render
    /// it" does that at once. Its hold had let it go already, so it does not wait for the night again.
    #[test]
    fn an_interrupted_held_job_renders_on_resume() {
        for hold in [Hold::At(10_000), Hold::Idle] {
            let mut q = Queue::new();
            let cut = q.add(held("Cut", hold));
            let other = q.add(held("Other", hold));
            q.start(cut);
            assert_eq!(q.after_restart(), 1);
            assert!(q.paused);
            assert_eq!(q.next_to_run_at(9_999, false), None, "paused");
            q.paused = false;
            assert_eq!(q.next_to_run_at(9_999, false), Some(cut), "{hold:?}");
            assert_eq!(q.next_to_run(), Some(cut), "{hold:?}");
            // the other one was not let go yet
            q.start(cut);
            q.apply(cut, done());
            assert_eq!(q.next_to_run_at(9_999, false), None, "{hold:?}");
            assert_eq!(q.job(other).map(|j| j.state.clone()), Some(JobState::Waiting));
        }
    }

    #[test]
    fn hold_words_say_what_it_waits_for() {
        use chrono::TimeZone as _;
        let local = |h, m| {
            let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 15)
                .unwrap()
                .and_hms_opt(h, m, 0)
                .unwrap();
            chrono::Local.from_local_datetime(&at).earliest().unwrap().timestamp() as u64
        };
        assert_eq!(hold_words(&Hold::At(local(2, 0))), "Waits for 2:00 AM");
        assert_eq!(hold_words(&Hold::At(local(23, 30))), "Waits for 11:30 PM");
        assert_eq!(hold_words(&Hold::Idle), "Waits until the PC is idle");
    }
}

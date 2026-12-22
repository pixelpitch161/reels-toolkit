//! Render jobs: `Enqueue`, `RunJob`, `CancelJob` and `CheckTools`.
//!
//! - `Enqueue` makes the draft's fight file (it must have a seed) and answers `Enqueued` with the job's spec, or
//!   `EnqueueFailed` with the reason in words. It is quick, so it is answered on the coordinator, in order.
//! - `RunJob` fights the job's fight file again (recording on) and renders it with `bf_export::run_job` on a thread
//!   of its own, with `ctx.workers()` drawing threads (the render keeps them while the preview draws: the preview is
//!   the one that may skip frames) and the engine's `clip` as the frames; a Bar Fight's file is played by
//!   `bf_barfight` (its shots' paths kept) and rendered with `bf_export::run_bar_job`. Its [`JobEvent`]s become
//!   `Event::Job` updates through [`Steps`]: a stage makes its line `Now` and the lines before it `Done`, a check makes
//!   its line `Done` or `Failed` with the check's summary as the note, frame counts are sent ten a second at most (and
//!   the last one always), success makes every line `Done` and answers `Done`. A failure answers [`failure`]'s words.
//!   Starting the next job is the state's business: it sends one `RunJob` per job. A `RunJob` while another job
//!   renders cancels the older one quietly (nothing more is sent for it). A Stage Dive's fight file is played as
//!   its match ([`dive::job`]) and rendered with `bf_export::run_dive_job`, with the same events, progress, cancel
//!   and output.
//! - `CancelJob` sets the running job's cancel flag; the job answers `Cancelled` once `run_job` has returned, so the
//!   half-made video's temporary folder is already gone. `run_job` looks at the flag within about a second
//!   everywhere except inside the soundtrack build (about 4 s), which runs to its end first.
//! - `CheckTools` looks for ffmpeg on a thread of its own: `Tools` with its version and where it came from
//!   ("ffmpeg 9.0.2, comes with the app" or "ffmpeg 9.0.2, found on this PC"), or "ffmpeg was not found on this
//!   PC.".
//!
//! ffmpeg is found by `bf_export::find_ffmpeg` (`BALLFIGHT_FFMPEG`, then the app's own `ffmpeg\` folder beside the
//! program, then the `PATH`); `run_job` asks for it again
//! before any work, so a missing ffmpeg, like a folder that cannot be used, is refused before anything is written.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bf_core::fightfile::{FightFile, Game};
use bf_core::recording::Recording;
use bf_export::{CheckResult, EncodeSpeed, ExportError, JobEvent, JobOpts, run_bar_job, run_dive_job, run_job, stage};
use bf_stagedive::record::Match;

use super::convert::{self, fight_file, plain};
use super::{Ctx, dive};
use crate::model::draft::Draft;
use crate::model::queue::{FailHint, JobSpec, JobUpdate, StepKey, StepState, step_order};
use crate::model::{EncodeChoice, FrameRate, JobId};
use crate::seam::{Command, Event};
use crate::wording;

/// Frame counts are sent at most this often (ten a second); the last one is always sent.
const FRAMES_EVERY: Duration = Duration::from_millis(100);

/// The six lines the checks before the render fill, in the check list's order.
const CHECK_LINES: [StepKey; 6] = [
    StepKey::SafeZone,
    StepKey::Focus,
    StepKey::Loudness,
    StepKey::Band,
    StepKey::Flashes,
    StepKey::LoopPoint,
];

/// The seven lines a Bar Fight's or a Stage Dive's checks before the render fill, in its check list's order: boxing's
/// but the focus, which `bf_export`'s bar and dive jobs never run (neither picture has a lens), then the beat grid
/// and the K.O. window (Ruling 82).
const BAR_CHECK_LINES: [StepKey; 7] = [
    StepKey::SafeZone,
    StepKey::Loudness,
    StepKey::Band,
    StepKey::Flashes,
    StepKey::LoopPoint,
    StepKey::BeatGrid,
    StepKey::KoWindow,
];

/// What `CheckTools` answers when ffmpeg cannot be used.
const NO_FFMPEG: &str = "ffmpeg was not found on this PC.";

/// The headline of a job that stopped for a reason that is not a check, ffmpeg or the folder.
pub(super) const NOT_MADE: &str = "The video could not be made";

/// One job that renders: its id, its cancel flag, and whether its one last word (`Done`, `Failed` or
/// `Cancelled`) has been sent; after it, nothing more is sent for the job.
struct Running {
    id: JobId,
    cancel: Arc<AtomicBool>,
    answered: Arc<AtomicBool>,
}

/// Sends `update` for job `id` unless the job has already had its last word. A last word (`Done`, `Failed`,
/// `Cancelled`) claims `answered` first, so each started job gets exactly one, whoever sends it (its thread, the
/// panic answer, or a newer `RunJob` that replaces it).
fn send_update(ctx: &Ctx, id: JobId, answered: &AtomicBool, update: JobUpdate) {
    let last = matches!(
        update,
        JobUpdate::Done { .. } | JobUpdate::Failed { .. } | JobUpdate::Cancelled
    );
    let may = if last {
        !answered.swap(true, Ordering::SeqCst)
    } else {
        !answered.load(Ordering::SeqCst)
    };
    if may && !ctx.stopping() {
        ctx.emit(Event::Job { id, update });
    }
}

/// What this handler keeps between commands: the jobs still running (normally one; a replaced job stays listed
/// until its thread has let go of its flag).
#[derive(Default)]
pub struct State {
    running: Vec<Running>,
}

/// Takes one command and returns at once; long work goes to its own thread (`Ctx::spawn`).
pub fn handle(state: &mut State, ctx: &Ctx, command: Command) {
    // A job whose thread has ended leaves the only clone of its flag here.
    state.running.retain(|r| Arc::strong_count(&r.cancel) > 1);
    match command {
        Command::Enqueue {
            draft,
            out_root,
            facts,
            hold,
        } => ctx.emit(enqueue(&draft, out_root, facts.map(|f| *f), hold)),
        Command::RunJob {
            id,
            fight_toml,
            out_root,
            speed,
            fps,
        } => run(state, ctx, id, fight_toml, out_root, speed, fps),
        Command::CancelJob { id } => {
            for r in state.running.iter().filter(|r| r.id == id) {
                r.cancel.store(true, Ordering::SeqCst);
            }
        }
        Command::CheckTools => {
            ctx.spawn(
                "engine: tools",
                "looking for ffmpeg",
                |ctx| {
                    let ffmpeg = tools_answer(bf_export::find_ffmpeg());
                    if !ctx.stopping() {
                        ctx.emit(Event::Tools { ffmpeg });
                    }
                },
                |_| Event::Tools {
                    ffmpeg: Err(NO_FFMPEG.to_string()),
                },
            );
        }
        // The coordinator sends this handler nothing else.
        _ => {}
    }
}

/// What `CheckTools` answers for the ffmpeg found: its version and where it came from ("ffmpeg 9.0.2, comes with
/// the app", or "ffmpeg 9.0.2, found on this PC" for the setting's or the `PATH`'s).
fn tools_line(f: &bf_export::Ffmpeg) -> String {
    match f.source {
        bf_export::FfmpegSource::WithTheApp => format!("{}, comes with the app", f.version),
        bf_export::FfmpegSource::Setting | bf_export::FfmpegSource::Path => {
            format!("{}, found on this PC", f.version)
        }
    }
}

/// What `CheckTools` answers for what the search found: [`tools_line`]; for a broken copy of the app's own ffmpeg
/// the export's own sentence (it ends "install the app again", and "not found" would be wrong); for anything else
/// today's [`NO_FFMPEG`].
fn tools_answer(found: Result<bf_export::Ffmpeg, ExportError>) -> Result<String, String> {
    match found {
        Ok(f) => Ok(tools_line(&f)),
        Err(e) => {
            let said = e.to_string();
            if bf_export::is_about_the_apps_own(&said) {
                Err(said)
            } else {
                Err(NO_FFMPEG.to_string())
            }
        }
    }
}

/// The answer to `Enqueue`: the job's spec, fixed now, or why the draft cannot be queued.
fn enqueue(
    draft: &Draft,
    out_root: PathBuf,
    facts: Option<crate::model::history::VideoFacts>,
    hold: Option<crate::model::queue::Hold>,
) -> Event {
    let refused = |problem: String| Event::EnqueueFailed {
        problem,
        run: facts.as_ref().and_then(|f| f.run),
        fighters: draft.fighters.clone(),
        seed: draft.seed,
    };
    let Some(seed) = draft.seed else {
        return refused("Pick a seed first.".to_string());
    };
    let ff = match fight_file(draft) {
        Ok(ff) => ff,
        Err(problem) => return refused(problem),
    };
    let colour = |name: &str| {
        bf_content::roster()
            .iter()
            .find(|f| f.name == name)
            .map_or([0x80; 3], |f| f.color)
    };
    let theme = bf_content::theme_card(&draft.theme).map_or_else(|| draft.theme.clone(), |t| t.display.to_string());
    Event::Enqueued {
        spec: JobSpec {
            title: wording::versus(&draft.fighters),
            colors: [colour(&draft.fighters[0]), colour(&draft.fighters[1])],
            theme,
            seed,
            fight_toml: ff.to_toml(),
            out_root,
            fighters: Some(draft.fighters.clone()),
            facts,
            show: draft.show,
            hold,
        },
    }
}

/// Starts job `id` on a thread of its own. A job still running is cancelled and answered `Cancelled` here, at
/// once (as the sample engine does); its thread then sends nothing more.
#[allow(clippy::too_many_arguments)]
fn run(
    state: &mut State,
    ctx: &Ctx,
    id: JobId,
    fight_toml: String,
    out_root: PathBuf,
    speed: EncodeChoice,
    fps: FrameRate,
) {
    let cancel = ctx.cancel_flag();
    let answered = Arc::new(AtomicBool::new(false));
    let (c, a, p) = (cancel.clone(), answered.clone(), answered.clone());
    let started = ctx.spawn(
        "engine: render",
        "rendering the video",
        move |ctx| render(&ctx, id, &fight_toml, out_root, speed, fps, &c, &a),
        move |text| {
            if p.swap(true, Ordering::SeqCst) {
                // The job had its last word already: the panic is told as a problem only.
                super::problem(text)
            } else {
                Event::Job {
                    id,
                    update: not_made(&text),
                }
            }
        },
    );
    if !started {
        return;
    }
    for older in state.running.drain(..) {
        older.cancel.store(true, Ordering::SeqCst);
        send_update(ctx, older.id, &older.answered, JobUpdate::Cancelled);
    }
    state.running.push(Running { id, cancel, answered });
}

/// The export's encoder setting for Settings' choice: "Best quality" is the series' own (`EncodeSpeed::Best`, whose
/// arguments `the_arguments_are_the_kits` pins), "Faster" changes only the x264 preset.
pub fn encode_speed(choice: EncodeChoice) -> EncodeSpeed {
    match choice {
        EncodeChoice::Best => EncodeSpeed::Best,
        EncodeChoice::Faster => EncodeSpeed::Faster,
    }
}

/// What a job is rendered with: its output folder, the engine's drawing threads, the engine's frames (a clip in
/// tests, else every frame) and the encoder setting the job was started with.
fn job_opts(
    out_root: PathBuf,
    workers: usize,
    frames: Option<std::ops::Range<usize>>,
    speed: EncodeChoice,
    fps: FrameRate,
) -> JobOpts {
    JobOpts {
        out_root,
        workers,
        frames,
        speed: encode_speed(speed),
        fps: fps.fps(),
    }
}

/// "The video could not be made", with `why` and "Nothing was saved.".
pub(super) fn not_made(why: &str) -> JobUpdate {
    JobUpdate::Failed {
        headline: NOT_MADE.to_string(),
        detail: format!("{} Nothing was saved.", plain(&why)),
        hint: FailHint::None,
    }
}

/// The job's thread: the fight again, then the render with its events as updates, then its end.
#[allow(clippy::too_many_arguments)]
fn render(
    ctx: &Ctx,
    id: JobId,
    fight_toml: &str,
    out_root: PathBuf,
    speed: EncodeChoice,
    fps: FrameRate,
    cancel: &AtomicBool,
    answered: &AtomicBool,
) {
    let t0 = Instant::now();
    // Nothing after its last word (one a newer job may have sent for it), nor once the engine is ending.
    let send = |update: JobUpdate| send_update(ctx, id, answered, update);
    let (ff, played) = match fight(fight_toml) {
        Ok(fought) if !cancel.load(Ordering::SeqCst) => fought,
        Ok(_) => return send(JobUpdate::Cancelled),
        Err(_) if cancel.load(Ordering::SeqCst) => return send(JobUpdate::Cancelled),
        Err(update) => return send(update),
    };
    let winner = played.winner();
    let opts = job_opts(out_root, ctx.workers(), ctx.config.clip.clone(), speed, fps);
    let steps = Mutex::new(Steps::of(ff.game));
    let on = |e: JobEvent| {
        let updates = super::lock(&steps).on(e, Instant::now());
        // A cancelled job's last word is its `Cancelled`, with nothing in between.
        if !cancel.load(Ordering::SeqCst) {
            updates.into_iter().for_each(send);
        }
    };
    let result = match played {
        Played::Boxing(rec) => run_job(&ff, Arc::new(rec), &opts, &on, cancel),
        Played::BarFight(m) => run_bar_job(&ff, Arc::new(m), &opts, &on, cancel),
        Played::StageDive(m) => run_dive_job(&ff, Arc::new(m), &opts, &on, cancel),
    };
    let (ends, problem) = {
        let mut steps = super::lock(&steps);
        match result {
            Ok(folder) => {
                // Saved, even if a cancel came in the last moment: the answer says what is on disk.
                let mut ends = steps.all_done();
                ends.push(JobUpdate::Done {
                    folder,
                    seconds: t0.elapsed().as_secs_f64(),
                    winner,
                    finished_at: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs()),
                });
                (ends, None)
            }
            Err(e) if matches!(e, ExportError::Cancelled(_)) || cancel.load(Ordering::SeqCst) => {
                (vec![JobUpdate::Cancelled], cancel_problem(&e))
            }
            Err(e) => {
                let mut ends = steps.failed_at(&e);
                ends.push(failure(&e, None));
                (ends, None)
            }
        }
    };
    // The guard is gone: nothing is sent under a lock.
    if let Some(text) = problem
        && !answered.load(Ordering::SeqCst)
        && !ctx.stopping()
    {
        ctx.emit(super::problem(text));
    }
    ends.into_iter().for_each(send);
}

/// What a cancelled job must still tell the owner: nothing when it ended as a plain cancel; otherwise the export's
/// own sentence (a temporary folder that could not be removed, say, or a failure that came with the cancel), so a
/// folder left behind is never hidden behind `Cancelled`.
fn cancel_problem(e: &ExportError) -> Option<String> {
    (*e != ExportError::cancelled()).then(|| plain(e))
}

/// What a job renders, by the fight file's game: a boxing fight's recording, a Bar Fight's match, or a Stage Dive's
/// recorded match.
enum Played {
    Boxing(Recording),
    BarFight(bf_barfight::Match),
    StageDive(Match),
}

impl Played {
    /// The winner's side, 0 or 1 (a Stage Dive's side by its number).
    fn winner(&self) -> Option<usize> {
        match self {
            Played::Boxing(rec) => rec.winner,
            Played::BarFight(m) => m.winner.map(|side| side.index()),
            Played::StageDive(m) => m.winner.map(usize::from),
        }
    }
}

/// The fight of the job's fight file, recorded, in its game (a Stage Dive's match, [`dive::job::fight`]); or why
/// there is none (as the job's failure).
fn fight(fight_toml: &str) -> Result<(FightFile, Played), JobUpdate> {
    let ff = FightFile::parse(fight_toml).map_err(|e| not_made(&format!("This fight cannot be used: {e}")))?;
    let Some(seed) = ff.seed else {
        return Err(not_made("This fight file names no seed."));
    };
    if ff.game == Game::BarFight {
        let setup = bf_barfight::Setup::from_fight_file(&ff, seed).map_err(|e| not_made(&convert::bar_problem(&e)))?;
        let m = bf_barfight::run(&setup, true);
        if m.winner.is_none() || m.t_ko.is_none() {
            return Err(no_ko(&format!("Seed {seed} has no K.O.")));
        }
        return Ok((ff, Played::BarFight(m)));
    }
    if ff.game == Game::StageDive {
        let m = dive::job::fight(&ff, seed)?;
        return Ok((ff, Played::StageDive(m)));
    }
    let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed)
        .map_err(|e| not_made(&format!("This fight cannot be fought: {e}")))?;
    let rec = bf_sim::run(&setup, true).map_err(|e| not_made(&format!("Seed {seed} cannot be fought: {e}")))?;
    if rec.winner.is_none() || rec.t_ko.is_none() {
        return Err(no_ko(&format!("Seed {seed} has no K.O. before 58 s")));
    }
    Ok((ff, Played::Boxing(rec)))
}

/// The failure of a fight with no K.O. (`which`, "Seed 12 has no K.O."), with the way to another seed.
fn no_ko(which: &str) -> JobUpdate {
    JobUpdate::Failed {
        headline: NOT_MADE.to_string(),
        detail: format!("{which}, so it has no video. Nothing was saved. Try another seed, then queue it again."),
        hint: FailHint::OpenInSeeds,
    }
}

/// The line of the check list a check fills, by the check's `name`: `levels` and `loudness` the loudness line,
/// `band` the fighters-above-the-music line, `flash` the flashes, `loop_picture` and `loop_audio` the loop point,
/// `safezone` and `focus` their own, a Bar Fight's `hits_on_grid` and a Stage Dive's `pushes_on_grid` the beat grid,
/// their `ko_in_window` the K.O. window, every check of the finished file (`mp4_*`) the last line.
pub fn step_of_check(name: &str) -> Option<StepKey> {
    Some(match name {
        "safezone" => StepKey::SafeZone,
        "focus" => StepKey::Focus,
        "levels" | "loudness" => StepKey::Loudness,
        "band" => StepKey::Band,
        "flash" => StepKey::Flashes,
        "loop_picture" | "loop_audio" => StepKey::LoopPoint,
        "hits_on_grid" | "pushes_on_grid" => StepKey::BeatGrid,
        "ko_in_window" => StepKey::KoWindow,
        n if n.starts_with("mp4_") => StepKey::Verify,
        _ => return None,
    })
}

/// The line of the check list a stage of the job is: the soundtrack, the frames, the encode and the check of the
/// finished file. The checks before the render fill their lines all at once, and the save has none: `None`.
pub fn step_of_stage(name: &str) -> Option<StepKey> {
    Some(match name {
        stage::SOUNDTRACK => StepKey::Soundtrack,
        stage::FRAMES => StepKey::Frames,
        stage::ENCODE => StepKey::Encode,
        stage::VERIFY => StepKey::Verify,
        _ => return None,
    })
}

/// A line of the check list as a failed job's headline names it ("Stopped at the loudness check").
pub fn check_title(key: StepKey) -> &'static str {
    match key {
        StepKey::Soundtrack => "building the soundtrack",
        StepKey::SafeZone => "the safe zone check",
        StepKey::Focus => "the focus check",
        StepKey::Loudness => "the loudness check",
        StepKey::Band => "the fighters-above-the-music check",
        StepKey::Flashes => "the flash check",
        StepKey::LoopPoint => "the loop check",
        StepKey::Frames => "drawing the frames",
        StepKey::Encode => "encoding",
        StepKey::Verify => "the check of the finished video",
        StepKey::BeatGrid => "the beat grid check",
        StepKey::KoWindow => "the K.O. window check",
    }
}

/// What a job that stopped with `error` tells the owner: what stopped it, the numbers, and what to do next.
/// `failed` is the check that failed when the caller knows it apart from the error; an `ExportError::Check`
/// carries its own.
pub fn failure(error: &ExportError, failed: Option<&CheckResult>) -> JobUpdate {
    let failed = failed.or(match error {
        ExportError::Check(r) => Some(r),
        _ => None,
    });
    if let Some(r) = failed
        && let Some(key) = step_of_check(r.name)
    {
        let (advice, hint) = match key {
            StepKey::Loudness | StepKey::Band => (
                "Open it in Music to see the levels, or try another seed, then queue it again.",
                FailHint::OpenInMusic,
            ),
            StepKey::Verify => (
                "Queue it again; if it stops here twice, try another seed.",
                FailHint::None,
            ),
            _ => ("Try another seed, then queue it again.", FailHint::OpenInSeeds),
        };
        return JobUpdate::Failed {
            headline: format!("Stopped at {}", check_title(key)),
            detail: format!("{} Nothing was saved. {advice}", plain(&r.summary)),
            hint,
        };
    }
    let text = plain(error);
    match error {
        // The app's own copy that is damaged, the BALLFIGHT_FFMPEG setting that names something wrong, or an
        // ffmpeg that would not start: the export's sentence says which, and what to do. Anything else is ffmpeg
        // not being there at all.
        ExportError::Ffmpeg(said) if bf_export::is_about_the_apps_own(said) => JobUpdate::Failed {
            headline: "The app's own ffmpeg cannot be used".to_string(),
            detail: format!("{text} Nothing was saved."),
            hint: FailHint::None,
        },
        ExportError::Ffmpeg(said)
            if !said.starts_with("ffmpeg was not found on this PC")
                && (said.contains(bf_export::encode::ENV) || said.contains("could not be started")) =>
        {
            JobUpdate::Failed {
                headline: "ffmpeg cannot be used".to_string(),
                detail: format!("{text} Nothing was saved."),
                hint: FailHint::InstallFfmpeg,
            }
        }
        ExportError::Ffmpeg(_) => JobUpdate::Failed {
            headline: "ffmpeg was not found".to_string(),
            detail: "Videos cannot be saved without it. Install ffmpeg, start the app again, then queue it again."
                .to_string(),
            hint: FailHint::InstallFfmpeg,
        },
        // The export's sentence already says whether anything was saved (or where a finished video was left)
        // and what to do: it is the whole detail.
        ExportError::Folder(_) => JobUpdate::Failed {
            headline: "The output folder cannot be used".to_string(),
            detail: text,
            hint: FailHint::CheckFolder,
        },
        ExportError::Encode(_) | ExportError::Frame(_) | ExportError::Clip(_) | ExportError::Cancelled(_) => {
            JobUpdate::Failed {
                headline: NOT_MADE.to_string(),
                detail: text,
                hint: FailHint::None,
            }
        }
        // "This fight cannot be rendered: ...": it does not say so itself.
        ExportError::Content(_) | ExportError::Check(_) => not_made(&text),
    }
}

/// The check list of one job as its events move it on: turns each [`JobEvent`] into the updates the state
/// expects, and nothing it would throw away (a line is sent only when it changes; frame counts ten a second).
#[derive(Default)]
struct Steps {
    /// The game the job's video is: its check list's lines are that game's ([`step_order`]).
    game: Game,
    /// Where each line is, as last sent (missing: to do).
    at: HashMap<StepKey, StepState>,
    /// The summaries of the checks that passed, by name.
    passed: BTreeMap<&'static str, String>,
    /// When the last frame count was sent.
    frames_sent: Option<Instant>,
}

impl Steps {
    /// The check list of a job of `game`, every line to do.
    fn of(game: Game) -> Steps {
        Steps {
            game,
            ..Steps::default()
        }
    }

    fn state(&self, key: StepKey) -> StepState {
        self.at.get(&key).copied().unwrap_or(StepState::Todo)
    }

    /// Moves `key` to `state` with `note`, unless it is there already or has failed.
    fn set(&mut self, key: StepKey, state: StepState, note: Option<String>, out: &mut Vec<JobUpdate>) {
        let now = self.state(key);
        if now == state || now == StepState::Failed {
            return;
        }
        self.at.insert(key, state);
        out.push(JobUpdate::Step { key, state, note });
    }

    /// The lines in progress, in the check list's order.
    fn now(&self) -> Vec<StepKey> {
        step_order(self.game)
            .iter()
            .copied()
            .filter(|&k| self.state(k) == StepState::Now)
            .collect()
    }

    /// The updates for one event of the job, at time `t`.
    fn on(&mut self, e: JobEvent, t: Instant) -> Vec<JobUpdate> {
        let mut out = Vec::new();
        match e {
            JobEvent::Stage(name) => {
                // the lines before it are done
                for key in self.now() {
                    self.set(key, StepState::Done, None, &mut out);
                }
                if name == stage::CHECKS {
                    let lines: &[StepKey] = match self.game {
                        Game::Boxing => &CHECK_LINES,
                        Game::BarFight | Game::StageDive => &BAR_CHECK_LINES,
                    };
                    for &key in lines {
                        self.set(key, StepState::Now, None, &mut out);
                    }
                } else if let Some(key) = step_of_stage(name) {
                    self.set(key, StepState::Now, None, &mut out);
                }
            }
            JobEvent::Check(r) => self.check(r, &mut out),
            JobEvent::Progress { done, total, seconds } => {
                let due = self
                    .frames_sent
                    .is_none_or(|last| t.saturating_duration_since(last) >= FRAMES_EVERY);
                if due || done >= total {
                    self.frames_sent = Some(t);
                    out.push(JobUpdate::Frames {
                        done: u32::try_from(done).unwrap_or(u32::MAX),
                        total: u32::try_from(total).unwrap_or(u32::MAX),
                        seconds: if seconds.is_finite() && seconds >= 0.0 {
                            seconds as f32
                        } else {
                            0.0
                        },
                    });
                }
            }
            // The job's own end answers `Done`, with the time it took.
            JobEvent::Done(_) => {}
        }
        out
    }

    /// A check's result: a failure marks its line at once; a line is done once every check it needs passed (the
    /// loudness line needs `levels` and `loudness` and shows the `levels` summary, the loop point both loop
    /// checks and shows the picture's). The finished file's line is done when its stage ends.
    /// A Stage Dive's over-band check is named `levels` (boxing's name for the loudness line's first check), so it
    /// fills the fighters-above-the-music line as `band`, and its loudness line needs only `loudness`.
    fn check(&mut self, mut r: CheckResult, out: &mut Vec<JobUpdate>) {
        let dive = self.game == Game::StageDive;
        if dive && r.name == "levels" {
            r.name = "band";
        }
        let Some(key) = step_of_check(r.name) else {
            return;
        };
        if !r.pass {
            self.set(key, StepState::Failed, Some(plain(&r.summary)), out);
            return;
        }
        let needs: &[&str] = match key {
            StepKey::Loudness if dive => &["loudness"],
            StepKey::Loudness => &["levels", "loudness"],
            StepKey::LoopPoint => &["loop_picture", "loop_audio"],
            StepKey::Verify => return,
            _ => &[],
        };
        let lead = needs.first().copied().unwrap_or(r.name);
        self.passed.insert(r.name, r.summary);
        if needs.iter().all(|n| self.passed.contains_key(n)) {
            let note = self.passed.get(lead).map(|s| plain(s));
            self.set(key, StepState::Done, note, out);
        }
    }

    /// The video is saved: every line not done yet is done, in the check list's order.
    fn all_done(&mut self) -> Vec<JobUpdate> {
        let mut out = Vec::new();
        for &key in step_order(self.game) {
            self.set(key, StepState::Done, None, &mut out);
        }
        out
    }

    /// The job stopped with `e`: a failed check has marked its line already; anything else fails the first line
    /// in progress.
    fn failed_at(&mut self, e: &ExportError) -> Vec<JobUpdate> {
        let mut out = Vec::new();
        if !matches!(e, ExportError::Check(_))
            && let Some(&key) = self.now().first()
        {
            self.set(key, StepState::Failed, None, &mut out);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;
    use std::path::Path;
    use std::process::Command as Process;

    use super::*;
    use crate::engine::{EngineConfig, wait_for};
    use crate::model::queue::{BAR_STEP_ORDER, JobState, Queue, STEP_ORDER};
    use crate::seam::EngineHandle;
    use crate::store::Paths;

    const EPISODE: &str = include_str!("../../../../fights/flute_vs_trombone.toml");

    /// The frames a test job renders.
    const CLIP: Range<usize> = 0..90;

    /// Settings' choice reaches the export as its encoder setting, and nothing else of the job changes with it; the
    /// names the settings file keeps are the export's own.
    #[test]
    fn jobs_pass_the_speed_on() {
        assert_eq!(encode_speed(EncodeChoice::Best), EncodeSpeed::Best);
        assert_eq!(encode_speed(EncodeChoice::Faster), EncodeSpeed::Faster);
        assert_eq!(encode_speed(EncodeChoice::default()), EncodeSpeed::default());
        for choice in EncodeChoice::ALL {
            assert_eq!(choice.name(), encode_speed(choice).name(), "{choice:?}");
            let opts = job_opts(PathBuf::from("out"), 3, Some(CLIP), choice, FrameRate::Fps30);
            assert_eq!(opts.speed, encode_speed(choice));
            assert_eq!(
                (opts.out_root, opts.workers, opts.frames),
                (PathBuf::from("out"), 3, Some(CLIP))
            );
        }
    }

    /// Every check `bf_export` runs, before the render (`checks::pre_render`) and on the finished file
    /// (`probe::verify_mp4`). `bf_export` keeps the names as private constants, so they are listed here from its
    /// source and its notes.
    const CHECK_NAMES: [&str; 15] = [
        "focus",
        "safezone",
        "levels",
        "band",
        "loudness",
        "flash",
        "loop_picture",
        "loop_audio",
        "mp4_size",
        "mp4_streams",
        "mp4_keyframes",
        "mp4_length",
        "mp4_flash",
        "mp4_loop_picture",
        "mp4_loop_audio",
    ];

    /// The tests that encode do it one at a time (they share the PC with other workers' builds).
    static ENCODES: Mutex<()> = Mutex::new(());

    fn one_encode() -> std::sync::MutexGuard<'static, ()> {
        ENCODES.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether ffmpeg can be used here; prints a notice when it cannot.
    fn have_ffmpeg() -> bool {
        match bf_export::find_ffmpeg() {
            Ok(_) => true,
            Err(e) => {
                eprintln!("not run here: ffmpeg cannot be used ({e}), so this test checks only what it can without it");
                false
            }
        }
    }

    /// An engine whose jobs render only [`CLIP`]: 4 workers, storage under a new empty temp folder (the test
    /// removes it), a waker that does nothing.
    fn clip_engine() -> (EngineHandle, PathBuf) {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("bf-app-jobs-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("the test's temp folder");
        let config = EngineConfig {
            workers: 4,
            paths: Paths::under(&root),
            clip: Some(CLIP),
            search_limit: None,
            search_stop: Some(200),
        };
        (super::super::spawn(Arc::new(|| {}), config), root)
    }

    /// The draft of the episode's fight file (seed 392, a K.O. at 50 s).
    fn episode_draft() -> Draft {
        let ff = FightFile::parse(EPISODE).expect("the episode");
        super::super::convert::draft_of(&ff, EPISODE)
    }

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .map(|d| {
                d.filter_map(Result::ok)
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    fn enqueued(engine: &EngineHandle, draft: Draft, out_root: PathBuf) -> JobSpec {
        engine.send(Command::Enqueue {
            draft,
            out_root,
            facts: None,
            hold: None,
        });
        match wait_for(engine, 10.0, |e| {
            matches!(e, Event::Enqueued { .. } | Event::EnqueueFailed { .. })
        }) {
            Event::Enqueued { spec } => spec,
            other => panic!("{other:?}"),
        }
    }

    /// Every update of job `id` until it ends (`Done`, `Failed` or `Cancelled`).
    fn job_until_end(engine: &EngineHandle, id: JobId, seconds: f64) -> Vec<JobUpdate> {
        let seen = std::cell::RefCell::new(Vec::new());
        wait_for(engine, seconds, |e| match e {
            Event::Job { id: j, update } if *j == id => {
                seen.borrow_mut().push(update.clone());
                matches!(
                    update,
                    JobUpdate::Done { .. } | JobUpdate::Failed { .. } | JobUpdate::Cancelled
                )
            }
            _ => false,
        });
        seen.into_inner()
    }

    /// The places in `STEP_ORDER` of the lines the updates start, in the order they start.
    fn started(updates: &[JobUpdate]) -> Vec<usize> {
        updates
            .iter()
            .filter_map(|u| match u {
                JobUpdate::Step {
                    key,
                    state: StepState::Now,
                    ..
                } => STEP_ORDER.iter().position(|k| k == key),
                _ => None,
            })
            .collect()
    }

    fn result(name: &'static str, pass: bool, summary: &str) -> CheckResult {
        CheckResult {
            name,
            pass,
            summary: summary.to_string(),
            numbers: Default::default(),
        }
    }

    fn spec_of(title: &str) -> JobSpec {
        JobSpec {
            fighters: None,
            title: title.to_string(),
            colors: [[0; 3]; 2],
            theme: "Big top".to_string(),
            seed: 1,
            fight_toml: String::new(),
            out_root: PathBuf::from("unused"),
            facts: None,
            show: None,
            hold: None,
        }
    }

    #[test]
    fn every_check_has_a_step() {
        for name in CHECK_NAMES {
            assert!(step_of_check(name).is_some(), "{name}");
        }
        // the finished file's checks are all the last line, never the flashes or the loop point
        for name in CHECK_NAMES.iter().filter(|n| n.starts_with("mp4_")) {
            assert_eq!(step_of_check(name), Some(StepKey::Verify), "{name}");
        }
        assert_eq!(step_of_check("levels"), Some(StepKey::Loudness));
        assert_eq!(step_of_check("loudness"), Some(StepKey::Loudness));
        assert_eq!(step_of_check("band"), Some(StepKey::Band));
        assert_eq!(step_of_check("flash"), Some(StepKey::Flashes));
        assert_eq!(step_of_check("unheard of"), None);
        for s in stage::ALL {
            let want = matches!(s, "soundtrack" | "frames" | "encode" | "verify");
            assert_eq!(step_of_stage(s).is_some(), want, "{s}");
        }
        assert_eq!(check_title(StepKey::Band), "the fighters-above-the-music check");
        assert_eq!(check_title(StepKey::Verify), "the check of the finished video");
    }

    // Review Focus 4
    #[test]
    fn a_failed_check_is_named_with_its_numbers() {
        let summary = "The opening is 2.1 dB quieter than the ending, and the limit is 1.5 dB.";
        let r = result("levels", false, summary);
        let JobUpdate::Failed { headline, detail, hint } = failure(&ExportError::Check(r.clone()), Some(&r)) else {
            panic!("not a failure");
        };
        assert_eq!(headline, "Stopped at the loudness check");
        assert!(
            detail.starts_with(summary) && detail.contains("Nothing was saved."),
            "{detail}"
        );
        assert_eq!(hint, FailHint::OpenInMusic);
        assert_eq!(
            detail,
            format!(
                "{summary} Nothing was saved. Open it in Music to see the levels, or try another seed, then queue it \
                 again."
            )
        );
        // the other kinds
        let r = result("safezone", false, "A caption sticks out at 3.20 s.");
        let JobUpdate::Failed { headline, hint, .. } = failure(&ExportError::Check(r), None) else {
            panic!("not a failure")
        };
        assert_eq!(
            (headline.as_str(), hint),
            ("Stopped at the safe zone check", FailHint::OpenInSeeds)
        );
        let r = result("mp4_length", false, "The video is 2 s short.");
        let JobUpdate::Failed { detail, hint, .. } = failure(&ExportError::Check(r), None) else {
            panic!("not a failure")
        };
        assert!(detail.ends_with("Queue it again; if it stops here twice, try another seed."));
        assert_eq!(hint, FailHint::None);
        let JobUpdate::Failed { headline, detail, hint } = failure(&ExportError::Ffmpeg("gone.".into()), None) else {
            panic!("not a failure")
        };
        assert_eq!(
            (headline.as_str(), detail.as_str(), hint),
            (
                "ffmpeg was not found",
                "Videos cannot be saved without it. Install ffmpeg, start the app again, then queue it again.",
                FailHint::InstallFfmpeg
            )
        );
        // Code review of 2026-11-23, F11: a damaged copy of the app's own ffmpeg, or a setting that names the
        // wrong program, is said as the export says it, not as "ffmpeg was not found".
        let own = "The app's own ffmpeg is missing from C:\\BALLFIGHT Studio\\ffmpeg, so no video can be made; install the \
                   app again.";
        let JobUpdate::Failed { headline, detail, hint } = failure(&ExportError::Ffmpeg(own.into()), None) else {
            panic!("not a failure")
        };
        assert_eq!(headline, "The app's own ffmpeg cannot be used");
        assert!(
            detail.contains("install the app again") && detail.ends_with("Nothing was saved."),
            "{detail}"
        );
        assert_eq!(hint, FailHint::None);
        let setting = format!(
            "The {} setting names C:\\tools\\ff.bat, which is not a program file (.exe), so it cannot be used as \
             ffmpeg; name ffmpeg.exe itself.",
            bf_export::encode::ENV
        );
        let JobUpdate::Failed { headline, detail, hint } = failure(&ExportError::Ffmpeg(setting), None) else {
            panic!("not a failure")
        };
        assert_eq!(headline, "ffmpeg cannot be used");
        assert!(detail.contains("name ffmpeg.exe itself"), "{detail}");
        assert_eq!(hint, FailHint::InstallFfmpeg);
        // The export's own sentence is the whole detail where it already says what was saved: once, and true.
        let said = |e: ExportError| match failure(&e, None) {
            JobUpdate::Failed { headline, detail, hint } => (headline, detail, hint),
            other => panic!("{other:?}"),
        };
        let encode = "ffmpeg stopped while it encoded the video (x), so nothing was saved; check that the drive has \
                      free space, then try again.";
        assert_eq!(
            said(ExportError::Encode(encode.into())),
            (NOT_MADE.to_string(), plain(&encode), FailHint::None)
        );
        let frame = "Frame 17 (at 0.57 s) could not be drawn (x), so nothing was saved; this is a fault in the app, \
                     not in your fight.";
        assert_eq!(said(ExportError::Frame(frame.into())).1, frame);
        let clip = "The frames 5 to 2 are not a stretch of the video's 1830 frames (0 to 1829), so nothing was made; \
                    ask for frames inside it.";
        assert_eq!(said(ExportError::Clip(clip.into())).1, clip);
        // a finished video left behind is never called "nothing was saved"
        let left = "A folder named X appeared in the output folder while the video was made, so the finished video \
                    was left in Y; move it out of there yourself.";
        let (headline, detail, hint) = said(ExportError::Folder(left.into()));
        assert_eq!(
            (headline.as_str(), detail.as_str(), hint),
            ("The output folder cannot be used", left, FailHint::CheckFolder)
        );
        let taken = "Both A and B are already taken in the output folder, so nothing was made; move or rename one of \
                     them, or choose another folder.";
        assert_eq!(said(ExportError::Folder(taken.into())).1, taken);
        // the content's sentence does not say it, so the detail adds it
        let content = "This fight cannot be rendered: no theme polka.";
        assert_eq!(
            said(ExportError::Content(content.into())).1,
            format!("{content} Nothing was saved.")
        );
        for e in [
            ExportError::Encode(encode.into()),
            ExportError::Frame(frame.into()),
            ExportError::Clip(clip.into()),
            ExportError::Folder(left.into()),
            ExportError::Folder(taken.into()),
            ExportError::Content(content.into()),
        ] {
            let detail = said(e).1.to_lowercase();
            let saying = detail.matches("nothing was saved").count() + detail.matches("nothing was made").count();
            assert!(saying <= 1, "{detail}");
        }
    }

    #[test]
    fn a_cancel_that_left_a_folder_says_so() {
        assert_eq!(cancel_problem(&ExportError::cancelled()), None);
        let left =
            ExportError::cancelled().with_clause("the temporary folder X could not be removed, so delete it yourself");
        assert_eq!(
            cancel_problem(&left).as_deref(),
            Some(
                "The render was cancelled, so nothing was saved, and the temporary folder X could not be removed, so \
                 delete it yourself."
            )
        );
        // a failure that came with the cancel is told too
        assert!(cancel_problem(&ExportError::Encode("ffmpeg stopped.".into())).is_some());
    }

    #[test]
    fn events_become_the_check_list() {
        let t = Instant::now();
        let mut s = Steps::default();
        let mut all = Vec::new();
        let at = |ms: u64| t + Duration::from_millis(ms);
        all.extend(s.on(JobEvent::Stage(stage::SOUNDTRACK), at(0)));
        all.extend(s.on(JobEvent::Stage(stage::CHECKS), at(0)));
        for name in &CHECK_NAMES[..8] {
            all.extend(s.on(JobEvent::Check(result(name, true, &format!("{name} fine"))), at(0)));
        }
        all.extend(s.on(JobEvent::Stage(stage::FRAMES), at(0)));
        // 100 counts in 1 s: about ten are sent, and the last one always
        for done in 1..=100_usize {
            let e = JobEvent::Progress {
                done,
                total: 100,
                seconds: done as f64 / 100.0,
            };
            all.extend(s.on(e, at(done as u64 * 10)));
        }
        all.extend(s.on(JobEvent::Stage(stage::ENCODE), at(1000)));
        all.extend(s.on(JobEvent::Stage(stage::VERIFY), at(1000)));
        all.extend(s.on(JobEvent::Check(result("mp4_size", true, "fine")), at(1000)));
        all.extend(s.on(JobEvent::Stage(stage::SAVE), at(1000)));
        all.extend(s.all_done());

        let frames: Vec<u32> = all
            .iter()
            .filter_map(|u| match u {
                JobUpdate::Frames { done, .. } => Some(*done),
                _ => None,
            })
            .collect();
        assert!((9..=12).contains(&frames.len()), "{frames:?}");
        assert_eq!(frames.last(), Some(&100));
        // the lines start in the check list's order, each once
        let order = started(&all);
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
        assert_eq!(order.len(), 10);
        // applied to a queued job, every line ends done; the loudness line carries the levels summary
        let mut q = Queue::new();
        let id = q.add(spec_of("x"));
        q.start(id);
        for u in all {
            q.apply(id, u);
        }
        let job = q.job(id).unwrap();
        assert!(job.steps.iter().all(|l| l.state == StepState::Done), "{:?}", job.steps);
        let loud = job.steps.iter().find(|l| l.key == StepKey::Loudness).unwrap();
        assert_eq!(loud.note.as_deref(), Some("Levels fine."));

        // a failed check marks its line; the loudness line waits for both of its checks
        let mut s = Steps::default();
        s.on(JobEvent::Stage(stage::CHECKS), t);
        let u = s.on(JobEvent::Check(result("levels", true, "ok")), t);
        assert!(u.is_empty(), "{u:?}");
        let u = s.on(JobEvent::Check(result("loop_picture", false, "A jump at the seam.")), t);
        assert_eq!(
            u,
            [JobUpdate::Step {
                key: StepKey::LoopPoint,
                state: StepState::Failed,
                note: Some("A jump at the seam.".to_string())
            }]
        );
        assert!(s.on(JobEvent::Check(result("loop_audio", true, "ok")), t).is_empty());
        let u = s.on(JobEvent::Check(result("loudness", true, "measured")), t);
        assert_eq!(
            u,
            [JobUpdate::Step {
                key: StepKey::Loudness,
                state: StepState::Done,
                note: Some("Ok.".to_string())
            }]
        );
        // an error that is not a check fails the first line in progress
        let mut s = Steps::default();
        s.on(JobEvent::Stage(stage::FRAMES), t);
        assert_eq!(
            s.failed_at(&ExportError::Encode("x".into())),
            [JobUpdate::Step {
                key: StepKey::Frames,
                state: StepState::Failed,
                note: None
            }]
        );
    }

    /// A Bar Fight job's spec, as the desk and the autopilot queue one (its facts name its game).
    fn bar_spec_of(title: &str) -> JobSpec {
        JobSpec {
            facts: Some(crate::model::history::VideoFacts {
                game: Game::BarFight,
                ..Default::default()
            }),
            ..spec_of(title)
        }
    }

    /// A Bar Fight job's check list is its game's (final review C, Task 21 #1): `bf_export`'s bar job runs no focus
    /// check, so it has no Focus line (none is ever started or ticked), and its beat grid and K.O. window checks fill
    /// lines of their own with their summaries, after the loop point. Boxing's lines are as they were
    /// (`events_become_the_check_list`).
    #[test]
    fn a_bar_fight_jobs_events_fill_its_own_lines() {
        let t = Instant::now();
        let mut s = Steps::of(Game::BarFight);
        let mut all = Vec::new();
        all.extend(s.on(JobEvent::Stage(stage::SOUNDTRACK), t));
        let checks = s.on(JobEvent::Stage(stage::CHECKS), t);
        let now: Vec<StepKey> = checks
            .iter()
            .filter_map(|u| match u {
                JobUpdate::Step {
                    key,
                    state: StepState::Now,
                    ..
                } => Some(*key),
                _ => None,
            })
            .collect();
        assert_eq!(
            now,
            [
                StepKey::SafeZone,
                StepKey::Loudness,
                StepKey::Band,
                StepKey::Flashes,
                StepKey::LoopPoint,
                StepKey::BeatGrid,
                StepKey::KoWindow
            ]
        );
        all.extend(checks);
        for name in [
            "safezone",
            "levels",
            "band",
            "loudness",
            "flash",
            "loop_picture",
            "loop_audio",
        ] {
            all.extend(s.on(JobEvent::Check(result(name, true, "fine")), t));
        }
        // the bar job's own two, as `bf_export` makes them for the sample Bar Fight's match
        let ff = FightFile::parse(include_str!("../../../../fights/bar/trumpet_vs_tuba.toml")).expect("the sample");
        let m = bf_content::bar_match(&ff, ff.seed.expect("its seed")).expect("its match");
        let (grid, window) = (
            bf_export::checks::bar::hits_on_grid(&m),
            bf_export::checks::bar::ko_in_window(&m),
        );
        assert!(grid.pass && window.pass, "{grid:?} {window:?}");
        let (grid, window) = (plain(&grid.summary), plain(&window.summary));
        for r in [
            bf_export::checks::bar::hits_on_grid(&m),
            bf_export::checks::bar::ko_in_window(&m),
        ] {
            all.extend(s.on(JobEvent::Check(r), t));
        }
        for name in [stage::FRAMES, stage::ENCODE, stage::VERIFY, stage::SAVE] {
            all.extend(s.on(JobEvent::Stage(name), t));
        }
        all.extend(s.all_done());
        assert!(
            !all.iter().any(|u| matches!(
                u,
                JobUpdate::Step {
                    key: StepKey::Focus,
                    ..
                }
            )),
            "{all:?}"
        );
        let mut q = Queue::new();
        let id = q.add(bar_spec_of("Trumpet vs Tuba"));
        q.start(id);
        for u in all {
            q.apply(id, u);
        }
        let job = q.job(id).unwrap();
        assert_eq!(
            job.steps.iter().map(|l| l.key).collect::<Vec<_>>(),
            BAR_STEP_ORDER.to_vec()
        );
        assert!(job.steps.iter().all(|l| l.state == StepState::Done), "{:?}", job.steps);
        let note = |key: StepKey| job.steps.iter().find(|l| l.key == key).and_then(|l| l.note.clone());
        assert_eq!(note(StepKey::BeatGrid), Some(grid));
        assert_eq!(note(StepKey::KoWindow), Some(window));
        // Its checks' names and titles.
        assert_eq!(step_of_check("hits_on_grid"), Some(StepKey::BeatGrid));
        assert_eq!(step_of_check("ko_in_window"), Some(StepKey::KoWindow));
        assert_eq!(check_title(StepKey::BeatGrid), "the beat grid check");
        assert_eq!(check_title(StepKey::KoWindow), "the K.O. window check");
        // A boxing job never has them.
        let mut s = Steps::default();
        s.on(JobEvent::Stage(stage::CHECKS), t);
        let ends = s.all_done();
        assert!(
            !ends.iter().any(|u| matches!(
                u,
                JobUpdate::Step {
                    key: StepKey::BeatGrid | StepKey::KoWindow,
                    ..
                }
            )),
            "{ends:?}"
        );
    }

    /// A Stage Dive job's check list is its own too (Ruling 82, as Bar Fight's final review C): `bf_export`'s dive job
    /// runs no focus check, so it has no Focus line, and its `pushes_on_grid` and `ko_in_window` fill the beat grid and
    /// the K.O. window lines with their summaries, after the loop point.
    #[test]
    fn a_stage_dive_jobs_events_fill_its_own_lines() {
        let t = Instant::now();
        let mut s = Steps::of(Game::StageDive);
        let mut all = s.on(JobEvent::Stage(stage::SOUNDTRACK), t);
        let checks = s.on(JobEvent::Stage(stage::CHECKS), t);
        let now: Vec<StepKey> = checks
            .iter()
            .filter_map(|u| match u {
                JobUpdate::Step {
                    key,
                    state: StepState::Now,
                    ..
                } => Some(*key),
                _ => None,
            })
            .collect();
        assert_eq!(now, BAR_CHECK_LINES);
        all.extend(checks);
        // the dive job's own two, as `bf_export` makes them for the sample Stage Dive's match
        let ff =
            FightFile::parse(include_str!("../../../../fights/dive/flutes_vs_euphoniums.toml")).expect("the sample");
        let m = bf_content::dive_match(&ff, ff.seed.expect("its seed")).expect("its match");
        let (grid, window) = (
            bf_export::checks::dive::pushes_on_grid(&m),
            bf_export::checks::dive::ko_in_window(&m),
        );
        assert!(grid.pass && window.pass, "{grid:?} {window:?}");
        let notes = (plain(&grid.summary), plain(&window.summary));
        // in the order the dive job reports them
        for r in [
            result("safezone", true, "fine"),
            result("levels", true, "fine"),
            result("loudness", true, "fine"),
            grid,
            window,
            result("loop_picture", true, "fine"),
            result("loop_audio", true, "fine"),
        ] {
            all.extend(s.on(JobEvent::Check(r), t));
        }
        for name in [stage::FRAMES, stage::ENCODE, stage::VERIFY, stage::SAVE] {
            all.extend(s.on(JobEvent::Stage(name), t));
        }
        all.extend(s.all_done());
        assert!(
            !all.iter().any(|u| matches!(
                u,
                JobUpdate::Step {
                    key: StepKey::Focus,
                    ..
                }
            )),
            "{all:?}"
        );
        let mut q = Queue::new();
        let id = q.add(JobSpec {
            facts: Some(crate::model::history::VideoFacts {
                game: Game::StageDive,
                ..Default::default()
            }),
            ..spec_of("Flute vs Euphonium")
        });
        q.start(id);
        for u in all {
            q.apply(id, u);
        }
        let job = q.job(id).unwrap();
        assert_eq!(
            job.steps.iter().map(|l| l.key).collect::<Vec<_>>(),
            BAR_STEP_ORDER.to_vec()
        );
        assert!(job.steps.iter().all(|l| l.state == StepState::Done), "{:?}", job.steps);
        let note = |key: StepKey| job.steps.iter().find(|l| l.key == key).and_then(|l| l.note.clone());
        assert_eq!(
            (note(StepKey::BeatGrid), note(StepKey::KoWindow)),
            (Some(notes.0), Some(notes.1))
        );
        assert_eq!(step_of_check("pushes_on_grid"), Some(StepKey::BeatGrid));
        // a failed push off the grid marks its own line
        let mut s = Steps::of(Game::StageDive);
        s.on(JobEvent::Stage(stage::CHECKS), t);
        let u = s.on(
            JobEvent::Check(result("pushes_on_grid", false, "Grid: a push is off")),
            t,
        );
        assert_eq!(
            u,
            [JobUpdate::Step {
                key: StepKey::BeatGrid,
                state: StepState::Failed,
                note: Some("Grid: a push is off.".to_string())
            }]
        );
    }

    #[test]
    fn a_stage_dive_job_notes_its_loudness_and_band_lines() {
        // Stage Dive's checks before the render, in the order its job reports them: the over-band check is
        // named `levels`, the LUFS check `loudness`
        let checks = [
            ("safezone", "Safe zone fine"),
            ("pushes_on_grid", "Pushes fine"),
            ("ko_in_window", "K.O. fine"),
            ("loop_picture", "Loop picture fine"),
            ("levels", "Levels: each instrument stands over the band"),
            ("loudness", "Loudness: the soundtrack is at -14.0 LUFS"),
            ("loop_audio", "Loop audio fine"),
        ];
        let t = Instant::now();
        let notes = |dive: bool| {
            let mut s = Steps::of(if dive { Game::StageDive } else { Game::Boxing });
            let mut all = s.on(JobEvent::Stage(stage::CHECKS), t);
            for (name, summary) in checks {
                all.extend(s.on(JobEvent::Check(result(name, true, summary)), t));
            }
            all.extend(s.on(JobEvent::Stage(stage::FRAMES), t));
            let mut q = Queue::new();
            let id = q.add(spec_of("x"));
            q.start(id);
            for u in all {
                q.apply(id, u);
            }
            let job = q.job(id).unwrap();
            let note = |key: StepKey| job.steps.iter().find(|l| l.key == key).and_then(|l| l.note.clone());
            (note(StepKey::Loudness), note(StepKey::Band))
        };
        // a Stage Dive: the LUFS check notes the loudness line, the over-band check the fighters-above-the-music line
        assert_eq!(
            notes(true),
            (
                Some("Loudness: the soundtrack is at -14.0 LUFS.".to_string()),
                Some("Levels: each instrument stands over the band.".to_string())
            )
        );
        // boxing's mapping is unchanged: `levels` notes the loudness line
        assert_eq!(
            notes(false),
            (Some("Levels: each instrument stands over the band.".to_string()), None)
        );
        // a failed over-band check marks the band line, not the loudness line
        let mut s = Steps::of(Game::StageDive);
        s.on(JobEvent::Stage(stage::CHECKS), t);
        let u = s.on(JobEvent::Check(result("levels", false, "Levels: the flute is lost")), t);
        assert_eq!(
            u,
            [JobUpdate::Step {
                key: StepKey::Band,
                state: StepState::Failed,
                note: Some("Levels: the flute is lost.".to_string())
            }]
        );
    }

    #[test]
    fn enqueue_needs_a_seed() {
        let (engine, root) = clip_engine();
        let mut d = super::super::tests::starting_draft();
        d.seed = None;
        engine.send(Command::Enqueue {
            draft: d.clone(),
            out_root: root.join("out"),
            facts: None,
            hold: None,
        });
        let Event::EnqueueFailed {
            problem,
            run,
            fighters,
            seed,
        } = wait_for(&engine, 5.0, |e| matches!(e, Event::EnqueueFailed { .. }))
        else {
            unreachable!()
        };
        assert_eq!(problem, "Pick a seed first.");
        assert_eq!((run, &fighters, seed), (None, &d.fighters, None), "a desk video");
        // with a seed it is queued, fixed as it is now
        d.seed = Some(392);
        let spec = enqueued(&engine, d.clone(), root.join("out"));
        assert_eq!(
            (spec.title.as_str(), spec.theme.as_str(), spec.seed),
            ("Flute vs Trombone", "Big top", 392)
        );
        assert_eq!(spec.colors, [[222, 232, 246], [120, 240, 184]]);
        assert_eq!(spec.out_root, root.join("out"));
        let ff = FightFile::parse(&spec.fight_toml).expect("its fight file");
        assert_eq!(ff, fight_file(&d).expect("the draft's fight file"));
        // a draft that cannot fight says why, and which run's video it was
        d.handicap[0] = 0.0;
        engine.send(Command::Enqueue {
            draft: d.clone(),
            out_root: root.join("out"),
            facts: Some(Box::new(crate::model::history::VideoFacts {
                run: Some(4),
                ..crate::model::history::VideoFacts::default()
            })),
            hold: None,
        });
        let Event::EnqueueFailed {
            problem,
            run,
            fighters,
            seed,
        } = wait_for(&engine, 5.0, |e| matches!(e, Event::EnqueueFailed { .. }))
        else {
            unreachable!()
        };
        assert!(problem.starts_with("This fight cannot be used: "), "{problem}");
        assert_eq!((run, &fighters, seed), (Some(4), &d.fighters, Some(392)));
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("nothing was written");
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine:: -- --include-ignored"
    )]
    fn a_queued_fight_renders_to_a_folder() {
        let _one = one_encode();
        let (engine, root) = clip_engine();
        let out = root.join("Videos");
        let spec = enqueued(&engine, episode_draft(), out.clone());
        if have_ffmpeg() {
            engine.send(Command::RunJob {
                id: 7,
                fight_toml: spec.fight_toml.clone(),
                out_root: out.clone(),
                speed: crate::model::EncodeChoice::Best,
                fps: crate::model::FrameRate::Fps30,
            });
            let updates = job_until_end(&engine, 7, 240.0);
            let Some(JobUpdate::Done { folder, seconds, .. }) = updates.last().cloned() else {
                panic!("{updates:?}");
            };
            assert!(seconds > 0.0 && seconds.is_finite());
            // the lines start in the check list's order, the frames are counted, and every line ends done
            let order = started(&updates);
            assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
            let frames: Vec<(u32, u32)> = updates
                .iter()
                .filter_map(|u| match u {
                    JobUpdate::Frames { done, total, .. } => Some((*done, *total)),
                    _ => None,
                })
                .collect();
            assert!(!frames.is_empty());
            assert_eq!(frames.last(), Some(&(90, 90)));
            eprintln!("{} frame counts for 90 frames", frames.len());
            let mut q = Queue::new();
            let id = q.add(spec.clone());
            q.start(id);
            for u in updates.clone() {
                q.apply(id, u);
            }
            let job = q.job(id).unwrap();
            assert!(matches!(job.state, JobState::Done { .. }), "{:?}", job.state);
            assert!(job.steps.iter().all(|l| l.state == StepState::Done), "{:?}", job.steps);
            // a clip's folder holds only its video (ruling R41: no cover, caption or fight file)
            let name = "flute_vs_trombone_frames0-90";
            assert_eq!(folder, std::path::absolute(&out).unwrap().join(name));
            assert_eq!(entries(&folder), [format!("{name}.mp4")]);
            assert_eq!(entries(&out), [name]);
        }
        engine.send(Command::Shutdown);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A queued Stage Dive renders through `run_dive_job` with boxing's updates: its lines in order, every frame
    /// counted, every line done and a clip's folder holding only its video (skipped without ffmpeg, as boxing's).
    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine:: -- --include-ignored"
    )]
    fn a_queued_stage_dive_renders_to_a_folder() {
        let _one = one_encode();
        let (engine, root) = clip_engine();
        let out = root.join("Videos");
        let spec = enqueued(&engine, crate::engine::dive::squads_sample(), out.clone());
        assert!(spec.fight_toml.contains("game = \"stage_dive\""), "{}", spec.fight_toml);
        if have_ffmpeg() {
            engine.send(Command::RunJob {
                id: 8,
                fight_toml: spec.fight_toml.clone(),
                out_root: out.clone(),
                speed: crate::model::EncodeChoice::Best,
                fps: crate::model::FrameRate::Fps30,
            });
            let updates = job_until_end(&engine, 8, 240.0);
            let Some(JobUpdate::Done { folder, winner, .. }) = updates.last().cloned() else {
                panic!("{updates:?}");
            };
            let ff = FightFile::parse(&spec.fight_toml).unwrap();
            let m = bf_content::dive_match(&ff, spec.seed).unwrap();
            assert_eq!(winner, m.winner.map(usize::from));
            let order = started(&updates);
            assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
            let frames: Vec<(u32, u32)> = updates
                .iter()
                .filter_map(|u| match u {
                    JobUpdate::Frames { done, total, .. } => Some((*done, *total)),
                    _ => None,
                })
                .collect();
            assert_eq!(frames.last(), Some(&(90, 90)));
            // its check list is a Stage Dive's (Ruling 82): never a Focus line, the beat grid and the K.O. window
            // done (a clip runs no checks before its frames, so they carry no results here)
            assert!(
                !updates.iter().any(|u| matches!(
                    u,
                    JobUpdate::Step {
                        key: StepKey::Focus,
                        ..
                    }
                )),
                "{updates:?}"
            );
            let mut q = Queue::new();
            // queued as the desk queues it, its facts naming its game
            let id = q.add(JobSpec {
                facts: Some(crate::model::history::VideoFacts {
                    game: Game::StageDive,
                    ..Default::default()
                }),
                ..spec.clone()
            });
            q.start(id);
            for u in updates {
                q.apply(id, u);
            }
            let job = q.job(id).unwrap();
            assert!(matches!(job.state, JobState::Done { .. }), "{:?}", job.state);
            assert!(job.steps.iter().all(|l| l.state == StepState::Done), "{:?}", job.steps);
            assert_eq!(
                job.steps.iter().map(|l| l.key).collect::<Vec<_>>(),
                BAR_STEP_ORDER.to_vec()
            );
            let name = "flute_vs_euphonium_frames0-90";
            assert_eq!(folder, std::path::absolute(&out).unwrap().join(name));
            assert_eq!(entries(&folder), [format!("{name}.mp4")]);
            assert_eq!(entries(&out), [name]);
        }
        engine.send(Command::Shutdown);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine:: -- --include-ignored"
    )]
    fn a_queued_bar_fight_renders_its_match() {
        let _one = one_encode();
        let d = crate::engine::tests::bar_draft();
        let ff = fight_file(&d).expect("a fight file");
        // a seed whose match and whose boxing fight of the same file end differently, so the video's winner says
        // which game was rendered
        let boxed = |seed: u64| {
            let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).ok()?;
            bf_sim::run(&setup, false).ok()?.winner
        };
        let (seed, m) = (1..500)
            .map(|seed| (seed, bf_content::bar_match(&ff, seed).expect("a match")))
            .find(|(seed, m)| m.t_ko.is_some() && m.winner.map(|w| w.index()) != boxed(*seed))
            .expect("a seed under 500");
        let (engine, root) = clip_engine();
        let out = root.join("Videos");
        let spec = enqueued(&engine, Draft { seed: Some(seed), ..d }, out.clone());
        if have_ffmpeg() {
            engine.send(Command::RunJob {
                id: 8,
                fight_toml: spec.fight_toml.clone(),
                out_root: out.clone(),
                speed: crate::model::EncodeChoice::Best,
                fps: crate::model::FrameRate::Fps30,
            });
            let updates = job_until_end(&engine, 8, 240.0);
            let Some(JobUpdate::Done { folder, winner, .. }) = updates.last().cloned() else {
                panic!("{updates:?}");
            };
            assert_eq!(winner, m.winner.map(|w| w.index()), "seed {seed}");
            let name = "trumpet_vs_tuba_frames0-90";
            assert_eq!(entries(&folder), [format!("{name}.mp4")]);
            // Its check list is a Bar Fight's: never a Focus line, and the beat grid and the K.O. window done (a
            // clip runs no checks before its frames, so they carry no results here:
            // `a_bar_fight_jobs_events_fill_its_own_lines` has them).
            let lines: Vec<(StepKey, StepState)> = updates
                .iter()
                .filter_map(|u| match u {
                    JobUpdate::Step { key, state, .. } => Some((*key, *state)),
                    _ => None,
                })
                .collect();
            assert!(!lines.iter().any(|(key, _)| *key == StepKey::Focus), "{lines:?}");
            for key in [StepKey::BeatGrid, StepKey::KoWindow] {
                assert!(lines.contains(&(key, StepState::Done)), "{key:?}: {lines:?}");
            }
        }
        engine.send(Command::Shutdown);
        let _ = std::fs::remove_dir_all(&root);
    }

    // Review Focus 1
    #[test]
    fn a_root_that_cannot_be_written_fails_in_words() {
        let (engine, root) = clip_engine();
        let file = root.join("a file");
        std::fs::write(&file, b"not a folder").unwrap();
        let out = file.join("Videos");
        let spec = enqueued(&engine, episode_draft(), out.clone());
        engine.send(Command::RunJob {
            id: 3,
            fight_toml: spec.fight_toml,
            out_root: out,
            speed: crate::model::EncodeChoice::Best,
            fps: crate::model::FrameRate::Fps30,
        });
        let updates = job_until_end(&engine, 3, 60.0);
        let Some(JobUpdate::Failed { headline, detail, hint }) = updates.last().cloned() else {
            panic!("{updates:?}");
        };
        if have_ffmpeg() {
            assert_eq!(headline, "The output folder cannot be used");
            // the export's sentence, which says once that nothing was saved and what to do
            assert!(detail.starts_with("The output folder "), "{detail}");
            assert_eq!(
                detail.to_lowercase().matches("nothing was saved").count(),
                1,
                "{detail}"
            );
            assert!(detail.contains("choose another folder"), "{detail}");
            eprintln!("folder failure: {detail}");
            assert_eq!(hint, FailHint::CheckFolder);
        } else {
            assert_eq!(hint, FailHint::InstallFfmpeg);
        }
        // nothing is left behind
        assert_eq!(entries(&root), ["a file"]);
        engine.send(Command::Shutdown);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The marker that tells [`missing_ffmpeg_child`] it runs in the child process.
    const CHILD: &str = "BF_APP_JOBS_MISSING_FFMPEG_CHILD";

    /// `BALLFIGHT_FFMPEG` belongs to the whole process, and every other test runs in this one, so this test never
    /// sets it here: it runs [`missing_ffmpeg_child`] in a new process of this same test program, with the variable
    /// set for that process only (`Command::env`), where no other test can see it.
    #[test]
    fn missing_ffmpeg_fails_in_words() {
        let exe = std::env::current_exe().expect("this test program");
        let mut child = Process::new(exe)
            .args([
                "engine::jobs::tests::missing_ffmpeg_child",
                "--exact",
                "--include-ignored",
                "--test-threads=1",
                "--nocapture",
            ])
            .env("BALLFIGHT_FFMPEG", "/nonexistent")
            .env(CHILD, "1")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("the child test started");
        // Its output is read on threads of their own, so a full pipe can never stall it.
        let read = |pipe: Option<Box<dyn std::io::Read + Send>>| {
            std::thread::spawn(move || {
                let mut text = String::new();
                if let Some(mut p) = pipe {
                    let _ = p.read_to_string(&mut text);
                }
                text
            })
        };
        let stdout = read(
            child
                .stdout
                .take()
                .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
        );
        let stderr = read(
            child
                .stderr
                .take()
                .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
        );
        let deadline = Instant::now() + Duration::from_secs(180);
        let status = loop {
            if let Some(status) = child.try_wait().expect("the child can be waited for") {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("the child test did not end within 180 s, so it was stopped");
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        let said = format!(
            "{}\n{}",
            stdout.join().unwrap_or_default(),
            stderr.join().unwrap_or_default()
        );
        assert!(status.success(), "{said}");
        assert!(said.contains("1 passed"), "{said}");
        assert!(said.contains(&format!("{CHILD}: every check ran")), "{said}");
    }

    /// The other half of [`missing_ffmpeg_fails_in_words`]; it does nothing in an ordinary run.
    #[test]
    #[ignore = "run by missing_ffmpeg_fails_in_words in a process of its own"]
    fn missing_ffmpeg_child() {
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        let (engine, root) = clip_engine();
        engine.send(Command::CheckTools);
        let Event::Tools { ffmpeg } = wait_for(&engine, 30.0, |e| matches!(e, Event::Tools { .. })) else {
            unreachable!()
        };
        assert_eq!(ffmpeg, Err("ffmpeg was not found on this PC.".to_string()));
        let out = root.join("Videos");
        let spec = enqueued(&engine, episode_draft(), out.clone());
        engine.send(Command::RunJob {
            id: 1,
            fight_toml: spec.fight_toml,
            out_root: out.clone(),
            speed: crate::model::EncodeChoice::Best,
            fps: crate::model::FrameRate::Fps30,
        });
        let updates = job_until_end(&engine, 1, 60.0);
        let Some(JobUpdate::Failed { headline, detail, hint }) = updates.last().cloned() else {
            panic!("{updates:?}");
        };
        // BALLFIGHT_FFMPEG names a program that is not there: the export's own sentence (F11) says so and that the
        // setting is to be corrected.
        assert_eq!(
            (headline.as_str(), hint),
            ("ffmpeg cannot be used", FailHint::InstallFfmpeg)
        );
        assert!(
            detail.contains("was not found at /nonexistent") && detail.contains("correct the setting"),
            "{detail}"
        );
        assert!(!out.exists(), "nothing was made");
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("nothing was written");
        println!("{CHILD}: every check ran");
    }

    #[test]
    fn tools_are_named() {
        let (engine, root) = clip_engine();
        engine.send(Command::CheckTools);
        let Event::Tools { ffmpeg } = wait_for(&engine, 30.0, |e| matches!(e, Event::Tools { .. })) else {
            unreachable!()
        };
        match bf_export::find_ffmpeg() {
            Ok(f) => {
                assert!(f.version.starts_with("ffmpeg "), "{}", f.version);
                assert_eq!(ffmpeg, Ok(tools_line(&f)));
            }
            Err(_) => assert_eq!(ffmpeg, Err(NO_FFMPEG.to_string())),
        }
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("nothing was written");
    }

    #[test]
    fn tools_say_where_ffmpeg_came_from() {
        let found = |source| bf_export::Ffmpeg {
            ffmpeg: PathBuf::from(r"C:\x\ffmpeg.exe"),
            ffprobe: PathBuf::from(r"C:\x\ffprobe.exe"),
            version: "ffmpeg 9.0.2".to_string(),
            source,
        };
        assert_eq!(
            tools_line(&found(bf_export::FfmpegSource::WithTheApp)),
            "ffmpeg 9.0.2, comes with the app"
        );
        for source in [bf_export::FfmpegSource::Setting, bf_export::FfmpegSource::Path] {
            assert_eq!(tools_line(&found(source)), "ffmpeg 9.0.2, found on this PC");
        }
    }

    /// A new empty folder under the temp folder, removed when dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(what: &str) -> TempDir {
            static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("bf-app tools {what} {}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("the test's temp folder");
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_broken_own_copy_is_not_called_missing() {
        // the setting, the app's folder and the PATH are passed in: nothing of the process changes
        let none = TempDir::new("empty path");
        let path = Some(none.0.clone().into_os_string());

        // nothing anywhere: today's words
        let missing = tools_answer(bf_export::find_ffmpeg_with(None, None, path.clone()));
        assert_eq!(missing, Err(NO_FFMPEG.to_string()));
        let empty_own = TempDir::new("empty own");
        let missing = tools_answer(bf_export::find_ffmpeg_with(
            None,
            Some(empty_own.0.clone()),
            path.clone(),
        ));
        assert_eq!(missing, Err(NO_FFMPEG.to_string()));

        // the app's own folder holds ffmpeg.exe but no ffprobe.exe: the export's sentence
        let own = TempDir::new("own");
        std::fs::write(own.0.join("ffmpeg.exe"), b"not run").expect("a stand-in file");
        let broken = tools_answer(bf_export::find_ffmpeg_with(None, Some(own.0.clone()), path));
        let Err(said) = broken else { panic!("{broken:?}") };
        assert_eq!(
            said,
            format!(
                "The app's own ffprobe is missing from {}, so a finished video cannot be checked; install the app \
                 again.",
                own.0.display()
            )
        );
        assert!(!said.contains("not found"), "{said}");
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine:: -- --include-ignored"
    )]
    fn cancel_leaves_nothing() {
        let _one = one_encode();
        let (engine, root) = clip_engine();
        let out = root.join("Videos");
        let spec = enqueued(&engine, episode_draft(), out.clone());
        if have_ffmpeg() {
            engine.send(Command::RunJob {
                id: 5,
                fight_toml: spec.fight_toml,
                out_root: out.clone(),
                speed: crate::model::EncodeChoice::Best,
                fps: crate::model::FrameRate::Fps30,
            });
            wait_for(&engine, 120.0, |e| {
                matches!(
                    e,
                    Event::Job {
                        id: 5,
                        update: JobUpdate::Frames { .. }
                    }
                )
            });
            let asked = Instant::now();
            engine.send(Command::CancelJob { id: 5 });
            let updates = job_until_end(&engine, 5, 30.0);
            assert_eq!(updates.last(), Some(&JobUpdate::Cancelled), "{updates:?}");
            assert!(
                updates
                    .iter()
                    .all(|u| !matches!(u, JobUpdate::Done { .. } | JobUpdate::Failed { .. })),
                "{updates:?}"
            );
            eprintln!(
                "cancelled {:.2} s after the cancel was sent",
                asked.elapsed().as_secs_f64()
            );
            // bf-export removed its hidden temporary folder before the answer
            assert_eq!(entries(&out), Vec::<String>::new());
            // nothing more comes for it
            engine.send(Command::CheckTools);
            wait_for(&engine, 30.0, |e| {
                assert!(!matches!(e, Event::Job { id: 5, .. }), "{e:?}");
                matches!(e, Event::Tools { .. })
            });
        }
        engine.send(Command::Shutdown);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// How many ffmpeg processes on this PC have `marker` in their command line (Windows: asked of the system's
    /// process list through PowerShell; the job's output path is on ffmpeg's command line).
    #[cfg(windows)]
    fn ffmpegs_with(marker: &str) -> usize {
        let script = format!(
            "@(Get-CimInstance Win32_Process -Filter \"Name='ffmpeg.exe'\" | Where-Object {{ $_.CommandLine -like \
             '*{marker}*' }}).Count"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .expect("PowerShell lists the processes");
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("a count, not {out:?}"))
    }

    /// The app's exit while a video is in its frames stage: the engine stops within the app's wait, every thread of
    /// it has ended inside the engine's own wait, no ffmpeg of that job is left running, and nothing is left in the
    /// output folder (no `.mp4.part` finished in a hidden temp folder).
    #[cfg(windows)]
    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine:: -- --include-ignored"
    )]
    fn stopping_the_engine_mid_render_leaves_no_ffmpeg() {
        let _one = one_encode();
        if !have_ffmpeg() {
            return;
        }
        let marker = format!("bf-app-jobs-stop-{}", std::process::id());
        let root = std::env::temp_dir().join(&marker);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("the test's temp folder");
        let config = EngineConfig {
            workers: 4,
            paths: Paths::under(&root),
            clip: Some(0..900),
            search_limit: None,
            search_stop: Some(200),
        };
        let engine = super::super::spawn(Arc::new(|| {}), config);
        let out = root.join("Videos");
        let spec = enqueued(&engine, episode_draft(), out.clone());
        engine.send(Command::RunJob {
            id: 7,
            fight_toml: spec.fight_toml,
            out_root: out.clone(),
            speed: crate::model::EncodeChoice::Best,
            fps: crate::model::FrameRate::Fps30,
        });
        wait_for(&engine, 180.0, |e| {
            matches!(
                e,
                Event::Job {
                    id: 7,
                    update: JobUpdate::Frames { .. }
                }
            )
        });
        // the check sees this job's ffmpeg while it encodes, so it can fail
        let deadline = Instant::now() + Duration::from_secs(30);
        while ffmpegs_with(&marker) == 0 {
            assert!(Instant::now() < deadline, "this job's ffmpeg was never seen running");
            std::thread::sleep(Duration::from_millis(100));
        }
        let asked = Instant::now();
        let stopped = engine.stop(crate::app::ENGINE_STOP);
        let took = asked.elapsed();
        eprintln!("the engine stopped {:.2} s after it was asked", took.as_secs_f64());
        assert!(stopped, "the engine did not stop within {:?}", crate::app::ENGINE_STOP);
        assert!(
            took < super::super::STOP_WAIT,
            "every engine thread ended inside the engine's own wait ({took:?})"
        );
        assert_eq!(ffmpegs_with(&marker), 0, "an ffmpeg outlived the engine");
        assert_eq!(
            entries(&out),
            Vec::<String>::new(),
            "nothing is left in the output folder"
        );
        drop(engine);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_file_that_cannot_be_fought_fails_in_words() {
        let (engine, root) = clip_engine();
        engine.send(Command::RunJob {
            id: 1,
            fight_toml: "not a fight file".to_string(),
            out_root: root.join("out"),
            speed: crate::model::EncodeChoice::Best,
            fps: crate::model::FrameRate::Fps30,
        });
        let updates = job_until_end(&engine, 1, 30.0);
        let [JobUpdate::Failed { headline, detail, hint }] = &updates[..] else {
            panic!("{updates:?}");
        };
        assert_eq!(
            (headline.as_str(), *hint),
            ("The video could not be made", FailHint::None)
        );
        assert!(
            detail.starts_with("This fight cannot be used: ") && detail.ends_with(" Nothing was saved."),
            "{detail}"
        );
        // cancelling a job that is not running does nothing
        engine.send(Command::CancelJob { id: 99 });
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("nothing was written");
    }

    #[test]
    fn a_replaced_job_gets_one_last_word() {
        // Without a coordinator: the handler and a context of its own.
        let (engine, side) = crate::seam::channel(Arc::new(|| {}));
        let root = std::env::temp_dir().join(format!("bf-app-jobs-replaced-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let config = EngineConfig {
            workers: 1,
            paths: Paths::under(&root),
            clip: Some(CLIP),
            search_limit: None,
            search_stop: Some(200),
        };
        let ctx = Ctx::new(side.events.clone(), config);
        let mut state = State::default();
        let toml = fight_file(&episode_draft()).expect("the episode").to_toml();
        let mut flags = Vec::new();
        for id in [1, 2] {
            handle_job(&mut state, &ctx, id, &toml, &root.join("out"));
            flags.push(state.running.last().expect("a running job").cancel.clone());
        }
        // the first one was replaced: its flag is set, and only the second is running
        assert!(flags[0].load(Ordering::SeqCst));
        assert_eq!(state.running.len(), 1);
        assert_eq!(state.running[0].id, 2);
        handle(&mut state, &ctx, Command::CancelJob { id: 2 });
        // wait until both jobs' threads have let go of their flags (they have ended); the test then holds the only
        // clones
        drop(state);
        let deadline = Instant::now() + Duration::from_secs(60);
        while flags.iter().any(|f| Arc::strong_count(f) > 1) {
            assert!(Instant::now() < deadline, "a job's thread did not end");
            std::thread::sleep(Duration::from_millis(10));
        }
        let mut last_words: BTreeMap<JobId, Vec<JobUpdate>> = BTreeMap::new();
        while let Some(e) = engine.poll() {
            if let Event::Job { id, update } = e
                && matches!(
                    update,
                    JobUpdate::Done { .. } | JobUpdate::Failed { .. } | JobUpdate::Cancelled
                )
            {
                last_words.entry(id).or_default().push(update);
            }
        }
        // exactly one each: the replaced job's `Cancelled`, sent when it was replaced, and the second's own
        assert_eq!(last_words.get(&1), Some(&vec![JobUpdate::Cancelled]), "{last_words:?}");
        assert_eq!(last_words.get(&2).map(Vec::len), Some(1), "{last_words:?}");
        if have_ffmpeg() {
            assert_eq!(last_words[&2], [JobUpdate::Cancelled]);
        }
        // no video folder was left
        assert_eq!(entries(&root.join("out")), Vec::<String>::new());
        ctx.shutdown();
        let _ = std::fs::remove_dir_all(&root);
    }

    fn handle_job(state: &mut State, ctx: &Ctx, id: JobId, toml: &str, out: &Path) {
        handle(
            state,
            ctx,
            Command::RunJob {
                id,
                fight_toml: toml.to_string(),
                out_root: out.to_path_buf(),
                speed: crate::model::EncodeChoice::Best,
                fps: crate::model::FrameRate::Fps30,
            },
        );
    }
}

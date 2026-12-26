//! The render queue, the output folder, the library and the settings.
//!
//! A job is sent with Settings' "Video encoding" as it stands when the job starts (`RunJob { speed }`), so a change
//! applies to the next video that starts and never to one already rendering. While a video renders, "Restart now",
//! "Go back" and "Remove the app" wait (`upkeep.rs`, which reads `Queue::rendering`).
//!
//! One rule decides the "Add to queue" button ([`why_not_add`]): the screen shows its reason and disables the
//! button, and `Action::AddToQueue` sends the video exactly when it gives none, so the button is never enabled
//! without doing something and never disabled without its reason.
//!
//! Late answers (Review Focus 3) change nothing:
//! - a `Folder` answer for another root, or for another pair's folder name (an empty name is about the folder
//!   itself, as at start or after creating it);
//! - a `Library` for a folder that is no longer the output folder, and a `LibraryCover` for a folder that is not
//!   among the library's entries;
//! - a `Job` update for a job that is not rendering (one the queue does not hold, a waiting one, or one already
//!   finished or cancelled);
//! - a `FightOpened` when no open is pending. Only the person cancels an open (ruling M2-R20): one open is pending
//!   at a time (a later one replaces it), and an action of theirs that changes the fight drops it. No engine event
//!   does: not a result that begins a generation meanwhile (a balance with a new handicap, a second roster), which
//!   the opened fight replaces, and not a `Problem`, which does not say what it answers. An open whose file could
//!   not be opened stays waiting, harmlessly, until the person's next open or fight change replaces it.
//!
//! An `Enqueued` is never late: the owner asked for that video, fixed when it was asked for, so it joins the queue
//! even if the draft has changed since.

use std::path::{Path, PathBuf};

use bf_core::fightfile::Game;

use super::{Action, AppState, Effect, LibraryView, QueueAction, ViewModel};
use crate::model::desk::RecipeRow;
use crate::model::draft::Draft;
use crate::model::history::{RequestLink, VideoFacts};
use crate::model::library::FolderState;
use crate::model::queue::{JobState, JobUpdate};
use crate::model::story;
use crate::model::{Gen, JobId, Notice, View};
use crate::seam::{Command, Event};
use crate::wording;

/// What the queue, folder and library rules remember between actions and events.
#[derive(Debug, Default)]
pub(crate) struct QueueRun {
    /// The output folder, the pair's folder name and the seed the folder was last checked for.
    checked: Option<(PathBuf, String, Option<u64>)>,
    /// The rendering job's last frame count: id, frames done, of total, seconds since the first frame.
    frames: Option<(JobId, u32, u32, f32)>,
    /// The one fight asked to be opened and not answered yet.
    pending_open: Option<PendingOpen>,
    /// "Opened {title}", with the draft and view it was shown with: it stays while they do.
    opened: Option<(String, Draft, View)>,
    /// `vm.folder` came from an answer about the current pair's folder name (not only about the folder itself).
    folder_named: bool,
    /// The output folder has been scanned since the app started (`vm.library.entries` says what is on disk).
    scanned: bool,
    /// The history rows of videos finished since the last scan, which it has not seen yet.
    made_since_scan: std::collections::BTreeSet<u64>,
}

/// A fight asked to be opened: what was asked for, and the recipe row it lands on (`None`: the fight cards).
#[derive(Debug)]
struct PendingOpen {
    /// For the record; the answer (`FightOpened`) does not echo it, so the last asked-for open is the one answered.
    _what: OpenWhat,
    row: Option<RecipeRow>,
}

#[derive(Debug)]
#[expect(
    dead_code,
    reason = "kept for the record and the state's Debug print; `FightOpened` does not echo what was opened"
)]
enum OpenWhat {
    /// A library video's fight file.
    File(PathBuf),
    /// A queued job's fight text.
    Text(String),
}

/// The video's facts for the history as it is queued: the draft's arena (the Main Event with its mood) and a Bar
/// Fight's page, the take's story (none before it is drawn) and the request row it was started from, with who asked and
/// what they said.
pub fn video_facts(vm: &ViewModel) -> VideoFacts {
    let d = &vm.draft;
    let story = vm.take.story.as_ref();
    let request = d.request.fight.clone().map(|fight| {
        let handles = d.request.handles();
        RequestLink {
            fight,
            people: d.request.count.unwrap_or(handles.len() as u32),
            handles,
            comment: d.request.comment.clone(),
        }
    });
    VideoFacts {
        game: d.game,
        page: (d.game == Game::BarFight).then_some(d.bar),
        venue: d.venue.clone(),
        mood: crate::model::draft::mood_in(&d.venue, &d.venue_mood),
        folder: None,
        winner_hp: story.map(|s| s.winner_hp),
        t_ko: story.and_then(|s| s.t_ko),
        lead_changes: story.map(|s| s.lead_changes),
        tags: story.map_or_else(Vec::new, |s| {
            story::tags(s).iter().map(|t| t.words().to_string()).collect()
        }),
        request,
        run: None,
        post_day: None,
    }
}

/// The output folder's problem in words, when it is missing or cannot be written to; `None` when it can be used or
/// has not been checked yet. The Caption row's More shows it, with "Create folder" when the folder is missing.
pub fn folder_words(vm: &ViewModel) -> Option<String> {
    let path = vm.settings.output_folder.display();
    match &vm.folder {
        FolderState::Missing => Some(format!(
            "The output folder {path} is missing. Create it, or choose another folder."
        )),
        FolderState::NotWritable(_) => Some(format!(
            "The output folder {path} cannot be written to. Choose another folder."
        )),
        FolderState::Unknown | FolderState::Ok { .. } => None,
    }
}

/// Why "Add to queue" cannot do anything now, in words; `None` when it can. The first of these that holds: a fight
/// problem; no seed; a take problem; the take still being drawn; its sound still being built (its checks not made
/// yet); the take's soundtrack failing a check its fix could not put right, with the next fight to try
/// (`ViewModel::failed_take_words`); the output folder not checked yet, missing or not writable ([`folder_words`]);
/// ffmpeg not answered yet, not found, or the app's own copy broken (its own sentence).
pub fn why_not_add(vm: &ViewModel) -> Option<String> {
    if let Some(problem) = &vm.fight_problem {
        let game = crate::model::draft::game_name(vm.draft.game);
        return Some(if vm.pair_has_no_moves() {
            format!("Not in {game} yet.")
        } else {
            problem.clone()
        });
    }
    let Some(seed) = vm.draft.seed else {
        return Some("Pick a seed first.".to_string());
    };
    if let Some(problem) = &vm.take.problem {
        return Some(problem.clone());
    }
    if vm.take.story.is_none() {
        return Some(format!("Seed {seed} is still being drawn."));
    }
    if vm.take.music.is_none() {
        return Some(format!("Seed {seed}'s sound is still being built."));
    }
    if let Some(words) = vm.failed_take_words() {
        return Some(words);
    }
    if vm.folder == FolderState::Unknown {
        return Some("Checking the output folder.".to_string());
    }
    if let Some(words) = folder_words(vm) {
        return Some(words);
    }
    match &vm.ffmpeg {
        None => Some("Looking for ffmpeg.".to_string()),
        // a broken copy of the app's own ffmpeg: the export's sentence, which says to install the app again
        Some(Err(said)) if bf_export::is_about_the_apps_own(said) => Some(said.clone()),
        Some(Err(_)) => Some(
            "ffmpeg was not found on this PC, so videos cannot be saved yet. Install ffmpeg, then start the app again."
                .to_string(),
        ),
        Some(Ok(_)) => None,
    }
}

/// The word a rematch's intro card shows in place of VS.
pub const REMATCH: &str = "REMATCH";

impl AppState {
    /// At start: a job the app closed on waits again and the queue is paused if anything waits; the notices
    /// already given are kept and the restart's own follows them.
    pub(super) fn after_restart(&mut self) {
        let interrupted = self.vm.queue.after_restart() as u64;
        // Held videos wait for their own time and leave the queue running (`Queue::after_restart`): not counted.
        let waiting = self.vm.queue.waiting_free() as u64;
        let text = if interrupted == 1 {
            "1 video was interrupted when the app closed. It is back in the queue. Resume the queue to render it."
                .to_string()
        } else if interrupted > 1 {
            format!(
                "{} were interrupted when the app closed. They are back in the queue. Resume the queue to render \
                 them.",
                wording::plural(interrupted, "video", "videos")
            )
        } else if waiting == 1 {
            "1 video is waiting in the queue. Resume the queue to render it.".to_string()
        } else if waiting > 1 {
            format!(
                "{} are waiting in the queue. Resume the queue to render them.",
                wording::plural(waiting, "video", "videos")
            )
        } else {
            return;
        };
        self.vm.notices.push(Notice { text });
    }

    /// The actions of the queue, the output folder, the library and the settings.
    pub(super) fn queue_action(&mut self, action: Action, fx: &mut Vec<Effect>) {
        match action {
            Action::ChangeFolder => fx.push(Effect::Send(Command::PickFolder {
                start: self.vm.settings.output_folder.clone(),
            })),
            Action::CreateFolder => fx.push(Effect::Send(Command::CreateFolder {
                root: self.vm.settings.output_folder.clone(),
            })),
            Action::AddToQueue => {
                if why_not_add(&self.vm).is_none() {
                    fx.push(Effect::Send(Command::Enqueue {
                        draft: self.vm.draft.clone(),
                        out_root: self.vm.settings.output_folder.clone(),
                        facts: Some(Box::new(video_facts(&self.vm))),
                        hold: None,
                    }));
                }
            }
            Action::Queue(a) => self.on_queue_action(a, fx),
            Action::RefreshLibrary => self.scan_library(fx),
            Action::SelectVideo(folder) => {
                if self.in_library(&folder) {
                    self.vm.library.selected = Some(folder);
                }
            }
            Action::Reopen(folder) => {
                // Only an entry of the library leads anywhere (ruling M2-R18), and only one that can be reopened.
                let path = self
                    .vm
                    .library
                    .entries
                    .iter()
                    .find(|e| e.folder == folder && e.problem.is_none())
                    .and_then(|e| e.fight_path.clone());
                if let Some(path) = path {
                    self.ask_open(OpenWhat::File(path.clone()), None);
                    fx.push(Effect::Send(Command::OpenFight { path }));
                }
            }
            Action::OpenVideoFolder(folder) => {
                if self.in_library(&folder) {
                    fx.push(Effect::Send(Command::RevealFolder { path: folder }));
                }
            }
            Action::SetWorkers(n) => {
                let n = n.clamp(1, self.vm.cores.max(1));
                self.vm.settings.workers = n;
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
                fx.push(Effect::Send(Command::SetWorkers(n)));
            }
            // A video already rendering keeps the setting it started with; the next one takes this.
            Action::SetEncode(choice) if choice != self.vm.settings.encode => {
                self.vm.settings.encode = choice;
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
            }
            // A video already rendering keeps the frame rate it started with; the next one takes this.
            Action::SetFrameRate(rate) if rate != self.vm.settings.frame_rate => {
                self.vm.settings.frame_rate = rate;
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
            }
            Action::SetRematchText(on) if on != self.vm.settings.rematch_text => {
                self.vm.settings.rematch_text = on;
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
                // the preview card follows the switch
                self.redraw_card(fx);
            }
            // A video already rendering keeps the size it started with; the next one and the preview take this.
            Action::SetNumberSize(pct) if crate::model::fit_number_size(pct) != self.vm.settings.number_size => {
                self.vm.settings.number_size = crate::model::fit_number_size(pct);
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
                self.redraw_card(fx);
            }
            // The fight on the desk, and those in the queue, keep theirs; the next new Bar Fight takes this.
            Action::SetBarStart(bar) if crate::model::fit_bar(bar) != self.vm.settings.bar => {
                self.vm.settings.bar = crate::model::fit_bar(bar);
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
            }
            // A video already rendering keeps the opening it started with; the next one takes this.
            Action::SetIntroCard(card) if card != self.vm.settings.intro => {
                self.vm.settings.intro = card;
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
                // the preview card follows the switches
                self.redraw_card(fx);
            }
            // A search already running keeps the stop it started with; the next one takes this.
            Action::SetSearchStop(stop) if stop != self.vm.settings.search_stop => {
                self.vm.settings.search_stop = stop;
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
                fx.push(Effect::Send(Command::SetSearchStop(stop.fits())));
            }
            Action::Dismiss(i) if i < self.vm.notices.len() => {
                self.vm.notices.remove(i);
            }
            // The other actions are the fight's (`fight.rs`, `seeds.rs`); a notice that is not there stays gone.
            _ => {}
        }
    }

    fn on_queue_action(&mut self, action: QueueAction, fx: &mut Vec<Effect>) {
        let q = &mut self.vm.queue;
        match action {
            QueueAction::Pause => {
                q.paused = true;
                fx.push(Effect::SaveQueue(q.clone()));
            }
            QueueAction::Resume => {
                q.paused = false;
                self.save_and_run_next(fx);
            }
            QueueAction::Cancel(id) => {
                if q.rendering() == Some(id) {
                    fx.push(Effect::Send(Command::CancelJob { id }));
                }
            }
            QueueAction::Remove(id) => {
                if q.remove(id) {
                    if self.vm.selected_job == Some(id) {
                        self.vm.selected_job = None;
                    }
                    fx.push(Effect::SaveQueue(self.vm.queue.clone()));
                }
            }
            QueueAction::Move { id, to } => {
                if q.move_to(id, to) {
                    fx.push(Effect::SaveQueue(q.clone()));
                }
            }
            QueueAction::Requeue(id) => {
                if q.requeue(id) {
                    self.save_and_run_next(fx);
                }
            }
            QueueAction::Select(id) => {
                if q.job(id).is_some() {
                    self.vm.selected_job = Some(id);
                }
            }
            QueueAction::OpenFolder(id) => {
                if let Some(job) = q.job(id) {
                    let path = match &job.state {
                        JobState::Done { folder, .. } => folder.clone(),
                        _ => job.spec.out_root.clone(),
                    };
                    fx.push(Effect::Send(Command::RevealFolder { path }));
                }
            }
            QueueAction::OpenIn { id, row } => {
                if let Some(job) = q.job(id) {
                    let toml = job.spec.fight_toml.clone();
                    self.ask_open(OpenWhat::Text(toml.clone()), row);
                    fx.push(Effect::Send(Command::OpenFightText { toml }));
                }
            }
        }
    }

    /// The events of the queue, the output folder, the library and opened fights.
    pub(super) fn queue_event(&mut self, event: Event, fx: &mut Vec<Effect>) {
        match event {
            Event::Enqueued { spec } => {
                self.vm.queue.add(spec);
                self.save_and_run_next(fx);
            }
            Event::EnqueueFailed {
                problem,
                run,
                fighters,
                seed,
            } => {
                self.autopilot_refused(run, &fighters, seed, &problem, fx);
                self.vm.notices.push(Notice { text: problem });
            }
            Event::Job { id, update } => self.on_job(id, update, fx),
            Event::Library { root, entries, problem } => {
                if root != self.vm.settings.output_folder {
                    return;
                }
                let lib = &mut self.vm.library;
                lib.covers
                    .retain(|folder, _| entries.iter().any(|e| &e.folder == folder));
                if lib
                    .selected
                    .as_ref()
                    .is_some_and(|s| !entries.iter().any(|e| &e.folder == s))
                {
                    lib.selected = None;
                }
                lib.entries = entries;
                lib.problem = problem;
                lib.scanning = false;
                // Stage Dives made before the history kept everybody's names learn them from their own files
                let lib = &self.vm.library.entries;
                let told = |row: &crate::model::history::FightRecord| {
                    let fight = crate::state::post::entry_of(row, lib)?.fight.as_ref()?;
                    (fight.fighters == row.fighters).then_some(&fight.details)
                };
                if self.vm.history.learn_sides(told) {
                    fx.push(Effect::SaveHistory(self.vm.history.clone()));
                    self.redraw_card(fx);
                }
                self.run.scanned = true;
                self.run.made_since_scan.clear();
            }
            Event::LibraryCover { folder, cover } => {
                if self.in_library(&folder) {
                    self.vm.library.covers.insert(folder, cover);
                }
            }
            Event::FightOpened { draft, title } => self.on_fight_opened(*draft, title, fx),
            Event::Tools { ffmpeg } => self.vm.ffmpeg = Some(ffmpeg),
            Event::Folder { root, name, state } => {
                let stem = self.vm.video_name();
                if root != self.vm.settings.output_folder || !(name.is_empty() || name == stem) {
                    return;
                }
                if !name.is_empty() {
                    self.run.folder_named = true;
                    self.vm.folder = state;
                    return;
                }
                // An answer about the folder itself says nothing about the pair's name: a `taken` already known
                // for the pair is kept.
                self.vm.folder = match (state, &self.vm.folder) {
                    (FolderState::Ok { .. }, FolderState::Ok { taken }) if self.run.folder_named => {
                        FolderState::Ok { taken: *taken }
                    }
                    (state, _) => {
                        self.run.folder_named = false;
                        state
                    }
                };
            }
            Event::FolderPicked { path: Some(path) } => {
                self.vm.settings.output_folder = path;
                fx.push(Effect::SaveSettings(self.vm.settings.clone()));
                self.vm.library = LibraryView::default();
                self.check_folder(fx);
                self.scan_library(fx);
            }
            Event::FolderPicked { path: None } => {}
            // A problem does not say what it answers, so it leaves a waiting open alone (ruling M2-R20).
            Event::Problem { text } => self.vm.notices.push(Notice { text }),
            _ => {}
        }
    }

    fn on_job(&mut self, id: JobId, update: JobUpdate, fx: &mut Vec<Effect>) {
        if self.vm.queue.rendering() != Some(id) {
            // Late: a job that is not rendering (Review Focus 3).
            return;
        }
        let ends = matches!(
            update,
            JobUpdate::Done { .. } | JobUpdate::Failed { .. } | JobUpdate::Cancelled
        );
        let is_done = matches!(update, JobUpdate::Done { .. });
        let folder = match &update {
            JobUpdate::Done { folder, .. } => Some(folder.clone()),
            _ => None,
        };
        let finished = match &update {
            JobUpdate::Done {
                winner, finished_at, ..
            } => self.vm.queue.job(id).and_then(|job| {
                // the tempo, theme, handicap (and a Stage Dive's match) from the job's own fight file (a file that
                // does not read gives none: the row is then known by its fighters and seed only); the winner by name,
                // whatever side it won on (a Free For All's third fighter on included)
                let ff = bf_core::fightfile::FightFile::parse(&job.spec.fight_toml).ok();
                let winner = winner.and_then(|side| {
                    let fighters = job.spec.fighters.as_ref()?;
                    crate::model::history::winner_name(ff.as_ref(), fighters, side)
                });
                let details = ff.as_ref().map(crate::model::history::FightDetails::of);
                let facts = job.spec.facts.clone();
                job.spec
                    .fighters
                    .clone()
                    .map(|f| (f, job.spec.seed, details, winner, *finished_at, facts))
            }),
            _ => None,
        };
        if let JobUpdate::Frames { done, total, seconds } = update {
            self.run.frames = Some((id, done, total, seconds));
        }
        self.vm.queue.apply(id, update);
        if ends {
            self.run.frames = None;
            self.vm.queue.trim();
            if self.vm.selected_job.is_some_and(|sel| self.vm.queue.job(sel).is_none()) {
                self.vm.selected_job = None;
            }
            // The finished fight goes in the history first, so the next job's intro card counts its result.
            if let Some((fighters, seed, details, winner, made, facts)) = finished {
                let row = self.vm.history.record_with(fighters, seed, details, winner, made);
                if let Some(facts) = facts {
                    self.vm.history.set_video(row, VideoFacts { folder, ..facts });
                    self.run.made_since_scan.insert(row);
                }
                fx.push(Effect::SaveHistory(self.vm.history.clone()));
            }
            // Review Focus 4: whatever the end, the queue goes on.
            self.save_and_run_next(fx);
            if is_done {
                self.scan_library(fx);
            }
        }
    }

    /// Saves the queue after a change, starting the next waiting job first when nothing renders and the queue is
    /// not paused, so the saved queue holds that job as rendering (a restart then knows it was interrupted). A held
    /// job starts only once its time has come or the PC is idle (`Queue::next_to_run_at`, `timing.rs`).
    pub(super) fn save_and_run_next(&mut self, fx: &mut Vec<Effect>) {
        let next = self.vm.queue.next_to_run_at(self.clock.now(), self.idle_now());
        if let Some(id) = next {
            self.vm.queue.start(id);
        }
        fx.push(Effect::SaveQueue(self.vm.queue.clone()));
        if let Some(job) = next.and_then(|id| self.vm.queue.job(id)) {
            self.run.frames = None;
            fx.push(Effect::Send(Command::RunJob {
                id: job.id,
                fight_toml: self.job_fight_toml(&job.spec),
                out_root: job.spec.out_root.clone(),
                // Settings' "Video encoding" as it stands now that the job starts; the video's own frame rate, else
                // Settings' as it stands now.
                speed: self.vm.settings.encode,
                fps: job.spec.show.map_or(self.vm.settings.frame_rate, |c| c.frame_rate),
                rematches: self.job_rematches(&job.spec),
            }));
        }
    }

    /// How many times a job's fighters have met before in its game, now that it starts: the uploaded fights and the
    /// videos still to post, this fight not counted.
    fn job_rematches(&self, spec: &crate::model::queue::JobSpec) -> u32 {
        let (Some(fighters), Ok(ff)) = (&spec.fighters, bf_core::fightfile::FightFile::parse(&spec.fight_toml)) else {
            return 0;
        };
        let details = crate::model::history::FightDetails::of(&ff);
        let this = Some((spec.seed, Some(&details)));
        (self.vm.history).met_before(fighters, ff.game, this, &|row| self.still_to_post(row))
    }

    /// The fight file a job renders: its own, with two things worked out now that it starts.
    ///
    /// The opening's parts, when the file has an opening (`convert::apply_intro`): Settings' "Intro card" switches,
    /// the fighters' teams, and their records over the uploaded fights and the videos still to post, this fight not counted.
    ///
    /// REMATCH in place of VS on the intro card when Settings' "Rematch intro" is on, the fight is a rematch
    /// ([`History::is_rematch`]) and the file has no middle word of its own. The word goes along the divider, as
    /// the Horn vs Trombone rematch had it; where it fits at no scale between the two names the card keeps VS, so
    /// a video never fails for it.
    ///
    /// The damage numbers' size: Settings' "Damage numbers" as it stands now (`picture.number_size`).
    ///
    /// [`History::is_rematch`]: crate::model::history::History::is_rematch
    ///
    /// Each of these is the video's own show choice when it was queued with one (`JobSpec::show`), else Settings'.
    pub(crate) fn job_fight_toml(&self, spec: &crate::model::queue::JobSpec) -> String {
        let own = || spec.fight_toml.clone();
        let Some(fighters) = &spec.fighters else {
            return own();
        };
        let Ok(mut ff) = bf_core::fightfile::FightFile::parse(&spec.fight_toml) else {
            return own();
        };
        let details = crate::model::history::FightDetails::of(&ff);
        let show = spec
            .show
            .unwrap_or_else(|| crate::model::draft::ShowChoices::of(&self.vm.settings));
        let everyone = match &details.dive {
            Some(dive) => dive.sides.concat(),
            None => fighters.to_vec(),
        };
        let plan = self.intro_plan(show.intro, &everyone, Some((fighters, spec.seed, &details)));
        let rematch = show.rematch_text
            && self
                .vm
                .history
                .is_rematch_with(fighters, spec.seed, Some(&details), &|row| self.still_to_post(row));
        // The "Damage numbers"; 100% leaves the file as it is.
        let size = crate::model::number_scale(show.number_size);
        let sized = (ff.picture.number_size - size).abs() > 1e-9;
        ff.picture.number_size = size;
        if crate::engine::convert::dress_card(&mut ff, Some(&plan), rematch) | sized {
            ff.to_toml()
        } else {
            own()
        }
    }

    /// Whether a history row not ticked uploaded is a video made and still to post, so an intro card counts it (a
    /// batch's earlier fights): its video folder is on disk at the last scan, or it was finished since. Before the
    /// first scan every made video counts.
    pub(crate) fn still_to_post(&self, row: &crate::model::history::FightRecord) -> bool {
        let made = row.video.as_ref().is_some_and(|v| v.folder.is_some());
        made && (!self.run.scanned
            || self.run.made_since_scan.contains(&row.id)
            || crate::state::post::entry_of(row, &self.vm.library.entries).is_some())
    }

    /// A fight is asked to be opened, landing on the desk with `row` open; it replaces any open still waiting (the
    /// last one wins).
    fn ask_open(&mut self, what: OpenWhat, row: Option<RecipeRow>) {
        self.run.pending_open = Some(PendingOpen { _what: what, row });
    }

    fn on_fight_opened(&mut self, draft: Draft, title: String, fx: &mut Vec<Effect>) {
        let Some(open) = self.run.pending_open.take() else {
            // Nobody asked, or the person moved on since (ruling M2-R20).
            return;
        };
        // The desk first, with the drawer closed so the fight shows; the opened fight replaces whatever the engine
        // left meanwhile (its balance and search start by themselves once both corners are filled); then its row
        // opens.
        self.show_view(View::Desk, fx);
        self.vm.desk.drawer = None;
        self.vm.desk.open = open.row;
        self.open_draft(draft, fx);
        self.go(View::Desk, fx);
        if self.vm.draft.seed.is_some() {
            self.ask_take(fx);
        }
        self.run.opened = Some((title, self.vm.draft.clone(), self.vm.view));
    }

    /// Asks for the videos under the output folder (the Library opening, "Refresh", a video done, a new folder).
    pub(super) fn scan_library(&mut self, fx: &mut Vec<Effect>) {
        self.vm.library.scanning = true;
        fx.push(Effect::Send(Command::ScanLibrary {
            root: self.vm.settings.output_folder.clone(),
        }));
    }

    fn in_library(&self, folder: &Path) -> bool {
        self.vm.library.entries.iter().any(|e| e.folder == folder)
    }

    /// After every action and event: the output folder is checked again when it, the fighters or the seed changed
    /// (what was known is forgotten when the folder or the pair's folder name changed), and the "Opened" line is
    /// dropped once the draft or the view moved on. `by_person` is the generation before the person's action
    /// (`None` for an engine event): an action of theirs that changed the fight drops a waiting open.
    pub(super) fn after_queue_run(&mut self, by_person: Option<Gen>, fx: &mut Vec<Effect>) {
        if by_person.is_some_and(|before| before != self.generation) {
            self.run.pending_open = None;
        }
        if self.vm.roster.is_some() {
            self.check_folder(fx);
        }
        if let Some((_, draft, view)) = &self.run.opened
            && (draft != &self.vm.draft || view != &self.vm.view)
        {
            self.run.opened = None;
        }
    }

    /// Asks about the output folder and the pair's folder name, unless it was last asked for this folder, name and
    /// seed.
    fn check_folder(&mut self, fx: &mut Vec<Effect>) {
        self.count_rematches();
        let root = self.vm.settings.output_folder.clone();
        let name = if self.vm.roster.is_some() {
            self.vm.video_name()
        } else {
            String::new()
        };
        // Another rematch number alone (a video of the pair was just made) keeps what is known until the answer comes.
        let pair = |name: &str| {
            name.split_once(bf_export::REMATCH)
                .map_or(name, |(pair, _)| pair)
                .to_string()
        };
        let key = (root.clone(), name.clone(), self.vm.draft.seed);
        if self.run.checked.as_ref() == Some(&key) {
            return;
        }
        if self
            .run
            .checked
            .as_ref()
            .is_some_and(|(r, n, _)| r != &root || pair(n) != pair(&name))
        {
            self.vm.folder = FolderState::Unknown;
            self.run.folder_named = false;
        }
        self.run.checked = Some(key);
        fx.push(Effect::Send(Command::CheckFolder { root, name }));
    }

    /// Counts the times the draft's two fighters have met before in its game (`ViewModel::rematches`).
    fn count_rematches(&mut self) {
        let d = &self.vm.draft;
        let this = d.seed.map(|seed| (seed, None));
        self.vm.rematches = (self.vm.history).met_before(&d.fighters, d.game, this, &|row| self.still_to_post(row));
    }

    /// Records the folder the shown state is about, without asking (for `AppState::new` and `showing`).
    pub(super) fn folder_checked_as_shown(&mut self) {
        self.count_rematches();
        let name = if self.vm.roster.is_some() {
            self.vm.video_name()
        } else {
            String::new()
        };
        self.run.checked = Some((self.vm.settings.output_folder.clone(), name, self.vm.draft.seed));
    }

    /// The status line's rendering part: "Rendering {title}, about {n} s left", or "Rendering {title}" until a
    /// frame count can give a time (widget rule 9).
    pub(super) fn rendering_status(&self) -> Option<String> {
        let id = self.vm.queue.rendering()?;
        let title = &self.vm.queue.job(id)?.spec.title;
        if let Some((fid, done, total, seconds)) = self.run.frames
            && fid == id
            && done > 0
            && done <= total
            && seconds.is_finite()
            && seconds >= 0.0
        {
            // Finite and not negative here, so the cast is exact after rounding.
            let left = (f64::from(seconds) * f64::from(total - done) / f64::from(done)).round() as u64;
            return Some(format!("Rendering {title}, about {left} s left"));
        }
        Some(format!("Rendering {title}"))
    }

    /// "Opened {title}" while the opened fight's draft and view stand.
    pub(super) fn opened_status(&self) -> Option<String> {
        let (title, draft, view) = self.run.opened.as_ref()?;
        (draft == &self.vm.draft && view == &self.vm.view).then(|| format!("Opened {title}"))
    }
}

#[cfg(test)]
#[path = "queue_run_tests.rs"]
mod tests;

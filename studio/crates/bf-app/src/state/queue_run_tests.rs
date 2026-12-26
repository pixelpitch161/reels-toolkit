//! The queue, folder, library and settings tests: they drive `dispatch` and `apply` only.

use std::path::PathBuf;

use super::why_not_add;
use crate::model::desk::{Drawer, RecipeRow};
use crate::model::library::FolderState;
use crate::model::queue::{FailHint, JobSpec, JobState, JobUpdate, Queue};
use crate::model::{JobId, Notice, Settings, TakeId, View};
use crate::seam::{Command, Event, sample};
use crate::state::{Action, AppState, Effect, QueueAction};

fn root() -> PathBuf {
    PathBuf::from("Videos").join("BALLFIGHT")
}

fn settings() -> Settings {
    Settings {
        output_folder: root(),
        workers: 7,
        encode: crate::model::EncodeChoice::Best,
        search_stop: crate::model::SearchStop::Fits1000,
        frame_rate: crate::model::FrameRate::Fps30,
        rematch_text: true,
        intro: Default::default(),
        number_size: 100,
        bar: Default::default(),
    }
}

/// A new app that has its roster: FLUTE vs TROMBONE, taken as a pair the owner picked (it does not wait).
fn ready() -> AppState {
    let (mut s, _) = AppState::new(settings(), Queue::new(), Vec::new(), 8);
    s.apply(Event::Roster(sample::roster()));
    s.vm.waiting = false;
    s
}

/// The commands among `effects`, in order.
/// The fighters' description arrives for the current generation, with no problem: the balance starts (US3).
fn described(s: &mut AppState) -> Vec<Effect> {
    s.apply(Event::FightInfo {
        r#gen: s.generation(),
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: None,
        music: None,
    })
}

/// The fighters described and the balance's numbers in: the search runs.
fn searching(s: &mut AppState) {
    described(s);
    s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: s.vm.draft.handicap,
        stats: sample::stats(),
    });
}

fn sent(effects: &[Effect]) -> Vec<Command> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Send(c) => Some(c.clone()),
            _ => None,
        })
        .collect()
}

/// The queues among `effects` that are to be saved.
fn queue_saves(effects: &[Effect]) -> Vec<Queue> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::SaveQueue(q) => Some(q.clone()),
            _ => None,
        })
        .collect()
}

/// The settings among `effects` that are to be saved.
fn settings_saves(effects: &[Effect]) -> Vec<Settings> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::SaveSettings(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// The take number the last `LoadTake` among `effects` asked for.
fn take_of(effects: &[Effect]) -> TakeId {
    sent(effects)
        .iter()
        .rev()
        .find_map(|c| match c {
            Command::LoadTake { take, .. } => Some(*take),
            _ => None,
        })
        .expect("a LoadTake")
}

fn folder(name: &str, state: FolderState) -> Event {
    Event::Folder {
        root: root(),
        name: name.to_string(),
        state,
    }
}

fn picture(take: TakeId, seed: u64) -> Event {
    Event::TakePicture {
        take,
        story: sample::story(seed),
        frames: sample::frames([[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]]),
    }
}

/// The take's sound, with the sample music and its passing checks.
fn sound(take: TakeId) -> Event {
    Event::TakeSound {
        take,
        audio: crate::model::take::AudioTake {
            samples: std::sync::Arc::from(vec![[0.0f32; 2]; 4]),
            stems: Vec::new(),
        },
        music: sample::music(),
    }
}

fn missing_text() -> String {
    format!(
        "The output folder {} is missing. Create it, or choose another folder.",
        root().display()
    )
}

/// Walks a fresh app through the nine reasons, in the brief's order, calling `at` with the state and the reason
/// expected at each stage (every earlier cause absent), and last with `None` once nothing is in the way.
fn each_stage(mut at: impl FnMut(&mut AppState, Option<String>)) {
    // 1. A fight problem, while every later cause holds too.
    let mut s = ready();
    let generation = s.generation();
    s.apply(Event::FightInfo {
        r#gen: generation,
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: Some("These two cannot fight yet.".to_string()),
        music: None,
    });
    at(&mut s, Some("These two cannot fight yet.".to_string()));

    // 2. No seed.
    let mut s = ready();
    at(&mut s, Some("Pick a seed first.".to_string()));

    // 3. A take problem.
    let fx = s.dispatch(Action::SelectSeed(20418));
    s.apply(Event::TakeFailed {
        take: take_of(&fx),
        problem: "Seed 20418 could not be drawn.".to_string(),
    });
    at(&mut s, Some("Seed 20418 could not be drawn.".to_string()));

    // 4. The take's story not there yet.
    let fx = s.dispatch(Action::SelectSeed(20418));
    let take = take_of(&fx);
    at(&mut s, Some("Seed 20418 is still being drawn.".to_string()));

    // 5. The take's sound (and so its checks) not there yet.
    s.apply(picture(take, 20418));
    at(&mut s, Some("Seed 20418's sound is still being built.".to_string()));

    // 6. The folder not checked yet.
    s.apply(sound(take));
    at(&mut s, Some("Checking the output folder.".to_string()));

    // 6. Missing.
    s.apply(folder("flute_vs_trombone", FolderState::Missing));
    at(&mut s, Some(missing_text()));

    // 7. Not writable.
    s.apply(folder(
        "flute_vs_trombone",
        FolderState::NotWritable("Access is denied.".to_string()),
    ));
    at(
        &mut s,
        Some(format!(
            "The output folder {} cannot be written to. Choose another folder.",
            root().display()
        )),
    );

    // 8. ffmpeg not answered yet.
    s.apply(folder("flute_vs_trombone", FolderState::Ok { taken: false }));
    at(&mut s, Some("Looking for ffmpeg.".to_string()));

    // 9. ffmpeg not found.
    s.apply(Event::Tools {
        ffmpeg: Err("Not on PATH.".to_string()),
    });
    at(
        &mut s,
        Some(
            "ffmpeg was not found on this PC, so videos cannot be saved yet. Install ffmpeg, then start the app again."
                .to_string(),
        ),
    );

    // Nothing in the way.
    s.apply(Event::Tools {
        ffmpeg: Ok("ffmpeg 9.0.2".to_string()),
    });
    at(&mut s, None);
}

/// An app where nothing is in the way of adding: seed 20418 drawn, the folder fine, ffmpeg found.
fn all_well() -> AppState {
    let mut s = ready();
    let fx = s.dispatch(Action::SelectSeed(20418));
    s.apply(picture(take_of(&fx), 20418));
    s.apply(sound(take_of(&fx)));
    s.apply(folder("flute_vs_trombone", FolderState::Ok { taken: false }));
    s.apply(Event::Tools {
        ffmpeg: Ok("ffmpeg 9.0.2".to_string()),
    });
    assert_eq!(why_not_add(&s.vm), None);
    s
}

fn spec(title: &str) -> JobSpec {
    JobSpec {
        fighters: None,
        title: title.to_string(),
        colors: [[0x68, 0x5c, 0xec], [0x80, 0x80, 0x8c]],
        theme: "Big top".to_string(),
        seed: 9120,
        fight_toml: format!("# {title}\nseed = 9120\n"),
        out_root: root(),
        facts: None,
        show: None,
        hold: None,
    }
}

fn enqueued(title: &str) -> Event {
    Event::Enqueued { spec: spec(title) }
}

fn job(id: JobId, update: JobUpdate) -> Event {
    Event::Job { id, update }
}

fn done() -> JobUpdate {
    JobUpdate::Done {
        winner: None,
        finished_at: 0,
        folder: root().join("tuba_vs_bass_drum"),
        seconds: 48.0,
    }
}

fn failed() -> JobUpdate {
    JobUpdate::Failed {
        headline: "The video could not be made".to_string(),
        detail: "Nothing was saved.".to_string(),
        hint: FailHint::None,
    }
}

fn frames(done: u32, total: u32, seconds: f32) -> JobUpdate {
    JobUpdate::Frames { done, total, seconds }
}

fn is_run(c: &Command, want: JobId) -> bool {
    matches!(c, Command::RunJob { id, fight_toml, out_root, .. }
        if *id == want && fight_toml.contains("seed = 9120") && out_root == &root())
}

/// An app with two queued videos: job 1 rendering, job 2 waiting.
fn two_jobs() -> AppState {
    let mut s = ready();
    s.apply(enqueued("Tuba vs Bass drum"));
    s.apply(enqueued("Flute vs Trombone"));
    assert_eq!(s.vm.queue.rendering(), Some(1));
    s
}

fn state_of(s: &AppState, id: JobId) -> JobState {
    s.vm.queue.job(id).unwrap().state.clone()
}

fn library(s: &mut AppState) -> Vec<crate::model::library::LibraryEntry> {
    let entries: Vec<_> = sample::library().into_iter().map(|(e, _)| e).collect();
    s.apply(Event::Library {
        root: root(),
        entries: entries.clone(),
        problem: None,
    });
    entries
}

#[test]
fn why_not_add_has_nine_reasons_in_order() {
    let mut stages = 0;
    each_stage(|s, expected| {
        stages += 1;
        assert_eq!(why_not_add(&s.vm), expected, "stage {stages}");
    });
    assert_eq!(stages, 11);
}

#[test]
fn a_broken_own_ffmpeg_is_not_called_missing() {
    let mut s = all_well();
    let said = r"The app's own ffprobe is missing from C:\Programs\BALLFIGHT Studio\ffmpeg, so a finished video cannot be checked; install the app again.";
    s.apply(Event::Tools {
        ffmpeg: Err(said.to_string()),
    });
    assert_eq!(why_not_add(&s.vm), Some(said.to_string()));
    // any other reason keeps today's words
    s.apply(Event::Tools {
        ffmpeg: Err("ffmpeg was not found on this PC.".to_string()),
    });
    assert_eq!(
        why_not_add(&s.vm),
        Some(
            "ffmpeg was not found on this PC, so videos cannot be saved yet. Install ffmpeg, then start the app again."
                .to_string()
        )
    );
}

#[test]
fn adding_sends_exactly_when_nothing_is_in_the_way() {
    each_stage(|s, expected| {
        let before = s.vm.clone();
        let fx = s.dispatch(Action::AddToQueue);
        match expected {
            Some(reason) => {
                assert!(fx.is_empty(), "{reason}: {fx:?}");
                assert_eq!(s.vm, before, "{reason}");
            }
            None => {
                assert_eq!(fx.len(), 1, "{fx:?}");
                assert!(matches!(&sent(&fx)[..], [Command::Enqueue { draft, out_root, .. }]
                    if draft == &s.vm.draft && draft.seed == Some(20418) && out_root == &root()));
            }
        }
    });
}

#[test]
fn a_folder_answer_for_another_pair_is_ignored() {
    let mut s = ready();
    s.apply(folder("flute_vs_trombone", FolderState::Ok { taken: false }));
    assert_eq!(s.vm.folder, FolderState::Ok { taken: false });

    // A new pair: its folder is checked, and until the answer comes nothing is known about it.
    let fx = s.dispatch(Action::PickFighter {
        side: 1,
        name: "PIANO".to_string(),
    });
    assert!(sent(&fx).contains(&Command::CheckFolder {
        root: root(),
        name: "flute_vs_piano".to_string(),
    }));
    assert_eq!(s.vm.folder, FolderState::Unknown);

    // The answer about the pair before, or about another folder, changes nothing.
    assert!(
        s.apply(folder("flute_vs_trombone", FolderState::Ok { taken: true }))
            .is_empty()
    );
    assert_eq!(s.vm.folder, FolderState::Unknown);
    s.apply(Event::Folder {
        root: PathBuf::from("Elsewhere"),
        name: "flute_vs_piano".to_string(),
        state: FolderState::Missing,
    });
    assert_eq!(s.vm.folder, FolderState::Unknown);

    // The answer about this pair is taken.
    s.apply(folder("flute_vs_piano", FolderState::Ok { taken: true }));
    assert_eq!(s.vm.folder, FolderState::Ok { taken: true });

    // Swapping corners is another folder name; choosing a seed checks again and keeps what is known.
    let fx = s.dispatch(Action::SwapSides);
    assert!(sent(&fx).contains(&Command::CheckFolder {
        root: root(),
        name: "piano_vs_flute".to_string(),
    }));
    s.apply(folder("piano_vs_flute", FolderState::Ok { taken: false }));
    let fx = s.dispatch(Action::SelectSeed(7731));
    assert!(sent(&fx).contains(&Command::CheckFolder {
        root: root(),
        name: "piano_vs_flute".to_string(),
    }));
    assert_eq!(s.vm.folder, FolderState::Ok { taken: false });
    // An answer with no name (as at start, or after creating the folder) is about the folder itself.
    s.apply(folder("", FolderState::Missing));
    assert_eq!(s.vm.folder, FolderState::Missing);
}

#[test]
fn an_enqueued_job_starts_when_idle() {
    let mut s = all_well();
    let fx = s.apply(enqueued("Tuba vs Bass drum"));
    assert_eq!(fx.len(), 2, "{fx:?}");
    let saved = queue_saves(&fx);
    assert!(matches!(&fx[0], Effect::SaveQueue(_)));
    assert!(is_run(&sent(&fx)[0], 1));
    // The saved queue holds the job as rendering, so a restart knows it was interrupted.
    assert_eq!(saved[0], s.vm.queue);
    assert_eq!(s.vm.queue.rendering(), Some(1));
}

#[test]
fn a_second_job_waits() {
    let mut s = all_well();
    s.apply(enqueued("Tuba vs Bass drum"));
    let fx = s.apply(enqueued("Flute vs Trombone"));
    assert_eq!(fx.len(), 1, "{fx:?}");
    assert_eq!(queue_saves(&fx), vec![s.vm.queue.clone()]);
    assert_eq!(state_of(&s, 2), JobState::Waiting);
    assert_eq!(s.vm.queue.rendering(), Some(1));
}

/// (the end, whether the library is scanned again, the job's state as it ended)
type End = (JobUpdate, bool, fn(&JobState) -> bool);

#[test]
fn the_queue_goes_on_after_done_failed_and_cancelled() {
    let ends: [End; 3] = [
        (done(), true, |j| matches!(j, JobState::Done { .. })),
        (failed(), false, |j| matches!(j, JobState::Failed { .. })),
        (JobUpdate::Cancelled, false, |j| *j == JobState::Cancelled),
    ];
    for (end, scans, ended) in ends {
        let mut s = two_jobs();
        let fx = s.apply(job(1, end.clone()));
        assert_eq!(queue_saves(&fx).len(), 1, "{end:?}");
        let commands = sent(&fx);
        assert!(is_run(&commands[0], 2), "{end:?}: {commands:?}");
        let rest: Vec<Command> = scans
            .then(|| Command::ScanLibrary { root: root() })
            .into_iter()
            .collect();
        assert_eq!(commands[1..], rest, "{end:?}");
        assert!(ended(&state_of(&s, 1)), "{end:?}");
        assert_eq!(s.vm.queue.rendering(), Some(2), "{end:?}");
    }
}

#[test]
fn the_status_counts_down() {
    let mut s = ready();
    s.apply(enqueued("Tuba vs Bass drum"));
    assert_eq!(s.vm.status, "Rendering Tuba vs Bass drum");
    let fx = s.apply(job(1, frames(610, 1830, 10.0)));
    assert!(fx.is_empty(), "a frame count is not saved: {fx:?}");
    assert_eq!(s.vm.status, "Rendering Tuba vs Bass drum, about 20 s left");
    // Numbers that cannot give a time left (widget rule 9) give the plain line.
    for (d, t, secs) in [
        (0, 1830, 0.0),
        (0, 1830, 5.0),
        (610, 1830, f32::NAN),
        (610, 1830, f32::INFINITY),
        (610, 1830, -3.0),
        (1900, 1830, 10.0),
    ] {
        s.apply(job(1, frames(d, t, secs)));
        assert_eq!(s.vm.status, "Rendering Tuba vs Bass drum", "{d} {t} {secs}");
    }
    // The last frame: nothing left.
    s.apply(job(1, frames(1830, 1830, 60.0)));
    assert_eq!(s.vm.status, "Rendering Tuba vs Bass drum, about 0 s left");
    // When it is done the status goes back to the fight.
    s.apply(job(1, done()));
    assert_eq!(s.vm.status, "Flute vs Trombone, not balanced yet");
}

#[test]
fn the_rendering_line_outranks_the_search_but_not_a_problem() {
    let mut s = ready();
    searching(&mut s);
    assert_eq!(s.vm.status, "Searching on 7 cores");
    s.apply(enqueued("Tuba vs Bass drum"));
    assert_eq!(s.vm.status, "Rendering Tuba vs Bass drum");
    let generation = s.generation();
    s.apply(Event::FightInfo {
        r#gen: generation,
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: Some("These two cannot fight yet.".to_string()),
        music: None,
    });
    assert_eq!(s.vm.status, "These two cannot fight yet.");
}

#[test]
fn pausing_lets_the_current_job_finish_and_holds_the_next() {
    let mut s = two_jobs();
    let fx = s.dispatch(Action::Queue(QueueAction::Pause));
    assert!(s.vm.queue.paused);
    assert!(sent(&fx).is_empty(), "the job being rendered is not stopped: {fx:?}");
    assert_eq!(queue_saves(&fx), vec![s.vm.queue.clone()]);
    let fx = s.apply(job(1, done()));
    assert!(matches!(state_of(&s, 1), JobState::Done { .. }));
    assert_eq!(state_of(&s, 2), JobState::Waiting);
    assert_eq!(sent(&fx), vec![Command::ScanLibrary { root: root() }]);
    assert_eq!(queue_saves(&fx).len(), 1);
}

#[test]
fn resuming_starts_it() {
    let mut s = two_jobs();
    s.dispatch(Action::Queue(QueueAction::Pause));
    s.apply(job(1, done()));
    let fx = s.dispatch(Action::Queue(QueueAction::Resume));
    assert!(!s.vm.queue.paused);
    let commands = sent(&fx);
    assert_eq!(commands.len(), 1, "{commands:?}");
    assert!(is_run(&commands[0], 2));
    assert_eq!(queue_saves(&fx), vec![s.vm.queue.clone()]);
    assert_eq!(s.vm.queue.rendering(), Some(2));
}

#[test]
fn cancel_reaches_only_the_rendering_job() {
    let mut s = two_jobs();
    assert!(s.dispatch(Action::Queue(QueueAction::Cancel(2))).is_empty());
    assert!(s.dispatch(Action::Queue(QueueAction::Cancel(77))).is_empty());
    let fx = s.dispatch(Action::Queue(QueueAction::Cancel(1)));
    assert_eq!(sent(&fx), vec![Command::CancelJob { id: 1 }]);
    assert_eq!(fx.len(), 1);
    // The job ends when the engine says so.
    assert_eq!(s.vm.queue.rendering(), Some(1));
}

#[test]
fn a_restart_explains_itself() {
    // A job was rendering when the app closed, and another waits.
    let mut q = Queue::new();
    q.add(spec("Tuba vs Bass drum"));
    q.add(spec("Flute vs Trombone"));
    q.start(1);
    let earlier = Notice {
        text: "The queue file was from another version.".to_string(),
    };
    let (s, _) = AppState::new(settings(), q, vec![earlier.clone()], 8);
    assert_eq!(
        s.vm.notices,
        vec![
            earlier,
            Notice {
                text: "1 video was interrupted when the app closed. It is back in the queue. Resume the queue to \
                       render it."
                    .to_string(),
            },
        ]
    );
    assert!(s.vm.queue.paused);
    assert_eq!(s.vm.queue.rendering(), None);
    assert!(s.vm.queue.job(1).unwrap().interrupted);

    // Two were rendering (a hand-edited file).
    let mut q = Queue::new();
    q.add(spec("A"));
    q.add(spec("B"));
    for job in &mut q.jobs {
        job.state = JobState::Rendering { done: 10, total: 1830 };
    }
    let (s, _) = AppState::new(settings(), q, Vec::new(), 8);
    assert_eq!(
        s.vm.notices,
        vec![Notice {
            text: "2 videos were interrupted when the app closed. They are back in the queue. Resume the queue to \
                   render them."
                .to_string(),
        }]
    );

    // Jobs that only wait.
    let mut q = Queue::new();
    q.add(spec("A"));
    q.add(spec("B"));
    let (s, _) = AppState::new(settings(), q, Vec::new(), 8);
    assert_eq!(
        s.vm.notices,
        vec![Notice {
            text: "2 videos are waiting in the queue. Resume the queue to render them.".to_string(),
        }]
    );
    assert!(s.vm.queue.paused);
    let mut q = Queue::new();
    q.add(spec("A"));
    let (s, _) = AppState::new(settings(), q, Vec::new(), 8);
    assert_eq!(
        s.vm.notices,
        vec![Notice {
            text: "1 video is waiting in the queue. Resume the queue to render it.".to_string(),
        }]
    );

    // Nothing waiting: nothing to say.
    let (s, _) = AppState::new(settings(), Queue::new(), Vec::new(), 8);
    assert!(s.vm.notices.is_empty());
    assert!(!s.vm.queue.paused);
}

#[test]
fn a_missing_folder_blocks_adding_and_can_be_created() {
    let mut s = all_well();
    s.apply(folder("flute_vs_trombone", FolderState::Missing));
    assert_eq!(why_not_add(&s.vm), Some(missing_text()));
    assert!(s.dispatch(Action::AddToQueue).is_empty());
    let fx = s.dispatch(Action::CreateFolder);
    assert_eq!(sent(&fx), vec![Command::CreateFolder { root: root() }]);
    // The engine answers about the folder it made.
    s.apply(folder("", FolderState::Ok { taken: false }));
    assert_eq!(why_not_add(&s.vm), None);
    assert_eq!(sent(&s.dispatch(Action::AddToQueue)).len(), 1);
}

#[test]
fn a_picked_folder_is_saved_checked_and_scanned() {
    let mut s = all_well();
    let fx = s.dispatch(Action::ChangeFolder);
    assert_eq!(sent(&fx), vec![Command::PickFolder { start: root() }]);
    assert_eq!(fx.len(), 1);
    // The dialog was closed without a choice.
    assert!(s.apply(Event::FolderPicked { path: None }).is_empty());
    assert_eq!(s.vm.settings.output_folder, root());

    let picked = PathBuf::from("D:").join("Clips");
    let fx = s.apply(Event::FolderPicked {
        path: Some(picked.clone()),
    });
    assert_eq!(s.vm.settings.output_folder, picked);
    assert_eq!(settings_saves(&fx), vec![s.vm.settings.clone()]);
    assert_eq!(
        sent(&fx),
        vec![
            Command::CheckFolder {
                root: picked.clone(),
                name: "flute_vs_trombone".to_string(),
            },
            Command::ScanLibrary { root: picked.clone() },
        ]
    );
    assert_eq!(s.vm.folder, FolderState::Unknown);
    assert!(s.vm.library.scanning);
    // An answer about the old folder is late.
    s.apply(folder("flute_vs_trombone", FolderState::Ok { taken: false }));
    assert_eq!(s.vm.folder, FolderState::Unknown);
    // Videos are added to the new folder.
    let fx = {
        s.apply(Event::Folder {
            root: picked.clone(),
            name: "flute_vs_trombone".to_string(),
            state: FolderState::Ok { taken: false },
        });
        s.dispatch(Action::AddToQueue)
    };
    assert!(matches!(&sent(&fx)[..], [Command::Enqueue { out_root, .. }] if out_root == &picked));
}

#[test]
fn reopening_loads_the_fight() {
    let mut s = ready();
    s.dispatch(Action::Go(View::Episodes));
    let entries = library(&mut s);
    let fx = s.dispatch(Action::Reopen(entries[0].folder.clone()));
    assert_eq!(
        sent(&fx),
        vec![Command::OpenFight {
            path: entries[0].fight_path.clone().unwrap(),
        }]
    );

    let before = s.generation();
    let mut draft = s.vm.draft.clone();
    draft.seed = Some(20418);
    let fx = s.apply(Event::FightOpened {
        draft: Box::new(draft.clone()),
        title: "Flute vs Trombone, seed 20418".to_string(),
    });
    assert_eq!(s.generation(), before + 1);
    assert_eq!(s.vm.view, View::Desk, "Episodes' Reopen lands on the desk");
    assert_eq!(s.vm.draft.seed, Some(20418));
    assert_eq!(s.vm.status, "Opened Flute vs Trombone, seed 20418");
    let commands = sent(&fx);
    let describe = commands
        .iter()
        .filter(|c| matches!(c, Command::DescribeFight { r#gen, .. } if *r#gen == s.generation()))
        .count();
    let take = commands
        .iter()
        .filter(|c| matches!(c, Command::LoadTake { draft, .. } if draft.seed == Some(20418)))
        .count();
    assert_eq!((describe, take), (1, 1), "{commands:?}");

    // The take arriving keeps the line; the next thing the owner changes replaces it.
    s.apply(picture(take_of(&fx), 20418));
    assert_eq!(s.vm.status, "Opened Flute vs Trombone, seed 20418");
    s.dispatch(Action::Go(View::Settings));
    assert_eq!(s.vm.status, "Seed 20418 is ready");

    // A fight that opens without being asked for (or after the owner moved on) is late.
    let generation = s.generation();
    assert!(
        s.apply(Event::FightOpened {
            draft: Box::new(draft),
            title: "Flute vs Trombone, seed 20418".to_string(),
        })
        .is_empty()
    );
    assert_eq!(s.generation(), generation);
}

#[test]
fn an_opened_fight_is_late_once_the_owner_has_moved_on() {
    let mut s = ready();
    s.dispatch(Action::Go(View::Episodes));
    let entries = library(&mut s);
    s.dispatch(Action::Reopen(entries[1].folder.clone()));
    s.dispatch(Action::PickFighter {
        side: 1,
        name: "PIANO".to_string(),
    });
    let generation = s.generation();
    let mut draft = s.vm.draft.clone();
    draft.fighters = ["TUBA".to_string(), "BASS DRUM".to_string()];
    assert!(
        s.apply(Event::FightOpened {
            draft: Box::new(draft),
            title: "Tuba vs Bass drum, seed 9120".to_string(),
        })
        .is_empty()
    );
    assert_eq!(s.generation(), generation);
    assert_eq!(s.vm.draft.fighters[1], "PIANO");
}

#[test]
fn open_in_music_lands_on_the_music_row() {
    let mut s = two_jobs();
    s.apply(job(1, failed()));
    s.dispatch(Action::OpenDrawer(Drawer::Queue));
    let fx = s.dispatch(Action::Queue(QueueAction::OpenIn {
        id: 1,
        row: Some(RecipeRow::Music),
    }));
    assert_eq!(
        sent(&fx),
        vec![Command::OpenFightText {
            toml: spec("Tuba vs Bass drum").fight_toml,
        }]
    );
    let mut draft = s.vm.draft.clone();
    draft.seed = Some(9120);
    s.apply(Event::FightOpened {
        draft: Box::new(draft),
        title: "Tuba vs Bass drum, seed 9120".to_string(),
    });
    assert_eq!(s.vm.view, View::Desk);
    assert_eq!(s.vm.desk.open, Some(RecipeRow::Music));
    assert_eq!(s.vm.desk.drawer, None, "the Queue drawer closes so the fight shows");
    // The job rendering outranks the opened line.
    assert_eq!(s.vm.status, "Rendering Flute vs Trombone");
    // An unknown job opens nothing.
    assert!(
        s.dispatch(Action::Queue(QueueAction::OpenIn { id: 77, row: None }))
            .is_empty()
    );
}

#[test]
fn removing_moving_and_requeueing_are_saved() {
    let mut s = two_jobs();
    s.apply(enqueued("Oboe vs Harp"));
    // The rendering job cannot be removed; a waiting one can.
    assert!(s.dispatch(Action::Queue(QueueAction::Remove(1))).is_empty());
    s.dispatch(Action::Queue(QueueAction::Select(3)));
    assert_eq!(s.vm.selected_job, Some(3));
    let fx = s.dispatch(Action::Queue(QueueAction::Move { id: 3, to: 0 }));
    assert_eq!(queue_saves(&fx), vec![s.vm.queue.clone()]);
    assert_eq!(s.vm.queue.shown(), vec![1, 3, 2]);
    let fx = s.dispatch(Action::Queue(QueueAction::Remove(3)));
    assert_eq!(queue_saves(&fx), vec![s.vm.queue.clone()]);
    assert_eq!(s.vm.queue.job(3), None);
    assert_eq!(s.vm.selected_job, None);
    // Selecting a job the queue does not hold changes nothing.
    s.dispatch(Action::Queue(QueueAction::Select(77)));
    assert_eq!(s.vm.selected_job, None);

    // A failed job queued again starts when the queue is free.
    s.dispatch(Action::Queue(QueueAction::Pause));
    s.apply(job(1, failed()));
    let fx = s.dispatch(Action::Queue(QueueAction::Requeue(1)));
    assert_eq!(queue_saves(&fx), vec![s.vm.queue.clone()]);
    assert!(sent(&fx).is_empty(), "paused: {fx:?}");
    assert_eq!(s.vm.queue.shown()[..2], [2, 1]);
    assert!(s.dispatch(Action::Queue(QueueAction::Requeue(2))).is_empty());
}

#[test]
fn a_done_job_opens_its_folder() {
    let mut s = two_jobs();
    s.apply(job(1, done()));
    let fx = s.dispatch(Action::Queue(QueueAction::OpenFolder(1)));
    assert_eq!(
        sent(&fx),
        vec![Command::RevealFolder {
            path: root().join("tuba_vs_bass_drum"),
        }]
    );
    assert!(s.dispatch(Action::Queue(QueueAction::OpenFolder(77))).is_empty());
}

#[test]
fn a_late_job_update_changes_nothing() {
    let mut s = two_jobs();
    let before = s.vm.clone();
    assert!(s.apply(job(77, done())).is_empty());
    assert!(s.apply(job(2, done())).is_empty(), "job 2 is waiting");
    assert_eq!(s.vm, before);
    s.apply(job(1, JobUpdate::Cancelled));
    let before = s.vm.clone();
    assert!(s.apply(job(1, frames(12, 1830, 0.4))).is_empty());
    assert!(s.apply(job(1, done())).is_empty());
    assert_eq!(s.vm, before);
}

#[test]
fn the_library_is_scanned_and_late_answers_change_nothing() {
    let mut s = ready();
    let fx = s.dispatch(Action::Go(View::Episodes));
    assert_eq!(sent(&fx), vec![Command::ScanLibrary { root: root() }]);
    assert!(s.vm.library.scanning);
    let fx = s.dispatch(Action::RefreshLibrary);
    assert_eq!(sent(&fx), vec![Command::ScanLibrary { root: root() }]);

    // An answer about another folder is late.
    let entries: Vec<_> = sample::library().into_iter().map(|(e, _)| e).collect();
    s.apply(Event::Library {
        root: PathBuf::from("Elsewhere"),
        entries: entries.clone(),
        problem: None,
    });
    assert!(s.vm.library.entries.is_empty());
    assert!(s.vm.library.scanning);

    s.apply(Event::Library {
        root: root(),
        entries: entries.clone(),
        problem: Some("One folder could not be read.".to_string()),
    });
    assert_eq!(s.vm.library.entries, entries);
    assert_eq!(s.vm.library.problem.as_deref(), Some("One folder could not be read."));
    assert!(!s.vm.library.scanning);

    let (entry, cover) = sample::library().remove(0);
    s.apply(Event::LibraryCover {
        folder: entry.folder.clone(),
        cover: cover.clone(),
    });
    assert_eq!(s.vm.library.covers.get(&entry.folder), Some(&cover));
    // A cover for a folder that is not in the library is late.
    s.apply(Event::LibraryCover {
        folder: PathBuf::from("Elsewhere").join("flute_vs_trombone"),
        cover,
    });
    assert_eq!(s.vm.library.covers.len(), 1);

    s.dispatch(Action::SelectVideo(entry.folder.clone()));
    assert_eq!(s.vm.library.selected, Some(entry.folder.clone()));
    s.dispatch(Action::SelectVideo(PathBuf::from("Elsewhere")));
    assert_eq!(s.vm.library.selected, Some(entry.folder));
}

#[test]
fn library_paths_outside_the_entries_lead_nowhere() {
    let mut s = ready();
    let entries = library(&mut s);
    let outside = PathBuf::from("C:").join("Windows");
    assert!(s.dispatch(Action::Reopen(outside.clone())).is_empty());
    assert!(s.dispatch(Action::OpenVideoFolder(outside)).is_empty());
    // A video made by a newer version cannot be reopened, but its folder can be shown.
    let newer = entries.iter().find(|e| e.problem.is_some()).unwrap();
    assert!(s.dispatch(Action::Reopen(newer.folder.clone())).is_empty());
    let fx = s.dispatch(Action::OpenVideoFolder(newer.folder.clone()));
    assert_eq!(
        sent(&fx),
        vec![Command::RevealFolder {
            path: newer.folder.clone(),
        }]
    );
}

#[test]
fn workers_are_saved_and_sent() {
    let mut s = ready();
    for (asked, kept) in [(4, 4), (0, 1), (99, 8)] {
        let fx = s.dispatch(Action::SetWorkers(asked));
        assert_eq!(s.vm.settings.workers, kept);
        assert_eq!(settings_saves(&fx), vec![s.vm.settings.clone()]);
        assert_eq!(sent(&fx), vec![Command::SetWorkers(kept)]);
    }
}

#[test]
fn the_tools_answer_is_kept() {
    let mut s = ready();
    assert_eq!(s.vm.ffmpeg, None);
    s.apply(Event::Tools {
        ffmpeg: Ok("ffmpeg 9.0.2".to_string()),
    });
    assert_eq!(s.vm.ffmpeg, Some(Ok("ffmpeg 9.0.2".to_string())));
}

#[test]
fn a_problem_becomes_a_notice_and_can_be_dismissed() {
    let mut s = ready();
    s.apply(Event::Problem {
        text: "The fight file could not be read.".to_string(),
    });
    s.apply(Event::EnqueueFailed {
        problem: "The fight file could not be made.".to_string(),
        run: None,
        fighters: ["FLUTE".to_string(), "TROMBONE".to_string()],
        seed: Some(1),
    });
    let texts = |s: &AppState| s.vm.notices.iter().map(|n| n.text.clone()).collect::<Vec<_>>();
    assert_eq!(
        texts(&s),
        vec!["The fight file could not be read.", "The fight file could not be made."]
    );
    s.dispatch(Action::Dismiss(5));
    assert_eq!(s.vm.notices.len(), 2);
    s.dispatch(Action::Dismiss(0));
    assert_eq!(texts(&s), vec!["The fight file could not be made."]);
}

// Fix round 1 (ruling M2-R20): only the person can cancel an open.

fn opened(s: &AppState, fighters: [&str; 2], seed: u64) -> Event {
    let mut draft = s.vm.draft.clone();
    draft.fighters = fighters.map(str::to_string);
    draft.handicap = [1.0, 1.0];
    draft.seed = Some(seed);
    Event::FightOpened {
        draft: Box::new(draft),
        title: format!("{} vs {}, seed {seed}", fighters[0], fighters[1]),
    }
}

#[test]
fn a_background_result_does_not_cancel_an_open() {
    let mut s = ready();
    // A balance run is going when the owner reopens a video.
    described(&mut s);
    assert!(s.vm.balance.running.is_some());
    s.dispatch(Action::Go(View::Episodes));
    let entries = library(&mut s);
    s.dispatch(Action::Reopen(entries[1].folder.clone()));
    let generation = s.generation();
    s.apply(Event::Balanced {
        r#gen: generation,
        handicap: [1.3, 1.0],
        stats: sample::stats(),
    });
    assert_eq!(s.generation(), generation + 1, "the balance began a generation");
    let fx = s.apply(opened(&s, ["TUBA", "BASS DRUM"], 9120));
    assert_eq!(s.vm.draft.fighters, ["TUBA".to_string(), "BASS DRUM".to_string()]);
    assert_eq!(
        s.vm.draft.handicap,
        [1.0, 1.0],
        "the opened fight replaces what the balance left"
    );
    assert_eq!(s.vm.draft.seed, Some(9120));
    assert_eq!(s.vm.view, View::Desk);
    assert!(sent(&fx).iter().any(|c| matches!(c, Command::LoadTake { .. })));

    // A second roster arriving in between does not cancel one either.
    s.dispatch(Action::Go(View::Episodes));
    let entries = library(&mut s);
    s.dispatch(Action::Reopen(entries[0].folder.clone()));
    s.apply(Event::Roster(sample::roster()));
    s.apply(opened(&s, ["FLUTE", "TROMBONE"], 18433));
    assert_eq!(s.vm.draft.seed, Some(18433));
    assert_eq!(s.vm.status, "Opened FLUTE vs TROMBONE, seed 18433");
}

#[test]
fn two_opens_in_a_row_land_on_the_second_ones_row() {
    let mut s = two_jobs();
    s.apply(job(1, failed()));
    s.dispatch(Action::Queue(QueueAction::OpenIn {
        id: 1,
        row: Some(RecipeRow::Music),
    }));
    s.dispatch(Action::Queue(QueueAction::OpenIn { id: 1, row: None }));
    s.apply(opened(&s, ["TUBA", "BASS DRUM"], 9120));
    assert_eq!((s.vm.view, s.vm.desk.open), (View::Desk, None));
    // One open was waiting, so a second answer is late.
    let generation = s.generation();
    assert!(s.apply(opened(&s, ["TUBA", "BASS DRUM"], 9120)).is_empty());
    assert_eq!(s.generation(), generation);
}

#[test]
fn an_unrelated_problem_does_not_lose_an_open() {
    let mut s = ready();
    let entries = library(&mut s);
    s.dispatch(Action::Reopen(entries[1].folder.clone()));
    s.apply(Event::Problem {
        text: "The shortlist cache could not be read.".to_string(),
    });
    let generation = s.generation();
    s.apply(opened(&s, ["TUBA", "BASS DRUM"], 9120));
    assert_eq!(s.generation(), generation + 1);
    assert_eq!(s.vm.draft.fighters, ["TUBA".to_string(), "BASS DRUM".to_string()]);
    assert_eq!(s.vm.notices.len(), 1, "the problem is still told");
}

#[test]
fn an_open_into_music_starts_no_search() {
    let mut s = two_jobs();
    s.apply(job(1, failed()));
    s.dispatch(Action::Go(View::Desk));
    s.dispatch(Action::Queue(QueueAction::OpenIn {
        id: 1,
        row: Some(RecipeRow::Music),
    }));
    let fx = s.apply(opened(&s, ["TUBA", "BASS DRUM"], 9120));
    assert_eq!(s.vm.desk.open, Some(RecipeRow::Music));
    assert!(
        !sent(&fx).iter().any(|c| matches!(c, Command::StartSearch { .. })),
        "{fx:?}"
    );
}

#[test]
fn an_opened_fight_lands_on_its_row_and_starts_nothing_itself() {
    let starts = |fx: &[Effect], generation| {
        sent(fx)
            .iter()
            .filter(|c| matches!(c, Command::StartSearch { r#gen, .. } if *r#gen == generation))
            .count()
    };
    let mut s = two_jobs();
    s.apply(job(1, failed()));
    for row in [None, Some(RecipeRow::Music), Some(RecipeRow::Balance)] {
        s.dispatch(Action::Go(View::Episodes));
        s.dispatch(Action::Queue(QueueAction::OpenIn { id: 1, row }));
        let fx = s.apply(opened(&s, ["TUBA", "BASS DRUM"], 9120));
        assert_eq!((s.vm.view, s.vm.desk.open), (View::Desk, row));
        let work = |fx: &[Effect]| {
            let of = |is: fn(&Command) -> bool| sent(fx).iter().filter(|c| is(c)).count();
            (
                of(|c| matches!(c, Command::AutoBalance { .. })),
                of(|c| matches!(c, Command::Measure { .. })),
            )
        };
        // The row it lands on starts nothing; the fighters' description has it measured (US3), not balanced: its
        // even handicap is the opened fight's own.
        assert_eq!((starts(&fx, s.generation()), work(&fx)), (0, (0, 0)), "{row:?}: {fx:?}");
        let fx = described(&mut s);
        assert_eq!((starts(&fx, s.generation()), work(&fx)), (0, (0, 1)), "{row:?}: {fx:?}");
    }
}

#[test]
fn a_folder_answer_without_a_name_keeps_the_pairs_taken() {
    let mut s = ready();
    s.apply(folder("flute_vs_trombone", FolderState::Ok { taken: true }));
    s.apply(folder("", FolderState::Ok { taken: false }));
    assert_eq!(s.vm.folder, FolderState::Ok { taken: true });
    // A missing folder is still news.
    s.apply(folder("", FolderState::Missing));
    assert_eq!(s.vm.folder, FolderState::Missing);
    // Nothing known about a new pair: the folder's own answer is taken as it is.
    s.dispatch(Action::PickFighter {
        side: 1,
        name: "PIANO".to_string(),
    });
    s.apply(folder("", FolderState::Ok { taken: false }));
    assert_eq!(s.vm.folder, FolderState::Ok { taken: false });
}

/// The `speed` of each `RunJob` among `effects`.
fn speeds(effects: &[Effect]) -> Vec<crate::model::EncodeChoice> {
    sent(effects)
        .iter()
        .filter_map(|c| match c {
            Command::RunJob { speed, .. } => Some(*speed),
            _ => None,
        })
        .collect()
}

#[test]
fn a_job_starts_with_the_setting() {
    use crate::model::EncodeChoice::{Best, Faster};
    let mut s = ready();
    assert_eq!(s.vm.settings.encode, Best);
    let fx = s.dispatch(Action::SetEncode(Faster));
    assert_eq!(s.vm.settings.encode, Faster);
    assert_eq!(
        settings_saves(&fx),
        [Settings {
            encode: Faster,
            ..settings()
        }],
        "the choice is saved"
    );
    // Choosing what is chosen already saves nothing.
    assert!(settings_saves(&s.dispatch(Action::SetEncode(Faster))).is_empty());
    // The next job starts with it.
    let fx = s.apply(enqueued("Tuba vs Bass drum"));
    assert_eq!(speeds(&fx), [Faster]);
    // A change while it renders is for the next job only.
    let fx = s.dispatch(Action::SetEncode(Best));
    assert!(speeds(&fx).is_empty(), "the job rendering is left as it started");
    s.apply(enqueued("Flute vs Trombone"));
    let fx = s.apply(job(1, done()));
    assert_eq!(speeds(&fx), [Best]);
}

mod upkeep {
    use super::*;
    use crate::seam::upkeep::{SAMPLE_KEPT, SampleUpkeep, Upkeep, sample_removal_words};
    use crate::state::upkeep::{
        CLOSING, NOTHING_TO_REMOVE, REMOVE_RENDERING, RemovalView, WAIT_FOR_BUILD, why_not_go_back, why_not_remove,
        why_not_restart,
    };
    use crate::update::worker::Request;
    use crate::update::{RENDERING, UpdateState, UpdateView};

    fn view(state: UpdateState) -> UpdateView {
        UpdateView {
            state,
            previous: Some("0.0.9".to_string()),
            previous_button: Some("Go back to version 0.0.9".to_string()),
            reports: Some(PathBuf::from("logs")),
            guide: None,
            close: None,
            note: None,
        }
    }

    /// An app whose upkeep is a sample showing `state`.
    fn with(state: UpdateState) -> AppState {
        let mut s = ready();
        s.dispatch(Action::Go(View::Settings));
        s.set_upkeep(Box::new(SampleUpkeep::showing(view(state))));
        s
    }

    fn ready_to_restart() -> UpdateState {
        UpdateState::Ready {
            version: "0.2.0".to_string(),
        }
    }

    #[test]
    fn a_new_state_is_not_installed_and_never_asks_anything() {
        let mut s = ready();
        assert_eq!(s.vm.update.state, UpdateState::NotInstalled);
        assert_eq!(s.vm.app_line, crate::version::line());
        assert_eq!(why_not_remove(&s.vm), Some(NOTHING_TO_REMOVE));
        s.dispatch(Action::AskRemove);
        assert_eq!(s.vm.removal, RemovalView::Closed, "nothing to remove");
        s.dispatch(Action::Upkeep(Request::Remove));
        assert!(!s.upkeep_sent().contains(&Request::Remove));
    }

    #[test]
    fn requests_reach_the_upkeep() {
        let mut s = with(UpdateState::UpToDate);
        for r in [
            Request::Check,
            Request::Build,
            Request::StopBuild,
            Request::OpenGuide,
            Request::GoBack,
        ] {
            s.dispatch(Action::Upkeep(r));
        }
        assert_eq!(
            s.upkeep_sent(),
            [
                Request::Check,
                Request::Build,
                Request::StopBuild,
                Request::OpenGuide,
                Request::GoBack
            ]
        );
        let fx = s.dispatch(Action::OpenReports);
        assert_eq!(
            sent(&fx),
            [Command::RevealFolder {
                path: PathBuf::from("logs")
            }]
        );
    }

    #[test]
    fn restart_waits_for_a_render() {
        let mut s = with(ready_to_restart());
        s.apply(enqueued("Tuba vs Bass drum"));
        assert_eq!(why_not_restart(&s.vm), Some(RENDERING));
        assert_eq!(why_not_go_back(&s.vm), Some(RENDERING));
        assert_eq!(why_not_remove(&s.vm), Some(REMOVE_RENDERING));
        s.dispatch(Action::Upkeep(Request::Restart));
        s.dispatch(Action::Upkeep(Request::GoBack));
        assert!(s.upkeep_sent().is_empty(), "{:?}", s.upkeep_sent());
        // Once the video is done, they go.
        s.apply(job(1, done()));
        assert_eq!(why_not_restart(&s.vm), None);
        s.dispatch(Action::Upkeep(Request::Restart));
        assert_eq!(s.upkeep_sent(), [Request::Restart]);
    }

    #[test]
    fn going_back_and_removing_wait_for_a_build() {
        let mut s = with(UpdateState::Building {
            version: "0.2.0".to_string(),
            seconds: 4,
            doing: String::new(),
        });
        assert_eq!(why_not_go_back(&s.vm), Some(WAIT_FOR_BUILD));
        assert_eq!(why_not_remove(&s.vm), Some(WAIT_FOR_BUILD));
        s.dispatch(Action::Upkeep(Request::GoBack));
        s.dispatch(Action::AskRemove);
        assert_eq!(s.vm.removal, RemovalView::Closed);
        assert!(s.upkeep_sent().is_empty());
    }

    #[test]
    fn remove_asks_first() {
        let mut s = with(UpdateState::UpToDate);
        // Without the question shown, nothing is removed.
        s.dispatch(Action::Upkeep(Request::Remove));
        assert!(s.upkeep_sent().is_empty());
        s.dispatch(Action::AskRemove);
        assert_eq!(s.vm.removal, RemovalView::asking(sample_removal_words()));
        assert!(s.upkeep_sent().is_empty(), "asking sends nothing");
        s.dispatch(Action::KeepApp);
        assert_eq!(s.vm.removal, RemovalView::Closed);
        s.dispatch(Action::Upkeep(Request::Remove));
        assert!(s.upkeep_sent().is_empty(), "kept: nothing is removed");
        // Asked again, then confirmed: one removal, which the sample answers without doing it.
        s.dispatch(Action::AskRemove);
        s.dispatch(Action::Upkeep(Request::Remove));
        assert_eq!(s.upkeep_sent(), [Request::Remove]);
        assert_eq!(
            s.vm.removal,
            RemovalView::Asking {
                words: sample_removal_words(),
                problem: Some(SAMPLE_KEPT.to_string())
            },
            "the sample never leaves it on Removing"
        );
        // A video that starts while the question is shown holds the removal back.
        let mut s = with(UpdateState::UpToDate);
        s.dispatch(Action::AskRemove);
        s.apply(enqueued("Tuba vs Bass drum"));
        s.dispatch(Action::Upkeep(Request::Remove));
        assert!(s.upkeep_sent().is_empty());
    }

    /// An upkeep whose removal answers as the test says, counting its answers like the worker.
    #[derive(Debug)]
    struct Scripted {
        view: UpdateView,
        answered: u64,
        removal: Result<Vec<String>, String>,
        sent: Vec<Request>,
        hold: bool,
    }

    impl Scripted {
        fn new(removal: Result<Vec<String>, String>) -> Scripted {
            Scripted {
                view: view(UpdateState::UpToDate),
                answered: 0,
                removal,
                sent: Vec::new(),
                hold: false,
            }
        }

        /// Answers what was sent but not yet answered.
        fn answer(&mut self) {
            for r in self.sent.iter().skip(self.answered as usize) {
                self.view.note = None;
                if *r == Request::Remove {
                    match &self.removal {
                        Ok(words) => self.view.close = Some(words.clone()),
                        Err(text) => self.view.note = Some(text.clone()),
                    }
                }
            }
            self.answered = self.sent.len() as u64;
        }
    }

    impl Upkeep for Scripted {
        fn send(&mut self, r: Request) {
            // After a removal the real worker lets everything go; this one keeps only what it was sent.
            self.sent.push(r);
            if !self.hold {
                self.answer();
            }
        }
        fn view(&self) -> UpdateView {
            self.view.clone()
        }
        fn answered(&self) -> u64 {
            self.answered
        }
        fn set_rendering(&mut self, _on: bool) {}
        fn plan_removal(&mut self) {}
        fn removal(&self) -> Option<Result<Vec<String>, String>> {
            Some(Ok(vec!["Removing takes away the program.".to_string()]))
        }
        fn sent(&self) -> Vec<Request> {
            self.sent.clone()
        }
        // No request list: fetches are never answered.
        fn fetch_requests(&mut self) {}
        fn requests(&self, _after: u64) -> Option<(u64, Result<String, String>)> {
            None
        }
    }

    fn scripted(removal: Result<Vec<String>, String>) -> AppState {
        let mut s = ready();
        s.dispatch(Action::Go(View::Settings));
        s.set_upkeep(Box::new(Scripted::new(removal)));
        s
    }

    #[test]
    fn two_refusals_with_the_same_sentence_each_return_to_the_question() {
        let why = "A file is held open, so nothing was removed.";
        let mut s = scripted(Err(why.to_string()));
        s.dispatch(Action::AskRemove);
        for n in 1..=2 {
            s.dispatch(Action::Upkeep(Request::Remove));
            assert_eq!(
                s.vm.removal,
                RemovalView::Asking {
                    words: vec!["Removing takes away the program.".to_string()],
                    problem: Some(why.to_string())
                },
                "refusal {n}"
            );
        }
        assert_eq!(s.upkeep_sent(), [Request::Remove, Request::Remove]);
    }

    #[test]
    fn a_removal_waits_for_its_own_answer() {
        let mut s = scripted(Err("Not now.".to_string()));
        s.dispatch(Action::AskRemove);
        // An earlier answer with a note is still on the view: the removal waits for its own.
        let mut held = Scripted::new(Err("Not now.".to_string()));
        held.hold = true;
        held.view.note = Some("Not now.".to_string());
        s.set_upkeep(Box::new(held));
        s.dispatch(Action::Upkeep(Request::Remove));
        assert!(
            matches!(s.vm.removal, RemovalView::Removing { .. }),
            "{:?}",
            s.vm.removal
        );
        s.poll_upkeep();
        assert!(
            matches!(s.vm.removal, RemovalView::Removing { .. }),
            "still its own answer to wait for"
        );
    }

    #[test]
    fn after_a_removal_nothing_else_is_sent() {
        let words = vec!["BALLFIGHT Studio was removed from here.".to_string()];
        let mut s = scripted(Ok(words.clone()));
        s.dispatch(Action::AskRemove);
        s.dispatch(Action::Upkeep(Request::Remove));
        assert_eq!(s.vm.update.close, Some(words));
        assert_eq!(why_not_remove(&s.vm), Some(CLOSING));
        assert_eq!(why_not_restart(&s.vm), Some(CLOSING));
        for r in [
            Request::Check,
            Request::Build,
            Request::Restart,
            Request::GoBack,
            Request::OpenGuide,
            Request::Remove,
        ] {
            s.dispatch(Action::Upkeep(r));
        }
        s.dispatch(Action::AskRemove);
        assert_eq!(s.upkeep_sent(), [Request::Remove], "nothing after the removal");
    }

    #[test]
    fn leaving_settings_closes_the_question() {
        let mut s = with(UpdateState::UpToDate);
        s.dispatch(Action::AskRemove);
        assert!(matches!(s.vm.removal, RemovalView::Asking { .. }));
        s.dispatch(Action::Go(View::Episodes));
        assert_eq!(s.vm.removal, RemovalView::Closed);
        s.dispatch(Action::Go(View::Settings));
        assert_eq!(s.vm.removal, RemovalView::Closed, "asked afresh with the button");
        s.dispatch(Action::AskRemove);
        assert!(matches!(s.vm.removal, RemovalView::Asking { .. }));
    }

    #[test]
    fn closing_words_open_settings() {
        let mut s = with(UpdateState::UpToDate);
        s.dispatch(Action::Go(View::Desk));
        let mut v = view(UpdateState::UpToDate);
        v.close = Some(vec!["BALLFIGHT Studio was removed from here.".to_string()]);
        s.set_upkeep(Box::new(SampleUpkeep::showing(v)));
        assert_eq!(s.vm.view, View::Settings);
    }
}

/// The history saves among `effects`.
fn history_saves(effects: &[Effect]) -> Vec<crate::model::history::History> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::SaveHistory(h) => Some(h.clone()),
            _ => None,
        })
        .collect()
}

/// An app rendering Flute vs Trombone, seed 9120, whose job knows its fighters.
fn rendering_with_fighters() -> AppState {
    let mut s = ready();
    let mut spec = spec("Flute vs Trombone");
    spec.fighters = Some(["FLUTE".to_string(), "TROMBONE".to_string()]);
    s.apply(Event::Enqueued { spec });
    assert_eq!(s.vm.queue.rendering(), Some(1));
    s
}

fn done_at(winner: Option<usize>, finished_at: u64) -> JobUpdate {
    JobUpdate::Done {
        folder: root().join("flute_vs_trombone"),
        seconds: 48.0,
        winner,
        finished_at,
    }
}

#[test]
fn a_finished_render_adds_the_fight_to_the_history() {
    let mut s = rendering_with_fighters();
    let fx = s.apply(job(1, done_at(Some(0), 1_763_208_000)));
    let rows = &s.vm.history.fights;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].fighters, ["FLUTE".to_string(), "TROMBONE".to_string()]);
    assert_eq!(rows[0].seed, Some(9120));
    assert_eq!(rows[0].winner.as_deref(), Some("FLUTE"));
    assert_eq!(rows[0].made, 1_763_208_000);
    assert!(!rows[0].uploaded);
    assert_eq!(history_saves(&fx), vec![s.vm.history.clone()]);
}

/// Task 23c: a Free For All's winner is recorded by name whatever side it won on (side 2 on, beyond the two names a
/// job keeps), with the match in the row's details; a squad's winner is its instrument.
#[test]
fn a_free_for_all_won_on_side_two_or_more_records_its_winner() {
    const FREE_FOR_ALL: &str = include_str!("../../../../fights/dive/free_for_all.toml");
    let mut s = ready();
    let mut spec = spec("Flute vs Trumpet");
    spec.fighters = Some(["FLUTE".to_string(), "TRUMPET".to_string()]);
    spec.seed = 526;
    spec.fight_toml = FREE_FOR_ALL.to_string();
    s.apply(Event::Enqueued { spec });
    s.apply(job(1, done_at(Some(3), 100)));
    let row = &s.vm.history.fights[0];
    assert_eq!(row.winner.as_deref(), Some("TUBA"), "the fourth side's fighter");
    let dive = row.details.as_ref().and_then(|d| d.dive.clone()).expect("the match");
    let free_for_all = crate::model::draft::Kind::FreeForAll;
    assert_eq!(
        (dive.kind, dive.words()),
        (free_for_all, "Free For All of 4".to_string())
    );
    // the side it won on, mapped through the fight file's sides
    let ff = bf_core::fightfile::FightFile::parse(FREE_FOR_ALL).unwrap();
    let pair = ["FLUTE".to_string(), "TRUMPET".to_string()];
    let name = |side| crate::model::history::winner_name(Some(&ff), &pair, side);
    assert_eq!(
        [name(0), name(2), name(4)],
        [Some("FLUTE".to_string()), Some("VIOLIN".to_string()), None]
    );
    const SQUADS: &str = include_str!("../../../../fights/dive/flutes_vs_euphoniums.toml");
    let ff = bf_core::fightfile::FightFile::parse(SQUADS).unwrap();
    let pair = ["FLUTE".to_string(), "EUPHONIUM".to_string()];
    assert_eq!(
        crate::model::history::winner_name(Some(&ff), &pair, 1),
        Some("EUPHONIUM".to_string())
    );
}

/// Everybody in a Stage Dive has a record on its card, and gets a win or a loss from it: its own job's fight file has
/// one for each of them, side after side, and a row made before the history kept their names learns them from the fight
/// file beside its video.
#[test]
fn a_stage_dives_card_counts_everybody() {
    use bf_core::fightfile::{FightFile, Opening};
    let mut s = ready();
    let mut ff = FightFile::parse(include_str!("../../../../fights/dive/free_for_all.toml")).unwrap();
    ff.picture.opening = Some(Opening::default());
    let everyone = ff.dive.sides.concat();
    assert_eq!(everyone, ["FLUTE", "TRUMPET", "VIOLIN", "TUBA"]);
    let queued = |seed: u64| JobSpec {
        fighters: Some(["FLUTE".to_string(), "TRUMPET".to_string()]),
        fight_toml: ff.to_toml(),
        seed,
        facts: Some(crate::model::history::VideoFacts::default()),
        ..spec("Flute vs Trumpet")
    };
    let records = |s: &AppState, seed: u64| {
        let made = FightFile::parse(&s.job_fight_toml(&queued(seed))).expect("the job's fight file");
        made.picture.opening.expect("the opening").records
    };
    assert_eq!(records(&s, 526), Some(vec![[0, 0]; 4]), "everybody is new");
    // the Tuba, on the fourth side, wins the first
    s.apply(Event::Enqueued { spec: queued(526) });
    s.apply(job(1, done_at(Some(3), 100)));
    let after = Some(vec![[0, 1], [0, 1], [0, 1], [1, 0]]);
    assert_eq!(records(&s, 527), after);
    assert_eq!(records(&s, 526), Some(vec![[0, 0]; 4]), "not on its own card");
    // as a history from before has it: nobody knows the Violin was in it
    let row = &mut s.vm.history.fights[0];
    row.uploaded = true;
    let details = row.details.clone().expect("the details");
    row.details.as_mut().unwrap().dive.as_mut().unwrap().sides.clear();
    let folder = row.video.as_ref().and_then(|v| v.folder.clone()).expect("its folder");
    assert_eq!(records(&s, 527), Some(vec![[0, 1], [0, 1], [0, 0], [1, 0]]));
    let mut entry = crate::seam::sample::library().remove(0).0;
    entry.folder = folder;
    entry.fight = Some(crate::model::library::FolderFight {
        fighters: ["FLUTE".to_string(), "TRUMPET".to_string()],
        details,
        page: None,
        venue: "original".to_string(),
        mood: None,
    });
    let scanned = |entry| Event::Library {
        root: root(),
        entries: vec![entry],
        problem: None,
    };
    let saved = |fx: &[Effect]| fx.iter().any(|e| matches!(e, Effect::SaveHistory(_)));
    assert!(saved(&s.apply(scanned(entry.clone()))));
    assert_eq!(records(&s, 527), after);
    assert!(!saved(&s.apply(scanned(entry))), "nothing more to learn");
}

#[test]
fn rendering_the_same_fight_again_keeps_one_row() {
    let mut s = rendering_with_fighters();
    s.apply(job(1, done_at(Some(0), 100)));
    s.vm.history.set_uploaded(0, true);
    let mut spec = spec("Flute vs Trombone");
    spec.fighters = Some(["FLUTE".to_string(), "TROMBONE".to_string()]);
    s.apply(Event::Enqueued { spec });
    s.apply(job(2, done_at(Some(1), 200)));
    let rows = &s.vm.history.fights;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].made, 200);
    assert_eq!(rows[0].winner.as_deref(), Some("TROMBONE"));
    assert!(rows[0].uploaded);
}

#[test]
fn a_finished_job_records_its_video() {
    use crate::model::history::{RequestLink, VideoFacts};
    // Queued: the draft's arena, the take's story and the started request (a sample handle) go with the job.
    let mut s = all_well();
    s.vm.draft.venue = "main_event".to_string();
    s.vm.draft.venue_mood = "red_hot".to_string();
    s.vm.draft.request.by = "@sample_viewer, @sample_two".to_string();
    s.vm.draft.request.comment = "sample: who wins?".to_string();
    s.vm.draft.request.count = Some(5);
    s.vm.draft.request.fight = Some("Flute vs Trombone".to_string());
    let story = s.vm.take.story.clone().expect("the take's story");
    let fx = s.dispatch(Action::AddToQueue);
    let Some(Command::Enqueue { facts: Some(facts), .. }) = sent(&fx).into_iter().next() else {
        panic!("{fx:?}")
    };
    let want = VideoFacts {
        game: bf_core::fightfile::Game::Boxing,
        page: None,
        venue: "main_event".to_string(),
        mood: Some("red_hot".to_string()),
        folder: None,
        winner_hp: Some(story.winner_hp),
        t_ko: story.t_ko,
        lead_changes: Some(story.lead_changes),
        tags: crate::model::story::tags(&story)
            .iter()
            .map(|t| t.words().to_string())
            .collect(),
        request: Some(RequestLink {
            fight: "Flute vs Trombone".to_string(),
            handles: vec!["@sample_viewer".to_string(), "@sample_two".to_string()],
            people: 5,
            comment: "sample: who wins?".to_string(),
        }),
        run: None,
        post_day: None,
    };
    assert_eq!(*facts, want);
    // Done: the row keeps them, with the video's folder.
    let mut s = ready();
    let mut spec = spec("Flute vs Trombone");
    spec.fighters = Some(["FLUTE".to_string(), "TROMBONE".to_string()]);
    spec.facts = Some(want.clone());
    s.apply(Event::Enqueued { spec });
    let fx = s.apply(job(1, done_at(Some(0), 100)));
    let row = &s.vm.history.fights[0];
    assert_eq!(
        row.video,
        Some(VideoFacts {
            folder: Some(root().join("flute_vs_trombone")),
            ..want
        })
    );
    assert_eq!(history_saves(&fx), vec![s.vm.history.clone()]);
    // An arena with no moods keeps none, and a request typed by hand (no request row) links none.
    let mut s = all_well();
    s.vm.draft.venue = "ice_rink".to_string();
    s.vm.draft.request.by = "@sample_viewer".to_string();
    let fx = s.dispatch(Action::AddToQueue);
    let Some(Command::Enqueue { facts: Some(facts), .. }) = sent(&fx).into_iter().next() else {
        panic!("{fx:?}")
    };
    assert_eq!((facts.mood, facts.request), (None, None));
}

#[test]
fn rendering_a_request_again_from_a_file_keeps_its_link() {
    use crate::model::history::{RequestLink, VideoFacts};
    use crate::model::requests::{RequestState, parse_requests, state_of};
    let (rows, _) = parse_requests(
        r#"{"requests":[{"fight":"Flute vs Trombone","people":2}]}"#,
        &sample::roster(),
    )
    .unwrap();
    let request = &rows[0];
    let facts = VideoFacts {
        game: bf_core::fightfile::Game::Boxing,
        page: None,
        venue: "original".to_string(),
        mood: None,
        folder: None,
        winner_hp: None,
        t_ko: None,
        lead_changes: None,
        tags: Vec::new(),
        request: Some(RequestLink {
            fight: "Flute vs Trombone".to_string(),
            handles: vec!["@sample_viewer".to_string()],
            people: 2,
            comment: "sample: who wins?".to_string(),
        }),
        run: None,
        post_day: None,
    };
    let render = |s: &mut AppState, id: JobId, facts: VideoFacts, at: u64| {
        let mut spec = spec("Flute vs Trombone");
        spec.fighters = Some(["FLUTE".to_string(), "TROMBONE".to_string()]);
        spec.facts = Some(facts);
        s.apply(Event::Enqueued { spec });
        s.apply(job(id, done_at(Some(0), at)));
    };
    // Made for the request and ticked Uploaded: Done.
    let mut s = ready();
    render(&mut s, 1, facts.clone(), 100);
    s.vm.history.set_uploaded(0, true);
    assert_eq!(state_of(request, &s.vm.history), RequestState::Done { fight_id: 0 });
    // Opened from its file (which names no request row) and rendered again: the same row, still the request's.
    render(
        &mut s,
        2,
        VideoFacts {
            request: None,
            ..facts.clone()
        },
        200,
    );
    let rows = &s.vm.history.fights;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].uploaded);
    assert_eq!(rows[0].video.as_ref().and_then(|v| v.request.clone()), facts.request);
    assert_eq!(state_of(request, &s.vm.history), RequestState::Done { fight_id: 0 });
}

#[test]
fn a_failed_or_cancelled_render_records_nothing() {
    for end in [failed(), JobUpdate::Cancelled] {
        let mut s = rendering_with_fighters();
        let fx = s.apply(job(1, end));
        assert!(s.vm.history.fights.is_empty());
        assert!(history_saves(&fx).is_empty());
    }
}

#[test]
fn a_job_without_fighters_records_nothing() {
    let mut s = two_jobs();
    let fx = s.apply(job(1, done_at(Some(0), 100)));
    assert!(s.vm.history.fights.is_empty());
    assert!(history_saves(&fx).is_empty());
}

#[test]
fn the_search_stop_is_saved_and_told_to_the_engine() {
    use crate::model::SearchStop::{Fits1000, Never};
    let mut s = ready();
    assert_eq!(s.vm.settings.search_stop, Fits1000);
    let fx = s.dispatch(Action::SetSearchStop(Never));
    assert_eq!(s.vm.settings.search_stop, Never);
    assert_eq!(
        settings_saves(&fx),
        [Settings {
            search_stop: Never,
            frame_rate: crate::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            ..settings()
        }],
        "the choice is saved"
    );
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Send(Command::SetSearchStop(None)))),
        "the engine is told: no limit"
    );
    // Choosing what is chosen already saves nothing.
    assert!(settings_saves(&s.dispatch(Action::SetSearchStop(Never))).is_empty());
}

#[test]
fn a_starting_video_takes_its_opening_from_the_settings_and_the_history() {
    use bf_core::fightfile::FightFile;
    let mut s = ready();
    let mut draft = s.vm.draft.clone();
    draft.seed = Some(9120);
    let ff = crate::engine::convert::fight_file(&draft).expect("a fight file");
    let fighters = draft.fighters.clone();
    let job = JobSpec {
        fighters: Some(fighters.clone()),
        fight_toml: ff.to_toml(),
        ..spec("Flute vs Trombone")
    };
    // two uploaded fights of the flute, one of them this same fight
    let a =
        s.vm.history
            .record(fighters.clone(), 9120, Some(fighters[0].clone()), 1);
    let other = [fighters[0].clone(), "TUBA".to_string()];
    let b = s.vm.history.record(other, 4, Some("TUBA".to_string()), 1);
    s.vm.history.set_uploaded(a, true);
    s.vm.history.set_uploaded(b, true);
    let made = FightFile::parse(&s.job_fight_toml(&job)).expect("the job's fight file");
    let o = made.picture.opening.expect("the opening");
    assert!(o.together && o.question);
    assert!(o.teams.is_some());
    assert_eq!(
        o.records,
        Some(vec![[0, 1], [0, 0]]),
        "this fight is not on its own card"
    );
    assert_eq!(made.picture.middle, None, "its own row is no rematch");
    // the switches as they stand when it starts
    s.vm.settings.intro = crate::model::IntroCard {
        together: false,
        question: false,
        records: false,
    };
    let made = FightFile::parse(&s.job_fight_toml(&job)).expect("the job's fight file");
    let o = made.picture.opening.expect("the opening");
    assert_eq!((o.together, o.question, o.records), (false, false, None));
    // a fight without an opening starts exactly as it was queued
    let mut old = ff.clone();
    old.picture.opening = None;
    let old = JobSpec {
        fight_toml: old.to_toml(),
        ..job
    };
    assert_eq!(s.job_fight_toml(&old), old.fight_toml);
}

#[test]
fn the_damage_number_size_is_saved_and_rides_on_the_next_video() {
    use bf_core::fightfile::FightFile;
    let mut s = ready();
    // a size off the step or out of the range is kept on it
    let fx = s.dispatch(Action::SetNumberSize(72));
    assert_eq!(settings_saves(&fx).last().map(|x| x.number_size), Some(70));
    assert_eq!(s.vm.settings.number_size, 70);
    let fx = s.dispatch(Action::SetNumberSize(400));
    assert_eq!(s.vm.settings.number_size, 150);
    assert_eq!(settings_saves(&fx).len(), 1);
    // the same size again saves nothing
    assert!(settings_saves(&s.dispatch(Action::SetNumberSize(150))).is_empty());
    s.dispatch(Action::SetNumberSize(75));
    let mut draft = s.vm.draft.clone();
    draft.seed = Some(9120);
    let ff = crate::engine::convert::fight_file(&draft).expect("a fight file");
    let job = JobSpec {
        fighters: Some(draft.fighters.clone()),
        fight_toml: ff.to_toml(),
        ..spec("Flute vs Trombone")
    };
    let made = FightFile::parse(&s.job_fight_toml(&job)).expect("the job's fight file");
    assert_eq!(made.picture.number_size, 0.75);
    // back at 100% the file says nothing of it
    s.dispatch(Action::SetNumberSize(100));
    assert!(!s.job_fight_toml(&job).contains("number_size"));
    // a fight not made in the app starts exactly as it was queued
    let opened = JobSpec { fighters: None, ..job };
    s.dispatch(Action::SetNumberSize(50));
    assert_eq!(s.job_fight_toml(&opened), opened.fight_toml);
}

// Review Focus 2: a video queued from the desk renders at once, before the run's videos held for tonight.
#[test]
fn a_desk_video_renders_before_held_run_videos() {
    use crate::model::queue::Hold;
    const NOW: u64 = 1_765_800_000;
    let mut s = all_well();
    s.set_clock(crate::state::requests::Clock::new(|| NOW));
    s.set_idle(crate::state::timing::Idle::fixed(Some(0)));
    let tonight = JobSpec {
        hold: Some(Hold::At(NOW + 3_600)),
        ..spec("Oboe vs Harp")
    };
    let fx = s.apply(Event::Enqueued { spec: tonight });
    assert!(!sent(&fx).iter().any(|c| matches!(c, Command::RunJob { .. })), "{fx:?}");
    assert_eq!(state_of(&s, 1), JobState::Waiting);
    // The desk's Add to queue: no hold, so it starts at once, though it is behind the held one in line.
    let fx = s.dispatch(Action::AddToQueue);
    let Some(Command::Enqueue { hold: None, .. }) = sent(&fx).into_iter().next() else {
        panic!("{fx:?}")
    };
    let fx = s.apply(enqueued("Flute vs Trombone"));
    assert!(sent(&fx).iter().any(|c| is_run(c, 2)), "{fx:?}");
    assert_eq!(state_of(&s, 1), JobState::Waiting);
    // Done: the held video still waits for its time.
    let fx = s.apply(job(2, done()));
    assert!(!sent(&fx).iter().any(|c| matches!(c, Command::RunJob { .. })), "{fx:?}");
    assert_eq!(state_of(&s, 1), JobState::Waiting);
}

/// A batch (the owner, Dec 18, 2026): a video's result counts on the cards of the videos rendered after it,
/// before it is ticked uploaded, while it is still to post; one deleted from the output folder no longer does.
#[test]
fn a_batchs_later_videos_count_the_earlier_ones_on_their_cards() {
    use bf_core::fightfile::FightFile;
    let mut s = ready();
    let mut draft = s.vm.draft.clone();
    let fighters = draft.fighters.clone();
    let mut queued = |seed: u64| {
        draft.seed = Some(seed);
        let ff = crate::engine::convert::fight_file(&draft).expect("a fight file");
        JobSpec {
            fighters: Some(fighters.clone()),
            fight_toml: ff.to_toml(),
            seed,
            facts: Some(crate::model::history::VideoFacts::default()),
            ..spec("Flute vs Trombone")
        }
    };
    let (first, second) = (queued(9120), queued(77));
    s.apply(Event::Enqueued { spec: first });
    s.apply(Event::Enqueued { spec: second.clone() });
    // the first is won by the left fighter; the second starts at once, its card counting the first
    let fx = s.apply(job(1, done_at(Some(0), 100)));
    let Some(Command::RunJob {
        fight_toml, rematches, ..
    }) = sent(&fx).into_iter().find(|c| matches!(c, Command::RunJob { .. }))
    else {
        panic!("the second job starts: {fx:?}")
    };
    assert_eq!(rematches, 1, "its folder is named rematch 1");
    assert_eq!(s.vm.video_name(), "flute_vs_trombone_rematch_1", "and so the desk says");
    let made = FightFile::parse(&fight_toml).expect("the second job's fight file");
    let o = made.picture.opening.expect("the opening");
    assert_eq!(
        o.records,
        Some(vec![[1, 0], [0, 1]]),
        "the first video's result is on the card"
    );
    assert!(made.picture.middle.is_some(), "and the second is a rematch of it");
    // the output folder scanned without the first video (deleted): it no longer counts
    s.apply(Event::Library {
        root: root(),
        entries: Vec::new(),
        problem: None,
    });
    let made = FightFile::parse(&s.job_fight_toml(&second)).expect("the second job's fight file");
    assert_eq!(
        made.picture.opening.expect("the opening").records,
        Some(vec![[0, 0], [0, 0]])
    );
}

/// The owner, Dec 26, 2026: a repeated battle's folder has a name of its own, by its game and its rematch number.
#[test]
fn a_videos_name_says_its_game_and_its_rematch_number() {
    use bf_core::fightfile::Game;
    let mut s = ready();
    assert_eq!(s.vm.video_name(), "flute_vs_trombone");
    s.vm.draft.game = Game::BarFight;
    assert_eq!(s.vm.video_name(), "flute_vs_trombone_bar_fight");
    s.vm.draft.game = Game::StageDive;
    assert_eq!(s.vm.video_name(), "flute_vs_trombone_stage_dive");
    // two uploaded fights, the sides swapped in one, and one that was neither uploaded nor kept
    s.vm.draft.game = Game::Boxing;
    let [a, b] = s.vm.draft.fighters.clone();
    for (fighters, seed, uploaded) in [
        ([a.clone(), b.clone()], 100_001, true),
        ([b.clone(), a.clone()], 100_002, true),
        ([a, b], 100_003, false),
    ] {
        let id = s.vm.history.record(fighters, seed, None, 1);
        s.vm.history.set_uploaded(id, uploaded);
    }
    let fx = s.dispatch(Action::SelectSeed(7731));
    assert_eq!(s.vm.video_name(), "flute_vs_trombone_rematch_2");
    assert!(sent(&fx).contains(&Command::CheckFolder {
        root: root(),
        name: "flute_vs_trombone_rematch_2".to_string(),
    }));
    // the first of them made again is no rematch of itself
    s.dispatch(Action::SelectSeed(100_001));
    assert_eq!(s.vm.video_name(), "flute_vs_trombone_rematch_1");
    // each game counts its own
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(s.vm.video_name(), "flute_vs_trombone_bar_fight");
}

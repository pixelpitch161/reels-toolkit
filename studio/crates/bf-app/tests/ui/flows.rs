//! Whole flows through the real app on the desk, driven by clicks: on the sample engine
//! (`fake::spawn(.., Pace::Instant)`), storage under a temp folder and no sound device, or on a seam the test answers
//! by hand.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bf_app::app::{BfApp, Boot};
use bf_app::fixtures::render;
use bf_app::model::desk::{Drawer, RecipeRow};
use bf_app::model::queue::{JobState, Queue};
use bf_app::model::requests::{RequestState, state_of};
use bf_app::model::shortlist::{SearchState, Shortlist};
use bf_app::model::{Notice, Settings, View};
use bf_app::preview::audio::NoAudio;
use bf_app::seam::fake::{self, Pace};
use bf_app::seam::{Command, EngineHandle, EngineSide, Event, channel, sample};
use bf_app::store::history::load_history;
use bf_app::store::queue_file::load_queue;
use bf_app::store::settings::{load_settings, save_settings};
use bf_app::store::{Paths, Writer};
use egui::Rect;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{REF, app_harness, gpu};

/// How long a flow waits for the engine, at most. Every wait is on a condition; this only bounds it.
const PATIENCE: Duration = Duration::from_secs(30);
/// The cores the tests say the PC has.
const CORES: usize = 8;
/// The flows' request list (format 1, `model::requests`): one request for the sample engine's own pair, asked by two
/// invented sample handles. Last asked before the sample engine's videos are made (`fake::SAMPLE_FINISHED_AT`, 15
/// November 2025), so the video made in the flow answers it.
const REQUESTS: &str = r#"{
  "format": 1,
  "updated": "2026-12-11T03:00:00Z",
  "requests": [
    {
      "fight": "Flute vs Trombone",
      "kind": "New",
      "people": 2,
      "asks": [
        { "platform": "YT", "handle": "@sample_flowtest", "said": "flute against trombone please", "pick": "Flute" },
        { "platform": "TT", "handle": "@sample_slidework", "said": "trombone vs flute" }
      ],
      "last_asked": "2025-11-14",
      "example": "flute against trombone please",
      "notes": ""
    }
  ]
}"#;
const INTERRUPTED: &str =
    "1 video was interrupted when the app closed. It is back in the queue. Resume the queue to render it.";

/// A fresh folder under the system temp folder, removed when dropped: the app's files in tests live here, never in
/// the real `%APPDATA%`, `%LOCALAPPDATA%` or Videos folders.
struct Temp(PathBuf);

impl Temp {
    fn new(test: &str) -> Temp {
        let root = std::env::temp_dir().join(format!("bf-app flows {test} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Temp(root)
    }

    fn paths(&self) -> Paths {
        Paths::under(&self.0)
    }

    /// The settings the app starts with: videos go under the temp folder, 2 workers.
    fn settings(&self) -> Settings {
        Settings {
            output_folder: self.0.join("Videos"),
            workers: 2,
            encode: bf_app::model::EncodeChoice::Best,
            search_stop: bf_app::model::SearchStop::Fits1000,
            frame_rate: bf_app::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
        }
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What the app starts with on `engine`: the temp folder's settings and writer, no sound device, an empty queue.
fn boot(engine: EngineHandle, temp: &Temp) -> Boot {
    Boot {
        history: bf_app::model::history::History::default(),
        requests: None,
        health: Default::default(),
        autopilot: Default::default(),
        engine,
        writer: Some(Writer::start(temp.paths())),
        audio: Box::new(NoAudio::new("No sound device in tests.")),
        settings: temp.settings(),
        queue: Queue::new(),
        notices: Vec::new(),
        cores: CORES,
    }
}

/// The real app on the sample engine, answering at once, made where the window's context exists.
fn sample_app<'a>(temp: &Temp) -> Harness<'a, BfApp> {
    sample_app_with(temp, None)
}

/// [`sample_app`] with a request list saved by an earlier start.
fn sample_app_with<'a>(temp: &Temp, requests: Option<(String, u64)>) -> Harness<'a, BfApp> {
    let settings = temp.settings();
    let paths = temp.paths();
    app_harness(REF, move |cc| {
        let ctx = cc.egui_ctx.clone();
        let engine = fake::spawn(Arc::new(move || ctx.request_repaint()), Pace::Instant);
        BfApp::new(
            cc,
            Boot {
                history: bf_app::model::history::History::default(),
                requests,
                health: Default::default(),
                autopilot: Default::default(),
                engine,
                writer: Some(Writer::start(paths)),
                audio: Box::new(NoAudio::new("No sound device in tests.")),
                settings,
                queue: Queue::new(),
                notices: Vec::new(),
                cores: CORES,
            },
        )
    })
}

/// The real app on a seam whose engine side the test holds.
fn hand_app<'a>(make: impl FnOnce(EngineHandle) -> Boot + 'a) -> (Harness<'a, BfApp>, EngineSide) {
    let (handle, side) = channel(Arc::new(|| {}));
    let harness = app_harness(REF, move |cc| BfApp::new(cc, make(handle)));
    (harness, side)
}

/// Steps the app until `done` holds, bounded by `PATIENCE`, then fails with `what` if it still does not.
fn wait_for(harness: &mut Harness<'_, BfApp>, what: &str, done: impl Fn(&Harness<'_, BfApp>) -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !done(harness) && Instant::now() < deadline {
        harness.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(done(harness), "waited for {what}");
}

/// Every text on screen and where it is: names, and a label's text (its value). Nodes with no place (the window's
/// root) are left out.
fn texts(harness: &Harness<'_, BfApp>) -> Vec<(String, Rect)> {
    harness
        .query_all_by(|n| n.bounding_box().is_some())
        .flat_map(|n| {
            let node = n.accesskit_node();
            let rect = n.rect();
            [node.label(), node.value()]
                .into_iter()
                .flatten()
                .map(move |t| (t, rect))
        })
        .collect()
}

/// Whether some text on screen inside `within` starts with `start`.
fn shows_in(harness: &Harness<'_, BfApp>, start: &str, within: Rect) -> bool {
    texts(harness)
        .iter()
        .any(|(t, rect)| t.starts_with(start) && within.contains_rect(*rect))
}

/// Whether some text on screen starts with `start`.
fn shows(harness: &Harness<'_, BfApp>, start: &str) -> bool {
    texts(harness).iter().any(|(t, _)| t.starts_with(start))
}

/// The enabled button named `label`, if it is on screen.
fn button<'t>(harness: &'t Harness<'_, BfApp>, label: &'t str) -> Option<egui_kittest::Node<'t>> {
    harness
        .query_all_by_label(label)
        .find(|n| n.accesskit_node().role() == Role::Button && !n.accesskit_node().is_disabled())
}

/// Waits for the button named `label` to be on screen and enabled, clicks it, and lets the click land.
fn press(harness: &mut Harness<'_, BfApp>, label: &str) {
    wait_for(harness, &format!("the button {label:?}"), |h| {
        button(h, label).is_some()
    });
    button(harness, label).expect("the button").click();
    harness.step();
    harness.step();
}

/// The fight cards on screen, top to bottom: their names ("Seed 18433").
fn cards(harness: &Harness<'_, BfApp>) -> Vec<String> {
    let mut cards: Vec<(String, Rect)> = harness
        .query_all_by_role(Role::Button)
        .filter_map(|n| {
            let label = n.accesskit_node().label()?;
            let digits = label.strip_prefix("Seed ")?;
            digits.chars().all(|c| c.is_ascii_digit()).then(|| (label, n.rect()))
        })
        .collect();
    cards.sort_by(|a, b| (a.1.min.y, a.1.min.x).partial_cmp(&(b.1.min.y, b.1.min.x)).unwrap());
    cards.into_iter().map(|(label, _)| label).collect()
}

/// Waits for the enabled button whose name starts with `start` (a drawer button and its count), and clicks it.
fn press_starting(harness: &mut Harness<'_, BfApp>, start: &str) {
    let find = |h: &Harness<'_, BfApp>| {
        h.query_all_by_role(Role::Button)
            .filter(|n| !n.accesskit_node().is_disabled())
            .filter_map(|n| n.accesskit_node().label())
            .find(|l| l.starts_with(start))
    };
    wait_for(harness, &format!("a button {start:?}"), |h| find(h).is_some());
    let label = find(harness).expect("the button");
    press(harness, &label);
}

/// The rect of the queue row of the video on `seed`.
fn job_row(harness: &Harness<'_, BfApp>, seed: u64) -> Option<Rect> {
    let name = format!("Flute vs Trombone, seed {seed}");
    if harness.state().state.vm.desk.drawer != Some(Drawer::Queue) {
        return None;
    }
    harness
        .query_all_by_label(&name)
        .find(|n| n.accesskit_node().role() == Role::Button)
        .map(|n| n.rect())
}

/// Whether the queue row of `seed` shows a line starting with `start`.
fn row_reads(harness: &Harness<'_, BfApp>, seed: u64, start: &str) -> bool {
    job_row(harness, seed).is_some_and(|row| shows_in(harness, start, row))
}

/// Every command that has arrived on the engine side since the last call.
/// The fighters' description and the balance's numbers for the current generation: the search starts (US3).
fn described_and_balanced(harness: &mut Harness<'_, BfApp>, side: &EngineSide) {
    let r#gen = harness.state().state.generation();
    side.emit(Event::FightInfo {
        r#gen,
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: None,
        music: None,
    });
    harness.run_ok();
    let handicap = harness.state().state.vm.draft.handicap;
    side.emit(Event::Balanced {
        r#gen,
        handicap,
        stats: sample::stats(),
    });
    harness.run_ok();
}

fn received(side: &EngineSide) -> Vec<Command> {
    side.commands.try_iter().collect()
}

/// Waits for the picture of the take of `seed`: until it is in, the fight cannot be used or queued.
fn wait_for_take(harness: &mut Harness<'_, BfApp>, seed: u64) {
    wait_for(harness, &format!("the take of seed {seed}"), |h| {
        h.state().state.vm.take.story.as_ref().is_some_and(|s| s.seed == seed)
    });
}

/// Picks the fight card of `seed` on the desk and adds it to the queue with the recipe's "Add to queue".
fn queue_seed(harness: &mut Harness<'_, BfApp>, seed: u64) {
    let name = format!("Seed {seed}");
    wait_for(harness, &format!("the list with seed {seed}"), |h| {
        h.state().state.vm.shortlist.rows.iter().any(|r| r.seed == seed) && !cards(h).is_empty()
    });
    // Only the cards in view are drawn: the wheel over the cards brings the card down the list into view.
    let in_view = |h: &Harness<'_, BfApp>| {
        cards(h).contains(&name) && h.state().layout.right.contains(h.get_by_label(&name).rect().center())
    };
    // Up to the top of the list first, then down until the card shows whole enough to click.
    for i in 0..60 {
        if in_view(harness) {
            break;
        }
        let dy = if i < 15 { 400.0 } else { -120.0 };
        harness.hover_at(harness.state().layout.right.center());
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, dy),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    wait_for(harness, &format!("the card of seed {seed} in view"), in_view);
    harness.get_by_label(&name).click();
    harness.step();
    wait_for_take(harness, seed);
    press(harness, "Add to queue");
}

#[test]
fn a_whole_video_from_a_request_to_its_tick() {
    let _gpu = gpu();
    let temp = Temp::new("whole");
    let mut harness = sample_app_with(&temp, Some((REQUESTS.to_string(), 1_797_184_800)));
    wait_for(&mut harness, "the roster", |h| h.state().state.vm.roster.is_some());
    // A request: the drawer, its row, "Make this video".
    press(&mut harness, "Requests 1");
    press(&mut harness, "Flute vs Trombone, 2 asked");
    press(&mut harness, "Make this video");
    let vm = &harness.state().state.vm;
    assert_eq!(vm.draft.fighters, ["FLUTE".to_string(), "TROMBONE".to_string()]);
    // The drawer closes by itself over the fight cards.
    assert_eq!(vm.desk.drawer, None);
    // Both corners filled: the balance and the search start by themselves (US3), and the fights come as cards.
    wait_for(&mut harness, "fourteen fights, the first as cards", |h| {
        h.state().state.vm.shortlist.rows.len() == 14 && !cards(h).is_empty()
    });
    assert_eq!(harness.state().state.vm.draft.handicap, [2.0, 0.4]);
    let first = cards(&harness).swap_remove(0);
    assert_eq!(first, "Seed 18433");
    queue_seed(&mut harness, 18433);
    wait_for(&mut harness, "the video done", |h| {
        h.state()
            .state
            .vm
            .queue
            .jobs
            .iter()
            .any(|j| matches!(j.state, JobState::Done { .. }))
    });
    press_starting(&mut harness, "Queue ");
    wait_for(&mut harness, "the row done", |h| row_reads(h, 18433, "Done in"));
    // To post: the finished video, ticked Uploaded once it is up.
    press(&mut harness, "To post 1");
    wait_for(&mut harness, "the Uploaded tick", |h| uploaded_tick(h).is_some());
    uploaded_tick(&harness).expect("the tick").click();
    harness.step();
    harness.step();
    let vm = &harness.state().state.vm;
    let row = vm
        .history
        .fights
        .iter()
        .find(|r| r.seed == Some(18433))
        .expect("the row");
    assert!(row.uploaded, "ticked");
    assert!(matches!(
        state_of(&vm.requests.rows[0], &vm.history),
        RequestState::Done { .. }
    ));
    assert!(shows(&harness, "To post 0"), "it left To post");
    let slowest = harness.state().slowest_update_ms;
    assert!(slowest < 20.0, "the slowest update took {slowest} ms");
    harness.state_mut().shutdown();
    drop(harness);
    // The finished video is in the matchup history on disk, through the app's own writer, with its tick.
    let (history, notice) = load_history(&temp.paths().history());
    assert_eq!(notice, None);
    let row = history
        .fights
        .iter()
        .find(|r| r.seed == Some(18433))
        .expect("the video's row");
    assert_eq!(row.fighters, ["FLUTE".to_string(), "TROMBONE".to_string()]);
    assert_eq!(row.made, fake::SAMPLE_FINISHED_AT);
    assert!(row.uploaded);
}

#[test]
fn the_bad_job_stops_and_the_next_one_runs() {
    let _gpu = gpu();
    let temp = Temp::new("bad job");
    let mut harness = sample_app(&temp);
    press(&mut harness, "Find fights");
    queue_seed(&mut harness, 902);
    queue_seed(&mut harness, 18433);
    press_starting(&mut harness, "Queue ");
    wait_for(&mut harness, "both videos finished", |h| {
        row_reads(h, 902, "Stopped at the loudness check") && row_reads(h, 18433, "Done in")
    });
    let states: Vec<bool> = harness
        .state()
        .state
        .vm
        .queue
        .jobs
        .iter()
        .map(|j| matches!(j.state, JobState::Failed { .. }))
        .collect();
    assert_eq!(states, [true, false], "the first failed, the second did not");
    harness.state_mut().shutdown();
}

#[test]
fn a_late_shortlist_is_not_shown() {
    let _gpu = gpu();
    let temp = Temp::new("late");
    let (mut harness, side) = hand_app(|engine| boot(engine, &temp));
    side.emit(Event::Roster(sample::roster()));
    harness.run_ok();
    press(&mut harness, "Find fights");
    described_and_balanced(&mut harness, &side);
    let searches = |side: &EngineSide| -> Vec<u64> {
        received(side)
            .into_iter()
            .filter_map(|c| match c {
                Command::StartSearch { r#gen, .. } => Some(r#gen),
                _ => None,
            })
            .collect()
    };
    let asked = searches(&side);
    assert_eq!(asked.len(), 1, "one search was asked for");
    let late = asked[0];
    harness.get_by_label("Fighters").click();
    harness.step();
    press(&mut harness, "Swap");
    assert_ne!(
        harness.state().state.generation(),
        late,
        "swapping began a new generation"
    );
    let list = |state| Shortlist {
        rows: sample::stories(),
        fits_total: 212,
        checked: 18_240,
        state,
        workers: 7,
    };
    side.emit(Event::Shortlist {
        r#gen: late,
        list: list(SearchState::Searching),
    });
    harness.run_ok();
    assert!(
        cards(&harness).is_empty(),
        "no card of the late list: {:?}",
        cards(&harness)
    );
    assert!(harness.state().state.vm.shortlist.rows.is_empty());
    // The same list for the search now asked for is shown, so the check above can fail.
    described_and_balanced(&mut harness, &side);
    let now = searches(&side);
    assert_eq!(now.len(), 1, "the new fight's numbers asked for its search");
    side.emit(Event::Shortlist {
        r#gen: now[0],
        list: list(SearchState::Stopped),
    });
    wait_for(&mut harness, "the current list", |h| {
        h.state().state.vm.shortlist.rows.len() == 14 && !cards(h).is_empty()
    });
    harness.state_mut().shutdown();
}

#[test]
fn a_seed_with_no_ko_says_so() {
    let _gpu = gpu();
    let temp = Temp::new("no ko");
    let mut harness = sample_app(&temp);
    // "Watch any seed" is in the Fighters row's More.
    harness.get_by_label("Fighters").click();
    harness.step();
    harness
        .state_mut()
        .act(bf_app::state::Action::More(RecipeRow::Fighters));
    wait_for(&mut harness, "the watch box", |h| {
        h.query_all_by_label("Seed to watch").next().is_some()
    });
    // Each step waits on what it needs (a bounded wait on a condition, never a set number of frames): the box has
    // the keyboard before the digits are typed, and holds them before "Watch" is pressed.
    let field = |h: &Harness<'_, BfApp>| {
        h.query_all_by_label("Seed to watch")
            .find(|n| n.accesskit_node().role() != Role::Label)
            .map(|n| (n.accesskit_node().is_focused(), n.accesskit_node().value()))
    };
    harness.get_by_label("Seed to watch").click();
    wait_for(&mut harness, "the watch box to have the keyboard", |h| {
        field(h).is_some_and(|(focused, _)| focused)
    });
    harness.get_by_label("Seed to watch").type_text("13");
    wait_for(&mut harness, "the watch box to hold 13", |h| {
        field(h).is_some_and(|(_, value)| value.as_deref() == Some("13"))
    });
    press(&mut harness, "Watch");
    wait_for(&mut harness, "the take's problem", |h| {
        h.state().state.vm.take.problem.is_some()
    });
    harness.run_ok();
    let problem = harness.state().state.vm.take.problem.clone().expect("a problem");
    assert!(problem.contains("no K.O."), "{problem}");
    let stage = harness.state().layout.stage;
    assert!(shows_in(&harness, &problem, stage), "the stage reads {problem:?}");
    // Enter uses the fight on the stage: one with no K.O. cannot be used, so the Music row does not open.
    harness.state_mut().act(bf_app::state::Action::Escape);
    harness.key_press(egui::Key::Enter);
    harness.run_ok();
    assert_ne!(
        harness.state().state.vm.desk.open,
        Some(RecipeRow::Music),
        "a fight with no K.O. cannot be used"
    );
    harness.state_mut().shutdown();
}

#[test]
fn the_queue_survives_a_restart() {
    let _gpu = gpu();
    let temp = Temp::new("restart");
    let paths = temp.paths();
    std::fs::create_dir_all(&paths.config).unwrap();
    save_settings(&paths.settings(), &temp.settings()).unwrap();
    let (mut harness, side) = hand_app(|engine| boot(engine, &temp));
    side.emit(Event::Roster(sample::roster()));
    let colors = [[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]];
    for seed in [18433, 5627] {
        side.emit(Event::Enqueued {
            spec: render::spec("Flute vs Trombone", colors, "Big top", seed),
        });
    }
    wait_for(&mut harness, "both videos in the queue", |h| {
        h.state().state.vm.queue.jobs.len() == 2
    });
    let runs = received(&side)
        .into_iter()
        .filter(|c| matches!(c, Command::RunJob { .. }))
        .count();
    assert_eq!(runs, 1, "the first video started rendering");
    harness.state_mut().shutdown();
    // The engine's side goes first, so dropping the app finds its engine stopped and does not wait for it.
    drop(side);
    drop(harness);

    let (settings, notice) = load_settings(&paths.settings(), CORES);
    assert_eq!((settings.clone(), notice), (temp.settings(), None));
    let (queue, notice) = load_queue(&paths.queue());
    assert_eq!(notice, None);
    let (mut harness, side) = hand_app(|engine| Boot {
        settings,
        queue,
        ..boot(engine, &temp)
    });
    harness.run_ok();
    let vm = &harness.state().state.vm;
    assert_eq!(vm.queue.jobs.len(), 2);
    assert!(
        vm.queue.jobs.iter().all(|j| j.state == JobState::Waiting),
        "both videos wait"
    );
    assert_eq!(
        vm.notices,
        vec![Notice {
            text: INTERRUPTED.to_string()
        }]
    );
    assert!(shows(&harness, INTERRUPTED), "the notice is on screen");
    received(&side);
    press(&mut harness, "Queue 2");
    press(&mut harness, "Resume queue");
    assert!(
        received(&side).iter().any(|c| matches!(c, Command::RunJob { .. })),
        "resuming runs the next video"
    );
    harness.state_mut().shutdown();
}

#[test]
fn reopening_from_episodes() {
    let _gpu = gpu();
    let temp = Temp::new("reopen");
    let mut harness = sample_app(&temp);
    press(&mut harness, "Episodes");
    let row = |h: &Harness<'_, BfApp>| {
        h.query_all_by_role(Role::Button)
            .filter_map(|n| n.accesskit_node().label())
            .find(|l| l.starts_with("Flute vs Trombone, seed 18433"))
    };
    wait_for(&mut harness, "the videos on disk", |h| row(h).is_some());
    let name = row(&harness).expect("the row");
    press(&mut harness, &name);
    press(&mut harness, "Reopen");
    wait_for(&mut harness, "the fight opened", |h| {
        h.state().state.vm.view == View::Desk && h.state().state.vm.draft.seed == Some(18433)
    });
    harness.run_ok();
    let opened = "Opened Flute vs Trombone, seed 18433";
    assert_eq!(harness.state().state.vm.status, opened);
    let status = harness.state().layout.status;
    assert!(shows_in(&harness, opened, status), "the status bar reads {opened:?}");
    harness.state_mut().shutdown();
}

#[test]
fn the_sample_app_says_so_in_the_status_bar() {
    let _gpu = gpu();
    let temp = Temp::new("note");
    let settings = temp.settings();
    let paths = temp.paths();
    let mut harness = app_harness(REF, move |cc| {
        let ctx = cc.egui_ctx.clone();
        let engine = fake::spawn(Arc::new(move || ctx.request_repaint()), Pace::Instant);
        let mut app = BfApp::new(
            cc,
            Boot {
                history: bf_app::model::history::History::default(),
                requests: None,
                health: Default::default(),
                autopilot: Default::default(),
                engine,
                writer: Some(Writer::start(paths)),
                audio: Box::new(NoAudio::new("No sound device in tests.")),
                settings,
                queue: Queue::new(),
                notices: Vec::new(),
                cores: CORES,
            },
        );
        app.status_note = Some("Sample data, not a real fight".to_string());
        app
    });
    wait_for(&mut harness, "the roster", |h| h.state().state.vm.roster.is_some());
    harness.run_ok();
    let status = harness.state().layout.status;
    assert!(shows_in(&harness, "Sample data, not a real fight", status));
    // The sample engine answers at once, so the balance may already be running (US3): whatever the line says.
    let line = harness.state().state.vm.status.clone();
    assert!(!line.is_empty());
    assert!(
        shows_in(&harness, &line, status),
        "the status line is still there: {line}"
    );
    harness.state_mut().shutdown();
}

#[test]
fn dropping_the_app_stops_its_engine() {
    let _gpu = gpu();
    let temp = Temp::new("drop");
    // An engine that answers `Shutdown` by ending (dropping its side), as the real one does.
    let (handle, side) = channel(Arc::new(|| {}));
    let (said, heard) = std::sync::mpsc::channel();
    let engine = std::thread::spawn(move || {
        // The whole side, not only its commands: dropping it is how the engine says it has stopped.
        let side = side;
        while let Ok(c) = side.commands.recv() {
            if c == Command::Shutdown {
                _ = said.send(());
                return;
            }
        }
    });
    let harness = app_harness(REF, |cc| BfApp::new(cc, boot(handle, &temp)));
    let began = Instant::now();
    // No `on_exit` and no `shutdown`: the window simply goes, as after a panic on the interface thread.
    drop(harness);
    assert!(
        heard.recv_timeout(Duration::from_secs(5)).is_ok(),
        "dropping the app told the engine to stop"
    );
    assert!(
        began.elapsed() < Duration::from_secs(3),
        "and it waited only until the engine had gone"
    );
    engine.join().unwrap();
}

/// To post's "Uploaded" tick (a control, not the words beside it).
fn uploaded_tick<'t>(harness: &'t Harness<'_, BfApp>) -> Option<egui_kittest::Node<'t>> {
    harness
        .query_all_by_label(bf_app::screens::post::UPLOADED)
        .find(|n| n.accesskit_node().role() != Role::Label)
}

//! The app's frame (Task 16): the desk, Episodes and Settings under one toolbar, notice strip and status bar, the
//! keys through the real app, and how a frame runs: events in `logic`, actions out of `ui`, effects carried out once.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bf_app::app::{self, BfApp, Boot, EngineKind};
use bf_app::fixtures::base;
use bf_app::model::desk::Drawer;
use bf_app::model::queue::Queue;
use bf_app::model::take::{SoundState, TransportAction};
use bf_app::model::{Notice, Settings, View};
use bf_app::preview::audio::NoAudio;
use bf_app::screens::shell;
use bf_app::seam::{Command, EngineHandle, EngineSide, Event, channel, sample};
use bf_app::state::{Action, ViewModel};
use bf_app::store::settings::{load_settings, save_settings};
use bf_app::store::{Paths, Writer};
use bf_app::theme;
use bf_app::widgets::buttons;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{MIN, REF, app_harness, gpu, widget_harness};

/// A fresh folder under the system temp folder, removed when dropped: the app's files in tests live here, never in
/// the real `%APPDATA%` or `%LOCALAPPDATA%`.
struct Temp(PathBuf);

impl Temp {
    fn new(test: &str) -> Temp {
        let root = std::env::temp_dir().join(format!("bf-app shell {test} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Temp(root)
    }

    fn paths(&self) -> Paths {
        Paths::under(&self.0)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What the app starts with on a hand-held seam: no writer, no sound device, 2 workers on 8 cores.
fn boot(engine: EngineHandle) -> Boot {
    Boot {
        history: bf_app::model::history::History::default(),
        requests: None,
        health: Default::default(),
        autopilot: Default::default(),
        stages: Default::default(),
        engine,
        writer: None,
        audio: Box::new(NoAudio::new("No sound device in tests.")),
        settings: Settings {
            output_folder: PathBuf::from("Videos").join("BALLFIGHT"),
            workers: 2,
            encode: bf_app::model::EncodeChoice::Best,
            search_stop: bf_app::model::SearchStop::Fits1000,
            frame_rate: bf_app::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
            bar: Default::default(),
        },
        queue: Queue::new(),
        notices: Vec::new(),
        cores: 8,
    }
}

/// The real app on a seam whose engine side the test holds, with `writer`.
fn live<'a>(writer: Option<Writer>) -> (Harness<'a, BfApp>, EngineSide) {
    let (handle, side) = channel(Arc::new(|| {}));
    let harness = app_harness(REF, move |cc| BfApp::new(cc, Boot { writer, ..boot(handle) }));
    (harness, side)
}

/// The app showing `vm` as it is.
fn showing<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, BfApp> {
    app_harness(size, move |cc| BfApp::showing(cc, vm))
}

/// Every command that has arrived on the engine side since the last call.
fn received(side: &EngineSide) -> Vec<Command> {
    side.commands.try_iter().collect()
}

fn corners(r: egui::Rect) -> [[f32; 2]; 2] {
    [[r.min.x, r.min.y], [r.max.x, r.max.y]]
}

/// The labels of the toolbar of the base fixture (nothing queued, nothing to post), left to right.
const TOOLBAR: [&str; 8] = [
    "BALLFIGHT Studio",
    "Desk",
    "Episodes",
    "Settings",
    "Update",
    "Requests 0",
    "To post 0",
    "Queue 0",
];

#[test]
fn the_harness_runs_logic() {
    let _gpu = gpu();
    let (mut harness, side) = live(None);
    harness.run();
    assert!(
        received(&side).contains(&Command::LoadRoster),
        "the start-up effects were carried out in logic"
    );
}

#[test]
fn showing_mode_keeps_the_fixtures_transport() {
    let _gpu = gpu();
    let mut vm = base::vm();
    vm.transport.frame = 942;
    let mut harness = showing(REF, vm);
    harness.run();
    assert_eq!(harness.state().state.vm.transport.frame, 942);
}

#[test]
fn shutdown_flushes() {
    let _gpu = gpu();
    let temp = Temp::new("shutdown");
    let paths = temp.paths();
    let (mut harness, side) = live(Some(Writer::start(paths.clone())));
    harness.run();
    // The worker count is a setting: its action returns a `SaveSettings` effect.
    harness.state_mut().act(Action::SetWorkers(3));
    harness.state_mut().shutdown();
    let (saved, notice) = load_settings(&paths.settings(), 8);
    assert_eq!(notice, None);
    assert_eq!(saved.workers, 3, "the settings file holds the new value");
    assert!(received(&side).contains(&Command::Shutdown));
}

#[test]
fn the_frame_has_the_reference_measurements() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    let l = harness.state().layout;
    assert_eq!(corners(l.toolbar), [[0.0, 0.0], [1440.0, 40.0]]);
    assert_eq!(corners(l.recipe), [[0.0, 40.0], [330.0, 876.0]]);
    assert_eq!(corners(l.stage), [[330.0, 40.0], [770.0, 696.0]]);
    assert_eq!(corners(l.right), [[770.0, 40.0], [1440.0, 696.0]]);
    assert_eq!(corners(l.timeline), [[330.0, 696.0], [1440.0, 876.0]]);
    assert_eq!(corners(l.status), [[0.0, 876.0], [1440.0, 900.0]]);
    assert_eq!((l.workspace, l.notice, l.drawer), (egui::Rect::NOTHING, None, None));
    // Episodes and Settings fill the middle under the same toolbar and status bar.
    for view in [View::Episodes, View::Settings] {
        harness.state_mut().act(Action::Go(view));
        harness.run();
        let l = harness.state().layout;
        assert_eq!(corners(l.toolbar), [[0.0, 0.0], [1440.0, 40.0]], "{view:?}");
        assert_eq!(corners(l.workspace), [[0.0, 40.0], [1440.0, 876.0]], "{view:?}");
        assert_eq!(corners(l.status), [[0.0, 876.0], [1440.0, 900.0]], "{view:?}");
        assert_eq!(l.recipe, egui::Rect::NOTHING, "{view:?}");
    }
}

#[test]
fn the_frame_at_the_minimum_size() {
    let _gpu = gpu();
    let mut harness = showing(MIN, base::vm());
    harness.run();
    let l = harness.state().layout;
    assert_eq!(corners(l.recipe), [[0.0, 40.0], [330.0, 776.0]]);
    assert_eq!(l.stage.width(), 440.0);
    let window = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(MIN.0, MIN.1));
    for label in TOOLBAR {
        let r = harness.get_by_label(label).rect();
        assert!(window.contains_rect(r), "{label} at {r:?} lies inside the window");
        assert!(l.toolbar.contains_rect(r), "{label} at {r:?} lies inside the toolbar");
    }
}

#[test]
fn the_toolbar_names() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    for label in TOOLBAR {
        assert!(harness.query_by_label(label).is_some(), "{label}");
    }
    let marked = |harness: &Harness<'_, BfApp>, label: &str| {
        harness
            .get_by_role_and_label(Role::Button, label)
            .accesskit_node()
            .toggled()
            == Some(Toggled::True)
    };
    assert!(marked(&harness, "Desk"), "the app opens on the desk");
    assert!(!marked(&harness, "Episodes") && !marked(&harness, "Settings"));
    // "Update" stands left of the drawer buttons.
    let update = harness.get_by_label("Update").rect();
    assert!(
        update.max.x <= harness.get_by_label("Requests 0").rect().min.x,
        "{update:?}"
    );
}

#[test]
fn clicking_a_tab_goes_there() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    for (label, view) in [
        ("Episodes", View::Episodes),
        ("Settings", View::Settings),
        ("Desk", View::Desk),
    ] {
        harness.get_by_role_and_label(Role::Button, label).click();
        harness.run();
        assert_eq!(harness.state().state.vm.view, view, "{label}");
    }
    assert_eq!(
        harness.state().log,
        [
            Action::Go(View::Episodes),
            Action::Go(View::Settings),
            Action::Go(View::Desk)
        ]
    );
    // In showing mode the commands are kept, not sent, and each is given once. Episodes looks for the videos on
    // disk; no view starts fight work: the balance and the search start as soon as both corners are filled (US3).
    let sent = harness.state_mut().sent();
    assert!(
        sent.iter().any(|c| matches!(c, Command::ScanLibrary { .. })),
        "{sent:?}"
    );
    assert!(
        !sent.iter().any(|c| matches!(c, Command::StartSearch { .. })),
        "{sent:?}"
    );
    assert!(harness.state_mut().sent().is_empty());
}

#[test]
fn the_app_takes_the_desks_keys() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    harness.key_press(egui::Key::Q);
    harness.run();
    assert_eq!(harness.state().state.vm.desk.drawer, Some(Drawer::Queue));
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert_eq!(harness.state().state.vm.desk.drawer, None);
    // Outside the desk only R, P and Q act: they open their drawer on the desk.
    harness.state_mut().act(Action::Go(View::Settings));
    harness.run();
    harness.key_press(egui::Key::F);
    harness.run();
    assert!(!harness.state().state.vm.desk.theatre, "F is the desk's");
    harness.key_press(egui::Key::P);
    harness.run();
    let vm = &harness.state().state.vm;
    assert_eq!((vm.view, vm.desk.drawer), (View::Desk, Some(Drawer::ToPost)));
    // The step keys are gone.
    harness.key_press(egui::Key::Num3);
    harness.run();
    assert_eq!(harness.state().state.vm.view, View::Desk);
}

#[test]
fn drawer_keys_still_work_when_tab_has_moved_to_a_button() {
    let _gpu = gpu();
    let vm = base::vm();
    let mut out = Vec::new();
    let mut harness = widget_harness((300.0, 80.0), |ui| {
        bf_app::screens::desk::keys(ui.ctx(), &vm, &mut out);
        buttons::flat(ui, "Swap sides");
    });
    harness.run();
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(
        harness.ctx.memory(|m| m.focused()).is_some(),
        "the button has the keyboard"
    );
    harness.key_press(egui::Key::R);
    harness.run();
    drop(harness);
    assert_eq!(out, vec![Action::OpenDrawer(Drawer::Requests)]);
}

#[test]
fn update_is_disabled_and_says_why() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    assert!(harness.get_by_label("Update").accesskit_node().is_disabled());
    // A copy that was not installed (every test's, and a developer's build) says so.
    let why = bf_app::state::upkeep::NOT_INSTALLED;
    assert!(harness.query_by_label(why).is_none());
    harness.get_by_label("Update").hover();
    harness.run();
    assert!(harness.query_by_label(why).is_some(), "hovering says why");
    harness.get_by_label("Update").click();
    harness.run();
    assert!(harness.state().log.is_empty(), "it does nothing");
}

/// After a removal the toolbar's "Update" is disabled and says why, whatever the update stood at.
#[test]
fn after_a_removal_update_is_disabled() {
    let _gpu = gpu();
    let vm = bf_app::fixtures::settings::removed();
    assert_eq!(vm.update.state, bf_app::update::UpdateState::UpToDate);
    let mut harness = showing(REF, vm);
    harness.run();
    assert!(harness.get_by_label("Update").accesskit_node().is_disabled());
    harness.get_by_label("Update").hover();
    harness.run();
    assert!(
        harness.query_by_label(bf_app::state::upkeep::CLOSING).is_some(),
        "hovering says why"
    );
    harness.get_by_label("Update").click();
    harness.run();
    assert!(harness.state().log.is_empty(), "it does nothing");
}

/// The toolbar's "Update" in each update state: disabled as before (with the state's hover text) while the app looks
/// and in a copy that was not installed; the primary look when a version can be built or restarted into; a box
/// button otherwise. A click on a usable one opens Settings.
#[test]
fn update_follows_the_state() {
    use bf_app::update::UpdateState;
    let _gpu = gpu();
    let v = || "0.2.0".to_string();
    let rgb = |c: egui::Color32| [c.r(), c.g(), c.b()];
    let states = [
        (UpdateState::NotInstalled, None),
        (UpdateState::Checking, None),
        (UpdateState::UpToDate, Some(theme::RAISED)),
        (UpdateState::Available { version: v() }, Some(theme::TEXT)),
        (
            UpdateState::Building {
                version: v(),
                seconds: 5,
                doing: String::new(),
            },
            Some(theme::RAISED),
        ),
        (UpdateState::Ready { version: v() }, Some(theme::TEXT)),
        (
            UpdateState::Failed {
                text: "It failed.".to_string(),
            },
            Some(theme::RAISED),
        ),
    ];
    for (state, fill) in states {
        let mut vm = base::vm();
        vm.update.state = state.clone();
        let mut harness = showing(REF, vm);
        harness.run();
        let node = harness.get_by_label("Update");
        let rect = node.rect();
        assert_eq!(node.accesskit_node().is_disabled(), fill.is_none(), "{state:?}");
        let at = (rect.min.x as u32 + 3, rect.center().y as u32);
        let seen = crate::common::pixels(&mut harness, &[at])[0];
        match fill {
            Some(fill) => assert_eq!(seen, rgb(fill), "{state:?}: its look"),
            None => assert_eq!(seen, rgb(theme::PANEL), "{state:?}: no fill, as before"),
        }
        let view = harness.state().state.vm.update.clone();
        if let Some(why) = shell::update_why(&view) {
            harness.get_by_label("Update").hover();
            harness.run();
            assert!(harness.query_by_label(why).is_some(), "{state:?}: hovering says why");
        }
        harness.get_by_label("Update").click();
        harness.run();
        let want = if fill.is_some() {
            vec![Action::Go(View::Settings)]
        } else {
            Vec::new()
        };
        assert_eq!(harness.state().log, want, "{state:?}");
    }
}

#[test]
fn the_status_bar_says_what_the_app_does_and_its_note() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    let status = harness.state().layout.status;
    let words = harness.get_by_label("Flute vs Trombone, not balanced yet").rect();
    assert!(status.contains_rect(words), "{words:?}");
    let note = "Sample data, not a real fight";
    assert!(harness.query_by_label(note).is_none());
    harness.state_mut().status_note = Some(note.to_string());
    harness.run();
    let at = harness.get_by_label(note).rect();
    assert!(status.contains_rect(at) && at.max.x > 1300.0, "on the right: {at:?}");
}

#[test]
fn a_notice_can_be_dismissed() {
    let _gpu = gpu();
    let mut vm = base::vm();
    for text in [
        "The settings file could not be read.",
        "1 video is waiting in the queue.",
    ] {
        vm.notices.push(Notice { text: text.to_string() });
    }
    let mut harness = showing(REF, vm);
    harness.run();
    // The newest is shown, under the toolbar: the desk's regions give up its 34 points, a drawer starts under it.
    assert!(harness.query_by_label("1 video is waiting in the queue.").is_some());
    assert!(harness.query_by_label("The settings file could not be read.").is_none());
    let l = harness.state().layout;
    assert_eq!(l.notice.map(corners), Some([[0.0, 40.0], [1440.0, 74.0]]));
    assert_eq!(corners(l.recipe), [[0.0, 74.0], [330.0, 876.0]]);
    harness.state_mut().act(Action::OpenDrawer(Drawer::Queue));
    harness.run();
    assert_eq!(harness.state().layout.drawer.map(|d| d.min.y), Some(74.0));
    harness.state_mut().act(Action::CloseDrawer);
    harness.state_mut().log.clear();
    harness.run();
    harness.get_by_label("Dismiss").click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::Dismiss(1)]);
    assert!(harness.query_by_label("The settings file could not be read.").is_some());
    harness.get_by_label("Dismiss").click();
    harness.run();
    assert!(harness.state().state.vm.notices.is_empty());
    assert!(harness.query_by_label("Dismiss").is_none());
    let l = harness.state().layout;
    assert_eq!((l.notice, corners(l.recipe)), (None, [[0.0, 40.0], [330.0, 876.0]]));
}

#[test]
fn events_are_taken_in_logic() {
    let _gpu = gpu();
    let (mut harness, side) = live(None);
    side.emit(Event::Roster(sample::roster()));
    harness.run();
    let vm = &harness.state().state.vm;
    assert!(vm.roster.is_some(), "the roster is in the view model");
    assert_eq!(vm.draft.fighters, ["FLUTE".to_string(), "TROMBONE".to_string()]);
    assert!(
        received(&side)
            .iter()
            .any(|c| matches!(c, Command::DescribeFight { .. })),
        "its effects were carried out"
    );
    assert!(harness.query_by_label("Flute vs Trombone, not balanced yet").is_some());
}

#[test]
fn writer_problems_become_notices() {
    let _gpu = gpu();
    let temp = Temp::new("problems");
    // A file where the settings folder should be: nothing can be saved there.
    std::fs::write(temp.0.join("config"), b"not a folder").unwrap();
    let (mut harness, _side) = live(Some(Writer::start(temp.paths())));
    harness.run();
    harness.state_mut().act(Action::SetWorkers(3));
    // The writer fails on its own thread; each frame's `logic` reads its problems. Bounded by a step count.
    for _ in 0..2_000 {
        if !harness.state().state.vm.notices.is_empty() {
            break;
        }
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    harness.run();
    let notices = &harness.state().state.vm.notices;
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(harness.query_by_label("Dismiss").is_some(), "the notice is on screen");
}

#[test]
fn the_log_is_capped() {
    let _gpu = gpu();
    let (mut harness, _side) = live(None);
    harness.run();
    for i in 0..app::LOG_CAP + 1 {
        let action = if i % 2 == 0 {
            Action::Go(View::Episodes)
        } else {
            Action::Go(View::Settings)
        };
        harness.state_mut().act(action);
    }
    let log = &harness.state().log;
    assert_eq!(log.len(), app::LOG_KEEP + 1, "the oldest were dropped");
    assert_eq!(log.last(), Some(&Action::Go(View::Episodes)), "the newest is kept");
}

#[test]
fn without_a_folder_the_app_says_so() {
    let _gpu = gpu();
    let mut harness = app_harness(REF, |cc| {
        app::start(
            cc,
            None,
            || Box::new(NoAudio::new("No sound device in tests.")),
            EngineKind::Sample,
        )
    });
    harness.run();
    let notices = &harness.state().state.vm.notices;
    assert_eq!(
        notices,
        &vec![Notice {
            text: app::NO_FOLDER.to_string()
        }]
    );
    assert!(harness.query_by_label(app::NO_FOLDER).is_some());
    harness.state_mut().shutdown();
}

#[test]
fn long_lines_are_cut_short_at_the_minimum_size() {
    let _gpu = gpu();
    let sentence = "This line is far too long to fit, so it is cut short with an ellipsis rather than drawn over \
                    its neighbours.";
    let long = [sentence; 4].join(" ");
    let mut vm = base::vm();
    vm.notices.push(Notice { text: long.clone() });
    vm.status = long.clone();
    let mut harness = showing(MIN, vm);
    harness.state_mut().status_note = Some("Sample data, not a real fight".to_string());
    harness.run();
    let l = harness.state().layout;
    let lines: Vec<egui::Rect> = harness.query_all_by_label(&long).map(|n| n.rect()).collect();
    assert_eq!(lines.len(), 2, "the notice and the status line");
    let dismiss = harness.get_by_label("Dismiss").rect();
    let counts = harness.get_by_label("Sample data, not a real fight").rect();
    for line in lines {
        if line.center().y < l.recipe.min.y {
            assert!(
                line.max.x <= dismiss.min.x,
                "the notice {line:?} stops before Dismiss {dismiss:?}"
            );
        } else {
            assert!(
                l.status.contains_rect(line),
                "the status {line:?} is inside the status bar"
            );
            assert!(
                line.max.x <= counts.min.x,
                "the status {line:?} stops before the note {counts:?}"
            );
        }
    }
}

#[test]
fn a_silent_pc_says_so_in_the_status_bar() {
    let _gpu = gpu();
    let (mut harness, side) = live(None);
    side.emit(Event::Roster(sample::roster()));
    harness.run();
    harness.state_mut().act(Action::SelectSeed(18433));
    let take = received(&side)
        .iter()
        .find_map(|c| match c {
            Command::LoadTake { take, .. } => Some(*take),
            _ => None,
        })
        .expect("the take was asked for");
    side.emit(Event::TakePicture {
        take,
        story: sample::story(18433),
        frames: sample::frames([[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]]),
    });
    side.emit(Event::TakeSound {
        take,
        audio: sample::audio(),
        music: sample::music(),
    });
    harness.step();
    assert!(
        harness.state().state.vm.transport.enabled,
        "logic took the take to the player"
    );
    // With no device its sound cannot start when it plays, and the preview goes on silently. Waits for the
    // condition, bounded: the player's frames are drawn on its own threads.
    // On the desk a new take plays by itself; play it if it has not started.
    if !harness.state().state.vm.transport.playing {
        harness.state_mut().act(Action::Transport(TransportAction::PlayPause));
    }
    let silent = "No sound device was found, so the preview is silent.";
    let deadline = Instant::now() + Duration::from_secs(20);
    while harness.state().state.vm.status != silent && Instant::now() < deadline {
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    let vm = &harness.state().state.vm;
    assert_eq!(vm.status, silent);
    assert_eq!(vm.transport.sound, SoundState::NoDevice, "the player's view is copied");
    assert!(
        received(&side).contains(&Command::PreviewBusy(true)),
        "playing tells the engine the preview is busy"
    );
}

#[test]
fn nothing_is_unnamed() {
    let _gpu = gpu();
    let mut vm = base::vm();
    vm.notices.push(Notice {
        text: "1 video is waiting in the queue.".to_string(),
    });
    let mut harness = showing(REF, vm);
    harness.run();
    assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
}

#[test]
fn starting_installs_the_theme_and_loads_what_was_saved() {
    let _gpu = gpu();
    let temp = Temp::new("start");
    let paths = temp.paths();
    std::fs::create_dir_all(&paths.config).unwrap();
    let saved = Settings {
        output_folder: temp.0.join("My videos"),
        workers: 3,
        encode: bf_app::model::EncodeChoice::Best,
        search_stop: bf_app::model::SearchStop::Fits1000,
        frame_rate: bf_app::model::FrameRate::Fps30,
        rematch_text: true,
        intro: Default::default(),
        number_size: 100,
        bar: Default::default(),
    };
    save_settings(&paths.settings(), &saved).unwrap();
    std::fs::write(paths.queue(), b"{ this is not a queue").unwrap();
    let start_paths = paths.clone();
    let mut harness = app_harness(REF, move |cc| {
        app::start(
            cc,
            Some(start_paths),
            || Box::new(NoAudio::new("No sound device in tests.")),
            EngineKind::Sample,
        )
    });
    // The live engine answers on its own thread, and each answer asks for another frame: `run` could run out of
    // steps while answers trickle in on a busy PC. Step until the start-up answers are in, bounded, instead.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        harness.step();
        let vm = &harness.state().state.vm;
        if (vm.roster.is_some() && vm.ffmpeg.is_some()) || Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let vm = &harness.state().state.vm;
    assert!(
        vm.roster.is_some() && vm.ffmpeg.is_some(),
        "the engine answered at start"
    );
    let style = harness.ctx.global_style();
    assert_eq!(style.visuals.panel_fill, theme::PANEL, "the theme is installed");
    assert_eq!(style.spacing.interact_size.y, theme::CONTROL_H);
    let vm = &harness.state().state.vm;
    assert_eq!(vm.settings, saved, "the settings were loaded through the paths");
    assert_eq!(
        vm.notices.len(),
        1,
        "the queue file's notice is shown: {:?}",
        vm.notices
    );
    harness.state_mut().shutdown();
    drop(harness);
    let names: Vec<String> = std::fs::read_dir(&paths.config)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().any(|n| n.starts_with("queue.corrupt")),
        "the unreadable queue was moved aside, not deleted: {names:?}"
    );
}

#[test]
fn the_desk_matches() {
    let _gpu = gpu();
    let mut harness = showing(REF, bf_app::fixtures::desk::with_take());
    harness.run();
    harness.snapshot("desk_1440x900");
}

#[test]
fn the_desk_matches_at_1280x800() {
    let _gpu = gpu();
    let mut harness = showing(MIN, bf_app::fixtures::desk::with_take());
    harness.run();
    harness.snapshot("desk_1280x800");
}

#[test]
fn the_desk_with_music_open_matches() {
    let _gpu = gpu();
    let mut vm = bf_app::fixtures::desk::with_take();
    vm.desk.open = Some(bf_app::model::desk::RecipeRow::Music);
    let mut harness = showing(REF, vm);
    harness.run();
    harness.snapshot("desk_music_1440x900");
}

#[test]
fn the_requests_drawer_matches() {
    let _gpu = gpu();
    let mut harness = showing(REF, bf_app::fixtures::drawers::requests_open("Flute vs Tuba"));
    bf_app::screens::requests::set_now(&harness.ctx, bf_app::fixtures::drawers::NOW);
    harness.run();
    harness.snapshot("requests_1440x900");
}

#[test]
fn the_to_post_drawer_matches() {
    let _gpu = gpu();
    let mut harness = showing(REF, bf_app::fixtures::drawers::to_post().0);
    bf_app::screens::requests::set_now(&harness.ctx, bf_app::fixtures::drawers::NOW);
    harness.run();
    harness.snapshot("post_1440x900");
}

#[test]
fn the_queue_drawer_matches() {
    let _gpu = gpu();
    let mut vm = bf_app::fixtures::recipe::queue();
    vm.desk.drawer = Some(Drawer::Queue);
    let mut harness = showing(REF, vm);
    bf_app::screens::requests::set_now(&harness.ctx, bf_app::fixtures::drawers::NOW);
    harness.run();
    harness.snapshot("queue_1440x900");
}

#[test]
fn episodes_matches() {
    let _gpu = gpu();
    let mut vm = bf_app::fixtures::drawers::episodes().0;
    vm.view = View::Episodes;
    let mut harness = showing(REF, vm);
    bf_app::screens::requests::set_now(&harness.ctx, bf_app::fixtures::drawers::NOW);
    harness.run();
    harness.snapshot("episodes_1440x900");
}

/// The Show row asks for its arena pictures every frame until they come (`Action::PreviewsWanted`); those asks alone
/// must not ask for another frame, or the app redraws without end while idle. The whole app on the desk, Show open,
/// with no pictures ever coming (the showing mode carries out no effects), comes to rest: the harness's `run` fails
/// when the app keeps asking for frames.
#[test]
fn the_desk_rests_while_the_arena_pictures_are_awaited() {
    let _gpu = gpu();
    let mut vm = base::vm();
    vm.desk.open = Some(bf_app::model::desk::RecipeRow::Show);
    assert!(vm.pictures.arenas.is_empty(), "no pictures have come");
    let mut harness = showing(REF, vm);
    harness.run();
    assert!(
        harness.state().state.vm.pictures.arenas.is_empty(),
        "the pictures never come in the showing mode"
    );
    assert!(harness.query_by_label("Arena").is_some(), "the Show row is open");
}

/// The same for a Bar Fight's Page row, which asks for its page every frame until it comes (`Action::PageWanted`).
#[test]
fn the_desk_rests_while_the_page_is_awaited() {
    let _gpu = gpu();
    let mut vm = base::vm();
    vm.draft.game = bf_core::fightfile::Game::BarFight;
    vm.desk.open = Some(bf_app::model::desk::RecipeRow::Page);
    assert!(vm.pictures.page.is_none(), "no page has come");
    let mut harness = showing(REF, vm);
    harness.run();
    assert!(
        harness.state().state.vm.pictures.page.is_none(),
        "the page never comes in the showing mode"
    );
    assert!(
        harness.query_by_label(bf_app::screens::recipe::PAGE_PREVIEW).is_some(),
        "the Page row is open"
    );
}

//! The Render screen's pieces on the desk (Task 16: the screen is retired): the queue and the check list in the Queue
//! drawer, "Add to queue", and the captions in the Caption row.

use bf_app::app::BfApp;
use bf_app::fixtures::render::{self, ALTO, CELLO, FAILED_DETAIL, FAILED_HEADLINE, OBOE, TUBA};
use bf_app::model::JobId;
use bf_app::model::history::VideoFacts;
use bf_app::model::library::FolderState;
use bf_app::model::queue::{BAR_STEP_ORDER, FailHint, JobState, STEP_ORDER, StepKey, StepLine, StepState};
use bf_app::screens::render::{step_note, step_title};
use bf_app::seam::Command;
use bf_app::state::{Action, QueueAction, TakeView, ViewModel};
use bf_app::theme::TEXT;
use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{REF, app_harness, gpu};

const TUBA_ROW: &str = "Tuba vs Bass drum, seed 9120";
const ALTO_ROW: &str = "Alto sax vs Tenor sax, seed 15007";
const OBOE_ROW: &str = "Oboe vs Bassoon, seed 662";
const CELLO_ROW: &str = "Cello vs Contrabass, seed 4471";
const CHECKS_NOTE: &str = "The checks fix what they find and say so here.";
const NO_CHECKS: &str = "Nothing is rendering. A video's checks show here while it renders.";

/// The shell showing `vm` as it is, settled.
fn showing<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, BfApp> {
    let mut harness = app_harness(size, move |cc| BfApp::showing(cc, queue_open(vm)));
    harness.run();
    harness
}

/// Whether a node with exactly `label` is on screen (there may be several).
fn has(harness: &Harness<'_, BfApp>, label: &str) -> bool {
    harness.query_all_by_label(label).next().is_some()
}

/// The control named `label` that is not a plain label (a label and a control may share a name).
fn control<'t>(harness: &'t Harness<'_, BfApp>, label: &'t str) -> egui_kittest::Node<'t> {
    harness
        .query_all_by_label(label)
        .find(|n| n.accesskit_node().role() != Role::Label)
        .unwrap_or_else(|| panic!("a control named {label}"))
}

/// The node named `label` lying inside the row named `row`.
fn in_row<'t>(harness: &'t Harness<'_, BfApp>, row: &str, label: &'t str) -> Option<egui_kittest::Node<'t>> {
    let rect = control(harness, row).rect();
    harness.query_all_by_label(label).find(|n| rect.contains_rect(n.rect()))
}

/// Every text on screen: labels' values, other nodes' names and values.
fn all_text(harness: &Harness<'_, BfApp>) -> Vec<String> {
    harness
        .query_all_by(|_| true)
        .flat_map(|n| {
            let node = n.accesskit_node();
            [node.label(), node.value()]
        })
        .flatten()
        .collect()
}

fn queue_actions(harness: &Harness<'_, BfApp>) -> Vec<QueueAction> {
    harness
        .state()
        .log
        .iter()
        .filter_map(|a| match a {
            Action::Queue(q) => Some(q.clone()),
            _ => None,
        })
        .collect()
}

fn press(harness: &Harness<'_, BfApp>, at: Pos2, pressed: bool) {
    harness.event(Event::PointerMoved(at));
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
}

/// The fixture with two more waiting jobs after Alto sax vs Tenor sax; returns it and the two new ids.
fn three_waiting() -> (ViewModel, JobId, JobId) {
    let mut vm = render::vm();
    let piano = vm.queue.add(render::spec(
        "Piano vs Organ",
        [[0x54, 0x9c, 0xff], [0xc4, 0x34, 0x68]],
        "Big top",
        77,
    ));
    let harp = vm.queue.add(render::spec(
        "Harp vs Violin",
        [[0xf4, 0xe4, 0xbe], [0xb0, 0x62, 0xff]],
        "Big top",
        88,
    ));
    (vm, piano, harp)
}

#[test]
fn the_step_table() {
    let titles: Vec<&str> = STEP_ORDER.iter().map(|&k| step_title(k)).collect();
    assert_eq!(
        titles,
        [
            "Soundtrack built",
            "Safe zone",
            "Focus",
            "Loudness",
            "Fighters above the music",
            "Flashes",
            "Loop point",
            "Drawing frames",
            "Encoding",
            "Checking the finished video",
        ]
    );
    assert_eq!(step_note(StepKey::Soundtrack), "");
    assert_eq!(step_note(StepKey::Band), "");
    assert_eq!(step_note(StepKey::Encode), "");
    assert_eq!(step_note(StepKey::Frames), "", "the frame count is the job's own");
    assert_eq!(step_note(StepKey::Verify), "Length, loop and flashes again, on the mp4");
    // It shows before the check has run, so it says what the check looks for and never a result.
    assert_eq!(step_note(StepKey::Loudness), "The opening about as loud as the ending");
    assert_eq!(step_note(StepKey::Flashes), "At most 3 flashes in any second");
}

#[test]
fn the_check_list_follows_the_selected_job() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    control(&harness, CELLO_ROW).click();
    harness.run();
    assert_eq!(queue_actions(&harness), vec![QueueAction::Select(CELLO)]);
    assert_eq!(harness.query_all_by_label("Cello vs Contrabass").count(), 2);
    assert!(
        !has(&harness, "1,171 of 1,830"),
        "the rendering job's count is not shown"
    );
    drop(harness);

    // Nothing rendering and nothing selected.
    let mut vm = render::vm();
    vm.queue.jobs.retain(|j| j.id != TUBA);
    let harness = showing(REF, vm);
    assert!(has(&harness, NO_CHECKS));
    assert!(!has(&harness, CHECKS_NOTE));
}

/// A Bar Fight video's check list is its game's (final review C, Task 21 #1): no Focus line (its page has no lens),
/// and the beat grid and the K.O. window, with what they look for until they have run and their results after. A
/// boxing video's is as it was (`the_step_table`).
#[test]
fn a_bar_fight_videos_check_list_is_its_own() {
    let _gpu = gpu();
    let grid = "Beat grid: all 84 hits of the 26 turns land on the beat grid.";
    let mut vm = render::vm();
    let job = vm
        .queue
        .jobs
        .iter_mut()
        .find(|j| j.id == TUBA)
        .expect("the rendering video");
    job.spec.facts = Some(VideoFacts {
        game: bf_core::fightfile::Game::BarFight,
        ..Default::default()
    });
    job.steps = BAR_STEP_ORDER
        .iter()
        .map(|&key| StepLine {
            key,
            state: if key == StepKey::BeatGrid {
                StepState::Done
            } else {
                StepState::Todo
            },
            note: (key == StepKey::BeatGrid).then(|| grid.to_string()),
        })
        .collect();
    let harness = showing(REF, vm.clone());
    for words in [
        "Beat grid",
        grid,
        "K.O. window",
        "The K.O. counts between 0:49 and 0:53",
    ] {
        assert!(has(&harness, words), "{words}");
    }
    for words in ["Focus", "Both fighters sharp on every frame"] {
        assert!(!has(&harness, words), "{words}");
    }
    drop(harness);

    // A Bar Fight still waiting, selected: its game's lines, none run yet.
    let job = vm
        .queue
        .jobs
        .iter_mut()
        .find(|j| j.id == ALTO)
        .expect("a waiting video");
    job.spec.facts = Some(VideoFacts {
        game: bf_core::fightfile::Game::BarFight,
        ..Default::default()
    });
    vm.selected_job = Some(ALTO);
    let harness = showing(REF, vm);
    for words in ["Beat grid", "Every hit on its beat of the music", "K.O. window"] {
        assert!(has(&harness, words), "{words}");
    }
    assert!(!has(&harness, "Focus"));
}

/// A Stage Dive video's check list is its own as well (Ruling 82): no Focus line, and the beat grid (its steps,
/// pushes and dives on the beat) and the K.O. window, as a Bar Fight's (`a_bar_fight_videos_check_list_is_its_own`).
#[test]
fn a_stage_dive_videos_check_list_is_its_own() {
    let _gpu = gpu();
    let mut vm = render::vm();
    let job = vm
        .queue
        .jobs
        .iter_mut()
        .find(|j| j.id == ALTO)
        .expect("a waiting video");
    job.spec.facts = Some(VideoFacts {
        game: bf_core::fightfile::Game::StageDive,
        ..Default::default()
    });
    vm.selected_job = Some(ALTO);
    let harness = showing(REF, vm);
    for words in [
        "Beat grid",
        bf_app::screens::render::DIVE_GRID_NOTE,
        "K.O. window",
        "The K.O. counts between 0:49 and 0:53",
    ] {
        assert!(has(&harness, words), "{words}");
    }
    for words in ["Focus", "Every hit on its beat of the music"] {
        assert!(!has(&harness, words), "{words}");
    }
}

#[test]
fn add_to_queue_pushes() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    harness.state_mut().sent();
    control(&harness, "Add to queue").click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::AddToQueue]);
    let sent = harness.state_mut().sent();
    assert!(sent.iter().any(|c| matches!(c, Command::Enqueue { .. })), "{sent:?}");
}

#[test]
fn the_failed_job_says_what_stopped_it() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    assert!(in_row(&harness, OBOE_ROW, FAILED_HEADLINE).is_some());
    assert!(in_row(&harness, OBOE_ROW, FAILED_DETAIL).is_some());
    in_row(&harness, OBOE_ROW, "Queue again").unwrap().click();
    harness.run();
    assert_eq!(queue_actions(&harness), vec![QueueAction::Requeue(OBOE)]);
    drop(harness);

    // Each hint has its own button, and some have none.
    for (hint, button) in [
        (FailHint::OpenInSeeds, Some("Open on the desk")),
        (FailHint::OpenInMusic, Some("Open in Music")),
        (FailHint::CheckFolder, Some("Change folder")),
        (FailHint::InstallFfmpeg, None),
        (FailHint::None, None),
    ] {
        let mut vm = render::vm();
        for job in &mut vm.queue.jobs {
            if let JobState::Failed { hint: h, .. } = &mut job.state {
                *h = hint;
            }
        }
        let mut harness = showing(REF, vm);
        for other in ["Open on the desk", "Open in Music", "Change folder"] {
            assert_eq!(
                in_row(&harness, OBOE_ROW, other).is_some(),
                button == Some(other),
                "{hint:?}: {other}"
            );
        }
        if let Some(button) = button {
            in_row(&harness, OBOE_ROW, button).unwrap().click();
            harness.run();
            let expected = match hint {
                FailHint::OpenInSeeds => Action::Queue(QueueAction::OpenIn { id: OBOE, row: None }),
                FailHint::OpenInMusic => Action::Queue(QueueAction::OpenIn {
                    id: OBOE,
                    row: Some(bf_app::model::desk::RecipeRow::Music),
                }),
                _ => Action::ChangeFolder,
            };
            assert_eq!(harness.state().log, vec![expected]);
        }
    }
}

#[test]
fn the_row_buttons_push_their_actions() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    in_row(&harness, TUBA_ROW, "Cancel").unwrap().click();
    harness.run();
    in_row(&harness, CELLO_ROW, "Open folder").unwrap().click();
    harness.run();
    in_row(&harness, ALTO_ROW, "Remove").unwrap().click();
    harness.run();
    assert_eq!(
        queue_actions(&harness),
        vec![
            QueueAction::Cancel(TUBA),
            QueueAction::OpenFolder(CELLO),
            QueueAction::Remove(ALTO)
        ]
    );
    assert!(!has(&harness, ALTO_ROW), "removed");
}

#[test]
fn pause_and_resume() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    control(&harness, "Pause queue").click();
    harness.run();
    assert_eq!(queue_actions(&harness), vec![QueueAction::Pause]);
    assert!(has(&harness, "Paused. 1 waiting"));
    assert!(!has(&harness, "Pause queue"));
    control(&harness, "Resume queue").click();
    harness.run();
    assert_eq!(queue_actions(&harness), vec![QueueAction::Pause, QueueAction::Resume]);
    assert!(has(&harness, "1 rendering, 1 waiting"));
    drop(harness);

    let mut vm = render::vm();
    vm.queue.jobs.retain(|j| matches!(j.state, JobState::Done { .. }));
    let harness = showing(REF, vm);
    assert!(has(&harness, "Nothing is queued. Add this fight to render it."));
    drop(harness);

    let (vm, _, _) = three_waiting();
    let harness = showing(REF, vm);
    assert!(has(&harness, "1 rendering, 3 waiting"));
    assert!(has(&harness, "Drag a waiting video to change the order"));
}

#[test]
fn only_waiting_jobs_have_the_menu() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    for row in [TUBA_ROW, OBOE_ROW, CELLO_ROW] {
        control(&harness, row).click_secondary();
        harness.run();
        assert!(!has(&harness, "Render next"), "{row}");
    }
}

#[test]
fn dragging_reorders() {
    let _gpu = gpu();
    let (vm, _, harp) = three_waiting();
    let mut harness = showing(REF, vm);
    let from = control(&harness, "Harp vs Violin, seed 88").rect().center();
    let to = control(&harness, ALTO_ROW).rect().center();
    press(&harness, from, true);
    harness.run();
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        harness.event(Event::PointerMoved(pos2(from.x, from.y + (to.y - from.y) * t)));
        harness.run();
    }
    press(&harness, to, false);
    harness.run();
    assert_eq!(queue_actions(&harness), vec![QueueAction::Move { id: harp, to: 0 }]);
    assert_eq!(harness.state().state.vm.queue.shown()[1], harp, "it is next in line");

    // A click still selects the row.
    control(&harness, ALTO_ROW).click();
    harness.run();
    assert_eq!(queue_actions(&harness).last(), Some(&QueueAction::Select(ALTO)));
}

/// The line that shows where a dragged video would go is on the side it lands on: above the row it is over when it
/// moves up the line, under it when it moves down.
#[test]
fn the_drop_line_is_where_the_video_lands() {
    let _gpu = gpu();
    let harp_row = "Harp vs Violin, seed 88";
    for (from_row, to_row, place, down) in [(harp_row, ALTO_ROW, 0, false), (ALTO_ROW, harp_row, 2, true)] {
        let (vm, _, harp) = three_waiting();
        let mut harness = showing(REF, vm);
        let from = control(&harness, from_row).rect().center();
        let to = control(&harness, to_row).rect();
        press(&harness, from, true);
        harness.run();
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            let y = from.y + (to.center().y - from.y) * t;
            harness.event(Event::PointerMoved(pos2(from.x, y)));
            harness.run();
        }
        let lines: Vec<f32> = (harness.output().shapes.iter())
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == TEXT && r.rect.height() == 2.0 => Some(r.rect.center().y),
                _ => None,
            })
            .collect();
        assert_eq!(
            lines,
            [if down { to.max.y - 1.0 } else { to.min.y + 1.0 }],
            "{from_row}"
        );
        press(&harness, to.center(), false);
        harness.run();
        let id = if down { ALTO } else { harp };
        assert_eq!(queue_actions(&harness), vec![QueueAction::Move { id, to: place }]);
        let shown = harness.state().state.vm.queue.shown();
        assert_eq!(shown.iter().skip(1).position(|j| *j == id), Some(place), "{shown:?}");
    }
}

#[test]
fn numbers_that_are_not_numbers_never_read_nan() {
    let _gpu = gpu();
    let mut vm = render::vm();
    for job in &mut vm.queue.jobs {
        match &mut job.state {
            JobState::Done { seconds, .. } => *seconds = f64::NAN,
            JobState::Rendering { done, total } => (*done, *total) = (5, 0),
            _ => {}
        }
    }
    let harness = showing(REF, vm);
    let texts = all_text(&harness);
    assert!(texts.iter().any(|t| t == "Done. All checks passed."), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Drawing frames"), "{texts:?}");
    for text in &texts {
        for bad in ["NaN", "inf", "-0", "%%"] {
            assert!(!text.contains(bad), "{text:?}");
        }
    }
    assert!(!texts.iter().any(|t| t.contains("Done in")), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "5 of 0"), "no count of no frames: {texts:?}");
}

#[test]
fn nothing_is_unnamed() {
    let _gpu = gpu();
    let mut missing = render::vm();
    missing.folder = FolderState::Missing;
    let mut no_seed = render::vm();
    no_seed.draft.seed = None;
    no_seed.take = TakeView::default();
    let mut empty = render::vm();
    empty.queue.jobs.clear();
    let (three, _, _) = three_waiting();
    for vm in [render::vm(), missing, no_seed, empty, three] {
        let harness = showing(REF, vm);
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
    }
}

#[test]
fn the_fixture_ids_are_the_shown_order() {
    assert_eq!(render::vm().queue.shown(), vec![TUBA, ALTO, OBOE, CELLO]);
}

#[test]
fn a_done_time_that_is_infinite_or_negative_is_not_shown() {
    let _gpu = gpu();
    for seconds in [f64::INFINITY, f64::NEG_INFINITY, -3.0, -0.0001] {
        let mut vm = render::vm();
        for job in &mut vm.queue.jobs {
            if let JobState::Done { seconds: s, .. } = &mut job.state {
                *s = seconds;
            }
        }
        let harness = showing(REF, vm);
        let texts = all_text(&harness);
        assert!(
            in_row(&harness, CELLO_ROW, "Done. All checks passed.").is_some(),
            "{seconds}: {texts:?}"
        );
        assert!(!texts.iter().any(|t| t.contains("Done in")), "{seconds}: {texts:?}");
        for text in &texts {
            for bad in ["NaN", "inf", "-0", "-3"] {
                assert!(!text.contains(bad), "{seconds}: {text:?}");
            }
        }
    }
}

/// The desk with the Queue drawer open (Task 16: the Render screen is retired, its queue lives there).
fn queue_open(mut vm: ViewModel) -> ViewModel {
    vm.desk.drawer = Some(bf_app::model::desk::Drawer::Queue);
    vm
}

/// The recipe's caption box named `name` ("Caption for Instagram").
fn caption_box<'t>(harness: &'t Harness<'_, BfApp>, name: &'t str) -> egui_kittest::Node<'t> {
    harness
        .query_all_by_label(name)
        .find(|n| matches!(n.accesskit_node().role(), Role::MultilineTextInput | Role::TextInput))
        .unwrap_or_else(|| panic!("a text box named {name}"))
}

#[test]
fn typing_edits_the_caption() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    caption_box(&harness, "Caption for Instagram").focus();
    harness.run();
    caption_box(&harness, "Caption for Instagram").type_text("!");
    harness.run();
    match harness.state().log.last().cloned() {
        Some(Action::SetCaption { platform, text }) => {
            assert_eq!(platform, bf_app::model::Platform::Instagram);
            assert!(text.ends_with('!'), "{text:?}");
        }
        other => panic!("SetCaption was pushed: {other:?}"),
    }
}

#[test]
fn keys_do_not_fire_while_typing() {
    let _gpu = gpu();
    let mut harness = showing(REF, render::vm());
    caption_box(&harness, "Caption for TikTok").focus();
    harness.run();
    for (key, text) in [(egui::Key::Q, "q"), (egui::Key::Space, " "), (egui::Key::R, "r")] {
        harness.key_press(key);
        harness.event(Event::Text(text.to_string()));
        harness.run();
    }
    let log = &harness.state().log;
    assert!(
        log.iter()
            .all(|a| !matches!(a, Action::Go(_) | Action::Transport(_) | Action::OpenDrawer(_))),
        "{log:?}"
    );
    assert!(log.iter().any(|a| matches!(a, Action::SetCaption { .. })), "{log:?}");
}

//! Episodes (Task 15), drawn in the window between the toolbar (40) and the status bar (24).

use bf_app::fixtures::drawers::{self, EpisodeIds};
use bf_app::model::episodes::{EpisodeFilter, EpisodeKey};
use bf_app::model::requests::{RequestState, state_of};
use bf_app::screens::{episodes, post};
use bf_app::seam::Event;
use bf_app::state::post::to_post;
use bf_app::state::{Action, ViewModel};
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::gpu;
use crate::requests::{BODY, Slot, slot_harness, view_harness};

/// Episodes' region at the reference window and at the smallest.
const VIEW: (f32, f32) = (1440.0, 900.0 - 40.0 - 24.0);
const VIEW_MIN: (f32, f32) = (1280.0, 800.0 - 40.0 - 24.0);

fn view<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, Slot> {
    view_harness(size, vm, episodes::show)
}

fn fixture<'a>(size: (f32, f32)) -> (Harness<'a, Slot>, EpisodeIds) {
    let (vm, ids) = drawers::episodes();
    (view(size, vm), ids)
}

fn has(harness: &Harness<'_, Slot>, text: &str) -> bool {
    harness.query_all_by_label(text).next().is_some()
}

/// The rows listed, top to bottom, by their ticks' names ("Uploaded, Flute vs Tuba, seed 890").
fn rows(harness: &Harness<'_, Slot>) -> Vec<String> {
    let mut ticks: Vec<(String, f32)> = harness
        .query_all_by_role(Role::CheckBox)
        .filter_map(|n| Some((n.accesskit_node().label()?, n.rect().min.y, n.rect().min.x)))
        .filter(|(_, _, x)| *x < VIEW_MIN.0 - 360.0)
        .map(|(l, y, _)| (l.trim_start_matches("Uploaded, ").to_string(), y))
        .collect();
    ticks.sort_by(|a, b| a.1.total_cmp(&b.1));
    ticks.into_iter().map(|t| t.0).collect()
}

fn row_button<'t>(harness: &'t Harness<'_, Slot>, words: &str) -> egui_kittest::Node<'t> {
    let start = format!("{words}, ");
    harness
        .query_all_by_role(Role::Button)
        .find(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with(&start)))
        .unwrap_or_else(|| panic!("a row {words}"))
}

/// The list's tick of `words` (the side panel's own tick sits right of the list).
fn list_tick<'t>(harness: &'t Harness<'_, Slot>, words: &str) -> egui_kittest::Node<'t> {
    let name = format!("Uploaded, {words}");
    harness
        .query_all_by_role(Role::CheckBox)
        .filter(|n| n.accesskit_node().label().as_deref() == Some(name.as_str()))
        .min_by(|a, b| a.rect().min.x.total_cmp(&b.rect().min.x))
        .unwrap_or_else(|| panic!("a tick {name}"))
}

#[test]
fn episodes_join_history_and_folders() {
    let _gpu = gpu();
    let (harness, _) = fixture(VIEW);
    let listed = rows(&harness);
    // the list draws only the rows in view; the chip counts them all: 27 old ones, 3 new, 1 folder with no row
    assert_eq!(listed[0], "Flute vs Tuba, seed 890");
    assert_eq!(listed[1], "Tuba vs Euphonium, seed 2207");
    assert_eq!(listed[2], "Oboe vs Bassoon, seed 662", "a folder with no row");
    for chip in ["All 31", "Not uploaded 3", "Asked for 1", "This week 4"] {
        assert!(has(&harness, chip), "{chip}");
    }
    assert!(has(&harness, "3 asked"));
    assert!(has(&harness, "Main Event, Purple"));
    assert!(has(&harness, episodes::PICK_ONE));
    assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
}

#[test]
fn one_tick_everywhere() {
    let _gpu = gpu();
    let (vm, ids) = drawers::to_post();
    // tick in the post panel
    let mut panel = slot_harness(BODY, vm, post::show);
    panel.get_by_role_and_label(Role::CheckBox, post::UPLOADED).click();
    panel.run();
    let vm = panel.state().state.vm.clone();
    assert!(
        !to_post(&vm.history, &vm.library.entries).contains(&ids.flute_tuba),
        "off To post"
    );
    let request = vm.requests.rows[drawers::row_of(&vm, "Flute vs Tuba")].clone();
    assert!(matches!(state_of(&request, &vm.history), RequestState::Done { .. }));
    // ticked in Episodes
    let mut list = view(VIEW, vm);
    let tick = list_tick(&list, "Flute vs Tuba, seed 890");
    assert_eq!(tick.accesskit_node().toggled(), Some(Toggled::True));
    // untick in Episodes
    tick.click();
    list.run();
    assert_eq!(
        list.state().log,
        [Action::TickEpisode {
            key: EpisodeKey::Fight(ids.flute_tuba),
            uploaded: false
        }]
    );
    let vm = list.state().state.vm.clone();
    assert!(
        to_post(&vm.history, &vm.library.entries).contains(&ids.flute_tuba),
        "back in To post"
    );
    assert!(matches!(state_of(&request, &vm.history), RequestState::Made { .. }));
    assert_eq!(
        list_tick(&list, "Flute vs Tuba, seed 890").accesskit_node().toggled(),
        Some(Toggled::False)
    );
    // and the post panel shows it again
    let panel = slot_harness(BODY, vm, post::show);
    assert!(has(&panel, "flute_vs_tuba_890"));
}

#[test]
fn not_uploaded_filter() {
    let _gpu = gpu();
    let (mut harness, _) = fixture(VIEW);
    harness.get_by_label("Not uploaded 3").click();
    harness.run();
    assert_eq!(
        harness.state().log,
        [Action::FilterEpisodes(EpisodeFilter::NotUploaded)]
    );
    assert_eq!(
        rows(&harness),
        [
            "Flute vs Tuba, seed 890",
            "Tuba vs Euphonium, seed 2207",
            "Oboe vs Bassoon, seed 662"
        ]
    );
}

#[test]
fn asked_for_and_this_week() {
    let _gpu = gpu();
    let (mut harness, _) = fixture(VIEW);
    harness.get_by_label("Asked for 1").click();
    harness.run();
    assert_eq!(rows(&harness), ["Flute vs Tuba, seed 890"]);
    harness.get_by_label("This week 4").click();
    harness.run();
    assert_eq!(
        rows(&harness),
        [
            "Flute vs Tuba, seed 890",
            "Tuba vs Euphonium, seed 2207",
            "Oboe vs Bassoon, seed 662",
            "Alto sax vs Clarinet, seed 4410"
        ]
    );
}

#[test]
fn search_finds_a_fighter_seed_or_handle() {
    let _gpu = gpu();
    let (mut harness, _) = fixture(VIEW);
    harness.get_by_label(episodes::SEARCH).click();
    harness.run();
    harness.get_by_label(episodes::SEARCH).type_text("tuba vs euph");
    harness.run();
    assert_eq!(rows(&harness), ["Tuba vs Euphonium, seed 2207"]);
    assert_eq!(
        harness.state().log.last(),
        Some(&Action::EpisodeSearch("tuba vs euph".to_string()))
    );
    for (needle, want) in [
        ("890", "Flute vs Tuba, seed 890"),
        ("@sample_oompah", "Flute vs Tuba, seed 890"),
        ("oompah", "Flute vs Tuba, seed 890"),
    ] {
        harness
            .state_mut()
            .state
            .dispatch(Action::EpisodeSearch(needle.to_string()));
        harness.run();
        assert_eq!(rows(&harness), [want], "{needle}");
    }
    harness
        .state_mut()
        .state
        .dispatch(Action::EpisodeSearch("kazoo".to_string()));
    harness.run();
    assert!(rows(&harness).is_empty());
    assert!(has(&harness, episodes::NONE_HERE));
}

#[test]
fn the_27_old_episodes_stay() {
    let _gpu = gpu();
    let (mut harness, _) = fixture(VIEW);
    assert!(has(&harness, episodes::OLD_ONES));
    let vm = harness.state().state.vm.clone();
    let old: Vec<u64> = (0..27).collect();
    assert!(old.iter().all(|id| vm.history.fight(*id).is_some()));
    // each is listed and ticked (scrolled to by its seed)
    harness
        .state_mut()
        .state
        .dispatch(Action::EpisodeSearch("568".to_string()));
    harness.run();
    assert_eq!(rows(&harness), ["Drums vs Violin, seed 568"]);
    assert_eq!(
        list_tick(&harness, "Drums vs Violin, seed 568")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
    // the old Tuba vs Flute takes its folder from the Library
    harness
        .state_mut()
        .state
        .dispatch(Action::EpisodeSearch("514".to_string()));
    harness.run();
    row_button(&harness, "Tuba vs Flute, seed 514").click();
    harness.run();
    assert!(has(&harness, "tuba_vs_flute_514"));
}

#[test]
fn enter_or_double_click_reopens_the_fight() {
    let _gpu = gpu();
    let (mut harness, ids) = fixture(VIEW);
    row_button(&harness, "Flute vs Tuba, seed 890").click();
    harness.run();
    assert_eq!(
        harness.state().log,
        [Action::SelectEpisode(EpisodeKey::Fight(ids.flute_tuba))]
    );
    assert!(has(&harness, "Flute wins by 4 HP · K.O. 0:50.8 · 4 lead changes"));
    assert!(has(&harness, "Photo finish, Back and forth"));
    assert!(has(
        &harness,
        "3 people · @sample_tubatime, @sample_windy, @sample_oompah"
    ));
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().log.last(),
        Some(&Action::ReopenEpisode(EpisodeKey::Fight(ids.flute_tuba)))
    );
    // Enter typed in the search reopens nothing
    let before = harness.state().log.len();
    harness.get_by_label(episodes::SEARCH).click();
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(
        !harness.state().log[before..]
            .iter()
            .any(|a| matches!(a, Action::ReopenEpisode(_))),
        "{:?}",
        harness.state().log
    );
    // double-click
    let (mut harness, ids) = fixture(VIEW);
    let at = row_button(&harness, "Tuba vs Euphonium, seed 2207").rect().center();
    for _ in 0..2 {
        harness.drag_at(at);
        harness.step();
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    harness.run();
    assert!(
        harness
            .state()
            .log
            .contains(&Action::ReopenEpisode(EpisodeKey::Fight(ids.tuba_euphonium))),
        "{:?}",
        harness.state().log
    );
}

#[test]
fn delete_asks_then_removes_the_row_and_folder() {
    let _gpu = gpu();
    let (mut harness, ids) = fixture(VIEW);
    row_button(&harness, "Tuba vs Euphonium, seed 2207").click();
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Delete").click();
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::AskDeleteEpisode));
    assert!(has(
        &harness,
        "Delete Tuba vs Euphonium, seed 2207 and its video folder? This cannot be undone."
    ));
    harness.get_by_label("Keep it").click();
    harness.run();
    assert!(!harness.state().state.vm.episodes.asking_delete);
    harness.get_by_role_and_label(Role::Button, "Delete").click();
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Delete").click();
    harness.run();
    assert_eq!(
        harness.state().log.last(),
        Some(&Action::DeleteEpisode(EpisodeKey::Fight(ids.tuba_euphonium)))
    );
    // the row stays until the engine says the folder is gone
    let folder = drawers::videos().join("tuba_vs_euphonium_2207");
    assert!(harness.state().state.vm.history.fight(ids.tuba_euphonium).is_some());
    harness
        .state_mut()
        .state
        .apply(Event::VideoDeleted { folder, problem: None });
    harness.run();
    let vm = &harness.state().state.vm;
    assert!(vm.history.fight(ids.tuba_euphonium).is_none());
    assert!(
        !vm.library
            .entries
            .iter()
            .any(|e| e.folder == drawers::videos().join("tuba_vs_euphonium_2207"))
    );
    assert!(!rows(&harness).contains(&"Tuba vs Euphonium, seed 2207".to_string()));
    assert!(has(&harness, episodes::PICK_ONE));
}

#[test]
fn every_control_is_reachable_at_the_smallest_window() {
    let _gpu = gpu();
    let (mut harness, ids) = fixture(VIEW_MIN);
    harness
        .state_mut()
        .state
        .dispatch(Action::SelectEpisode(EpisodeKey::Fight(ids.flute_tuba)));
    harness.run();
    for label in ["Reopen", "Rematch", "Post", "Show file", "Delete", "This week 4"] {
        let r = harness.get_by_role_and_label(Role::Button, label).rect();
        assert!(r.max.x <= VIEW_MIN.0 && r.max.y <= VIEW_MIN.1, "{label} {r:?}");
    }
    let tick = list_tick(&harness, "Flute vs Tuba, seed 890").rect();
    assert!(tick.max.x <= VIEW_MIN.0 - 360.0, "{tick:?}");
}

#[test]
fn episodes_matches() {
    let _gpu = gpu();
    let (mut harness, ids) = fixture(VIEW);
    harness
        .state_mut()
        .state
        .dispatch(Action::SelectEpisode(EpisodeKey::Fight(ids.flute_tuba)));
    harness.run();
    harness.snapshot("episodes_1440x836");
}

/// The side panel's button `label`.
fn side_button<'t>(harness: &'t Harness<'_, Slot>, label: &'t str) -> egui_kittest::Node<'t> {
    harness.get_by_role_and_label(Role::Button, label)
}

/// Hovering `label` shows `why`.
fn says_why(harness: &mut Harness<'_, Slot>, label: &str, why: &str) -> bool {
    side_button(harness, label).hover();
    // the harness's frames are short: step past the tooltip's delay
    for _ in 0..20 {
        harness.step();
    }
    has(harness, why)
}

#[test]
fn post_is_offered_only_for_a_video_in_to_post() {
    let _gpu = gpu();
    let (mut harness, ids) = fixture(VIEW);
    // in To post: Post opens it
    harness
        .state_mut()
        .state
        .dispatch(Action::SelectEpisode(EpisodeKey::Fight(ids.flute_tuba)));
    harness.run();
    assert!(!side_button(&harness, "Post").accesskit_node().is_disabled());
    side_button(&harness, "Post").click();
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::PostEpisode(ids.flute_tuba)));
    // ticked Uploaded: Post is held back, says why, and does nothing
    let (mut harness, ids) = fixture(VIEW);
    harness
        .state_mut()
        .state
        .dispatch(Action::SelectEpisode(EpisodeKey::Fight(ids.uploaded)));
    harness.run();
    assert!(side_button(&harness, "Post").accesskit_node().is_disabled());
    assert!(says_why(&mut harness, "Post", episodes::POST_UPLOADED));
    side_button(&harness, "Post").click();
    harness.run();
    assert!(harness.state().log.is_empty(), "{:?}", harness.state().log);
    assert_eq!(harness.state().state.vm.desk.drawer, None);
    // not uploaded but not on disk (an old episode unticked): the same (a fresh window: egui shows no tooltip again
    // until the pointer moves after a click)
    let (mut vm, _) = drawers::episodes();
    vm.history.set_uploaded(0, false);
    let mut harness = view(VIEW, vm);
    harness
        .state_mut()
        .state
        .dispatch(Action::SelectEpisode(EpisodeKey::Fight(0)));
    harness.run();
    assert!(side_button(&harness, "Post").accesskit_node().is_disabled());
    assert!(says_why(&mut harness, "Post", episodes::POST_NOT_ON_DISK));
}

/// The right-click menu and the side panel offer "Show file" for the same rows: those with their video on disk.
#[test]
fn show_file_is_offered_only_for_a_video_on_disk() {
    let _gpu = gpu();
    let offers = |vm: ViewModel| {
        let mut harness = view(VIEW, vm);
        row_button(&harness, "Flute vs Tuba, seed 890").click_secondary();
        harness.run();
        // the menu is open: both have a Rematch
        assert_eq!(harness.query_all_by_role_and_label(Role::Button, "Rematch").count(), 2);
        harness.query_all_by_role_and_label(Role::Button, "Show file").count()
    };
    let (vm, _) = drawers::episodes();
    assert_eq!(offers(vm), 2);
    // its folder was deleted or moved outside the app
    let (mut vm, _) = drawers::episodes();
    let folder = drawers::videos().join("flute_vs_tuba_890");
    vm.library.entries.retain(|e| e.folder != folder);
    assert_eq!(offers(vm), 0);
}

/// Double-clicks the row `words`.
fn double_click(harness: &mut Harness<'_, Slot>, words: &str) {
    let at = row_button(harness, words).rect().center();
    for _ in 0..2 {
        harness.drag_at(at);
        harness.step();
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
    harness.run();
}

fn reopened(harness: &Harness<'_, Slot>) -> bool {
    harness
        .state()
        .log
        .iter()
        .any(|a| matches!(a, Action::ReopenEpisode(_)))
}

#[test]
fn reopen_is_offered_only_for_a_fight_that_can_be_reopened() {
    let _gpu = gpu();
    let newer = "Made by a newer version of the app.";
    let (mut vm, ids) = drawers::episodes();
    let folder = drawers::videos().join("flute_vs_tuba_890");
    vm.library
        .entries
        .iter_mut()
        .find(|e| e.folder == folder)
        .unwrap()
        .problem = Some(newer.to_string());
    let mut harness = view(VIEW, vm);
    // a video with a problem: Reopen held back with the problem as why; Enter and double-click do nothing
    row_button(&harness, "Flute vs Tuba, seed 890").click();
    harness.run();
    assert!(side_button(&harness, "Reopen").accesskit_node().is_disabled());
    assert!(says_why(&mut harness, "Reopen", newer));
    harness.key_press(egui::Key::Enter);
    harness.run();
    double_click(&mut harness, "Flute vs Tuba, seed 890");
    assert!(!reopened(&harness), "{:?}", harness.state().log);
    // a fight not on disk: the same
    harness
        .state_mut()
        .state
        .dispatch(Action::SelectEpisode(EpisodeKey::Fight(0)));
    harness.run();
    assert!(side_button(&harness, "Reopen").accesskit_node().is_disabled());
    assert!(says_why(&mut harness, "Reopen", episodes::REOPEN_NOT_ON_DISK));
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(!reopened(&harness), "{:?}", harness.state().log);
    // a good one reopens
    row_button(&harness, "Tuba vs Euphonium, seed 2207").click();
    harness.run();
    assert!(!side_button(&harness, "Reopen").accesskit_node().is_disabled());
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().log.last(),
        Some(&Action::ReopenEpisode(EpisodeKey::Fight(ids.tuba_euphonium)))
    );
}

#[test]
fn a_missing_output_folder_is_said_with_a_way_out() {
    let _gpu = gpu();
    let (mut vm, _) = drawers::episodes();
    let problem = "The output folder D:\\Videos\\BALLFIGHT is missing.";
    vm.library.problem = Some(problem.to_string());
    let mut harness = view(VIEW_MIN, vm.clone());
    assert!(has(&harness, problem));
    assert!(has(&harness, episodes::FOLDER_ADVICE));
    for label in ["Change folder", "Look again"] {
        let r = harness.get_by_role_and_label(Role::Button, label).rect();
        assert!(r.max.x <= VIEW_MIN.0 - 360.0 && r.max.y <= VIEW_MIN.1, "{label} {r:?}");
    }
    harness.snapshot("episodes_folder_missing_1280x736");
    harness.get_by_role_and_label(Role::Button, "Change folder").click();
    harness.run();
    assert_eq!(harness.state().log, [Action::ChangeFolder]);
    harness.get_by_role_and_label(Role::Button, "Look again").click();
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::RefreshLibrary));
    // with the folder there, neither is offered
    vm.library.problem = None;
    let harness = view(VIEW_MIN, vm);
    assert!(harness.query_by_label("Change folder").is_none());
    assert!(!has(&harness, episodes::FOLDER_ADVICE));
}

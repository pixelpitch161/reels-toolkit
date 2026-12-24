//! The Requests drawer (Task 12).
//!
//! The drawer's body is drawn in a harness the size of its region (810 wide; 836 tall at the reference window, 736
//! at the smallest), with the desk's keys taken first each frame as the app does. What it pushes is logged and
//! dispatched to a state showing the view model.

use bf_app::fixtures::drawers::{self, FETCH_FAILED, LONG_COMMENT, NOW};
use bf_app::screens::{desk, requests};
use bf_app::state::requests::{Clock, RequestFilter};
use bf_app::state::{Action, AppState, ViewModel};
use bf_core::fightfile::Game;
use egui::accesskit::Role;
use egui::{Rect, Ui, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{gpu, wgpu_setup};

/// A drawer's body at the reference window and at the smallest.
pub(crate) const BODY: (f32, f32) = (810.0, 836.0);
pub(crate) const BODY_MIN: (f32, f32) = (810.0, 736.0);

/// What a slot harness keeps: the state it dispatches to and every action pushed, in order.
pub(crate) struct Slot {
    pub state: AppState,
    pub log: Vec<Action>,
}

/// A harness of `size` drawing `draw` each frame over a state showing `vm`: the desk's keys first, then the slot
/// in the whole window; what they push is logged, then dispatched. The time the drawers count from, and the state's
/// clock, is [`NOW`] (13 December 2026, 21:00 UTC: never 1:00 to 6:00 AM in the Americas or in Europe).
pub(crate) fn slot_harness<'a>(
    size: (f32, f32),
    vm: ViewModel,
    draw: impl FnMut(&mut Ui, &ViewModel, &mut Vec<Action>) + 'a,
) -> Harness<'a, Slot> {
    harness_with(size, vm, true, draw)
}

/// As [`slot_harness`], for a view outside the desk (Episodes): the desk's keys are not taken.
pub(crate) fn view_harness<'a>(
    size: (f32, f32),
    vm: ViewModel,
    draw: impl FnMut(&mut Ui, &ViewModel, &mut Vec<Action>) + 'a,
) -> Harness<'a, Slot> {
    harness_with(size, vm, false, draw)
}

fn harness_with<'a>(
    size: (f32, f32),
    vm: ViewModel,
    desk_keys: bool,
    mut draw: impl FnMut(&mut Ui, &ViewModel, &mut Vec<Action>) + 'a,
) -> Harness<'a, Slot> {
    // The state's clock stands at NOW too, never the PC's: the usual run's Start by itself (Every night, from 1:00
    // to 6:00 AM local) would otherwise start a run in the middle of a test run at night.
    let mut state = AppState::showing(vm);
    state.set_clock(Clock::new(|| NOW));
    let slot = Slot { state, log: Vec::new() };
    let mut harness = Harness::builder()
        .with_size(vec2(size.0, size.1))
        .with_pixels_per_point(1.0)
        .with_render_cursor(false)
        // short frames, so two clicks in a row are a double-click
        .with_step_dt(0.05)
        .wgpu_setup(wgpu_setup())
        .with_context_setup(|ctx| {
            bf_app::theme::install(ctx);
            requests::set_now(ctx, NOW);
        })
        .build_ui_state(
            move |ui, slot: &mut Slot| {
                // the drawer's ground, as the desk frame paints it
                let all = ui.ctx().content_rect();
                ui.ctx()
                    .layer_painter(egui::LayerId::background())
                    .rect_filled(all, 0.0, bf_app::theme::PANEL);
                let mut out = Vec::new();
                if desk_keys {
                    desk::keys(ui.ctx(), &slot.state.vm, &mut out);
                }
                draw(ui, &slot.state.vm, &mut out);
                for action in out {
                    slot.log.push(action.clone());
                    slot.state.dispatch(action);
                }
            },
            slot,
        );
    harness.run();
    harness
}

/// The Requests drawer's body at `size`.
fn drawer<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, Slot> {
    slot_harness(size, vm, requests::show)
}

fn has(harness: &Harness<'_, Slot>, text: &str) -> bool {
    harness.query_all_by_label(text).next().is_some()
}

/// The request rows listed, top to bottom, by their accessible names ("Flute vs Tuba, 3 asked").
fn rows(harness: &Harness<'_, Slot>) -> Vec<String> {
    let mut rows: Vec<(String, f32)> = harness
        .query_all_by_role(Role::Button)
        .filter_map(|n| {
            let label = n.accesskit_node().label()?;
            label.contains(" asked").then(|| (label, n.rect().min.y))
        })
        .collect();
    rows.sort_by(|a, b| a.1.total_cmp(&b.1));
    rows.into_iter().map(|(l, _)| l).collect()
}

fn fights(harness: &Harness<'_, Slot>) -> Vec<String> {
    rows(harness)
        .into_iter()
        .map(|l| l.split(", ").next().unwrap().to_string())
        .collect()
}

fn row_named<'t>(harness: &'t Harness<'_, Slot>, fight: &str) -> egui_kittest::Node<'t> {
    let start = format!("{fight}, ");
    harness
        .query_all_by_role(Role::Button)
        .find(|n| {
            n.accesskit_node()
                .label()
                .is_some_and(|l| l.starts_with(&start) && l.contains(" asked"))
        })
        .unwrap_or_else(|| panic!("a row for {fight}"))
}

#[test]
fn requests_list_most_asked_first_with_health() {
    let _gpu = gpu();
    let harness = drawer(BODY, drawers::requests());
    assert!(has(&harness, "Requests"));
    assert!(has(&harness, "Updated 3 hours ago"));
    assert_eq!(
        fights(&harness),
        [
            "French Horn vs Trombone",
            "Flute vs French Horn",
            "Alto Sax vs French Horn",
            "Euphonium vs French Horn",
            "Flute vs Tuba",
            "Alto Sax vs Clarinet",
            "Bari Sax vs Sousaphone",
            "Bari Sax vs Trumpet",
        ],
        "Can make, most asked first"
    );
    assert_eq!(rows(&harness)[0], "French Horn vs Trombone, 4 asked");
    assert!(has(&harness, "Fair · Flute 47% / Tuba 53%"));
    assert!(harness.query_all_by_label_contains("Can't make · ").next().is_some());
    assert!(has(&harness, "Rematch") && has(&harness, "New"));
    assert!(
        has(&harness, "3 asked · last Sun 8 Nov"),
        "Flute vs Tuba's count and date"
    );
    for chip in ["In the app 8", "Not in the app yet 4", "Other ideas 1", "Done 0"] {
        assert!(has(&harness, chip), "{chip}");
    }
    assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
}

/// In a game that has no moves for a request's pair the request is listed as ever, and where its row says how the pair
/// stands it says who is Boxing only. In Boxing it says what it always did.
#[test]
fn a_request_without_moves_says_so_in_its_row() {
    let _gpu = gpu();
    // the request's own game counts, the one its comments ask for, and not the desk's
    let shown = |game| {
        let mut vm = drawers::requests();
        bf_app::seam::sample::boxing_only(vm.roster.as_mut().expect("the sample roster"), &["TUBA"]);
        if game == Game::BarFight {
            let at = drawers::row_of(&vm, "Flute vs Tuba");
            vm.requests.rows[at].asks[0].said.push_str(" in a bar fight");
        }
        drawer(BODY, vm)
    };
    let (boxing, bar_fight) = (shown(Game::Boxing), shown(Game::BarFight));
    assert_eq!(fights(&boxing), fights(&bar_fight));
    let says = |harness: &Harness<'_, Slot>, words: &str| harness.query_all_by_label_contains(words).count();
    let (fair, left_out) = (
        "Fair \u{b7} Flute 47% / Tuba 53%",
        "Can't make \u{b7} Tuba is Boxing only for now.",
    );
    assert_eq!((says(&boxing, fair), says(&boxing, left_out)), (1, 0));
    assert_eq!((says(&bar_fight, fair), says(&bar_fight, left_out)), (0, 1));
}

#[test]
fn filters_and_search() {
    let _gpu = gpu();
    let mut harness = drawer(BODY, drawers::requests());
    harness.get_by_label("Not in the app yet 4").click();
    harness.run();
    assert_eq!(harness.state().log, [Action::FilterRequests(RequestFilter::NotInApp)]);
    assert_eq!(
        fights(&harness),
        [
            "Marimba vs Xylophone",
            "Marimba vs Snare Drum",
            "Bari Sax vs Bass Sax",
            "Cornet vs Trumpet"
        ],
        "names the sample roster lacks"
    );
    assert!(has(&harness, "Not in the app · Marimba"));
    harness.get_by_label("Other ideas 1").click();
    harness.run();
    assert_eq!(fights(&harness), ["Everyone vs the band director"]);
    harness.get_by_label("In the app 8").click();
    harness.run();

    // by a fighter's name
    harness.get_by_label(requests::SEARCH).click();
    harness.run();
    harness.get_by_label(requests::SEARCH).type_text("tuba");
    harness.run();
    assert_eq!(fights(&harness), ["Flute vs Tuba"]);
    assert_eq!(
        harness.state().log.last(),
        Some(&Action::RequestSearch("tuba".to_string()))
    );
    // letters typed into the search never act as the desk's keys
    assert!(
        !harness
            .state()
            .log
            .iter()
            .any(|a| matches!(a, Action::OpenDrawer(_) | Action::NextRequest | Action::StarSelected)),
        "{:?}",
        harness.state().log
    );
    // by a handle, with or without its @
    harness
        .state_mut()
        .state
        .dispatch(Action::RequestSearch("@sample_sousa".to_string()));
    harness.run();
    assert_eq!(fights(&harness), ["Bari Sax vs Sousaphone"]);
    harness
        .state_mut()
        .state
        .dispatch(Action::RequestSearch("slide.king".to_string()));
    harness.run();
    assert_eq!(fights(&harness), ["French Horn vs Trombone"]);
    harness
        .state_mut()
        .state
        .dispatch(Action::RequestSearch("kazoo".to_string()));
    harness.run();
    assert!(fights(&harness).is_empty());
    assert!(has(&harness, "No request matches \"kazoo\"."));
}

#[test]
fn enter_starts_the_selected_request() {
    let _gpu = gpu();
    let mut harness = drawer(BODY, drawers::requests());
    let flute_tuba = drawers::row_of(&harness.state().state.vm, "Flute vs Tuba");
    row_named(&harness, "Flute vs Tuba").click();
    harness.run();
    assert_eq!(harness.state().log, [Action::SelectRequest(flute_tuba)]);
    // the open row shows each ask, the pick and the button
    assert!(has(
        &harness,
        "@sample_tubatime (TT): Tuba flattens the flute this time · picks Tuba"
    ));
    assert!(has(&harness, "@sample_windy (TT): flute vs tuba part 2"));
    assert!(has(&harness, "Make this fight"));
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().log,
        [Action::SelectRequest(flute_tuba), Action::StartRequest(flute_tuba)]
    );
    let vm = &harness.state().state.vm;
    assert_eq!(vm.draft.fighters, ["FLUTE".to_string(), "TUBA".to_string()]);
    assert_eq!(vm.draft.request.fight.as_deref(), Some("Flute vs Tuba"));
}

#[test]
fn make_this_fight_starts_it_too() {
    let _gpu = gpu();
    let mut harness = drawer(BODY, drawers::requests_open("Alto Sax vs Clarinet"));
    let i = drawers::row_of(&harness.state().state.vm, "Alto Sax vs Clarinet");
    harness.get_by_label("Make this fight").click();
    harness.run();
    assert_eq!(harness.state().log, [Action::StartRequest(i)]);
}

/// A request whose comments ask for a bar fight says so: the tag, its health in that game, and "Make this Bar Fight" with
/// the Enter cap, which turns the desk to it; "Make it Boxing" beside it. A game that leaves one of the two out is off.
#[test]
fn a_request_for_a_bar_fight_is_made_as_one() {
    let _gpu = gpu();
    let pair = "Alto Sax vs Clarinet";
    let open = |fight: &str| {
        let mut vm = drawers::requests_open(fight);
        let i = drawers::row_of(&vm, fight);
        vm.requests.rows[i].asks[0].said = "do a BAR-FIGHT with these two".to_string();
        (i, vm)
    };
    let (i, vm) = open(pair);
    let mut harness = drawer(BODY, vm);
    assert!(has(&harness, "Bar Fight") && has(&harness, "Bar Fight: Not checked yet"));
    let first = harness.get_by_label("Make this Bar Fight").rect();
    assert!(first.max.x < harness.get_by_label("Make it Boxing").rect().min.x);
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(harness.state().log, [Action::StartRequest(i)]);
    assert_eq!(harness.state().state.vm.draft.game, Game::BarFight);
    // the same pair in boxing, whatever they ask for
    let (i, vm) = open(pair);
    let mut harness = drawer(BODY, vm);
    harness.get_by_label("Make it Boxing").click();
    harness.run();
    assert_eq!(harness.state().log, [Action::StartRequestIn(i, Game::Boxing)]);
    assert_eq!(harness.state().state.vm.draft.game, Game::Boxing);
    // without moves for one of the two the game is off, and the line says who is left out
    let (_, mut vm) = open(pair);
    bf_app::seam::sample::boxing_only(vm.roster.as_mut().expect("the sample roster"), &["CLARINET"]);
    let harness = drawer(BODY, vm);
    let make = harness.get_by_label("Make this Bar Fight");
    assert!(make.accesskit_node().is_disabled());
    assert!(has(
        &harness,
        "Bar Fight: Can't make · Clarinet is Boxing only for now."
    ));
    assert!(!harness.get_by_label("Make it Boxing").accesskit_node().is_disabled());
}

#[test]
fn dragging_a_row_onto_the_desk_starts_it() {
    let _gpu = gpu();
    // the recipe column (330 wide) beside the drawer's body
    let drop = Rect::from_min_size(pos2(0.0, 0.0), vec2(330.0, BODY.1));
    let mut harness = slot_harness((330.0 + BODY.0, BODY.1), drawers::requests(), move |ui, vm, out| {
        let body = Rect::from_min_size(pos2(330.0, 0.0), vec2(BODY.0, BODY.1));
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| requests::show(ui, vm, out));
        requests::take_dropped_request(ui, drop, out);
    });
    let i = drawers::row_of(&harness.state().state.vm, "Bari Sax vs Trumpet");
    let from = row_named(&harness, "Bari Sax vs Trumpet").rect().center();
    harness.hover_at(from);
    harness.run();
    harness.drag_at(from);
    harness.run();
    for step in 1..=6 {
        harness.hover_at(pos2(from.x - 100.0 * step as f32, from.y));
        harness.run();
    }
    let to = pos2(150.0, 300.0);
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();
    assert_eq!(harness.state().log, [Action::StartRequest(i)]);

    // a drop back on the drawer starts nothing
    let mut harness = slot_harness((330.0 + BODY.0, BODY.1), drawers::requests(), move |ui, vm, out| {
        let body = Rect::from_min_size(pos2(330.0, 0.0), vec2(BODY.0, BODY.1));
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| requests::show(ui, vm, out));
        requests::take_dropped_request(ui, drop, out);
    });
    let from = row_named(&harness, "Bari Sax vs Trumpet").rect().center();
    harness.drag_at(from);
    harness.run();
    let to = pos2(from.x, from.y - 200.0);
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();
    assert!(
        !harness.state().log.iter().any(|a| matches!(a, Action::StartRequest(_))),
        "{:?}",
        harness.state().log
    );
}

#[test]
fn a_long_comment_wraps_at_the_smallest_window() {
    let _gpu = gpu();
    let harness = drawer(BODY_MIN, drawers::requests_long_comment());
    let words = format!("@sample_tubatime (TT): {LONG_COMMENT} · picks Tuba");
    let comment = harness.get_by_label(&words).rect();
    assert!(comment.max.x <= BODY_MIN.0, "{comment:?}");
    assert!(comment.height() > 30.0, "it wraps onto more lines: {comment:?}");
    for words in ["Make this fight", "Make it a Bar Fight"] {
        let make = harness.get_by_label(words).rect();
        assert!(
            make.max.x <= BODY_MIN.0 && make.max.y <= BODY_MIN.1,
            "{words}: {make:?}"
        );
    }
}

#[test]
fn done_requests_leave_the_list() {
    let _gpu = gpu();
    let mut harness = drawer(BODY, drawers::requests_done());
    assert!(!fights(&harness).contains(&"Flute vs Tuba".to_string()));
    assert!(has(&harness, "In the app 7") && has(&harness, "Done 1"));
    // a made request stays until its video is ticked Uploaded, and says Made
    assert!(fights(&harness).contains(&"Alto Sax vs Clarinet".to_string()));
    assert!(has(&harness, "Made"));
    harness.get_by_label("Done 1").click();
    harness.run();
    assert_eq!(fights(&harness), ["Flute vs Tuba"]);
    assert!(has(&harness, "Done"));
}

#[test]
fn the_problem_line_shows_the_last_copys_age() {
    let _gpu = gpu();
    let harness = drawer(BODY, drawers::requests_failed());
    assert!(has(
        &harness,
        &format!("{FETCH_FAILED} The list shown was fetched 3 hours ago.")
    ));
    assert_eq!(fights(&harness).len(), 8, "the last good copy is still listed");
    let mut fresh = drawers::requests();
    fresh.requests.fetched = None;
    fresh.requests.rows.clear();
    let harness = drawer(BODY, fresh);
    assert!(has(&harness, "Not fetched yet"));
}

#[test]
fn refresh_asks_for_the_list() {
    let _gpu = gpu();
    let mut harness = drawer(BODY, drawers::requests());
    harness.get_by_label("Refresh").click();
    harness.run();
    assert_eq!(harness.state().log, [Action::RefreshRequests]);
}

#[test]
fn requests_drawer_matches() {
    let _gpu = gpu();
    let mut harness = drawer(BODY, drawers::requests_open("Flute vs Tuba"));
    harness.snapshot("requests_drawer_810x836");
}

//! The desk frame, toolbar and keys (Task 8): the regions at their measurements, the toolbar's names and counts, the
//! status bar, the drawer and its scrim, and the keys through the real state.
//!
//! The desk is drawn by its own harness ([`harness`]): each frame runs `desk::keys`, draws `desk::show` over the whole
//! window and dispatches what they pushed to an `AppState`, as the app does (Task 16), without the app's engine,
//! player and log. Timeline tests (Task 11) draw the desk through it too.

use std::sync::Arc;

use bf_app::fixtures::desk as fixture;
use bf_app::model::View;
use bf_app::model::desk::{Drawer, RecipeRow};
use bf_app::model::requests::{Pair, RequestState, state_of};
use bf_app::model::shortlist::SearchState;
use bf_app::model::take::Frame;
use bf_app::screens::desk::{self, DeskLayout};
use bf_app::state::post::to_post;
use bf_app::state::{Action, AppState, ViewModel};
use egui::accesskit::{Role, Toggled};
use egui::{Event, Id, Key, Modifiers, PointerButton, Rect, TextureHandle, Ui, UiBuilder, pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{MIN, REF, gpu, wgpu_setup};

/// What the desk harness holds between frames.
pub(crate) struct Desk {
    pub state: AppState,
    /// Where the regions were drawn in the last frame.
    pub layout: Option<DeskLayout>,
    /// Every action the desk pushed, in order.
    pub log: Vec<Action>,
    /// A picture to show on the stage, uploaded on the next frame.
    pub picture: Option<Frame>,
    texture: Option<TextureHandle>,
}

/// The desk showing `vm` in a window of `size`, as the app will draw it: one pixel per point, the theme installed.
pub(crate) fn harness<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, Desk> {
    let desk = Desk {
        state: AppState::showing(vm),
        layout: None,
        log: Vec::new(),
        picture: None,
        texture: None,
    };
    Harness::builder()
        .with_size(egui::Vec2::new(size.0, size.1))
        .with_pixels_per_point(1.0)
        .with_render_cursor(false)
        .wgpu_setup(wgpu_setup())
        .with_context_setup(bf_app::theme::install)
        .build_ui_state(frame, desk)
}

/// One frame: the keys, the desk over the whole window (not inside the harness's margin), then each action
/// dispatched in order.
fn frame(ui: &mut Ui, desk: &mut Desk) {
    let ctx = ui.ctx().clone();
    if let Some(frame) = desk.picture.take() {
        let image = egui::ColorImage::from_rgb([frame.w as usize, frame.h as usize], &frame.rgb);
        desk.texture = Some(ctx.load_texture("desk preview", image, egui::TextureOptions::NEAREST));
    }
    let mut root = Ui::new(
        ctx.clone(),
        Id::unique("desk root"),
        UiBuilder::new().max_rect(ctx.content_rect()),
    );
    let mut out = Vec::new();
    desk::keys(&ctx, &desk.state.vm, &mut out);
    let layout = desk::show(
        &mut root,
        &desk.state.vm,
        None,
        desk.texture.as_ref(),
        [None, None, None],
        &mut out,
    );
    for action in out {
        desk.state.dispatch(action.clone());
        desk.log.push(action);
    }
    desk.layout = Some(layout);
}

/// The regions of the last frame.
pub(crate) fn layout(harness: &Harness<'_, Desk>) -> DeskLayout {
    harness.state().layout.expect("a frame was drawn")
}

/// A plain picture of one colour, 360 x 640.
pub(crate) fn plain(value: u8) -> Frame {
    Frame {
        w: 360,
        h: 640,
        rgb: Arc::from(vec![value; 360 * 640 * 3]),
    }
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(pos2(x0, y0), pos2(x1, y1))
}

fn press(harness: &mut Harness<'_, Desk>, key: Key) {
    harness.key_press(key);
    harness.run();
}

/// The open requests whose pair is in the app, counted from the model's own functions.
fn open_requests(vm: &ViewModel) -> usize {
    vm.requests
        .rows
        .iter()
        .filter(|row| matches!(&row.pair, Pair::Fighters(p) if p[0] != p[1]))
        .filter(|row| state_of(row, &vm.history) == RequestState::Open)
        .count()
}

#[test]
fn the_desk_has_the_reference_measurements() {
    let _gpu = gpu();
    let mut harness = harness(REF, fixture::with_take());
    harness.state_mut().picture = Some(plain(200));
    harness.run();
    let l = layout(&harness);
    assert_eq!(l.toolbar, rect(0.0, 0.0, 1440.0, 40.0));
    assert_eq!(l.recipe, rect(0.0, 40.0, 330.0, 876.0));
    assert_eq!(l.stage, rect(330.0, 40.0, 770.0, 696.0));
    assert_eq!(l.right, rect(770.0, 40.0, 1440.0, 696.0));
    assert_eq!(l.timeline, rect(330.0, 696.0, 1440.0, 876.0));
    assert_eq!(l.status, rect(0.0, 876.0, 1440.0, 900.0));
    assert_eq!(l.drawer, None);
    let video = harness.get_by_label("Preview").rect();
    assert!(l.stage.contains_rect(video), "{video:?}");
    assert!((video.width() - 338.0).abs() <= 1.0, "{video:?}");
    assert!((video.height() - 600.0).abs() <= 1.0, "{video:?}");

    // The drawer: 810 wide over the right panel, from the toolbar to the status bar.
    harness.state_mut().state.dispatch(Action::OpenDrawer(Drawer::Requests));
    harness.run();
    assert_eq!(layout(&harness).drawer, Some(rect(630.0, 40.0, 1440.0, 876.0)));
}

#[test]
fn the_desk_at_the_smallest_window() {
    let _gpu = gpu();
    let mut vm = fixture::with_take();
    vm.desk.drawer = Some(Drawer::Requests);
    let mut harness = harness(MIN, vm);
    harness.run();
    harness.run();
    let l = layout(&harness);
    assert_eq!(l.recipe, rect(0.0, 40.0, 330.0, 776.0));
    assert_eq!((l.stage.min.x, l.stage.width()), (330.0, 440.0));
    assert!(l.right.width() >= 500.0, "{:?}", l.right);
    assert_eq!(l.right.max.x, 1280.0);
    assert_eq!(l.timeline.height(), 180.0);
    let drawer = l.drawer.expect("the drawer is open");
    assert_eq!(drawer, rect(470.0, 40.0, 1280.0, 776.0));
    let window = rect(0.0, 0.0, 1280.0, 800.0);
    let vm = &harness.state().state.vm;
    let counts = [
        format!("Requests {}", open_requests(vm)),
        format!("To post {}", to_post(&vm.history, &vm.library.entries).len()),
        format!("Queue {}", 0),
    ];
    for name in [
        "Desk",
        "Episodes",
        "Settings",
        "Play",
        "Highlights",
        "Theatre",
        "Loop",
        "Safe zone",
    ]
    .into_iter()
    .chain(counts.iter().map(String::as_str))
    {
        let at = harness
            .query_all_by_label(name)
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .unwrap_or_else(|| panic!("the {name} button"))
            .rect();
        assert!(window.contains_rect(at), "{name} at {at:?}");
    }
}

#[test]
fn the_toolbar_names() {
    let _gpu = gpu();
    let mut vm = fixture::vm();
    vm.balance.running = Some((1, 4));
    let mut harness = harness(REF, vm);
    harness.run();
    let vm = harness.state().state.vm.clone();
    let requests = format!("Requests {}", open_requests(&vm));
    let to_post = format!("To post {}", to_post(&vm.history, &vm.library.entries).len());
    let (rendering, waiting) = vm.queue.counts();
    let queue = format!("Queue {}", rendering + waiting);
    assert!(open_requests(&vm) > 0, "the sample list has requests the app can make");
    let toolbar = layout(&harness).toolbar;
    for name in [
        "BALLFIGHT Studio",
        "Desk",
        "Episodes",
        "Settings",
        &requests,
        &to_post,
        &queue,
        "Balancing",
    ] {
        let at = harness.get_by_label(name).rect();
        assert!(toolbar.contains_rect(at), "{name} at {at:?}");
    }
    assert_eq!(
        harness.get_by_label("Desk").accesskit_node().toggled(),
        Some(Toggled::True)
    );
    // The status bar: the status words on the left, the health checks on the right.
    let status = layout(&harness).status;
    let health = harness.get_by_label("Request health: 8 of 8 checked").rect();
    assert!(status.contains_rect(health) && health.max.x > 1300.0, "{health:?}");

    // The tabs go to their views, each drawn under the same toolbar, the open one inverted; "Requests" from
    // Settings opens its drawer on the desk.
    for (name, view) in [
        ("Episodes", View::Episodes),
        ("Settings", View::Settings),
        ("Desk", View::Desk),
    ] {
        harness.get_by_role_and_label(Role::Button, name).click();
        harness.run();
        assert_eq!(harness.state().state.vm.view, view);
        assert_eq!(
            harness
                .get_by_role_and_label(Role::Button, name)
                .accesskit_node()
                .toggled(),
            Some(Toggled::True),
            "{name}"
        );
        let l = layout(&harness);
        assert_eq!(l.workspace == Rect::NOTHING, view == View::Desk, "{name}");
        assert_eq!(l.recipe == Rect::NOTHING, view != View::Desk, "{name}");
    }
    harness.get_by_role_and_label(Role::Button, "Settings").click();
    harness.run();
    assert_eq!(layout(&harness).workspace, rect(0.0, 40.0, 1440.0, 876.0));
    harness.get_by_label(&requests).click();
    harness.run();
    assert_eq!(
        harness.state().log,
        [
            Action::Go(View::Episodes),
            Action::Go(View::Settings),
            Action::Go(View::Desk),
            Action::Go(View::Settings),
            Action::OpenDrawer(Drawer::Requests),
        ]
    );
    let vm = &harness.state().state.vm;
    assert_eq!((vm.view, vm.desk.drawer), (View::Desk, Some(Drawer::Requests)));
}

#[test]
fn the_background_line_says_what_runs() {
    let _gpu = gpu();
    let mut vm = fixture::vm();
    vm.shortlist.state = SearchState::Searching;
    vm.shortlist.checked = 612;
    vm.shortlist.fits_total = 41;
    vm.health.running = Some(["FLUTE".to_string(), "TUBA".to_string()]);
    vm.health.done = 2;
    vm.health.total = 75;
    let mut harness = harness(REF, vm);
    harness.run();
    let line = "Searching 612 checked · 41 fit · Checking request health 3 of 75";
    let at = harness.get_by_label(line).rect();
    assert!(layout(&harness).toolbar.contains_rect(at), "{at:?}");
    assert!(harness.query_by_label("Request health: 2 of 75 checked").is_some());
}

#[test]
fn letter_keys_open_drawers_and_esc_closes() {
    let _gpu = gpu();
    let mut harness = harness(REF, fixture::with_take());
    harness.run();
    let drawer = |h: &Harness<'_, Desk>| h.state().state.vm.desk.drawer;
    press(&mut harness, Key::R);
    assert_eq!(drawer(&harness), Some(Drawer::Requests));
    harness.run();
    assert!(layout(&harness).drawer.is_some());
    press(&mut harness, Key::P);
    assert_eq!(drawer(&harness), Some(Drawer::ToPost));
    press(&mut harness, Key::P);
    assert_eq!(drawer(&harness), None, "a drawer's key closes it");
    press(&mut harness, Key::Q);
    assert_eq!(drawer(&harness), Some(Drawer::Queue));
    press(&mut harness, Key::Escape);
    assert_eq!(drawer(&harness), None);
    harness.run();
    assert_eq!(layout(&harness).drawer, None);

    // A click on the scrim closes the drawer; a click inside the drawer does not.
    press(&mut harness, Key::R);
    harness.run();
    let inside = layout(&harness).drawer.expect("open").center();
    for (at, open) in [(inside, true), (pos2(450.0, 300.0), false)] {
        harness.event(Event::PointerMoved(at));
        for pressed in [true, false] {
            harness.event(Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            harness.run();
        }
        assert_eq!(drawer(&harness).is_some(), open, "a click at {at:?}");
    }
    assert!(harness.state().log.contains(&Action::CloseDrawer));
}

#[test]
fn letter_keys_type_into_a_focused_field() {
    let _gpu = gpu();
    let mut vm = fixture::with_take();
    vm.desk.drawer = Some(Drawer::Requests);
    vm.requests.selected = Some(2);
    let draft = vm.draft.clone();
    let mut harness = harness(REF, vm);
    harness.run();
    harness.get_by_label("Search requests").focus();
    harness.run();
    for (key, letter) in [
        (Key::R, "r"),
        (Key::P, "p"),
        (Key::Q, "q"),
        (Key::H, "h"),
        (Key::F, "f"),
        (Key::S, "s"),
        (Key::N, "n"),
    ] {
        harness.key_press(key);
        harness.event(Event::Text(letter.to_string()));
        harness.run();
    }
    harness.key_press(Key::Enter);
    harness.run();
    let desk = harness.state();
    let vm = &desk.state.vm;
    assert_eq!(vm.requests.search, "rpqhfsn");
    assert!(
        desk.log.iter().all(|a| matches!(a, Action::RequestSearch(_))),
        "only the search changed: {:?}",
        desk.log
    );
    assert_eq!(vm.desk.drawer, Some(Drawer::Requests));
    assert!(vm.desk.stars.is_empty());
    assert!(!vm.desk.theatre);
    assert!(!vm.transport.highlights);
    assert_eq!(vm.draft, draft, "no request started");
}

#[test]
fn dragging_a_request_onto_the_recipe_starts_it() {
    let _gpu = gpu();
    let mut vm = fixture::vm();
    vm.desk.drawer = Some(Drawer::Requests);
    let fight = "Bari Sax vs Trumpet";
    let i = vm
        .requests
        .rows
        .iter()
        .position(|r| r.fight == fight)
        .expect("the sample list has it");
    let mut harness = harness(REF, vm);
    harness.run();
    let from = harness
        .query_all_by_role(egui::accesskit::Role::Button)
        .find(|n| {
            n.accesskit_node()
                .label()
                .is_some_and(|l| l.starts_with(&format!("{fight}, ")) && l.contains(" asked"))
        })
        .expect("its row")
        .rect()
        .center();
    harness.hover_at(from);
    harness.run();
    harness.drag_at(from);
    harness.run();
    let to = layout(&harness).recipe.center();
    for step in 1..=8 {
        harness.hover_at(from + (to - from) * (step as f32 / 8.0));
        harness.run();
    }
    harness.drop_at(to);
    harness.run();
    assert!(
        harness.state().log.contains(&Action::StartRequest(i)),
        "{:?}",
        harness.state().log
    );
    let request = &harness.state().state.vm.draft.request;
    assert_eq!(
        request.fight,
        Some(fight.to_string()),
        "the drawer's request was started"
    );
}

#[test]
fn f_and_esc_toggle_theatre() {
    let _gpu = gpu();
    let mut harness = harness(REF, fixture::with_take());
    harness.run();
    let theatre = |h: &Harness<'_, Desk>| h.state().state.vm.desk.theatre;
    press(&mut harness, Key::F);
    assert!(theatre(&harness));
    harness.run();
    assert_eq!(layout(&harness).stage.width(), 1440.0);
    press(&mut harness, Key::F);
    assert!(!theatre(&harness));
    press(&mut harness, Key::F);
    press(&mut harness, Key::Escape);
    assert!(!theatre(&harness));

    // Esc closes the drawer first, then leaves Theatre.
    press(&mut harness, Key::F);
    press(&mut harness, Key::Q);
    press(&mut harness, Key::Escape);
    let vm = &harness.state().state.vm;
    assert_eq!((vm.desk.drawer, vm.desk.theatre), (None, true));
    press(&mut harness, Key::Escape);
    assert!(!theatre(&harness));
    harness.run();
    assert_eq!(layout(&harness).stage.width(), 440.0);
}

#[test]
fn the_right_panel_and_the_recipe_call_their_slots() {
    // The slots are drawn inside the regions the frame gives them: an open row stays open, More and the roster
    // replace the cards, and nothing in the frame panics with any of them.
    let _gpu = gpu();
    for right in [
        bf_app::model::desk::RightPanel::Cards,
        bf_app::model::desk::RightPanel::Roster { side: 1 },
        bf_app::model::desk::RightPanel::More(RecipeRow::Balance),
    ] {
        for drawer in [None, Some(Drawer::Requests), Some(Drawer::ToPost), Some(Drawer::Queue)] {
            let mut vm = fixture::with_take();
            vm.desk.right = right;
            vm.desk.drawer = drawer;
            let mut harness = harness(REF, vm);
            harness.run();
            assert_eq!(layout(&harness).right, rect(770.0, 40.0, 1440.0, 696.0));
            assert_eq!(layout(&harness).drawer.is_some(), drawer.is_some());
        }
    }
}

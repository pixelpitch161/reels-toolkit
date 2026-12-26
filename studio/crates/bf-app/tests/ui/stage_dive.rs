//! Stage Dive's desk on the screen: the Match row, and the setup sheet's pages clicked, dragged and painted through the
//! real state; then their pictures at the smallest window and at the reference one.

use bf_app::app::BfApp;
use bf_app::fixtures::dive;
use bf_app::model::desk::SheetPage;
use bf_app::model::draft::{DiveDraft, Start};
use bf_app::model::stages::StageChoice;
use bf_app::state::ViewModel;
use bf_app::state::match_sheet::MatchAction;
use bf_app::state::{Action, AppState};
use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{MIN, REF, app_harness, gpu};

/// The app showing `vm`, settled.
fn showing<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, BfApp> {
    let mut harness = app_harness(size, move |cc| BfApp::showing(cc, vm));
    harness.run();
    harness
}

fn draft<'a>(harness: &'a Harness<'_, BfApp>) -> &'a DiveDraft {
    &harness.state().state.vm.draft.dive
}

/// The open page of the sheet.
fn page<'a>(harness: &'a Harness<'_, BfApp>) -> Option<&'a SheetPage> {
    harness.state().state.vm.desk.sheet.as_ref().map(|sheet| &sheet.page)
}

/// The button named `name`.
fn button(harness: &Harness<'_, BfApp>, name: &str) -> Rect {
    (harness
        .query_all_by_label(name)
        .find(|n| n.accesskit_node().role() == Role::Button))
    .unwrap_or_else(|| panic!("the button {name:?}"))
    .rect()
}

fn click(harness: &mut Harness<'_, BfApp>, name: &str) {
    let at = button(harness, name).center();
    drag(harness, &[at]);
}

/// The button of the mouse goes down on the first of `way`, the pointer comes over the rest, and it is let go on the last.
fn drag(harness: &mut Harness<'_, BfApp>, way: &[Pos2]) {
    let mouse = |harness: &mut Harness<'_, BfApp>, pos: Pos2, pressed: bool| {
        harness.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    };
    harness.event(Event::PointerMoved(way[0]));
    harness.run();
    mouse(harness, way[0], true);
    for &at in &way[1..] {
        harness.event(Event::PointerMoved(at));
        harness.run();
    }
    mouse(harness, way[way.len() - 1], false);
}

/// The Match row's one line says what is fought and where; a click opens the sheet, and Done or a click beside it closes
/// it again.
#[test]
fn the_match_row_opens_the_sheet() {
    let _gpu = gpu();
    let mut harness = showing(MIN, dive::vm());
    assert!(page(&harness).is_none());
    let line = "Teams 3 v 3 · Twin islands";
    assert!(harness.query_all_by_label_contains(line).next().is_some(), "{line}");
    click(&mut harness, "Match");
    assert_eq!(page(&harness), Some(&SheetPage::Fight));
    click(&mut harness, "Done");
    assert!(page(&harness).is_none());
    click(&mut harness, "Match");
    assert!(page(&harness).is_some());
    drag(&mut harness, &[Pos2::new(10.0, 400.0)]);
    assert!(page(&harness).is_none(), "a click beside the sheet is Done");
}

/// On the big map a fighter goes to the square it is let go on, two change places, and a gap or the crowd is refused.
#[test]
fn a_fighter_is_dragged_square_to_square() {
    let _gpu = gpu();
    let mut state = AppState::showing(dive::vm());
    state.dispatch(Action::Match(MatchAction::Open));
    let mut harness = showing(MIN, state.vm);
    let squares = draft(&harness).places().expect("everybody has a square");
    let map = harness
        .get_by_label("The stage, 4 by 10: drag a fighter to move it")
        .rect();
    let at = |spot: usize, name: &str| {
        let [c, r] = squares[spot];
        format!("{name}, column {}, row {}", c + 1, r + 1)
    };
    let from = button(&harness, &at(0, "Flute"));
    let cell = from.width();
    let square = |c: f32, r: f32| {
        let [c0, r0] = squares[0].map(f32::from);
        from.center() + vec2(c - c0, r - r0) * cell
    };
    assert!(map.contains_rect(from) && cell > 30.0, "{from:?}");

    // the gap between the bridges, then the crowd beside the stage
    for to in [square(1.0, 4.0), square(-1.0, 1.0)] {
        drag(
            &mut harness,
            &[square(f32::from(squares[0][0]), f32::from(squares[0][1])), to],
        );
        assert_eq!(draft(&harness).places().as_ref(), Some(&squares), "let go at {to:?}");
        assert_eq!(draft(&harness).start, Start::Line);
    }
    let free = (0..4u8)
        .find(|&c| !squares.contains(&[c, 0]))
        .expect("a free square in the back row");
    drag(&mut harness, &[from.center(), square(f32::from(free), 0.0)]);
    let now = draft(&harness).places().unwrap();
    assert_eq!((now[0], &now[1..]), ([free, 0], &squares[1..]));
    assert_eq!(draft(&harness).start, Start::Hand);
    // on another fighter: the two change places
    let [c, r] = now[1].map(f32::from);
    drag(&mut harness, &[square(f32::from(free), 0.0), square(c, r)]);
    let swapped = draft(&harness).places().unwrap();
    assert_eq!((swapped[0], swapped[1]), (now[1], now[0]));
}

/// The roster in the map's place: a fighter without moves here is greyed out and can't be picked, any other goes on the
/// spot.
#[test]
fn the_roster_greys_out_who_has_no_moves() {
    let _gpu = gpu();
    let mut harness = showing(MIN, dive::picker());
    let everyone = |h: &Harness<'_, BfApp>| draft(h).everyone(&h.state().state.vm.draft.fighters);
    let before = everyone(&harness);
    for name in ["Sousaphone", "Ukulele", "Turntables"] {
        let chip = harness.get_by_label(name);
        assert!(chip.accesskit_node().is_disabled(), "{name}");
        let at = chip.rect().center();
        drag(&mut harness, &[at]);
        assert_eq!(everyone(&harness), before, "{name}");
    }
    click(&mut harness, "Harp");
    assert_eq!(everyone(&harness)[5], "HARP");
    let sheet = harness
        .state()
        .state
        .vm
        .desk
        .sheet
        .clone()
        .expect("the sheet stays open");
    assert_eq!(sheet.picking, None, "the map is back");
}

/// The menu: a click puts the fight on a stage; one that is too small for the fight can't be picked.
#[test]
fn a_click_puts_the_fight_on_a_stage() {
    let _gpu = gpu();
    let mut harness = showing(MIN, dive::stages());
    let on = |h: &Harness<'_, BfApp>| draft(h).stage.name().to_string();
    for small in ["The club", "Tiny"] {
        let card = button(&harness, small);
        drag(&mut harness, &[card.left_top() + vec2(30.0, 30.0)]);
        assert_eq!(on(&harness), "The big field", "{small}");
        assert!(matches!(page(&harness), Some(SheetPage::Stages(_))));
    }
    click(&mut harness, "The pit");
    assert_eq!(
        (on(&harness).as_str(), page(&harness)),
        ("The pit", Some(&SheetPage::Fight))
    );
}

/// The brush paints what it comes over, and the same on the other half, here front and back. Save puts the fight on the
/// stage.
#[test]
fn the_brush_paints_both_halves() {
    let _gpu = gpu();
    let mut harness = showing(MIN, dive::builder());
    let built = |h: &Harness<'_, BfApp>| match page(h) {
        Some(SheetPage::Builder(b)) => b.map().rows().to_vec(),
        other => panic!("{other:?}"),
    };
    let before = built(&harness);
    let canvas = harness
        .query_all_by(|n| n.role() == Role::Canvas)
        .next()
        .expect("the canvas")
        .rect();
    // a stroke beside the front island's left edge
    let from = canvas.center() + vec2(-canvas.width() * 0.2, canvas.height() * 0.3);
    drag(&mut harness, &[from, from + vec2(0.0, 20.0), from + vec2(0.0, 40.0)]);
    let after = built(&harness);
    assert_ne!(before, after);
    assert!(after.iter().eq(after.iter().rev()), "{after:?}");
    click(&mut harness, "Save");
    assert_eq!(draft(&harness).stage.name(), "Three steps");
    assert!(harness.state().state.vm.stages.get("Three steps").is_some());
}

/// What is wrong with the match shows on the desk with the stage where it works, one click away.
#[test]
fn the_desk_offers_a_stage_where_it_works() {
    let _gpu = gpu();
    let mut harness = showing(MIN, dive::unfair());
    click(&mut harness, "Use the big field");
    assert_eq!(draft(&harness).stage, StageChoice::of_key("field"));
}

#[test]
fn the_desk_matches() {
    let _gpu = gpu();
    showing(REF, dive::vm()).snapshot("dive_desk_1440x900");
}

#[test]
fn the_sheet_matches() {
    let _gpu = gpu();
    showing(REF, dive::teams()).snapshot("dive_sheet_1440x900");
}

#[test]
fn the_sheet_matches_at_1280x800() {
    let _gpu = gpu();
    showing(MIN, dive::teams()).snapshot("dive_sheet_1280x800");
}

#[test]
fn the_roster_matches_at_1280x800() {
    let _gpu = gpu();
    showing(MIN, dive::picker()).snapshot("dive_roster_1280x800");
}

#[test]
fn the_stage_menu_matches_at_1280x800() {
    let _gpu = gpu();
    showing(MIN, dive::stages()).snapshot("dive_stages_1280x800");
}

#[test]
fn the_stage_builder_matches_at_1280x800() {
    let _gpu = gpu();
    showing(MIN, dive::builder()).snapshot("dive_builder_1280x800");
}

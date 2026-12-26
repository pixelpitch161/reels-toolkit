//! Every view at the smallest window, 1280 x 800 (Review Focus 5): the desk with each recipe row open, each drawer, each
//! page of Stage Dive's setup sheet, Episodes and Settings; every control named, none outside the window unless it sits
//! in a scroll area, "Add to queue" inside the window wherever the recipe shows, and pictures of Episodes and Settings.

use bf_app::app::BfApp;
use bf_app::fixtures::{desk, dive, drawers, recipe, settings};
use bf_app::model::View;
use bf_app::model::desk::{Drawer, RecipeRow};
use bf_app::seam::sample;
use bf_app::state::ViewModel;
use egui::Rect;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{MIN, app_harness, gpu};

/// Every view: its name, the fixture, the primary buttons that must be in the window, and whether the stage shows
/// the VS title card.
fn screens() -> Vec<(String, ViewModel, &'static [&'static str], bool)> {
    let mut all = Vec::new();
    let mut none = desk::with_take();
    none.desk.open = None;
    all.push(("desk".to_string(), none, &["Add to queue"][..], false));
    for game in bf_app::model::draft::GAMES {
        for &row in RecipeRow::rows(game) {
            let mut vm = desk::with_take();
            vm.draft.game = game;
            vm.desk.open = Some(row);
            let name = format!("desk ({}), {} open", bf_app::model::draft::game_name(game), row.name());
            all.push((name, vm, &["Add to queue"][..], false));
        }
    }
    let mut more = desk::with_take();
    more.desk.right = bf_app::model::desk::RightPanel::More(RecipeRow::Balance);
    all.push(("desk, Balance's More".to_string(), more, &[][..], false));
    all.push((
        "Requests".to_string(),
        drawers::requests_open("Flute vs Tuba"),
        &["Make this fight"][..],
        true,
    ));
    all.push(("To post".to_string(), drawers::to_post().0, &[][..], true));
    let mut queue = recipe::queue();
    queue.desk.drawer = Some(Drawer::Queue);
    all.push(("Queue".to_string(), queue, &[][..], true));
    let pages: [(&str, ViewModel, &'static [&'static str]); 6] = [
        ("the match", dive::teams(), &["Done"]),
        ("a Free For All", dive::free_for_all(), &["Done"]),
        ("the roster", dive::picker(), &["Done", "Cancel"]),
        ("the stage menu", dive::stages(), &["Back"]),
        ("the stage builder", dive::builder(), &["Save", "Back"]),
        ("a match that isn't fair", dive::unfair(), &["Use the big field"]),
    ];
    for (name, vm, primaries) in pages {
        all.push((format!("Stage Dive, {name}"), vm, primaries, false));
    }
    all.push(("episodes".to_string(), episodes(), &[][..], false));
    all.push(("settings".to_string(), settings::vm(), &[][..], false));
    all
}

/// Episodes on its fixture.
fn episodes() -> ViewModel {
    let mut vm = drawers::episodes().0;
    vm.view = View::Episodes;
    vm
}

/// The app showing `vm` at the smallest window, settled, with the title card on the stage when `card`.
fn showing<'a>(vm: ViewModel, card: bool) -> Harness<'a, BfApp> {
    let mut harness = app_harness(MIN, move |cc| BfApp::showing(cc, vm));
    // "How long ago" and "This week" count from the fixtures' time, not the PC's clock.
    bf_app::screens::requests::set_now(&harness.ctx, drawers::NOW);
    if card {
        let vm = &harness.state().state.vm;
        let masks = [0, 1].map(|side| vm.fighter(side).expect("a fighter").mask.clone());
        let card = sample::title_card(vm.colors(), [&masks[0], &masks[1]]);
        harness.state_mut().show_frame(card);
    }
    harness.run();
    harness
}

/// Roles that are controls: what the owner clicks, types into or moves.
fn is_control(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::CheckBox
            | Role::Switch
            | Role::ComboBox
            | Role::TextInput
            | Role::MultilineTextInput
            | Role::SpinButton
            | Role::Slider
            | Role::RadioButton
            | Role::Tab
            | Role::MenuItem
            | Role::Link
    )
}

/// Whether `rect` lies in a scroll area whose bar is shown: at or below the top of a shown scroll bar, and ending at
/// or before its right edge. (egui gives a scroll area no node of its own, only its bar, shown while the content
/// overflows: widget rule 21.)
fn in_scroll_area(rect: Rect, bars: &[Rect]) -> bool {
    bars.iter()
        .any(|bar| rect.min.y >= bar.min.y - 8.0 && rect.max.x <= bar.max.x + 8.0 && rect.min.x < bar.min.x)
}

#[test]
fn every_control_fits_the_smallest_window() {
    let _gpu = gpu();
    let window = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(MIN.0, MIN.1));
    for (name, vm, primaries, card) in screens() {
        let harness = showing(vm, card);
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new(), "{name}");
        let bars: Vec<Rect> = harness.query_all_by_role(Role::ScrollBar).map(|n| n.rect()).collect();
        let mut outside = Vec::new();
        for node in harness.query_all_by(|n| is_control(n.role())) {
            let rect = node.rect();
            if !window.contains_rect(rect) && !in_scroll_area(rect, &bars) {
                let label = node.accesskit_node().label().unwrap_or_default();
                outside.push(format!("{label:?} at {rect:?}"));
            }
        }
        assert!(outside.is_empty(), "{name}: outside the window: {outside:?}");
        for primary in primaries {
            let button = harness
                .query_all_by_label(primary)
                .find(|n| n.accesskit_node().role() == Role::Button)
                .unwrap_or_else(|| panic!("{name}: the primary button {primary:?}"));
            assert!(
                window.contains_rect(button.rect()),
                "{name}: {primary:?} at {:?} is not inside the window",
                button.rect()
            );
        }
    }
}

/// The picture `<screen>_1280x800` of the view named `screen` in `screens()`. One harness per test, so a bless
/// rewrites each picture on its own.
fn matches(screen: &str) {
    let _gpu = gpu();
    let (name, vm, _, card) = screens()
        .into_iter()
        .find(|s| s.0 == screen)
        .expect("a view of the list");
    let mut harness = showing(vm, card);
    harness.snapshot(format!("{name}_1280x800"));
}

#[test]
fn episodes_matches_at_1280x800() {
    matches("episodes");
}

#[test]
fn settings_matches_at_1280x800() {
    matches("settings");
}

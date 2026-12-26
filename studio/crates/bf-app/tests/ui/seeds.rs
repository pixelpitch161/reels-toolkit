//! The Seeds screen's filters and watch box (interface reference, section 5.3), now in the desk's Fighters More
//! panel (Task 16); the shortlist is the fight cards (`cards.rs`).

use bf_app::app::BfApp;
use bf_app::fixtures::seeds;
use bf_app::model::shortlist::{FilterSpec, Finish, SearchState};
use bf_app::screens::seeds::parse_seed;
use bf_app::state::{Action, ViewModel};
use egui::accesskit::Role;
use egui::{Key, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{REF, app_harness, gpu, pixels};

const SHOW_OUTSIDE: &str = "Show fights outside the beat sheet";

/// The shell showing `vm` as it is.
fn showing<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, BfApp> {
    let mut harness = app_harness(size, move |cc| BfApp::showing(cc, more(vm)));
    harness.run();
    harness
}

/// The control with `label` and `role`.
fn by_role<'t, 'h>(harness: &'t Harness<'h, BfApp>, label: &'t str, role: Role) -> egui_kittest::Node<'t> {
    harness
        .query_all_by_label(label)
        .find(|n| n.accesskit_node().role() == role)
        .unwrap_or_else(|| panic!("a {role:?} named {label}"))
}

/// The filters the screen pushed last.
fn last_filters(harness: &Harness<'_, BfApp>) -> FilterSpec {
    harness
        .state()
        .log
        .iter()
        .rev()
        .find_map(|a| match a {
            Action::SetFilters(f) => Some(f.clone()),
            _ => None,
        })
        .expect("SetFilters was pushed")
}

fn has(harness: &Harness<'_, BfApp>, text: &str) -> bool {
    harness.query_all_by_label(text).next().is_some()
}

#[test]
fn typed_seeds() {
    assert_eq!(parse_seed("20418"), Some(20418));
    assert_eq!(parse_seed(" 20418 "), Some(20418));
    assert_eq!(parse_seed("9223372036854775807"), Some(9_223_372_036_854_775_807));
    for text in [
        "",
        "abc",
        "-3",
        "1.5",
        "99999999999999999999",
        "9223372036854775808",
        "+3",
        "1 2",
    ] {
        assert_eq!(parse_seed(text), None, "{text:?}");
    }
}

#[test]
fn each_filter_pushes_the_whole_spec() {
    let _gpu = gpu();
    let mut harness = showing(REF, seeds::vm());
    let start = FilterSpec::default();
    by_role(&harness, "Trombone", Role::RadioButton).click();
    harness.run();
    assert_eq!(
        last_filters(&harness),
        FilterSpec {
            winner: Some(1),
            ..start.clone()
        }
    );
    by_role(&harness, "Close", Role::RadioButton).click();
    harness.run();
    let spec = FilterSpec {
        winner: Some(1),
        finish: Finish::Close,
        ..start.clone()
    };
    assert_eq!(last_filters(&harness), spec);
    by_role(&harness, SHOW_OUTSIDE, Role::Switch).click();
    harness.run();
    let spec = FilterSpec {
        show_outside: true,
        ..spec
    };
    assert_eq!(last_filters(&harness), spec);
    by_role(&harness, "This ability lands", Role::ComboBox).click();
    harness.run();
    by_role(&harness, "Snake dance", Role::ListBoxOption).click();
    harness.run();
    let spec = FilterSpec {
        ability: Some("SNAKE DANCE".to_string()),
        ..spec
    };
    assert_eq!(last_filters(&harness), spec, "the roster's own name is stored");
    by_role(&harness, "Any", Role::RadioButton).click();
    harness.run();
    assert_eq!(last_filters(&harness).winner, None, "the first Any is the winner's");
    let pushes = harness
        .state()
        .log
        .iter()
        .filter(|a| matches!(a, Action::SetFilters(_)))
        .count();
    assert_eq!(pushes, 5, "one push per change");
}

#[test]
fn typing_a_filter_value_pushes_it() {
    let _gpu = gpu();
    let mut harness = showing(REF, seeds::vm());
    harness.get_by_label("Lead changes, at least").focus();
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert_eq!(last_filters(&harness).min_lead_changes, 3);
    harness.get_by_label("Earliest K.O.").focus();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    let ko = last_filters(&harness).ko;
    assert!(ko.0 < 49.0 && ko.1 == 53.0, "{ko:?}");
}

/// The colour of the pixel at `at`.
fn pixel(harness: &mut Harness<'_, BfApp>, at: egui::Pos2) -> [u8; 3] {
    pixels(harness, &[(at.x as u32, at.y as u32)])[0]
}

/// The focus ring (2 px `TEXT_STRONG`, 2 px outside) shows on each side of `rect` named in `sides`
/// ('l', 'r', 't', 'b'), read at the middle of that side.
fn assert_ring(harness: &mut Harness<'_, BfApp>, rect: Rect, sides: &str, what: &str) {
    let white = [0xff, 0xff, 0xff];
    for side in sides.chars() {
        let at = match side {
            'l' => egui::pos2(rect.min.x - 3.0, rect.center().y),
            'r' => egui::pos2(rect.max.x + 2.0, rect.center().y),
            't' => egui::pos2(rect.center().x, rect.min.y - 3.0),
            _ => egui::pos2(rect.center().x, rect.max.y + 2.0),
        };
        assert_eq!(pixel(harness, at), white, "{what}: the ring on side {side} at {at:?}");
    }
}

#[test]
fn the_filters_edge_controls_and_the_watch_box_show_their_ring() {
    let _gpu = gpu();
    let mut harness = showing(REF, seeds::vm());
    // The topmost segment named `label`: "Any" is the winner's, not the finish's.
    fn radio<'t>(harness: &'t Harness<'_, BfApp>, label: &'t str) -> egui_kittest::Node<'t> {
        harness
            .query_all_by_label(label)
            .filter(|n| n.accesskit_node().role() == Role::RadioButton)
            .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
            .unwrap_or_else(|| panic!("a segment {label}"))
    }
    for (label, sides) in [("Any", "ltb"), ("Trombone", "rtb"), ("Comeback", "rtb")] {
        radio(&harness, label).focus();
        harness.run();
        let rect = radio(&harness, label).rect();
        assert_ring(&mut harness, rect, sides, label);
    }
    harness.get_by_label("Seed to watch").focus();
    harness.run();
    let rect = harness.get_by_label("Seed to watch").rect();
    assert_ring(&mut harness, rect, "ltb", "the watch box");
    harness.get_by_label("Seed to watch").type_text("20418");
    harness.run();
    harness.get_by_label("Watch").focus();
    harness.run();
    let rect = harness.get_by_label("Watch").rect();
    assert_ring(&mut harness, rect, "rtb", "Watch");
}

#[test]
fn watching_a_typed_seed() {
    let _gpu = gpu();
    let mut harness = showing(REF, seeds::vm());
    let watch = harness.get_by_label("Watch");
    assert!(watch.accesskit_node().is_disabled(), "nothing typed yet");
    watch.hover();
    harness.run();
    assert!(has(&harness, "Type a whole number"));
    harness.get_by_label("Seed to watch").focus();
    harness.run();
    harness.get_by_label("Seed to watch").type_text("1.5");
    harness.run();
    assert!(
        harness.get_by_label("Watch").accesskit_node().is_disabled(),
        "not a whole number"
    );
    for _ in 0..3 {
        harness.key_press(Key::Backspace);
    }
    harness.get_by_label("Seed to watch").type_text("20418");
    harness.run();
    let watch = harness.get_by_label("Watch");
    assert!(!watch.accesskit_node().is_disabled());
    watch.click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::SelectSeed(20418)]);
}

#[test]
fn nothing_is_unnamed() {
    let _gpu = gpu();
    for vm in [
        seeds::vm(),
        seeds::empty(SearchState::Searching),
        seeds::empty(SearchState::Stopped),
    ] {
        let harness = showing(REF, vm);
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Rule 21: no fade at a scrolled edge, and a visible bar on overflow
// ---------------------------------------------------------------------------------------------------------------

/// The desk with this piece's More panel open (Task 16: the step screen is retired, its controls live there).
fn more(mut vm: ViewModel) -> ViewModel {
    use bf_app::model::desk::{RecipeRow, RightPanel};
    vm.desk.open = Some(RecipeRow::Fighters);
    vm.desk.right = RightPanel::More(RecipeRow::Fighters);
    vm
}

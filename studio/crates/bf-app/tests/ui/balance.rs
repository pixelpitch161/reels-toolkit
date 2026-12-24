//! The Balance screen's controls (interface reference, section 5.2), now in the desk's Balance More panel (Task 16):
//! the win split, the damage handicap, the four numbers and when the K.O. lands.

use bf_app::app::BfApp;
use bf_app::fixtures::{balance, base};
use bf_app::screens::balance::{HISTOGRAM, WIN_SPLIT, one_in};
use bf_app::state::{Action, ViewModel};
use egui::{Event, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{REF, app_harness, gpu, pixels};

const NOT_MEASURED: &str = "Not measured yet. Auto-balance finds the handicap for you.";
const RESET: &str = "Reset both to ×1.00";

/// The shell showing `vm` as it is.
fn showing<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, BfApp> {
    app_harness(size, move |cc| BfApp::showing(cc, more(vm)))
}

/// Whether a node with exactly `label` is on screen (there may be several).
fn has(harness: &Harness<'_, BfApp>, label: &str) -> bool {
    harness.query_all_by_label(label).next().is_some()
}

/// The text a node shows: a label keeps it in its value, any other node in its name.
fn text_of(node: &egui_kittest::Node<'_>) -> String {
    let node = node.accesskit_node();
    let text = if node.role() == egui::accesskit::Role::Label {
        node.value()
    } else {
        node.label()
    };
    text.unwrap_or_default()
}

fn is_disabled(harness: &Harness<'_, BfApp>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_disabled()
}

/// The handicap actions logged so far, as (side, value, released).
fn handicaps(harness: &Harness<'_, BfApp>) -> Vec<(usize, f64, bool)> {
    harness
        .state()
        .log
        .iter()
        .filter_map(|a| match a {
            Action::SetHandicap { side, value, released } => Some((*side, *value, *released)),
            _ => None,
        })
        .collect()
}

fn press(harness: &Harness<'_, BfApp>, at: Pos2) {
    harness.event(Event::PointerMoved(at));
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
}

fn release(harness: &Harness<'_, BfApp>, at: Pos2) {
    harness.event(Event::PointerMoved(at));
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
}

/// The base on Balance with no numbers and nothing running.
fn unmeasured() -> ViewModel {
    base::vm()
}

#[test]
fn one_in_reads_the_fit_rate() {
    assert_eq!(one_in(0.083), "About 1 fight in 12");
    assert_eq!(one_in(0.5), "About 1 fight in 2");
    assert_eq!(one_in(0.0), "None in this sample");
    assert_eq!(one_in(1.0), "About 1 fight in 1");
    assert_eq!(one_in(0.0002), "About 1 fight in 5,000");
    for nothing in [f64::NAN, f64::INFINITY, -0.1] {
        assert_eq!(one_in(nothing), "–", "{nothing} is no value");
    }
}

#[test]
fn out_of_range_names_the_side() {
    let _gpu = gpu();
    for (share, words) in [(0.71, "Flute wins too often"), (0.2, "Trombone wins too often")] {
        let mut vm = balance::vm();
        vm.balance.stats.as_mut().expect("numbers").win_share = share;
        let mut harness = showing(REF, vm);
        harness.run();
        assert!(has(&harness, words), "{words}");
        assert!(!has(&harness, "In range"));
    }
}

/// The verdict stands under the half it speaks of, whole, in the panel of the smallest window too.
#[test]
fn a_verdict_stands_under_its_half() {
    let _gpu = gpu();
    for size in [REF, crate::common::MIN] {
        for (share, words, left) in [
            (0.71, "Flute wins too often", true),
            (0.2, "Trombone wins too often", false),
        ] {
            let mut vm = balance::vm();
            vm.balance.stats.as_mut().expect("numbers").win_share = share;
            let mut harness = showing(size, vm);
            harness.run();
            let bar = (harness.query_all_by_label(WIN_SPLIT).map(|n| n.rect()))
                .max_by(|a, b| a.width().total_cmp(&b.width()))
                .expect("the panel's bar");
            // (the recipe's Balance row has a small one of its own)
            let at = (harness.query_all_by_label(words).map(|n| n.rect()))
                .find(|at| at.max.x > bar.min.x)
                .expect("the panel's verdict");
            assert!(
                at.min.x >= bar.min.x - 1.0 && at.max.x <= bar.max.x + 1.0,
                "{at:?} in {bar:?}"
            );
            assert_eq!(at.center().x < bar.center().x, left, "{words}: {at:?} under {bar:?}");
        }
    }
}

#[test]
fn the_window_bars_are_lighter() {
    let _gpu = gpu();
    let mut harness = showing(REF, balance::vm());
    harness.run();
    let histogram = harness.get_by_label(HISTOGRAM).rect();
    // 28 bars 2 apart across the histogram; the bar for second s is number s - 30.
    let bar_w = (histogram.width() - 27.0 * 2.0) / 28.0;
    let centre = |second: f32| (histogram.min.x + (second - 30.0) * (bar_w + 2.0) + bar_w / 2.0) as u32;
    let low = histogram.max.y as u32 - 3;
    let seen = pixels(&mut harness, &[(centre(50.0), low), (centre(40.0), low)]);
    assert_eq!(seen[0], [0xe2; 3], "second 50 is inside the window");
    assert_eq!(seen[1], [0x66; 3], "second 40 is outside it");
}

#[test]
fn the_tallest_bar_fills_the_histogram() {
    let _gpu = gpu();
    let mut harness = showing(REF, balance::vm());
    harness.run();
    let histogram = harness.get_by_label(HISTOGRAM).rect();
    let bar_w = (histogram.width() - 27.0 * 2.0) / 28.0;
    // The count 100 is second 48's; second 30's count is 2, so its bar is 2 % of the height.
    let x48 = (histogram.min.x + 18.0 * (bar_w + 2.0) + bar_w / 2.0) as u32;
    let x30 = (histogram.min.x + bar_w / 2.0) as u32;
    let near_top = histogram.min.y as u32 + 1;
    let seen = pixels(&mut harness, &[(x48, near_top), (x30, near_top)]);
    assert_eq!(seen[0], [0x66; 3], "the largest count reaches the top");
    assert_eq!(seen[1], [0x28; 3], "a small count does not");
}

#[test]
fn dragging_a_slider_sets_the_handicap_and_releases() {
    let _gpu = gpu();
    let mut harness = showing(REF, balance::vm());
    harness.run();
    let slider = harness.get_by_label("Flute damage").rect();
    let y = slider.center().y;
    harness.drag_at(pos2(slider.min.x + 0.6 * slider.width(), y));
    harness.run();
    harness.hover_at(pos2(slider.min.x + 0.4 * slider.width(), y));
    harness.run();
    harness.hover_at(pos2(slider.min.x + 0.25 * slider.width(), y));
    harness.run();
    harness.drop_at(pos2(slider.min.x + 0.25 * slider.width(), y));
    harness.run();
    let moves = handicaps(&harness);
    assert!(moves.len() >= 2, "{moves:?}");
    assert!(moves.iter().all(|m| m.0 == 0), "only Flute's handicap moves: {moves:?}");
    assert!(!moves[0].2, "a drag in progress is not released: {moves:?}");
    let last = *moves.last().unwrap();
    assert!(last.2, "letting go releases: {moves:?}");
    assert_eq!(moves.iter().filter(|m| m.2).count(), 1, "released once: {moves:?}");
    assert!((0.6..0.9).contains(&last.1), "a quarter of 0.05 to 3.00: {}", last.1);
    let handicap = harness.state().state.vm.draft.handicap;
    assert_eq!(handicap, [last.1, 0.4]);
    assert!(
        harness.query_all_by_value(&format!("×{:.2}", last.1)).next().is_some(),
        "the value field follows"
    );
}

#[test]
fn a_handicap_above_three_pins_the_knob_but_the_field_takes_it() {
    let _gpu = gpu();
    let mut vm = balance::vm();
    vm.draft.handicap = [7.5, 0.4];
    let mut harness = showing(REF, vm);
    harness.run();
    let node = harness.get_by_label("Flute damage");
    assert_eq!(
        node.accesskit_node().numeric_value(),
        Some(3.0),
        "the knob stays at the end"
    );
    assert!(harness.query_all_by_value("×7.50").next().is_some());
    assert!(handicaps(&harness).is_empty(), "showing it changes nothing");
    assert_eq!(harness.state().state.vm.draft.handicap, [7.5, 0.4]);
}

#[test]
fn typing_a_handicap_sets_it_and_releases() {
    let _gpu = gpu();
    let mut harness = showing(REF, balance::vm());
    harness.run();
    let field = harness.get_by_label("Trombone damage value");
    field.focus();
    harness.run();
    harness.get_by_label("Trombone damage value").type_text("1.25");
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    let moves = handicaps(&harness);
    assert_eq!(
        moves.last(),
        Some(&(1, 1.25, true)),
        "Enter releases the typed number: {moves:?}"
    );
    assert_eq!(moves.iter().filter(|m| m.2).count(), 1, "released once: {moves:?}");
    assert!(moves.iter().all(|m| m.0 == 1), "{moves:?}");
    assert_eq!(harness.state().state.vm.draft.handicap, [2.0, 1.25]);
}

#[test]
fn the_arrow_keys_move_a_slider_a_step_and_release() {
    let _gpu = gpu();
    let mut harness = showing(REF, balance::vm());
    harness.run();
    harness.get_by_label("Trombone damage").focus();
    harness.run();
    harness.key_press(egui::Key::ArrowRight);
    harness.run();
    let moves = handicaps(&harness);
    assert_eq!(moves.last(), Some(&(1, 0.41, true)), "{moves:?}");
    assert_eq!(harness.state().state.vm.draft.handicap, [2.0, 0.41]);
}

#[test]
fn the_buttons_push_their_actions() {
    let _gpu = gpu();
    for (label, action) in [(RESET, Action::ResetHandicap), ("Auto-balance", Action::AutoBalance)] {
        let mut harness = showing(REF, balance::vm());
        harness.run();
        harness.get_by_label(label).click();
        harness.run();
        assert_eq!(harness.state().log, vec![action], "{label}");
    }
    let mut harness = showing(REF, balance::running());
    harness.run();
    harness.get_by_label("Stop balancing").click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::StopBalance]);
}

#[test]
fn while_balancing_the_controls_wait() {
    let _gpu = gpu();
    let mut harness = showing(REF, balance::running());
    harness.run();
    assert!(has(&harness, "Trying handicaps, step 9 of 29"));
    assert!(has(&harness, "Stop balancing"));
    assert!(!has(&harness, "Auto-balance"));
    assert!(harness.query_by_label(WIN_SPLIT).is_none(), "the bar is replaced");
    assert!(has(&harness, "Balance progress"));
    for label in ["Flute damage", "Trombone damage", RESET] {
        assert!(is_disabled(&harness, label), "{label} is disabled");
    }
    let slider = harness.get_by_label("Flute damage").rect();
    press(&harness, slider.center());
    harness.run();
    release(&harness, slider.center());
    harness.run();
    harness.get_by_label(RESET).click();
    harness.run();
    assert!(harness.state().log.is_empty(), "nothing moves while balancing");
}

#[test]
fn not_measured_yet_says_what_to_do() {
    let _gpu = gpu();
    let mut harness = showing(REF, unmeasured());
    harness.run();
    assert!(has(&harness, NOT_MEASURED));
    assert_eq!(harness.query_all_by_label("–").count(), 4, "the four numbers read –");
    for label in [
        "In range",
        "50.6 s",
        "About 1 fight in 12",
        "3,000 fights, on seeds the search never uses",
    ] {
        assert!(!has(&harness, label), "{label} is not shown");
    }
    assert!(has(&harness, "Auto-balance"));
    assert!(!is_disabled(&harness, "Flute damage"));
}

#[test]
fn numbers_that_are_not_numbers_read_as_none() {
    let _gpu = gpu();
    let mut vm = balance::vm();
    let stats = vm.balance.stats.as_mut().expect("numbers");
    stats.ko_median = f64::NAN;
    stats.lead_changes_mean = f64::INFINITY;
    stats.no_ko_share = -0.0001;
    stats.fit_rate = f64::NAN;
    stats.ko_p10 = f64::NAN;
    let mut harness = showing(REF, vm);
    harness.run();
    assert_eq!(
        harness.query_all_by_label("–").count(),
        6,
        "four numbers, the K.O. range and the fit note"
    );
    for node in harness.query_all_by_role(egui::accesskit::Role::Label) {
        let label = text_of(&node);
        assert!(!label.contains("NaN") && !label.contains("inf"), "{label}");
    }
}

#[test]
fn a_k_o_range_the_wrong_way_round_reads_as_none() {
    let _gpu = gpu();
    let mut vm = balance::vm();
    let stats = vm.balance.stats.as_mut().expect("numbers");
    stats.ko_p10 = 57.0;
    stats.ko_p90 = 44.0;
    let mut harness = showing(REF, vm);
    harness.run();
    assert_eq!(harness.query_all_by_label("–").count(), 1, "the range note");
    assert!(!harness.query_all_by_label_contains("Most land").any(|_| true));
}

#[test]
fn a_share_on_a_bound_is_in_range() {
    let _gpu = gpu();
    for (share, words) in [
        (0.40, "In range"),
        (0.60, "In range"),
        (0.3999, "Trombone wins too often"),
        (0.6001, "Flute wins too often"),
    ] {
        let mut vm = balance::vm();
        vm.balance.stats.as_mut().expect("numbers").win_share = share;
        let mut harness = showing(REF, vm);
        harness.run();
        assert!(has(&harness, words), "{share}: {words}");
        let verdicts = ["In range", "Flute wins too often", "Trombone wins too often"];
        assert_eq!(
            verdicts.iter().filter(|v| has(&harness, v)).count(),
            1,
            "{share}: one verdict"
        );
    }
}

#[test]
fn a_rare_k_o_second_still_shows() {
    let _gpu = gpu();
    let mut vm = balance::vm();
    let mut hist = vec![0; 28];
    hist[0] = 1;
    hist[18] = 1_000;
    vm.balance.stats.as_mut().expect("numbers").ko_hist = hist;
    let mut harness = showing(REF, vm);
    harness.run();
    let histogram = harness.get_by_label(HISTOGRAM).rect();
    let bar_w = (histogram.width() - 27.0 * 2.0) / 28.0;
    let x = |i: f32| (histogram.min.x + i * (bar_w + 2.0) + bar_w / 2.0) as u32;
    let bottom = histogram.max.y as u32 - 1;
    let seen = pixels(&mut harness, &[(x(0.0), bottom), (x(1.0), bottom)]);
    assert_eq!(seen[0], [0x66; 3], "a count of 1 in 1,000 is still 1 px tall");
    assert_eq!(seen[1], [0x28; 3], "a count of 0 draws nothing");
}

#[test]
fn a_fight_problem_holds_auto_balance() {
    let _gpu = gpu();
    let problem = "These two cannot fight yet.";
    let mut vm = balance::vm();
    vm.fight_problem = Some(problem.to_string());
    let mut harness = showing(REF, vm);
    harness.run();
    assert!(is_disabled(&harness, "Auto-balance"));
    harness.get_by_label("Auto-balance").hover();
    harness.run();
    assert!(has(&harness, problem), "hovering says why");
    harness.get_by_label("Auto-balance").click();
    harness.run();
    assert!(harness.state().log.is_empty(), "{:?}", harness.state().log);
}

#[test]
fn nothing_is_unnamed() {
    let _gpu = gpu();
    for vm in [balance::vm(), balance::running(), unmeasured()] {
        let mut harness = showing(REF, vm);
        harness.run();
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
    }
}

/// A kit pair's Balance screen names the series' handicap for the match-up (ruling M3-R6) and, once the handicap
/// has moved from it, offers the way back.
#[test]
fn a_kit_pair_names_its_series_handicap() {
    let _gpu = gpu();
    let mut vm = crate::music::kit_vm("bassdrum_vs_tuba", Some(bf_app::model::desk::RecipeRow::Balance), false);
    let words = bf_app::screens::balance::series_words([0.86, 1.0]);
    assert_eq!(words, "The series' handicap for this match-up: ×0.86 and ×1.00.");
    let harness = showing_vm(vm.clone());
    assert!(harness.query_all_by_label(&words).next().is_some(), "{words}");
    assert!(
        harness
            .query_all_by_label(bf_app::screens::balance::USE_SERIES)
            .next()
            .is_none(),
        "already on it"
    );
    drop(harness);
    vm.draft.handicap = [1.2, 1.0];
    let mut harness = showing_vm(vm);
    harness.get_by_label(bf_app::screens::balance::USE_SERIES).click();
    harness.run();
    assert_eq!(harness.state().log, vec![bf_app::state::Action::UseSeriesHandicap]);
    assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
}

fn showing_vm<'a>(vm: bf_app::state::ViewModel) -> egui_kittest::Harness<'a, bf_app::app::BfApp> {
    let mut harness =
        crate::common::app_harness(crate::common::REF, move |cc| bf_app::app::BfApp::showing(cc, more(vm)));
    harness.run();
    harness
}

/// The desk with this piece's More panel open (Task 16: the step screen is retired, its controls live there).
fn more(mut vm: ViewModel) -> ViewModel {
    use bf_app::model::desk::{RecipeRow, RightPanel};
    vm.desk.open = Some(RecipeRow::Balance);
    vm.desk.right = RightPanel::More(RecipeRow::Balance);
    vm
}

//! The Match-up screen's pieces on the desk (Task 16: the screen is retired): the request fields in the Request
//! row, the tempo in the Music row, the roster in the Fighters row, and what clicking does.

use bf_app::app::BfApp;
use bf_app::fixtures::{base, matchup};
use bf_app::model::desk::RecipeRow;
use bf_app::model::draft::Draft;
use bf_app::state::{Action, ViewModel};
use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{MIN, REF, app_harness, gpu};

const PROBLEM: &str = "These two cannot fight yet: the ring has no room for both weapons.";

/// The app showing `vm` on the desk with `row` open, settled.
fn showing<'a>(size: (f32, f32), mut vm: ViewModel, row: RecipeRow) -> Harness<'a, BfApp> {
    vm.desk.open = Some(row);
    let mut harness = app_harness(size, move |cc| BfApp::showing(cc, vm));
    harness.run();
    harness
}

/// The Fighters row with the roster open on the left corner.
fn roster<'a>(vm: ViewModel) -> Harness<'a, BfApp> {
    let mut harness = showing(REF, vm, RecipeRow::Fighters);
    harness.state_mut().act(Action::ChangeCorner(Some(0)));
    harness.run();
    harness.state_mut().log.clear();
    harness
}

fn control<'t>(harness: &'t Harness<'_, BfApp>, name: &'t str, role: Role) -> egui_kittest::Node<'t> {
    harness
        .query_all_by_label(name)
        .find(|n| n.accesskit_node().role() == role)
        .unwrap_or_else(|| panic!("a {role:?} named {name}"))
}

fn chip_named(harness: &Harness<'_, BfApp>, name: &str) -> bool {
    harness
        .query_all_by_label(name)
        .any(|n| n.accesskit_node().role() == Role::Button)
}

fn tempo(bars: u32) -> f64 {
    Draft {
        bars,
        ..base::vm().draft
    }
    .tempo_bpm()
}

/// Gives the field named `name` the keyboard and types `text` into it.
fn type_into(harness: &mut Harness<'_, BfApp>, name: &str, text: &str) {
    harness.get_by_label(name).focus();
    harness.run();
    harness.get_by_label(name).type_text(text);
    harness.run();
}

#[test]
fn the_request_row_fills_the_drafts_request() {
    let _gpu = gpu();
    for size in [REF, MIN] {
        let mut harness = showing(size, matchup::vm(), RecipeRow::Request);
        type_into(&mut harness, "Requested by", "@sample_bandkid");
        type_into(&mut harness, "Their comment", "flute wins");
        type_into(&mut harness, "How many asked", "7");
        let r = harness.state().state.vm.draft.request.clone();
        assert_eq!(
            (r.by.as_str(), r.comment.as_str(), r.pick, r.count),
            ("@sample_bandkid", "flute wins", None, Some(7)),
            "{size:?}"
        );
        // letters in the count are not a number
        type_into(&mut harness, "How many asked", "x");
        assert_eq!(harness.state().state.vm.draft.request.count, Some(7), "{size:?}");
        // every field stays inside the recipe
        let recipe = harness.state().layout.recipe;
        for name in ["Requested by", "Their comment", "Their pick", "How many asked"] {
            let rect = harness.get_by_label(name).rect();
            assert!(recipe.contains_rect(rect), "{size:?}: {name} {rect:?} in {recipe:?}");
        }
    }
}

#[test]
fn the_tempo_slider_moves_in_bars() {
    let _gpu = gpu();
    let mut harness = showing(REF, matchup::vm(), RecipeRow::Music);
    let slider = control(&harness, "Tempo", Role::Slider);
    assert_eq!(slider.accesskit_node().numeric_value(), Some(34.0));
    assert_eq!(
        slider.accesskit_node().min_numeric_value(),
        Some(24.0),
        "the theme's range"
    );
    assert_eq!(slider.accesskit_node().max_numeric_value(), Some(42.0));
    slider.focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(harness.state().log, [Action::SetBars(35)], "one whole bar");
    assert_eq!(harness.state().state.vm.draft.bars, 35);

    // Typing a tempo picks the nearest bar count: 125 bpm is nearest 32 bars (125.90).
    control(&harness, "Tempo in bpm", Role::SpinButton).focus();
    harness.run();
    control(&harness, "Tempo in bpm", Role::SpinButton).type_text("125");
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::SetBars(32)));
    assert_eq!(harness.state().state.vm.draft.bars, 32);
    assert!((harness.state().state.vm.draft.tempo_bpm() - tempo(32)).abs() < 1e-9);
}

/// A Bar Fight is never 25 bars (`Draft::game_bars`): at 25 the slider and its note read 26, the bars it is played
/// at, and the arrows step over 25, so they never stick at 26.
#[test]
fn a_bar_fights_tempo_reads_the_bars_it_is_played_at() {
    let _gpu = gpu();
    let mut vm = matchup::vm();
    vm.draft.game = bf_core::fightfile::Game::BarFight;
    vm.draft.bars = 26;
    let mut harness = showing(REF, vm, RecipeRow::Music);
    let slider = control(&harness, "Tempo", Role::Slider);
    assert_eq!(slider.accesskit_node().numeric_value(), Some(26.0));
    let note = bf_app::model::bar::tempo_line(harness.state().state.vm.draft.tempo_bpm());
    assert!(harness.query_all_by_label(&note).next().is_some(), "{note}");
    slider.focus();
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::SetBars(25)));
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(harness.state().state.vm.draft.game_bars(), 26);
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(harness.state().state.vm.draft.bars, 27, "on from 26");
}

#[test]
fn a_click_on_a_chip_picks_the_corner() {
    let _gpu = gpu();
    let mut harness = roster(matchup::vm());
    control(&harness, "Oboe", Role::Button).click();
    harness.run();
    assert_eq!(
        harness.state().log.first(),
        Some(&Action::PickFighter {
            side: 0,
            name: "OBOE".to_string()
        })
    );
    assert_eq!(harness.state().state.vm.draft.fighters[0], "OBOE");
}

#[test]
fn a_fighter_not_built_cannot_be_picked() {
    let _gpu = gpu();
    let mut vm = matchup::vm();
    let roster_vm = vm.roster.as_mut().unwrap();
    let oboe = roster_vm.fighters.iter_mut().find(|f| f.name == "OBOE").expect("Oboe");
    oboe.available = false;
    let mut harness = roster(vm);
    let chip = control(&harness, "Oboe", Role::Button);
    assert!(chip.accesskit_node().is_disabled());
    chip.click();
    harness.run();
    assert!(
        !harness
            .state()
            .log
            .iter()
            .any(|a| matches!(a, Action::PickFighter { .. })),
        "{:?}",
        harness.state().log
    );
}

#[test]
fn chips_count_the_fights_already_made() {
    let _gpu = gpu();
    let harness = roster(matchup::counted());
    let counted: Vec<String> = harness
        .query_all_by_role(Role::Button)
        .filter_map(|n| n.accesskit_node().label())
        .filter(|l| l.contains(", fought "))
        .collect();
    assert!(!counted.is_empty(), "some chip counts its fights");
    assert!(
        harness.query_all_by_label("×2").next().is_none(),
        "the count is painted, not a node"
    );
    // Not fought: no count.
    assert!(chip_named(&harness, "Oboe"));
}

#[test]
fn nothing_is_unnamed() {
    let _gpu = gpu();
    let mut problem = matchup::vm();
    problem.fight_problem = Some(PROBLEM.to_string());
    problem.roster.as_mut().unwrap().fighters[3].available = false;
    for (size, vm) in [(REF, matchup::vm()), (MIN, base::vm()), (REF, problem)] {
        let mut harness = showing(size, vm, RecipeRow::Fighters);
        harness.run();
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
    }
}

/// The real roster on the desk (the Match-up screen's whole-kit check, kept when the screen was retired): the roster
/// panel offers every fighter the app has, as an enabled chip, and no chip says it is not built.
#[test]
fn the_whole_roster_is_offered_on_the_desk() {
    let _gpu = gpu();
    let vm = crate::music::kit_vm("bassclarinet_vs_bassoon", Some(RecipeRow::Fighters), false);
    let fighters = vm.roster.clone().expect("the roster").fighters;
    assert!(fighters.len() >= 60, "{} fighters", fighters.len());
    let harness = roster(vm);
    assert!(
        harness
            .query_all_by_label("Not built yet. It arrives in an update.")
            .next()
            .is_none()
    );
    for f in fighters.iter().filter(|f| f.available) {
        let chip = harness
            .query_all_by_role(Role::Button)
            .find(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with(&f.display)))
            .unwrap_or_else(|| panic!("a chip for {}", f.display));
        assert!(!chip.accesskit_node().is_disabled(), "{} is offered", f.display);
    }
    assert_eq!(
        fighters.iter().filter(|f| !f.available).count(),
        0,
        "every fighter of the real roster is built"
    );
}

/// With nothing typed the roster panel shows the fighters under their sections' names, as the Match-up screen did;
/// a name typed in Fighters shows the matches without them.
#[test]
fn the_roster_shows_its_sections() {
    let _gpu = gpu();
    let sections = [
        "Woodwinds",
        "Brass",
        "Strings",
        "Keys and electronics",
        "Percussion",
        "Misc",
    ];
    let vm = crate::music::kit_vm("bassclarinet_vs_bassoon", Some(RecipeRow::Fighters), false);
    let mut harness = roster(vm);
    for name in sections {
        assert!(harness.query_all_by_label(name).next().is_some(), "the section {name}");
    }
    harness.state_mut().act(Action::SetFind("tuba".to_string()));
    harness.run();
    for name in sections {
        assert!(
            harness.query_all_by_label(name).next().is_none(),
            "no section {name} while finding"
        );
    }
    assert!(chip_named(&harness, "Tuba"));
}

#[test]
fn the_music_rows_tempo_has_room() {
    let _gpu = gpu();
    for size in [REF, MIN] {
        let harness = showing(size, matchup::vm(), RecipeRow::Music);
        let recipe = harness.state().layout.recipe;
        let slider = control(&harness, "Tempo", Role::Slider).rect();
        assert!(
            slider.width() >= 100.0,
            "{size:?}: the slider is {} wide",
            slider.width()
        );
        assert!(recipe.contains_rect(slider), "{size:?}: {slider:?} in {recipe:?}");
        let bars = format!("{} bars fit in 61 seconds", harness.state().state.vm.draft.bars);
        let note = harness
            .query_all_by(|n| n.value().or_else(|| n.label()).is_some_and(|t| t == bars))
            .next()
            .unwrap_or_else(|| panic!("{size:?}: the bars count"))
            .rect();
        let whole = harness.ctx.fonts_mut(|f| {
            f.layout_no_wrap(bars.clone(), bf_app::theme::small(), egui::Color32::WHITE)
                .size()
                .x
        });
        assert!(
            note.width() + 0.5 >= whole,
            "{size:?}: the note is cut: {} of {whole}",
            note.width()
        );
        assert!(recipe.contains_rect(note), "{size:?}: {note:?} in {recipe:?}");
    }
}

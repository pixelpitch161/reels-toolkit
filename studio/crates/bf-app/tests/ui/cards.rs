//! The fight cards and More (Task 10), drawn in the right panel's own region (670 × 656 at the reference window,
//! 510 × 556 at the smallest). The desk's keys go through `screens::desk::keys` first, as the app does.

use bf_app::app::BfApp;
use bf_app::fixtures::recipe;
use bf_app::model::desk::{RecipeRow, RightPanel};
use bf_app::model::shortlist::SearchState;
use bf_app::model::story::{self, StoryTag};
use bf_app::screens::{cards, more};
use bf_app::state::{Action, ViewModel};
use bf_core::fightfile::{BarSettings, Game};
use egui::accesskit::Role;
use egui::{Key, Rect, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{MIN, REF, app_harness, gpu};
use crate::recipe::{Desk, PANEL, PANEL_MIN, has, slot_harness};

/// The right panel as the desk frame draws it: the cards, or a row's More.
fn panel(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    match vm.desk.right {
        RightPanel::More(row) => more::show(ui, vm, row, out),
        _ => cards::show(ui, vm, out),
    }
}

/// The cards on screen, top to bottom then left to right: (rect, seed).
fn cards_on_screen(harness: &Harness<'_, Desk>, size: (f32, f32)) -> Vec<(Rect, u64)> {
    let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size.0, size.1));
    let mut found: Vec<(Rect, u64)> = harness
        .query_all_by_role(egui::accesskit::Role::Button)
        .filter_map(|n| {
            let label = n.accesskit_node().label()?;
            let seed = label.strip_prefix("Seed ")?.parse().ok()?;
            Some((n.rect(), seed))
        })
        .filter(|(r, _)| screen.intersects(*r))
        .collect();
    found.sort_by(|a, b| (a.0.min.y, a.0.min.x).partial_cmp(&(b.0.min.y, b.0.min.x)).unwrap());
    found
}

#[test]
fn cards_show_frames_tags_and_ribbon() {
    let _gpu = gpu();
    let vm = recipe::cards();
    let rows = vm.shortlist.rows.clone();
    let fits = rows.iter().filter(|s| s.fits).count();
    let names = vm.names();
    let mut harness = slot_harness(PANEL, vm, panel);
    harness.run();
    assert!(has(&harness, "Fights"));
    assert!(has(&harness, &format!("{fits} fit of 893 checked")));
    assert!(has(&harness, &format!("All {fits}")));
    for &tag in story::tags_for(Game::Boxing) {
        let n = rows.iter().filter(|s| s.fits && story::tags(s).contains(&tag)).count();
        let short = if tag == StoryTag::LastSecondSwing {
            "Last-second"
        } else {
            tag.words()
        };
        assert!(has(&harness, &format!("{short} {n}")), "the chip {short} {n}");
    }
    assert!(has(&harness, "Starred 0"));
    let first = &rows[0];
    for k in 1..=3 {
        assert!(has(&harness, &format!("Seed {} frame {k}", first.seed)), "frame {k}");
    }
    // the winner's name and the facts are two pieces, so that a long name gives way and the facts do not
    let words = cards::result_words(first, &names);
    let (who, facts) = words.split_at(words.find(" wins").expect("a winner"));
    let says = |part: &str| harness.query_all_by_label_contains(part.trim()).next().is_some();
    assert!(says(who) && says(facts), "{words}");
    // a card that failed has no frames, one still drawn has grey boxes: neither has picture nodes
    assert!(!has(&harness, &format!("Seed {} frame 1", rows[2].seed)));
    // the tags of the cards on screen
    let shown = cards_on_screen(&harness, PANEL);
    let tagged = shown
        .iter()
        .filter_map(|(_, seed)| rows.iter().find(|s| s.seed == *seed))
        .flat_map(story::tags)
        .next();
    if let Some(tag) = tagged {
        assert!(has(&harness, tag.words()), "the tag {} on a card", tag.words());
    }
}

#[test]
fn tag_chips_filter_the_cards() {
    let _gpu = gpu();
    let vm = recipe::cards();
    let rows = vm.shortlist.rows.clone();
    let tag = story::tags_for(Game::Boxing)
        .iter()
        .copied()
        .max_by_key(|t| rows.iter().filter(|s| s.fits && story::tags(s).contains(t)).count())
        .unwrap();
    let with: Vec<u64> = rows
        .iter()
        .filter(|s| s.fits && story::tags(s).contains(&tag))
        .map(|s| s.seed)
        .collect();
    assert!(!with.is_empty(), "the sample has a tagged fight");
    let mut harness = slot_harness(PANEL, vm, panel);
    harness.run();
    let short = if tag == StoryTag::LastSecondSwing {
        "Last-second"
    } else {
        tag.words()
    };
    harness.get_by_label(&format!("{short} {}", with.len())).click();
    harness.run();
    assert_eq!(harness.state().state.vm.desk.tag, Some(tag));
    let shown: Vec<u64> = cards_on_screen(&harness, PANEL).into_iter().map(|(_, s)| s).collect();
    assert!(
        !shown.is_empty() && shown.iter().all(|s| with.contains(s)),
        "{shown:?} of {with:?}"
    );
    harness
        .get_by_label(&format!("All {}", rows.iter().filter(|s| s.fits).count()))
        .click();
    harness.run();
    assert_eq!(harness.state().state.vm.desk.tag, None);
}

#[test]
fn s_stars_the_selected_card_and_starred_filters() {
    let _gpu = gpu();
    let vm = recipe::cards();
    let selected = vm.draft.seed.expect("a fight is selected");
    let mut harness = slot_harness(PANEL, vm, panel);
    harness.run();
    harness.key_press(Key::S);
    harness.run();
    assert!(harness.state().state.vm.desk.stars.contains(&selected));
    assert!(has(&harness, "Starred 1"));
    harness.get_by_label("Starred 1").click();
    harness.run();
    let shown: Vec<u64> = cards_on_screen(&harness, PANEL).into_iter().map(|(_, s)| s).collect();
    assert_eq!(shown, [selected], "only the starred card");
    // a card's own star takes it off
    harness.get_by_label(&format!("Star seed {selected}")).click();
    harness.run();
    assert!(harness.state().state.vm.desk.stars.is_empty());
}

#[test]
fn enter_uses_the_selected_fight() {
    let _gpu = gpu();
    let vm = recipe::cards();
    let other = vm
        .shortlist
        .rows
        .iter()
        .find(|s| Some(s.seed) != vm.draft.seed && s.fits)
        .map(|s| s.seed)
        .unwrap();
    let mut harness = slot_harness(PANEL, vm, panel);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(
        harness.state().log.contains(&Action::UseSeed),
        "{:?}",
        harness.state().log
    );
    // a click selects another card: its take loads
    if let Some((rect, _)) = cards_on_screen(&harness, PANEL).into_iter().find(|(_, s)| *s == other) {
        harness.get_by_label(&format!("Seed {other}")).click();
        harness.run();
        assert!(harness.state().log.contains(&Action::SelectSeed(other)), "{rect:?}");
    }
}

#[test]
fn only_cards_on_screen_ask_for_frames() {
    let _gpu = gpu();
    let mut vm = recipe::cards();
    vm.pictures.cards.clear();
    let total = vm.shortlist.rows.iter().filter(|s| s.fits).count();
    let mut harness = slot_harness(PANEL_MIN, vm, panel);
    harness.run();
    let asked: Vec<u64> = harness
        .state()
        .log
        .iter()
        .filter_map(|a| match a {
            Action::CardsShown(seeds) => Some(seeds.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    let on_screen: Vec<u64> = cards_on_screen(&harness, PANEL_MIN)
        .into_iter()
        .map(|(_, s)| s)
        .collect();
    assert!(!asked.is_empty(), "the cards on screen ask");
    assert!(asked.len() < total, "not every card asks: {asked:?}");
    assert!(
        asked.iter().all(|s| on_screen.contains(s)),
        "{asked:?} on {on_screen:?}"
    );
}

#[test]
fn more_opens_the_full_balance_controls() {
    let _gpu = gpu();
    let mut harness = slot_harness(PANEL, recipe::uneven(), panel);
    harness.state_mut().state.dispatch(Action::More(RecipeRow::Balance));
    harness.run();
    for name in [
        "Back to fights",
        "Damage handicap",
        "Auto-balance",
        "Reset both to ×1.00",
    ] {
        assert!(has(&harness, name), "{name}");
    }
    assert!(!has(&harness, "Search seeds"), "the desk searches by itself");
    harness.get_by_label("Back to fights").click();
    harness.run();
    assert_eq!(harness.state().state.vm.desk.right, RightPanel::Cards);
    // Fighters' More holds the filters, Caption's the folder and encoding, Music's the fine tuning
    for (row, name) in [
        (RecipeRow::Fighters, "Show fights outside the beat sheet"),
        (RecipeRow::Caption, "Change folder"),
        (RecipeRow::Music, "Chord loop"),
    ] {
        harness.state_mut().state.dispatch(Action::More(row));
        harness.run();
        assert!(has(&harness, name), "{row:?}'s More has {name}");
    }
    // at the smallest window the balance controls scroll, and Back stays
    let mut harness = slot_harness(PANEL_MIN, recipe::uneven(), panel);
    harness.state_mut().state.dispatch(Action::More(RecipeRow::Balance));
    harness.run();
    assert!(has(&harness, "Back to fights") && has(&harness, "Auto-balance"));
}

#[test]
fn one_column_in_a_narrow_panel() {
    let _gpu = gpu();
    let mut harness = slot_harness(PANEL, recipe::cards(), panel);
    harness.run();
    let wide = cards_on_screen(&harness, PANEL);
    assert!(wide[0].0.min.y == wide[1].0.min.y, "two side by side: {wide:?}");
    let mut harness = slot_harness(PANEL_MIN, recipe::cards(), panel);
    harness.run();
    let narrow = cards_on_screen(&harness, PANEL_MIN);
    assert!(narrow[0].0.min.x == narrow[1].0.min.x, "one column: {narrow:?}");
    assert!(narrow[0].0.max.x <= PANEL_MIN.0);
}

#[test]
fn the_series_line_sits_clear_of_the_numbers() {
    let _gpu = gpu();
    // Flute vs Trombone given a series' own handicap (a kit pair); with another handicap set, its way back shows too
    let mut vm = recipe::uneven();
    let fighters = vm.draft.fighters.clone();
    vm.roster
        .as_mut()
        .expect("the sample roster")
        .kit_pairs
        .push(bf_app::model::roster::KitPair {
            fighters,
            theme: vm.draft.theme.clone(),
            chord_loop: Vec::new(),
            handicap: [0.86, 1.0],
            roles: ["lead".to_string(), "bass".to_string()],
        });
    vm.draft.handicap = [1.5, 0.7];
    let mut harness = slot_harness(PANEL, vm, panel);
    harness.state_mut().state.dispatch(Action::More(RecipeRow::Balance));
    harness.run();
    let line = harness
        .query_all_by(|n| {
            n.value()
                .or_else(|| n.label())
                .is_some_and(|t| t.starts_with("The series' handicap for this match-up"))
        })
        .next()
        .expect("the series line")
        .rect();
    let back = harness.get_by_label("Use the series' handicap").rect();
    let note = harness
        .query_all_by(|n| {
            n.value()
                .or_else(|| n.label())
                .is_some_and(|t| t.starts_with("Damage is the only thing you can change here"))
        })
        .next()
        .expect("the note under the handicap rows")
        .rect();
    // The numbers box's first heading sits 10 under the box's top edge.
    let numbers_top = harness.get_by_label("Typical K.O.").rect().min.y - 10.0;
    assert!(
        line.min.y >= note.max.y,
        "the series line is under the note: {line:?} {note:?}"
    );
    assert!(
        line.max.y < numbers_top && back.max.y < numbers_top,
        "the series line {line:?} and its button {back:?} end above the numbers' box at {numbers_top}"
    );
    // and on a row of its own: nothing else of the column is drawn across it
    let across: Vec<String> = harness
        .query_all_by(|n| n.value().or_else(|| n.label()).is_some_and(|t| !t.is_empty()))
        .filter(|n| {
            let r = n.rect();
            r.min.y < line.max.y && r.max.y > line.min.y && r.width() < PANEL.0 - 1.0
        })
        .filter_map(|n| n.accesskit_node().value().or_else(|| n.accesskit_node().label()))
        .filter(|t| !t.starts_with("The series' handicap") && t != "Use the series' handicap")
        .collect();
    assert!(across.is_empty(), "drawn across the series line: {across:?}");
}

#[test]
fn music_more_says_where_the_tempo_is_set() {
    let _gpu = gpu();
    let mut harness = slot_harness(PANEL, recipe::vm(), panel);
    harness.state_mut().state.dispatch(Action::More(RecipeRow::Music));
    harness.run();
    assert!(has(&harness, bf_app::screens::music::TEMPO_HINT), "the tempo hint");
    assert!(
        bf_app::screens::music::TEMPO_HINT.contains("the recipe's Music row"),
        "the tempo is set in the recipe's Music row on the desk"
    );
    assert!(!has(
        &harness,
        "Tempo is set on Match-up, because it changes the fight."
    ));
}

/// The header's chips and its search button: "All n", one per story tag, "Starred n".
fn header_controls(vm: &ViewModel) -> Vec<String> {
    let fits: Vec<_> = vm.shortlist.rows.iter().filter(|s| s.fits).collect();
    let mut names = vec![format!("All {}", fits.len())];
    for &tag in story::tags_for(Game::Boxing) {
        let n = fits.iter().filter(|s| story::tags(s).contains(&tag)).count();
        let short = if tag == StoryTag::LastSecondSwing {
            "Last-second"
        } else {
            tag.words()
        };
        names.push(format!("{short} {n}"));
    }
    names.push("Starred 0".to_string());
    names
}

#[test]
fn every_chip_and_the_search_button_lie_inside_the_panel() {
    let _gpu = gpu();
    for size in [REF, MIN] {
        let mut vm = recipe::cards();
        vm.shortlist.state = SearchState::Searching;
        let mut names = header_controls(&vm);
        names.push(cards::STOP_SEARCH.to_string());
        let mut harness = app_harness(size, move |cc| BfApp::showing(cc, vm));
        harness.run();
        let right = harness.state().layout.right;
        let mut bottom = 0.0f32;
        for name in &names {
            let rect = harness.get_by_label(name).rect();
            assert!(right.contains_rect(rect), "{size:?}: {name} {rect:?} in {right:?}");
            bottom = bottom.max(rect.max.y);
        }
        // the cards start under the header, however many lines it takes
        let first = harness
            .query_all_by_role(Role::Button)
            .filter(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with("Seed ")))
            .map(|n| n.rect().min.y)
            .fold(f32::INFINITY, f32::min);
        assert!(
            first > bottom,
            "{size:?}: the first card at {first} is under the chips ending at {bottom}"
        );
    }
}

#[test]
fn the_opening_pair_has_a_find_fights_button() {
    let _gpu = gpu();
    let mut harness = slot_harness(PANEL_MIN, bf_app::fixtures::desk::waiting(), panel);
    harness.run();
    assert!(has(&harness, cards::WAITING));
    assert!(!has(&harness, cards::BALANCING));
    harness.get_by_label(cards::FIND_FIGHTS).click();
    harness.run();
    assert!(
        harness.state().log.contains(&Action::SearchOn),
        "{:?}",
        harness.state().log
    );
    harness.run();
    assert!(!has(&harness, cards::FIND_FIGHTS), "its work started");
    assert!(has(&harness, cards::BALANCING));
}

/// Nothing is balanced or searched for a pair that cannot fight: the cards say why. And once the owner stopped the
/// balance, what runs is the search.
#[test]
fn the_cards_only_say_balancing_while_the_pair_is_balanced() {
    let _gpu = gpu();
    let problem = "These two cannot fight yet.";
    let mut vm = bf_app::fixtures::desk::waiting();
    vm.waiting = false;
    let shows = |vm: &ViewModel| {
        let mut harness = slot_harness(PANEL_MIN, vm.clone(), panel);
        harness.run();
        (has(&harness, cards::BALANCING), has(&harness, problem))
    };
    assert_eq!(shows(&vm), (true, false), "its balance or measurement is on its way");
    vm.fight_problem = Some(problem.to_string());
    assert_eq!(shows(&vm), (false, true));
    vm.fight_problem = None;
    vm.shortlist.state = SearchState::Searching;
    assert_eq!(shows(&vm), (false, false));
}

#[test]
fn the_search_button_stops_and_resumes_the_search() {
    let _gpu = gpu();
    let mut vm = recipe::cards();
    vm.shortlist.state = SearchState::Searching;
    let mut harness = slot_harness(PANEL_MIN, vm, panel);
    harness.run();
    assert!(!has(&harness, cards::KEEP_SEARCHING), "nothing to resume while it runs");
    harness.get_by_label(cards::STOP_SEARCH).click();
    harness.run();
    assert!(
        harness.state().log.contains(&Action::StopSearch),
        "{:?}",
        harness.state().log
    );
    assert_eq!(harness.state().state.vm.shortlist.state, SearchState::Stopped);
    harness.run();
    assert!(!has(&harness, cards::STOP_SEARCH), "nothing to stop once stopped");
    harness.get_by_label(cards::KEEP_SEARCHING).click();
    harness.run();
    assert!(
        harness.state().log.contains(&Action::SearchOn),
        "{:?}",
        harness.state().log
    );
    // a full shortlist cannot go on, and before a search starts there is nothing to stop
    for state in [SearchState::Full, SearchState::Idle] {
        let mut vm = recipe::cards();
        vm.shortlist.state = state;
        let mut harness = slot_harness(PANEL_MIN, vm, panel);
        harness.run();
        assert!(
            !has(&harness, cards::STOP_SEARCH) && !has(&harness, cards::KEEP_SEARCHING),
            "{state:?}"
        );
    }
}

/// A Bar Fight's page is changed with fights found: a line under the header says that everything starts over, in one piece
/// with its "Undo", which brings the page and its fights back; the line goes.
#[test]
fn a_new_page_says_so_and_undo_brings_the_last_one_back() {
    let _gpu = gpu();
    for size in [PANEL, PANEL_MIN] {
        let mut vm = recipe::cards();
        vm.draft.game = Game::BarFight;
        let (seed, fights) = (vm.draft.seed, vm.shortlist.rows.len());
        assert!(seed.is_some() && fights > 0);
        let mut harness = slot_harness(size, vm, panel);
        harness.run();
        assert!(!has(&harness, cards::NEW_PAGE) && !has(&harness, cards::UNDO));
        let old = harness.state().state.vm.draft.bar;
        harness.state_mut().state.dispatch(Action::SetBarSettings {
            bar: BarSettings { cover: 0.8, ..old },
            released: true,
        });
        harness.run();
        assert!(
            harness.state().state.vm.shortlist.rows.is_empty(),
            "everything starts over"
        );
        let line = harness.get_by_label(cards::NEW_PAGE).rect();
        let undo = harness.get_by_label(cards::UNDO).rect();
        assert!(
            line.max.x <= undo.min.x && undo.max.x <= size.0,
            "{line:?} beside {undo:?}"
        );
        harness.get_by_label(cards::UNDO).click();
        harness.run();
        let vm = &harness.state().state.vm;
        assert_eq!((vm.draft.bar, vm.draft.seed), (old, seed));
        assert_eq!(vm.shortlist.rows.len(), fights);
        assert!(!has(&harness, cards::NEW_PAGE), "said once");
    }
}

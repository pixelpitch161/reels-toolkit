//! Autopilot (UR3, Task 8 of the autopilot plan): the toolbar's two views, the plan with its run plan and house
//! rules, the run as it goes and its summary. The view is drawn in a harness the size of the workspace (1440 x 836
//! at the reference window, 1280 x 736 at the smallest); what it pushes is logged.

use bf_app::fixtures::{autopilot, drawers};
use bf_app::model::View;
use bf_app::model::autopilot::{MakeAs, PostRule, Rule, SelfStart, Stage, Trust, When, post_words};
use bf_app::model::requests::RequestKind;
use bf_app::screens::{autopilot as screen, desk};
use bf_app::state::autopilot::{AutopilotAction, Cell, CellKind};
use bf_app::state::review::PairTakes;
use bf_app::state::{Action, ViewModel};
use bf_core::fightfile::{BarSettings, Game};
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{MIN, REF, app_harness, gpu};
use crate::requests::{Slot, view_harness};

/// The workspace at the reference window and at the smallest.
const WORK: (f32, f32) = (1440.0, 836.0);
const WORK_MIN: (f32, f32) = (1280.0, 736.0);
/// The workspace made tall enough to show the whole plan with its run plan unscrolled, so a click reaches them.
const TALL: (f32, f32) = (1440.0, 1800.0);

fn view<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, Slot> {
    view_harness(size, vm, screen::show)
}

fn has(harness: &Harness<'_, Slot>, text: &str) -> bool {
    harness.query_all_by_label(text).next().is_some()
}

fn has_text(harness: &Harness<'_, Slot>, part: &str) -> bool {
    harness.query_all_by(|_| true).any(|n| {
        let a = n.accesskit_node();
        a.label().is_some_and(|l| l.contains(part)) || a.value().is_some_and(|v| v.contains(part))
    })
}

/// The actions the view pushed for the owner's own Autopilot actions, in order.
fn pushed(harness: &Harness<'_, Slot>) -> Vec<AutopilotAction> {
    harness
        .state()
        .log
        .iter()
        .filter_map(|a| match a {
            Action::Autopilot(a) => Some(a.clone()),
            _ => None,
        })
        .collect()
}

fn click(harness: &mut Harness<'_, Slot>, label: &str) {
    harness.get_by_label(label).click();
    harness.run();
}

/// A click with the pointer at `at`.
fn press(harness: &mut Harness<'_, Slot>, at: egui::Pos2) {
    harness.hover_at(at);
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    harness.run();
}

#[test]
fn the_toolbar_has_autopilot_and_review() {
    let _gpu = gpu();
    let vm = autopilot::wall();
    let mut harness = view_harness(REF, vm, |ui, vm, out| {
        desk::show(ui, vm, None, None, [None, None, None], out);
    });
    let mut tabs: Vec<(String, f32)> = harness
        .query_all_by_role(Role::Button)
        .filter(|n| n.rect().min.y < 40.0 && n.rect().min.x < 700.0)
        .filter_map(|n| Some((n.accesskit_node().label()?, n.rect().min.x)))
        .filter(|(l, _)| !l.is_empty())
        .collect();
    tabs.sort_by(|a, b| a.1.total_cmp(&b.1));
    let tabs: Vec<String> = tabs.into_iter().map(|t| t.0).collect();
    assert_eq!(tabs, ["Desk", "Autopilot", "Review 2", "Episodes", "Settings"]);
    let review = harness.get_by_label("Review 2");
    assert_eq!(
        review.accesskit_node().toggled(),
        Some(Toggled::True),
        "Review is the view shown"
    );
    for (label, view) in [
        ("Desk", View::Desk),
        ("Autopilot", View::Autopilot),
        ("Episodes", View::Episodes),
        ("Settings", View::Settings),
    ] {
        harness.get_by_label(label).click();
        harness.run();
        assert_eq!(harness.state().log.last(), Some(&Action::Go(view)), "{label}");
    }
    // with nothing on the wall, Review has no count
    let vm = drawers::requests();
    let harness = view_harness(REF, vm, |ui, vm, out| {
        desk::show(ui, vm, None, None, [None, None, None], out);
    });
    assert!(harness.query_by_label("Review").is_some());
}

#[test]
fn the_plan_ticks_and_starts() {
    let _gpu = gpu();
    let mut harness = view(TALL, autopilot::plan());
    assert!(has(&harness, "Tonight's run"));
    for fight in ["Alto sax vs French horn", "Euphonium vs French horn", "Flute vs Tuba"] {
        let name = format!("Tick {fight}");
        let tick = harness.get_by_role_and_label(Role::CheckBox, &name);
        assert_eq!(tick.accesskit_node().toggled(), Some(Toggled::True), "{fight}");
    }
    let unticked = harness.get_by_role_and_label(Role::CheckBox, "Tick Alto sax vs Clarinet");
    assert_eq!(unticked.accesskit_node().toggled(), Some(Toggled::False));
    assert!(has(&harness, "3 asking"));
    unticked.click();
    harness.run();
    harness
        .get_by_role_and_label(Role::CheckBox, "Tick Flute vs Tuba")
        .click();
    harness.run();
    // the dial: Find fights, I pick is chosen and says what is left for you
    let pick = harness.get_by_role_and_label(Role::RadioButton, "Find fights, I pick");
    assert_eq!(pick.accesskit_node().toggled(), Some(Toggled::True));
    assert!(has_text(&harness, "Pick 1, 2 or 3 on the wall, then upload"));
    assert!(has_text(&harness, "Upload on the day and tick Uploaded"));
    harness
        .get_by_role_and_label(Role::RadioButton, "Ready to post")
        .click();
    harness.run();
    // When
    harness.get_by_role_and_label(Role::RadioButton, "Now").click();
    harness.run();
    click(&mut harness, "Save as my usual run");
    harness
        .get_by_role_and_label(Role::RadioButton, "Every night at 1:00 AM")
        .click();
    harness.run();
    // a pair added by hand can be taken out
    click(&mut harness, "Remove Piano vs Organ");
    click(&mut harness, "Start the run");
    assert_eq!(
        pushed(&harness),
        [
            AutopilotAction::Tick {
                fight: "Alto Sax vs Clarinet".to_string(),
                on: true
            },
            AutopilotAction::Tick {
                fight: "Flute vs Tuba".to_string(),
                on: false
            },
            AutopilotAction::SetTrust(Trust::ReadyToPost),
            AutopilotAction::SetWhen(When::Now),
            AutopilotAction::SaveUsual,
            AutopilotAction::SetSelfStart(SelfStart::Nightly),
            AutopilotAction::RemovePair(3),
            AutopilotAction::Start,
        ]
    );
    // two fighters typed in join the run
    let mut harness = view(TALL, autopilot::plan());
    for (field, text) in [("First fighter", "Cello"), ("Second fighter", "viola")] {
        harness.get_by_label(field).focus();
        harness.run();
        harness.get_by_label(field).type_text(text);
        harness.run();
    }
    let typed: Vec<String> = harness
        .query_all_by_role(Role::TextInput)
        .filter_map(|n| n.accesskit_node().value())
        .collect();
    assert_eq!(typed, ["Cello", "viola"], "the two fields hold what was typed");
    click(&mut harness, "Add pair");
    assert_eq!(
        pushed(&harness),
        [AutopilotAction::AddPair(["CELLO".to_string(), "VIOLA".to_string()])]
    );
    assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
}

#[test]
fn an_uneven_request_says_why_and_a_cant_make_has_no_box() {
    let _gpu = gpu();
    let harness = view(WORK, autopilot::plan());
    let uneven = harness.get_by_role_and_label(Role::CheckBox, "Tick Flute vs French horn");
    assert_eq!(uneven.accesskit_node().toggled(), Some(Toggled::False));
    assert!(has(&harness, "Uneven · French horn wins 63%"));
    assert!(has_text(&harness, "Tick it to make it anyway"));
    for fight in ["French horn vs Trombone", "Marimba vs Xylophone"] {
        assert!(has(&harness, fight), "{fight} is listed");
        assert!(
            harness
                .query_by_role_and_label(Role::CheckBox, &format!("Tick {fight}"))
                .is_none(),
            "{fight} has no box"
        );
    }
    assert!(has_text(&harness, "Marimba isn't a fighter yet."));
    assert!(
        !has(&harness, "Everyone vs the band director"),
        "other ideas are not listed"
    );
}

#[test]
fn the_run_plan_cells_are_menus() {
    let _gpu = gpu();
    let mut harness = view(TALL, autopilot::plan());
    assert!(has(&harness, "Run plan"));
    for pair in [
        "Alto sax vs French horn",
        "Euphonium vs French horn",
        "Flute vs Tuba",
        "Piano vs Organ",
    ] {
        for cell in ["Arena", "Theme"] {
            let name = format!("{cell} for {pair}");
            let menu = harness.get_by_role_and_label(Role::ComboBox, &name);
            assert!(!menu.accesskit_node().is_disabled(), "{cell} for {pair}");
        }
        assert!(
            harness.query_by_label(&format!("Title card of {pair}")).is_some(),
            "{pair}"
        );
    }
    let arena = harness.get_by_role_and_label(Role::ComboBox, "Arena for Flute vs Tuba");
    assert_eq!(arena.accesskit_node().value().as_deref(), Some("Main Event"));
    let mood = harness.get_by_role_and_label(Role::ComboBox, "Mood for Flute vs Tuba");
    assert_eq!(mood.accesskit_node().value().as_deref(), Some("Purple"));
    assert!(
        harness
            .get_by_role_and_label(Role::ComboBox, "Mood for Alto sax vs French horn")
            .accesskit_node()
            .is_disabled(),
        "only the Main Event has moods"
    );
    assert!(has(&harness, "REMATCH"), "a rematch's intro");
    assert!(has_text(&harness, "bpm"), "the tempo");
    // the Arena menu of the first pair, Concert Hall
    harness
        .get_by_role_and_label(Role::ComboBox, "Arena for Alto sax vs French horn")
        .click();
    harness.run();
    harness
        .get_by_role_and_label(Role::ListBoxOption, "Concert Hall")
        .click();
    harness.run();
    assert_eq!(
        pushed(&harness),
        [AutopilotAction::SetCell {
            pair: 0,
            cell: Cell::Arena("concert_hall".to_string())
        }]
    );
    // a changed column can be saved to the rules
    let mut vm = autopilot::plan();
    vm.autopilot.plan.edited.insert(CellKind::Arena);
    let mut harness = view(TALL, vm);
    click(&mut harness, "Save arenas to the rules");
    assert_eq!(pushed(&harness), [AutopilotAction::SaveCell(CellKind::Arena)]);
}

/// "Make them as" above the rows makes the plan again as Bar Fights, and such a row's team and cover are menus where a
/// boxing pair has its arena and mood: they start with Settings' (here a cover that is none of the quarters), and a
/// pick is this pair's alone. Its tempo is a whole number. The words for both games stand only while the plan has a Bar
/// Fight.
#[test]
fn a_bar_fights_cells_are_its_team_and_cover() {
    let _gpu = gpu();
    let mut vm = autopilot::plan();
    vm.settings.bar = BarSettings {
        balls: 2,
        cover: 0.95,
        mix: 0.5,
    };
    let mut harness = view(TALL, vm);
    assert!(has(&harness, "Arena") && has(&harness, screen::MENUS_NOTE));
    assert!(!has(&harness, "Arena or team") && !has(&harness, screen::MENUS_NOTE_BAR));
    let make = |harness: &Harness<'_, Slot>, word: &str| {
        let group = harness.get_by_role_and_label(Role::RadioGroup, screen::MAKE_THEM_AS);
        let side = group.get_by_role_and_label(Role::RadioButton, word);
        (side.rect().center(), side.accesskit_node().toggled())
    };
    let on = Some(Toggled::True);
    assert_eq!(make(&harness, "Boxing").1, on, "it starts on Boxing");
    let first = harness.get_by_label("Tick Flute vs Tuba").rect();
    let at = make(&harness, "Bar Fight").0;
    assert!(at.y < first.min.y, "above the rows");
    press(&mut harness, at);
    assert_eq!(make(&harness, "Bar Fight").1, on);
    for words in ["Arena or team", "Mood or page", screen::MENUS_NOTE_BAR, "134 bpm"] {
        assert!(has(&harness, words), "{words}");
    }

    let menu = |harness: &Harness<'_, Slot>, name: &str| {
        let menu = harness.get_by_role_and_label(Role::ComboBox, name);
        menu.accesskit_node().value().unwrap_or_default()
    };
    let (sax, piano) = ("Alto sax vs French horn", "Piano vs Organ");
    for pair in [sax, piano] {
        assert_eq!(menu(&harness, &format!("Team for {pair}")), "2 a side", "{pair}");
        assert_eq!(menu(&harness, &format!("Cover for {pair}")), "Cover 95%", "{pair}");
    }
    for (name, option) in [("Team", "1 a side"), ("Cover", "Cover 25%")] {
        let name = format!("{name} for {sax}");
        harness.get_by_role_and_label(Role::ComboBox, &name).click();
        harness.run();
        harness.get_by_role_and_label(Role::ListBoxOption, option).click();
        harness.run();
        assert_eq!(menu(&harness, &name), option);
    }
    assert_eq!(menu(&harness, &format!("Team for {piano}")), "2 a side");
    assert_eq!(menu(&harness, &format!("Cover for {piano}")), "Cover 95%");
    let pairs = harness.state().state.vm.autopilot.plan.pairs();
    let pair = pairs
        .iter()
        .position(|p| p.fighters == ["ALTO SAX", "HORN"])
        .expect("its row is in the plan");
    let cell = |cell| AutopilotAction::SetCell { pair, cell };
    assert_eq!(
        pushed(&harness),
        [
            AutopilotAction::MakeAs(MakeAs::BarFight),
            cell(Cell::Team(1)),
            cell(Cell::Cover(0.25))
        ]
    );
}

/// The line of the run that starts by itself says when the usual run makes Bar Fights.
#[test]
fn the_usual_runs_line_says_its_game() {
    let _gpu = gpu();
    let harness = view(TALL, autopilot::plan());
    assert!(has_text(&harness, "fair requests.") && !has_text(&harness, "as Bar Fights"));
    let mut vm = autopilot::plan();
    vm.autopilot.book.usual.make_as = MakeAs::BarFight;
    let harness = view(TALL, vm);
    assert!(has_text(&harness, "fair requests, as Bar Fights."));
}

#[test]
fn the_rules_editor_sets_rules() {
    let _gpu = gpu();
    let mut harness = view(TALL, autopilot::plan());
    assert!(has_text(&harness, "Arena not used in the last 5 videos"));
    click(&mut harness, "Edit rules");
    assert_eq!(pushed(&harness), [AutopilotAction::EditRules(true)]);
    let mut vm = autopilot::plan();
    vm.autopilot.plan.editing_rules = true;
    let mut harness = view(TALL, vm);
    for row in [
        "Arena",
        "Main Event mood",
        "Theme",
        "Tempo",
        "Intro",
        "Captions",
        "Posting day",
    ] {
        assert!(has(&harness, row), "{row}");
    }
    harness.get_by_role_and_label(Role::ComboBox, "Arena rule").click();
    harness.run();
    harness.get_by_role_and_label(Role::ListBoxOption, "Jazz Club").click();
    harness.run();
    harness.get_by_role_and_label(Role::ComboBox, "Theme rule").click();
    harness.run();
    harness.get_by_role_and_label(Role::ListBoxOption, "Big top").click();
    harness.run();
    harness.get_by_role_and_label(Role::ComboBox, "Posting hour").click();
    harness.run();
    // the hours' list is longer than the menu: the hour is scrolled to first
    harness
        .get_by_role_and_label(Role::ListBoxOption, "7 PM")
        .scroll_to_me();
    harness.run();
    harness.get_by_role_and_label(Role::ListBoxOption, "7 PM").click();
    harness.run();
    click(&mut harness, "Every other day");
    click(&mut harness, "Close rules");
    assert_eq!(
        pushed(&harness),
        [
            AutopilotAction::SetRule {
                kind: CellKind::Arena,
                rule: Rule::Fixed("jazz_club".to_string())
            },
            AutopilotAction::SetRule {
                kind: CellKind::Theme,
                rule: Rule::Fixed("big_top".to_string())
            },
            AutopilotAction::SetPostRule(PostRule { hour: 19, every: 1 }),
            // the hour chosen just before is kept (the state took it)
            AutopilotAction::SetPostRule(PostRule { hour: 19, every: 2 }),
            AutopilotAction::EditRules(false),
        ]
    );
    // a fixed rule goes back to the app's own choice
    let mut vm = autopilot::plan();
    vm.autopilot.plan.editing_rules = true;
    vm.autopilot.book.rules.mood = Rule::Fixed("red_hot".to_string());
    let mut harness = view(TALL, vm);
    let mood = harness.get_by_role_and_label(Role::ComboBox, "Main Event mood rule");
    assert_eq!(mood.accesskit_node().value().as_deref(), Some("Red hot"));
    mood.click();
    harness.run();
    harness
        .get_by_role_and_label(
            Role::ListBoxOption,
            "Auto: one not used in your last 3 Main Event videos",
        )
        .click();
    harness.run();
    assert_eq!(
        pushed(&harness),
        [AutopilotAction::SetRule {
            kind: CellKind::Mood,
            rule: Rule::Auto
        }]
    );
}

#[test]
fn idle_is_disabled_when_the_pc_cannot_say() {
    let _gpu = gpu();
    let mut vm = autopilot::plan();
    vm.autopilot.idle_known = false;
    let mut harness = view(WORK, vm);
    let idle: Vec<_> = harness
        .query_all_by_role_and_label(Role::RadioButton, "When the PC is idle")
        .map(|n| n.accesskit_node().is_disabled())
        .collect();
    assert_eq!(idle, [true, true], "When and Start by itself");
    assert!(has(&harness, screen::NO_IDLE), "it says why");
    for idle in harness.query_all_by_role_and_label(Role::RadioButton, "When the PC is idle") {
        idle.click();
    }
    harness.run();
    assert!(pushed(&harness).is_empty(), "neither can be chosen");
    let harness = view(WORK, autopilot::plan());
    let enabled = harness
        .query_all_by_role_and_label(Role::RadioButton, "When the PC is idle")
        .all(|n| !n.accesskit_node().is_disabled());
    assert!(enabled, "a PC that says can choose it");
}

/// A fighter can come into the app after the request list was written, and the list still says "Not in app yet". The
/// plan says so only of a pair it cannot make: any other row has the two games' switch, and two long names leave no
/// room for the words before it.
#[test]
fn a_fighter_that_has_come_into_the_app_is_not_called_missing() {
    let _gpu = gpu();
    let missing = |vm| view(TALL, vm).query_all_by_label("Not in the app yet").count();
    let sample = missing(autopilot::plan());
    assert!(sample > 0, "the sample has pairs that are not in the app");
    let mut vm = autopilot::plan();
    let rows = &mut vm.requests.rows;
    let at = rows.iter().position(|r| r.fight == "Flute vs Tuba");
    rows[at.expect("a pair in the app")].kind = RequestKind::NotInApp;
    assert_eq!(missing(vm), sample);
}

/// A row's switch does not turn to a game that has no moves for its pair: that side is disabled and says who is Boxing
/// only. The switch of every other row turns.
#[test]
fn a_switch_does_not_turn_to_a_game_without_the_pairs_moves() {
    let _gpu = gpu();
    let mut vm = autopilot::plan();
    let roster = vm.roster.as_mut().expect("the sample roster");
    bf_app::seam::sample::boxing_only(roster, &["TUBA", "ORGAN"]);
    let mut harness = view(TALL, vm);
    // the Bar Fight side of a pair's switch: where it is, and whether it can be chosen
    let bar_fight = |harness: &Harness<'_, Slot>, pair: &str| {
        let name = format!("Made as, {pair}");
        let switch = harness.get_by_role_and_label(Role::RadioGroup, &name);
        let side = switch.get_by_role_and_label(Role::RadioButton, "Bar Fight");
        (side.rect().center(), !side.accesskit_node().is_disabled())
    };
    for (pair, why) in [
        ("Flute vs Tuba", "Tuba is Boxing only for now."),
        ("Piano vs Organ", "Organ is Boxing only for now."),
    ] {
        let (at, turns) = bar_fight(&harness, pair);
        assert!(!turns, "{pair}");
        assert!(!has(&harness, why), "{pair}: said when it is pointed at");
        harness.hover_at(at);
        // (a hover text waits half a second; a frame here is 0.05 s)
        harness.run_steps(20);
        assert!(has(&harness, why), "{pair}");
        press(&mut harness, at);
    }
    assert!(pushed(&harness).is_empty(), "neither turned");
    let (at, turns) = bar_fight(&harness, "Alto sax vs French horn");
    assert!(turns);
    press(&mut harness, at);
    let fighters = ["ALTO SAX".to_string(), "HORN".to_string()];
    let game = Game::BarFight;
    assert_eq!(pushed(&harness), [AutopilotAction::SetGame { fighters, game }]);
}

/// W4: Ready to watch is done only once the pair's fights are ready to play (their takes have come).
#[test]
fn ready_to_watch_waits_for_the_takes() {
    let _gpu = gpu();
    let steps = "Flute vs Tuba: Balance done · Search 14 fit · Stories 3 picked";
    let row = |words: &str| format!("{steps} · Ready to watch {words} · On the wall");
    let mut vm = autopilot::running();
    vm.review.takes.insert(0, PairTakes { asked: 3, come: 1 });
    let harness = view(WORK, vm);
    assert!(has(&harness, &row("being made ready")));
    let mut vm = autopilot::running();
    vm.review.takes.clear();
    let harness = view(WORK, vm);
    assert!(has(&harness, &row("waits its turn")));
    let mut vm = autopilot::running();
    vm.review.takes.insert(0, PairTakes { asked: 3, come: 3 });
    let harness = view(WORK, vm);
    assert!(has(&harness, &row("done")));
}

#[test]
fn running_shows_each_pairs_steps() {
    let _gpu = gpu();
    let mut harness = view(WORK, autopilot::running());
    assert!(has(&harness, "Running"));
    let started = screen::clock_at(autopilot::STARTED);
    assert!(has_text(&harness, &format!("started {started}")), "{started}");
    assert!(has_text(&harness, "Renders tonight at 2:00 AM"));
    // the found pair: every step done, waiting on the wall
    let row = |pair: &str| format!("{pair}: ");
    let names: Vec<String> = harness
        .query_all_by(|_| true)
        .filter_map(|n| n.accesskit_node().label())
        .filter(|l| l.contains(": Balance"))
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert!(has(
        &harness,
        &format!(
            "{}Balance done · Search 14 fit · Stories 3 picked · Ready to watch done · On the wall",
            row("Flute vs Tuba")
        )
    ));
    assert!(has(
        &harness,
        &format!(
            "{}Balance 18 of 29 · Search to do · Stories to do · Ready to watch to do",
            row("Alto sax vs French horn")
        )
    ));
    assert!(has(
        &harness,
        &format!(
            "{}Balance to do · Search to do · Stories to do · Ready to watch to do",
            row("Euphonium vs French horn")
        )
    ));
    click(&mut harness, "Review 1");
    assert_eq!(harness.state().log.last(), Some(&Action::Go(View::Review)));
    click(&mut harness, "Stop the run");
    assert_eq!(pushed(&harness), [AutopilotAction::Stop]);
    // later stages and failures say so
    let mut vm = autopilot::running();
    let run = vm.autopilot.book.run.as_mut().unwrap();
    run.pairs[1].stage = Stage::Searching { fits: 41, checked: 612 };
    run.pairs[2].stage = Stage::Failed {
        reason: "Euphonium left the roster.".to_string(),
    };
    run.pairs[0].stage = Stage::Rendering { job: 7 };
    let harness = view(WORK, vm);
    assert!(has(
        &harness,
        "Alto sax vs French horn: Balance done · Search 41 fit · Stories to do · Ready to watch to do"
    ));
    assert!(has_text(&harness, "Euphonium left the roster."));
    assert!(has_text(&harness, "Rendering"));
}

#[test]
fn the_summary_lists_videos_things_and_requests() {
    let _gpu = gpu();
    let (vm, _) = autopilot::summary();
    let mut harness = view(WORK, vm);
    assert!(has(&harness, "The run is done"));
    for title in ["Flute vs Tuba", "Alto sax vs French horn", "Euphonium vs French horn"] {
        assert!(has(&harness, title), "{title}");
    }
    assert!(has_text(&harness, "Lowered a sound peak at 0:49.9."));
    assert!(has_text(&harness, "No fixes needed"));
    let today = autopilot::today();
    for days in 0..3 {
        let words = post_words(today + chrono::Days::new(days), 18, today);
        assert!(has(&harness, &words), "{words}");
    }
    assert!(has(&harness, "Post today, 6 PM") && has(&harness, "Post tomorrow, 6 PM"));
    let plays: Vec<_> = harness.query_all_by_label("Play").collect();
    assert_eq!(plays.len(), 3);
    plays[1].click();
    harness.run();
    harness.query_all_by_label("Show file").nth(2).unwrap().click();
    harness.run();
    // things for you
    assert!(has(&harness, "1 thing for you"));
    assert!(has_text(&harness, "No fight fits: the lead changed hands only once"));
    click(&mut harness, "Make it anyway");
    // requests answered
    assert!(has(&harness, "Requests answered"));
    assert!(has(&harness, "Flute vs Tuba · 3 people · Posted"));
    assert!(has(&harness, "Alto sax vs French horn · 3 people · Made"));
    click(&mut harness, "Plan the next run");
    assert_eq!(
        pushed(&harness),
        [
            AutopilotAction::PlayVideo(1),
            AutopilotAction::ShowVideo(2),
            AutopilotAction::Anyway(3),
            AutopilotAction::PlanNext,
        ]
    );
    // a pair still on the wall, and the usual run that starts by itself
    let (mut vm, _) = autopilot::summary();
    vm.autopilot.book.usual.self_start = SelfStart::WhenIdle;
    let run = vm.autopilot.book.run.as_mut().unwrap();
    run.trust = Trust::FindIPick;
    run.pairs[3].stage = Stage::OnWall;
    let mut harness = view(WORK, vm);
    assert!(has(&harness, "Still on the wall"));
    assert!(has_text(&harness, "When the PC is idle"));
    // Planning the next run leaves the waiting pairs out: the summary says so first.
    assert!(has(
        &harness,
        "1 pair still waits on the wall. Planning the next run leaves it out."
    ));
    click(&mut harness, "Review");
    assert_eq!(harness.state().log.last(), Some(&Action::Go(View::Review)));
    let (mut vm, _) = autopilot::summary();
    let run = vm.autopilot.book.run.as_mut().unwrap();
    run.pairs[3].stage = Stage::Skipped;
    let mut waiting = run.pairs[3].clone();
    waiting.stage = Stage::OnWall;
    run.pairs.push(waiting);
    let harness = view(WORK, vm);
    assert!(has(
        &harness,
        "2 pairs still wait on the wall. Planning the next run leaves them out."
    ));
    // With none waiting, nothing is said.
    let harness = view(WORK, autopilot::summary().0);
    assert!(!has_text(&harness, "still wait"));
}

#[test]
fn start_is_reachable_at_1280x800() {
    let _gpu = gpu();
    let harness = view(WORK_MIN, autopilot::plan());
    let dial = harness.get_by_role_and_label(Role::RadioButton, "Ready to post").rect();
    assert!(dial.max.x <= WORK_MIN.0 && dial.max.y <= WORK_MIN.1, "{dial:?}");
    for label in ["Start the run", "Save as my usual run"] {
        let r = harness.get_by_label(label).rect();
        assert!(r.max.x <= WORK_MIN.0 && r.max.y <= WORK_MIN.1, "{label}: {r:?}");
    }
    let harness = view(WORK_MIN, autopilot::running());
    let r = harness.get_by_label("Stop the run").rect();
    assert!(r.max.x <= WORK_MIN.0 && r.max.y <= WORK_MIN.1, "{r:?}");
}

/// The whole app showing `vm` at `size`, settled, its clock at the drawer fixtures' `NOW`.
fn app<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, bf_app::app::BfApp> {
    let mut harness = app_harness(size, move |cc| bf_app::app::BfApp::showing(cc, vm));
    bf_app::screens::requests::set_now(&harness.ctx, drawers::NOW);
    harness.run();
    harness
}

#[test]
fn autopilot_plan_matches() {
    let _gpu = gpu();
    app(REF, autopilot::plan()).snapshot("autopilot_plan_1440x900");
}

#[test]
fn autopilot_plan_matches_at_1280x800() {
    let _gpu = gpu();
    app(MIN, autopilot::plan()).snapshot("autopilot_plan_1280x800");
}

#[test]
fn autopilot_running_matches() {
    let _gpu = gpu();
    app(REF, autopilot::running()).snapshot("autopilot_running_1440x900");
}

#[test]
fn autopilot_summary_matches() {
    let _gpu = gpu();
    app(REF, autopilot::summary().0).snapshot("autopilot_summary_1440x900");
}

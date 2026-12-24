//! Every screen that shows a Bar Fight, drawn whole and written as pictures, to be looked at. Nothing here can fail a
//! change by itself, so it waits for someone who asks for it by name:
//!
//! `BF_PICTURES=<folder> cargo test --profile show -p bf-app --test ui bar_screens -- --ignored`

use std::path::PathBuf;

use bf_app::app::BfApp;
use bf_app::fixtures::{autopilot, balance, desk, drawers, music, recipe, render, settings};
use bf_app::model::autopilot::{MakeAs, Stage};
use bf_app::model::desk::{RecipeRow, RightPanel};
use bf_app::screens::autopilot::MENUS_NOTE_BAR;
use bf_app::seam::sample;
use bf_app::state::autopilot::AutopilotAction;
use bf_app::state::{Action, ViewModel};
use bf_core::fightfile::{BarSettings, Game};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use crate::common::{MIN, REF, app_harness, gpu};

/// `vm` in a Bar Fight at 134 bpm: its fights are the sample's Bar Fights, and the picked one is the first of them.
fn bar(mut vm: ViewModel) -> ViewModel {
    vm.draft.game = Game::BarFight;
    vm.draft.bars = 34;
    vm.shortlist.rows = vm.shortlist.rows.iter().map(|s| sample::bar_story(s.seed)).collect();
    if let Some(story) = &vm.take.story {
        vm.take.story = Some(sample::bar_story(story.seed));
    }
    vm
}

/// The fight cards of a Bar Fight, with `row` of the recipe open.
fn cards(row: Option<RecipeRow>) -> ViewModel {
    let mut vm = bar(recipe::cards());
    vm.desk.open = row;
    vm.balance = balance::vm().balance;
    vm
}

/// The desk with `row`'s full controls in the right panel.
fn more(mut vm: ViewModel, row: RecipeRow) -> ViewModel {
    vm.desk.open = Some(row);
    vm.desk.right = RightPanel::More(row);
    bar(vm)
}

/// The page was changed after fights were found: the pair is balanced for the new one, and "Undo" waits.
fn new_page() -> ViewModel {
    let mut vm = cards(Some(RecipeRow::Page));
    vm.desk.page_before = Some(vm.draft.bar);
    vm.draft.bar.cover = 0.8;
    vm.draft.seed = None;
    vm.take = Default::default();
    vm.shortlist.rows.clear();
    (vm.shortlist.checked, vm.shortlist.fits_total) = (0, 0);
    vm.shortlist.state = bf_app::model::shortlist::SearchState::Idle;
    vm.balance.stats = None;
    vm.balance.running = Some((3, 10));
    vm
}

/// A pair of which one has no moves for this game, as a flip of the Mode leaves it: the fights panel says why.
fn without_moves() -> ViewModel {
    let mut vm = desk::without_moves();
    vm.desk.open = Some(RecipeRow::Balance);
    vm.desk.right = RightPanel::Cards;
    vm
}

/// The Balance panel of a pair the left fighter wins too often.
fn uneven() -> ViewModel {
    let mut vm = more(balance::vm(), RecipeRow::Balance);
    if let Some(stats) = &mut vm.balance.stats {
        stats.win_share = 0.83;
    }
    vm
}

/// Row `id` of `vm`'s history as a Bar Fight, 3 a side with a full page.
fn as_bar_fight(vm: &mut ViewModel, id: u64) {
    let row = vm.history.fights.iter_mut().find(|f| f.id == id).expect("the row");
    let video = row.video.as_mut().expect("its video");
    video.game = Game::BarFight;
    video.page = Some(BarSettings {
        cover: 0.95,
        ..BarSettings::DEFAULT
    });
    row.details = Some(bf_app::model::history::FightDetails {
        tempo_bpm: 34.0 * 240.0 / 61.0,
        theme: "big_top".to_string(),
        handicap: vec![1.0, 1.0],
        game: Game::BarFight,
        dive: None,
    });
}

/// The screens, by the names their pictures get.
fn screens() -> Vec<(&'static str, ViewModel)> {
    let mut all = vec![
        ("cards", cards(None)),
        ("mode", cards(Some(RecipeRow::Mode))),
        ("fighters", cards(Some(RecipeRow::Fighters))),
        ("page", cards(Some(RecipeRow::Page))),
        ("balance", cards(Some(RecipeRow::Balance))),
        ("balance_more", more(balance::vm(), RecipeRow::Balance)),
        ("music", cards(Some(RecipeRow::Music))),
        ("music_more", more(music::composed(), RecipeRow::Music)),
        ("new_page", new_page()),
        ("picker", desk::without_moves()),
        ("without_moves", without_moves()),
        ("uneven", uneven()),
        ("settings", settings::vm()),
    ];
    // the picked fight while its picture is drawn: the card's story stands in the timeline
    let mut drawing = cards(None);
    drawing.take.story = None;
    drawing.take.loading = true;
    all.push(("drawing", drawing));
    // a measurement under way
    let mut measuring = more(balance::vm(), RecipeRow::Balance);
    measuring.balance.stats = None;
    measuring.balance.measuring = true;
    all.push(("measuring", measuring));
    // a request that asks for a Bar Fight, whose pair has had one
    let mut asked = drawers::requests_open("Flute vs Tuba");
    let at = drawers::row_of(&asked, "Flute vs Tuba");
    for ask in &mut asked.requests.rows[at].asks {
        ask.said.push_str(" in a bar fight");
    }
    let made = drawers::rendered(
        &mut asked,
        ["Flute", "Tuba"],
        1966,
        drawers::NOW - 9 * 86_400,
        true,
        true,
    );
    as_bar_fight(&mut asked, made);
    all.push(("requests", asked));
    let (mut to_post, ids) = drawers::to_post();
    as_bar_fight(&mut to_post, ids.flute_tuba);
    all.push(("to_post", to_post));
    let (mut episodes, ids) = drawers::episodes();
    episodes.view = bf_app::model::View::Episodes;
    as_bar_fight(&mut episodes, ids.flute_tuba);
    episodes.episodes.selected = Some(bf_app::model::episodes::EpisodeKey::Fight(ids.flute_tuba));
    all.push(("episodes", episodes));
    // the queue: its first video is a Bar Fight
    let mut queue = recipe::queue();
    queue.desk.drawer = Some(bf_app::model::desk::Drawer::Queue);
    queue.queue = render::queue();
    for job in queue.queue.jobs.iter_mut().step_by(2) {
        job.spec.facts = Some(bf_app::model::history::VideoFacts {
            game: Game::BarFight,
            ..Default::default()
        });
    }
    all.push(("queue", queue));
    // the wall
    let mut wall = autopilot::wall();
    for slot in &mut wall.review.slots {
        slot.story = slot.story.as_ref().map(|s| sample::bar_story(s.seed));
    }
    if let Some(run) = &mut wall.autopilot.book.run {
        for pair in run.pairs.iter_mut().filter(|p| matches!(p.stage, Stage::OnWall)) {
            pair.show.game = Game::BarFight;
        }
    }
    all.push(("wall", wall));
    all.push(("plan", autopilot::plan()));
    all.push(("plan_bar", autopilot::plan()));
    all.push(("plan_bar_rows", autopilot::plan()));
    all
}

/// The app showing `vm` in a window of `size`.
fn app<'a>(size: (f32, f32), name: &str, vm: ViewModel) -> Harness<'a, BfApp> {
    let mut harness = app_harness(size, move |cc| BfApp::showing(cc, vm));
    if name == "plan" {
        // the first pair by its row's own switch
        let pair = harness
            .state()
            .state
            .vm
            .autopilot
            .plan
            .rows
            .iter()
            .find_map(|r| r.fighters.clone());
        if let Some(fighters) = pair {
            harness.state_mut().act(Action::Autopilot(AutopilotAction::SetGame {
                fighters,
                game: Game::BarFight,
            }));
        }
    }
    if name.starts_with("plan_bar") {
        let make_as = AutopilotAction::MakeAs(MakeAs::BarFight);
        harness.state_mut().act(Action::Autopilot(make_as));
    }
    if name == "plan_bar_rows" {
        // the run plan's table, below the fold
        harness.run();
        harness.get_by_label(MENUS_NOTE_BAR).scroll_to_me();
    }
    harness.run();
    harness
}

#[test]
#[ignore = "writes pictures to look at, into the folder BF_PICTURES names"]
fn every_screen_of_a_bar_fight_as_pictures() {
    let _gpu = gpu();
    let folder = PathBuf::from(std::env::var("BF_PICTURES").expect("BF_PICTURES names the folder"));
    std::fs::create_dir_all(&folder).expect("the folder");
    for size in [REF, MIN] {
        for (name, vm) in screens() {
            let mut harness = app(size, name, vm);
            let picture = harness.render().expect("the harness renders");
            let file = folder.join(format!("app_{name}_{}x{}.png", size.0, size.1));
            picture.save(&file).expect("the picture is written");
        }
    }
}

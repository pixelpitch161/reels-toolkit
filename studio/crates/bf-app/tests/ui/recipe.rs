//! The recipe sections (Task 9): seven one-line rows for each game, one open at a time, drawn in the recipe column's
//! own region (330 wide; 836 tall at the reference window, 736 at the smallest). The desk's keys go through
//! `screens::desk::keys` at the start of each frame, as the app does.

use bf_app::fixtures::recipe;
use bf_app::model::desk::{RecipeRow, RightPanel};
use bf_app::model::draft::ShowChoices;
use bf_app::model::take::Frame;
use bf_app::screens::{cards, desk, more, recipe as recipe_screen};
use bf_app::seam::Event;
use bf_app::state::{Action, AppState, ViewModel};
use bf_core::fightfile::Game;
use egui::accesskit::Role;
use egui::{Key, Rect, Ui, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{gpu, wgpu_setup};

/// The recipe column at the reference window and at the smallest.
pub const COLUMN: (f32, f32) = (330.0, 836.0);
pub const COLUMN_MIN: (f32, f32) = (330.0, 736.0);
/// The right panel at the reference window and at the smallest.
pub const PANEL: (f32, f32) = (670.0, 656.0);
pub const PANEL_MIN: (f32, f32) = (510.0, 556.0);
/// A drawer's body at the reference window and at the smallest.
pub const DRAWER: (f32, f32) = (810.0, 836.0);
pub const DRAWER_MIN: (f32, f32) = (810.0, 736.0);

/// A slot as the desk frame calls it.
pub type Slot = fn(&mut Ui, &ViewModel, &mut Vec<Action>);

/// What a slot harness keeps: the state each frame's actions go to, every action pushed, and every text copied.
pub struct Desk {
    pub state: AppState,
    pub log: Vec<Action>,
    pub copied: Vec<String>,
    slot: Slot,
}

/// `slot` drawn alone in a window `size` big (the size of its region), showing `vm`. Each frame runs the desk's
/// keys first, then draws the slot; what they push is logged and dispatched to the state, so the next frame shows
/// what it did.
pub fn slot_harness<'a>(size: (f32, f32), vm: ViewModel, slot: Slot) -> Harness<'a, Desk> {
    let desk = Desk {
        state: AppState::showing(vm),
        log: Vec::new(),
        copied: Vec::new(),
        slot,
    };
    Harness::builder()
        .with_size(egui::Vec2::new(size.0, size.1))
        .with_pixels_per_point(1.0)
        .with_render_cursor(false)
        .wgpu_setup(wgpu_setup())
        .with_context_setup(bf_app::theme::install)
        .build_ui_state(
            |ui, d: &mut Desk| {
                let mut out = Vec::new();
                desk::keys(ui.ctx(), &d.state.vm, &mut out);
                (d.slot)(ui, &d.state.vm, &mut out);
                ui.ctx().output(|o| {
                    for c in &o.commands {
                        if let egui::OutputCommand::CopyText(t) = c {
                            d.copied.push(t.clone());
                        }
                    }
                });
                for a in out {
                    d.log.push(a.clone());
                    d.state.dispatch(a);
                }
            },
            desk,
        )
}

/// The recipe column on the left (330 wide) and the right panel beside it, as the desk shows them.
fn recipe_and_panel(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    let full = ui.max_rect();
    let left = Rect::from_min_max(full.min, pos2(full.min.x + 330.0, full.max.y));
    let right = Rect::from_min_max(pos2(left.max.x, full.min.y), full.max);
    let mut l = ui.new_child(egui::UiBuilder::new().id_salt("recipe").max_rect(left));
    recipe_screen::show(&mut l, vm, out);
    let mut r = ui.new_child(egui::UiBuilder::new().id_salt("panel").max_rect(right));
    match vm.desk.right {
        RightPanel::Cards => cards::show(&mut r, vm, out),
        RightPanel::Roster { side } => recipe_screen::roster(&mut r, vm, side, out),
        RightPanel::More(row) => more::show(&mut r, vm, row, out),
    }
}

pub fn has<S>(harness: &Harness<'_, S>, label: &str) -> bool {
    harness.query_all_by_label(label).next().is_some()
}

fn open(harness: &mut Harness<'_, Desk>, row: RecipeRow) {
    harness.state_mut().state.dispatch(Action::OpenRow(Some(row)));
    harness.run();
}

#[test]
fn each_row_opens_alone() {
    let _gpu = gpu();
    let mut harness = slot_harness(COLUMN, recipe::vm(), recipe_screen::show);
    harness.run();
    let game = harness.state().state.vm.draft.game;
    for &row in RecipeRow::rows(game) {
        assert!(has(&harness, row.name()), "{} is a row", row.name());
    }
    assert!(!has(&harness, "Swap"), "every row closed");
    harness.get_by_label("Fighters").click();
    harness.run();
    assert_eq!(harness.state().state.vm.desk.open, Some(RecipeRow::Fighters));
    assert!(has(&harness, "Swap"), "Fighters is open");
    harness.get_by_label("Music").click();
    harness.run();
    assert_eq!(harness.state().state.vm.desk.open, Some(RecipeRow::Music));
    assert!(!has(&harness, "Swap"), "opening Music closed Fighters");
    assert!(has(&harness, "Re-roll music"));
    harness.get_by_label("Music").click();
    harness.run();
    assert_eq!(
        harness.state().state.vm.desk.open,
        None,
        "clicking the open row closes it"
    );
}

#[test]
fn closed_rows_say_what_is_chosen() {
    let _gpu = gpu();
    let mut vm = recipe::asked(5, 40);
    vm.draft.request.by = "@a, @b, @c, @d, @e".to_string();
    vm.draft.show = Some(ShowChoices {
        rematch_text: true,
        ..ShowChoices::of(&vm.settings)
    });
    let id = vm.history.record(vm.draft.fighters.clone(), 3, None, 1);
    vm.history.set_uploaded(id, true);
    vm.balance.running = Some((12, 29));
    let bpm = vm.draft.tempo_bpm();
    let mut harness = slot_harness(COLUMN, vm.clone(), recipe_screen::show);
    harness.run();
    let words = [
        "@a, @b +3 · 5 asked".to_string(),
        "Flute vs Tuba".to_string(),
        "Main Event · Purple · REMATCH".to_string(),
        "Balancing 12 of 29".to_string(),
        format!("Big top · {bpm:.2} bpm"),
        "3 captions ready".to_string(),
    ];
    for w in &words {
        assert!(has(&harness, w), "a closed row says {w:?}");
    }
    // nobody asked, captions edited, the health line once balanced
    let mut vm = recipe::vm();
    vm.draft.captions_edited = true;
    vm.balance.stats = Some(bf_app::seam::sample::stats());
    let mut harness = slot_harness(COLUMN, vm, recipe_screen::show);
    harness.run();
    for w in ["Nobody", "Captions edited", "Fair · Flute 47% / Trombone 53%"] {
        assert!(has(&harness, w), "a closed row says {w:?}");
    }
}

/// `text` typed on the keyboard as the app gets it: each letter's key going down, its text, the key going up.
fn type_keys<S>(harness: &mut Harness<'_, S>, text: &str) {
    for ch in text.chars() {
        let key = if ch == ' ' {
            Key::Space
        } else {
            Key::from_name(&ch.to_ascii_uppercase().to_string()).expect("a letter key")
        };
        harness.key_down(key);
        harness.event(egui::Event::Text(ch.to_string()));
        harness.key_up(key);
        harness.run();
    }
}

/// Whether the desk's letter keys acted: Theatre (F), Highlights (H), a star (S), a drawer or the next request.
fn desk_keys_acted(log: &[Action]) -> bool {
    log.iter().any(|a| {
        matches!(
            a,
            Action::Theatre(_)
                | Action::ToggleHighlights
                | Action::StarSelected
                | Action::Star(_)
                | Action::OpenDrawer(_)
                | Action::NextRequest
        )
    })
}

#[test]
fn typing_with_fighters_open_finds_and_leaves_the_desk_keys_alone() {
    let _gpu = gpu();
    // opening the row by its line, as the owner does
    let mut harness = slot_harness((1000.0, 836.0), recipe::cards(), recipe_and_panel);
    harness.run();
    harness.get_by_label("Fighters").click();
    harness.run();
    type_keys(&mut harness, "flute");
    assert_eq!(harness.state().state.vm.desk.find, "flute");
    assert!(!desk_keys_acted(&harness.state().log), "{:?}", harness.state().log);
    // the field takes the keyboard once: moved elsewhere, it stays there and the letters act on the desk again
    harness.get_by_label("Swap").focus();
    harness.run();
    harness.run();
    harness.key_press(Key::S);
    harness.run();
    assert!(
        harness.state().log.contains(&Action::StarSelected),
        "{:?}",
        harness.state().log
    );
    // choosing a corner to change, with the row already open
    let mut vm = recipe::cards();
    vm.desk.open = Some(RecipeRow::Fighters);
    let mut harness = slot_harness((1000.0, 836.0), vm, recipe_and_panel);
    harness.run();
    harness.get_by_label("Change the left corner").click();
    harness.run();
    type_keys(&mut harness, "horn sax");
    assert_eq!(harness.state().state.vm.desk.find, "horn sax");
    assert!(!desk_keys_acted(&harness.state().log), "{:?}", harness.state().log);
}

/// Choosing a corner gives the find field the keyboard. Enter there with nothing typed picks nobody: it would put the
/// roster's first fighter in the corner.
#[test]
fn enter_with_nothing_typed_picks_no_fighter() {
    let _gpu = gpu();
    let mut harness = slot_harness((1000.0, 836.0), recipe::vm(), recipe_and_panel);
    open(&mut harness, RecipeRow::Fighters);
    harness.get_by_label("Change the right corner").click();
    harness.run();
    let before = harness.state().state.vm.draft.fighters.clone();
    harness.key_press(Key::Enter);
    harness.run();
    let d = &harness.state().state;
    assert_eq!(d.vm.draft.fighters, before, "{:?}", harness.state().log);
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
fn typing_a_name_finds_a_fighter() {
    let _gpu = gpu();
    let mut harness = slot_harness((1000.0, 836.0), recipe::vm(), recipe_and_panel);
    open(&mut harness, RecipeRow::Fighters);
    harness.get_by_label("Change the right corner").click();
    harness.run();
    assert_eq!(
        harness.state().state.vm.desk.right,
        RightPanel::Roster { side: 1 },
        "the roster fills the right panel"
    );
    // choosing the corner gave the find field the keyboard
    type_keys(&mut harness, "tub");
    harness.run();
    assert_eq!(harness.state().state.vm.desk.find, "tub");
    // the roster panel lists the matches, the best first
    let mut chips: Vec<(Rect, String)> = harness
        .query_all_by_role(egui::accesskit::Role::Button)
        .filter(|n| n.rect().min.x >= 330.0)
        .filter_map(|n| n.accesskit_node().label().map(|l| (n.rect(), l)))
        .filter(|(_, l)| l != "Back to fights")
        .collect();
    chips.sort_by(|a, b| (a.0.min.y, a.0.min.x).partial_cmp(&(b.0.min.y, b.0.min.x)).unwrap());
    assert_eq!(chips.first().map(|c| c.1.as_str()), Some("Tuba"), "{chips:?}");
    harness.key_press(Key::Enter);
    harness.run();
    let d = &harness.state().state;
    assert!(
        harness.state().log.contains(&Action::PickFighter {
            side: 1,
            name: "TUBA".to_string()
        }),
        "{:?}",
        harness.state().log
    );
    assert_eq!(d.vm.draft.fighters[1], "TUBA");
    assert_eq!(d.vm.desk.right, RightPanel::Cards, "the cards come back");
    assert!(
        !harness
            .state()
            .log
            .iter()
            .any(|a| matches!(a, Action::UseSeed | Action::StarSelected)),
        "the letters and Enter typed into the field did not act on the desk"
    );
}

/// The Desk's fighter list is the draft's game's own (Task V13): in Bar Fight a new fighter, which plays Boxing only for
/// now, is not in it, nor is a section with nobody left, and one quiet line at the foot says how many are left out.
/// Looked for by name it is said to be Boxing only, and Enter picks nobody. In Boxing the list is whole, with no line.
#[test]
fn a_game_lists_only_the_fighters_it_has_moves_for() {
    let _gpu = gpu();
    let mut vm = recipe::vm();
    let new = ["TUBA", "DRUMS", "BASS DRUM"];
    bf_app::seam::sample::boxing_only(vm.roster.as_mut().expect("the sample roster"), &new);
    let mut harness = slot_harness((1000.0, 836.0), vm, recipe_and_panel);
    open(&mut harness, RecipeRow::Fighters);
    harness.get_by_label("Change the right corner").click();
    harness.run();
    let foot = "3 fighters are Boxing only for now.";
    let shown = |harness: &Harness<'_, Desk>, name: &str| {
        harness
            .query_all_by_role(Role::Button)
            .any(|n| n.accesskit_node().label().as_deref() == Some(name))
    };
    for name in ["Tuba", "Drums", "Bass drum", "Trumpet"] {
        assert!(shown(&harness, name), "{name} is in Boxing's list");
    }
    assert!(has(&harness, "Percussion") && !has(&harness, foot));

    harness.state_mut().state.dispatch(Action::SetGame(Game::BarFight));
    harness.run();
    for name in ["Tuba", "Drums", "Bass drum"] {
        assert!(!shown(&harness, name), "{name} is not in Bar Fight's list");
    }
    assert!(shown(&harness, "Trumpet"));
    assert!(has(&harness, "Brass") && !has(&harness, "Percussion"));
    // the line is under the list, inside the panel, in one piece
    let line = harness.get_by_label(foot).rect();
    let last = harness.get_by_label("Turntables").rect();
    assert!(
        line.min.y >= last.max.y && line.max.y <= 836.0 && line.min.x >= 330.0,
        "{line:?} under {last:?}"
    );

    harness.get_by_label("Change the right corner").click();
    harness.run();
    harness.get_by_label("Change the right corner").click();
    harness.run();
    type_keys(&mut harness, "tub");
    harness.run();
    assert!(has(&harness, "Tuba is Boxing only for now."));
    assert!(!has(&harness, foot), "said once");
    let before = harness.state().state.vm.draft.fighters.clone();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().state.vm.draft.fighters, before);
}

/// The Mode turned to a game without moves for one of the two (ruling R94): the corners keep both, the sentence stands
/// where the fights would be and over "Add to queue", which waits. Turned back, the fights are there again.
#[test]
fn a_mode_without_moves_says_so_and_changes_nothing() {
    let _gpu = gpu();
    let mut vm = recipe::cards();
    bf_app::seam::sample::boxing_only(vm.roster.as_mut().expect("the sample roster"), &["TROMBONE"]);
    vm.desk.open = Some(RecipeRow::Mode);
    let (seed, fights) = (vm.draft.seed, vm.shortlist.rows.len());
    assert!(seed.is_some() && fights > 0);
    let mut harness = slot_harness((1000.0, 836.0), vm, recipe_and_panel);
    harness.run();
    harness.get_by_label("Bar Fight").click();
    harness.run();
    let sentence = "Trombone has no Bar Fight moves yet, so it cannot play a Bar Fight. Pick another fighter, or set \
                    the Mode to Boxing.";
    let at: Vec<Rect> = harness.query_all_by_label(sentence).map(|n| n.rect()).collect();
    assert!(
        at.len() == 1 && at[0].min.x >= 330.0,
        "once, in the fights' place: {at:?}"
    );
    assert!(has(&harness, "Not in Bar Fight yet."), "the foot is short");
    assert!(
        !has(&harness, "All 0") && !has(&harness, "Starred 0"),
        "no chips without fights"
    );
    assert!(has(&harness, "Flute vs Trombone · 3 a side"));
    let add = harness
        .query_all_by_label("Add to queue")
        .find(|n| n.accesskit_node().role() == Role::Button)
        .expect("Add to queue");
    assert!(add.accesskit_node().is_disabled());
    // nothing to balance either: the Balance row says why and has no controls
    open(&mut harness, RecipeRow::Balance);
    assert!(!has(&harness, "More"), "no controls for a pair that cannot fight");
    open(&mut harness, RecipeRow::Mode);
    // the way out that keeps the pair
    harness.get_by_label("Make it Boxing").click();
    harness.run();
    assert_eq!(harness.state().state.vm.draft.game, Game::Boxing);
    assert!(!has(&harness, sentence));
    // back in Boxing the Mode row says who the other game leaves out
    assert!(has(&harness, "Trombone is Boxing only for now.") && !has(&harness, recipe_screen::MODE_LINE));
    let vm = &harness.state().state.vm;
    assert_eq!((vm.draft.seed, vm.shortlist.rows.len()), (seed, fights));
}

/// The Mode row (design 8.1): a switch between the games the app offers. A flip sets the game, its rows take Show's
/// place (Match in a Stage Dive, Page in a Bar Fight, whose Fighters row gains Balls a side), and the Mode row stays open
/// to flip back.
#[test]
fn the_mode_row_switches_the_game() {
    let _gpu = gpu();
    let mut harness = slot_harness(COLUMN, recipe::vm(), recipe_screen::show);
    open(&mut harness, RecipeRow::Mode);
    assert!(has(&harness, recipe_screen::MODE_LINE));
    assert!(has(&harness, "Boxing") && has(&harness, "Show") && !has(&harness, "Page"));
    harness.get_by_label("Stage Dive").click();
    harness.run();
    assert!(harness.state().log.contains(&Action::SetGame(Game::StageDive)));
    assert_eq!(harness.state().state.vm.draft.game, Game::StageDive);
    assert!(has(&harness, "Match") && !has(&harness, "Show"));
    assert_eq!(harness.state().state.vm.desk.open, Some(RecipeRow::Mode));
    harness.get_by_label("Bar Fight").click();
    harness.run();
    assert!(harness.state().log.contains(&Action::SetGame(Game::BarFight)));
    assert!(has(&harness, "Page") && !has(&harness, "Match"));
    assert_eq!(harness.state().state.vm.desk.open, Some(RecipeRow::Mode));
    open(&mut harness, RecipeRow::Fighters);
    assert!(
        has(&harness, "Flute vs Trombone · 3 a side"),
        "the row's line names the team size"
    );
    let two = harness
        .query_all_by_label("2")
        .find(|n| n.accesskit_node().role() == Role::RadioButton)
        .expect("Balls a side's 2");
    two.click();
    harness.run();
    assert_eq!(harness.state().state.vm.draft.bar.balls, 2);
    assert!(has(&harness, "Flute vs Trombone · 2 a side"));
    open(&mut harness, RecipeRow::Mode);
    harness.get_by_label("Boxing").click();
    harness.run();
    assert_eq!(harness.state().state.vm.draft.game, Game::Boxing);
    assert!(!has(&harness, recipe_screen::BALLS_A_SIDE));
}

/// The Page row (design 8.2): the page before the first turn, and the Cover and Note heads sliders with their ends in words.
/// A drag is held until it is let go of, and the page stays on screen while each step's is drawn; an arrow key steps
/// and lets go.
#[test]
fn the_page_row_holds_the_page_and_its_sliders() {
    let _gpu = gpu();
    let mut vm = recipe::vm();
    vm.draft.game = Game::BarFight;
    let mut harness = slot_harness(COLUMN, vm, recipe_screen::show);
    open(&mut harness, RecipeRow::Page);
    assert!(
        harness.state().log.contains(&Action::PageWanted),
        "Page asks for the page"
    );
    // the page comes (nothing answers in a slot harness)
    let r#gen = harness.state().state.vm.pictures.r#gen;
    let frame = Frame {
        w: 360,
        h: 196,
        rgb: vec![200; 360 * 196 * 3].into(),
    };
    harness
        .state_mut()
        .state
        .apply(Event::PagePreview { r#gen, seed: 1, frame });
    harness.run();
    for words in ["A few notes", "Lots", "All big notes", "All note heads"] {
        assert!(has(&harness, words), "{words}");
    }
    let cover = harness
        .query_all_by_label(recipe_screen::COVER)
        .find(|n| n.accesskit_node().role() == Role::Slider)
        .expect("the Cover slider");
    assert_eq!(cover.accesskit_node().numeric_value(), Some(0.5));
    let rect = cover.rect();
    let page = harness.get_by_label(recipe_screen::PAGE_PREVIEW);
    assert_eq!(page.accesskit_node().role(), Role::Image);
    let shown = page.rect();
    assert!(
        shown.left() < rect.left() && shown.right() > rect.right(),
        "the page over the sliders and their values, wider than a slider: {shown:?} over {rect:?}"
    );
    assert!(
        (shown.height() / shown.width() - 392.0 / 720.0).abs() < 0.01,
        "the page's shape: {shown:?}"
    );
    // the last of the Bar Fight settings sent (the page is asked for again in the frames after them, as nothing
    // answers here)
    let last_sent = |log: &[Action]| {
        log.iter().rev().find_map(|action| match action {
            Action::SetBarSettings { bar, released } => Some((*bar, *released)),
            _ => None,
        })
    };
    harness.state_mut().log.clear();
    harness.drag_at(rect.center());
    harness.run();
    harness.hover_at(pos2(rect.max.x - 2.0, rect.center().y));
    harness.run();
    let held = |a: &Action| matches!(a, Action::SetBarSettings { released: false, .. });
    assert!(harness.state().log.iter().any(held), "{:?}", harness.state().log);
    assert_eq!(
        harness.state().state.vm.draft.bar.cover,
        1.0,
        "the drag moves the cover"
    );
    // each step is a new fight: its page is asked for, and the page shown stays until it comes
    assert!(
        harness.state().log.contains(&Action::PageWanted),
        "the step's page: {:?}",
        harness.state().log
    );
    assert!(
        harness.state().state.vm.pictures.page.is_some(),
        "the page stays on screen while the step's is drawn"
    );
    harness.drop_at(pos2(rect.max.x - 2.0, rect.center().y));
    harness.run();
    assert!(
        matches!(last_sent(&harness.state().log), Some((bar, true)) if bar.cover == 1.0),
        "let go: {:?}",
        harness.state().log
    );
    let mix = harness
        .query_all_by_label(recipe_screen::MIX)
        .find(|n| n.accesskit_node().role() == Role::Slider)
        .expect("the Mix slider");
    mix.focus();
    harness.run();
    harness.state_mut().log.clear();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(harness.state().state.vm.draft.bar.mix, 0.45, "a twentieth");
    assert!(
        matches!(last_sent(&harness.state().log), Some((bar, true)) if bar.mix == 0.45),
        "an arrow key lets go: {:?}",
        harness.state().log
    );
    assert!(has(&harness, "Cover 100% · Note heads 45%"), "the row's line");
    // what Boxing's Show row has for this video stands under the page's own controls, and nothing starts over for it
    assert!(has(&harness, recipe_screen::FOR_THIS_VIDEO));
    let page = harness.state().state.vm.draft.bar;
    harness.get_by_label("60 fps").click();
    harness.run();
    let numbers = harness
        .query_all_by_label("Damage numbers")
        .find(|n| n.accesskit_node().role() == Role::Slider)
        .expect("the Damage numbers slider");
    numbers.focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    let vm = &harness.state().state.vm;
    let show = vm.draft.show.expect("this video's own choices");
    assert_eq!(
        (show.frame_rate, show.number_size),
        (bf_app::model::FrameRate::Fps60, 105)
    );
    assert_eq!(
        (vm.settings.number_size, vm.draft.bar),
        (100, page),
        "Settings keep the defaults"
    );
}

#[test]
fn the_arena_pictures_pick_the_arena() {
    let _gpu = gpu();
    let mut harness = slot_harness(COLUMN, recipe::arenas(), recipe_screen::show);
    open(&mut harness, RecipeRow::Show);
    assert!(
        harness.state().log.contains(&Action::PreviewsWanted),
        "Show asks for the previews"
    );
    for name in ["Original", "Main Event", "Colosseum", "Ice Rink", "Classic boxing"] {
        assert!(has(&harness, name), "the arena {name} is a picture to click");
    }
    harness.get_by_label("Colosseum").click();
    harness.run();
    assert!(harness.state().log.contains(&Action::SetVenue("colosseum".to_string())));
    assert_eq!(harness.state().state.vm.draft.venue, "colosseum");
    assert!(!has(&harness, "Classic boxing"), "the moods are the Main Event's");
    harness.get_by_label("Main Event").click();
    harness.run();
    harness.get_by_label("Classic boxing").click();
    harness.run();
    assert_eq!(harness.state().state.vm.draft.venue_mood, "classic_boxing");
    // the show choices are this video's
    harness.get_by_label("Show REMATCH in place of VS").click();
    harness.run();
    let s = &harness.state().state.vm;
    assert_eq!(s.draft.show.map(|c| c.rematch_text), Some(false));
    assert!(s.settings.rematch_text, "Settings keep the default");
}

#[test]
fn a_rematch_says_how_the_last_one_ended() {
    let _gpu = gpu();
    let mut harness = slot_harness(COLUMN, recipe::rematch(), recipe_screen::show);
    open(&mut harness, RecipeRow::Show);
    assert!(has(&harness, "Last time: Flute won, in Colosseum"));
}

/// The pictures (the arenas, a Bar Fight's page) are sized for the rows' width with the scroll bar showing, whether
/// it shows or not: at no height of the recipe does a picture row make the bar come and go every frame (a picture
/// that grew when the bar went away would make the rows overflow again).
#[test]
fn pictures_keep_the_scroll_bar_still() {
    let _gpu = gpu();
    let mut bar_fight = recipe::vm();
    bar_fight.draft.game = Game::BarFight;
    for (vm, row) in [(recipe::rematch(), RecipeRow::Show), (bar_fight, RecipeRow::Page)] {
        let mut harness = slot_harness(COLUMN, vm, recipe_screen::show);
        open(&mut harness, row);
        for height in 600..=900_u16 {
            // `run` fails when the frames never settle
            harness.set_size(vec2(COLUMN.0, f32::from(height)));
            harness.run();
        }
    }
}

#[test]
fn an_uneven_pair_offers_two_ways_out() {
    let _gpu = gpu();
    let mut harness = slot_harness(COLUMN, recipe::uneven(), recipe_screen::show);
    open(&mut harness, RecipeRow::Fighters);
    assert!(
        harness
            .query_all_by_label_contains("Uneven · Trombone wins 70%")
            .next()
            .is_some()
    );
    harness.get_by_label("Make it anyway").click();
    harness.run();
    assert!(harness.state().state.vm.filters.show_outside);
    harness.get_by_label("Also accept 1 lead change").click();
    harness.run();
    assert_eq!(harness.state().state.vm.filters.min_lead_changes, 1);
    // a fair pair says nothing
    let mut harness = slot_harness(COLUMN, recipe::vm(), recipe_screen::show);
    open(&mut harness, RecipeRow::Fighters);
    assert!(!has(&harness, "Make it anyway"));
}

#[test]
fn the_fighters_row_names_the_pair_rules() {
    let _gpu = gpu();
    let mut vm = recipe::vm();
    vm.pair_rules = vec!["A live lance knocks a risen cobra flat.".to_string()];
    let mut harness = slot_harness(COLUMN, vm, recipe_screen::show);
    open(&mut harness, RecipeRow::Fighters);
    assert!(has(&harness, recipe_screen::PAIR_RULES));
    assert!(has(&harness, "A live lance knocks a risen cobra flat."));
    // a pair with no rules of its own shows no such line
    let mut harness = slot_harness(COLUMN, recipe::vm(), recipe_screen::show);
    open(&mut harness, RecipeRow::Fighters);
    assert!(!has(&harness, recipe_screen::PAIR_RULES));
}

#[test]
fn copy_puts_the_caption_on_the_clipboard() {
    let _gpu = gpu();
    let vm = recipe::vm();
    let tiktok = vm.draft.captions.tiktok.clone();
    let mut harness = slot_harness(COLUMN, vm, recipe_screen::show);
    open(&mut harness, RecipeRow::Caption);
    harness.get_by_label("Copy the TikTok caption").click();
    harness.run();
    assert_eq!(harness.state().copied, [tiktok]);
}

#[test]
fn the_recipe_fits_the_smallest_window() {
    let _gpu = gpu();
    let mut harness = slot_harness(COLUMN_MIN, recipe::asked(40, 600), recipe_screen::show);
    open(&mut harness, RecipeRow::Request);
    let inside = Rect::from_min_size(pos2(0.0, 0.0), vec2(COLUMN_MIN.0, COLUMN_MIN.1));
    let controls = [
        "Mode",
        "Request",
        "Fighters",
        "Show",
        "Balance",
        "Music",
        "Caption",
        "Requested by",
        "Their comment",
        "Their pick",
        "How many asked",
        "Add to queue",
    ];
    for name in controls {
        let rect = harness.get_by_label(name).rect();
        assert!(
            inside.contains_rect(rect),
            "{name} is on screen at 1280 × 800: {rect:?}"
        );
    }
    // the asks scroll in their own list; the first is there
    assert!(
        harness
            .query_all_by_label_contains("@sample_fan_00 (YT)")
            .next()
            .is_some()
    );
    // every other row opened alone fits too, in each game
    for row in [
        RecipeRow::Mode,
        RecipeRow::Fighters,
        RecipeRow::Show,
        RecipeRow::Balance,
        RecipeRow::Music,
        RecipeRow::Caption,
    ] {
        open(&mut harness, row);
        for name in ["Caption", "Add to queue"] {
            let rect = harness.get_by_label(name).rect();
            assert!(inside.contains_rect(rect), "{name} with {row:?} open: {rect:?}");
        }
    }
    let mut vm = recipe::asked(40, 600);
    vm.draft.game = Game::BarFight;
    let mut harness = slot_harness(COLUMN_MIN, vm, recipe_screen::show);
    for row in [RecipeRow::Mode, RecipeRow::Fighters, RecipeRow::Page] {
        open(&mut harness, row);
        for name in ["Caption", "Add to queue"] {
            let rect = harness.get_by_label(name).rect();
            assert!(
                inside.contains_rect(rect),
                "{name} with {row:?} open in a Bar Fight: {rect:?}"
            );
        }
    }
}

/// The Render fixture (a take, ffmpeg found, the queue running) with the output folder missing: "Add to queue" waits
/// for the folder alone.
fn folder_missing() -> ViewModel {
    let mut vm = bf_app::fixtures::render::vm();
    vm.folder = bf_app::model::library::FolderState::Missing;
    vm
}

/// The words for a missing output folder, as `why_not_add` says them.
fn missing_words(vm: &ViewModel) -> String {
    format!(
        "The output folder {} is missing. Create it, or choose another folder.",
        vm.settings.output_folder.display()
    )
}

/// The right panel alone, as the desk draws it.
fn panel_only(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    if let RightPanel::More(row) = vm.desk.right {
        more::show(ui, vm, row, out);
    }
}

/// A missing output folder is said in words in the Caption row's More, with "Create folder" (as the Render screen
/// had it); a folder that cannot be written to is said there too, with no "Create folder".
#[test]
fn the_caption_more_says_the_folder_is_missing_and_creates_it() {
    let _gpu = gpu();
    let mut vm = folder_missing();
    vm.desk.right = RightPanel::More(RecipeRow::Caption);
    let words = missing_words(&vm);
    for size in [PANEL, PANEL_MIN] {
        let mut harness = slot_harness(size, vm.clone(), panel_only);
        harness.run();
        assert!(has(&harness, &words), "the folder's problem in words at {size:?}");
        let inside = Rect::from_min_size(pos2(0.0, 0.0), vec2(size.0, size.1));
        let create = harness.get_by_label("Create folder").rect();
        assert!(
            inside.contains_rect(create),
            "Create folder on screen at {size:?}: {create:?}"
        );
        harness.get_by_label("Create folder").click();
        harness.run();
        assert!(
            harness.state().log.contains(&Action::CreateFolder),
            "{:?}",
            harness.state().log
        );
    }
    let mut vm = bf_app::fixtures::render::vm();
    vm.desk.right = RightPanel::More(RecipeRow::Caption);
    vm.folder = bf_app::model::library::FolderState::NotWritable("Access is denied.".to_string());
    let mut harness = slot_harness(PANEL, vm.clone(), panel_only);
    harness.run();
    let words = format!(
        "The output folder {} cannot be written to. Choose another folder.",
        vm.settings.output_folder.display()
    );
    assert!(has(&harness, &words));
    assert!(!has(&harness, "Create folder"));
    // a folder that can be used says nothing of the kind
    let mut vm = bf_app::fixtures::render::vm();
    vm.desk.right = RightPanel::More(RecipeRow::Caption);
    let mut harness = slot_harness(PANEL, vm, panel_only);
    harness.run();
    assert!(!has(&harness, "Create folder"));
}

/// Why "Add to queue" waits is shown as text at the recipe's foot, not only when its button is hovered; with the
/// folder missing, "Create folder" stands beside it. Both fit at the smallest window, with any row open.
#[test]
fn the_recipe_foot_says_why_add_to_queue_waits() {
    let _gpu = gpu();
    let inside = Rect::from_min_size(pos2(0.0, 0.0), vec2(COLUMN_MIN.0, COLUMN_MIN.1));
    for game in bf_app::model::draft::GAMES {
        let mut vm = folder_missing();
        vm.draft.game = game;
        let words = missing_words(&vm);
        let mut harness = slot_harness(COLUMN_MIN, vm, recipe_screen::show);
        for &row in RecipeRow::rows(game) {
            open(&mut harness, row);
            for name in [words.as_str(), "Create folder", "Add to queue", row.name()] {
                let rect = harness.get_by_label(name).rect();
                assert!(
                    inside.contains_rect(rect),
                    "{name} with {row:?} open ({game:?}): {rect:?}"
                );
            }
        }
    }
    let vm = folder_missing();
    let mut harness = slot_harness(COLUMN_MIN, vm, recipe_screen::show);
    harness.run();
    harness.get_by_label("Create folder").click();
    harness.run();
    assert!(harness.state().log.contains(&Action::CreateFolder));
    // the base has no fight picked: it says so
    let mut harness = slot_harness(COLUMN, recipe::vm(), recipe_screen::show);
    harness.run();
    let why = bf_app::state::queue_run::why_not_add(&harness.state().state.vm).expect("it waits");
    assert!(has(&harness, &why), "{why:?} is shown");
    assert!(!has(&harness, "Create folder"));
    // nothing waits: no words
    let mut harness = slot_harness(COLUMN, bf_app::fixtures::render::vm(), recipe_screen::show);
    harness.run();
    assert_eq!(bf_app::state::queue_run::why_not_add(&harness.state().state.vm), None);
    assert!(!has(&harness, "Create folder"));
}

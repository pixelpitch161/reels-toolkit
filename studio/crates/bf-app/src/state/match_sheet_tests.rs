//! State tests of Stage Dive's Match row and its setup sheet: the kinds of fight, the fighters, the drag on the big map,
//! the stage menu with the user's own stages, and the stage builder.

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::desk::{Drawer, RecipeRow, SheetPage};
use crate::model::draft::{DiveDraft, Kind, Start};
use crate::model::stage_builder::Brush;
use crate::model::stages::{OwnStage, StageBook, StageChoice};
use crate::state::match_sheet::{BuildAction, MatchAction, SURPRISE_NAME, StageAction};

fn sheet(a: MatchAction) -> Action {
    Action::Match(a)
}

fn stage(a: StageAction) -> Action {
    Action::Match(MatchAction::Stage(a))
}

fn build(a: BuildAction) -> Action {
    Action::Match(MatchAction::Build(a))
}

fn on(key: &str) -> StageChoice {
    StageChoice::of_key(key)
}

fn own(name: &str, rows: &[&str]) -> OwnStage {
    OwnStage {
        name: name.to_string(),
        rows: rows.iter().map(|r| (*r).to_string()).collect(),
    }
}

/// Everybody in the desk's match, by spot.
fn everyone(s: &AppState) -> Vec<String> {
    s.vm.draft.dive.everyone(&s.vm.draft.fighters)
}

/// The stage books among `effects`, in order.
fn saved(effects: &[Effect]) -> Vec<&StageBook> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::SaveStages(book) => Some(book),
            _ => None,
        })
        .collect()
}

fn page(s: &AppState) -> &SheetPage {
    &s.vm.desk.sheet.as_ref().expect("the sheet is open").page
}

/// A Stage Dive of FLUTE vs TROMBONE (three a side, from Line) whose fighters are described and whose search runs, with
/// the setup sheet open.
fn open_sheet() -> AppState {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::StageDive));
    searching(&mut s);
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    assert!(s.vm.desk.sheet.is_some(), "the Match row opens the sheet");
    s
}

/// The Match row opens the sheet over the desk rather than opening under its line; only a Stage Dive has it. A change
/// of game closes it.
#[test]
fn the_match_row_opens_the_sheet() {
    let mut s = ready();
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    assert_eq!(
        (s.vm.desk.open, s.vm.desk.sheet.is_some()),
        (None, false),
        "boxing has no Match row"
    );
    s.dispatch(Action::SetGame(Game::StageDive));
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    assert_eq!((s.vm.desk.open, s.vm.desk.sheet.is_some()), (None, true));
    s.dispatch(Action::SetGame(Game::Boxing));
    assert!(s.vm.desk.sheet.is_none(), "closed with the game");
}

/// Escape closes what opened last: the picker, the builder, the stage menu, then the sheet.
#[test]
fn escape_goes_back_page_by_page() {
    let mut s = open_sheet();
    s.dispatch(stage(StageAction::Menu));
    s.dispatch(stage(StageAction::New));
    assert!(matches!(page(&s), SheetPage::Builder(_)));
    s.dispatch(Action::Escape);
    assert!(matches!(page(&s), SheetPage::Stages(_)));
    s.dispatch(Action::Escape);
    assert_eq!(page(&s), &SheetPage::Fight);
    s.dispatch(sheet(MatchAction::Pick(Some(2))));
    s.dispatch(Action::Escape);
    assert_eq!(
        s.vm.desk.sheet.as_ref().map(|v| v.picking),
        Some(None),
        "the picker first"
    );
    s.dispatch(Action::Escape);
    assert!(s.vm.desk.sheet.is_none());
}

/// Another kind keeps the fighters and the stage as far as they fit: a Free For All fills its other spots from the
/// roster, nobody twice, and Teams finds its two sides again. The numbers stay within the kind's own.
#[test]
fn another_kind_keeps_who_fights() {
    let mut s = open_sheet();
    s.dispatch(stage(StageAction::Use(on("field"))));
    s.dispatch(sheet(MatchAction::SetSpot {
        spot: 1,
        name: "TUBA".to_string(),
    }));
    let teams = everyone(&s);
    assert_eq!(teams, ["FLUTE", "TUBA", "FLUTE", "TROMBONE", "TROMBONE", "TROMBONE"]);

    let generation = s.generation();
    let fx = s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    let all = everyone(&s);
    assert_eq!(all[..3], ["FLUTE", "TROMBONE", "TUBA"], "the teams' own first: {all:?}");
    assert_eq!((all.len(), s.vm.draft.dive.start), (4, Start::Apart));
    assert!(
        all.iter().all(|name| all.iter().filter(|n| *n == name).count() == 1),
        "{all:?}"
    );
    assert_eq!(s.vm.draft.dive.stage, on("field"));
    assert_eq!(
        (s.generation(), count(&fx, is_describe)),
        (generation + 1, 1),
        "another match-up"
    );
    for (asked, players) in [(9, 6), (1, 3)] {
        s.dispatch(sheet(MatchAction::SetPlayers(asked)));
        assert_eq!(
            (s.vm.draft.dive.players, everyone(&s).len()),
            (players, usize::from(players))
        );
    }

    s.dispatch(sheet(MatchAction::SetKind(Kind::Teams)));
    assert_eq!((everyone(&s), s.vm.draft.dive.start), (teams, Start::Line));
    for (asked, a_side) in [(9, 4), (1, 2)] {
        s.dispatch(sheet(MatchAction::SetASide(asked)));
        assert_eq!(s.vm.draft.dive.counts(), [a_side; 2], "the same number on both");
    }
    s.dispatch(sheet(MatchAction::SetKind(Kind::Duel)));
    assert_eq!(everyone(&s), ["FLUTE", "TROMBONE"]);
}

/// The picker puts a fighter on its spot and closes; the pair are the two teams' first ones. Both teams can't be the
/// same instrument, and one button makes a team one instrument again.
#[test]
fn the_picker_puts_a_fighter_on_its_spot() {
    let mut s = open_sheet();
    let put = |s: &mut AppState, spot: usize, name: &str| {
        s.dispatch(sheet(MatchAction::Pick(Some(spot))));
        s.dispatch(sheet(MatchAction::SetSpot {
            spot,
            name: name.to_string(),
        }));
    };
    put(&mut s, 5, "OBOE");
    assert_eq!(
        s.vm.desk.sheet.as_ref().map(|v| v.picking),
        Some(None),
        "it closes once one is picked"
    );
    assert_eq!(everyone(&s)[3..], ["TROMBONE", "TROMBONE", "OBOE"]);
    put(&mut s, 0, "TUBA");
    assert_eq!(
        s.vm.draft.fighters,
        pair_of("TUBA", "TROMBONE"),
        "the team's first is the pair's"
    );
    assert_eq!(
        everyone(&s)[..3],
        ["TUBA", "FLUTE", "FLUTE"],
        "the others of its team stay"
    );
    put(&mut s, 1, "NOBODY");
    assert_eq!(everyone(&s)[1], "FLUTE", "nobody the roster lacks");
    s.dispatch(sheet(MatchAction::AllOne(0)));
    assert_eq!(everyone(&s)[..3], ["TUBA"; 3]);
    s.dispatch(sheet(MatchAction::AllOne(1)));
    // all Tuba against all Trombone: a second Trombone's team is no fight
    s.dispatch(sheet(MatchAction::SetKind(Kind::Duel)));
    assert_eq!(
        AppState::spot_refused(&s.vm, 0, "TROMBONE"),
        None,
        "one on one, the two change places"
    );
    s.dispatch(sheet(MatchAction::SetKind(Kind::Teams)));
    s.dispatch(sheet(MatchAction::SetASide(2)));
    put(&mut s, 1, "TROMBONE");
    let before = s.vm.draft.clone();
    assert_eq!(
        AppState::spot_refused(&s.vm, 0, "TROMBONE"),
        Some(super::match_sheet::BOTH_ONE)
    );
    put(&mut s, 0, "TROMBONE");
    assert_eq!(s.vm.draft, before);
}

/// The picker closes when its spot may be gone.
#[test]
fn another_number_closes_the_picker() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    s.dispatch(sheet(MatchAction::SetPlayers(6)));
    s.dispatch(sheet(MatchAction::Pick(Some(5))));
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.picking), Some(5));
    s.dispatch(sheet(MatchAction::SetPlayers(3)));
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.picking), None);
    s.dispatch(sheet(MatchAction::Pick(Some(5))));
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.picking), None, "no such spot");
}

/// A drag takes a fighter to any square of floor, never into a gap or off the stage; onto another fighter the two
/// change places. It is a new fight of the same match-up, by hand from then on.
#[test]
fn a_drag_goes_where_there_is_floor() {
    let mut s = open_sheet();
    s.dispatch(stage(StageAction::Use(on("twin"))));
    let map = s.vm.draft.dive.map().expect("the twin islands");
    let start = s.vm.draft.dive.places().expect("a start");
    let squares = || (0..map.h()).flat_map(|r| (0..map.w()).map(move |c| [c, r]));
    let floor = |[c, r]: [u8; 2]| map.on(bf_dive::stage::Sq::new(c as i8, r as i8));
    let gap = squares().find(|&at| !floor(at)).expect("a gap");
    let free = squares()
        .find(|&at| floor(at) && !start.contains(&at))
        .expect("free floor");

    for (spot, to) in [(0, gap), (0, [map.w(), 0]), (9, free)] {
        let (before, generation) = (s.vm.draft.dive.clone(), s.generation());
        s.dispatch(sheet(MatchAction::Move { spot, to }));
        assert_eq!(
            (&s.vm.draft.dive, s.generation()),
            (&before, generation),
            "spot {spot} to {to:?}"
        );
    }
    let generation = s.generation();
    let fx = s.dispatch(sheet(MatchAction::Move { spot: 0, to: free }));
    let mut moved = start.clone();
    moved[0] = free;
    assert_eq!(
        (s.vm.draft.dive.start, s.vm.draft.dive.places()),
        (Start::Hand, Some(moved.clone()))
    );
    assert_eq!(
        (s.generation(), count(&fx, is_describe)),
        (generation + 1, 0),
        "the same match-up"
    );
    let to = moved[5];
    s.dispatch(sheet(MatchAction::Move { spot: 0, to }));
    moved.swap(0, 5);
    assert_eq!(s.vm.draft.dive.places(), Some(moved));
    // a start chosen again forgets the moves
    s.dispatch(sheet(MatchAction::SetStart(Start::Line)));
    assert_eq!(s.vm.draft.dive.places(), Some(start));
}

/// Each kind has its own starts; the dice again is another roll, and they are rolled again for another kind.
#[test]
fn the_dice_roll_again() {
    let mut s = open_sheet();
    s.dispatch(stage(StageAction::Use(on("field"))));
    s.dispatch(sheet(MatchAction::SetStart(Start::Apart)));
    assert_eq!(s.vm.draft.dive.start, Start::Line, "Apart is a Free For All's");
    let mut rolls = Vec::new();
    for _ in 0..4 {
        s.dispatch(sheet(MatchAction::SetStart(Start::Dice)));
        rolls.push(s.vm.draft.dive.places().expect("everyone has a square"));
    }
    assert!(rolls.windows(2).any(|w| w[0] != w[1]), "{rolls:?}");
    s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    assert_eq!((s.vm.draft.dive.start, s.vm.draft.dive.squares.len()), (Start::Dice, 4));
    s.dispatch(sheet(MatchAction::SetStart(Start::Wall)));
    assert_eq!(s.vm.draft.dive.start, Start::Dice, "a Free For All has no Wall");
}

/// While the sheet is open Balance sets the match's dials after every change, so the sheet can say whom the stage
/// helps; Find fights waits for Done.
#[test]
fn find_fights_waits_for_done() {
    let mut s = open_sheet();
    let fx = s.dispatch(stage(StageAction::Use(on("pit"))));
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (1, 0),
        "{fx:?}"
    );
    let fx = s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance: super::dive_balance_tests::answer(&[0.48, 0.52]),
    });
    assert_eq!(count(&fx, is_start_search), 0, "{fx:?}");
    let fx = s.dispatch(sheet(MatchAction::Done));
    assert!(s.vm.desk.sheet.is_none());
    assert!(
        matches!(&sent(&fx)[..], [Command::StartSearch { draft, .. }] if draft.dive.stage == on("pit")),
        "{fx:?}"
    );
}

/// The sheet belongs to the desk: leaving the desk or opening a drawer is Done, and the drawer's Escape is the drawer's.
#[test]
fn leaving_the_desk_closes_the_sheet() {
    let mut s = open_sheet();
    go(&mut s, View::Episodes);
    assert!(s.vm.desk.sheet.is_none());
    go(&mut s, View::Desk);
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    s.dispatch(Action::OpenDrawer(Drawer::Queue));
    assert_eq!(
        (s.vm.desk.sheet.is_some(), s.vm.desk.drawer),
        (false, Some(Drawer::Queue))
    );
    s.dispatch(Action::Escape);
    assert_eq!(s.vm.desk.drawer, None);
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    go(&mut s, View::Desk);
    assert!(s.vm.desk.sheet.is_some(), "the desk again leaves it open");
}

/// Surprise me puts the fight on a stage that everybody fits on, another one each time. With the switch on, every new
/// fight gets one; the switch is saved with the user's stages.
#[test]
fn surprise_me_rolls_a_new_stage() {
    let mut s = open_sheet();
    s.dispatch(stage(StageAction::Menu));
    let mut seen = Vec::new();
    for _ in 0..3 {
        s.dispatch(stage(StageAction::Surprise));
        assert_eq!(page(&s), &SheetPage::Fight, "back to the fight");
        assert_eq!(s.vm.draft.dive.stage.name(), SURPRISE_NAME);
        assert_eq!(s.vm.draft.dive.trouble(&s.vm.draft.fighters), None);
        let map = s.vm.draft.dive.map().expect("a stage");
        assert!(!seen.contains(&map));
        seen.push(map);
    }
    s.dispatch(stage(StageAction::Use(on("club"))));
    s.dispatch(sheet(MatchAction::Done));
    s.dispatch(pick(1, "TUBA"));
    assert_eq!(s.vm.draft.dive.stage, on("club"), "the switch is off");

    let fx = s.dispatch(sheet(MatchAction::Open));
    assert!(saved(&fx).is_empty());
    let fx = s.dispatch(stage(StageAction::SurpriseEvery(true)));
    assert!(matches!(&saved(&fx)[..], [book] if book.surprise), "{fx:?}");
    assert_eq!(s.vm.draft.dive.stage, on("club"), "the fight on the desk stays");
    s.dispatch(sheet(MatchAction::Done));
    s.dispatch(pick(1, "OBOE"));
    let first = s.vm.draft.dive.stage.clone();
    assert_eq!(first.name(), SURPRISE_NAME);
    s.dispatch(pick(0, "TUBA"));
    assert_ne!(s.vm.draft.dive.stage, first);
}

/// The user's own stages: renamed, the fight on one goes along; deleted only once asked, and the fight keeps its copy.
#[test]
fn own_stages_are_renamed_and_deleted() {
    let mut s = open_sheet();
    let square = own("Square", &["#####", "#####", "#####", "#####", "#####"]);
    let stages = StageBook {
        surprise: false,
        stages: vec![square.clone(), own("Other", &["####", "####", "####", "####"])],
    };
    s.set_stages(stages);
    s.dispatch(stage(StageAction::Use(StageChoice::Own(square.clone()))));
    s.dispatch(stage(StageAction::Menu));
    let rename = |to: &str| StageAction::Rename(Some(("Square".to_string(), to.to_string())));
    // a name another one has is not taken
    s.dispatch(stage(rename("other")));
    assert!(saved(&s.dispatch(stage(StageAction::TakeName))).is_empty());
    s.dispatch(stage(rename(" The yard ")));
    let fx = s.dispatch(stage(StageAction::TakeName));
    assert!(matches!(&saved(&fx)[..], [book] if book.get("The yard").is_some() && book.get("Square").is_none()));
    let yard = StageChoice::Own(OwnStage {
        name: "The yard".to_string(),
        rows: square.rows,
    });
    assert_eq!(s.vm.draft.dive.stage, yard);

    let ask = |name: Option<&str>| StageAction::AskDelete(name.map(str::to_string));
    assert!(
        saved(&s.dispatch(stage(ask(Some("The yard"))))).is_empty(),
        "asked first"
    );
    assert!(matches!(page(&s), SheetPage::Stages(menu) if menu.deleting.as_deref() == Some("The yard")));
    let fx = s.dispatch(stage(StageAction::Delete("The yard".to_string())));
    assert!(matches!(&saved(&fx)[..], [book] if book.stages.len() == 1), "{fx:?}");
    assert_eq!(s.vm.draft.dive.stage, yard, "the fight keeps its own copy");
}

/// The builder: painted square by square, said what is wrong meanwhile, saved under a name and used; opened again, it
/// changes that stage in its place.
#[test]
fn a_built_stage_is_kept_and_used() {
    let mut s = open_sheet();
    s.dispatch(stage(StageAction::New));
    s.dispatch(build(BuildAction::Mirror(None)));
    let SheetPage::Builder(b) = page(&s) else {
        panic!("the builder");
    };
    let (name, map) = (b.name.clone(), b.map());
    // painted away square by square, but for the last one: Save does nothing then
    let on_grid = |s: &AppState| {
        let SheetPage::Builder(b) = page(s) else {
            panic!("the builder");
        };
        let grid = (0..crate::model::stage_builder::ROWS)
            .flat_map(|r| (0..crate::model::stage_builder::COLS).map(move |c| (c, r)));
        grid.filter(|&(c, r)| b.cell(c, r) != crate::model::stage_builder::Cell::Gap)
            .collect::<Vec<_>>()
    };
    let all = on_grid(&s);
    s.dispatch(build(BuildAction::Brush(Brush::Gap)));
    for &at in &all {
        s.dispatch(build(BuildAction::Paint(at)));
    }
    s.dispatch(build(BuildAction::Lift));
    assert_eq!(on_grid(&s).len(), 1);
    assert!(
        saved(&s.dispatch(build(BuildAction::Save))).is_empty(),
        "too small to keep"
    );
    s.dispatch(build(BuildAction::Undo));
    assert_eq!(on_grid(&s), all, "one stroke, one undo");

    s.dispatch(build(BuildAction::Name("  My place ".to_string())));
    let fx = s.dispatch(build(BuildAction::Save));
    let mine = own("My place", &map.rows().iter().map(String::as_str).collect::<Vec<_>>());
    assert_ne!(name, mine.name);
    assert!(
        matches!(&saved(&fx)[..], [book] if book.stages == [mine.clone()]),
        "{fx:?}"
    );
    assert_eq!(
        (page(&s), &s.vm.draft.dive.stage),
        (&SheetPage::Fight, &StageChoice::Own(mine.clone()))
    );

    // the fight's own stage again: changed in its place
    s.dispatch(stage(StageAction::Edit(None)));
    let SheetPage::Builder(b) = page(&s) else {
        panic!("the builder");
    };
    assert_eq!((b.name.as_str(), b.was.as_deref()), ("My place", Some("My place")));
    s.dispatch(build(BuildAction::Roll));
    let fx = s.dispatch(build(BuildAction::Save));
    assert!(
        matches!(&saved(&fx)[..], [book] if book.stages.len() == 1 && book.stages[0] != mine),
        "{fx:?}"
    );
}

/// A stage in pieces is refused until the bridges are there, which one button puts in.
#[test]
fn link_them_up_mends_a_stage_in_pieces() {
    let mut s = open_sheet();
    s.set_stages(StageBook {
        surprise: false,
        stages: vec![own("Two rooms", &["#####", "#####", ".....", "#####", "#####"])],
    });
    s.dispatch(stage(StageAction::Edit(Some("Two rooms".to_string()))));
    assert!(
        saved(&s.dispatch(build(BuildAction::Save))).is_empty(),
        "nobody could cross"
    );
    s.dispatch(build(BuildAction::LinkUp));
    let fx = s.dispatch(build(BuildAction::Save));
    let [book] = &saved(&fx)[..] else {
        panic!("{fx:?}");
    };
    let map = book.stages[0].map().expect("a stage");
    assert!(map.check(2).is_ok() && map.rows()[2].contains('='), "{:?}", map.rows());
}

/// The stage the desk offers in place of one that does not do is taken with one press, the sheet closed or not.
#[test]
fn the_offered_stage_is_taken_from_the_desk() {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::StageDive));
    described(&mut s);
    s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance: crate::model::balance::DiveBalance {
            trouble: Some("Fights take too long here.".to_string()),
            offer: Some(on("pit")),
            ..super::dive_balance_tests::answer(&[0.5, 0.5])
        },
    });
    assert!(s.vm.desk.sheet.is_none());
    let fx = s.dispatch(sheet(MatchAction::TakeOffer(on("pit"))));
    assert_eq!(s.vm.draft.dive.stage, on("pit"));
    assert_eq!(
        (count(&fx, is_auto_balance), s.vm.desk.sheet.is_none()),
        (1, true),
        "{fx:?}"
    );
}

/// The Mode row's third choice: Stage Dive describes its match-up and runs Balance, then Find fights, for it; flipping
/// back, the other game's numbers are kept and its search goes on.
#[test]
fn flipping_to_stage_dive_runs_it_and_back_goes_on() {
    let mut s = ready();
    searching(&mut s);
    let fx = s.dispatch(Action::SetGame(Game::StageDive));
    assert_eq!((count(&fx, is_describe), count(&fx, is_auto_balance)), (1, 0), "{fx:?}");
    assert_eq!(s.vm.draft.dive, DiveDraft::default(), "Teams 3 v 3 on the plain square");
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
    let fx = s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance: super::dive_balance_tests::answer(&[0.48, 0.52]),
    });
    assert_eq!(count(&fx, is_start_search), 1, "{fx:?}");
    let mut fx = s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(count(&fx, is_describe), 1);
    fx.extend(described(&mut s));
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (0, 1),
        "{fx:?}"
    );
}

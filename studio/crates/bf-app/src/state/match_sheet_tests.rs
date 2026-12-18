//! State tests of Stage Dive's Match row and its setup sheet (Task 22): the sheet's controls, the drag on the stage
//! map, the auto fills and the fairness line's test fights (answered by the engine), and Done.

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::desk::{Drawer, RecipeRow};
use crate::model::draft::{Fill, Kind, Place, Start, StartChoice};
use crate::seam::sample;
use crate::state::match_sheet::MatchAction;

fn sheet(a: MatchAction) -> Action {
    Action::Match(a)
}

fn is_test(c: &Command) -> bool {
    matches!(c, Command::TestMatch { .. })
}

fn is_fill(c: &Command) -> bool {
    matches!(c, Command::FillPlaces { .. })
}

/// A Stage Dive of FLUTE vs TROMBONE (squads of three, from Line) whose fighters are described and whose search runs,
/// with the setup sheet open.
fn open_sheet() -> AppState {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::StageDive));
    searching(&mut s);
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    assert!(s.vm.desk.sheet.is_some(), "the Match row opens the sheet");
    s
}

fn place(name: &str) -> Place {
    Place {
        name: Some(name.to_string()),
        locked: false,
    }
}

/// The Match row opens the sheet over the desk rather than opening under its line; only a Stage Dive shows it. A
/// change of game closes the sheet.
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

/// A drag on the stage map moves a fighter square to square inside its own half, never onto another fighter, off
/// the stage or onto the middle column of an odd stage; a Free For All's fighters go anywhere free. A moved start is
/// by hand and remembers the start it came from (ruling 60), and choosing a start again clears that.
#[test]
fn sheet_drag_keeps_halves() {
    let mut s = open_sheet();
    // squads of three on Auto's 7 by 7, from Line: the left side in column 1, the right in column 5
    let d = &s.vm.draft.dive;
    assert_eq!((d.stage_side(), d.squares().len()), (7, 6));
    let squares = d.squares();
    assert!(
        squares[..3].iter().all(|sq| sq[0] < 3) && squares[3..].iter().all(|sq| sq[0] > 3),
        "{squares:?}"
    );

    let refused = |s: &mut AppState, fighter: usize, to: [u8; 2]| {
        let before = s.vm.draft.dive.clone();
        let generation = s.generation();
        s.dispatch(sheet(MatchAction::Move { fighter, to }));
        assert_eq!(s.vm.draft.dive, before, "fighter {fighter} to {to:?}");
        assert_eq!(s.generation(), generation);
    };
    refused(&mut s, 0, [4, 2]); // the other half
    refused(&mut s, 0, [3, 2]); // the middle column
    refused(&mut s, 0, squares[1]); // onto a teammate
    refused(&mut s, 3, squares[0]); // onto an enemy
    refused(&mut s, 0, [7, 0]); // off the stage
    refused(&mut s, 9, [0, 0]); // nobody

    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Arrow)));
    let arrow = s.vm.draft.dive.squares();
    let generation = s.generation();
    let fx = s.dispatch(sheet(MatchAction::Move { fighter: 0, to: [0, 6] }));
    let mut moved = arrow.clone();
    moved[0] = [0, 6];
    assert_eq!(s.vm.draft.dive.start, Start::Hand(moved.clone()));
    assert_eq!(s.vm.draft.dive.moved_from, Some(StartChoice::Arrow));
    assert_eq!(s.generation(), generation + 1, "a new fight of the same match-up");
    assert_eq!(count(&fx, is_describe), 0, "{fx:?}");
    // the right side within its own half
    s.dispatch(sheet(MatchAction::Move { fighter: 4, to: [6, 6] }));
    moved[4] = [6, 6];
    assert_eq!(s.vm.draft.dive.start, Start::Hand(moved.clone()));
    assert_eq!(s.vm.draft.dive.moved_from, Some(StartChoice::Arrow), "still from Arrow");
    // the file still says hand, and the draft's remembered start is left out of a draft that has none
    let settings = s.vm.draft.dive.settings(&s.vm.draft.fighters);
    assert_eq!((settings.start.as_str(), settings.squares), ("hand", moved));
    // choosing a start again clears it
    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Wall)));
    assert_eq!(
        (&s.vm.draft.dive.start, s.vm.draft.dive.moved_from),
        (&Start::Wall, None)
    );

    // a Free For All: anywhere free
    s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    s.dispatch(sheet(MatchAction::SetPlace {
        place: 0,
        name: "TUBA".to_string(),
    }));
    s.dispatch(sheet(MatchAction::SetPlace {
        place: 1,
        name: "OBOE".to_string(),
    }));
    let ring = s.vm.draft.dive.squares();
    assert_eq!(ring.len(), 4);
    refused(&mut s, 0, ring[2]);
    s.dispatch(sheet(MatchAction::Move { fighter: 0, to: [2, 2] }));
    let mut moved = ring.clone();
    moved[0] = [2, 2];
    assert_eq!(s.vm.draft.dive.start, Start::Hand(moved));
    assert_eq!(s.vm.draft.dive.moved_from, Some(StartChoice::Ring));
}

/// Stage's − and + go from 5 by 5 to 8 by 8 and stop there; the first step starts from the size Auto gives the
/// head count, and Auto goes back to it. Each change is a new fight of the same match-up.
#[test]
fn stage_minus_plus_range() {
    let mut s = open_sheet();
    assert_eq!((s.vm.draft.dive.stage, s.vm.draft.dive.stage_side()), (None, 7));
    s.dispatch(sheet(MatchAction::StageStep(1)));
    assert_eq!(s.vm.draft.dive.stage, Some(8));
    let generation = s.generation();
    let fx = s.dispatch(sheet(MatchAction::StageStep(1)));
    assert_eq!(s.vm.draft.dive.stage, Some(8), "8 by 8 at most");
    assert_eq!(s.generation(), generation);
    assert!(sent(&fx).is_empty(), "{fx:?}");
    for _ in 0..5 {
        s.dispatch(sheet(MatchAction::StageStep(-1)));
    }
    assert_eq!(s.vm.draft.dive.stage, Some(5), "5 by 5 at least");
    let generation = s.generation();
    let fx = s.dispatch(sheet(MatchAction::StageAuto));
    assert_eq!((s.vm.draft.dive.stage, s.vm.draft.dive.stage_side()), (None, 7));
    assert_eq!((s.generation(), count(&fx, is_describe)), (generation + 1, 0));
    // from Auto, − starts from the head count's size: a one on one's 5 by 5 stays
    s.dispatch(sheet(MatchAction::SetKind(Kind::Duel)));
    assert_eq!(s.vm.draft.dive.stage_side(), 5);
    s.dispatch(sheet(MatchAction::StageStep(-1)));
    assert_eq!(s.vm.draft.dive.stage, Some(5));
    // dice on a new stage are rolled again, on it
    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Dice)));
    s.dispatch(sheet(MatchAction::StageStep(3)));
    assert_eq!(s.vm.draft.dive.stage_side(), 8);
    let Start::Dice(squares) = &s.vm.draft.dive.start else {
        panic!("{:?}", s.vm.draft.dive.start);
    };
    assert_eq!(squares.len(), 2);
    assert!(squares.iter().all(|sq| sq.iter().all(|&x| x < 8)), "{squares:?}");
}

/// While the sheet is open nothing starts by itself but the fairness line's test fights, asked again after each
/// change; Done closes the sheet and Balance, then Find fights, run again for the match as set.
#[test]
fn done_reruns_find() {
    let mut s = open_sheet();
    let tested = |fx: &[Effect]| sent(fx).into_iter().filter(is_test).collect::<Vec<_>>();
    // opening tests the match as it stands, once
    let generation = s.generation();
    let fx = s.dispatch(sheet(MatchAction::SetCount { side: 0, count: 3 }));
    assert!(tested(&fx).is_empty(), "already asked when the sheet opened: {fx:?}");
    assert_eq!(s.generation(), generation, "the same count is no change");

    let fx = s.dispatch(sheet(MatchAction::SetStart(StartChoice::Arrow)));
    assert_eq!(s.generation(), generation + 1);
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1, "{fx:?}");
    assert!(
        matches!(&tested(&fx)[..], [Command::TestMatch { r#gen, draft }]
            if *r#gen == s.generation() && draft.dive.start == Start::Arrow),
        "{fx:?}"
    );
    let work = |fx: &[Effect]| count(fx, is_auto_balance) + count(fx, is_measure) + count(fx, is_start_search);
    assert_eq!(work(&fx), 0, "no balance or search while the sheet is open: {fx:?}");
    // a late answer is dropped, the current one shown
    s.apply(Event::MatchTested {
        r#gen: generation,
        shares: Ok(vec![0.1, 0.9]),
    });
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.tested.clone()), None);
    let fx = s.apply(Event::MatchTested {
        r#gen: s.generation(),
        shares: Ok(vec![0.48, 0.52]),
    });
    assert_eq!(work(&fx), 0, "{fx:?}");
    assert_eq!(
        s.vm.desk.sheet.as_ref().and_then(|v| v.tested.clone()),
        Some(Ok(vec![0.48, 0.52]))
    );

    // another kind is another match-up: described, then tested
    let fx = s.dispatch(sheet(MatchAction::SetKind(Kind::Duel)));
    assert_eq!((count(&fx, is_describe), tested(&fx).len()), (1, 0), "{fx:?}");
    let fx = described(&mut s);
    assert_eq!((tested(&fx).len(), work(&fx)), (1, 0), "{fx:?}");

    // Done: the sheet closes, the match is balanced, then Find fights runs
    let fx = s.dispatch(sheet(MatchAction::Done));
    assert!(s.vm.desk.sheet.is_none());
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
    let fx = s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [1.0, 1.0],
        stats: sample::stats(),
    });
    assert!(
        matches!(&sent(&fx).into_iter().filter(is_start_search).collect::<Vec<_>>()[..],
            [Command::StartSearch { draft, .. }] if draft.dive.kind == Kind::Duel),
        "{fx:?}"
    );
    // Escape is Done too
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    s.dispatch(Action::Escape);
    assert!(s.vm.desk.sheet.is_none());
}

/// The kind brings its starts (ruling 9): Ring only for a Free For All, Line, Wall and Arrow only for two sides, the
/// dice for both; a start that does not fit the new kind goes back to the kind's own (Line, or Ring). A squad side's
/// count is 2 to 4 and the other side keeps within one of it; a Free For All has 3 to 6 players.
#[test]
fn the_kind_brings_its_starts_and_counts() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Ring)));
    assert_eq!(s.vm.draft.dive.start, Start::Line, "no Ring for two sides");
    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Wall)));
    s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    assert_eq!(s.vm.draft.dive.start, Start::Ring);
    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Arrow)));
    assert_eq!(s.vm.draft.dive.start, Start::Ring, "no Arrow for a Free For All");
    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Dice)));
    let Start::Dice(squares) = &s.vm.draft.dive.start else {
        panic!("{:?}", s.vm.draft.dive.start);
    };
    assert_eq!(squares.len(), 4);
    // the dice again is a new roll; the dice keep through a change of kind that has them
    s.dispatch(sheet(MatchAction::SetKind(Kind::Squads)));
    assert!(matches!(&s.vm.draft.dive.start, Start::Dice(sq) if sq.len() == 6));

    s.dispatch(sheet(MatchAction::SetCount { side: 0, count: 9 }));
    assert_eq!(s.vm.draft.dive.counts, [4, 3]);
    s.dispatch(sheet(MatchAction::SetCount { side: 1, count: 2 }));
    assert_eq!(s.vm.draft.dive.counts, [3, 2], "within one of each other");
    s.dispatch(sheet(MatchAction::SetCount { side: 1, count: 0 }));
    assert_eq!(s.vm.draft.dive.counts, [3, 2]);
    s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    s.dispatch(sheet(MatchAction::SetPlayers(9)));
    assert_eq!(s.vm.draft.dive.players, 6);
    s.dispatch(sheet(MatchAction::SetPlayers(1)));
    assert_eq!(s.vm.draft.dive.players, 3);
}

/// Who: a place takes only a fighter with a Stage Dive row; the picker opens on a place and closes once one is
/// picked. An auto fill asks the engine for the places (locked ones kept), and its answer fills the unlocked places
/// of its generation only; words come back when it cannot. A place set by hand under an auto fill is locked.
#[test]
fn auto_fill_fills_the_unlocked_places() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetKind(Kind::Pairs)));
    s.dispatch(sheet(MatchAction::Pick(Some(1))));
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.picking), Some(1));
    s.dispatch(sheet(MatchAction::SetPlace {
        place: 1,
        name: "NOBODY".to_string(),
    }));
    assert_eq!(s.vm.draft.dive.places_in_use(), [None, None], "not in the roster");
    s.dispatch(sheet(MatchAction::SetPlace {
        place: 1,
        name: "TUBA".to_string(),
    }));
    assert_eq!(s.vm.draft.dive.places_in_use(), [None, Some("TUBA")]);
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.picking), None);

    let fx = s.dispatch(sheet(MatchAction::SetFill(Fill::Fairest)));
    let asks: Vec<Command> = sent(&fx).into_iter().filter(is_fill).collect();
    assert!(
        matches!(&asks[..], [Command::FillPlaces { r#gen, draft }]
            if *r#gen == s.generation() && draft.dive.fill == Fill::Fairest),
        "{fx:?}"
    );
    // a lock is kept: the answer's name for it is not taken
    s.dispatch(sheet(MatchAction::Lock { place: 1, locked: true }));
    s.apply(Event::PlacesFilled {
        r#gen: s.generation(),
        fill: Fill::Fairest,
        places: Ok(vec!["CLARINET".to_string(), "EUPHONIUM".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [Some("CLARINET"), Some("TUBA")]);
    // an answer of an earlier generation is dropped
    s.apply(Event::PlacesFilled {
        r#gen: s.generation() - 1,
        fill: Fill::Fairest,
        places: Ok(vec!["OBOE".to_string(), "OBOE".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [Some("CLARINET"), Some("TUBA")]);
    // in words when it cannot
    let fx = s.dispatch(sheet(MatchAction::SetFill(Fill::SameFamily)));
    assert_eq!(count(&fx, is_fill), 1);
    s.apply(Event::PlacesFilled {
        r#gen: s.generation(),
        fill: Fill::SameFamily,
        places: Err("Not yet.".to_string()),
    });
    assert_eq!(
        s.vm.desk.sheet.as_ref().and_then(|v| v.fill_problem.as_deref()),
        Some("Not yet.")
    );
    // set by hand under an auto fill: locked
    s.dispatch(sheet(MatchAction::SetPlace {
        place: 0,
        name: "OBOE".to_string(),
    }));
    assert_eq!(
        s.vm.draft.dive.places[0],
        Place {
            locked: true,
            ..place("OBOE")
        }
    );
    // a new head count under an auto fill asks again
    s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    let fx = s.dispatch(sheet(MatchAction::SetPlayers(5)));
    assert_eq!(count(&fx, is_fill), 1, "{fx:?}");
}

/// The Mode row's third choice: flipping to Stage Dive describes its match-up and runs Balance, then Find fights, for
/// it; flipping back finds the other game's fights again.
#[test]
fn flipping_to_stage_dive_reruns() {
    let mut s = ready();
    searching(&mut s);
    let fx = s.dispatch(Action::SetGame(Game::StageDive));
    assert_eq!((count(&fx, is_describe), count(&fx, is_auto_balance)), (1, 0), "{fx:?}");
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
    let fx = s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [1.0, 1.0],
        stats: sample::stats(),
    });
    assert!(
        matches!(&sent(&fx).into_iter().filter(is_start_search).collect::<Vec<_>>()[..],
            [Command::StartSearch { draft, .. }] if draft.game == Game::StageDive),
        "{fx:?}"
    );
    let fx = s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(count(&fx, is_describe), 1);
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
}

/// An auto fill asked before a change to the fight is not lost: a change that begins a new generation while the
/// fill is outstanding asks for it again, for the new generation, and that answer fills the places. The old
/// generation's answer is dropped. A change that asks for the fill itself asks once.
#[test]
fn a_fill_outstanding_across_a_change_is_asked_again() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetKind(Kind::Pairs)));
    let fx = s.dispatch(sheet(MatchAction::SetFill(Fill::Fairest)));
    assert_eq!(count(&fx, is_fill), 1, "{fx:?}");
    let asked = s.generation();

    // a drag on the map while the fill runs: a new generation, and the fill asked again for it
    let squares = s.vm.draft.dive.squares();
    let to = [0, squares[0][1]];
    assert!(!squares.contains(&to), "{squares:?}");
    let fx = s.dispatch(sheet(MatchAction::Move { fighter: 0, to }));
    assert_eq!(s.generation(), asked + 1, "the drag was taken");
    let asks: Vec<Command> = sent(&fx).into_iter().filter(is_fill).collect();
    assert!(
        matches!(&asks[..], [Command::FillPlaces { r#gen, draft }]
            if *r#gen == s.generation() && draft.dive.fill == Fill::Fairest),
        "{fx:?}"
    );
    // the first ask's answer is stale; the new one fills the places
    s.apply(Event::PlacesFilled {
        r#gen: asked,
        fill: Fill::Fairest,
        places: Ok(vec!["OBOE".to_string(), "OBOE".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [None, None]);
    s.apply(Event::PlacesFilled {
        r#gen: s.generation(),
        fill: Fill::Fairest,
        places: Ok(vec!["CLARINET".to_string(), "TUBA".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [Some("CLARINET"), Some("TUBA")]);

    // answered: a later change asks nothing more
    let fx = s.dispatch(sheet(MatchAction::SetStart(StartChoice::Wall)));
    assert_eq!(count(&fx, is_fill), 0, "{fx:?}");
    // a change that asks for the fill itself while one is outstanding asks once
    s.dispatch(sheet(MatchAction::SetFill(Fill::SameFamily)));
    let fx = s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    assert_eq!(count(&fx, is_fill), 1, "{fx:?}");
}

/// By hand after an auto fill: the fill's answer that comes afterwards writes nothing into the by-hand line-up.
#[test]
fn a_fill_answered_after_by_hand_is_dropped() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetKind(Kind::Pairs)));
    s.dispatch(sheet(MatchAction::SetFill(Fill::Fairest)));
    let fx = s.dispatch(sheet(MatchAction::SetFill(Fill::Hand)));
    assert_eq!(count(&fx, is_fill), 0, "{fx:?}");
    s.apply(Event::PlacesFilled {
        r#gen: s.generation(),
        fill: Fill::Fairest,
        places: Ok(vec!["CLARINET".to_string(), "TUBA".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [None, None]);
    // nor is it asked again on a change
    let fx = s.dispatch(sheet(MatchAction::SetStart(StartChoice::Wall)));
    assert_eq!(count(&fx, is_fill), 0, "{fx:?}");
}

/// The picker closes when the places are reshaped: a place picked may no longer be there.
#[test]
fn a_reshape_closes_the_picker() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetKind(Kind::FreeForAll)));
    s.dispatch(sheet(MatchAction::SetPlayers(6)));
    s.dispatch(sheet(MatchAction::Pick(Some(3))));
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.picking), Some(3));
    s.dispatch(sheet(MatchAction::SetKind(Kind::Pairs)));
    assert_eq!(s.vm.desk.sheet.as_ref().and_then(|v| v.picking), None);
}

/// The sheet belongs to the desk: leaving the desk or opening a drawer closes it as Done, so Balance and Find fights
/// are not left waiting behind a sheet nobody sees, and the drawer's Escape is the drawer's.
#[test]
fn leaving_the_desk_closes_the_sheet() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetStart(StartChoice::Arrow)));
    let fx = go(&mut s, View::Episodes);
    assert!(s.vm.desk.sheet.is_none());
    assert_eq!(count(&fx, is_auto_balance), 1, "Done's work runs: {fx:?}");

    go(&mut s, View::Desk);
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    s.dispatch(Action::OpenDrawer(Drawer::Queue));
    assert_eq!(
        (s.vm.desk.sheet.is_some(), s.vm.desk.drawer),
        (false, Some(Drawer::Queue))
    );
    s.dispatch(Action::Escape);
    assert_eq!(s.vm.desk.drawer, None, "Escape closes the drawer");

    // the desk again: the sheet stays open
    s.dispatch(Action::OpenRow(Some(RecipeRow::Match)));
    go(&mut s, View::Desk);
    assert!(s.vm.desk.sheet.is_some());
}

/// Switching from one auto fill to the other changes nothing in the fight, so both asks are of one generation: the
/// answer is taken only for the fill asked last, and the first fill's answer, arriving first, is dropped.
#[test]
fn switching_auto_fills_takes_the_last_ones_answer() {
    let mut s = open_sheet();
    s.dispatch(sheet(MatchAction::SetKind(Kind::Pairs)));
    s.dispatch(sheet(MatchAction::SetFill(Fill::Fairest)));
    let asked = s.generation();
    let fx = s.dispatch(sheet(MatchAction::SetFill(Fill::SameFamily)));
    assert_eq!(count(&fx, is_fill), 1, "{fx:?}");
    assert_eq!(s.generation(), asked, "a switch of fill keeps the generation");
    s.apply(Event::PlacesFilled {
        r#gen: asked,
        fill: Fill::Fairest,
        places: Ok(vec!["OBOE".to_string(), "TUBA".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [None, None], "Fairest's answer");
    s.apply(Event::PlacesFilled {
        r#gen: asked,
        fill: Fill::SameFamily,
        places: Ok(vec!["CLARINET".to_string(), "EUPHONIUM".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [Some("CLARINET"), Some("EUPHONIUM")]);
}

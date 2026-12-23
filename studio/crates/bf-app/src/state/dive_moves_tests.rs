//! Fighters that Stage Dive has no moves for: every new fighter goes to Boxing first (Aedan, 2026-12-22). As in Bar
//! Fight (`moves_tests.rs`), a Mode switch keeps the pair, the desk says why nothing starts, and switching back brings
//! everything back; and the same question is asked where only a Stage Dive names a fighter: the setup sheet's places and
//! its auto fills, the requests of more than two, an opened file's sides.

use super::moves_tests::{assert_nothing_starts, makes_work, new_fighters, reopened};
use super::tests::*;
use super::*;
use crate::model::draft::{DiveDraft, Fill, Kind, Place};
use crate::model::health::Health;
use crate::seam::sample;
use crate::state::match_sheet::MatchAction;

/// What the desk says of FLUTE vs TROMBONE in Stage Dive once the Trombone has no moves there.
const SENTENCE: &str = "Trombone has no Stage Dive moves yet, so it cannot play a Stage Dive. Pick another fighter, or \
                        set the Mode to Boxing.";

fn is_fill(c: &Command) -> bool {
    matches!(c, Command::FillPlaces { .. })
}

fn is_test(c: &Command) -> bool {
    matches!(c, Command::TestMatch { .. })
}

fn placed(name: &str) -> Place {
    Place {
        name: Some(name.to_string()),
        locked: false,
    }
}

/// The Mode turned to Stage Dive with no moves there for one of the two: the corner keeps its fighter, the desk says so
/// at once, and nothing is searched, balanced, drawn or queued. Nor from the setup sheet: its fairness line plays no
/// test fights, and an auto fill says why it cannot look for anybody. With another fighter in the corner it does.
#[test]
fn a_stage_dive_without_moves_keeps_the_pair_and_starts_nothing() {
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    searching(&mut s);
    let pair = s.vm.draft.fighters.clone();
    let mut fx = s.dispatch(Action::SetGame(Game::StageDive));
    assert_eq!((s.vm.draft.game, &s.vm.draft.fighters), (Game::StageDive, &pair));
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE), "said at once");
    // (the engine describes the pair, and the sample engine knows of no moves)
    fx.extend(described(&mut s));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    assert_eq!(s.status(), SENTENCE, "the status bar says it too");
    assert_nothing_starts(&mut s);

    s.dispatch(Action::Match(MatchAction::Open));
    for action in [
        MatchAction::SetKind(Kind::Pairs),
        MatchAction::SetFill(Fill::Fairest),
        MatchAction::SetKind(Kind::FreeForAll),
        MatchAction::SetPlayers(5),
    ] {
        let mut fx = s.dispatch(Action::Match(action.clone()));
        fx.extend(described(&mut s));
        assert_eq!(count(&fx, makes_work), 0, "{action:?}: {fx:?}");
    }
    let sheet = s.vm.desk.sheet.as_ref().expect("the sheet is open");
    assert_eq!(sheet.fill_problem.as_deref(), Some(SENTENCE));
    let fx = s.dispatch(Action::Match(MatchAction::Done));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    assert_eq!((&s.vm.draft.fighters, s.status()), (&pair, SENTENCE.to_string()));

    // another fighter in the corner ends the matter: the places are looked for, as chosen on the sheet
    let mut fx = s.dispatch(pick(1, "TUBA"));
    fx.extend(described(&mut s));
    assert_eq!((s.vm.fight_problem.as_ref(), count(&fx, is_fill)), (None, 1), "{fx:?}");
}

/// A Stage Dive left for a game that lacks one of the two is kept aside whole, its Balance too: switched back, the
/// numbers and the fights found are there, nothing is tested a second time and the search goes on.
#[test]
fn a_stage_dive_left_for_a_game_without_moves_comes_back() {
    let mut roster = sample::roster();
    for f in roster.fighters.iter_mut().filter(|f| f.name == "TROMBONE") {
        f.moves = vec![Game::Boxing, Game::StageDive];
    }
    let mut s = ready_with(roster);
    s.dispatch(Action::SetGame(Game::StageDive));
    described(&mut s);
    s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance: super::dive_balance_tests::answer(&[0.48, 0.52], true),
    });
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: sample_list(),
    });
    let before = s.vm.clone();
    assert!(before.balance.dive.is_some() && !before.shortlist.rows.is_empty());

    s.dispatch(Action::SetGame(Game::BarFight));
    described(&mut s);
    assert!(s.vm.fight_problem.is_some() && s.vm.balance == BalanceView::default());
    let mut fx = s.dispatch(Action::SetGame(Game::StageDive));
    fx.extend(described(&mut s));
    assert_eq!(s.vm.fight_problem, None);
    assert_eq!(s.vm.draft, before.draft);
    assert_eq!(s.vm.balance.dive, before.balance.dive);
    assert_eq!(s.vm.shortlist.rows, before.shortlist.rows);
    assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_measure), 0, "{fx:?}");
    assert_eq!(count(&fx, is_start_search), 1, "{fx:?}");
}

/// In a Stage Dive a corner and a place take only a fighter that it has moves for, whoever puts it there.
#[test]
fn only_a_fighter_with_stage_dive_moves_can_be_picked() {
    let mut s = ready_with(new_fighters(&["TUBA"]));
    s.dispatch(Action::SetGame(Game::StageDive));
    described(&mut s);
    let pair = s.vm.draft.fighters.clone();
    let fx = s.dispatch(pick(1, "TUBA"));
    assert_eq!(s.vm.draft.fighters, pair, "the corner");
    assert!(sent(&fx).is_empty(), "{fx:?}");

    let place = |place: usize, name: &str| {
        Action::Match(MatchAction::SetPlace {
            place,
            name: name.to_string(),
        })
    };
    s.dispatch(Action::Match(MatchAction::Open));
    s.dispatch(Action::Match(MatchAction::SetKind(Kind::Pairs)));
    s.dispatch(place(0, "TUBA"));
    assert_eq!(s.vm.draft.dive.places_in_use(), [None, None], "a place");
    s.dispatch(place(0, "OBOE"));
    assert_eq!(s.vm.draft.dive.places_in_use(), [Some("OBOE"), None]);
    // not even by an engine that knows of moves this desk does not
    s.dispatch(Action::Match(MatchAction::SetFill(Fill::Fairest)));
    s.apply(Event::PlacesFilled {
        r#gen: s.generation(),
        fill: Fill::Fairest,
        places: Ok(vec!["CLARINET".to_string(), "TUBA".to_string()]),
    });
    assert_eq!(s.vm.draft.dive.places_in_use(), [Some("CLARINET"), None]);
}

/// A Stage Dive file with such a fighter in a place opens as it is, with the sentence about that fighter and no work,
/// though both leads have moves. Another fighter in the place, or a kind of match without the place, ends the matter.
#[test]
fn an_opened_stage_dive_is_asked_about_its_places() {
    let of_tuba = "Tuba has no Stage Dive moves yet, so it cannot play a Stage Dive. Pick another fighter, or set the \
                   Mode to Boxing.";
    let mends = [
        MatchAction::SetPlace {
            place: 1,
            name: "PIANO".to_string(),
        },
        MatchAction::SetKind(Kind::Duel),
    ];
    for mend in mends {
        let mut s = ready_with(new_fighters(&["TUBA"]));
        let file = Draft {
            game: Game::StageDive,
            base: Some("format = 2".to_string()),
            seed: Some(977),
            captions: sample::captions(),
            dive: DiveDraft {
                kind: Kind::Pairs,
                places: vec![placed("OBOE"), placed("TUBA")],
                ..DiveDraft::default()
            },
            ..s.vm.draft.clone()
        };
        let mut fx = reopened(&mut s, &file);
        fx.extend(described(&mut s));
        assert_eq!(s.vm.draft, file);
        assert_eq!(s.vm.fight_problem.as_deref(), Some(of_tuba));
        assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
        s.dispatch(Action::Match(MatchAction::Open));
        let mut fx = s.dispatch(Action::Match(mend.clone()));
        assert_eq!(s.vm.fight_problem, None, "{mend:?}");
        fx.extend(described(&mut s));
        assert_eq!(count(&fx, is_test), 1, "{mend:?}: {fx:?}");
    }
}

/// On a Stage Dive desk a pair's request is made as one, so without moves for the two it can't be made there and N
/// passes over it; its own check, which is boxing's (`checked_game`), is made as ever. Started by hand, the pair is on
/// the desk with the sentence and nothing runs for it.
#[test]
fn a_pairs_request_without_stage_dive_moves_cannot_be_made_there() {
    let (mut s, _) = checking_with(new_fighters(&["TROMBONE"]));
    let i = row_index(&s, "French Horn vs Trombone");
    let row = s.vm.requests.rows[i].clone();
    assert_eq!(s.vm.health_of(&row), Health::Checking);
    s.dispatch(Action::SetGame(Game::StageDive));
    let why = Health::CantMake {
        reason: "Trombone is Boxing only for now.".to_string(),
    };
    assert_eq!(s.vm.health_of(&row), why);
    assert_eq!(
        (s.vm.health.done, s.vm.health.total),
        (0, 8),
        "each pair's boxing check"
    );
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs French Horn"));
    let mut fx = s.dispatch(Action::StartRequest(i));
    fx.extend(described(&mut s));
    assert_eq!(
        (s.vm.draft.game, &s.vm.draft.fighters),
        (Game::StageDive, &horn_trombone())
    );
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
}

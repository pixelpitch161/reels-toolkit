//! Fighters that Stage Dive has no moves for: every new fighter goes to Boxing first. As in Bar Fight
//! (`moves_tests.rs`), a Mode switch keeps the pair, the desk says why nothing starts, and switching back brings
//! everything back; and the same question is asked where only a Stage Dive names a fighter: the setup sheet's spots, the
//! spots the app fills, the requests of more than two, an opened file's sides.

use super::moves_tests::{assert_nothing_starts, makes_work, new_fighters, reopened};
use super::tests::*;
use super::*;
use crate::model::draft::{DiveDraft, Kind};
use crate::model::health::Health;
use crate::model::stages::StageChoice;
use crate::seam::sample;
use crate::state::match_sheet::{MatchAction, StageAction};

/// What the desk says of FLUTE vs TROMBONE in Stage Dive once the Trombone has no moves there.
const SENTENCE: &str = "Trombone has no Stage Dive moves yet, so it cannot play a Stage Dive. Pick another fighter, or \
                        set the Mode to Boxing.";

fn put(spot: usize, name: &str) -> Action {
    Action::Match(MatchAction::SetSpot {
        spot,
        name: name.to_string(),
    })
}

/// The Mode turned to Stage Dive with no moves there for one of the two: the corner keeps its fighter, the desk says so
/// at once, and nothing is searched, balanced, drawn or queued, whatever is set on the setup sheet. With another fighter
/// in the corner it is.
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
    assert_eq!(s.status(), "Flute vs Trombone", "the fights panel says why, once");
    assert_nothing_starts(&mut s);

    s.dispatch(Action::Match(MatchAction::Open));
    for action in [
        MatchAction::SetKind(Kind::Duel),
        MatchAction::Stage(StageAction::Use(StageChoice::of_key("pit"))),
        MatchAction::SetKind(Kind::FreeForAll),
        MatchAction::SetPlayers(5),
        MatchAction::Done,
    ] {
        let mut fx = s.dispatch(Action::Match(action.clone()));
        fx.extend(described(&mut s));
        assert_eq!(count(&fx, makes_work), 0, "{action:?}: {fx:?}");
    }
    assert_eq!(s.vm.draft.fighters, pair);
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));

    let mut fx = s.dispatch(pick(1, "TUBA"));
    fx.extend(described(&mut s));
    assert_eq!(
        (s.vm.fight_problem.as_ref(), count(&fx, is_auto_balance)),
        (None, 1),
        "{fx:?}"
    );
}

/// A Stage Dive left for a game that lacks one of the two is kept aside whole, its dials too: switched back, the
/// numbers and the fights found are there, nothing is balanced a second time and the search goes on.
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
        balance: super::dive_balance_tests::answer(&[0.48, 0.52]),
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
    assert_eq!(s.vm.draft, before.draft, "its dials too");
    assert_eq!(s.vm.balance.dive, before.balance.dive);
    assert_eq!(s.vm.shortlist.rows, before.shortlist.rows);
    assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_measure), 0, "{fx:?}");
    assert_eq!(count(&fx, is_start_search), 1, "{fx:?}");
}

/// In a Stage Dive a corner and a spot take only a fighter that it has moves for, and the app itself never fills a spot
/// with another.
#[test]
fn only_a_fighter_with_stage_dive_moves_gets_a_spot() {
    let left_out: Vec<String> = (sample::roster().fighters.iter())
        .map(|f| f.name.clone())
        .filter(|name| !["FLUTE", "TROMBONE", "OBOE", "HARP", "CELLO", "PIANO"].contains(&name.as_str()))
        .collect();
    let mut s = ready_with(new_fighters(&left_out.iter().map(String::as_str).collect::<Vec<_>>()));
    s.dispatch(Action::SetGame(Game::StageDive));
    described(&mut s);
    let draft = s.vm.draft.clone();
    let fx = s.dispatch(pick(1, "TUBA"));
    assert_eq!(s.vm.draft, draft, "the corner");
    assert!(sent(&fx).is_empty(), "{fx:?}");
    s.dispatch(Action::Match(MatchAction::Open));
    s.dispatch(put(1, "TUBA"));
    assert_eq!(s.vm.draft, draft, "a spot");
    s.dispatch(put(1, "OBOE"));
    assert_eq!(s.vm.draft.dive.everyone(&s.vm.draft.fighters)[1], "OBOE");
    // six with moves are left for a Free For All of six
    s.dispatch(Action::Match(MatchAction::SetKind(Kind::FreeForAll)));
    s.dispatch(Action::Match(MatchAction::SetPlayers(6)));
    let everyone = s.vm.draft.dive.everyone(&s.vm.draft.fighters);
    assert!(everyone.iter().all(|name| !left_out.contains(name)), "{everyone:?}");
    assert_eq!(s.vm.fight_problem, None);
}

/// A Stage Dive file with such a fighter behind the first of a team opens as it is, with the sentence about that
/// fighter and no work, though both leads have moves. Another fighter on the spot, or a kind of fight without it, ends
/// the matter.
#[test]
fn an_opened_stage_dive_is_asked_about_everybody() {
    let of_tuba = "Tuba has no Stage Dive moves yet, so it cannot play a Stage Dive. Pick another fighter, or set the \
                   Mode to Boxing.";
    for mend in [put(4, "PIANO"), Action::Match(MatchAction::SetKind(Kind::Duel))] {
        let mut s = ready_with(new_fighters(&["TUBA"]));
        let file = Draft {
            game: Game::StageDive,
            base: Some("format = 2".to_string()),
            seed: Some(977),
            captions: sample::captions(),
            dive: DiveDraft {
                mates: [Vec::new(), vec!["TUBA".to_string()]],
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
        let mut fx = s.dispatch(mend.clone());
        assert_eq!(s.vm.fight_problem, None, "{mend:?}");
        fx.extend(described(&mut s));
        assert_eq!(count(&fx, is_auto_balance), 1, "{mend:?}: {fx:?}");
    }
}

/// A pair's request is made in the game it asks for, boxing here, so its check is boxing's on a Stage Dive desk too. As a
/// Stage Dive it can't be made without moves for the two: started as one by its button, the pair is on the desk with the
/// sentence and nothing runs for it.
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
    assert_eq!(s.vm.health_in(&row, Game::StageDive), why);
    assert_eq!(s.vm.health_of(&row), Health::Checking, "the game it asks for");
    assert_eq!(
        (s.vm.health.done, s.vm.health.total),
        (0, 8),
        "each pair's boxing check"
    );
    let mut fx = s.dispatch(Action::StartRequestIn(i, Game::StageDive));
    fx.extend(described(&mut s));
    assert_eq!(
        (s.vm.draft.game, &s.vm.draft.fighters),
        (Game::StageDive, &horn_trombone())
    );
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
}

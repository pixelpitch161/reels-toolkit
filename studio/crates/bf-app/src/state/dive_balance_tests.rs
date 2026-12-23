//! State tests of a Stage Dive's Balance on the desk: how `Event::DiveBalanced` lands, the two dials it leaves in the
//! draft, and what the Balance row says.

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::balance::DiveBalance;
use crate::model::desk::RecipeRow;
use crate::model::health::Health;
use crate::model::stages::StageChoice;
use crate::screens::match_sheet::verdict;
use crate::screens::recipe::summary;
use crate::state::match_sheet::{MatchAction, StageAction};

/// A Stage Dive of FLUTE vs TROMBONE (three a side, from Line) whose fighters are described: its Balance asked.
fn balancing() -> AppState {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::StageDive));
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "a Stage Dive is balanced as boxing is");
    assert_eq!(summary(&s.vm, RecipeRow::Balance), "Making it fair");
    s
}

/// A Balance that made the match fair, at `shares`.
pub(super) fn answer(shares: &[f64]) -> DiveBalance {
    DiveBalance {
        pace: 1.4,
        home: vec![0.95, 1.05],
        shares: shares.to_vec(),
        fights: 200,
        on_time: 0.6,
        fits: 0.3,
        trouble: None,
        offer: None,
        seconds: 0.4,
    }
}

fn balanced(s: &mut AppState, balance: DiveBalance) -> Vec<Effect> {
    s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance,
    })
}

/// Fair: the dials are the draft's, in the same generation; the Balance row says the shares in the setup sheet's words,
/// and the search starts with them.
#[test]
fn a_fair_match_is_searched_with_its_dials() {
    let mut s = balancing();
    let generation = s.generation();
    let fx = balanced(&mut s, answer(&[0.48, 0.52]));
    assert_eq!(
        s.generation(),
        generation,
        "the dials are the app's own answer, not another fight"
    );
    let d = &s.vm.draft.dive;
    assert_eq!((d.pace, d.home.as_slice()), (1.4, &[0.95, 1.05][..]));
    assert!(
        matches!(&sent(&fx)[..], [Command::StartSearch { draft, .. }] if draft.dive.pace == 1.4),
        "{fx:?}"
    );
    assert_eq!(summary(&s.vm, RecipeRow::Balance), "Fair · Flutes 48%");
    assert_eq!(verdict(&s.vm).words, "Fair · Flutes 48%", "the sheet says the same");
    assert!(s.status().starts_with("Searching on"), "{}", s.status());
    assert_eq!(s.vm.pair_health(), Health::Fair { left_share: 0.48 });
}

/// A stage where the match can't be made fair: nothing more starts, and the desk says why in the engine's words with the
/// stage where it works, which one press takes and balances again.
#[test]
fn trouble_is_said_with_a_stage_that_works() {
    let mut s = balancing();
    let why = "Not fair here: Flutes would win 80 of 100.";
    let fx = balanced(
        &mut s,
        DiveBalance {
            trouble: Some(why.to_string()),
            offer: Some(StageChoice::of_key("pit")),
            ..answer(&[0.8, 0.2])
        },
    );
    assert_eq!(count(&fx, is_start_search), 0);
    let v = verdict(&s.vm);
    assert_eq!(
        (v.words.as_str(), v.wrong, v.offer),
        (why, true, Some(StageChoice::of_key("pit")))
    );
    assert_eq!(summary(&s.vm, RecipeRow::Balance), why);
    assert_eq!(
        s.vm.pair_health(),
        Health::CantMake {
            reason: why.to_string()
        }
    );
    // nothing starts by itself again in this generation
    let fx = s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_start_search), 0);
    let fx = s.dispatch(Action::Match(MatchAction::TakeOffer(StageChoice::of_key("pit"))));
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
    assert!(!verdict(&s.vm).wrong);
}

/// A change of the fight forgets the dials and has them set again; a match opened with dials (a fight file's) is only
/// measured with them.
#[test]
fn a_change_has_the_dials_set_again() {
    let mut s = balancing();
    balanced(&mut s, answer(&[0.48, 0.52]));
    let file = Draft {
        base: Some("format = 2".to_string()),
        ..s.vm.draft.clone()
    };
    for change in [
        Action::Match(MatchAction::Open),
        Action::Match(MatchAction::Stage(StageAction::Use(StageChoice::of_key("pit")))),
    ] {
        s.dispatch(change);
    }
    let d = &s.vm.draft.dive;
    assert_eq!((d.pace, d.home.len(), &s.vm.balance.dive), (0.0, 0, &None));
    s.dispatch(Action::Match(MatchAction::Done));
    balanced(&mut s, answer(&[0.5, 0.5]));
    let fx = s.dispatch(Action::SetBars(32));
    assert_eq!(
        (s.vm.draft.dive.pace, count(&fx, is_auto_balance)),
        (0.0, 1),
        "another tempo: {fx:?}"
    );

    let mut fx = super::moves_tests::reopened(&mut s, &file);
    fx.extend(described(&mut s));
    assert_eq!(s.vm.draft.dive.pace, 1.4);
    assert_eq!((count(&fx, is_measure), count(&fx, is_auto_balance)), (1, 0), "{fx:?}");
}

/// An answer of another generation, or one nobody asked for, is dropped.
#[test]
fn a_late_answer_is_dropped() {
    let mut s = balancing();
    let old = s.generation();
    s.dispatch(Action::Match(MatchAction::Open));
    s.dispatch(Action::Match(MatchAction::SetASide(4)));
    s.dispatch(Action::Match(MatchAction::Done));
    assert!(s.generation() > old);
    s.apply(Event::DiveBalanced {
        r#gen: old,
        balance: answer(&[0.48, 0.52]),
    });
    assert_eq!((&s.vm.balance.dive, s.vm.draft.dive.pace), (&None, 0.0));
    let mut s = ready();
    balanced(&mut s, answer(&[0.48, 0.52]));
    assert_eq!(s.vm.balance.dive, None, "boxing asked for nothing of the kind");
}

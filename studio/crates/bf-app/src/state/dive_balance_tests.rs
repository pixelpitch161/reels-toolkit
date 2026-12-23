//! State tests of a Stage Dive's Balance on the desk (Task 21b): how `Event::DiveBalanced` lands, what the Balance
//! row says, and that it agrees with the setup sheet's fairness line.

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::balance::DiveBalance;
use crate::model::desk::RecipeRow;
use crate::model::draft::Start;
use crate::screens::recipe::summary;

/// A Stage Dive of FLUTE vs TROMBONE (squads of three, from Line) whose fighters are described: its Balance asked.
fn balancing() -> AppState {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::StageDive));
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "a Stage Dive is balanced as boxing is");
    assert_eq!(summary(&s.vm, RecipeRow::Balance), "Balancing");
    s
}

pub(super) fn answer(shares: &[f64], fair: bool) -> DiveBalance {
    DiveBalance {
        shares: shares.to_vec(),
        no_ko: 0.01,
        fights: 400,
        fair,
        step: None,
        why: (!fair).then(|| "the squads are still uneven after Balance gave one side one more".to_string()),
        seconds: 1.5,
    }
}

/// Fair: the Balance row says the shares in the setup sheet's words, the status line its test matches, and the
/// search starts.
#[test]
fn a_fair_match_is_searched() {
    let mut s = balancing();
    let fx = s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance: answer(&[0.48, 0.52], true),
    });
    assert_eq!(count(&fx, is_start_search), 1);
    assert_eq!(summary(&s.vm, RecipeRow::Balance), "Fair · Flutes 48%");
    assert!(s.status().starts_with("Searching on"), "{}", s.status());
    assert_eq!(
        s.vm.pair_health(),
        crate::model::health::Health::Fair { left_share: 0.48 }
    );
    // the sheet's fairness line of the same shares says the same
    s.vm.desk.sheet = Some(crate::model::desk::MatchSheet {
        tested: Some(Ok(vec![0.48, 0.52])),
        ..Default::default()
    });
    assert_eq!(crate::screens::match_sheet::fairness_line(&s.vm), "Fair · Flutes 48%");
}

/// BL2's step that made the match fair is the draft's match: a new generation whose numbers these are (not
/// balanced again), searched as stepped.
#[test]
fn bl2s_step_becomes_the_match() {
    let mut s = balancing();
    let before = s.generation();
    let mut stepped = s.vm.draft.dive.clone();
    stepped.counts = [4, 3];
    let fx = s.apply(Event::DiveBalanced {
        r#gen: before,
        balance: DiveBalance {
            step: Some(stepped.clone()),
            ..answer(&[0.47, 0.53], true)
        },
    });
    assert_eq!(s.vm.draft.dive, stepped);
    assert!(s.generation() > before, "a new generation");
    assert_eq!(
        count(&fx, is_auto_balance) + count(&fx, is_measure),
        0,
        "not balanced again"
    );
    let search = sent(&fx).into_iter().find_map(|c| match c {
        Command::StartSearch { r#gen, draft, .. } => Some((r#gen, draft)),
        _ => None,
    });
    let (generation, draft) = search.expect("the search starts");
    assert_eq!((generation, draft.dive.counts), (s.generation(), [4, 3]));
    assert_eq!(summary(&s.vm, RecipeRow::Balance), "Fair · Flutes 47%");
    assert_eq!(summary(&s.vm, RecipeRow::Match), "Squads 4 v 3 · 7 × 7 · Line");
    assert_eq!(s.vm.draft.dive.start, Start::Line);
}

/// Not fair: Can't make as Stage Dive, in the Balance row and as a notice with why; nothing more starts.
#[test]
fn an_unfair_match_cant_be_made() {
    let mut s = balancing();
    let fx = s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance: answer(&[0.26, 0.74], false),
    });
    assert_eq!(count(&fx, is_start_search), 0);
    assert_eq!(
        summary(&s.vm, RecipeRow::Balance),
        "Can't make as Stage Dive · Flutes 26%"
    );
    assert_eq!(
        s.vm.notices.last().map(|n| n.text.as_str()),
        Some("Can't make as Stage Dive: the squads are still uneven after Balance gave one side one more.")
    );
    assert!(matches!(
        s.vm.pair_health(),
        crate::model::health::Health::CantMake { .. }
    ));
    // nothing starts by itself again in this generation
    let fx = s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_start_search), 0);
}

/// An answer of another generation, or one nobody asked for, is dropped; so is one for a desk that is no longer a
/// Stage Dive.
#[test]
fn a_late_answer_is_dropped() {
    let mut s = balancing();
    let old = s.generation();
    s.dispatch(Action::Match(crate::state::match_sheet::MatchAction::Open));
    s.dispatch(Action::Match(crate::state::match_sheet::MatchAction::SetCount {
        side: 0,
        count: 4,
    }));
    s.dispatch(Action::Match(crate::state::match_sheet::MatchAction::Done));
    assert!(s.generation() > old);
    s.apply(Event::DiveBalanced {
        r#gen: old,
        balance: answer(&[0.48, 0.52], true),
    });
    assert_eq!(s.vm.balance.dive, None);
    let mut s = ready();
    s.apply(Event::DiveBalanced {
        r#gen: s.generation(),
        balance: answer(&[0.48, 0.52], true),
    });
    assert_eq!(s.vm.balance.dive, None, "boxing asked for nothing of the kind");
}

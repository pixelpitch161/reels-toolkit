//! View models of Stage Dive's desk: the Match row with a found fight, and each page of the setup sheet over it. They
//! start from the desk's base (`fixtures::desk`) and are made by the actions the owner would take.

use bf_core::fightfile::Game;

use crate::model::balance::DiveBalance;
use crate::model::draft::{Kind, Start};
use crate::model::stage_builder::Dial;
use crate::model::stages::{OwnStage, StageBook, StageChoice};
use crate::seam::sample;
use crate::state::match_sheet::{BuildAction, MatchAction, StageAction};
use crate::state::{Action, AppState, ViewModel};

/// The fighters without Stage Dive moves in these view models.
pub const NO_MOVES: [&str; 3] = ["SOUSAPHONE", "UKULELE", "TURNTABLES"];

/// The user's own stages: a long one with ends one square wide, the widest there can be with a bridge at its edge, and
/// one too small for a 4 v 4.
pub fn own_stages() -> Vec<OwnStage> {
    let own = |name: &str, rows: &[&str]| OwnStage {
        name: name.to_string(),
        rows: rows.iter().map(|row| (*row).to_string()).collect(),
    };
    vec![
        own(
            "The needle",
            &[
                "...##...", "...##...", "..####..", ".######.", "########", "###..###", "###..###", "########",
                ".######.", "..####..", "...##...", "...##...",
            ],
        ),
        own(
            "Ten wide",
            &["####==####", "###....###", "##########", "###....###", "####==####"],
        ),
        own("Tiny", &["####", "####", "####"]),
    ]
}

/// The desk's state in a Stage Dive.
fn desk() -> AppState {
    let mut vm = super::desk::with_take();
    let roster = vm.roster.as_mut().expect("the base fixture has the sample roster");
    sample::boxing_only(roster, &NO_MOVES);
    vm.stages = StageBook {
        surprise: false,
        stages: own_stages(),
    };
    let mut s = AppState::showing(vm);
    s.dispatch(Action::SetGame(Game::StageDive));
    s
}

fn act(s: &mut AppState, action: MatchAction) {
    s.dispatch(Action::Match(action));
}

fn put(s: &mut AppState, spot: usize, name: &str) {
    let name = name.to_string();
    act(s, MatchAction::SetSpot { spot, name });
}

/// `s` once its Balance has come, each side winning its share of `shares`.
fn fair(mut s: AppState, shares: &[f64]) -> ViewModel {
    s.vm.fight_problem = None;
    s.vm.balance.dive = Some(DiveBalance {
        pace: 1.3,
        home: vec![1.0; shares.len()],
        shares: shares.to_vec(),
        fights: 200,
        on_time: 0.7,
        fits: 0.4,
        ..DiveBalance::default()
    });
    s.vm
}

/// The desk with a found fight: three Flutes against three Euphoniums on the twin islands.
pub fn vm() -> ViewModel {
    let mut s = desk();
    act(&mut s, MatchAction::Open);
    put(&mut s, 3, "EUPHONIUM");
    act(&mut s, MatchAction::AllOne(1));
    act(
        &mut s,
        MatchAction::Stage(StageAction::Use(StageChoice::of_key("twin"))),
    );
    act(&mut s, MatchAction::Done);
    let mut vm = fair(s, &[0.48, 0.52]);
    let story = sample::dive_story(7);
    vm.draft.seed = Some(story.seed);
    vm.take.story = Some(story.clone());
    vm.shortlist.rows = vec![story, sample::dive_story(12), sample::dive_story(31)];
    vm.shortlist.fits_total = 3;
    vm.shortlist.checked = 60;
    vm.status = AppState::showing(vm.clone()).status();
    vm
}

/// The sheet's first page: a 4 v 4 with a mixed left team on the big field, from the Arrow.
pub fn teams() -> ViewModel {
    fair(four_a_side(), &[0.46, 0.54])
}

fn four_a_side() -> AppState {
    let mut s = desk();
    act(&mut s, MatchAction::Open);
    act(&mut s, MatchAction::SetASide(4));
    for (spot, name) in [(0, "BASS CLARINET"), (1, "FLUTE"), (2, "CONTRABASS"), (3, "TROMBONE")] {
        put(&mut s, spot, name);
    }
    act(
        &mut s,
        MatchAction::Stage(StageAction::Use(StageChoice::of_key("field"))),
    );
    act(&mut s, MatchAction::SetStart(Start::Arrow));
    s
}

/// A Free For All of six on the four corners.
pub fn free_for_all() -> ViewModel {
    let mut s = desk();
    act(&mut s, MatchAction::Open);
    act(&mut s, MatchAction::SetKind(Kind::FreeForAll));
    act(&mut s, MatchAction::SetPlayers(6));
    for (spot, name) in ["BASS CLARINET", "ACCORDION", "CONTRABASS", "BAGPIPES", "TUBA", "HARP"]
        .into_iter()
        .enumerate()
    {
        put(&mut s, spot, name);
    }
    act(
        &mut s,
        MatchAction::Stage(StageAction::Use(StageChoice::of_key("corners"))),
    );
    fair(s, &[0.15, 0.17, 0.16, 0.18, 0.15, 0.19])
}

/// The roster in the map's place, for the 4 v 4's sixth spot.
pub fn picker() -> ViewModel {
    let mut s = four_a_side();
    act(&mut s, MatchAction::Pick(Some(5)));
    fair(s, &[0.46, 0.54])
}

/// The stage menu for the 4 v 4: two ready stages and one of the user's are too small for it.
pub fn stages() -> ViewModel {
    let mut s = four_a_side();
    act(&mut s, MatchAction::Stage(StageAction::Menu));
    fair(s, &[0.46, 0.54])
}

/// The stage builder with three islands in a new stage that has a name.
pub fn builder() -> ViewModel {
    let mut s = four_a_side();
    act(&mut s, MatchAction::Stage(StageAction::New));
    let more = |dial: Dial| MatchAction::Build(BuildAction::Step { dial, more: true });
    act(&mut s, more(Dial::Islands));
    act(&mut s, more(Dial::Islands));
    act(&mut s, MatchAction::Build(BuildAction::Name("Three steps".to_string())));
    fair(s, &[0.46, 0.54])
}

/// The match that isn't fair on its stage, and the stage the desk offers in its place.
pub fn unfair() -> ViewModel {
    let mut vm = vm();
    vm.take.story = None;
    vm.draft.seed = None;
    vm.shortlist.rows.clear();
    vm.balance.dive = Some(DiveBalance {
        trouble: Some("Not fair on this stage: the Flutes would win 82 of 100.".to_string()),
        offer: Some(StageChoice::of_key("field")),
        ..DiveBalance::default()
    });
    vm
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::desk::SheetPage;
    use crate::screens::match_sheet::verdict;

    /// Each view model is the page it says, with the match as set.
    #[test]
    fn the_pages_are_open() {
        let page = |vm: &ViewModel| vm.desk.sheet.as_ref().map(|sheet| (sheet.page.clone(), sheet.picking));
        assert_eq!(page(&vm()), None);
        assert_eq!(page(&teams()), Some((SheetPage::Fight, None)));
        assert_eq!(page(&picker()), Some((SheetPage::Fight, Some(5))));
        assert!(matches!(page(&stages()), Some((SheetPage::Stages(_), None))));
        assert!(matches!(page(&builder()), Some((SheetPage::Builder(b), None)) if b.name == "Three steps"));
        assert_eq!(teams().draft.dive.heads(), 8);
        assert_eq!(free_for_all().draft.dive.heads(), 6);
        assert_eq!(verdict(&vm()).words, "Fair · Flutes 48%");
        assert_eq!(verdict(&teams()).words, "Fair · Bass clarinet's team 46%");
        assert_eq!(verdict(&free_for_all()).words, "Fair · Bass clarinet 15% to Harp 19%");
        assert!(verdict(&unfair()).offer.is_some());
        for own in own_stages() {
            assert!(own.map().is_ok(), "{}", own.name);
        }
    }
}

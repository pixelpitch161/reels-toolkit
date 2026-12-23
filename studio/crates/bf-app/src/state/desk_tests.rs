//! The desk's state tests (Task 8): what the desk shows open, the drawers, Theatre, the stars and the tag filter.

use std::collections::BTreeSet;

use super::tests::{pick, ready};
use super::*;
use crate::model::desk::{DeskView, Drawer, RecipeRow, RightPanel};
use crate::model::story::StoryTag;

#[test]
fn one_row_open_at_a_time() {
    let mut s = ready();
    assert_eq!(s.vm.desk.open, None);
    let fx = s.dispatch(Action::OpenRow(Some(RecipeRow::Fighters)));
    assert!(fx.is_empty(), "opening a row starts nothing: {fx:?}");
    assert_eq!(s.vm.desk.open, Some(RecipeRow::Fighters));
    s.dispatch(Action::OpenRow(Some(RecipeRow::Music)));
    assert_eq!(s.vm.desk.open, Some(RecipeRow::Music), "opening one closes the other");
    s.dispatch(Action::OpenRow(None));
    assert_eq!(s.vm.desk.open, None);
}

/// The recipe's rows follow the game (design 8.1): the Mode row first in each, and a Bar Fight's Page row or a Stage
/// Dive's Match row where boxing has Show. The Mode row offers every game, by its shown name.
#[test]
fn rows_per_game() {
    use bf_core::fightfile::Game;

    use crate::model::draft::{GAMES, game_name, offered};
    use RecipeRow::{Balance, Caption, Fighters, Match, Mode, Music, Page, Request, Show};

    assert_eq!(
        RecipeRow::rows(Game::Boxing),
        [Mode, Request, Fighters, Show, Balance, Music, Caption]
    );
    assert_eq!(
        RecipeRow::rows(Game::BarFight),
        [Mode, Request, Fighters, Page, Balance, Music, Caption]
    );
    assert_eq!(
        RecipeRow::rows(Game::StageDive),
        [Mode, Request, Fighters, Match, Balance, Music, Caption]
    );
    let names = |game| -> Vec<&str> { RecipeRow::rows(game).iter().map(|r| r.name()).collect() };
    assert_eq!(
        names(Game::Boxing),
        ["Mode", "Request", "Fighters", "Show", "Balance", "Music", "Caption"]
    );
    assert_eq!(
        names(Game::BarFight),
        ["Mode", "Request", "Fighters", "Page", "Balance", "Music", "Caption"]
    );
    assert_eq!(
        names(Game::StageDive),
        ["Mode", "Request", "Fighters", "Match", "Balance", "Music", "Caption"]
    );
    assert_eq!(GAMES.map(game_name), ["Boxing", "Bar Fight", "Stage Dive"]);
    // Bar Fight is in the app's code but not offered yet (Aedan, Dec 23): only a draft that is one already shows it.
    assert_eq!(offered(Game::Boxing), [Game::Boxing, Game::StageDive]);
    assert_eq!(offered(Game::StageDive), [Game::Boxing, Game::StageDive]);
    assert_eq!(offered(Game::BarFight), GAMES);
    for game in GAMES {
        assert_eq!(RecipeRow::rows(game).first(), Some(&Mode), "{game:?}");
    }

    // A row the other game does not show closes when the game changes; the rows both show stay open.
    let mut s = ready();
    s.dispatch(Action::OpenRow(Some(Show)));
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(s.vm.desk.open, None, "Show is boxing's");
    s.dispatch(Action::OpenRow(Some(Page)));
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(s.vm.desk.open, None, "Page is Bar Fight's");
    s.dispatch(Action::OpenRow(Some(Mode)));
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(s.vm.desk.open, Some(Mode), "the Mode row stays open to flip back");
    s.dispatch(Action::OpenRow(Some(Show)));
    assert_eq!(s.vm.desk.open, None, "a row the game does not show does not open");
    // a Stage Dive: Page closes, Mode stays
    s.dispatch(Action::OpenRow(Some(Page)));
    s.dispatch(Action::SetGame(Game::StageDive));
    assert_eq!(s.vm.desk.open, None, "Page is Bar Fight's");
    s.dispatch(Action::OpenRow(Some(Mode)));
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(s.vm.desk.open, Some(Mode));
}

#[test]
fn escape_closes_the_drawer_then_theatre_then_more() {
    let mut s = ready();
    s.dispatch(Action::More(RecipeRow::Balance));
    s.dispatch(Action::Theatre(true));
    s.dispatch(Action::OpenDrawer(Drawer::Requests));
    let d = &s.vm.desk;
    assert_eq!(
        (d.drawer, d.theatre, d.right),
        (Some(Drawer::Requests), true, RightPanel::More(RecipeRow::Balance))
    );
    s.dispatch(Action::Escape);
    assert_eq!((s.vm.desk.drawer, s.vm.desk.theatre), (None, true));
    s.dispatch(Action::Escape);
    assert!(!s.vm.desk.theatre);
    assert_eq!(s.vm.desk.right, RightPanel::More(RecipeRow::Balance));
    s.dispatch(Action::Escape);
    assert_eq!(s.vm.desk.right, RightPanel::Cards);
    s.dispatch(Action::Escape);
    assert_eq!(s.vm.desk, DeskView::default(), "nothing left to close");
    // A drawer's key toggles it; another drawer takes its place; Close closes it.
    s.dispatch(Action::OpenDrawer(Drawer::Queue));
    s.dispatch(Action::OpenDrawer(Drawer::Queue));
    assert_eq!(s.vm.desk.drawer, None);
    s.dispatch(Action::OpenDrawer(Drawer::Queue));
    s.dispatch(Action::OpenDrawer(Drawer::ToPost));
    assert_eq!(s.vm.desk.drawer, Some(Drawer::ToPost));
    s.dispatch(Action::CloseDrawer);
    assert_eq!(s.vm.desk.drawer, None);
    s.dispatch(Action::More(RecipeRow::Music));
    s.dispatch(Action::BackToFights);
    assert_eq!(s.vm.desk.right, RightPanel::Cards);
}

#[test]
fn stars_and_the_tag_filter_last_until_the_fighters_change() {
    let mut s = ready();
    s.dispatch(Action::StarSelected);
    assert!(s.vm.desk.stars.is_empty(), "no fight is selected");
    s.dispatch(Action::Star(18433));
    s.dispatch(Action::Star(890));
    s.dispatch(Action::Star(890));
    assert_eq!(s.vm.desk.stars, BTreeSet::from([18433]), "a star toggles");
    s.dispatch(Action::SelectSeed(777));
    s.dispatch(Action::StarSelected);
    assert_eq!(s.vm.desk.stars, BTreeSet::from([777, 18433]));
    s.dispatch(Action::TagFilter(Some(StoryTag::Comeback)));
    s.dispatch(Action::StarredOnly(true));
    // Another handicap is another generation of the same fighters: kept.
    s.dispatch(Action::SetHandicap {
        side: 0,
        value: 1.5,
        released: true,
    });
    assert_eq!(s.vm.desk.stars.len(), 2);
    assert_eq!(
        (s.vm.desk.tag, s.vm.desk.starred_only),
        (Some(StoryTag::Comeback), true)
    );
    // Other fighters: forgotten.
    s.dispatch(pick(1, "TUBA"));
    assert!(s.vm.desk.stars.is_empty());
    assert_eq!((s.vm.desk.tag, s.vm.desk.starred_only), (None, false));
}

#[test]
fn opening_to_post_scans_the_library() {
    let scans = |fx: &[Effect]| {
        fx.iter()
            .filter(|e| matches!(e, Effect::Send(Command::ScanLibrary { .. })))
            .count()
    };
    let mut s = ready();
    let fx = s.dispatch(Action::OpenDrawer(Drawer::ToPost));
    assert_eq!(
        scans(&fx),
        1,
        "the videos on disk are looked for when To post opens: {fx:?}"
    );
    assert!(s.vm.library.scanning);
    let fx = s.dispatch(Action::OpenDrawer(Drawer::ToPost));
    assert_eq!(scans(&fx), 0, "closing it scans nothing");
    for drawer in [Drawer::Requests, Drawer::Queue] {
        let fx = s.dispatch(Action::OpenDrawer(drawer));
        assert_eq!(scans(&fx), 0, "{drawer:?} needs no scan");
    }
}

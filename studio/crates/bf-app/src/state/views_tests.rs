//! State tests of the switch to the desk (Task 16): the three views, and the ways into the desk from the others.

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::fixtures::drawers;
use crate::model::desk::{Drawer, RecipeRow};
use crate::model::episodes::EpisodeKey;
use crate::seam::Command;

#[test]
fn the_app_starts_on_the_desk_with_nothing_open() {
    let (s, _) = AppState::new(settings(), queue(), Vec::new(), 8);
    assert_eq!(s.vm.view, View::Desk);
    assert_eq!(s.vm.desk, crate::model::desk::DeskView::default());
}

#[test]
fn episodes_looks_for_the_videos_and_drops_an_old_delete_question() {
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    s.dispatch(Action::Go(View::Episodes));
    s.dispatch(Action::SelectEpisode(EpisodeKey::Fight(ids.tuba_euphonium)));
    s.dispatch(Action::AskDeleteEpisode);
    assert!(s.vm.episodes.asking_delete);
    s.dispatch(Action::Go(View::Desk));
    let fx = s.dispatch(Action::Go(View::Episodes));
    assert!(!s.vm.episodes.asking_delete, "the question does not outlive its visit");
    assert!(
        sent(&fx).iter().any(|c| matches!(c, Command::ScanLibrary { .. })),
        "{fx:?}"
    );
    assert!(s.vm.library.scanning);
    assert!(
        sent(&s.dispatch(Action::Go(View::Settings))).is_empty(),
        "Settings asks for nothing"
    );
    assert_eq!(s.vm.view, View::Settings);
}

#[test]
fn a_drawer_key_elsewhere_opens_its_drawer_on_the_desk() {
    for view in [View::Episodes, View::Settings] {
        let mut s = AppState::showing(drawers::requests());
        s.dispatch(Action::Go(view));
        s.dispatch(Action::OpenDrawer(Drawer::Queue));
        assert_eq!(
            (s.vm.view, s.vm.desk.drawer),
            (View::Desk, Some(Drawer::Queue)),
            "{view:?}"
        );
        // A drawer left open on the desk stays open when its key is pressed elsewhere.
        s.dispatch(Action::Go(view));
        s.dispatch(Action::OpenDrawer(Drawer::Queue));
        assert_eq!(
            (s.vm.view, s.vm.desk.drawer),
            (View::Desk, Some(Drawer::Queue)),
            "{view:?}"
        );
        // On the desk the key toggles it.
        s.dispatch(Action::OpenDrawer(Drawer::Queue));
        assert_eq!(s.vm.desk.drawer, None);
    }
}

#[test]
fn episodes_post_and_rematch_land_on_the_desk() {
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    s.dispatch(Action::Go(View::Episodes));
    s.dispatch(Action::PostEpisode(ids.tuba_euphonium));
    assert_eq!((s.vm.view, s.vm.desk.drawer), (View::Desk, Some(Drawer::ToPost)));
    assert_eq!(crate::state::post::shown(&s.vm), Some(ids.tuba_euphonium));

    s.dispatch(Action::Go(View::Episodes));
    s.dispatch(Action::RematchEpisode(EpisodeKey::Fight(ids.tuba_euphonium)));
    assert_eq!(s.vm.view, View::Desk);
    assert_eq!(s.vm.desk.drawer, None, "the new fight shows");
    assert_eq!(s.vm.draft.fighters, ["TUBA".to_string(), "EUPHONIUM".to_string()]);
}

#[test]
fn a_reopened_episode_lands_on_the_desk_with_its_fight() {
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    s.dispatch(Action::Go(View::Episodes));
    s.dispatch(Action::OpenDrawer(Drawer::ToPost));
    s.dispatch(Action::Go(View::Episodes));
    s.dispatch(Action::ReopenEpisode(EpisodeKey::Fight(ids.flute_tuba)));
    assert_eq!(s.vm.view, View::Episodes, "nothing moves until the fight is opened");
    let mut draft = s.vm.draft.clone();
    draft.fighters = ["FLUTE".to_string(), "TUBA".to_string()];
    draft.seed = Some(890);
    s.apply(Event::FightOpened {
        draft: Box::new(draft),
        title: "Flute vs Tuba, seed 890".to_string(),
    });
    assert_eq!(s.vm.view, View::Desk);
    assert_eq!(
        (s.vm.desk.drawer, s.vm.desk.open),
        (None, None),
        "the fight cards, nothing over them"
    );
    assert_eq!(s.vm.draft.seed, Some(890));
}

#[test]
fn using_a_fight_opens_the_music_row_and_a_take_plays_on_the_desk() {
    let mut s = AppState::showing(crate::fixtures::desk::with_take());
    s.dispatch(Action::OpenRow(Some(RecipeRow::Balance)));
    s.dispatch(Action::UseSeed);
    assert_eq!(s.vm.desk.open, Some(RecipeRow::Music));
    assert_eq!(s.vm.view, View::Desk);
}

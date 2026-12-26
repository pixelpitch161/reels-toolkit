//! State tests of the Requests drawer, To post and Episodes (Tasks 12, 13 and 15).

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::fixtures::drawers;
use crate::model::requests::Answers;
use crate::seam::Command;
use crate::state::requests::{RequestFilter, ago, filter_of, matches_search};

fn fights(s: &AppState) -> Vec<String> {
    let v = &s.vm.requests;
    v.listed(&s.vm.history)
        .into_iter()
        .map(|i| v.rows[i].fight.clone())
        .collect()
}

// Task 12

#[test]
fn the_filters_count_and_list_their_rows_most_asked_first() {
    let s = AppState::showing(drawers::requests_done());
    let v = &s.vm.requests;
    let counts = v.counts(&s.vm.history);
    assert_eq!(counts.iter().sum::<usize>(), v.rows.len());
    assert_eq!(counts[3], 1);
    let listed = fights(&s);
    assert_eq!(listed[0], "French Horn vs Trombone", "4 asked comes first");
    assert!(!listed.contains(&"Flute vs Tuba".to_string()), "done");
    assert!(listed.contains(&"Alto Sax vs Clarinet".to_string()), "made stays");
    let row = |f: &str| &v.rows[drawers::row_of(&s.vm, f)];
    assert_eq!(
        filter_of(row("Everyone vs the band director"), &Answers::of(&s.vm.history)),
        RequestFilter::OtherIdeas
    );
    assert_eq!(
        filter_of(row("Marimba vs Xylophone"), &Answers::of(&s.vm.history)),
        RequestFilter::NotInApp
    );
}

#[test]
fn starting_a_request_closes_the_drawer_over_the_fights() {
    let mut s = AppState::showing(drawers::requests());
    assert_eq!(s.vm.desk.drawer, Some(crate::model::desk::Drawer::Requests));
    let i = drawers::row_of(&s.vm, "Flute vs Tuba");
    s.dispatch(Action::SelectRequest(i));
    s.dispatch(Action::StartRequest(i));
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs Tuba"));
    assert_eq!(s.vm.desk.drawer, None, "the fight cards show");
    // N with the drawer open starts a request too, and closes it the same way.
    s.dispatch(Action::OpenDrawer(crate::model::desk::Drawer::Requests));
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.desk.drawer, None);
    // Another drawer open stays open.
    s.dispatch(Action::OpenDrawer(crate::model::desk::Drawer::Queue));
    s.dispatch(Action::StartRequest(i));
    assert_eq!(s.vm.desk.drawer, Some(crate::model::desk::Drawer::Queue));
}

#[test]
fn search_finds_a_fighter_or_a_handle() {
    let s = AppState::showing(drawers::requests());
    let row = |f: &str| s.vm.requests.rows[drawers::row_of(&s.vm, f)].clone();
    let tuba = row("Flute vs Tuba");
    for needle in ["tuba", "TUBA", " Flute ", "@sample_windy", "sample_windy", "windy", ""] {
        assert!(matches_search(&tuba, needle), "{needle}");
    }
    assert!(!matches_search(&tuba, "trombone"));
    assert!(!matches_search(&tuba, "@sample_honk"));
}

#[test]
fn a_filter_or_search_that_hides_the_open_row_closes_it() {
    let mut s = AppState::showing(drawers::requests());
    let tuba = drawers::row_of(&s.vm, "Flute vs Tuba");
    let fx = s.dispatch(Action::SelectRequest(tuba));
    assert!(sent(&fx).is_empty(), "opening a row starts nothing");
    assert_eq!(s.vm.requests.selected, Some(tuba));
    s.dispatch(Action::RequestSearch("tub".to_string()));
    assert_eq!(s.vm.requests.selected, Some(tuba), "still listed");
    assert_eq!(fights(&s), ["Flute vs Tuba"]);
    s.dispatch(Action::RequestSearch("horn".to_string()));
    assert_eq!(s.vm.requests.selected, None);
    s.dispatch(Action::RequestSearch(String::new()));
    s.dispatch(Action::SelectRequest(tuba));
    s.dispatch(Action::FilterRequests(RequestFilter::Done));
    assert_eq!(s.vm.requests.selected, None);
    assert_eq!(s.vm.requests.filter, RequestFilter::Done);
    // a row the drawer does not list cannot be opened
    s.dispatch(Action::SelectRequest(tuba));
    assert_eq!(s.vm.requests.selected, None);
    s.dispatch(Action::SelectRequest(999));
    assert_eq!(s.vm.requests.selected, None);
}

#[test]
fn ago_says_how_long_in_words() {
    assert_eq!(ago(100, 100), "just now");
    assert_eq!(ago(100, 50), "just now");
    assert_eq!(ago(0, 59), "just now");
    assert_eq!(ago(0, 60), "1 minute ago");
    assert_eq!(ago(0, 3_599), "59 minutes ago");
    assert_eq!(ago(0, 3 * 3_600), "3 hours ago");
    assert_eq!(ago(0, 86_400), "1 day ago");
    assert_eq!(ago(0, 5 * 86_400), "5 days ago");
}

// Task 13

#[test]
fn to_post_lists_unticked_videos_newest_first() {
    use crate::state::post::to_post;
    let (vm, ids) = drawers::to_post();
    assert_eq!(
        to_post(&vm.history, &vm.library.entries),
        [ids.flute_tuba, ids.tuba_euphonium],
        "not the uploaded one, nor the one whose folder is gone"
    );
    assert!(to_post(&vm.history, &[]).is_empty(), "no folder on disk");
    let s = AppState::showing(vm);
    assert_eq!(crate::state::post::shown(&s.vm), Some(ids.flute_tuba));
}

#[test]
fn a_post_copy_marks_it_and_shows_the_video_file() {
    use crate::state::post::PostCopy;
    let (vm, ids) = drawers::to_post();
    let mut s = AppState::showing(vm);
    let fx = s.dispatch(Action::PostCopied {
        id: ids.flute_tuba,
        what: PostCopy::Instagram,
    });
    let file = drawers::videos()
        .join("flute_vs_tuba_890")
        .join("flute_vs_tuba_890.mp4");
    assert_eq!(sent(&fx), [Command::RevealFile { path: file.clone() }]);
    assert_eq!(s.vm.post.copied, Some((ids.flute_tuba, PostCopy::Instagram)));
    let fx = s.dispatch(Action::PostCopied {
        id: ids.flute_tuba,
        what: PostCopy::Reply(0),
    });
    assert!(sent(&fx).is_empty(), "a reply shows no file");
    let fx = s.dispatch(Action::ShowPostFile(ids.flute_tuba));
    assert_eq!(sent(&fx), [Command::RevealFile { path: file }]);
    assert!(
        sent(&s.dispatch(Action::ShowPostFile(ids.gone))).is_empty(),
        "no folder on disk"
    );
    s.dispatch(Action::SelectPost(ids.tuba_euphonium));
    assert_eq!(crate::state::post::shown(&s.vm), Some(ids.tuba_euphonium));
    s.dispatch(Action::SelectPost(ids.uploaded));
    assert_eq!(
        s.vm.post.selected,
        Some(ids.tuba_euphonium),
        "an uploaded video is not to post"
    );
}

/// Each copy of a title or caption showed the video file again, so one video could open File Explorer four times.
/// The file is shown on a video's first copy while To post stays open; another video's first copy shows its own,
/// and once To post has been closed and opened again the next copy shows it once more.
#[test]
fn copies_show_each_video_file_once_while_to_post_is_open() {
    use crate::model::desk::Drawer;
    use crate::state::post::PostCopy;
    let (vm, ids) = drawers::to_post();
    let mut s = AppState::showing(vm);
    let copy = |s: &mut AppState, id: u64, what: PostCopy| sent(&s.dispatch(Action::PostCopied { id, what }));
    let flute = drawers::videos()
        .join("flute_vs_tuba_890")
        .join("flute_vs_tuba_890.mp4");
    let tuba = drawers::videos()
        .join("tuba_vs_euphonium_2207")
        .join("tuba_vs_euphonium_2207.mp4");
    let mut shown = Vec::new();
    for what in [
        PostCopy::YoutubeTitle,
        PostCopy::YoutubeDescription,
        PostCopy::Instagram,
        PostCopy::Tiktok,
    ] {
        shown.extend(copy(&mut s, ids.flute_tuba, what));
    }
    assert_eq!(
        shown,
        [Command::RevealFile { path: flute.clone() }],
        "four copies, one window"
    );
    assert_eq!(
        s.vm.post.copied,
        Some((ids.flute_tuba, PostCopy::Tiktok)),
        "each still says Copied"
    );
    // another video's first copy shows its own file
    assert_eq!(
        copy(&mut s, ids.tuba_euphonium, PostCopy::Instagram),
        [Command::RevealFile { path: tuba }]
    );
    assert!(copy(&mut s, ids.tuba_euphonium, PostCopy::Tiktok).is_empty());
    // Show file always shows it
    assert_eq!(
        sent(&s.dispatch(Action::ShowPostFile(ids.flute_tuba))),
        [Command::RevealFile { path: flute.clone() }]
    );
    // To post closed and opened again: the first copy shows the file again
    s.dispatch(Action::CloseDrawer);
    s.dispatch(Action::OpenDrawer(Drawer::ToPost));
    assert_eq!(
        copy(&mut s, ids.flute_tuba, PostCopy::YoutubeTitle),
        [Command::RevealFile { path: flute }]
    );
}

#[test]
fn post_replies_name_each_handle() {
    use crate::state::post::replies;
    let (vm, ids) = drawers::to_post();
    assert_eq!(
        replies(&vm, ids.flute_tuba),
        [
            (
                "@sample_tubatime your Flute vs Tuba rematch is up!".to_string(),
                Some("TT".to_string())
            ),
            (
                "@sample_windy your Flute vs Tuba rematch is up!".to_string(),
                Some("TT".to_string())
            ),
            (
                "@sample_oompah your Flute vs Tuba rematch is up!".to_string(),
                Some("TT".to_string())
            ),
        ]
    );
    assert!(replies(&vm, ids.tuba_euphonium).is_empty(), "no request");
    let mut vm = vm;
    let mut facts = vm.history.fight(ids.tuba_euphonium).unwrap().video.clone().unwrap();
    facts.request = Some(crate::model::history::RequestLink {
        fight: "Alto Sax vs Clarinet".to_string(),
        handles: vec!["sample_licorice".to_string()],
        people: 2,
        comment: String::new(),
    });
    vm.history.set_video(ids.tuba_euphonium, facts);
    assert_eq!(
        replies(&vm, ids.tuba_euphonium),
        [(
            "@sample_licorice your Tuba vs Euphonium fight is up!".to_string(),
            Some("IG".to_string())
        )],
        "a New request's fight, by its video's names; a handle without its @"
    );
}

#[test]
fn ticking_a_post_uploaded_makes_its_request_done() {
    use crate::model::requests::{RequestState, state_of};
    use crate::state::post::to_post;
    let (vm, ids) = drawers::to_post();
    let mut s = AppState::showing(vm);
    let row = s.vm.requests.rows[drawers::row_of(&s.vm, "Flute vs Tuba")].clone();
    assert!(matches!(state_of(&row, &s.vm.history), RequestState::Made { .. }));
    s.dispatch(Action::SetUploaded {
        id: ids.flute_tuba,
        uploaded: true,
    });
    assert_eq!(to_post(&s.vm.history, &s.vm.library.entries), [ids.tuba_euphonium]);
    assert!(matches!(state_of(&row, &s.vm.history), RequestState::Done { .. }));
    assert_eq!(crate::state::post::shown(&s.vm), Some(ids.tuba_euphonium));
}

// Task 15

#[test]
fn episodes_tick_a_folder_with_no_row_into_the_history() {
    use crate::model::episodes::{EpisodeKey, episodes};
    let (vm, _) = drawers::episodes();
    let mut s = AppState::showing(vm);
    let folder = drawers::videos().join("oboe_vs_bassoon_662");
    let before = s.vm.history.fights.len();
    let fx = s.dispatch(Action::TickEpisode {
        key: EpisodeKey::Folder(folder.clone()),
        uploaded: true,
    });
    assert!(fx.iter().any(|e| matches!(e, Effect::SaveHistory(_))));
    assert_eq!(s.vm.history.fights.len(), before + 1);
    let rows = episodes(&s.vm.history, &s.vm.library.entries);
    let oboe = rows.iter().find(|r| r.folder.as_ref() == Some(&folder)).unwrap();
    assert!(oboe.id.is_some() && oboe.uploaded, "now a history row, ticked");
    assert_eq!(oboe.fighters, ["OBOE".to_string(), "BASSOON".to_string()]);
    assert_eq!(rows.len(), before + 1, "the folder is not listed twice");
}

#[test]
fn episodes_delete_asks_then_removes_the_row_and_folder() {
    use crate::model::episodes::EpisodeKey;
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    let key = EpisodeKey::Fight(ids.tuba_euphonium);
    s.dispatch(Action::AskDeleteEpisode);
    assert!(!s.vm.episodes.asking_delete, "nothing selected");
    s.dispatch(Action::SelectEpisode(key.clone()));
    s.dispatch(Action::AskDeleteEpisode);
    assert!(s.vm.episodes.asking_delete);
    s.dispatch(Action::KeepEpisode);
    assert!(!s.vm.episodes.asking_delete && s.vm.history.fight(ids.tuba_euphonium).is_some());
    s.dispatch(Action::AskDeleteEpisode);
    let fx = s.dispatch(Action::DeleteEpisode(key));
    let folder = drawers::videos().join("tuba_vs_euphonium_2207");
    assert_eq!(sent(&fx), [Command::DeleteVideo { folder: folder.clone() }]);
    // nothing goes until the engine says the folder is gone
    assert!(s.vm.history.fight(ids.tuba_euphonium).is_some());
    assert!(s.vm.library.entries.iter().any(|e| e.folder == folder));
    assert!(!fx.iter().any(|e| matches!(e, Effect::SaveHistory(_))));
    assert!(!s.vm.episodes.asking_delete);
    let fx = s.apply(Event::VideoDeleted {
        folder: folder.clone(),
        problem: None,
    });
    assert!(s.vm.history.fight(ids.tuba_euphonium).is_none());
    assert!(!s.vm.library.entries.iter().any(|e| e.folder == folder));
    assert!(!s.vm.library.covers.contains_key(&folder));
    assert!(fx.iter().any(|e| matches!(e, Effect::SaveHistory(_))));
    assert_eq!(s.vm.episodes.selected, None);
    assert!(s.vm.notices.is_empty());
    // an old episode with no folder: only its row goes
    let fx = s.dispatch(Action::DeleteEpisode(EpisodeKey::Fight(0)));
    assert!(sent(&fx).is_empty() && s.vm.history.fight(0).is_none());
}

#[test]
fn episodes_a_refused_delete_keeps_the_row_and_says_why() {
    use crate::model::episodes::EpisodeKey;
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    let key = EpisodeKey::Fight(ids.flute_tuba);
    let before = s.vm.history.fight(ids.flute_tuba).cloned();
    s.dispatch(Action::SelectEpisode(key.clone()));
    s.dispatch(Action::AskDeleteEpisode);
    let folder = drawers::videos().join("flute_vs_tuba_890");
    let fx = s.dispatch(Action::DeleteEpisode(key.clone()));
    assert_eq!(sent(&fx), [Command::DeleteVideo { folder: folder.clone() }]);
    let words = format!(
        "{} holds Thumbs.db, which the app did not make, so the folder was not deleted.",
        folder.display()
    );
    let fx = s.apply(Event::VideoDeleted {
        folder: folder.clone(),
        problem: Some(words.clone()),
    });
    // the row keeps its tick and its request link; the folder stays listed; nothing is saved
    assert_eq!(s.vm.history.fight(ids.flute_tuba).cloned(), before);
    assert!(s.vm.library.entries.iter().any(|e| e.folder == folder));
    assert!(s.vm.library.covers.contains_key(&folder));
    assert!(!fx.iter().any(|e| matches!(e, Effect::SaveHistory(_))));
    assert_eq!(s.vm.notices, [Notice { text: words }]);
    assert_eq!(s.vm.episodes.selected, Some(key), "still selected");
}

#[test]
fn episodes_post_opens_only_a_video_in_to_post() {
    use crate::model::desk::Drawer;
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    // ticked Uploaded: not in To post, so the drawer would show another video
    s.dispatch(Action::PostEpisode(ids.uploaded));
    assert_eq!(s.vm.desk.drawer, None);
    assert_eq!(s.vm.post.selected, None);
    // an old episode with no folder on disk
    s.dispatch(Action::PostEpisode(0));
    assert_eq!(s.vm.desk.drawer, None);
    s.dispatch(Action::PostEpisode(ids.flute_tuba));
    assert_eq!(s.vm.desk.drawer, Some(Drawer::ToPost));
    assert_eq!(crate::state::post::shown(&s.vm), Some(ids.flute_tuba));
}

#[test]
fn episodes_reopen_rematch_post_and_show_file() {
    use crate::model::desk::Drawer;
    use crate::model::episodes::EpisodeKey;
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    let fx = s.dispatch(Action::ReopenEpisode(EpisodeKey::Fight(ids.flute_tuba)));
    let fight_file = drawers::videos()
        .join("flute_vs_tuba_890")
        .join("flute_vs_tuba_890.toml");
    assert_eq!(sent(&fx), [Command::OpenFight { path: fight_file }]);
    assert!(
        sent(&s.dispatch(Action::ReopenEpisode(EpisodeKey::Fight(0)))).is_empty(),
        "no file on disk"
    );
    let fx = s.dispatch(Action::ShowEpisodeFile(EpisodeKey::Fight(ids.flute_tuba)));
    assert_eq!(
        sent(&fx),
        [Command::RevealFile {
            path: drawers::videos()
                .join("flute_vs_tuba_890")
                .join("flute_vs_tuba_890.mp4")
        }]
    );
    s.dispatch(Action::PostEpisode(ids.tuba_euphonium));
    assert_eq!(s.vm.desk.drawer, Some(Drawer::ToPost));
    assert_eq!(crate::state::post::shown(&s.vm), Some(ids.tuba_euphonium));
    s.dispatch(Action::RematchEpisode(EpisodeKey::Fight(ids.tuba_euphonium)));
    assert_eq!(s.vm.draft.fighters, ["TUBA".to_string(), "EUPHONIUM".to_string()]);
    assert_eq!(s.vm.draft.seed, None);
}

#[test]
fn episodes_filters_close_a_hidden_selection() {
    use crate::model::episodes::{EpisodeFilter, EpisodeKey};
    let (vm, ids) = drawers::episodes();
    let mut s = AppState::showing(vm);
    s.set_clock(crate::state::requests::Clock::new(|| drawers::NOW));
    s.dispatch(Action::SelectEpisode(EpisodeKey::Fight(ids.uploaded)));
    s.dispatch(Action::FilterEpisodes(EpisodeFilter::ThisWeek));
    assert_eq!(s.vm.episodes.selected, Some(EpisodeKey::Fight(ids.uploaded)));
    s.dispatch(Action::FilterEpisodes(EpisodeFilter::NotUploaded));
    assert_eq!(s.vm.episodes.selected, None);
    s.dispatch(Action::EpisodeSearch("2207".to_string()));
    assert_eq!(s.vm.episodes.search, "2207");
}

#[test]
fn episodes_filter_by_game() {
    use crate::model::episodes::{EpisodeFilter, EpisodeKey, episodes, listed};
    let (mut vm, ids) = drawers::episodes();
    // Tuba vs Euphonium was made as a Bar Fight, and so was the Oboe vs Bassoon folder the history has no row for.
    let row = vm
        .history
        .fights
        .iter_mut()
        .find(|f| f.id == ids.tuba_euphonium)
        .unwrap();
    row.video.as_mut().unwrap().game = Game::BarFight;
    let oboe = vm
        .library
        .entries
        .iter_mut()
        .find(|e| e.title == "Oboe vs Bassoon")
        .unwrap();
    oboe.fight.as_mut().unwrap().details.game = Game::BarFight;
    let oboe = EpisodeKey::Folder(oboe.folder.clone());
    let rows = episodes(&vm.history, &vm.library.entries);
    let game_of = |key: &EpisodeKey| rows.iter().find(|r| &r.key() == key).unwrap().game;
    assert_eq!(game_of(&EpisodeKey::Fight(ids.tuba_euphonium)), Game::BarFight);
    assert_eq!(game_of(&oboe), Game::BarFight, "a folder's game is its fight file's");
    assert_eq!(
        game_of(&EpisodeKey::Fight(ids.flute_tuba)),
        Game::Boxing,
        "a video that names none is boxing"
    );
    let keys_in = |game: Option<Game>| -> Vec<EpisodeKey> {
        let shown = listed(&rows, EpisodeFilter::All, game, "", &vm.history, drawers::NOW);
        shown.iter().map(|r| r.key()).collect()
    };
    assert_eq!(
        keys_in(Some(Game::BarFight)),
        [EpisodeKey::Fight(ids.tuba_euphonium), oboe.clone()]
    );
    assert_eq!(keys_in(Some(Game::Boxing)).len(), rows.len() - 2);
    assert_eq!(keys_in(None).len(), rows.len());
    let not_uploaded = listed(
        &rows,
        EpisodeFilter::NotUploaded,
        Some(Game::Boxing),
        "",
        &vm.history,
        drawers::NOW,
    );
    let not_uploaded: Vec<_> = not_uploaded.iter().map(|r| r.key()).collect();
    assert_eq!(
        not_uploaded,
        [EpisodeKey::Fight(ids.flute_tuba)],
        "with the other chips"
    );
    // The chips: a selection they hide closes; both games again lists every row.
    let mut s = AppState::showing(vm);
    s.set_clock(crate::state::requests::Clock::new(|| drawers::NOW));
    s.dispatch(Action::SelectEpisode(EpisodeKey::Fight(ids.tuba_euphonium)));
    s.dispatch(Action::FilterEpisodeGame(Some(Game::BarFight)));
    assert_eq!(
        (s.vm.episodes.game, s.vm.episodes.selected.clone()),
        (Some(Game::BarFight), Some(EpisodeKey::Fight(ids.tuba_euphonium)))
    );
    s.dispatch(Action::FilterEpisodeGame(Some(Game::Boxing)));
    assert_eq!(s.vm.episodes.selected, None);
    s.dispatch(Action::FilterEpisodeGame(None));
    assert_eq!(s.vm.episodes.game, None);
    // Rematch makes the same pair in the same game.
    s.dispatch(Action::RematchEpisode(EpisodeKey::Fight(ids.tuba_euphonium)));
    assert_eq!(s.vm.draft.fighters, ["TUBA".to_string(), "EUPHONIUM".to_string()]);
    assert_eq!(
        (s.vm.draft.game, s.vm.draft.bar),
        (Game::BarFight, BarSettings::DEFAULT)
    );
    s.dispatch(Action::RematchEpisode(EpisodeKey::Fight(ids.flute_tuba)));
    assert_eq!(s.vm.draft.game, Game::Boxing);
}

/// Two Stage Dive videos beside the fixture's: Tuba vs Euphonium as teams of 3 on the pit (uploaded) and Flute vs Tuba as
/// a Free For All of 5 on a stage the user has deleted since. Returns their ids.
fn with_stage_dives(vm: &mut ViewModel, ids: &drawers::EpisodeIds) -> (u64, u64) {
    use crate::model::draft::Kind;
    use crate::model::history::{DiveMatch, FightDetails};
    let dive = |kind: Kind, heads: Vec<u8>, stage: &str| FightDetails {
        tempo_bpm: 120.0,
        theme: "big_top".to_string(),
        handicap: vec![1.0, 1.0],
        game: Game::StageDive,
        dive: Some(DiveMatch {
            kind,
            heads,
            stage: stage.to_string(),
            sides: Vec::new(),
        }),
    };
    let made = vm.history.fight(ids.flute_tuba).unwrap().made;
    let teams = vm.history.record_with(
        ["TUBA".to_string(), "EUPHONIUM".to_string()],
        31,
        Some(dive(Kind::Teams, vec![3, 3], "The pit")),
        Some("TUBA".to_string()),
        made + 10,
    );
    vm.history.set_uploaded(teams, true);
    let free_for_all = vm.history.record_with(
        ["FLUTE".to_string(), "TUBA".to_string()],
        32,
        Some(dive(Kind::FreeForAll, vec![1; 5], "Two rooms")),
        Some("OBOE".to_string()),
        made + 20,
    );
    (teams, free_for_all)
}

#[test]
fn episodes_filter_by_game_and_match() {
    use crate::model::draft::Kind;
    use crate::model::episodes::{EpisodeFilter, EpisodeKey, ModeFilter, episodes, listed};
    let (mut vm, ids) = drawers::episodes();
    let (teams, free_for_all) = with_stage_dives(&mut vm, &ids);
    let rows = episodes(&vm.history, &vm.library.entries);
    let row = |id: u64| rows.iter().find(|r| r.id == Some(id)).unwrap();
    // the Mode column: the game, and a Stage Dive's match after it
    assert_eq!(row(teams).mode_words(), "Stage Dive · Teams 3 v 3");
    assert_eq!(row(free_for_all).mode_words(), "Stage Dive · Free For All of 5");
    assert_eq!(row(ids.flute_tuba).mode_words(), "Boxing");
    let ids_in = |game: Option<Game>, kind: Option<Kind>| -> Vec<Option<u64>> {
        let shown = listed(
            &rows,
            EpisodeFilter::All,
            ModeFilter { game, kind },
            "",
            &vm.history,
            drawers::NOW,
        );
        shown.iter().map(|r| r.id).collect()
    };
    assert_eq!(ids_in(Some(Game::StageDive), None), [Some(free_for_all), Some(teams)]);
    assert_eq!(ids_in(Some(Game::StageDive), Some(Kind::Teams)), [Some(teams)]);
    assert_eq!(
        ids_in(Some(Game::StageDive), Some(Kind::FreeForAll)),
        [Some(free_for_all)]
    );
    assert!(ids_in(Some(Game::StageDive), Some(Kind::Duel)).is_empty());
    assert_eq!(ids_in(Some(Game::Boxing), None).len(), rows.len() - 2);
    assert_eq!(ids_in(None, None).len(), rows.len());
    // The chips: a match chip only with Stage Dive on; another game clears it; a selection it hides closes.
    let mut s = AppState::showing(vm);
    s.set_clock(crate::state::requests::Clock::new(|| drawers::NOW));
    s.dispatch(Action::FilterEpisodeKind(Some(Kind::Teams)));
    assert_eq!(s.vm.episodes.kind, None, "no match chips without Stage Dive");
    s.dispatch(Action::SelectEpisode(EpisodeKey::Fight(free_for_all)));
    s.dispatch(Action::FilterEpisodeGame(Some(Game::StageDive)));
    s.dispatch(Action::FilterEpisodeKind(Some(Kind::FreeForAll)));
    assert_eq!(
        (s.vm.episodes.mode(), s.vm.episodes.selected.clone()),
        (
            ModeFilter {
                game: Some(Game::StageDive),
                kind: Some(Kind::FreeForAll)
            },
            Some(EpisodeKey::Fight(free_for_all))
        )
    );
    s.dispatch(Action::FilterEpisodeKind(Some(Kind::Teams)));
    assert_eq!(s.vm.episodes.selected, None);
    s.dispatch(Action::FilterEpisodeGame(Some(Game::Boxing)));
    assert_eq!(s.vm.episodes.kind, None, "another game clears the match chip");
}

/// A rematch is the same pair, game and kind with its numbers, on the stage of the video it rematches while there still is
/// one of that name.
#[test]
fn rematch_same_game_kind_and_stage() {
    use crate::model::draft::Kind;
    use crate::model::episodes::EpisodeKey;
    use crate::model::stages::StageChoice;
    let (mut vm, ids) = drawers::episodes();
    let (teams, free_for_all) = with_stage_dives(&mut vm, &ids);
    let mut s = AppState::showing(vm);
    s.set_clock(crate::state::requests::Clock::new(|| drawers::NOW));
    s.dispatch(Action::RematchEpisode(EpisodeKey::Fight(teams)));
    let d = s.vm.draft.clone();
    assert_eq!(d.fighters, ["TUBA".to_string(), "EUPHONIUM".to_string()]);
    assert_eq!(
        (d.game, d.dive.kind, d.dive.a_side, d.dive.stage.clone()),
        (Game::StageDive, Kind::Teams, 3, StageChoice::of_key("pit"))
    );
    assert!([0, 1].iter().all(|&side| d.dive.is_one(&d.fighters, side)));
    s.dispatch(Action::RematchEpisode(EpisodeKey::Fight(free_for_all)));
    let d = s.vm.draft.clone();
    assert_eq!(
        (d.game, d.dive.kind, d.dive.players),
        (Game::StageDive, Kind::FreeForAll, 5)
    );
    assert_eq!(
        d.dive.stage,
        StageChoice::of_key("pit"),
        "that stage is gone: the desk's own stays"
    );
    let everyone = d.dive.everyone(&d.fighters);
    assert!(
        everyone[..2] == ["FLUTE", "TUBA"] && everyone.iter().all(|name| !name.is_empty()),
        "{everyone:?}"
    );
    // A rematch is the same kind: the uploaded teams make Tuba vs Euphonium in teams a rematch, not a one on one.
    let h = &s.vm.history;
    let pair = ["EUPHONIUM".to_string(), "TUBA".to_string()];
    assert!(h.has_uploaded(&pair, Game::StageDive, Some(Kind::Teams)));
    assert!(!h.has_uploaded(&pair, Game::StageDive, Some(Kind::Duel)));
    assert!(!h.has_uploaded(&pair, Game::Boxing, None));
    let details = |kind| crate::model::history::FightDetails {
        tempo_bpm: 120.0,
        theme: "big_top".to_string(),
        handicap: vec![1.0, 1.0],
        game: Game::StageDive,
        dive: Some(crate::model::history::DiveMatch {
            kind,
            heads: vec![1, 1],
            stage: String::new(),
            sides: Vec::new(),
        }),
    };
    assert!(h.is_rematch(&pair, 99, Some(&details(Kind::Teams))));
    assert!(!h.is_rematch(&pair, 99, Some(&details(Kind::Duel))));
}

/// The drawer and the toolbar ask how every request stands on every frame, so a frame may not read the fights' words
/// again for each request and each video (24 December 2026: 195 requests and 40 videos took 330 ms a frame).
#[test]
fn a_frame_of_the_list_reads_no_fights_words_again() {
    use crate::model::requests::FIGHTS_READ;
    let mut vm = drawers::requests();
    let fights: Vec<String> = vm.requests.rows.iter().map(|r| r.fight.clone()).collect();
    for n in 0..60 {
        let fight = &fights[n % fights.len()];
        drawers::made_for(&mut vm.history, ["FLUTE", "TUBA"], fight, n as u64, 0, false);
    }
    let frame = || {
        let before = FIGHTS_READ.get();
        let counts = vm.requests.counts(&vm.history);
        let listed = vm.requests.listed(&vm.history);
        let open = crate::screens::desk::open_requests(&vm);
        let next = crate::state::post::next_request(&vm);
        assert!(!listed.is_empty() && counts.iter().sum::<usize>() == fights.len() && open > 0 && next.is_some());
        FIGHTS_READ.get() - before
    };
    let first = frame();
    assert!(first <= fights.len(), "each fight's words once, not {first} times");
    assert_eq!(frame(), 0, "nothing to read again");
}

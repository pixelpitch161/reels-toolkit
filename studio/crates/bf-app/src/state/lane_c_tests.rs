//! State tests of the Requests drawer, To post and Episodes (Tasks 12, 13 and 15).

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::fixtures::drawers;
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
    let counts = [
        RequestFilter::CanMake,
        RequestFilter::NotInApp,
        RequestFilter::OtherIdeas,
        RequestFilter::Done,
    ]
    .map(|f| v.count(f, &s.vm.history));
    assert_eq!(counts.iter().sum::<usize>(), v.rows.len());
    assert_eq!(counts[3], 1);
    let listed = fights(&s);
    assert_eq!(listed[0], "French Horn vs Trombone", "4 asked comes first");
    assert!(!listed.contains(&"Flute vs Tuba".to_string()), "done");
    assert!(listed.contains(&"Alto Sax vs Clarinet".to_string()), "made stays");
    let row = |f: &str| &v.rows[drawers::row_of(&s.vm, f)];
    assert_eq!(
        filter_of(row("Everyone vs the band director"), &s.vm.history),
        RequestFilter::OtherIdeas
    );
    assert_eq!(
        filter_of(row("Marimba vs Vibraphone"), &s.vm.history),
        RequestFilter::NotInApp
    );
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
            "@sample_licorice your Alto Sax vs Clarinet fight is up!".to_string(),
            Some("IG".to_string())
        )],
        "a New request's fight; a handle without its @"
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

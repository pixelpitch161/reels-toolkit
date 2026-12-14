//! State tests of the Requests drawer, To post and Episodes (Tasks 12, 13 and 15).

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::fixtures::drawers;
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

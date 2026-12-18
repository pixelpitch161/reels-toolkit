//! State tests of requests that name two teams or three or more fighters (Task 23a): starting one sets the desk to
//! Stage Dive with the kind it asks for and its names locked in the places; one that cannot start says why and
//! starts nothing; a plain pair request starts as today in every game.

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::draft::{Fill, Kind, Place, Start};
use crate::model::requests::{Extra, Pair};

/// A list with a team request, a many request, two that cannot start and a plain pair.
const LIST: &str = r#"{"requests":[
    {"fight":"Flute and Tuba vs French Horn and Clarinet","kind":"Other idea","people":4,
     "asks":[{"handle":"@sample_one","said":"flute and tuba take it","pick":"Tuba"}],"example":"flute and tuba take it"},
    {"fight":"Flute, Tuba, Horn, Oboe and Piano","kind":"New","people":2},
    {"fight":"Flute, Tuba, Horn, Oboe, Piano, Organ and Harp","kind":"Other idea","people":9},
    {"fight":"Flute and Kazoo vs Horn and Tuba","kind":"Other idea","people":8},
    {"fight":"Flute vs Tuba","kind":"New","people":3}
]}"#;

/// The sample roster with a KAZOO, a fighter that has no Stage Dive row.
fn with_kazoo() -> crate::model::roster::Roster {
    let mut r = crate::seam::sample::roster();
    let mut kazoo = r.fighters[0].clone();
    kazoo.name = "KAZOO".to_string();
    kazoo.display = "Kazoo".to_string();
    r.fighters.push(kazoo);
    r
}

/// A ready desk (FLUTE vs TROMBONE, boxing) showing `LIST`, its roster with the KAZOO.
fn listing() -> AppState {
    let mut s = ready();
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(LIST.to_string())));
    s.apply(Event::Roster(with_kazoo()));
    assert_eq!(s.vm.requests.rows.len(), 5);
    s
}

fn locked(name: &str) -> Place {
    Place {
        name: Some(name.to_string()),
        locked: true,
    }
}

#[test]
fn starting_a_team_request_sets_mixed_pairs_with_its_partners_locked() {
    let mut s = listing();
    s.vm.draft.dive.fill = Fill::Fairest;
    let i = row_index(&s, "Flute and Tuba vs French Horn and Clarinet");
    assert_eq!(
        s.vm.requests.rows[i].extra,
        Extra::Partners(["TUBA".to_string(), "CLARINET".to_string()])
    );
    s.dispatch(Action::StartRequest(i));
    let d = &s.vm.draft;
    assert_eq!(d.game, Game::StageDive);
    assert_eq!(d.fighters, pair_of("FLUTE", "HORN"), "the two leads");
    assert_eq!(d.dive.kind, Kind::Pairs);
    assert_eq!(d.dive.places, vec![locked("TUBA"), locked("CLARINET")]);
    assert_eq!(d.dive.places_in_use(), [Some("TUBA"), Some("CLARINET")]);
    assert_eq!(d.handicap, [1.0, 1.0], "a Stage Dive has no handicap");
    assert_eq!(
        d.request.fight.as_deref(),
        Some("Flute and Tuba vs French Horn and Clarinet")
    );
    assert_eq!(d.request.pick, Some(0), "Tuba is on the left team");
    assert_eq!(s.vm.requests.selected, Some(i));
}

#[test]
fn starting_a_many_request_sets_a_free_for_all_of_that_many() {
    let mut s = listing();
    s.dispatch(Action::SetGame(Game::BarFight));
    let i = row_index(&s, "Flute, Tuba, Horn, Oboe and Piano");
    s.dispatch(Action::StartRequest(i));
    let d = &s.vm.draft;
    assert_eq!(d.game, Game::StageDive);
    assert_eq!(d.fighters, pair_of("FLUTE", "TUBA"));
    assert_eq!(d.dive.kind, Kind::FreeForAll);
    assert_eq!(d.dive.players, 5);
    assert_eq!(d.dive.places, vec![locked("HORN"), locked("OBOE"), locked("PIANO")]);
    assert_eq!(d.dive.start, Start::Ring, "a Free For All starts from its own start");
    assert_eq!(d.request.fight.as_deref(), Some("Flute, Tuba, Horn, Oboe and Piano"));
    // Places left over from a bigger match are not kept past the ones it names.
    let mut s = listing();
    s.vm.draft.dive.places = vec![locked("VIOLIN"); 5];
    s.dispatch(Action::StartRequest(i));
    assert_eq!(
        s.vm.draft.dive.places,
        vec![locked("HORN"), locked("OBOE"), locked("PIANO")]
    );
}

#[test]
fn a_stage_dive_request_that_cannot_start_starts_nothing() {
    let mut s = listing();
    let before = s.vm.draft.clone();
    for fight in [
        "Flute, Tuba, Horn, Oboe, Piano, Organ and Harp",
        "Flute and Kazoo vs Horn and Tuba",
    ] {
        let i = row_index(&s, fight);
        assert!(matches!(s.vm.requests.rows[i].pair, Pair::Fighters(_)), "{fight}");
        s.dispatch(Action::StartRequest(i));
        assert_eq!(s.vm.draft, before, "{fight}");
    }
    let row = |s: &AppState, fight: &str| s.vm.requests.rows[row_index(s, fight)].clone();
    assert_eq!(
        crate::model::requests::dive_refusal(&row(&s, "Flute, Tuba, Horn, Oboe, Piano, Organ and Harp")).as_deref(),
        Some("A Stage Dive holds 6 fighters at most, and this request names 7.")
    );
    assert_eq!(
        crate::model::requests::dive_refusal(&row(&s, "Flute and Kazoo vs Horn and Tuba")).as_deref(),
        Some("Kazoo can't play Stage Dive yet.")
    );
    // On a Stage Dive desk, Next request passes over the two (the most asked) and starts the first that can start.
    s.dispatch(Action::SetGame(Game::StageDive));
    s.dispatch(Action::NextRequest);
    assert_eq!(
        s.vm.draft.request.fight.as_deref(),
        Some("Flute and Tuba vs French Horn and Clarinet")
    );
}

#[test]
fn autopilot_leaves_stage_dive_requests_out() {
    let s = listing();
    let plan = crate::model::autopilot::plan_rows(&s.vm.requests.rows, &s.vm.history, |r| s.vm.health_of(r));
    let fights: Vec<&str> = plan.iter().map(|r| r.fight.as_str()).collect();
    assert_eq!(fights, ["Flute vs Tuba"]);
}

#[test]
fn a_plain_pair_request_starts_as_today_in_every_game() {
    for game in [Game::Boxing, Game::BarFight, Game::StageDive] {
        let mut s = listing();
        s.dispatch(Action::SetGame(game));
        let i = row_index(&s, "Flute vs Tuba");
        let mut want = s.request_draft(&pair_of("FLUTE", "TUBA"));
        want.request = crate::state::requests::request_of(&s.vm.requests.rows[i]);
        s.dispatch(Action::StartRequest(i));
        assert_eq!(s.vm.draft, want, "{game:?}");
        assert_eq!(s.vm.draft.game, game);
    }
    // On a Stage Dive of mixed pairs or a Free For All, the places stay as they are: only the pair changes.
    for (kind, places) in [
        (Kind::Pairs, vec![locked("VIOLIN"), Place::default()]),
        (
            Kind::FreeForAll,
            vec![locked("VIOLIN"), locked("CELLO"), Place::default()],
        ),
    ] {
        let mut s = listing();
        s.dispatch(Action::SetGame(Game::StageDive));
        s.vm.draft.dive.kind = kind;
        s.vm.draft.dive.players = 5;
        s.vm.draft.dive.places = places.clone();
        let dive = s.vm.draft.dive.clone();
        s.dispatch(Action::StartRequest(row_index(&s, "Flute vs Tuba")));
        assert_eq!(s.vm.draft.fighters, pair_of("FLUTE", "TUBA"));
        assert_eq!(s.vm.draft.dive, dive, "{kind:?}");
    }
}

/// Ruling 66: Next request on a boxing or Bar Fight desk passes over Stage Dive requests, so those games take
/// requests as before; on a Stage Dive desk it takes them like any request.
#[test]
fn next_request_takes_stage_dive_requests_only_on_a_stage_dive_desk() {
    for game in [Game::Boxing, Game::BarFight] {
        let mut s = listing();
        s.dispatch(Action::SetGame(game));
        s.dispatch(Action::NextRequest);
        assert_eq!(s.vm.draft.game, game);
        assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs Tuba"), "{game:?}");
    }
    let mut s = listing();
    s.dispatch(Action::SetGame(Game::StageDive));
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft.game, Game::StageDive);
    assert_eq!(
        s.vm.draft.request.fight.as_deref(),
        Some("Flute and Tuba vs French Horn and Clarinet"),
        "the first that can start, the two that cannot passed over"
    );
}

/// A search finds a Stage Dive request by the extras' names too, roster or shown, not only as the fight is written.
#[test]
fn search_finds_a_stage_dive_request_by_its_extras() {
    let json = r#"{"requests":[
        {"fight":"Flute and Horn vs Tuba and Clarinet"},
        {"fight":"Flute, Tuba, Horn and Oboe"}
    ]}"#;
    let mut s = ready();
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(json.to_string())));
    for row in &s.vm.requests.rows {
        assert!(
            crate::state::requests::matches_search(row, "french horn"),
            "{}",
            row.fight
        );
        assert!(
            !crate::state::requests::matches_search(row, "trombone"),
            "{}",
            row.fight
        );
    }
}

/// A plain pair request started on a Stage Dive desk keeps the pair as today, also with a fighter that has no
/// Stage Dive row: the desk is answered in words, and nothing panics.
#[test]
fn a_plain_pair_with_no_stage_dive_row_is_answered_in_words() {
    let json = r#"{"requests":[{"fight":"Oboe vs Target Dummy","kind":"New","people":1}]}"#;
    let mut s = ready();
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(json.to_string())));
    let mut roster = crate::seam::sample::roster();
    let mut dummy = roster.fighters[0].clone();
    dummy.name = "TARGET DUMMY".to_string();
    dummy.display = "Target dummy".to_string();
    roster.fighters.push(dummy);
    s.apply(Event::Roster(roster));
    s.dispatch(Action::SetGame(Game::StageDive));
    s.vm.draft.dive.kind = Kind::Duel;
    s.dispatch(Action::StartRequest(row_index(&s, "Oboe vs Target Dummy")));
    assert_eq!(s.vm.draft.game, Game::StageDive);
    assert_eq!(s.vm.draft.fighters, pair_of("OBOE", "TARGET DUMMY"));
    let Event::FightInfo { problem, .. } = crate::engine::content::describe(s.generation, &s.vm.draft) else {
        panic!("a description");
    };
    let problem = problem.expect("a problem in words");
    assert!(problem.contains("Target"), "{problem}");
}

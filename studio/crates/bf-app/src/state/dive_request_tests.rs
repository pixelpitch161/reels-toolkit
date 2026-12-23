//! State tests of requests that name two teams or three or more fighters (Task 23a): starting one sets the desk to
//! Stage Dive with the kind it asks for and its names locked in the places; one that cannot start says why and
//! starts nothing; a plain pair request starts as today in every game.

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::draft::{Fill, Kind, Place, Start};
use crate::model::health::Health;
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

/// The sample roster with a KAZOO, a new fighter: it has moves in Boxing only.
fn with_kazoo() -> crate::model::roster::Roster {
    let mut r = crate::seam::sample::roster();
    let mut kazoo = r.fighters[0].clone();
    kazoo.name = "KAZOO".to_string();
    kazoo.display = "Kazoo".to_string();
    kazoo.moves = vec![Game::Boxing];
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
    let i = row_index(&s, "Flute, Tuba, French Horn, Oboe and Piano");
    s.dispatch(Action::StartRequest(i));
    let d = &s.vm.draft;
    assert_eq!(d.game, Game::StageDive);
    assert_eq!(d.fighters, pair_of("FLUTE", "TUBA"));
    assert_eq!(d.dive.kind, Kind::FreeForAll);
    assert_eq!(d.dive.players, 5);
    assert_eq!(d.dive.places, vec![locked("HORN"), locked("OBOE"), locked("PIANO")]);
    assert_eq!(d.dive.start, Start::Ring, "a Free For All starts from its own start");
    assert_eq!(
        d.request.fight.as_deref(),
        Some("Flute, Tuba, French Horn, Oboe and Piano")
    );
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
        "Flute, Tuba, French Horn, Oboe, Piano, Organ and Harp",
        "Flute and Kazoo vs French Horn and Tuba",
    ] {
        let i = row_index(&s, fight);
        assert!(matches!(s.vm.requests.rows[i].pair, Pair::Fighters(_)), "{fight}");
        s.dispatch(Action::StartRequest(i));
        assert_eq!(s.vm.draft, before, "{fight}");
    }
    let refusal = |fight: &str| {
        let row = &s.vm.requests.rows[row_index(&s, fight)];
        crate::model::requests::dive_refusal(row, s.vm.roster.as_ref())
    };
    assert_eq!(
        refusal("Flute, Tuba, French Horn, Oboe, Piano, Organ and Harp").as_deref(),
        Some("A Stage Dive holds 6 fighters at most, and this request names 7.")
    );
    assert_eq!(
        refusal("Flute and Kazoo vs French Horn and Tuba").as_deref(),
        Some("Kazoo is Boxing only for now.")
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
    let plan = crate::model::autopilot::plan_rows(
        &s.vm.requests.rows,
        &s.vm.history,
        |_| Game::Boxing,
        |r, game| s.vm.health_in(r, game),
    );
    let fights: Vec<&str> = plan.iter().map(|r| r.fight.as_str()).collect();
    assert_eq!(fights, ["Flute vs Tuba"]);
}

#[test]
fn a_plain_pair_request_starts_as_today_in_every_game() {
    for game in [Game::Boxing, Game::BarFight, Game::StageDive] {
        let mut s = listing();
        s.dispatch(Action::SetGame(game));
        let i = row_index(&s, "Flute vs Tuba");
        let mut want = s.request_draft(&pair_of("FLUTE", "TUBA"), game);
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
        let said = crate::state::post::next_request(&s.vm);
        assert_eq!(
            said,
            Some(row_index(&s, "Flute vs Tuba")),
            "To post says so too: {game:?}"
        );
        s.dispatch(Action::NextRequest);
        assert_eq!(s.vm.draft.game, game);
        assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs Tuba"), "{game:?}");
    }
    let mut s = listing();
    s.dispatch(Action::SetGame(Game::StageDive));
    let said = crate::state::post::next_request(&s.vm);
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.requests.selected, said);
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

/// The checks the effects ask for: each pair with its draft.
fn checks_sent(fx: &[Effect]) -> Vec<([String; 2], Draft)> {
    sent(fx)
        .into_iter()
        .filter_map(|c| match c {
            Command::CheckHealth { pair, draft } => Some((pair, draft)),
            _ => None,
        })
        .collect()
}

/// Task 21b: a Stage Dive request's health is Stage Dive's fairness of its own match, not its leads' boxing check.
/// The lane checks the team request as mixed pairs with its partners, the many request as a Free For All; the
/// engine's answer is kept by the pair and the match, so the leads' own pair stays unchecked, and Can't make (not
/// fair as Stage Dive) keeps Next request away from it. A pair's own request is checked as boxing, whatever the desk.
#[test]
fn a_stage_dive_requests_health_is_its_own_matchs() {
    let mut s = ready();
    s.set_health_version("1.25.0");
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(LIST.to_string())));
    let mut fx = s.take_later();
    fx.extend(s.apply(Event::Roster(with_kazoo())));
    fx.extend(s.dispatch(Action::SetGame(Game::StageDive)));
    s.poll_upkeep();
    fx.extend(s.take_later());
    let row = |s: &AppState, fight: &str| s.vm.requests.rows[row_index(s, fight)].clone();
    let team = "Flute and Tuba vs French Horn and Clarinet";

    // the team request first, as mixed pairs of its leads with its partners locked
    let [(pair, draft)] = &checks_sent(&fx)[..] else {
        panic!("one check: {:?}", checks_sent(&fx));
    };
    assert_eq!(pair, &pair_of("FLUTE", "HORN"));
    assert_eq!((draft.game, draft.dive.kind), (Game::StageDive, Kind::Pairs));
    assert_eq!(draft.dive.places, vec![locked("TUBA"), locked("CLARINET")]);
    assert_eq!(s.vm.health_of(&row(&s, team)), Health::Checking);
    assert_eq!(s.vm.health_of(&row(&s, "Flute vs Tuba")), Health::Unchecked);

    // not fair as Stage Dive: Can't make, kept by the pair and the match
    let why = "Not fair as Stage Dive: the mixed pairs aren't fair.".to_string();
    let fx = s.apply(Event::HealthFailed {
        pair: pair_of("FLUTE", "HORN"),
        text: why.clone(),
    });
    assert_eq!(s.vm.health_of(&row(&s, team)), Health::CantMake { reason: why });
    assert_eq!(
        s.vm.health.book.get(&pair_of("FLUTE", "HORN"), "1.25.0"),
        None,
        "the leads' own pair"
    );

    // the many request next, as a Free For All of five: fair, each from the least to the most
    let [(pair, draft)] = &checks_sent(&fx)[..] else {
        panic!("one check: {:?}", checks_sent(&fx));
    };
    assert_eq!(pair, &pair_of("FLUTE", "TUBA"));
    assert_eq!((draft.dive.kind, draft.dive.players), (Kind::FreeForAll, 5));
    let many = "Flute, Tuba, French Horn, Oboe and Piano";
    let fx = s.apply(Event::DiveHealth {
        pair: pair_of("FLUTE", "TUBA"),
        shares: vec![0.18, 0.2, 0.22, 0.2, 0.2],
    });
    assert_eq!(
        s.vm.health_of(&row(&s, many)),
        Health::FairAll {
            least: 0.18,
            most: 0.22
        }
    );
    assert_eq!(
        crate::model::health::line(&s.vm.health_of(&row(&s, many)), ["Flute", "Tuba"]),
        "Fair · each 18% to 22%"
    );
    assert_eq!(
        s.vm.health_of(&row(&s, "Flute vs Tuba")),
        Health::Unchecked,
        "another match of the pair"
    );

    // the rest in the list's order: the seven, then the pair's own, as boxing on this desk. The kazoo's team is not
    // checked in any game: it can't be made, as its health says
    let kazoo = row(&s, "Flute and Kazoo vs French Horn and Tuba");
    for game in [Game::Boxing, Game::BarFight, Game::StageDive] {
        let reason = "Kazoo is Boxing only for now.".to_string();
        assert_eq!(s.vm.health_in(&kazoo, game), Health::CantMake { reason }, "{game:?}");
    }
    let mut fx = fx;
    let mut last = None;
    for _ in 0..2 {
        let [(pair, draft)] = &checks_sent(&fx)[..] else {
            panic!("one check: {:?}", checks_sent(&fx));
        };
        last = Some((pair.clone(), draft.clone()));
        fx = s.apply(Event::HealthFailed {
            pair: pair.clone(),
            text: "words".to_string(),
        });
    }
    let (pair, draft) = last.unwrap();
    assert_eq!((pair, draft.game), (pair_of("FLUTE", "TUBA"), Game::Boxing));
    assert!(checks_sent(&fx).is_empty(), "every check made");
    assert_eq!((s.vm.health.done, s.vm.health.total), (4, 4));

    // Next request passes over the team that can't be made and takes the fair many request
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some(many));
}

/// A pair's request started on a Stage Dive desk is balanced as the Stage Dive it is: its check was boxing's
/// (`checked_game`), so neither the handicap that check found nor its figures are taken.
#[test]
fn a_pairs_request_is_not_started_from_its_boxing_check() {
    let (mut s, _) = checking_with(crate::seam::sample::roster());
    answer_all(&mut s, horn_trombone(), |pair| health_answer(pair, 0.5, 0.06));
    s.dispatch(Action::SetGame(Game::StageDive));
    let mut fx = s.dispatch(Action::StartRequest(row_index(&s, "French Horn vs Trombone")));
    fx.extend(described(&mut s));
    assert_eq!(s.vm.draft.fighters, horn_trombone());
    assert_eq!(s.vm.draft.handicap, [1.0, 1.0], "a Stage Dive has no handicap");
    assert_eq!(s.vm.balance.stats, None);
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (1, 0),
        "{fx:?}"
    );
}

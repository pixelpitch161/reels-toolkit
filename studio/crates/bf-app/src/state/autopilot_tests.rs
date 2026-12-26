//! State tests of the autopilot's run (UR3, Task 5 of the autopilot plan): they drive `dispatch`, `apply` and
//! `autopilot_pick` only, on the sample roster (with three themes) and the sample request list (sample handles), at
//! a fixed time.

use std::collections::BTreeSet;

use bf_core::fightfile::{VENUE_MOODS, VENUES};
use chrono::{NaiveDate, TimeZone as _};

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::autopilot::{
    AutopilotBook, MakeAs, PairShow, Phase, Rule, Run, SelfStart, Stage, Trust, When, card_key,
};
use crate::model::balance::BalanceStats;
use crate::model::health::{Health, HealthBook, HealthRow};
use crate::model::history::{FightDetails, RequestLink, VideoFacts};
use crate::model::queue::{Hold, JobSpec, JobUpdate, StepKey, StepState};
use crate::model::roster::ThemeEntry;
use crate::seam::sample;
use crate::state::autopilot::{AutopilotAction as A, Cell, CellKind, OUTDATED, STOPPED};
use crate::state::timing::Idle;

const VERSION: &str = "1.25.0";

/// The local time of day `d` of December 2026 at `h`:`m`, in seconds since 1970 UTC.
fn at(d: u32, h: u32, m: u32) -> u64 {
    let t = NaiveDate::from_ymd_opt(2026, 12, d)
        .unwrap()
        .and_hms_opt(h, m, 0)
        .unwrap();
    chrono::Local.from_local_datetime(&t).earliest().unwrap().timestamp() as u64
}

/// Monday 14 December 2026, noon.
fn now() -> u64 {
    at(14, 12, 0)
}

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 14).unwrap()
}

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

fn w(t: &str) -> String {
    t.to_string()
}

/// The sample roster with three themes, each with a tempo range: Big top (90 to 130 bpm), Dark waltz (80 to 100)
/// and Swing (120 to 160). With no traits, the three are recommended in this order.
fn roster() -> crate::model::roster::Roster {
    let mut r = sample::roster();
    let theme = |name: &str, tempo: (f64, f64)| ThemeEntry {
        name: w(name),
        display: w(name),
        tempo,
        ..r.themes[0].clone()
    };
    r.themes = vec![
        theme("big_top", (90.0, 130.0)),
        theme("dark_waltz", (80.0, 100.0)),
        theme("swing", (120.0, 160.0)),
    ];
    r
}

/// The sample list's pairs that are in the app.
const PAIRS: [(&str, &str); 8] = [
    ("HORN", "TROMBONE"),
    ("FLUTE", "HORN"),
    ("ALTO SAX", "HORN"),
    ("EUPHONIUM", "HORN"),
    ("FLUTE", "TUBA"),
    ("ALTO SAX", "CLARINET"),
    ("BARI SAX", "SOUSAPHONE"),
    ("BARI SAX", "TRUMPET"),
];

/// This version's health check of every listed pair but `skip`, as the sample engine finds them: Horn vs Trombone
/// can't be made, Flute vs Horn, Bari Sax vs Sousaphone and Bari Sax vs Trumpet are uneven, the rest fair. `fed` is
/// what fed the checked fights ("34 bars"; "" for none like the run's).
fn health_book(skip: Option<[&str; 2]>, fed: &str) -> HealthBook {
    let mut book = HealthBook::default();
    for (l, r) in PAIRS {
        if skip == Some([l, r]) {
            continue;
        }
        let pair = pair_of(l, r);
        book.put(HealthRow {
            stats: sample::health(&pair),
            pair,
            game: Default::default(),
            version: w(VERSION),
            handicap: [1.0, 0.8],
            failed: None,
            checked: now(),
            fed: w(fed),
            dive: None,
            shares: Vec::new(),
        });
    }
    book
}

/// The history: Flute vs Tuba made on 7 November in the Neon Grid with Swing and ticked uploaded (so the request,
/// asked again on 8 November, is open and the pair is a rematch), and five Piano vs Organ videos of the last five
/// days in five other arenas, all with Big top.
fn history() -> crate::model::history::History {
    let mut h = crate::model::history::History::default();
    let details = |theme: &str| FightDetails {
        game: bf_core::fightfile::Game::Boxing,
        tempo_bpm: 120.0,
        theme: w(theme),
        handicap: vec![1.0, 1.0],
        dive: None,
    };
    let flute_tuba = h.record_with(
        pair_of("FLUTE", "TUBA"),
        77,
        Some(details("swing")),
        None,
        at(7, 12, 0) - 30 * 86_400,
    );
    h.set_video(
        flute_tuba,
        VideoFacts {
            venue: w(VENUES[4]),
            request: Some(RequestLink {
                fight: w("Flute vs Tuba"),
                handles: vec![w("@sample_tubatime")],
                people: 1,
                comment: String::new(),
            }),
            ..VideoFacts::default()
        },
    );
    h.set_uploaded(flute_tuba, true);
    for (n, venue) in [2, 3, 5, 6, 7].into_iter().enumerate() {
        let id = h.record_with(
            pair_of("PIANO", "ORGAN"),
            n as u64 + 1,
            Some(details("big_top")),
            None,
            at(9 + n as u32, 12, 0),
        );
        h.set_video(
            id,
            VideoFacts {
                venue: w(VENUES[venue]),
                ..VideoFacts::default()
            },
        );
    }
    h
}

/// An app planning a run at noon on 14 December: the roster, the history, every pair checked (but `skip`), the
/// request list, and a PC that says when it is idle.
fn planning_with(skip: Option<[&str; 2]>, fed: &str) -> AppState {
    planning_on(roster(), skip, fed)
}

/// [`planning_with`] on `roster`.
fn planning_on(roster: crate::model::roster::Roster, skip: Option<[&str; 2]>, fed: &str) -> AppState {
    let mut s = ready_with(roster);
    s.set_health_version(VERSION);
    test_clock(&mut s, now());
    s.vm.history = history();
    s.set_health_book(health_book(skip, fed));
    requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    // A PC that says how long it has been idle (just used).
    s.set_idle(Idle::fixed(Some(0)));
    s.take_later();
    s
}

fn planning() -> AppState {
    planning_with(None, "")
}

/// The finds asked for among `effects`: (run, pair, draft, balance, filters).
fn finds(effects: &[Effect]) -> Vec<(u64, usize, Draft, bool, crate::model::shortlist::FilterSpec)> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::FindFights {
                run,
                pair,
                draft,
                balance,
                filters,
                ..
            } => Some((run, pair, draft, balance, filters)),
            _ => None,
        })
        .collect()
}

fn found_pairs(effects: &[Effect]) -> Vec<usize> {
    finds(effects).into_iter().map(|f| f.1).collect()
}

fn saves(effects: &[Effect]) -> Vec<AutopilotBook> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::SaveAutopilot(b) => Some(b.clone()),
            _ => None,
        })
        .collect()
}

fn enqueues(effects: &[Effect]) -> Vec<(Draft, VideoFacts, Option<Hold>)> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::Enqueue { draft, facts, hold, .. } => Some((draft, *facts.unwrap(), hold)),
            _ => None,
        })
        .collect()
}

fn pauses(effects: &[Effect]) -> Vec<bool> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::PauseFinding(on) => Some(on),
            _ => None,
        })
        .collect()
}

fn cards(effects: &[Effect]) -> Vec<(u64, Draft)> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::PlanCard { key, draft, .. } => Some((key, draft)),
            _ => None,
        })
        .collect()
}

/// The sample shortlist's fits, best first.
fn fits() -> Vec<StoryView> {
    sample::stories().into_iter().filter(|s| s.fits).collect()
}

fn found(run: u64, pair: usize, fits: Vec<StoryView>) -> Event {
    Event::Found {
        run,
        pair,
        handicap: [1.2, 0.9],
        stats: None,
        fits,
        checked: 4_096,
        captions: sample::captions(),
        dive: None,
    }
}

fn run(s: &AppState) -> &Run {
    s.vm.autopilot.book.run.as_ref().expect("a run")
}

fn stage(s: &AppState, i: usize) -> Stage {
    run(s).pairs[i].stage.clone()
}

fn act(s: &mut AppState, a: A) -> Vec<Effect> {
    s.dispatch(Action::Autopilot(a))
}

fn fight_names(s: &AppState) -> Vec<String> {
    s.vm.autopilot
        .plan
        .rows
        .iter()
        .filter(|r| s.vm.autopilot.plan.ticked.contains(&r.fight))
        .map(|r| r.fight.clone())
        .collect()
}

/// The three top Fair requests, in the list's order.
fn top_three() -> Vec<String> {
    ["Alto Sax vs French Horn", "Euphonium vs French Horn", "Flute vs Tuba"]
        .map(w)
        .to_vec()
}

#[test]
fn the_plan_ticks_the_top_three_fair_requests() {
    let mut s = planning();
    let plan = &s.vm.autopilot.plan;
    assert_eq!(plan.rows.len(), 12, "the open requests, other ideas left out");
    assert_eq!(fight_names(&s), top_three());
    let row = |f: &str| s.vm.autopilot.plan.rows.iter().find(|r| r.fight == f).unwrap().clone();
    assert!(row("Flute vs French Horn").tickable, "uneven can be ticked");
    assert!(
        row("Flute vs French Horn")
            .why
            .as_deref()
            .unwrap()
            .starts_with("Uneven")
    );
    assert!(!row("French Horn vs Trombone").tickable, "can't make");
    assert!(!row("Marimba vs Xylophone").tickable, "not in the app");
    // The owner's ticks stand when the rows are read again.
    act(
        &mut s,
        A::Tick {
            fight: w("Flute vs Tuba"),
            on: false,
        },
    );
    act(
        &mut s,
        A::Tick {
            fight: w("Flute vs French Horn"),
            on: true,
        },
    );
    act(
        &mut s,
        A::Tick {
            fight: w("French Horn vs Trombone"),
            on: true,
        },
    );
    s.vm.history.set_uploaded(2, true);
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(
        fight_names(&s),
        [
            "Flute vs French Horn",
            "Alto Sax vs French Horn",
            "Euphonium vs French Horn"
        ]
        .map(w)
    );
    // Opening Autopilot asks for each pair's title card once; an answer is kept.
    let fx = go(&mut s, View::Autopilot);
    let asked = cards(&fx);
    assert_eq!(asked.len(), 3);
    let pairs = s.vm.autopilot.plan.pairs();
    for ((key, draft), (pair, show)) in asked.iter().zip(pairs.iter().zip(&s.vm.autopilot.plan.shows)) {
        assert_eq!(*key, card_key(&pair.fighters, show));
        assert_eq!(draft.venue, show.venue);
    }
    s.apply(Event::PlanCard {
        key: asked[0].0,
        frame: Some(crate::model::take::Frame {
            w: 1,
            h: 1,
            rgb: std::sync::Arc::from(vec![0u8; 3]),
        }),
    });
    assert!(s.vm.autopilot.cards.contains_key(&asked[0].0));
    go(&mut s, View::Desk);
    assert!(cards(&go(&mut s, View::Autopilot)).is_empty(), "asked once");
}

#[test]
fn the_run_plan_fills_each_pair_from_the_house_rules() {
    let s = planning();
    let shows = &s.vm.autopilot.plan.shows;
    assert_eq!(shows.len(), 3);
    let last_five: Vec<String> = [2, 3, 5, 6, 7].map(|i| w(VENUES[i])).to_vec();
    // Alto Sax vs Horn and Euphonium vs Horn: arenas the last five videos did not use, different from each other.
    for show in &shows[..2] {
        assert!(!last_five.contains(&show.venue), "{}", show.venue);
        assert_ne!(show.venue, VENUES[0], "never Original");
        assert!(!show.rematch);
    }
    assert_ne!(shows[0].venue, shows[1].venue);
    assert_eq!(
        shows[0].venue, VENUES[1],
        "the Main Event was never used: it comes first"
    );
    assert!(VENUE_MOODS.contains(&shows[0].mood.as_str()));
    // The theme: the first recommended not used this week (Big top was), the next pair's not the first pair's.
    assert_eq!(shows[0].theme, "dark_waltz");
    assert_eq!(shows[1].theme, "swing");
    // The tempo: the bars nearest the theme's recommended tempo for the pair (energy 2: the middle of the range).
    let d = s.request_draft(&pair_of("ALTO SAX", "HORN"), Game::Boxing);
    assert_eq!(shows[0].bars, crate::model::draft::nearest_bars(&d, (24, 42), 90.0));
    assert_eq!(shows[1].bars, crate::model::draft::nearest_bars(&d, (24, 42), 140.0));
    // Flute vs Tuba is a rematch: its last arena and theme.
    assert!(shows[2].rematch);
    assert_eq!((shows[2].venue.as_str(), shows[2].theme.as_str()), (VENUES[4], "swing"));
    // The plan changes until Start, the run is fixed from then on.
    let mut s = planning();
    act(&mut s, A::Start);
    let fixed = run(&s).pairs.iter().map(|p| p.show.clone()).collect::<Vec<PairShow>>();
    act(
        &mut s,
        A::SetCell {
            pair: 0,
            cell: Cell::Arena(w(VENUES[9])),
        },
    );
    assert_eq!(run(&s).pairs.iter().map(|p| p.show.clone()).collect::<Vec<_>>(), fixed);
}

#[test]
fn a_cell_change_is_for_this_run_unless_saved() {
    let mut s = planning();
    let before = s.vm.autopilot.plan.shows.clone();
    go(&mut s, View::Autopilot);
    let fx = act(
        &mut s,
        A::SetCell {
            pair: 1,
            cell: Cell::Arena(w(VENUES[10])),
        },
    );
    let shows = &s.vm.autopilot.plan.shows;
    assert_eq!(shows[1].venue, VENUES[10]);
    assert_eq!((&shows[0], &shows[2]), (&before[0], &before[2]), "only that pair");
    assert_eq!(s.vm.autopilot.book.rules.arena, Rule::Auto);
    assert!(saves(&fx).is_empty());
    assert!(s.vm.autopilot.plan.edited.contains(&CellKind::Arena));
    // Its new card is asked for, and only its.
    let asked = cards(&fx);
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].0,
        card_key(&s.vm.autopilot.plan.pairs()[1].fighters, &shows[1])
    );
    // A theme the pair may not be set in, or an unknown arena, changes nothing.
    act(
        &mut s,
        A::SetCell {
            pair: 0,
            cell: Cell::Theme(w("polka")),
        },
    );
    act(
        &mut s,
        A::SetCell {
            pair: 0,
            cell: Cell::Arena(w("moon")),
        },
    );
    assert_eq!(s.vm.autopilot.plan.shows[0], before[0]);
    // Saved: the arena is a house rule, kept, and every pair but the rematch takes it.
    let fx = act(&mut s, A::SaveCell(CellKind::Arena));
    assert_eq!(s.vm.autopilot.book.rules.arena, Rule::Fixed(w(VENUES[10])));
    assert_eq!(saves(&fx).last().unwrap().rules.arena, Rule::Fixed(w(VENUES[10])));
    let shows = &s.vm.autopilot.plan.shows;
    assert_eq!(
        (shows[0].venue.as_str(), shows[1].venue.as_str()),
        (VENUES[10], VENUES[10])
    );
    assert_eq!(shows[2].venue, VENUES[4]);
}

#[test]
fn start_finds_one_pair_at_a_time() {
    let mut s = planning();
    let fx = act(&mut s, A::Start);
    let r = run(&s);
    assert_eq!(
        (r.id, r.trust, r.when, r.pairs.len()),
        (1, Trust::FindIPick, When::TONIGHT, 3)
    );
    assert_eq!(s.vm.autopilot.book.next_run, 2);
    // Tonight at 2:00 AM is tomorrow's 2:00 AM.
    assert_eq!(r.hold_at, Some(at(15, 2, 0)));
    let f = finds(&fx);
    assert_eq!(f.len(), 1, "one pair at a time");
    let (id, pair, draft, balance, filters) = f[0].clone();
    assert_eq!((id, pair, balance), (1, 0, true));
    assert_eq!(filters, crate::model::shortlist::FilterSpec::default());
    assert_eq!(Some(draft), r.pairs[0].draft.clone());
    assert!(matches!(stage(&s, 0), Stage::Balancing { .. }));
    assert_eq!(saves(&fx).last(), Some(&s.vm.autopilot.book));
    assert!(s.finding());
    // Progress moves the stage, and is not saved.
    let fx = s.apply(Event::FindProgress {
        run: 1,
        pair: 0,
        step: crate::seam::FindStep::Search,
        done: 12,
        total: 2_048,
    });
    assert_eq!(
        stage(&s, 0),
        Stage::Searching {
            fits: 12,
            checked: 2_048
        }
    );
    assert!(saves(&fx).is_empty());
    // An answer for another run changes nothing.
    let fx = s.apply(found(7, 0, fits()));
    assert!(finds(&fx).is_empty());
    // Its answer: the handicap and captions go into the pair's fight, and the next pair is found.
    let fx = s.apply(found(1, 0, fits()));
    assert_eq!(found_pairs(&fx), [1]);
    let p = &run(&s).pairs[0];
    assert_eq!(p.handicap, Some([1.2, 0.9]));
    let d = p.draft.as_ref().unwrap();
    assert_eq!((d.handicap, &d.captions), ([1.2, 0.9], &sample::captions()));
    assert_eq!(saves(&fx).last(), Some(&s.vm.autopilot.book));
    // Start again while it runs does nothing.
    assert!(finds(&act(&mut s, A::Start)).is_empty());
    assert_eq!(run(&s).id, 1);
}

#[test]
fn the_finding_sliders_set_each_finds_threads_and_seeds() {
    let mut s = planning();
    s.vm.settings.workers = 9;
    s.vm.cores = 12;
    let threads_seeds = |fx: &[Effect]| {
        sent(fx).into_iter().find_map(|c| match c {
            Command::FindFights { threads, seeds, .. } => Some((threads, seeds)),
            _ => None,
        })
    };
    // by default: half the worker threads and 8,192 seeds, as before the sliders
    let mut probe = planning();
    probe.vm.settings.workers = 9;
    probe.vm.cores = 12;
    assert_eq!(threads_seeds(&act(&mut probe, A::Start)), Some((4, 8_192)));
    // set: kept in the book, saved, and sent with the find
    let limits = crate::model::autopilot::FindLimits {
        threads: 10,
        seeds: 16_384,
    };
    let fx = act(&mut s, A::SetFindLimits(limits));
    assert_eq!(s.vm.autopilot.book.find, limits);
    assert_eq!(saves(&fx).last().map(|b| b.find), Some(limits));
    assert!(
        saves(&act(&mut s, A::SetFindLimits(limits))).is_empty(),
        "no change, no save"
    );
    assert_eq!(threads_seeds(&act(&mut s, A::Start)), Some((10, 16_384)));
}

#[test]
fn a_checked_pair_starts_without_a_balance() {
    // The health check was fed as the run's first pair is (its bars): its numbers stand, no balance.
    let probe = planning();
    let bars = probe.vm.autopilot.plan.shows[0].bars;
    let mut s = planning_with(None, &format!("{bars} bars"));
    let fx = act(&mut s, A::Start);
    let f = finds(&fx);
    assert!(!f[0].3, "no balance");
    assert_eq!(f[0].2.handicap, [1.0, 0.8], "the handicap the check found");
    assert!(matches!(stage(&s, 0), Stage::Searching { .. }));
    // Fed another way, it starts from the check's handicap and balances.
    let mut s = planning();
    let f = finds(&act(&mut s, A::Start));
    assert!(f[0].3);
    assert_eq!(f[0].2.handicap, [1.0, 0.8]);
}

#[test]
fn a_stage_dive_desk_finds_its_pairs_as_boxing() {
    // Design 8.6 (WS1), ruling 73: the autopilot never moves a pair to Stage Dive by itself.
    let mut s = planning();
    s.dispatch(Action::SetGame(Game::StageDive));
    s.vm.draft.dive.kind = crate::model::draft::Kind::FreeForAll;
    s.vm.draft.dive.players = 5;
    let f = finds(&act(&mut s, A::Start));
    assert_eq!(f.len(), 1);
    let draft = &f[0].2;
    assert_eq!(draft.game, Game::Boxing);
    assert_eq!(
        draft.dive,
        crate::model::draft::DiveDraft::default(),
        "the desk's match is not carried"
    );
    assert_eq!(Some(draft.clone()), run(&s).pairs[0].draft.clone());
}

#[test]
fn desk_work_pauses_finding() {
    let mut s = planning();
    act(&mut s, A::Start);
    // A desk balance.
    let fx = s.dispatch(Action::AutoBalance);
    assert!(s.vm.balance.running.is_some());
    assert_eq!(pauses(&fx), [true]);
    assert!(
        pauses(&s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok))).is_empty(),
        "once"
    );
    // A pair found meanwhile: the next one is held too.
    let fx = s.apply(found(1, 0, fits()));
    assert_eq!(found_pairs(&fx), [1]);
    assert_eq!(pauses(&fx), [true]);
    let fx = s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: s.vm.draft.handicap,
        stats: sample::stats(),
    });
    assert_eq!(pauses(&fx), [false]);
    // A measurement.
    let fx = s.dispatch(handicap(0, 1.3, true));
    assert_eq!(pauses(&fx), [true]);
    let fx = s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: sample::stats(),
    });
    assert_eq!(pauses(&fx), [false]);
    // A desk search: the fighters described and their numbers in, the desk searches.
    let mut fx = described(&mut s);
    fx.extend(s.apply(if s.vm.balance.running.is_some() {
        Event::Balanced {
            r#gen: s.generation(),
            handicap: s.vm.draft.handicap,
            stats: sample::stats(),
        }
    } else {
        Event::Measured {
            r#gen: s.generation(),
            stats: sample::stats(),
        }
    }));
    assert_eq!(s.vm.shortlist.state, SearchState::Searching);
    assert!(s.finding());
    assert_eq!(pauses(&fx), [true]);
    assert_eq!(pauses(&s.dispatch(Action::StopSearch)), [false]);
    // Desk work while nothing is found sends nothing.
    let mut s = planning();
    assert!(pauses(&s.dispatch(Action::AutoBalance)).is_empty());
}

#[test]
fn the_health_check_waits_while_the_run_finds() {
    // Flute vs Tuba is not checked yet: its check runs as the list arrives.
    let mut s = planning_with(Some(["FLUTE", "TUBA"]), "");
    assert_eq!(s.vm.health.running, Some(pair_of("FLUTE", "TUBA")));
    let fx = act(&mut s, A::Start);
    assert_eq!(count(&fx, is_stop_health), 1, "Start stops the check");
    let fx = s.apply(Event::HealthStopped {
        pair: pair_of("FLUTE", "TUBA"),
    });
    assert!(health_checks(&fx).is_empty(), "not while the run finds");
    let fx = s.apply(found(1, 0, fits()));
    assert!(health_checks(&fx).is_empty());
    s.apply(found(1, 1, fits()));
    // The last pair found, all on the wall: the check goes on.
    let fx = s.apply(found(1, 2, fits()));
    assert!(!s.finding());
    assert_eq!(health_checks(&fx), [pair_of("FLUTE", "TUBA")]);
}

#[test]
fn find_i_pick_puts_the_pair_on_the_wall() {
    let mut s = planning();
    act(&mut s, A::Start);
    let fx = s.apply(found(1, 0, fits()));
    assert_eq!(stage(&s, 0), Stage::OnWall);
    assert_eq!(run(&s).pairs[0].order, crate::model::story::different_order(&fits()));
    assert_eq!(run(&s).pairs[0].shown, 0);
    assert!(enqueues(&fx).is_empty(), "nothing is picked for the owner");
    assert_eq!(run(&s).waiting(), 1);
}

#[test]
fn render_the_best_queues_the_first_fight() {
    let mut s = planning();
    act(&mut s, A::SetTrust(Trust::RenderBest));
    act(&mut s, A::Start);
    let fx = s.apply(found(1, 0, fits()));
    let q = enqueues(&fx);
    assert_eq!(q.len(), 1);
    let (draft, facts, hold) = q[0].clone();
    let best = fits()[0].clone();
    assert_eq!(draft.seed, Some(best.seed));
    assert_eq!(stage(&s, 0), Stage::Picked { seed: best.seed });
    let show = &run(&s).pairs[0].show;
    assert_eq!(
        (&draft.venue, &draft.theme, draft.bars),
        (&show.venue, &show.theme, show.bars)
    );
    assert_eq!(draft.show, Some(crate::model::draft::ShowChoices::of(&s.vm.settings)));
    assert_eq!(draft.request.fight.as_deref(), Some("Alto Sax vs French Horn"));
    assert_eq!(draft.request.by, "@sample_altoace, @sample_reedy, @sample_section4");
    assert_eq!(
        (facts.run, facts.request.as_ref().map(|r| r.fight.as_str())),
        (Some(1), Some("Alto Sax vs French Horn"))
    );
    assert_eq!(
        (facts.winner_hp, facts.t_ko, facts.lead_changes),
        (Some(best.winner_hp), best.t_ko, Some(best.lead_changes))
    );
    assert_eq!(hold, Some(Hold::At(at(15, 2, 0))));
    assert_eq!(found_pairs(&fx), [1], "the run goes on");
    assert_eq!(facts.post_day, None);
    // Now holds nothing; When the PC is idle holds until the PC is idle.
    for (when, hold) in [(When::Now, None), (When::Idle, Some(Hold::Idle))] {
        let mut s = planning();
        act(&mut s, A::SetTrust(Trust::RenderBest));
        act(&mut s, A::SetWhen(when));
        act(&mut s, A::Start);
        assert_eq!(enqueues(&s.apply(found(1, 0, fits())))[0].2, hold);
    }
    // A PC that cannot say when it is idle cannot choose it.
    let mut s = planning();
    s.set_idle(Idle::fixed(None));
    act(&mut s, A::SetWhen(When::Idle));
    assert_eq!(s.vm.autopilot.plan.when, When::TONIGHT);
}

#[test]
fn ready_to_post_gives_each_video_a_posting_day() {
    let mut s = planning();
    // A video in To post already holds the 16th.
    let id = s.vm.history.newest_first()[0].id;
    let mut facts = s.vm.history.fight(id).unwrap().video.clone().unwrap();
    facts.post_day = Some(day(16));
    s.vm.history.set_video(id, facts);
    act(&mut s, A::SetTrust(Trust::ReadyToPost));
    act(&mut s, A::Start);
    let mut days = Vec::new();
    for pair in 0..3 {
        let fx = s.apply(found(1, pair, fits()));
        days.push(enqueues(&fx)[0].1.post_day);
    }
    assert_eq!(days, [Some(today()), Some(day(15)), Some(day(17))]);
    let kept: Vec<_> = run(&s).pairs.iter().map(|p| p.post_day).collect();
    assert_eq!(kept, days);
    assert!(
        run(&s).pairs.iter().all(|p| p.stage != Stage::OnWall),
        "nothing waits on the wall"
    );
}

/// One video a day: a day whose video is uploaded already has its video, so the next one is for the day after.
#[test]
fn an_uploaded_videos_day_is_not_given_again() {
    let mut s = planning();
    let id = s.vm.history.newest_first()[0].id;
    let mut facts = s.vm.history.fight(id).unwrap().video.clone().unwrap();
    facts.post_day = Some(today());
    s.vm.history.set_video(id, facts);
    s.vm.history.set_uploaded(id, true);
    act(&mut s, A::SetTrust(Trust::ReadyToPost));
    act(&mut s, A::Start);
    let fx = s.apply(found(1, 0, fits()));
    assert_eq!(enqueues(&fx)[0].1.post_day, Some(day(15)));
}

#[test]
fn rendering_the_same_fight_again_keeps_its_posting_day() {
    let mut s = planning();
    // The newest video was made by run 9 for posting on the 16th.
    let row = s.vm.history.newest_first()[0].clone();
    let mut facts = row.video.clone().unwrap();
    facts.post_day = Some(day(16));
    facts.run = Some(9);
    s.vm.history.set_video(row.id, facts);
    // The desk renders the same fight again: its facts name no posting day and no run.
    let seed = row.seed.unwrap();
    s.apply(Event::Enqueued {
        spec: JobSpec {
            title: w("Piano vs Organ"),
            colors: [[1, 2, 3], [4, 5, 6]],
            theme: w("Big top"),
            seed,
            fight_toml: format!("seed = {seed}\n"),
            out_root: s.vm.settings.output_folder.clone(),
            fighters: Some(row.fighters.clone()),
            facts: Some(VideoFacts {
                venue: w(VENUES[2]),
                ..VideoFacts::default()
            }),
            show: None,
            hold: None,
        },
    });
    let job = s.vm.queue.jobs.last().unwrap().id;
    render_done(&mut s, job);
    let video = s.vm.history.fight(row.id).unwrap().video.clone().unwrap();
    assert_eq!(
        (video.post_day, video.run, video.venue.as_str()),
        (Some(day(16)), Some(9), VENUES[2]),
        "the day and the run stay; the rest follows the new video"
    );
    // The next Ready to post run still skips the 16th.
    act(&mut s, A::SetTrust(Trust::ReadyToPost));
    act(&mut s, A::Start);
    let mut days = Vec::new();
    for pair in 0..3 {
        let fx = s.apply(found(1, pair, fits()));
        days.push(enqueues(&fx)[0].1.post_day);
    }
    assert_eq!(days, [Some(today()), Some(day(15)), Some(day(17))]);
}

/// A run of three pairs started with Find fights, I pick and its first pair found.
fn on_the_wall() -> AppState {
    let mut s = planning();
    act(&mut s, A::Start);
    s.apply(found(1, 0, fits()));
    s
}

#[test]
fn a_pick_joins_the_queue_with_the_plan_and_the_request() {
    let mut s = on_the_wall();
    let story = fits()[2].clone();
    let mut fx = Vec::new();
    s.autopilot_pick(0, story.clone(), &mut fx);
    let q = enqueues(&fx);
    assert_eq!(q.len(), 1);
    let (draft, facts, hold) = q[0].clone();
    let kept = run(&s).pairs[0].draft.clone().unwrap();
    assert_eq!(
        draft,
        Draft {
            seed: Some(story.seed),
            ..kept
        }
    );
    assert_eq!(draft.request.comment, "Alto sax vs french horn, sax wins");
    assert_eq!(draft.request.pick, Some(0));
    assert_eq!(draft.request.count, Some(3));
    let link = facts.request.unwrap();
    assert_eq!(
        (link.fight.as_str(), link.people, link.handles.len()),
        ("Alto Sax vs French Horn", 3, 3)
    );
    assert_eq!(facts.venue, run(&s).pairs[0].show.venue);
    assert_eq!(hold, Some(Hold::At(at(15, 2, 0))));
    assert_eq!(stage(&s, 0), Stage::Picked { seed: story.seed });
    assert!(!saves(&fx).is_empty());
    // Picked again (the wall set Picked itself first): queued once only.
    let mut fx = Vec::new();
    s.autopilot_pick(0, story.clone(), &mut fx);
    assert!(enqueues(&fx).is_empty());
    // A pair still waiting to be found, or one not in the run, is left alone.
    let mut fx = Vec::new();
    s.autopilot_pick(2, story.clone(), &mut fx);
    s.autopilot_pick(9, story, &mut fx);
    assert!(enqueues(&fx).is_empty());
}

// Review Focus 1: a video held for Tonight starts only at night, even when it is picked the next morning.
#[test]
fn a_pick_made_the_next_morning_waits_for_the_next_night() {
    let mut s = on_the_wall();
    let t = test_clock(&mut s, at(15, 9, 0));
    let mut fx = Vec::new();
    s.autopilot_pick(0, fits()[0].clone(), &mut fx);
    let (draft, facts, hold) = enqueues(&fx)[0].clone();
    assert_eq!(hold, Some(Hold::At(at(15, 2, 0))));
    s.apply(Event::Enqueued {
        spec: JobSpec {
            title: w("Alto sax vs Horn"),
            colors: [[1, 2, 3], [4, 5, 6]],
            theme: w("Dark waltz"),
            seed: fits()[0].seed,
            fight_toml: format!("seed = {}\n", fits()[0].seed),
            out_root: s.vm.settings.output_folder.clone(),
            fighters: Some(draft.fighters.clone()),
            facts: Some(facts),
            show: draft.show,
            hold,
        },
    });
    let job = s.vm.queue.jobs.last().unwrap().id;
    assert!(!s.vm.queue.paused);
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(s.vm.queue.rendering(), None, "the morning after its time, it waits");
    moved(&t, at(15, 23, 59));
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::Instagram));
    assert_eq!(s.vm.queue.rendering(), None);
    moved(&t, at(16, 2, 0));
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(s.vm.queue.rendering(), Some(job), "the next night at 2:00 AM");
}

#[test]
fn the_pair_follows_its_job() {
    let mut s = on_the_wall();
    let story = fits()[0].clone();
    let mut fx = Vec::new();
    s.autopilot_pick(0, story.clone(), &mut fx);
    let (draft, facts, hold) = enqueues(&fx)[0].clone();
    // Another video of the same pair and seed from the desk is not the run's.
    s.dispatch(Action::Queue(QueueAction::Pause));
    s.apply(Event::Enqueued {
        spec: JobSpec {
            title: w("Alto sax vs Horn"),
            colors: [[1, 2, 3], [4, 5, 6]],
            theme: w("Dark waltz"),
            seed: story.seed,
            fight_toml: format!("seed = {}\n", story.seed),
            out_root: s.vm.settings.output_folder.clone(),
            fighters: Some(draft.fighters.clone()),
            facts: None,
            show: None,
            hold: None,
        },
    });
    assert_eq!(stage(&s, 0), Stage::Picked { seed: story.seed });
    s.dispatch(Action::Queue(QueueAction::Remove(1)));
    let fx = s.apply(Event::Enqueued {
        spec: JobSpec {
            title: w("Alto sax vs Horn"),
            colors: [[1, 2, 3], [4, 5, 6]],
            theme: w("Dark waltz"),
            seed: story.seed,
            fight_toml: format!("seed = {}\n", story.seed),
            out_root: s.vm.settings.output_folder.clone(),
            fighters: Some(draft.fighters.clone()),
            facts: Some(facts),
            show: draft.show,
            hold,
        },
    });
    let job = s.vm.queue.jobs.last().unwrap().id;
    assert_eq!(stage(&s, 0), Stage::Queued { job });
    assert!(!saves(&fx).is_empty());
    s.dispatch(Action::Queue(QueueAction::Resume));
    if s.vm.queue.rendering() != Some(job) {
        // the timing lane holds it until its time: start it as that time would
        s.vm.queue.start(job);
        s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    }
    assert_eq!(stage(&s, 0), Stage::Rendering { job });
    s.apply(Event::Job {
        id: job,
        update: JobUpdate::Step {
            key: StepKey::Loudness,
            state: StepState::Done,
            note: Some(w(
                "Levels: fine. The soundtrack's loudness was evened out automatically before the render (quiet \
                 stretches raised by up to 2.1 dB).",
            )),
        },
    });
    s.apply(Event::Job {
        id: job,
        update: JobUpdate::Step {
            key: StepKey::Band,
            state: StepState::Done,
            note: Some(w("Band: fine.")),
        },
    });
    let folder = PathBuf::from("Videos").join("alto_sax_vs_horn");
    s.apply(Event::Job {
        id: job,
        update: JobUpdate::Done {
            folder: folder.clone(),
            seconds: 48.0,
            winner: Some(0),
            finished_at: now(),
        },
    });
    assert_eq!(
        stage(&s, 0),
        Stage::Done {
            job,
            folder: folder.clone()
        }
    );
    assert_eq!(
        run(&s).pairs[0].fixed,
        [w(
            "The soundtrack's loudness was evened out automatically before the render (quiet stretches raised by up \
            to 2.1 dB)."
        )]
    );
    // Play opens the video with the PC's own player; Show file shows it in its folder.
    let video = folder.join("alto_sax_vs_horn.mp4");
    assert_eq!(
        sent(&act(&mut s, A::PlayVideo(0))),
        [Command::OpenFile { path: video.clone() }]
    );
    assert_eq!(
        sent(&act(&mut s, A::ShowVideo(0))),
        [Command::RevealFile { path: video }]
    );
    assert!(sent(&act(&mut s, A::PlayVideo(1))).is_empty(), "not made yet");
    // A video that fails fails its pair.
    let mut fx = Vec::new();
    s.apply(found(1, 1, fits()));
    s.autopilot_pick(1, fits()[1].clone(), &mut fx);
    let (draft, facts, hold) = enqueues(&fx)[0].clone();
    s.apply(Event::Enqueued {
        spec: JobSpec {
            title: w("Euphonium vs Horn"),
            colors: [[1, 2, 3], [4, 5, 6]],
            theme: w("Swing"),
            seed: fits()[1].seed,
            fight_toml: format!("seed = {}\n", fits()[1].seed),
            out_root: s.vm.settings.output_folder.clone(),
            fighters: Some(draft.fighters.clone()),
            facts: Some(facts),
            show: draft.show,
            hold,
        },
    });
    let job = s.vm.queue.jobs.last().unwrap().id;
    if s.vm.queue.rendering() != Some(job) {
        s.vm.queue.start(job);
    }
    s.apply(Event::Job {
        id: job,
        update: JobUpdate::Failed {
            headline: w("The video could not be saved"),
            detail: w("The output folder is full."),
            hint: crate::model::queue::FailHint::CheckFolder,
        },
    });
    assert_eq!(
        stage(&s, 1),
        Stage::Failed {
            reason: w("The video could not be saved")
        }
    );
}

/// A run's video that failed or was cancelled can be queued again (the queue's "Queue again"): the run follows it
/// again, so the summary shows the video once it is made, and no failure.
#[test]
fn a_video_queued_again_is_the_runs_again() {
    for cancelled in [false, true] {
        let mut s = planning();
        act(&mut s, A::SetWhen(When::Now));
        act(&mut s, A::Start);
        s.apply(found(1, 0, fits()));
        fail_the_rest(&mut s);
        let mut fx = Vec::new();
        s.autopilot_pick(0, fits()[0].clone(), &mut fx);
        s.apply(Event::Enqueued {
            spec: spec_of(enqueues(&fx).remove(0)),
        });
        let job = s.vm.queue.jobs.last().unwrap().id;
        assert_eq!(stage(&s, 0), Stage::Rendering { job });
        s.apply(Event::Job {
            id: job,
            update: if cancelled {
                JobUpdate::Cancelled
            } else {
                JobUpdate::Failed {
                    headline: w("The video could not be saved"),
                    detail: w("The output folder is full."),
                    hint: crate::model::queue::FailHint::CheckFolder,
                }
            },
        });
        assert!(matches!(stage(&s, 0), Stage::Failed { .. }));
        assert_eq!(run(&s).phase(), Phase::Ended);
        let fx = s.dispatch(Action::Queue(QueueAction::Requeue(job)));
        assert_eq!(
            stage(&s, 0),
            Stage::Rendering { job },
            "it renders at once, with nothing else queued"
        );
        assert_eq!(run(&s).phase(), Phase::Rendering);
        assert_eq!(saves(&fx).last(), Some(&s.vm.autopilot.book));
        render_done(&mut s, job);
        assert!(matches!(stage(&s, 0), Stage::Done { job: j, .. } if j == job));
        assert_eq!(run(&s).phase(), Phase::Ended);
    }
}

#[test]
fn a_refused_pick_fails_its_pair_and_the_run_ends() {
    let mut s = planning();
    act(&mut s, A::SetTrust(Trust::RenderBest));
    act(&mut s, A::SetWhen(When::Now));
    act(&mut s, A::Start);
    let fx = s.apply(found(1, 0, fits()));
    let (draft, _, _) = enqueues(&fx)[0].clone();
    let seed = fits()[0].seed;
    fail_the_rest(&mut s);
    assert_eq!(run(&s).phase(), Phase::Rendering);
    assert!(run(&s).keeps_awake());
    let refused = |problem: &str, run: Option<u64>| Event::EnqueueFailed {
        problem: w(problem),
        run,
        fighters: draft.fighters.clone(),
        seed: Some(seed),
    };
    // A desk video refused, or another run's, changes nothing in the run.
    for run_id in [None, Some(7)] {
        let fx = s.apply(refused("Pick a seed first.", run_id));
        assert_eq!(stage(&s, 0), Stage::Picked { seed });
        assert!(saves(&fx).is_empty());
    }
    // The run's own: its pair fails with the engine's words, the notice stays, and the run ends.
    let problem = "No music is written for Swing yet.";
    let fx = s.apply(refused(problem, Some(1)));
    assert_eq!(stage(&s, 0), Stage::Failed { reason: w(problem) });
    assert!(s.vm.notices.iter().any(|n| n.text == problem));
    assert_eq!(saves(&fx).last(), Some(&s.vm.autopilot.book));
    assert_eq!(run(&s).phase(), Phase::Ended);
    assert!(!run(&s).keeps_awake());
    let awake: Vec<bool> = fx
        .iter()
        .filter_map(|e| match e {
            Effect::KeepAwake(on) => Some(*on),
            _ => None,
        })
        .collect();
    assert_eq!(awake, [false], "the PC may sleep again");
}

/// A pair the owner switched to Bar Fight that no fight fits says why in its game's words: with its K.O.s in the
/// window and its lead changes there, its own rules (final review C, Minor 1).
#[test]
fn a_bar_fight_pair_with_no_fit_names_its_own_rules() {
    let mut s = planning();
    let fighters = s.vm.autopilot.plan.pairs()[0].fighters.clone();
    act(
        &mut s,
        A::SetGame {
            fighters,
            game: Game::BarFight,
        },
    );
    act(&mut s, A::SetTrust(Trust::RenderBest));
    act(&mut s, A::Start);
    s.apply(Event::Found {
        run: 1,
        pair: 0,
        handicap: [1.2, 0.9],
        stats: Some(BalanceStats {
            fit_rate: 0.0,
            ..sample::stats()
        }),
        fits: Vec::new(),
        checked: 4_096,
        captions: sample::captions(),
        dive: None,
    });
    assert_eq!(
        stage(&s, 0),
        Stage::NoFit {
            reason: w("No fight fits: No test fight has every ball shoot and both sides fire their LV2 and LV3.")
        }
    );
}

#[test]
fn a_pair_with_no_fit_goes_to_the_summary_and_the_run_goes_on() {
    let mut s = planning();
    act(&mut s, A::SetTrust(Trust::RenderBest));
    act(&mut s, A::Start);
    // No fight fits.
    let fx = s.apply(Event::Found {
        run: 1,
        pair: 0,
        handicap: [1.2, 0.9],
        stats: Some(BalanceStats {
            fit_rate: 0.0,
            lead_changes_mean: 1.0,
            ..sample::stats()
        }),
        fits: Vec::new(),
        checked: 4_096,
        captions: sample::captions(),
        dive: None,
    });
    assert_eq!(
        stage(&s, 0),
        Stage::NoFit {
            reason: w("No fight fits: Test fights average 1.0 lead changes; the story needs 2.")
        }
    );
    assert_eq!(found_pairs(&fx), [1]);
    // Without the balance's figures, the seeds checked.
    let fx = s.apply(found(1, 1, Vec::new()));
    match stage(&s, 1) {
        Stage::NoFit { reason } => assert!(
            reason.starts_with("No fight fits: none of 4,096 fights checked"),
            "{reason}"
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(found_pairs(&fx), [2]);
    // A find that fails.
    let fx = s.apply(Event::FindFailed {
        run: 1,
        pair: 2,
        text: w("Each fighter's handicap must be a number above 0."),
    });
    assert_eq!(
        stage(&s, 2),
        Stage::Failed {
            reason: w("Each fighter's handicap must be a number above 0.")
        }
    );
    assert!(finds(&fx).is_empty());
    assert_eq!(run(&s).phase(), Phase::Ended);
    assert_eq!(run(&s).waiting(), 0, "with Render the best nothing waits on the wall");
    // A fighter the roster lost: the pair fails with why and the next is found.
    let mut s = planning();
    act(&mut s, A::Start);
    let mut book = s.vm.autopilot.book.clone();
    let r = book.run.as_mut().unwrap();
    r.pairs[0].stage = Stage::Waiting;
    r.pairs[0].fighters[1] = w("XYLOPHONE");
    let mut s2 = ready_with(roster());
    test_clock(&mut s2, now());
    s2.set_autopilot_book(book);
    let fx = s2.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(
        stage(&s2, 0),
        Stage::Failed {
            reason: w("Xylophone is no longer a fighter in the app.")
        }
    );
    assert_eq!(found_pairs(&fx), [1]);
}

#[test]
fn a_pair_whose_request_left_the_list_goes_to_the_summary() {
    let mut s = planning();
    act(&mut s, A::SetTrust(Trust::RenderBest));
    act(&mut s, A::Start);
    // Pair 1's request (Euphonium vs French Horn) leaves the list while pair 0 is found.
    let gone = run(&s).pairs[1].request.clone().unwrap().fight;
    s.vm.requests.rows.retain(|r| r.fight != gone);
    let fx = s.apply(found(1, 0, fits()));
    assert_eq!(
        stage(&s, 1),
        Stage::Failed {
            reason: w("Its request left the request list.")
        }
    );
    assert_eq!(found_pairs(&fx), [2], "the run goes on with the next pair");
    assert_eq!(saves(&fx).last(), Some(&s.vm.autopilot.book));
    s.apply(found(1, 2, fits()));
    assert_eq!(run(&s).waiting(), 0, "nothing waits on the wall");
    assert_eq!(run(&s).phase(), Phase::Rendering);
}

#[test]
fn make_it_anyway_finds_again_with_one_lead_change() {
    let mut s = planning();
    act(&mut s, A::Start);
    s.apply(found(1, 0, Vec::new()));
    s.apply(found(1, 1, fits()));
    s.apply(found(1, 2, fits()));
    assert!(matches!(stage(&s, 0), Stage::NoFit { .. }));
    // Anyway on a pair on the wall does nothing.
    assert!(finds(&act(&mut s, A::Anyway(1))).is_empty());
    let fx = act(&mut s, A::Anyway(0));
    let f = finds(&fx);
    assert_eq!(f.len(), 1);
    let (_, pair, draft, balance, filters) = f[0].clone();
    assert_eq!((pair, balance, filters.min_lead_changes), (0, false, 1));
    assert_eq!(draft.handicap, [1.2, 0.9], "the handicap found");
    assert!(run(&s).pairs[0].one_lead_change);
    assert!(!saves(&fx).is_empty());
    s.apply(found(1, 0, fits()));
    assert_eq!(stage(&s, 0), Stage::OnWall);
}

#[test]
fn stop_ends_the_finding() {
    let mut s = planning();
    act(&mut s, A::Start);
    s.apply(found(1, 0, fits()));
    let fx = act(&mut s, A::Stop);
    assert!(sent(&fx).contains(&Command::StopFinding));
    assert_eq!(stage(&s, 0), Stage::OnWall);
    for i in 1..3 {
        assert_eq!(
            stage(&s, i),
            Stage::Failed {
                reason: w("Stopped before its fights were found.")
            }
        );
    }
    assert!(!saves(&fx).is_empty());
    assert!(!s.finding());
    // The stopped find's answers change nothing.
    let fx = s.apply(Event::FindStopped { run: 1, pair: 1 });
    assert!(finds(&fx).is_empty());
    assert!(matches!(stage(&s, 1), Stage::Failed { .. }));
    // The run ends once the wall's pair is picked and made; PlanNext clears an ended run only.
    act(&mut s, A::PlanNext);
    assert!(s.vm.autopilot.book.run.is_some(), "not ended yet");
    if let Some(r) = s.vm.autopilot.book.run.as_mut() {
        r.pairs[0].stage = Stage::Failed { reason: w("x") };
    }
    let fx = act(&mut s, A::PlanNext);
    assert!(s.vm.autopilot.book.run.is_none());
    assert_eq!(saves(&fx).last().unwrap().run, None);
    assert_eq!(fight_names(&s), top_three(), "the plan ticks the top three again");
}

#[test]
fn a_saved_run_comes_back_as_it_was() {
    let mut s = planning();
    act(&mut s, A::Start);
    s.apply(found(1, 0, fits()));
    let mut fx = Vec::new();
    s.autopilot_pick(0, fits()[0].clone(), &mut fx);
    let (draft, facts, _) = enqueues(&fx)[0].clone();
    // The queue is not paused: the run's video and a desk video are held until 11:00 tonight.
    let later = Some(Hold::At(at(14, 23, 0)));
    s.apply(Event::Enqueued {
        spec: spec_of((draft.clone(), facts, later)),
    });
    s.apply(Event::Enqueued {
        spec: JobSpec {
            facts: None,
            ..spec_of((Draft { seed: Some(5), ..draft }, VideoFacts::default(), later))
        },
    });
    assert_eq!(s.vm.queue.rendering(), None);
    s.apply(found(1, 1, fits()));
    s.apply(Event::FindProgress {
        run: 1,
        pair: 2,
        step: crate::seam::FindStep::Search,
        done: 3,
        total: 1_024,
    });
    // The app closes with pair 0 queued, pair 1 on the wall and pair 2 searching.
    let book = s.vm.autopilot.book.clone();
    let queue = s.vm.queue.clone();
    assert!(!queue.paused);
    assert!(matches!(stage(&s, 0), Stage::Queued { .. }));
    let (mut s, mut fx) = AppState::new(settings(), queue.clone(), Vec::new(), 8);
    test_clock(&mut s, now());
    s.set_autopilot_book(book.clone());
    assert_eq!(stage(&s, 2), Stage::Waiting);
    fx.extend(s.apply(Event::Roster(roster())));
    // Held videos stay held: none starts at once, none is queued twice.
    assert_eq!(s.vm.queue.rendering(), None);
    assert!(
        !sent(&fx).iter().any(|c| matches!(c, Command::RunJob { .. })),
        "nothing starts"
    );
    assert_eq!(s.vm.queue.jobs, queue.jobs);
    // Pair 2 finds again; nothing else is sent again.
    let f = finds(&fx);
    assert_eq!(f.len(), 1);
    assert_eq!(
        (f[0].1, &f[0].2),
        (2, book.run.as_ref().unwrap().pairs[2].draft.as_ref().unwrap())
    );
    assert!(enqueues(&fx).is_empty());
    assert_eq!(stage(&s, 0), book.run.as_ref().unwrap().pairs[0].stage);
    assert_eq!(stage(&s, 1), Stage::OnWall);
    // A pick of the queued pair (contract 1) queues nothing again.
    let mut fx = Vec::new();
    s.autopilot_pick(0, fits()[0].clone(), &mut fx);
    assert!(enqueues(&fx).is_empty());
    // An ended run's summary is still there.
    let mut ended = book.clone();
    for p in &mut ended.run.as_mut().unwrap().pairs {
        p.stage = Stage::Failed {
            reason: w("Stopped before its fights were found."),
        };
    }
    let mut s = ready_with(roster());
    s.set_autopilot_book(ended.clone());
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(s.vm.autopilot.book.run, ended.run);
}

/// The job the engine makes of an `Enqueue` the run sent.
fn spec_of((draft, facts, hold): (Draft, VideoFacts, Option<Hold>)) -> JobSpec {
    let seed = draft.seed.expect("a picked seed");
    JobSpec {
        title: w("Alto sax vs Horn"),
        colors: [[1, 2, 3], [4, 5, 6]],
        theme: w("Big top"),
        seed,
        fight_toml: format!("seed = {seed}\n"),
        out_root: settings().output_folder,
        fighters: Some(draft.fighters.clone()),
        facts: Some(facts),
        show: draft.show,
        hold,
    }
}

/// The job `job` renders and is done.
fn render_done(s: &mut AppState, job: crate::model::JobId) {
    if s.vm.queue.rendering() != Some(job) {
        s.vm.queue.start(job);
    }
    s.apply(Event::Job {
        id: job,
        update: JobUpdate::Done {
            folder: PathBuf::from("Videos").join(format!("video_{job}")),
            seconds: 48.0,
            winner: Some(0),
            finished_at: now(),
        },
    });
}

/// A run of `trust` as the app closed between the pick of pair 0 (the best fit) and the engine's answer, with pairs
/// 1 and 2 still to be found: the book, the queue (without the pick's job) and the `Enqueue` that was sent.
fn closed_after_a_pick(
    trust: Trust,
) -> (
    AutopilotBook,
    crate::model::queue::Queue,
    (Draft, VideoFacts, Option<Hold>),
) {
    let mut s = planning();
    act(&mut s, A::SetTrust(trust));
    act(&mut s, A::Start);
    let mut fx = s.apply(found(1, 0, fits()));
    if trust == Trust::FindIPick {
        s.autopilot_pick(0, fits()[0].clone(), &mut fx);
    }
    let sent = enqueues(&fx).remove(0);
    assert_eq!(stage(&s, 0), Stage::Picked { seed: fits()[0].seed });
    (s.vm.autopilot.book.clone(), s.vm.queue.clone(), sent)
}

/// The app opened again on `book` and `queue`, its roster in: what the first tick sent.
fn reopened(book: AutopilotBook, queue: crate::model::queue::Queue) -> (AppState, Vec<Effect>) {
    reopened_on(roster(), book, queue)
}

/// [`reopened`] with `roster`.
fn reopened_on(
    roster: crate::model::roster::Roster,
    book: AutopilotBook,
    queue: crate::model::queue::Queue,
) -> (AppState, Vec<Effect>) {
    let (mut s, _) = AppState::new(settings(), queue, Vec::new(), 8);
    test_clock(&mut s, now());
    s.set_autopilot_book(book);
    let fx = s.apply(Event::Roster(roster));
    (s, fx)
}

/// Pairs 1 and 2 fail their finding, one after the other.
fn fail_the_rest(s: &mut AppState) {
    for pair in 1..3 {
        s.apply(Event::FindFailed {
            run: 1,
            pair,
            text: w("Each fighter's handicap must be a number above 0."),
        });
    }
}

#[test]
fn a_pick_the_queue_never_got_is_picked_again() {
    // Find fights, I pick: the pair goes back on the wall, its fights and place kept, for the owner to pick again.
    let (mut book, queue, _) = closed_after_a_pick(Trust::FindIPick);
    book.run.as_mut().unwrap().pairs[0].shown = 1;
    let (mut s, fx) = reopened(book.clone(), queue);
    assert_eq!(stage(&s, 0), Stage::OnWall);
    let p = &run(&s).pairs[0];
    assert_eq!((&p.order, p.shown), (&book.run.as_ref().unwrap().pairs[0].order, 1));
    assert!(enqueues(&fx).is_empty());
    assert_eq!(found_pairs(&fx), [1]);
    let mut fx = Vec::new();
    s.autopilot_pick(0, fits()[1].clone(), &mut fx);
    let q = enqueues(&fx);
    assert_eq!(q.len(), 1, "picked again, it is sent");
    s.apply(Event::Enqueued {
        spec: spec_of(q[0].clone()),
    });
    let job = s.vm.queue.jobs.last().unwrap().id;
    assert_eq!(stage(&s, 0), Stage::Queued { job });
    render_done(&mut s, job);
    fail_the_rest(&mut s);
    assert_eq!(run(&s).phase(), Phase::Ended);

    // Render the best: the pair is found again (a new find), then picked and sent again.
    let (book, queue, _) = closed_after_a_pick(Trust::RenderBest);
    let (mut s, fx) = reopened(book, queue);
    assert_eq!(found_pairs(&fx), [0]);
    assert!(enqueues(&fx).is_empty());
    let fx = s.apply(found(1, 0, fits()));
    let q = enqueues(&fx);
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].0.seed, Some(fits()[0].seed));
    assert_eq!(found_pairs(&fx), [1], "the run goes on");
    s.apply(Event::Enqueued {
        spec: spec_of(q[0].clone()),
    });
    let job = s.vm.queue.jobs.last().unwrap().id;
    render_done(&mut s, job);
    fail_the_rest(&mut s);
    assert_eq!(run(&s).phase(), Phase::Ended);

    // Ready to post: the posting day it was given goes with the pick, and the pick again gives one.
    let (book, queue, sent) = closed_after_a_pick(Trust::ReadyToPost);
    assert_eq!(sent.1.post_day, Some(today()));
    let (mut s, _) = reopened(book, queue);
    assert_eq!(run(&s).pairs[0].post_day, None);
    let fx = s.apply(found(1, 0, fits()));
    assert_eq!(enqueues(&fx)[0].1.post_day, Some(today()));
    assert_eq!(run(&s).pairs[0].post_day, Some(today()));

    // A pick whose job the queue holds was sent: it follows its job and is never sent again.
    let (book, mut queue, sent) = closed_after_a_pick(Trust::RenderBest);
    let job = queue.add(spec_of(sent));
    let (mut s, fx) = reopened(book, queue);
    assert_eq!(stage(&s, 0), Stage::Queued { job });
    assert!(enqueues(&fx).is_empty());
    assert_eq!(found_pairs(&fx), [1]);
    let mut fx = Vec::new();
    s.autopilot_pick(0, fits()[0].clone(), &mut fx);
    assert!(enqueues(&fx).is_empty());
}

/// Each version of the app fights a new fight its own way (the newest ground rules, each fighter in its newest form),
/// so the seeds an older version found are other fights now. After an update a pair waiting on the wall is found
/// again, with its balance; one skipped is let go (its request is still in the list); and a video in the queue, which
/// has its own fight file, stays.
#[test]
fn after_an_update_the_fights_on_the_wall_are_found_again() {
    let mut s = planning();
    act(&mut s, A::SetTrust(Trust::FindIPick));
    act(&mut s, A::Start);
    for pair in 0..3 {
        s.apply(found(1, pair, fits()));
    }
    let mut fx = Vec::new();
    s.autopilot_pick(2, fits()[0].clone(), &mut fx);
    s.apply(Event::Enqueued {
        spec: spec_of(enqueues(&fx).remove(0)),
    });
    s.run_pair_mut(1).unwrap().stage = Stage::Skipped;
    let (book, queue) = (s.vm.autopilot.book.clone(), s.vm.queue.clone());
    let queued = Stage::Queued {
        job: queue.jobs.last().unwrap().id,
    };
    let stages = |s: &AppState| [0, 1, 2].map(|i| stage(s, i));

    // opened again by the version that found them: they wait for the owner as they did
    let (same, fx) = reopened(book.clone(), queue.clone());
    assert_eq!(stages(&same), [Stage::OnWall, Stage::Skipped, queued.clone()]);
    assert!(finds(&fx).is_empty());

    // opened by a newer one: by a version's number, or by its missing from a run of before the runs had it
    for version in ["1.25.0", ""] {
        let mut old = book.clone();
        old.run.as_mut().unwrap().version = w(version);
        let (mut s, fx) = reopened(old, queue.clone());
        let asked = finds(&fx);
        assert_eq!(asked.iter().map(|f| f.1).collect::<Vec<_>>(), [0], "found again");
        assert!(asked[0].3, "with its balance");
        assert!(run(&s).pairs[0].order.is_empty(), "the old seeds are gone");
        assert_eq!(stage(&s, 1), Stage::Failed { reason: w(OUTDATED) });
        assert_eq!(stage(&s, 2), queued);
        // found, it is on the wall again, and the next start leaves it there
        let fx = s.apply(found(1, 0, fits()));
        assert_eq!(stage(&s, 0), Stage::OnWall);
        let (again, fx) = reopened(saves(&fx).pop().unwrap(), queue.clone());
        assert_eq!(stage(&again, 0), Stage::OnWall);
        assert!(finds(&fx).is_empty());
    }
}

#[test]
fn the_usual_run_starts_itself_once_a_day() {
    let mut s = planning();
    act(&mut s, A::SetTrust(Trust::RenderBest));
    act(&mut s, A::SetWhen(When::Now));
    act(
        &mut s,
        A::Tick {
            fight: w("Flute vs Tuba"),
            on: false,
        },
    );
    let fx = act(&mut s, A::SaveUsual);
    let usual = saves(&fx).last().unwrap().usual.clone();
    assert_eq!(
        (usual.trust, usual.when, usual.count),
        (Trust::RenderBest, When::Now, 2)
    );
    act(&mut s, A::SetSelfStart(SelfStart::WhenIdle));
    // Not idle long enough.
    s.set_idle(Idle::fixed(Some(599)));
    let fx = s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert!(s.vm.autopilot.book.run.is_none());
    assert!(finds(&fx).is_empty());
    // Idle for ten minutes: the usual run starts, from the plan's top rows.
    s.set_idle(Idle::fixed(Some(600)));
    let fx = s.dispatch(Action::SetCaptionTab(crate::model::Platform::Instagram));
    let r = run(&s);
    assert_eq!((r.trust, r.when, r.pairs.len()), (Trust::RenderBest, When::Now, 2));
    assert_eq!(r.pairs[0].request.as_ref().unwrap().fight, "Alto Sax vs French Horn");
    assert_eq!(s.vm.autopilot.book.self_started, Some(today()));
    assert_eq!(found_pairs(&fx), [0]);
    // Once a day: stopped and ended, it does not start again today.
    act(&mut s, A::Stop);
    assert_eq!(run(&s).phase(), Phase::Ended);
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(run(&s).id, 1);
    // Every night at 1:00 AM: from 1:00 to 6:00 AM, once.
    let mut s = planning();
    let t = test_clock(&mut s, at(15, 0, 59));
    act(&mut s, A::SetSelfStart(SelfStart::Nightly));
    assert!(s.vm.autopilot.book.run.is_none());
    moved(&t, at(15, 1, 0));
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(run(&s).pairs.len(), 3);
    assert_eq!(run(&s).trust, Trust::FindIPick);
    // Nothing to tick still marks the day.
    let mut s = planning();
    for f in top_three() {
        act(&mut s, A::Tick { fight: f, on: false });
    }
    s.vm.autopilot.book.usual.count = 0;
    let t = test_clock(&mut s, at(15, 7, 0));
    let fx = act(&mut s, A::SetSelfStart(SelfStart::Nightly));
    assert!(saves(&fx).last().unwrap().self_started.is_none());
    moved(&t, at(16, 2, 0));
    let fx = s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert!(s.vm.autopilot.book.run.is_none());
    assert_eq!(s.vm.autopilot.book.self_started, Some(day(16)));
    assert!(!saves(&fx).is_empty());
}

/// An app planning at `start` whose usual run is Render the best at `when`, with Start by itself `self_start` set:
/// the run it started by itself, if any, and the hold of its first picked video.
fn self_started(start: u64, when: When, self_start: SelfStart, idle: Option<u64>) -> (AppState, Option<Hold>) {
    let mut s = planning();
    s.vm.autopilot.book.usual.trust = Trust::RenderBest;
    s.vm.autopilot.book.usual.when = when;
    s.set_idle(Idle::fixed(idle));
    test_clock(&mut s, start);
    act(&mut s, A::SetSelfStart(self_start));
    assert_eq!(run(&s).trust, Trust::RenderBest, "started by itself");
    let hold = enqueues(&s.apply(found(1, 0, fits())))[0].2;
    (s, hold)
}

// A run that starts by itself after Tonight's time, in that same night, renders that night.
#[test]
fn a_run_started_by_itself_in_the_night_renders_that_night() {
    for (start, hour, minute, held) in [
        (at(15, 3, 0), 2, 0, at(15, 2, 0)),
        (at(15, 1, 0), 1, 0, at(15, 1, 0)),
        (at(15, 1, 0), 23, 0, at(14, 23, 0)),
    ] {
        let (s, hold) = self_started(start, When::Tonight { hour, minute }, SelfStart::Nightly, Some(0));
        assert_eq!(run(&s).hold_at, Some(held), "{hour}:{minute:02}");
        assert_eq!(hold, Some(Hold::At(held)));
        assert!(
            hold.unwrap().lets_go(start, false),
            "{hour}:{minute:02} lets go at once"
        );
    }
    // In the day it holds until tonight.
    let (s, hold) = self_started(at(15, 15, 0), When::TONIGHT, SelfStart::WhenIdle, Some(600));
    assert_eq!(run(&s).hold_at, Some(at(16, 2, 0)));
    assert!(!hold.unwrap().lets_go(at(15, 15, 0), true));
    assert!(hold.unwrap().lets_go(at(16, 2, 0), false));
    // A manual Start after Tonight's time keeps the next night.
    let mut s = planning();
    test_clock(&mut s, at(15, 3, 0));
    act(&mut s, A::Start);
    assert_eq!(run(&s).hold_at, Some(at(16, 2, 0)));
}

// A pair still on the wall keeps the usual run from starting by itself; a skipped one does not.
#[test]
fn the_usual_run_waits_while_a_pair_is_on_the_wall() {
    let mut s = planning();
    act(&mut s, A::Start);
    let r = s.vm.autopilot.book.run.as_mut().unwrap();
    r.pairs[0].stage = Stage::Done {
        job: 1,
        folder: "Videos/alto_sax_vs_horn".into(),
    };
    r.pairs[1].stage = Stage::OnWall;
    r.pairs[2].stage = Stage::Skipped;
    assert_eq!(run(&s).phase(), Phase::Ended);
    s.set_idle(Idle::fixed(Some(600)));
    act(&mut s, A::SetSelfStart(SelfStart::WhenIdle));
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(run(&s).id, 1, "a pair waits on the wall");
    assert_eq!(s.vm.autopilot.book.self_started, None);
    s.vm.autopilot.book.run.as_mut().unwrap().pairs[1].stage = Stage::Skipped;
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::Instagram));
    assert_eq!(run(&s).id, 2, "skipped pairs do not hold it back");
}

#[test]
fn a_typed_pair_joins_the_run() {
    let mut s = planning();
    act(&mut s, A::AddPair([w("PIANO"), w("CELLO")]));
    // The same fighter twice, a fighter the app lacks, a pair already planned (either order): refused.
    act(&mut s, A::AddPair([w("PIANO"), w("PIANO")]));
    act(&mut s, A::AddPair([w("GUITAR"), w("PIANO")]));
    act(&mut s, A::AddPair([w("CELLO"), w("PIANO")]));
    act(&mut s, A::AddPair([w("TUBA"), w("FLUTE")]));
    let pairs = s.vm.autopilot.plan.pairs();
    assert_eq!(pairs.len(), 4);
    assert_eq!(
        (pairs[3].fighters.clone(), pairs[3].request),
        (pair_of("PIANO", "CELLO"), None)
    );
    assert_eq!(s.vm.autopilot.plan.shows.len(), 4);
    let used: BTreeSet<_> = s.vm.autopilot.plan.shows[..2].iter().map(|x| x.venue.clone()).collect();
    assert!(
        !used.contains(&s.vm.autopilot.plan.shows[3].venue),
        "earlier pairs count as used"
    );
    act(&mut s, A::Start);
    let p = &run(&s).pairs[3];
    assert_eq!(
        (p.fighters.clone(), p.request.clone()),
        (pair_of("PIANO", "CELLO"), None)
    );
    assert_eq!(p.draft.as_ref().unwrap().request.fight, None);
    // RemovePair takes a typed pair out, or unticks a request's.
    let mut s = planning();
    act(&mut s, A::AddPair([w("PIANO"), w("CELLO")]));
    act(&mut s, A::RemovePair(3));
    act(&mut s, A::RemovePair(0));
    let fighters: Vec<_> = s.vm.autopilot.plan.pairs().into_iter().map(|p| p.fighters).collect();
    assert_eq!(fighters, [pair_of("EUPHONIUM", "HORN"), pair_of("FLUTE", "TUBA")]);
}

/// The `CheckHealth` commands among `effects`: (pair, draft).
fn health_drafts(effects: &[Effect]) -> Vec<([String; 2], Draft)> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::CheckHealth { pair, draft } => Some((pair, draft)),
            _ => None,
        })
        .collect()
}

#[test]
fn autopilot_row_game_persists() {
    let mut s = planning();
    let horn = pair_of("HORN", "TROMBONE");
    let row = |s: &AppState| {
        (s.vm.autopilot.plan.rows.iter())
            .find(|r| r.fight == "French Horn vs Trombone")
            .unwrap()
            .clone()
    };
    assert_eq!(
        row(&s).game,
        Game::Boxing,
        "every pair is boxing until the owner says otherwise"
    );
    assert!(!row(&s).tickable, "boxing can't make it");
    // The switch: the pair is checked in Bar Fight at once, at 3 a side and the default cover, and its row is ticked.
    let fx = act(
        &mut s,
        A::SetGame {
            fighters: horn.clone(),
            game: Game::BarFight,
        },
    );
    let checks = health_drafts(&fx);
    assert_eq!(checks.len(), 1, "{checks:?}");
    assert_eq!(checks[0].0, horn);
    assert_eq!(
        (checks[0].1.game, checks[0].1.bar),
        (Game::BarFight, BarSettings::DEFAULT)
    );
    assert_eq!(
        (s.vm.health.running.clone(), s.vm.health.running_game),
        (Some(horn.clone()), Game::BarFight)
    );
    assert_eq!(
        (row(&s).game, row(&s).health.clone()),
        (Game::BarFight, Health::Checking)
    );
    assert!(row(&s).tickable);
    assert!(fight_names(&s).contains(&w("French Horn vs Trombone")));
    let show_of = |s: &AppState| {
        let pairs = s.vm.autopilot.plan.pairs();
        let at = pairs.iter().position(|p| p.fighters == horn).expect("in the run plan");
        s.vm.autopilot.plan.shows[at].clone()
    };
    assert_eq!(show_of(&s).game, Game::BarFight);
    // Its Bar Fight health is kept beside its boxing health, which stays as it was.
    let stats = BalanceStats {
        win_share: 0.5,
        fit_rate: 0.06,
        ..sample::stats()
    };
    s.apply(Event::Health {
        pair: horn.clone(),
        handicap: [1.0, 0.9],
        stats,
    });
    let version = s.vm.health.version.clone();
    let book = &s.vm.health.book;
    assert_eq!(
        book.get_in(&horn, Game::BarFight, &version).map(|r| r.handicap),
        Some([1.0, 0.9])
    );
    assert_eq!(
        book.rows.iter().filter(|r| r.pair == horn).count(),
        2,
        "the boxing check stays"
    );
    assert_eq!(row(&s).health, Health::Fair { left_share: 0.5 });
    let request = (s.vm.requests.rows.iter())
        .find(|r| r.fight == "French Horn vs Trombone")
        .unwrap();
    assert!(
        matches!(s.vm.health_of(request), Health::CantMake { .. }),
        "the desk's boxing health"
    );
    // The game stands when the rows are read again.
    s.vm.history.set_uploaded(2, true);
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(row(&s).game, Game::BarFight);
    assert_eq!(show_of(&s).game, Game::BarFight);
    // A Bar Fight has no arena or mood: a cell for them is refused, the theme is not.
    let at =
        s.vm.autopilot
            .plan
            .pairs()
            .iter()
            .position(|p| p.fighters == horn)
            .unwrap();
    let before = show_of(&s);
    act(
        &mut s,
        A::SetCell {
            pair: at,
            cell: Cell::Arena(w(VENUES[9])),
        },
    );
    assert_eq!(show_of(&s), before);
    assert!(!s.vm.autopilot.plan.edited.contains(&CellKind::Arena));
    // Start: the pair is found as a Bar Fight, from the handicap its Bar Fight check found.
    let fx = act(&mut s, A::Start);
    let p = run(&s).pairs.iter().find(|p| p.fighters == horn).unwrap().clone();
    assert_eq!(p.show.game, Game::BarFight);
    let draft = p.draft.clone().unwrap();
    assert_eq!(
        (draft.game, draft.bar, draft.handicap),
        (Game::BarFight, BarSettings::DEFAULT, [1.0, 0.9])
    );
    let (_, i, found, _, _) = finds(&fx).into_iter().next().expect("the first pair is found");
    assert_eq!(run(&s).pairs[i].fighters, horn, "the list's first request");
    assert_eq!(
        (found.game, found.bar, found.handicap),
        (Game::BarFight, BarSettings::DEFAULT, [1.0, 0.9])
    );
    // The book keeps the game, for the Bar Fight pair only.
    let book = s.vm.autopilot.book.clone();
    let text = toml::to_string(&book).unwrap();
    assert_eq!(
        text.matches("game = \"bar_fight\"").count(),
        2,
        "its show and its draft: {text}"
    );
    assert!(!text.contains("game = \"boxing\""), "a boxing pair is saved as before");
    assert_eq!(toml::from_str::<AutopilotBook>(&text).unwrap(), book);
    // The next plan is boxing again: the autopilot never sets a game itself.
    s.vm.autopilot
        .book
        .run
        .as_mut()
        .unwrap()
        .pairs
        .iter_mut()
        .for_each(|p| {
            p.stage = Stage::Failed {
                reason: STOPPED.to_string(),
            }
        });
    act(&mut s, A::PlanNext);
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::Shorts));
    assert_eq!(row(&s).game, Game::Boxing);
}

/// The kind of fight and the stage of a Stage Dive row: Teams on any stage that fits until the owner says otherwise,
/// made fair when its fights are found, so it is not checked before; the video is the match that find hands back. The
/// book keeps the row's settings, and the next plan is boxing again.
#[test]
fn a_stage_dive_row_has_its_kind_and_its_stage() {
    use crate::model::autopilot::MatchChip;
    use crate::model::draft::{DiveDraft, Kind, Start};
    use crate::model::stages::{OwnStage, StageBook, StageChoice};
    let mut s = planning();
    let two_rooms = OwnStage {
        name: w("Two rooms"),
        rows: ["#####", "#####", ".=.=.", "#####", "#####"].map(w).to_vec(),
    };
    s.set_stages(StageBook {
        surprise: true,
        stages: vec![two_rooms.clone()],
    });
    let horn = pair_of("HORN", "TROMBONE");
    let row = |s: &AppState| {
        (s.vm.autopilot.plan.rows.iter())
            .find(|r| r.fight == "French Horn vs Trombone")
            .unwrap()
            .clone()
    };
    let show_of = |s: &AppState| {
        let pairs = s.vm.autopilot.plan.pairs();
        let at = pairs.iter().position(|p| p.fighters == horn).expect("in the run plan");
        s.vm.autopilot.plan.shows[at].clone()
    };
    let chip_of = |s: &AppState| show_of(s).dive.expect("a Stage Dive's settings");
    let turn = A::SetGame {
        fighters: horn.clone(),
        game: Game::StageDive,
    };
    let fx = act(&mut s, turn);
    assert!(health_drafts(&fx).is_empty(), "{fx:?}");
    assert_eq!((row(&s).game, row(&s).health), (Game::StageDive, Health::MadeFair));
    assert!(row(&s).tickable && fight_names(&s).contains(&w("French Horn vs Trombone")));
    let chip = chip_of(&s);
    assert_eq!((chip.kind, chip.any), (Kind::Teams, true));
    assert!(
        matches!(chip.stage, StageChoice::Ready(_)) && chip.stage.takes(6),
        "{chip:?}"
    );

    // the owner's own kind and stage
    let kind = |fighters: &[String; 2], kind: Kind| A::SetMatchKind {
        fighters: fighters.clone(),
        kind,
    };
    let stage_of = |stage: Option<StageChoice>| A::SetMatchStage {
        fighters: horn.clone(),
        stage,
    };
    act(&mut s, kind(&horn, Kind::FreeForAll));
    act(&mut s, stage_of(Some(StageChoice::Own(two_rooms.clone()))));
    let chip = chip_of(&s);
    assert_eq!(
        (chip.kind, chip.any, &chip.stage),
        (Kind::FreeForAll, false, &StageChoice::Own(two_rooms.clone()))
    );
    // a boxing pair has none, and takes none
    let flute = pair_of("FLUTE", "TUBA");
    act(&mut s, kind(&flute, Kind::Duel));
    let at = (s.vm.autopilot.plan.pairs().iter())
        .position(|p| p.fighters == flute)
        .unwrap();
    assert_eq!(s.vm.autopilot.plan.shows[at].dive, None);

    // Start: the pair is found as that match, its dials set by the find. The desk's switch for surprises is not for it.
    let fx = act(&mut s, A::Start);
    let (_, i, asked, balance, _) = finds(&fx).into_iter().next().expect("the first pair is found");
    assert_eq!(run(&s).pairs[i].fighters, horn, "the list's first request");
    assert!(balance, "its balance sets the dials");
    let p = run(&s).pairs[i].clone();
    assert_eq!(
        (p.show.game, p.show.dive.as_ref(), p.draft.as_ref()),
        (Game::StageDive, Some(&chip), Some(&asked))
    );
    let d = &asked.dive;
    assert_eq!(
        (asked.game, d.kind, d.start, d.pace),
        (Game::StageDive, Kind::FreeForAll, Start::Apart, 0.0)
    );
    assert_eq!((&d.stage, asked.handicap), (&StageChoice::Own(two_rooms), [1.0, 1.0]));
    let everyone = d.everyone(&horn);
    assert!(
        everyone.len() == 4 && everyone.iter().all(|name| !name.is_empty()),
        "{everyone:?}"
    );
    // the find took another stage, as that one did not do: the video is that match
    let mut answer = found(1, i, fits());
    let taken = DiveDraft {
        stage: StageChoice::of_key("pit"),
        pace: 1.2,
        ..d.clone()
    };
    if let Event::Found { dive, .. } = &mut answer {
        *dive = Some(Box::new(taken.clone()));
    }
    s.apply(answer);
    assert_eq!(run(&s).pairs[i].draft.as_ref().map(|d| &d.dive), Some(&taken));

    // the book keeps the settings, for the Stage Dive pair only, and reads them back
    let book = s.vm.autopilot.book.clone();
    let text = toml::to_string(&book).unwrap();
    assert_eq!(text.matches("[run.pairs.show.dive]").count(), 1, "{text}");
    let temp = crate::store::TempRoot::new("a_stage_dive_row_has_its_kind_and_its_stage");
    let path = temp.0.join("autopilot.toml");
    crate::store::autopilot::save_autopilot(&path, &book).unwrap();
    let (loaded, notice) = crate::store::autopilot::load_autopilot(&path);
    assert_eq!((loaded, notice), (book.clone(), None));
    // (a run saved with the first Stage Dive's settings opens with new ones)
    let old = text.replace("kind = \"free_for_all\"", "kind = \"squads\"");
    let old: AutopilotBook = toml::from_str(&old).expect("the rest of the book");
    let chips: Vec<_> = (old.run.iter())
        .flat_map(|r| &r.pairs)
        .filter_map(|p| p.show.dive.clone())
        .collect();
    assert_eq!(chips, [MatchChip::default()]);

    // the next plan is boxing again: the autopilot never moves a pair to Stage Dive by itself
    for p in &mut s.vm.autopilot.book.run.as_mut().unwrap().pairs {
        p.stage = Stage::Failed {
            reason: STOPPED.to_string(),
        };
    }
    act(&mut s, A::PlanNext);
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::Shorts));
    assert_eq!(row(&s).game, Game::Boxing);
    assert!(s.vm.autopilot.plan.shows.iter().all(|show| show.dive.is_none()));
}

/// "Any stage that fits": a ready stage with a shape of its own that the kind of fight fits on, never the one of the
/// video before, in the plan and since the last Stage Dive made.
#[test]
fn any_stage_is_never_the_one_before() {
    use crate::model::autopilot::{any_stage, last_stage};
    use crate::model::draft::Kind;
    use crate::model::history::{DiveMatch, FightDetails};
    use crate::model::stages::StageChoice;
    for kind in Kind::ALL {
        let mut last: Option<String> = None;
        let mut seen = std::collections::BTreeSet::new();
        for roll in 0..60 {
            let stage = any_stage(kind, last.as_deref(), roll);
            assert!(matches!(stage, StageChoice::Ready(_)), "{stage:?}");
            assert_ne!(Some(stage.name()), last.as_deref());
            last = Some(stage.name().to_string());
            seen.insert(last.clone());
        }
        assert!(seen.len() > 3, "{kind:?}: {seen:?}");
    }

    let mut s = planning();
    let details = FightDetails {
        tempo_bpm: 120.0,
        theme: w("big_top"),
        handicap: vec![1.0, 1.0],
        game: Game::StageDive,
        dive: Some(DiveMatch {
            kind: Kind::Teams,
            heads: vec![3, 3],
            stage: w("The pit"),
            sides: Vec::new(),
        }),
    };
    let made = now() - 60;
    s.vm.history
        .record_with(pair_of("OBOE", "HARP"), 5, Some(details), None, made);
    assert_eq!(last_stage(&s.vm.history).as_deref(), Some("The pit"));
    let pairs: Vec<[String; 2]> = s.vm.autopilot.plan.pairs().iter().map(|p| p.fighters.clone()).collect();
    for fighters in pairs {
        act(
            &mut s,
            A::SetGame {
                fighters,
                game: Game::StageDive,
            },
        );
    }
    let mut last = w("The pit");
    let dives: Vec<_> =
        s.vm.autopilot
            .plan
            .shows
            .iter()
            .filter_map(|show| show.dive.clone())
            .collect();
    assert!(dives.len() > 2);
    for chip in dives {
        assert_ne!(chip.stage.name(), last);
        last = chip.stage.name().to_string();
    }
}

/// A Stage Dive row's card shows its match, so another kind asks for another picture, while a run keeps its plan's.
#[test]
fn a_stage_dive_card_is_its_matchs() {
    use crate::model::draft::Kind;
    let mut s = planning();
    let horn = pair_of("HORN", "TROMBONE");
    act(
        &mut s,
        A::SetGame {
            fighters: horn.clone(),
            game: Game::StageDive,
        },
    );
    let of_horn =
        |fx: &[Effect]| -> Vec<(u64, Draft)> { cards(fx).into_iter().filter(|(_, d)| d.fighters == horn).collect() };
    let first = of_horn(&go(&mut s, View::Autopilot));
    assert!(
        matches!(&first[..], [(_, d)] if d.game == Game::StageDive && d.dive.kind == Kind::Teams),
        "{first:?}"
    );
    let fx = act(
        &mut s,
        A::SetMatchKind {
            fighters: horn.clone(),
            kind: Kind::FreeForAll,
        },
    );
    let second = of_horn(&fx);
    assert!(
        matches!(&second[..], [(_, d)] if d.dive.kind == Kind::FreeForAll),
        "{second:?}"
    );
    assert_ne!(first[0].0, second[0].0);
    let fx = act(&mut s, A::Start);
    assert!(of_horn(&fx).is_empty(), "asked already");
}

/// The plan's roster with `names` in `games` only.
fn moves_in(names: &[&str], games: &[Game]) -> crate::model::roster::Roster {
    let mut r = roster();
    for f in r.fighters.iter_mut().filter(|f| names.contains(&f.name.as_str())) {
        f.moves = games.to_vec();
    }
    r
}

/// What the notices say.
fn said(s: &AppState) -> Vec<&str> {
    s.vm.notices.iter().map(|n| n.text.as_str()).collect()
}

/// The autopilot picks by itself only pairs both of whose fighters have moves in their game: the row of any other is
/// there, says why and has no tick, so neither Start nor the usual run of the night takes it.
#[test]
fn the_autopilots_own_picks_have_moves_in_their_game() {
    let no_boxing = moves_in(&["TUBA"], &[Game::BarFight]);
    let mut s = planning_on(no_boxing, None, "");
    let rows = &s.vm.autopilot.plan.rows;
    let row = rows.iter().find(|r| r.fight == "Flute vs Tuba").expect("still listed");
    assert_eq!((row.game, row.tickable), (Game::Boxing, false));
    assert_eq!(row.why.as_deref(), Some("Tuba has no Boxing moves yet."));
    let picks = [
        "Alto Sax vs French Horn",
        "Euphonium vs French Horn",
        "Alto Sax vs Clarinet",
    ]
    .map(w);
    assert_eq!(fight_names(&s), picks);
    // it cannot be ticked by hand either
    act(
        &mut s,
        A::Tick {
            fight: w("Flute vs Tuba"),
            on: true,
        },
    );
    assert_eq!(fight_names(&s), picks);
    // the night's own run
    act(&mut s, A::SetSelfStart(SelfStart::Nightly));
    test_clock(&mut s, at(15, 2, 0));
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    let pairs: Vec<_> = run(&s).pairs.iter().map(|p| p.fighters.clone()).collect();
    assert_eq!(pairs.len(), 3, "{pairs:?}");
    assert!(!pairs.contains(&pair_of("FLUTE", "TUBA")), "{pairs:?}");
}

/// A pair is not made in a game that has no moves for it, whoever asks: a row's switch does not turn to it, and a pair
/// typed in is not added, each with the sentence. In a game that has moves for both, all is as ever.
#[test]
fn a_pair_is_not_planned_in_a_game_without_its_moves() {
    let tuba = "Tuba has no Bar Fight moves yet, so it cannot play a Bar Fight. Pick another fighter, or set the Mode to \
                Boxing.";
    let mut s = planning_on(moves_in(&["TUBA"], &[Game::Boxing]), None, "");
    let flute_tuba = pair_of("FLUTE", "TUBA");
    let bar = |fighters: &[String; 2]| A::SetGame {
        fighters: fighters.clone(),
        game: Game::BarFight,
    };
    let before = s.vm.autopilot.plan.clone();
    let fx = act(&mut s, bar(&flute_tuba));
    assert_eq!(s.vm.autopilot.plan, before, "the row stays as it was");
    assert!(health_drafts(&fx).is_empty(), "{fx:?}");
    assert_eq!(said(&s), [tuba]);
    // a pair typed in is boxing first: the Tuba can be; its switch does not turn either
    s.vm.notices.clear();
    act(&mut s, A::AddPair(pair_of("PIANO", "TUBA")));
    act(&mut s, A::AddPair(pair_of("PIANO", "CELLO")));
    assert_eq!(s.vm.autopilot.plan.added.len(), 2);
    assert!(said(&s).is_empty());
    act(&mut s, bar(&pair_of("PIANO", "TUBA")));
    act(&mut s, bar(&pair_of("PIANO", "CELLO")));
    let games: Vec<Game> = s.vm.autopilot.plan.shows[3..].iter().map(|show| show.game).collect();
    assert_eq!(games, [Game::Boxing, Game::BarFight]);
    assert_eq!(said(&s), [tuba]);
    // typed in for a game that lacks one of the two: refused with that game's sentence
    let mut s = planning_on(moves_in(&["TUBA"], &[Game::BarFight]), None, "");
    act(&mut s, A::AddPair(pair_of("PIANO", "TUBA")));
    assert!(s.vm.autopilot.plan.added.is_empty());
    assert_eq!(
        said(&s),
        ["Tuba has no Boxing moves yet, so it cannot box. Pick another fighter."]
    );
}

/// Nor is one planned as a Stage Dive without moves there: the row's switch does not turn to it, with the sentence. With
/// moves for both it turns.
#[test]
fn a_pair_is_not_planned_as_a_stage_dive_without_its_moves() {
    let mut s = planning_on(moves_in(&["TUBA"], &[Game::Boxing, Game::BarFight]), None, "");
    let dive = |fighters: &[String; 2]| A::SetGame {
        fighters: fighters.clone(),
        game: Game::StageDive,
    };
    let tuba = pair_of("FLUTE", "TUBA");
    let before = s.vm.autopilot.plan.clone();
    let fx = act(&mut s, dive(&tuba));
    assert_eq!(s.vm.autopilot.plan, before, "the row stays as it was");
    assert!(health_drafts(&fx).is_empty(), "{fx:?}");
    let sentence = "Tuba has no Stage Dive moves yet, so it cannot play a Stage Dive. Pick another fighter, or set the \
                    Mode to Boxing.";
    assert_eq!(said(&s), [sentence]);
    let horn = pair_of("ALTO SAX", "HORN");
    act(&mut s, dive(&horn));
    let rows = &s.vm.autopilot.plan.rows;
    let row = rows
        .iter()
        .find(|r| r.fighters.as_ref() == Some(&horn))
        .expect("listed");
    assert_eq!((row.game, &row.health), (Game::StageDive, &Health::MadeFair));
}

/// A run saved with such a pair (its fighter had moves in the app that saved it): the pair fails with the sentence, no
/// card is drawn for it, and the next one is found, as after a lost fighter.
#[test]
fn a_saved_pair_without_moves_fails_and_the_next_is_found() {
    let horn = pair_of("HORN", "TROMBONE");
    let mut s = planning();
    act(
        &mut s,
        A::SetGame {
            fighters: horn.clone(),
            game: Game::BarFight,
        },
    );
    act(&mut s, A::Start);
    assert_eq!(run(&s).pairs[0].fighters, horn, "found first");
    let (book, queue) = (s.vm.autopilot.book.clone(), s.vm.queue.clone());
    let (mut s, mut fx) = reopened_on(moves_in(&["TROMBONE"], &[Game::Boxing]), book, queue);
    fx.extend(s.dispatch(Action::Go(View::Autopilot)));
    let reason = "Trombone has no Bar Fight moves yet, so it cannot play a Bar Fight. Pick another fighter, or set the \
                  Mode to Boxing.";
    assert_eq!(stage(&s, 0), Stage::Failed { reason: w(reason) });
    assert_eq!(found_pairs(&fx), [1], "the run goes on with the next pair");
    assert!(cards(&fx).iter().all(|(_, d)| d.fighters != horn), "no card for it");
    assert!(!cards(&fx).is_empty(), "the others' cards are drawn");
    assert_eq!(
        saves(&fx).last().and_then(|b| b.run.clone()),
        s.vm.autopilot.book.run,
        "saved so"
    );
}

/// Each plan row the app has the fighters of, with the game it is made in.
fn games(s: &AppState) -> Vec<(String, Game)> {
    let rows = s.vm.autopilot.plan.rows.iter().filter(|r| r.fighters.is_some());
    rows.map(|r| (r.fight.clone(), r.game)).collect()
}

/// The row of `fight` in the request list asks for a Bar Fight.
fn asks_for_a_bar_fight(s: &mut AppState, fight: &str) {
    let row = (s.vm.requests.rows.iter_mut())
        .find(|r| r.fight == fight)
        .expect("the request");
    row.asks.iter_mut().for_each(|ask| ask.said.push_str(" in a bar fight"));
    assert_eq!(row.asked_game(), Game::BarFight, "{:?}", row.asks);
}

/// The run ends: every pair it still had to find or show is let go.
fn end_run(s: &mut AppState) {
    let run = s.vm.autopilot.book.run.as_mut().expect("a run");
    run.pairs.iter_mut().for_each(|p| {
        p.stage = Stage::Failed {
            reason: STOPPED.to_string(),
        }
    });
}

/// "Make them as": every row at once, and a row's own switch wins over it. The ticks stay while the Bar Fights are
/// checked, and follow what the checks say. The next plan keeps it, and lets the rows' own switches go.
#[test]
fn make_them_as_sets_every_row_but_those_switched_by_hand() {
    let mut s = planning();
    assert_eq!(s.vm.autopilot.plan.make_as, MakeAs::Boxing);
    assert!(games(&s).iter().all(|(_, game)| *game == Game::Boxing));
    let fx = act(&mut s, A::MakeAs(MakeAs::BarFight));
    assert!(
        games(&s).iter().all(|(_, game)| *game == Game::BarFight),
        "{:?}",
        games(&s)
    );
    let first: Vec<String> = games(&s).into_iter().take(3).map(|(fight, _)| fight).collect();
    assert_eq!(fight_names(&s), first, "the first three, though none is checked yet");
    // the first is checked at once; found uneven it is left out, and the next takes its place
    let (pair, draft) = health_drafts(&fx).pop().expect("a check");
    assert_eq!((&pair, draft.game), (&pair_of("HORN", "TROMBONE"), Game::BarFight));
    s.apply(Event::Health {
        pair,
        handicap: [1.0, 1.0],
        stats: BalanceStats {
            win_share: 0.9,
            fit_rate: 0.06,
            ..sample::stats()
        },
    });
    let next: Vec<String> = games(&s).into_iter().skip(1).take(3).map(|(fight, _)| fight).collect();
    assert_eq!(fight_names(&s), next);

    // one row's own switch, whatever the others are made as
    let own = pair_of("FLUTE", "TUBA");
    let turn = |game| A::SetGame {
        fighters: pair_of("FLUTE", "TUBA"),
        game,
    };
    act(&mut s, turn(Game::Boxing));
    let boxing = |s: &AppState| -> Vec<String> {
        let rows = games(s).into_iter().filter(|(_, game)| *game == Game::Boxing);
        rows.map(|(fight, _)| fight).collect()
    };
    assert_eq!(boxing(&s), ["Flute vs Tuba"]);
    act(&mut s, A::MakeAs(MakeAs::AsAsked));
    asks_for_a_bar_fight(&mut s, "Flute vs Tuba");
    asks_for_a_bar_fight(&mut s, "Alto Sax vs Clarinet");
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::TikTok));
    assert_eq!(s.vm.autopilot.plan.make_as, MakeAs::AsAsked);
    assert_eq!(s.game_of(&own), Game::Boxing, "its own switch wins");
    let bar: Vec<(String, Game)> = games(&s).into_iter().filter(|(_, g)| *g == Game::BarFight).collect();
    assert_eq!(bar, [(w("Alto Sax vs Clarinet"), Game::BarFight)], "as asked");
    // turned to what "Make them as" gives, it follows it again
    act(&mut s, turn(Game::BarFight));
    act(&mut s, A::MakeAs(MakeAs::Boxing));
    assert_eq!(boxing(&s).len(), games(&s).len());

    // the next plan keeps "Make them as", not the rows' own switches
    act(&mut s, A::MakeAs(MakeAs::BarFight));
    act(&mut s, turn(Game::Boxing));
    act(&mut s, A::Start);
    end_run(&mut s);
    act(&mut s, A::PlanNext);
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::Shorts));
    assert_eq!(s.vm.autopilot.plan.make_as, MakeAs::BarFight);
    assert!(boxing(&s).is_empty(), "{:?}", games(&s));
}

/// The usual run keeps "Make them as": the run that starts by itself makes its pairs so (none of them checked as Bar
/// Fights yet), its pairs are checked ahead, and the plan of the next start of the app begins with it. A file from
/// before it makes boxing matches.
#[test]
fn the_usual_run_makes_them_as_it_was_saved() {
    let mut s = planning();
    act(&mut s, A::SetTrust(Trust::RenderBest));
    act(&mut s, A::MakeAs(MakeAs::BarFight));
    let fx = act(&mut s, A::SaveUsual);
    let book = saves(&fx).last().expect("saved").clone();
    assert_eq!((book.usual.make_as, book.usual.count), (MakeAs::BarFight, 3));
    let text = toml::to_string(&book).unwrap();
    assert_eq!(toml::from_str::<AutopilotBook>(&text).unwrap(), book);
    let older: String = text
        .lines()
        .filter(|l| !l.starts_with("make_as"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(older, text);
    assert_eq!(
        toml::from_str::<AutopilotBook>(&older).unwrap().usual.make_as,
        MakeAs::Boxing
    );

    // the plan turned back to boxing: the usual run's pairs are checked as Bar Fights once it starts by itself
    act(&mut s, A::MakeAs(MakeAs::Boxing));
    assert!(s.bar_fight_pairs().is_empty());
    s.set_idle(Idle::fixed(Some(0)));
    act(&mut s, A::SetSelfStart(SelfStart::WhenIdle));
    assert_eq!(s.bar_fight_pairs().len(), games(&s).len());
    s.set_idle(Idle::fixed(Some(600)));
    s.dispatch(Action::SetCaptionTab(crate::model::Platform::Instagram));
    let pairs = &run(&s).pairs;
    assert_eq!(pairs.len(), 3, "{pairs:?}");
    for p in pairs {
        let draft = p.draft.as_ref().expect("its draft");
        assert_eq!((p.show.game, draft.game), (Game::BarFight, Game::BarFight));
    }

    let (s, _) = reopened(book, crate::model::queue::Queue::new());
    assert_eq!(s.vm.autopilot.plan.make_as, MakeAs::BarFight);
}

/// A Bar Fight's balls a side and cover are its row's menus, where a boxing pair has its arena and mood: they start as
/// Settings say (a rematch: as the first video), and a change is that pair's, for this run, health and card included.
#[test]
fn a_bar_fights_team_and_cover_are_menus() {
    let mut s = planning();
    let mine = BarSettings {
        balls: 4,
        cover: 0.75,
        mix: 0.2,
    };
    s.dispatch(Action::SetBarStart(mine));
    act(&mut s, A::MakeAs(MakeAs::BarFight));
    let show = |s: &AppState, i: usize| s.vm.autopilot.plan.shows[i].clone();
    assert_eq!((show(&s, 0).bar, show(&s, 1).bar), (mine, mine));
    let card = card_key(&s.vm.autopilot.plan.pairs()[0].fighters, &show(&s, 0));
    // the pair is checked on its page
    let pair = s.vm.autopilot.plan.pairs()[0].fighters.clone();
    let fair = |s: &mut AppState, pair: &[String; 2]| {
        s.apply(Event::Health {
            pair: pair.clone(),
            handicap: [1.0, 0.9],
            stats: BalanceStats {
                win_share: 0.5,
                fit_rate: 0.06,
                ..sample::stats()
            },
        })
    };
    let fx = fair(&mut s, &pair);
    assert_eq!(s.vm.autopilot.plan.rows[0].health, Health::Fair { left_share: 0.5 });
    let second = health_drafts(&fx).pop().expect("the next check").0;
    fair(&mut s, &second);
    // the menus: kept in range, that pair's only; its health and its card were another page's
    act(
        &mut s,
        A::SetCell {
            pair: 0,
            cell: Cell::Team(2),
        },
    );
    act(
        &mut s,
        A::SetCell {
            pair: 0,
            cell: Cell::Cover(0.25),
        },
    );
    let changed = BarSettings {
        balls: 2,
        cover: 0.25,
        ..mine
    };
    assert_eq!((show(&s, 0).bar, show(&s, 1).bar), (changed, mine));
    assert_eq!(
        s.vm.autopilot.plan.rows[0].health,
        Health::Unchecked,
        "not on this page"
    );
    assert_ne!(card_key(&pair, &show(&s, 0)), card, "the card shows the balls");
    assert!(s.vm.autopilot.plan.edited.is_empty(), "no house rule");
    act(
        &mut s,
        A::SetCell {
            pair: 0,
            cell: Cell::Team(9),
        },
    );
    assert_eq!(show(&s, 0).bar.balls, 4);
    act(
        &mut s,
        A::SetCell {
            pair: 0,
            cell: Cell::Team(2),
        },
    );
    // a boxing pair has neither
    act(
        &mut s,
        A::SetGame {
            fighters: pair_of("FLUTE", "TUBA"),
            game: Game::Boxing,
        },
    );
    act(
        &mut s,
        A::Tick {
            fight: w("Flute vs Tuba"),
            on: true,
        },
    );
    let boxing =
        s.vm.autopilot
            .plan
            .pairs()
            .iter()
            .position(|p| p.fighters == pair_of("FLUTE", "TUBA"));
    let boxing = boxing.expect("ticked");
    let before = show(&s, boxing);
    act(
        &mut s,
        A::SetCell {
            pair: boxing,
            cell: Cell::Team(1),
        },
    );
    act(
        &mut s,
        A::SetCell {
            pair: boxing,
            cell: Cell::Cover(1.0),
        },
    );
    assert_eq!(show(&s, boxing), before);
    // Start: the pair is found with them, and the run's file keeps them
    act(&mut s, A::Start);
    let p = &run(&s).pairs[0];
    assert_eq!(
        (p.show.bar, p.draft.as_ref().expect("its draft").bar),
        (changed, changed)
    );
    let book = s.vm.autopilot.book.clone();
    let text = toml::to_string(&book).unwrap();
    assert_eq!(toml::from_str::<AutopilotBook>(&text).unwrap(), book);
}

/// A Bar Fight made at night is the one the desk makes from the same request: found from the same handicap on the same
/// page, with the same music, its fight file is the same to the letter and the history says the same of it. For a new pair,
/// a pair checked before, and a rematch. (The plan chooses the theme and the tempo, which the desk leaves to the owner, so
/// the desk is given those.)
#[test]
fn a_nights_bar_fight_is_the_desks() {
    let mine = BarSettings {
        balls: 2,
        cover: 0.25,
        mix: 0.9,
    };
    let first = BarSettings {
        balls: 4,
        cover: 0.95,
        mix: 0.1,
    };
    for (checked, rematch) in [(false, false), (true, false), (false, true), (true, true)] {
        let what = format!("checked {checked}, a rematch {rematch}");
        let bar = if rematch { first } else { mine };
        let start = || {
            let mut s = planning();
            s.dispatch(Action::SetBarStart(mine));
            if rematch {
                let row = (s.vm.history.fights.iter_mut())
                    .find(|f| f.fighters == pair_of("FLUTE", "TUBA"))
                    .expect("made before");
                row.details.as_mut().expect("its details").game = Game::BarFight;
                let video = row.video.as_mut().expect("its video");
                (video.game, video.page) = (Game::BarFight, Some(first));
            }
            if checked {
                s.vm.health.book.put(HealthRow {
                    pair: pair_of("FLUTE", "TUBA"),
                    game: Game::BarFight,
                    version: w(VERSION),
                    handicap: [1.0, 0.7],
                    stats: BalanceStats {
                        win_share: 0.5,
                        fit_rate: 0.06,
                        ..sample::stats()
                    },
                    failed: None,
                    checked: now(),
                    fed: format!("{}, 33 bars", crate::model::health::page_words(bar)),
                    dive: None,
                    shares: Vec::new(),
                });
            }
            s
        };
        let best = fits()[0].clone();
        // at night
        let mut night = start();
        act(&mut night, A::SetTrust(Trust::RenderBest));
        act(&mut night, A::SetWhen(When::Now));
        act(&mut night, A::MakeAs(MakeAs::BarFight));
        for fight in fight_names(&night) {
            act(&mut night, A::Tick { fight, on: false });
        }
        act(
            &mut night,
            A::Tick {
                fight: w("Flute vs Tuba"),
                on: true,
            },
        );
        assert_eq!(night.vm.autopilot.plan.shows.len(), 1, "{what}");
        let show = night.vm.autopilot.plan.shows[0].clone();
        assert_eq!((show.bar, show.rematch), (bar, rematch), "{what}");
        let (_, _, sought, _, _) = finds(&act(&mut night, A::Start)).remove(0);
        let at_night = enqueues(&night.apply(found(1, 0, fits()))).remove(0);
        // on the desk
        let mut desk = start();
        let row = (desk.vm.requests.rows.iter()).position(|r| r.fight == "Flute vs Tuba");
        desk.dispatch(Action::StartRequestIn(row.expect("the request"), Game::BarFight));
        desk.dispatch(Action::SetTheme(show.theme.clone()));
        let mut fx = desk.dispatch(Action::SetBars(show.bars));
        fx.extend(described(&mut desk));
        // (the plan may choose the tests' second theme, which the app does not have: the two are compared by name, and the
        // files are made with the first)
        assert_eq!(sought.theme, desk.vm.draft.theme, "{what}");
        let file = |d: &Draft| {
            let known = Draft {
                theme: w("big_top"),
                ..d.clone()
            };
            crate::engine::convert::fight_file(&known).expect("a fight file")
        };
        assert_eq!(
            file(&Draft {
                seed: Some(1),
                captions: sample::captions(),
                ..desk.vm.draft.clone()
            })
            .to_toml(),
            file(&Draft {
                seed: Some(1),
                captions: sample::captions(),
                ..sought.clone()
            })
            .to_toml(),
            "{what}: both start from the same fight"
        );
        desk.apply(Event::Balanced {
            r#gen: desk.generation(),
            handicap: [1.2, 0.9],
            stats: sample::stats(),
        });
        desk.dispatch(handicap(0, 1.2, true));
        desk.dispatch(handicap(1, 0.9, true));
        described(&mut desk);
        desk.apply(Event::Measured {
            r#gen: desk.generation(),
            stats: sample::stats(),
        });
        desk.apply(Event::Shortlist {
            r#gen: desk.generation(),
            list: Shortlist {
                rows: fits(),
                fits_total: fits().len() as u32,
                ..fit_list(1, 9.0)
            },
        });
        let take = take_of(&desk.dispatch(Action::SelectSeed(best.seed)));
        desk.apply(picture(take, best.clone()));
        desk.apply(Event::TakeSound {
            take,
            audio: quiet(),
            music: sample::music(),
        });
        desk.vm.folder = crate::model::library::FolderState::Ok { taken: false };
        desk.vm.ffmpeg = Some(Ok(w("ffmpeg 9.0.2")));
        assert_eq!(crate::state::queue_run::why_not_add(&desk.vm), None, "{what}");
        let by_hand = enqueues(&desk.dispatch(Action::AddToQueue)).remove(0);

        let made = |s: &AppState, (draft, facts, hold): (Draft, VideoFacts, Option<Hold>)| {
            let job = JobSpec {
                fight_toml: file(&draft).to_toml(),
                ..spec_of((draft, facts, hold))
            };
            s.job_fight_toml(&job)
        };
        assert_eq!(made(&night, at_night.clone()), made(&desk, by_hand.clone()), "{what}");
        assert_eq!((at_night.0.bar, at_night.2), (bar, by_hand.2), "{what}");
        let facts = VideoFacts {
            run: None,
            ..at_night.1
        };
        assert_eq!(facts, by_hand.1, "{what}");
    }
}

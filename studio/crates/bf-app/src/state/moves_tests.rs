//! Fighters the draft's game has no moves for (Task V13): every new fighter goes to Boxing first. A Mode switch never
//! changes the pair (ruling R94): the corner keeps its fighter, the desk says why nothing starts, and switching back
//! brings everything back as it was.

use super::tests::*;
use super::*;
use crate::model::health::{self, Health};
use crate::model::shortlist::FilterSpec;
use crate::seam::sample;

/// What the desk says of FLUTE vs TROMBONE in Bar Fight once the Trombone has no moves there.
const SENTENCE: &str = "Trombone has no Bar Fight moves yet, so it cannot play a Bar Fight. Pick another fighter, or \
                        set the Mode to Boxing.";

/// The sample roster with `names` as new fighters are: with moves in Boxing only.
pub(super) fn new_fighters(names: &[&str]) -> Roster {
    let mut roster = sample::roster();
    sample::boxing_only(&mut roster, names);
    roster
}

/// `file`, a fight file's draft, opened as the owner opens a video again.
pub(super) fn reopened(s: &mut AppState, file: &Draft) -> Vec<Effect> {
    s.apply(Event::Library {
        root: s.vm.settings.output_folder.clone(),
        entries: sample::library().into_iter().map(|(entry, _)| entry).collect(),
        problem: None,
    });
    let folder = s.vm.library.entries[0].folder.clone();
    s.dispatch(Action::Reopen(folder));
    s.apply(Event::FightOpened {
        draft: Box::new(file.clone()),
        title: "A fight file".to_string(),
    })
}

/// The commands that have the engine work on a fight. A description is not among them: it says at once what is wrong
/// with the pair, and draws nothing for one that cannot fight.
pub(super) fn makes_work(c: &Command) -> bool {
    matches!(
        c,
        Command::AutoBalance { .. }
            | Command::Measure { .. }
            | Command::StartSearch { .. }
            | Command::LoadTake { .. }
            | Command::CardFrames { .. }
            | Command::ArenaPreviews { .. }
            | Command::PagePreview { .. }
            | Command::Enqueue { .. }
            | Command::RunJob { .. }
            | Command::CheckHealth { .. }
            | Command::FindFights { .. }
            | Command::PlanCard { .. }
            | Command::WallTakes { .. }
    )
}

/// Whatever the owner presses while the pair cannot fight, the engine gets no work.
pub(super) fn assert_nothing_starts(s: &mut AppState) {
    let filters = FilterSpec {
        min_lead_changes: 1,
        ..s.vm.filters.clone()
    };
    let bar = BarSettings {
        balls: 2,
        ..s.vm.draft.bar
    };
    for action in [
        Action::AutoBalance,
        Action::ResetHandicap,
        handicap(0, 1.4, true),
        Action::SearchOn,
        Action::SetFilters(filters),
        Action::SelectSeed(18433),
        Action::UseSeed,
        Action::RerollMusic,
        Action::SetBars(30),
        Action::SetBarSettings { bar, released: true },
        Action::CardsShown(vec![18433]),
        Action::PreviewsWanted,
        Action::PageWanted,
        Action::AddToQueue,
    ] {
        let fx = s.dispatch(action.clone());
        assert_eq!(count(&fx, makes_work), 0, "{action:?}: {fx:?}");
        let fx = described(s);
        assert_eq!(count(&fx, makes_work), 0, "{action:?}, described: {fx:?}");
    }
    assert_eq!(s.vm.draft.seed, None);
    assert!(s.vm.balance.running.is_none() && s.vm.shortlist.state == SearchState::Idle);
}

/// The Mode turned to a game that has no moves for one of the two: the corner keeps its fighter, the desk says so at
/// once (before the engine has answered, and whatever it answers), and nothing is searched, balanced, drawn or queued.
#[test]
fn a_mode_without_moves_keeps_the_pair_and_starts_nothing() {
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    searching(&mut s);
    let pair = s.vm.draft.fighters.clone();
    let fx = s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!((s.vm.draft.game, &s.vm.draft.fighters), (Game::BarFight, &pair));
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE), "said at once");
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1, "{fx:?}");
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    // the engine describes the pair, and finds nothing wrong (the sample engine knows of no moves)
    let fx = described(&mut s);
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE), "and still said");
    assert_eq!(s.status(), "Flute vs Trombone", "the fights panel says why, once");
    assert_eq!(
        crate::state::queue_run::why_not_add(&s.vm).as_deref(),
        Some("Not in Bar Fight yet.")
    );
    assert_nothing_starts(&mut s);
    assert_eq!((s.vm.draft.game, &s.vm.draft.fighters), (Game::BarFight, &pair));
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
}

/// Switched back, everything is there as it was: the handicap (set by hand here), the captions the owner wrote, the
/// numbers, the fights found and how far the search was, the stars, the filter of the cards, the scale of the ribbons,
/// the chosen fight, whose take is asked for again. Nothing is balanced or measured a second time.
#[test]
fn switching_back_brings_everything_back() {
    for state in [SearchState::Searching, SearchState::Stopped, SearchState::Full] {
        let mut s = ready_with(new_fighters(&["TROMBONE"]));
        described(&mut s);
        s.dispatch(handicap(0, 1.5, true));
        with_everything(&mut s);
        s.apply(Event::Shortlist {
            r#gen: s.generation(),
            list: Shortlist {
                state: SearchState::Searching,
                ..fit_list(24, 9.0)
            },
        });
        match state {
            SearchState::Stopped => drop(s.dispatch(Action::StopSearch)),
            state => {
                let list = Shortlist {
                    state,
                    ..s.vm.shortlist.clone()
                };
                s.apply(Event::Shortlist {
                    r#gen: s.generation(),
                    list,
                });
            }
        }
        s.dispatch(Action::SetCaption {
            platform: Platform::TikTok,
            text: "My own words.".to_string(),
        });
        s.dispatch(Action::Star(18433));
        s.dispatch(Action::StarredOnly(true));
        s.dispatch(Action::OpenRow(Some(crate::model::desk::RecipeRow::Mode)));
        let before = s.vm.clone();
        assert_eq!((before.draft.handicap, before.draft.seed), ([1.5, 1.0], Some(18433)));
        assert!(before.balance.stats.is_some() && before.shortlist.rows.len() == 24);
        assert_ne!(before.ribbon, crate::widgets::ribbon::RibbonScale::DEFAULT);

        s.dispatch(Action::SetGame(Game::BarFight));
        described(&mut s);
        assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE), "{state:?}");
        assert!(s.vm.shortlist.rows.is_empty(), "no fight of the other game is shown");
        // what the owner changes meanwhile is one of the settings both games have, kept as on any switch
        let mut fx = s.dispatch(Action::SetGame(Game::Boxing));
        assert_eq!(s.vm.fight_problem, None, "{state:?}");
        fx.extend(described(&mut s));
        assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_measure), 0, "{fx:?}");
        let goes_on = usize::from(state == SearchState::Searching);
        assert_eq!(count(&fx, is_start_search), goes_on, "{state:?}: {fx:?}");
        s.apply(picture(take_of(&fx), sample::story(18433)));
        let after = ViewModel {
            // drawn again
            pictures: before.pictures.clone(),
            ..s.vm.clone()
        };
        assert_eq!(after, before, "{state:?}");
    }
}

/// A pair that was only being balanced goes on where it was: balanced, then searched.
#[test]
fn a_balance_cut_short_starts_again() {
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    described(&mut s);
    assert!(s.vm.balance.running.is_some());
    let fx = s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(count(&fx, |c| matches!(c, Command::StopBalance)), 1, "{fx:?}");
    assert_eq!(s.vm.balance, BalanceView::default());
    s.dispatch(Action::SetGame(Game::Boxing));
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_measure)), (1, 0), "{fx:?}");
    // the pair the app opened with still waits for the owner
    let (mut s, _) = AppState::new(settings(), queue(), Vec::new(), 8);
    s.apply(Event::Roster(new_fighters(&["TROMBONE"])));
    described(&mut s);
    s.dispatch(Action::SetGame(Game::BarFight));
    described(&mut s);
    s.dispatch(Action::SetGame(Game::Boxing));
    assert!(s.vm.waiting);
    assert_eq!(count(&described(&mut s), makes_work), 0);
}

/// What the fight is fed with was changed while the other game stood: the fights found before are not its fights, so
/// they are found again. The handicap set by hand stays, as it does when the tempo changes in one game.
#[test]
fn a_change_meanwhile_finds_the_fights_again() {
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    described(&mut s);
    s.dispatch(handicap(0, 1.5, true));
    with_everything(&mut s);
    s.dispatch(Action::SetGame(Game::BarFight));
    s.dispatch(Action::SetBars(30));
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(
        (s.vm.draft.handicap, s.vm.draft.bars, s.vm.draft.seed),
        ([1.5, 1.0], 30, None)
    );
    assert!(s.vm.shortlist.rows.is_empty() && s.vm.balance.stats.is_none());
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_measure), count(&fx, is_auto_balance)), (1, 0), "{fx:?}");
}

/// A Bar Fight file that names a fighter with no moves there opens as it is: the pair in its corners, the sentence, and
/// no work. In Boxing the two can fight; back in Bar Fight the file's fight is there as it was opened.
#[test]
fn an_opened_file_of_a_fighter_without_moves_keeps_its_fight() {
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    let file = Draft {
        game: Game::BarFight,
        handicap: [1.3, 0.8],
        base: Some("format = 2".to_string()),
        seed: Some(20418),
        captions: CaptionTexts {
            instagram: "The file's own words.".to_string(),
            ..sample::captions()
        },
        captions_edited: true,
        ..s.vm.draft.clone()
    };
    let mut fx = reopened(&mut s, &file);
    fx.extend(described(&mut s));
    assert_eq!(s.vm.draft, file);
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    // Boxing: a new match-up of the pair, balanced afresh
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(s.vm.fight_problem, None);
    assert_eq!((s.vm.draft.base.as_deref(), s.vm.draft.seed), (None, None));
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
    // and the file again
    let mut fx = s.dispatch(Action::SetGame(Game::BarFight));
    fx.extend(described(&mut s));
    assert_eq!(s.vm.draft, file);
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
}

/// The corners changed over while the pair cannot fight: both stay, the sentence too, and nothing starts. Back in
/// Boxing they are changed over there as well, each fighter with its own handicap.
#[test]
fn swapped_corners_keep_both_fighters() {
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    described(&mut s);
    s.dispatch(handicap(0, 1.5, true));
    s.dispatch(handicap(1, 0.8, true));
    s.dispatch(Action::SetGame(Game::BarFight));
    let mut fx = s.dispatch(Action::SwapSides);
    fx.extend(described(&mut s));
    let swapped = ["TROMBONE".to_string(), "FLUTE".to_string()];
    assert_eq!(s.vm.draft.fighters, swapped);
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!((&s.vm.draft.fighters, s.vm.draft.handicap), (&swapped, [0.8, 1.5]));
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_measure), count(&fx, is_auto_balance)), (1, 0), "{fx:?}");
}

/// In a game, only a fighter it has moves for can be put in a corner. One picked for the corner of the fighter without
/// moves ends the matter; with two of them the sentence is about the left one first.
#[test]
fn only_a_fighter_with_moves_can_be_picked() {
    let mut s = ready_with(new_fighters(&["TROMBONE", "TUBA", "OBOE"]));
    s.dispatch(pick(0, "TUBA"));
    s.dispatch(Action::SetGame(Game::BarFight));
    described(&mut s);
    assert_eq!(
        s.vm.fight_problem.as_deref().map(|p| &p[..34]),
        Some("Tuba has no Bar Fight moves yet, s")
    );
    // neither the third one without moves nor the other corner's: nothing changes
    let (generation, before) = (s.generation(), s.vm.clone());
    for name in ["OBOE", "TROMBONE", "TUBA"] {
        let fx = s.dispatch(pick(0, name));
        assert!(sent(&fx).is_empty(), "{name}: {fx:?}");
    }
    assert_eq!((s.generation(), &s.vm), (generation, &before));
    s.dispatch(pick(0, "FLUTE"));
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE), "now it is the other one");
    s.dispatch(pick(1, "TRUMPET"));
    assert_eq!(s.vm.fight_problem, None);
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
    // in Boxing all of them can
    s.dispatch(Action::SetGame(Game::Boxing));
    s.dispatch(pick(1, "OBOE"));
    assert_eq!(s.vm.draft.fighters, ["FLUTE".to_string(), "OBOE".to_string()]);
}

/// A request whose pair the game it asks for has no moves for is listed as ever. Where a request says what is wrong with
/// it, it says who is Boxing only; it is no part of the checks made in that game, nor of their count, and N passes over
/// it. In Boxing it is as it always was.
#[test]
fn a_request_without_moves_is_listed_and_not_checked() {
    let (mut s, _) = checking_with(new_fighters(&["TROMBONE"]));
    // Boxing: the list's first pair is being checked, as every pair is
    let fight = "French Horn vs Trombone";
    let listed = s.vm.requests.listed(&s.vm.history);
    let row = s.vm.requests.rows[row_index(&s, fight)].clone();
    assert_eq!(s.vm.health_of(&row), Health::Checking);
    assert_eq!((s.vm.health.done, s.vm.health.total), (0, 8));
    // everybody asks for a Bar Fight, while that boxing check runs: it goes on
    for row in &mut s.vm.requests.rows {
        row.asks.iter_mut().for_each(|a| a.said.push_str(" (bar fight!)"));
    }
    let row = s.vm.requests.rows[row_index(&s, fight)].clone();
    let fx = s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(count(&fx, is_stop_health), 0, "{fx:?}");
    assert_eq!(
        s.vm.requests.listed(&s.vm.history),
        listed,
        "every request is still listed"
    );
    let why = Health::CantMake {
        reason: "Trombone is Boxing only for now.".to_string(),
    };
    assert_eq!(s.vm.health_of(&row), why);
    assert_eq!(
        health::line(&why, ["French horn", "Trombone"]),
        "Can't make \u{b7} Trombone is Boxing only for now."
    );
    assert_eq!(
        s.vm.health_in(&row, Game::Boxing),
        Health::Checking,
        "its boxing check runs"
    );
    assert_eq!((s.vm.health.done, s.vm.health.total), (0, 7), "one fewer to check");
    // every other pair is checked in Bar Fight, then in Boxing; this one in Boxing only
    let mut order = vec![(horn_trombone(), Game::Boxing)];
    let mut fx = s.apply(health_answer(horn_trombone(), 0.5, 0.06));
    while let [(pair, game)] = &checks_in(&fx)[..] {
        order.push((pair.clone(), *game));
        fx = s.apply(health_answer(pair.clone(), 0.5, 0.06));
    }
    assert_eq!(order.len(), 1 + 7 + 7, "{order:?}");
    assert!(!order.contains(&(horn_trombone(), Game::BarFight)), "{order:?}");
    assert_eq!((s.vm.health.done, s.vm.health.total), (7, 7));
    // N takes the first that can be made in this game
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs French Horn"));
    assert_eq!(crate::state::post::next_request(&s.vm), Some(1), "and says so");
    // started by hand, the pair is on the desk with the sentence, and nothing runs for it
    let i = row_index(&s, fight);
    let mut fx = s.dispatch(Action::StartRequest(i));
    fx.extend(described(&mut s));
    assert_eq!(s.vm.draft.fighters, horn_trombone());
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    // in Boxing it is as it is today
    s.dispatch(Action::StartRequestIn(i, Game::Boxing));
    assert_eq!((s.vm.draft.game, s.vm.fight_problem.as_ref()), (Game::Boxing, None));
    assert_eq!(s.vm.health_in(&row, Game::Boxing), Health::Fair { left_share: 0.5 });
}

/// How the desk's own pair stands is said the same way (the Balance row), and the warning that its fights may not fit
/// the story, with its ways round, is not: there are no fights to make anyway.
#[test]
fn a_pair_without_moves_stands_as_boxing_only() {
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    described(&mut s);
    s.dispatch(Action::SetGame(Game::BarFight));
    described(&mut s);
    let why = Health::CantMake {
        reason: "Trombone is Boxing only for now.".to_string(),
    };
    assert_eq!(s.vm.pair_health(), why);
    assert_eq!(crate::screens::recipe::will_not_work(&s.vm), None);
    s.dispatch(pick(1, "TUBA"));
    assert_ne!(s.vm.pair_health(), why);
}

/// A rematch is made in its video's game. When that game has no moves for one of the two (a video of another copy of the
/// app), the pair is on the desk with the sentence and nothing runs for it; a rematch of the pair's boxing video is as
/// ever.
#[test]
fn a_rematch_without_moves_says_so_and_starts_nothing() {
    use crate::model::episodes::EpisodeKey;
    use crate::model::history::FightDetails;
    let mut s = ready_with(new_fighters(&["TROMBONE"]));
    described(&mut s);
    let pair = s.vm.draft.fighters.clone();
    let mut video = |game, seed| {
        let details = FightDetails {
            tempo_bpm: 133.77,
            theme: "big_top".to_string(),
            handicap: Default::default(),
            game,
            dive: None,
        };
        let id = (s.vm.history).record_with(pair.clone(), seed, Some(details), Some("FLUTE".to_string()), 1);
        EpisodeKey::Fight(id)
    };
    let (bar_fight, boxing) = (video(Game::BarFight, 7), video(Game::Boxing, 8));
    let mut fx = s.dispatch(Action::RematchEpisode(bar_fight));
    fx.extend(described(&mut s));
    assert_eq!((s.vm.view, s.vm.draft.game), (View::Desk, Game::BarFight));
    assert_eq!(s.vm.draft.fighters, pair, "the pair is kept");
    assert_eq!(s.vm.fight_problem.as_deref(), Some(SENTENCE));
    assert_eq!(count(&fx, makes_work), 0, "{fx:?}");
    assert_nothing_starts(&mut s);
    let mut fx = s.dispatch(Action::RematchEpisode(boxing));
    fx.extend(described(&mut s));
    assert_eq!((s.vm.draft.game, s.vm.fight_problem.as_ref()), (Game::Boxing, None));
    assert!(count(&fx, makes_work) > 0, "{fx:?}");
}

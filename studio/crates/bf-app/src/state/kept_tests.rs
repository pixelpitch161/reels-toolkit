//! Nothing is lost (`kept.rs`): each game keeps what was found in it for the pair on the desk, and a Bar Fight's page that
//! was changed comes back with "Undo".

use std::time::{Duration, Instant};

use super::tests::*;
use super::*;
use crate::model::desk::RecipeRow;
use crate::model::shortlist::{FilterSpec, Finish};
use crate::model::story::StoryTag;
use crate::seam::{EngineHandle, sample};
use crate::widgets::ribbon::RibbonScale;

/// The commands that work on a fight afresh.
fn starts_over(c: &Command) -> bool {
    is_auto_balance(c) || is_measure(c) || is_start_search(c)
}

fn is_keep(c: &Command) -> bool {
    matches!(c, Command::KeepSearch { .. })
}

/// Fills the fight on the desk with all that can be found for it and marked in it: a handicap set by hand, its numbers,
/// 24 fights whose search stands in `state`, a star, the chips and an ability filter, the owner's captions and a pick with its picture.
fn found(s: &mut AppState, state: SearchState, seed: u64, words: &str) {
    described(s);
    s.dispatch(handicap(0, 1.5, true));
    described(s);
    s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: sample::stats(),
    });
    let list = Shortlist {
        state: SearchState::Searching,
        ..fit_list(24, 9.0)
    };
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: list.clone(),
    });
    match state {
        SearchState::Stopped => drop(s.dispatch(Action::StopSearch)),
        state => drop(s.apply(Event::Shortlist {
            r#gen: s.generation(),
            list: Shortlist { state, ..list },
        })),
    }
    s.dispatch(Action::SetFilters(FilterSpec {
        ability: Some(words.to_string()),
        ..s.vm.filters.clone()
    }));
    s.dispatch(Action::Star(seed));
    s.dispatch(Action::TagFilter(Some(StoryTag::Comeback)));
    s.dispatch(Action::StarredOnly(true));
    s.dispatch(Action::SetCaption {
        platform: Platform::TikTok,
        text: words.to_string(),
    });
    let take = take_of(&s.dispatch(Action::SelectSeed(seed)));
    s.apply(picture(take, sample::story(seed)));
    assert!(
        s.vm.balance.stats.is_some() && s.vm.shortlist.rows.len() == 24,
        "{state:?}"
    );
    assert_ne!(s.vm.ribbon, RibbonScale::DEFAULT);
}

/// The desk shows what it did in `before`. The pictures are drawn again.
fn assert_as_before(s: &AppState, before: &ViewModel, what: &str) {
    let now = ViewModel {
        pictures: before.pictures.clone(),
        status: before.status.clone(),
        ..s.vm.clone()
    };
    assert_eq!(&now, before, "{what}");
}

/// The Mode row turned there and back, twice: each game shows what it did, whole (the view model is compared, so a field
/// nobody thought of is seen here), and nothing is balanced, measured or searched again but a search that ran.
#[test]
fn each_game_keeps_its_own() {
    for state in [SearchState::Stopped, SearchState::Full, SearchState::Searching] {
        let mut s = ready();
        s.dispatch(Action::OpenRow(Some(RecipeRow::Mode)));
        found(&mut s, state, 18433, "FLUTTER TONGUE");
        let boxing = s.vm.clone();
        // a game the pair has not been in yet starts afresh
        s.dispatch(Action::SetGame(Game::BarFight));
        assert_cleared(&s, "the first Bar Fight");
        assert_eq!((s.vm.draft.handicap, s.vm.draft.captions_edited), ([1.0, 1.0], false));
        assert_eq!(
            (s.vm.desk.stars.len(), s.vm.desk.tag, s.vm.desk.starred_only),
            (0, None, false)
        );
        assert_eq!(
            s.vm.filters.ability, None,
            "the other game's move is none of this one's"
        );
        found(&mut s, state, 18437, "Oompah");
        let bar = s.vm.clone();
        for (game, before) in [(Game::Boxing, &boxing), (Game::BarFight, &bar), (Game::Boxing, &boxing)] {
            let mut fx = s.dispatch(Action::SetGame(game));
            let kept: Vec<Command> = sent(&fx).into_iter().filter(is_keep).collect();
            if state == SearchState::Searching {
                assert!(kept.is_empty(), "{kept:?}");
            } else {
                assert!(
                    matches!(&kept[..], [Command::KeepSearch { r#gen, draft, filters, checked }]
                        if *r#gen == s.generation() && draft == &s.vm.draft && filters == &s.vm.filters
                            && *checked == before.shortlist.checked),
                    "{state:?}, {game:?}: {kept:?}"
                );
            }
            fx.extend(described(&mut s));
            assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_measure), 0, "{fx:?}");
            let goes_on = usize::from(state == SearchState::Searching);
            assert_eq!(count(&fx, is_start_search), goes_on, "{state:?}, {game:?}: {fx:?}");
            s.apply(picture(take_of(&fx), sample::story(before.draft.seed.unwrap_or(0))));
            assert_as_before(&s, before, &format!("{state:?}, {game:?}"));
        }
    }
}

/// The tempo moved in one game: the other keeps its handicap, but its fights were other fights, so they are found again.
#[test]
fn a_new_tempo_measures_the_other_game_again() {
    let mut s = ready();
    found(&mut s, SearchState::Stopped, 18433, "FLUTTER TONGUE");
    s.dispatch(Action::SetGame(Game::BarFight));
    s.dispatch(Action::SetBars(30));
    let mut fx = s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!((s.vm.draft.handicap, s.vm.draft.seed), ([1.5, 1.0], None));
    assert!(s.vm.shortlist.rows.is_empty() && s.vm.desk.stars.is_empty());
    fx.extend(described(&mut s));
    assert_eq!(
        (count(&fx, is_measure), count(&fx, is_auto_balance), count(&fx, is_keep)),
        (1, 0, 0),
        "{fx:?}"
    );
}

/// "Also accept 1 lead change" switched on in the other game: the Bar Fights found before were judged by another beat
/// sheet, so their search goes on under the new one, as it does when it is switched on in a Bar Fight.
#[test]
fn another_beat_sheet_searches_again() {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::BarFight));
    found(&mut s, SearchState::Stopped, 18433, "Oompah");
    s.dispatch(Action::SetGame(Game::Boxing));
    s.dispatch(Action::SetFilters(FilterSpec {
        min_lead_changes: 1,
        ..s.vm.filters.clone()
    }));
    let mut fx = s.dispatch(Action::SetGame(Game::BarFight));
    fx.extend(described(&mut s));
    assert_eq!((count(&fx, is_start_search), count(&fx, is_keep)), (1, 0), "{fx:?}");
}

fn page(s: &AppState, cover: f64) -> BarSettings {
    BarSettings {
        cover,
        ..s.vm.draft.bar
    }
}

fn set_page(s: &mut AppState, bar: BarSettings, released: bool) -> Vec<Effect> {
    s.dispatch(Action::SetBarSettings { bar, released })
}

/// A Bar Fight with everything found on its first page, at cover 0.5.
fn bar_fight(state: SearchState) -> AppState {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::BarFight));
    s.dispatch(Action::OpenRow(Some(RecipeRow::Page)));
    found(&mut s, state, 18433, "Oompah");
    s
}

/// A slider dragged and let go of, and "Undo": the page before stands there with its fights, stars, pick and handicap, and
/// nothing starts over. While the new page stands, the desk knows which page "Undo" brings back.
#[test]
fn undo_brings_the_page_back() {
    let mut s = bar_fight(SearchState::Stopped);
    let before = s.vm.clone();
    assert_eq!(before.desk.page_before, None);
    for cover in [0.55, 0.65, 0.8] {
        let bar = page(&s, cover);
        let fx = set_page(&mut s, bar, false);
        assert_eq!(count(&fx, starts_over), 0, "held: {fx:?}");
        assert_eq!(
            s.vm.desk.page_before,
            Some(before.draft.bar),
            "the page the drag began on"
        );
    }
    let bar = page(&s, 0.8);
    let fx = set_page(&mut s, bar, true);
    assert_cleared(&s, "the new page");
    assert!(s.vm.desk.stars.is_empty(), "a star is a fight's");
    assert_eq!(count(&fx, is_measure), 1, "{fx:?}");
    assert_eq!(
        s.vm.draft.captions, before.draft.captions,
        "the captions are the pair's"
    );
    let fx = s.dispatch(Action::UndoPage);
    assert_eq!(count(&fx, starts_over), 0, "{fx:?}");
    assert_eq!((count(&fx, is_keep), count(&fx, is_describe)), (1, 0), "{fx:?}");
    s.apply(picture(take_of(&fx), sample::story(18433)));
    assert_as_before(&s, &before, "undone");
    // nothing more to undo
    let generation = s.generation();
    assert!(s.dispatch(Action::UndoPage).is_empty());
    assert_eq!(s.generation(), generation);
}

/// Another number of balls: the card shows them, so it is drawn again on the way there and on the way back.
#[test]
fn undo_draws_the_card_again() {
    let mut s = bar_fight(SearchState::Searching);
    let bar = BarSettings {
        balls: 1,
        ..s.vm.draft.bar
    };
    let fx = set_page(&mut s, bar, true);
    assert_eq!(count(&fx, is_describe), 1, "{fx:?}");
    let fx = s.dispatch(Action::UndoPage);
    assert_eq!(s.vm.draft.bar, BarSettings::DEFAULT);
    assert_eq!(count(&fx, is_describe), 1, "{fx:?}");
    assert_eq!(
        (count(&fx, is_start_search), count(&fx, is_keep)),
        (1, 0),
        "it goes on: {fx:?}"
    );
}

/// A page set by hand to what it was comes back as with "Undo", whether the slider was only nudged or another page was
/// tried in between. The page left for it is kept as well, so two pages can be compared.
#[test]
fn a_page_set_back_by_hand_is_back() {
    let mut s = bar_fight(SearchState::Full);
    let first = s.vm.clone();
    // nudged and back in one drag
    for (cover, released) in [(0.55, false), (0.5, false), (0.5, true)] {
        let bar = page(&s, cover);
        let fx = set_page(&mut s, bar, released);
        assert_eq!(count(&fx, starts_over), 0, "{fx:?}");
        if released {
            s.apply(picture(take_of(&fx), sample::story(18433)));
        }
    }
    assert_as_before(&s, &first, "nudged");
    // another page, with fights of its own
    let bar = page(&s, 0.8);
    set_page(&mut s, bar, true);
    found(&mut s, SearchState::Full, 18437, "Fanfare");
    let mut second = s.vm.clone();
    assert_eq!(second.desk.page_before, None, "a fight of the new page is picked");
    for (cover, seed) in [(0.5, 18433), (0.8, 18437), (0.5, 18433)] {
        let bar = page(&s, cover);
        let fx = set_page(&mut s, bar, true);
        assert_eq!(count(&fx, starts_over), 0, "{fx:?}");
        s.apply(picture(take_of(&fx), sample::story(seed)));
        let want = if cover == 0.5 { &first } else { &second };
        // the captions are the pair's: those written last
        let want = ViewModel {
            draft: Draft {
                captions: second.draft.captions.clone(),
                ..want.draft.clone()
            },
            ..want.clone()
        };
        assert_as_before(&s, &want, &format!("cover {cover}"));
        second.draft.captions = s.vm.draft.captions.clone();
    }
}

/// A page that nothing was found on yet is not kept, so "Undo" still brings back the one before it; and what was kept goes
/// with the pair, its order, and the first pick on the new page (which only takes the line away).
#[test]
fn undo_is_of_the_last_page_with_fights() {
    let mut s = bar_fight(SearchState::Stopped);
    let first = s.vm.draft.bar;
    for cover in [0.8, 0.2] {
        let bar = page(&s, cover);
        set_page(&mut s, bar, true);
        assert_eq!(s.vm.desk.page_before, Some(first), "{cover}");
    }
    let mut picked = bar_fight(SearchState::Stopped);
    let bar = page(&picked, 0.8);
    set_page(&mut picked, bar, true);
    picked.dispatch(Action::SelectSeed(18433));
    assert_eq!(picked.vm.desk.page_before, None);
    for action in [pick(1, "OBOE"), Action::SwapSides] {
        let mut s = bar_fight(SearchState::Stopped);
        let bar = page(&s, 0.8);
        set_page(&mut s, bar, true);
        s.dispatch(action.clone());
        assert_eq!(s.vm.desk.page_before, None, "{action:?}");
        let bar = s.vm.draft.bar;
        s.dispatch(Action::UndoPage);
        assert_eq!(s.vm.draft.bar, bar, "{action:?}");
    }
    // the first page of a pair, changed before anything was found: nothing to undo
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::BarFight));
    let bar = page(&s, 0.8);
    set_page(&mut s, bar, true);
    assert_eq!(s.vm.desk.page_before, None);
}

/// The app's state on the real engine, as the shell drives it.
struct Desk {
    state: AppState,
    engine: EngineHandle,
}

impl Desk {
    fn send(&self, effects: Vec<Effect>) {
        for command in sent(&effects) {
            // (pictures and sound are none of this test's)
            if !matches!(command, Command::LoadTake { .. } | Command::StopPictures) {
                self.engine.send(command);
            }
        }
    }

    fn press(&mut self, action: Action) {
        let effects = self.state.dispatch(action);
        self.send(effects);
    }

    /// Takes the engine's answers until `done`, 300 s at most.
    fn until(&mut self, what: &str, done: impl Fn(&AppState) -> bool) {
        let end = Instant::now() + Duration::from_secs(300);
        while !done(&self.state) {
            assert!(
                Instant::now() < end,
                "{what}: {} fit of {}, {:?}",
                self.state.vm.shortlist.fits_total,
                self.state.vm.shortlist.checked,
                self.state.vm.shortlist.state
            );
            match self.engine.poll() {
                Some(event) => {
                    let effects = self.state.apply(event);
                    self.send(effects);
                }
                None => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }

    /// Takes the answers that come in the next `ms`.
    fn rest(&mut self, ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            match self.engine.poll() {
                Some(event) => {
                    let effects = self.state.apply(event);
                    self.send(effects);
                }
                None => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }

    fn seeds(&self) -> Vec<u64> {
        self.state.vm.shortlist.rows.iter().map(|r| r.seed).collect()
    }
}

/// With the real engine (V13's minor 1): the search stopped at 40 fights that fit, the Mode turned to Boxing and back, then
/// a filter: the search still stands where it stood, and the list is a part of those fights, never empty and never more.
/// The same for a page changed and undone.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "slow in debug: cargo test -p bf-app --release --lib state::kept_tests"
)]
fn a_stopped_search_stays_stopped() {
    let (engine, root) = crate::engine::test_engine();
    let (state, effects) = AppState::new(settings(), queue(), Vec::new(), 4);
    let mut desk = Desk { state, engine };
    desk.send(effects);
    desk.until("the roster", |s| s.vm.roster.is_some());
    desk.press(pick(0, "TRUMPET"));
    desk.press(pick(1, "TUBA"));
    desk.press(Action::SetGame(Game::BarFight));
    desk.until("its balance", |s| s.vm.balance.running.is_some());
    // (the pair is searched as it stands: an even fight)
    desk.press(Action::StopBalance);
    desk.until("40 fights that fit", |s| s.vm.shortlist.fits_total >= 40);
    desk.press(Action::StopSearch);
    desk.rest(1500);
    let list = desk.state.vm.shortlist.clone();
    assert_eq!(list.state, SearchState::Stopped);
    let all = desk.seeds();
    assert!(all.len() >= 40, "{}", all.len());
    let any = desk.state.vm.filters.clone();
    let comeback = FilterSpec {
        finish: Finish::Comeback,
        ..any.clone()
    };
    let there_and_back: [&dyn Fn(&mut Desk); 2] = [
        &|desk| {
            desk.press(Action::SetGame(Game::Boxing));
            desk.until("boxing", |s| s.vm.balance.running.is_some());
            desk.press(Action::SetGame(Game::BarFight));
        },
        &|desk| {
            let bar = desk.state.vm.draft.bar;
            for (cover, released) in [(0.6, false), (0.7, false), (0.7, true)] {
                desk.press(Action::SetBarSettings {
                    bar: BarSettings { cover, ..bar },
                    released,
                });
            }
            desk.until("the new page", |s| s.vm.balance.running.is_some());
            desk.press(Action::UndoPage);
        },
    ];
    for go in there_and_back {
        go(&mut desk);
        assert_eq!(desk.state.vm.shortlist, list, "at once, from the desk");
        desk.press(Action::SetFilters(comeback.clone()));
        desk.until("the filtered list", |s| s.vm.shortlist.rows.len() < list.rows.len());
        desk.rest(1000);
        let now = &desk.state.vm.shortlist;
        assert_eq!(
            (now.state, now.checked, now.fits_total),
            (SearchState::Stopped, list.checked, list.fits_total)
        );
        let some = desk.seeds();
        assert!(!some.is_empty() && some.iter().all(|s| all.contains(s)), "{some:?}");
        desk.press(Action::SetFilters(any.clone()));
        desk.until("the whole list", |s| s.vm.shortlist.rows.len() == list.rows.len());
        assert_eq!(desk.state.vm.shortlist, list, "and all of them again");
    }
    drop(desk);
    _ = std::fs::remove_dir_all(root);
}

//! The app state's unit tests: they drive `dispatch` and `apply` only.

use std::sync::Arc;

use super::*;
use crate::model::requests::Pair;
use crate::model::shortlist::Finish;
use crate::model::take::{AudioTake, CardPics};
use crate::seam::sample;

pub(super) fn settings() -> Settings {
    Settings {
        output_folder: PathBuf::from("Videos").join("BALLFIGHT"),
        workers: 7,
        encode: crate::model::EncodeChoice::Best,
        search_stop: crate::model::SearchStop::Fits1000,
        frame_rate: crate::model::FrameRate::Fps30,
        rematch_text: true,
        intro: Default::default(),
        number_size: 100,
    }
}

pub(super) fn queue() -> Queue {
    Queue {
        jobs: Vec::new(),
        paused: false,
        next_id: 1,
    }
}

/// The commands among `effects`, in order.
pub(super) fn sent(effects: &[Effect]) -> Vec<Command> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Send(c) => Some(c.clone()),
            _ => None,
        })
        .collect()
}

/// The player commands among `effects`, in order.
pub(super) fn played(effects: &[Effect]) -> Vec<&PlayerCmd> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Player(p) => Some(p),
            _ => None,
        })
        .collect()
}

pub(super) fn count(effects: &[Effect], what: fn(&Command) -> bool) -> usize {
    sent(effects).iter().filter(|c| what(c)).count()
}

pub(super) fn is_measure(c: &Command) -> bool {
    matches!(c, Command::Measure { .. })
}

pub(super) fn is_auto_balance(c: &Command) -> bool {
    matches!(c, Command::AutoBalance { .. })
}

pub(super) fn is_start_search(c: &Command) -> bool {
    matches!(c, Command::StartSearch { .. })
}

pub(super) fn is_describe(c: &Command) -> bool {
    matches!(c, Command::DescribeFight { .. })
}

/// A new app that has its roster: FLUTE vs TROMBONE, generation 1, as the app opens (the pair waits).
pub(super) fn opened() -> AppState {
    let (mut s, _) = AppState::new(settings(), queue(), Vec::new(), 8);
    s.apply(Event::Roster(sample::roster()));
    s
}

/// `opened`, with the pair taken as one the owner picked: its work starts by itself.
pub(super) fn ready() -> AppState {
    let mut s = opened();
    s.vm.waiting = false;
    s
}

pub(super) fn go(s: &mut AppState, view: View) -> Vec<Effect> {
    s.dispatch(Action::Go(view))
}

pub(super) fn handicap(side: usize, value: f64, released: bool) -> Action {
    Action::SetHandicap { side, value, released }
}

pub(super) fn pick(side: usize, name: &str) -> Action {
    Action::PickFighter {
        side,
        name: name.to_string(),
    }
}

pub(super) fn fight_info(generation: Gen, captions: CaptionTexts) -> Event {
    Event::FightInfo {
        r#gen: generation,
        pair_rules: vec!["A live lance knocks a risen cobra flat.".to_string()],
        captions,
        title_card: None,
        problem: None,
        music: None,
    }
}

pub(super) fn sample_list() -> Shortlist {
    Shortlist {
        rows: sample::stories(),
        fits_total: 212,
        checked: 18_240,
        state: SearchState::Searching,
        workers: 7,
    }
}

pub(super) fn story_with(seed: u64, t_fight: f64, winner: Option<usize>) -> StoryView {
    StoryView {
        t_fight,
        winner,
        ..sample::story(seed)
    }
}

pub(super) fn picture(take: TakeId, story: StoryView) -> Event {
    Event::TakePicture {
        take,
        story,
        frames: sample::frames([[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]]),
    }
}

pub(super) fn quiet() -> AudioTake {
    AudioTake {
        samples: Arc::from(vec![[0.0f32; 2]; 4]),
        stems: Vec::new(),
    }
}

/// The take number the last `LoadTake` among `effects` asked for.
pub(super) fn take_of(effects: &[Effect]) -> TakeId {
    sent(effects)
        .iter()
        .rev()
        .find_map(|c| match c {
            Command::LoadTake { take, .. } => Some(*take),
            _ => None,
        })
        .expect("a LoadTake")
}

#[test]
fn starts_by_asking_for_the_roster() {
    let (s, fx) = AppState::new(settings(), queue(), Vec::new(), 8);
    assert_eq!(s.vm.view, View::Desk, "the app starts on the desk");
    assert_eq!(
        sent(&fx),
        vec![
            Command::LoadRoster,
            Command::CheckTools,
            Command::CheckFolder {
                root: settings().output_folder,
                name: String::new(),
            },
        ]
    );
    assert_eq!(fx.len(), 3);
    assert_eq!(s.generation(), 0);
}

#[test]
fn the_roster_sets_the_starting_pair() {
    let (mut s, _) = AppState::new(settings(), queue(), Vec::new(), 8);
    let fx = s.apply(Event::Roster(sample::roster()));
    let d = &s.vm.draft;
    assert_eq!(d.fighters, ["FLUTE".to_string(), "TROMBONE".to_string()]);
    assert_eq!(d.theme, "big_top");
    assert_eq!(d.bars, 34);
    assert_eq!(d.handicap, [1.0, 1.0]);
    assert_eq!(d.seed, None);
    assert_eq!(d.chord_loop, 0);
    assert_eq!(d.music_seed, 1);
    assert_eq!(d.bass, Some(1));
    assert_eq!(s.generation(), 1);
    assert_eq!(count(&fx, is_describe), 1);
    // The starting pair's folder is checked (Task 12).
    assert!(
        matches!(&sent(&fx)[..], [Command::DescribeFight { r#gen: 1, draft, .. }, Command::CheckFolder { name, .. }]
        if draft == &s.vm.draft && name == "flute_vs_trombone")
    );
    assert_eq!(s.vm.status, "Flute vs Trombone, not balanced yet");
}

#[test]
fn picking_the_other_corners_fighter_swaps() {
    let mut s = ready();
    s.dispatch(handicap(0, 2.0, false));
    s.dispatch(handicap(1, 0.4, false));
    s.dispatch(pick(0, "TROMBONE"));
    let d = &s.vm.draft;
    assert_eq!(d.fighters, ["TROMBONE".to_string(), "FLUTE".to_string()]);
    assert_eq!(d.handicap, [0.4, 2.0]);
    assert_eq!(d.bass, Some(0));
}

#[test]
fn a_new_fighter_resets_the_handicap_and_the_base() {
    let mut s = ready();
    s.dispatch(handicap(0, 2.0, false));
    // No event in this task opens a fight file, so the base is set by hand.
    s.vm.draft.base = Some("format = 1".to_string());
    s.dispatch(Action::SetCaption {
        platform: Platform::Shorts,
        text: "Mine".to_string(),
    });
    assert!(s.vm.draft.captions_edited);
    let fx = s.dispatch(pick(1, "PIANO"));
    let d = &s.vm.draft;
    assert_eq!(d.fighters, ["FLUTE".to_string(), "PIANO".to_string()]);
    assert_eq!(d.handicap, [1.0, 1.0]);
    assert_eq!(d.base, None);
    assert!(!d.captions_edited);
    assert_eq!(d.bass, None, "neither FLUTE nor PIANO can play bass");
    assert_eq!(count(&fx, is_describe), 1);
    // Picking the fighter already in that corner changes nothing.
    let generation = s.generation();
    assert!(s.dispatch(pick(1, "PIANO")).is_empty());
    assert_eq!(s.generation(), generation);
}

#[test]
fn every_fight_input_starts_a_new_generation() {
    let actions = [
        pick(0, "OBOE"),
        Action::SwapSides,
        Action::SetBars(30),
        handicap(1, 0.7, false),
    ];
    for action in actions {
        let mut s = ready();
        go(&mut s, View::Desk);
        s.apply(Event::Shortlist {
            r#gen: s.generation(),
            list: sample_list(),
        });
        s.dispatch(Action::SelectSeed(18433));
        s.apply(Event::Measured {
            r#gen: s.generation(),
            stats: sample::stats(),
        });
        assert!(s.vm.balance.stats.is_some());
        go(&mut s, View::Desk);
        let before = s.generation();
        let fx = s.dispatch(action.clone());
        assert_eq!(s.generation(), before + 1, "{action:?}");
        assert_eq!(s.vm.draft.seed, None, "{action:?}");
        assert!(s.vm.shortlist.rows.is_empty(), "{action:?}");
        assert_eq!(s.vm.shortlist.state, SearchState::Idle, "{action:?}");
        assert_eq!(s.vm.balance.stats, None, "{action:?}");
        assert_eq!(s.vm.take, TakeView::default(), "{action:?}");
        assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1, "{action:?}");
        assert_eq!(count(&fx, is_start_search), 0, "{action:?}: not on Seeds");
        assert_eq!(played(&fx).len(), 1, "{action:?}");
        let fighters_changed = !matches!(action, Action::SetBars(_) | Action::SetHandicap { .. });
        assert_eq!(count(&fx, is_describe), usize::from(fighters_changed), "{action:?}");
    }
}

#[test]
fn music_settings_keep_the_generation() {
    let mut s = ready();
    let before = s.generation();
    for action in [
        Action::SetTheme("big_top".to_string()),
        Action::SetBass(1),
        Action::SetChordLoop(1),
    ] {
        let fx = s.dispatch(action.clone());
        assert_eq!(s.generation(), before, "{action:?}");
        assert!(sent(&fx).is_empty(), "{action:?}");
    }
    assert_eq!(s.vm.draft.chord_loop, 1);

    // With a seed chosen, a music setting asks for a new take of the same seed.
    s.dispatch(Action::SelectSeed(18433));
    let fx = s.dispatch(Action::SetChordLoop(0));
    assert_eq!(s.generation(), before);
    assert_eq!(s.vm.draft.seed, Some(18433));
    assert!(matches!(
        &sent(&fx)[..],
        [Command::LoadTake { take: 2, draft, .. }] if draft.seed == Some(18433) && draft.chord_loop == 0
    ));
}

/// A fighter's tuning: its level is kept in -6 to +6 dB at the nearest half dB and its two sliders at one step each
/// way, the usual tuning is not held, and with a seed chosen a change asks for a new take of the same seed.
#[test]
fn a_fighters_tuning_is_kept_in_range_and_asks_for_a_take() {
    let mut s = ready();
    let set = |side, level, showy, busy| Action::SetTuning {
        side,
        level,
        showy,
        busy,
        hits: 0.0,
        limit: 2,
    };
    let name = s.vm.draft.fighters[1].clone();
    s.dispatch(set(1, 2.3, 5, -5));
    let t = s.vm.tuning(1);
    assert_eq!(
        (t.fighter.as_str(), t.level, t.showy, t.busy),
        (name.as_str(), 2.5, 1, -1)
    );
    s.dispatch(set(1, -9.0, 0, 0));
    assert_eq!(s.vm.tuning(1).level, -6.0);
    assert_eq!(s.vm.draft.tuning.len(), 1, "one row a fighter");
    assert!(s.vm.tuning(0).is_usual(), "the other fighter is untouched");
    s.dispatch(set(1, f64::NAN, 1, 1));
    assert_eq!(s.vm.tuning(1).level, -6.0, "not a number changes nothing");
    s.dispatch(set(2, 1.0, 0, 0));
    assert_eq!(s.vm.draft.tuning.len(), 1, "there is no third corner");
    s.dispatch(set(1, 0.2, 0, 0));
    assert!(s.vm.draft.tuning.is_empty(), "the usual tuning is not held");
    s.dispatch(Action::SelectSeed(18433));
    let fx = s.dispatch(set(0, 0.0, 1, 0));
    assert!(matches!(
        &sent(&fx)[..],
        [Command::LoadTake { draft, .. }] if draft.seed == Some(18433) && draft.tuning.len() == 1
    ));
    let fx = s.dispatch(set(0, 0.0, 1, 0));
    assert!(sent(&fx).is_empty(), "the same tuning again asks for nothing");
}

/// A fighter's backing hits' level is kept in -6 to +6 dB at the nearest half dB, and a note limit that is not one
/// of the four is the usual one. The switch off is held, on is not.
#[test]
fn set_tuning_keeps_hits_and_limit_in_range() {
    let mut s = ready();
    let set = |hits, limit| Action::SetTuning {
        side: 0,
        level: 0.0,
        showy: 0,
        busy: 0,
        hits,
        limit,
    };
    s.dispatch(set(7.0, 4));
    assert_eq!((s.vm.tuning(0).hits, s.vm.tuning(0).limit), (6.0, 4));
    s.dispatch(set(3.3, 3));
    assert_eq!((s.vm.tuning(0).hits, s.vm.tuning(0).limit), (3.5, 2));
    s.dispatch(set(f64::NAN, 8));
    assert_eq!(s.vm.tuning(0).hits, 3.5, "not a number changes nothing");
    s.dispatch(set(0.0, 2));
    assert!(s.vm.draft.tuning.is_empty(), "the usual tuning is not held");
    assert!(s.vm.backing_hits());
    s.dispatch(Action::SetBackingHits(false));
    assert_eq!(s.vm.draft.backing_hits, Some(false));
    s.dispatch(Action::SetBackingHits(true));
    assert_eq!(s.vm.draft.backing_hits, None);
}

/// The Band slider, let go of: the level is kept in -6 to +6 dB at the nearest half dB (0 is the usual mix, held as
/// none), and with a seed chosen it asks for a new take of the same seed, as any music setting does.
#[test]
fn the_band_level_is_kept_in_range_and_asks_for_a_take() {
    let mut s = ready();
    let before = s.generation();
    for (level, held) in [
        (2.3, Some(2.5)),
        (-1.2, Some(-1.0)),
        (9.0, Some(6.0)),
        (-9.0, Some(-6.0)),
        (0.2, None),
    ] {
        s.dispatch(Action::SetBandLevel(level));
        assert_eq!(s.vm.draft.band_level, held, "{level}");
    }
    s.dispatch(Action::SetBandLevel(f64::NAN));
    assert_eq!(s.vm.draft.band_level, None, "not a number changes nothing");
    s.dispatch(Action::SelectSeed(18433));
    let fx = s.dispatch(Action::SetBandLevel(3.0));
    assert_eq!(s.generation(), before);
    assert!(matches!(
        &sent(&fx)[..],
        [Command::LoadTake { take: 2, draft, .. }] if draft.seed == Some(18433) && draft.band_level == Some(3.0)
    ));
    let fx = s.dispatch(Action::SetBandLevel(3.0));
    assert!(sent(&fx).is_empty(), "the same level again asks for nothing");
}

#[test]
fn notes_that_are_a_weapon_feed_the_fight() {
    let mut s = ready();
    s.dispatch(pick(1, "PIANO"));
    let before = s.generation();
    s.dispatch(Action::SetChordLoop(1));
    assert_eq!(s.generation(), before + 1);
    assert_eq!(s.vm.draft.chord_loop, 1);
}

#[test]
fn late_results_are_dropped() {
    let mut s = ready();
    go(&mut s, View::Desk);
    let first = take_of(&s.dispatch(Action::SelectSeed(20418)));
    let second = take_of(&s.dispatch(Action::SelectSeed(7731)));
    assert_ne!(first, second);
    let old_take = [
        picture(first, sample::story(20418)),
        Event::TakeSound {
            take: first,
            audio: quiet(),
            music: sample::music(),
        },
        Event::TakeFailed {
            take: first,
            problem: "Too late.".to_string(),
        },
    ];
    for event in old_take {
        let before = s.vm.clone();
        let shown = format!("{event:?}");
        let fx = s.apply(event);
        assert_eq!(s.vm, before, "{shown}");
        assert!(fx.is_empty(), "{shown}");
    }

    let old = s.generation();
    s.dispatch(Action::SwapSides);
    assert_ne!(s.generation(), old);
    s.dispatch(Action::AutoBalance);
    let old_fight = [
        fight_info(old, sample::captions()),
        Event::BalanceProgress {
            r#gen: old,
            done: 3,
            total: 29,
        },
        Event::Balanced {
            r#gen: old,
            handicap: [2.0, 0.4],
            stats: sample::stats(),
        },
        Event::Measured {
            r#gen: old,
            stats: sample::stats(),
        },
        Event::Shortlist {
            r#gen: old,
            list: sample_list(),
        },
    ];
    for event in old_fight {
        let before = s.vm.clone();
        let shown = format!("{event:?}");
        let fx = s.apply(event);
        assert_eq!(s.vm, before, "{shown}");
        assert!(fx.is_empty(), "{shown}");
    }
    // After the swap, the second seed's take is late too.
    for event in [
        picture(second, sample::story(7731)),
        Event::TakeSound {
            take: second,
            audio: quiet(),
            music: sample::music(),
        },
        Event::TakeFailed {
            take: second,
            problem: "Too late.".to_string(),
        },
    ] {
        let before = s.vm.clone();
        let shown = format!("{event:?}");
        let fx = s.apply(event);
        assert_eq!(s.vm, before, "{shown}");
        assert!(fx.is_empty(), "{shown}");
    }
}

#[test]
fn releasing_the_handicap_measures() {
    let mut s = ready();
    let fx = s.dispatch(handicap(0, 2.004, false));
    assert!(sent(&fx).is_empty());
    assert_eq!(s.vm.draft.handicap, [2.0, 1.0]);
    let fx = s.dispatch(handicap(0, 2.0, true));
    assert_eq!(sent(&fx).len(), 1);
    assert!(matches!(&sent(&fx)[0], Command::Measure { r#gen, .. } if *r#gen == s.generation()));
    s.dispatch(handicap(1, 99.0, false));
    assert_eq!(s.vm.draft.handicap, [2.0, 12.0]);
    s.dispatch(handicap(1, 0.0, false));
    assert_eq!(s.vm.draft.handicap, [2.0, 0.05]);

    let fx = s.dispatch(Action::ResetHandicap);
    assert_eq!(s.vm.draft.handicap, [1.0, 1.0]);
    assert_eq!(count(&fx, is_measure), 1);
    assert!(matches!(&sent(&fx)[..], [Command::Measure { r#gen, draft }]
        if *r#gen == s.generation() && draft.handicap == [1.0, 1.0]));
}

/// The engine runs a balance or a measurement, not both: a newer one stops the other, which then never answers. So a
/// measurement asked for while a balance runs ends the balance on the desk too (else it would say "Balancing" for good).
#[test]
fn a_measurement_takes_the_place_of_a_running_balance() {
    let mut s = ready();
    s.dispatch(Action::AutoBalance);
    assert!(s.vm.balance.running.is_some());
    // the same handicap again: the same fight, so nothing else ends the balance
    let fx = s.dispatch(handicap(0, s.vm.draft.handicap[0], true));
    assert_eq!(count(&fx, is_measure), 1);
    assert_eq!(s.vm.balance.running, None);
    s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: sample::stats(),
    });
    assert_eq!((s.vm.balance.running, s.vm.balance.stats.is_some()), (None, true));
}

#[test]
fn the_new_views_open_from_the_toolbar_actions() {
    let mut s = ready();
    for view in [View::Autopilot, View::Review, View::Desk, View::Review, View::Autopilot] {
        let fx = go(&mut s, view);
        assert_eq!(s.vm.view, view);
        assert_eq!(count(&fx, is_fight_work), 0, "{view:?}: {fx:?}");
        let run_work = |c: &Command| {
            matches!(
                c,
                Command::FindFights { .. } | Command::WallTakes { .. } | Command::Enqueue { .. }
            )
        };
        assert_eq!(count(&fx, run_work), 0, "{view:?}: {fx:?}");
    }
    assert_eq!(s.vm.review.pair, None, "no run, so no pair on the wall");
    assert_eq!(s.vm.autopilot.book.run, None);
}

#[test]
fn opening_a_view_starts_no_work() {
    let mut s = ready();
    for view in [View::Episodes, View::Settings, View::Desk] {
        assert_eq!(count(&go(&mut s, view), is_fight_work), 0, "{view:?}");
    }
    assert_eq!(s.vm.view, View::Desk);
    // The description starts the balance, once; opening the desk or a recipe row adds nothing.
    assert_eq!(count(&described(&mut s), is_auto_balance), 1);
    assert_eq!(count(&go(&mut s, View::Desk), is_fight_work), 0);
    for game in crate::model::draft::GAMES {
        for &row in crate::model::desk::RecipeRow::rows(game) {
            assert_eq!(
                count(&s.dispatch(Action::OpenRow(Some(row))), is_fight_work),
                0,
                "{row:?}"
            );
        }
    }

    // With numbers already there, the description starts the search instead.
    let mut s = ready();
    s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: sample::stats(),
    });
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_measure), 0, "{fx:?}");
    assert_eq!(count(&fx, is_start_search), 1, "{fx:?}");
}

#[test]
fn a_balanced_handicap_keeps_its_numbers() {
    let mut s = ready();
    described(&mut s);
    let old = s.generation();
    s.apply(Event::BalanceProgress {
        r#gen: old,
        done: 9,
        total: 29,
    });
    assert_eq!(s.vm.balance.running, Some((9, 29)));
    let fx = s.apply(Event::Balanced {
        r#gen: old,
        handicap: [2.0, 0.4],
        stats: sample::stats(),
    });
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4]);
    assert_eq!(s.generation(), old + 1);
    assert_eq!(s.vm.balance.stats, Some(sample::stats()));
    assert_eq!(s.vm.balance.running, None);
    assert!(
        matches!(&sent(&fx)[..], [Command::StartSearch { r#gen, .. }] if *r#gen == old + 1),
        "a finished balance is not stopped, and its numbers start the search: {fx:?}"
    );
    assert_eq!(s.vm.status, "Searching on 7 cores");
    s.dispatch(Action::StopSearch);
    assert_eq!(s.vm.status, "Balanced on 3,000 fights in 1.4 s");

    // The numbers belong to the new generation: a measurement for the old one is late.
    let before = s.vm.clone();
    s.apply(Event::Measured {
        r#gen: old,
        stats: BalanceStats {
            win_share: 0.9,
            ..sample::stats()
        },
    });
    assert_eq!(s.vm, before);

    // The same handicap keeps the generation.
    let mut s = ready();
    described(&mut s);
    let generation = s.generation();
    s.apply(Event::Balanced {
        r#gen: generation,
        handicap: [1.0, 1.0],
        stats: sample::stats(),
    });
    assert_eq!(s.generation(), generation);
    assert_eq!(s.vm.balance.stats, Some(sample::stats()));
}

#[test]
fn a_stopped_balance_ignores_what_was_on_its_way() {
    let mut s = ready();
    described(&mut s);
    let fx = s.dispatch(Action::StopBalance);
    assert!(matches!(
        &sent(&fx)[..],
        [Command::StopBalance, Command::StartSearch { .. }]
    ));
    assert_eq!(s.vm.balance.running, None);
    let before = s.vm.clone();
    for event in [
        Event::BalanceProgress {
            r#gen: s.generation(),
            done: 10,
            total: 29,
        },
        Event::Balanced {
            r#gen: s.generation(),
            handicap: [2.0, 0.4],
            stats: sample::stats(),
        },
    ] {
        assert!(s.apply(event).is_empty());
        assert_eq!(s.vm, before);
    }
}

#[test]
fn a_failed_balance_ends_on_screen() {
    let text = "The balance could not finish: a fight broke off.";
    // A balance run that fails: nothing runs, the reason is a notice, and nothing retries by itself.
    let mut s = ready();
    described(&mut s);
    assert!(s.vm.balance.running.is_some());
    let fx = s.apply(Event::BalanceFailed {
        r#gen: s.generation(),
        text: text.to_string(),
    });
    assert!(fx.is_empty(), "{fx:?}");
    assert_eq!(s.vm.balance.running, None);
    assert_eq!(s.vm.balance.stats, None);
    assert_eq!(s.vm.notices, vec![Notice { text: text.to_string() }]);
    go(&mut s, View::Desk);
    assert!(sent(&go(&mut s, View::Desk)).is_empty(), "no retry loop");
    // The button still starts one by hand.
    assert_eq!(count(&s.dispatch(Action::AutoBalance), is_auto_balance), 1);

    // A measurement that fails ends the same way.
    let mut s = ready();
    described(&mut s);
    assert_eq!(count(&s.dispatch(handicap(0, 2.0, true)), is_measure), 1);
    s.apply(Event::BalanceFailed {
        r#gen: s.generation(),
        text: text.to_string(),
    });
    go(&mut s, View::Desk);
    assert!(sent(&go(&mut s, View::Desk)).is_empty(), "no retry loop");
    assert_eq!(s.vm.notices.len(), 1);

    // A failure of another generation changes nothing.
    let mut s = ready();
    described(&mut s);
    let before = s.vm.clone();
    assert!(
        s.apply(Event::BalanceFailed {
            r#gen: s.generation() + 1,
            text: text.to_string(),
        })
        .is_empty()
    );
    assert_eq!(s.vm, before);
}

#[test]
fn numbers_start_one_search() {
    let mut s = ready();
    described(&mut s);
    let fx = s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [1.0, 1.0],
        stats: sample::stats(),
    });
    assert_eq!(count(&fx, is_start_search), 1);
    assert_eq!(sent(&fx).len(), 1);
    assert!(matches!(&sent(&fx)[0], Command::StartSearch { r#gen, filters, .. }
        if *r#gen == s.generation() && *filters == FilterSpec::default()));
    assert_eq!(s.vm.shortlist.state, SearchState::Searching);
    assert_eq!(s.vm.status, "Searching on 7 cores");
    assert!(sent(&go(&mut s, View::Desk)).is_empty());
    go(&mut s, View::Desk);
    assert!(sent(&go(&mut s, View::Desk)).is_empty());

    // The shortlist arrives; stopping and going on.
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: sample_list(),
    });
    assert_eq!(s.vm.shortlist, sample_list());
    let fx = s.dispatch(Action::StopSearch);
    assert!(matches!(&sent(&fx)[..], [Command::StopSearch]));
    assert_eq!(s.vm.shortlist.state, SearchState::Stopped);
    let fx = s.dispatch(Action::SearchOn);
    assert_eq!(count(&fx, is_start_search), 1);
    assert_eq!(s.vm.shortlist.state, SearchState::Searching);
}

#[test]
fn a_new_fight_restarts_the_search_on_any_view() {
    for view in [View::Desk, View::Episodes, View::Settings] {
        let mut s = ready();
        described(&mut s);
        go(&mut s, view);
        let old = s.generation();
        let fx = s.apply(Event::Balanced {
            r#gen: old,
            handicap: [2.0, 0.4],
            stats: sample::stats(),
        });
        let searches: Vec<Command> = sent(&fx).into_iter().filter(is_start_search).collect();
        assert!(
            matches!(&searches[..], [Command::StartSearch { r#gen, draft, .. }]
                if *r#gen == old + 1 && draft.handicap == [2.0, 0.4]),
            "{view:?}: {fx:?}"
        );
        assert_eq!(s.vm.shortlist.state, SearchState::Searching);
        assert_eq!(count(&go(&mut s, View::Desk), is_start_search), 0, "once");
    }
}

#[test]
fn choosing_a_seed_asks_for_its_take() {
    let mut s = ready();
    go(&mut s, View::Desk);
    let fx = s.dispatch(Action::SelectSeed(18433));
    assert_eq!(s.vm.draft.seed, Some(18433));
    assert!(s.vm.take.loading);
    // The output folder is checked again for the new seed (Task 12).
    assert!(
        matches!(&sent(&fx)[..], [Command::LoadTake { take: 1, draft, .. }, Command::CheckFolder { .. }]
        if draft.seed == Some(18433))
    );
    let fx = s.dispatch(Action::SelectSeed(20418));
    assert!(
        matches!(&sent(&fx)[..], [Command::LoadTake { take: 2, draft, .. }, Command::CheckFolder { .. }]
        if draft.seed == Some(20418))
    );
}

#[test]
fn the_picture_starts_at_fight() {
    // On the desk the picked fight plays at once; a take asked while Episodes or Settings shows waits paused.
    for (view, autoplay) in [(View::Desk, true), (View::Episodes, false)] {
        let mut s = ready();
        if view == View::Desk {
            searching(&mut s);
        }
        go(&mut s, view);
        let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
        let fx = s.apply(picture(take, story_with(18433, 3.6, Some(1))));
        match &played(&fx)[..] {
            [
                PlayerCmd::Load {
                    take: t,
                    start,
                    autoplay: a,
                    ..
                },
            ] => {
                assert_eq!(*t, take);
                assert_eq!(*start, 108);
                assert_eq!(*a, autoplay, "{view:?}");
            }
            other => panic!("expected one Load, got {other:?}"),
        }
        assert!(!s.vm.take.loading);
        assert_eq!(s.vm.take.story.as_ref().map(|t| t.seed), Some(18433));
        let status = if view == View::Desk {
            "Searching on 7 cores"
        } else {
            "Seed 18433 is ready"
        };
        assert_eq!(s.vm.status, status, "the search outranks the seed");

        let fx = s.apply(Event::TakeSound {
            take,
            audio: quiet(),
            music: sample::music(),
        });
        assert!(matches!(&played(&fx)[..], [PlayerCmd::Sound { take: t, .. }] if *t == take));
        assert_eq!(s.vm.take.music, Some(sample::music()));
    }
}

#[test]
fn a_failed_take_says_why() {
    let mut s = ready();
    let take = take_of(&s.dispatch(Action::SelectSeed(613)));
    let fx = s.apply(Event::TakeFailed {
        take,
        problem: "Seed 613 has no K.O. before 58 s.".to_string(),
    });
    assert_eq!(s.vm.take.problem.as_deref(), Some("Seed 613 has no K.O. before 58 s."));
    assert!(!s.vm.take.loading);
    assert_eq!(s.vm.status, "Seed 613 has no K.O. before 58 s.");
    assert!(matches!(&played(&fx)[..], [PlayerCmd::Clear]), "no title card yet");
}

/// TROMBONE vs HORN in the brass trailer theme: every fit's quiet ending fails the same check. Once each fight on
/// the shortlist has failed it, the next-fit offer runs out and the words say the theme is the trouble; new
/// music forgets what failed.
#[test]
fn every_fit_failing_the_same_check_says_try_another_theme() {
    let mut s = ready();
    let mut list = sample_list();
    list.rows.truncate(2);
    list.rows.iter_mut().for_each(|r| r.fits = true);
    let [a, b] = [list.rows[0].seed, list.rows[1].seed];
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list,
    });
    let mut failing = sample::music();
    failing.checks[0].pass = false;
    let fail = |s: &mut AppState, seed: u64| {
        let take = take_of(&s.dispatch(Action::SelectSeed(seed)));
        s.apply(Event::TakeSound {
            take,
            audio: quiet(),
            music: failing.clone(),
        });
    };
    fail(&mut s, a);
    assert_eq!(s.vm.next_fit(), Some(b));
    assert_eq!(s.vm.theme_way_out(), None);
    fail(&mut s, b);
    assert_eq!(s.vm.next_fit(), None, "both fits failed");
    let words = "Every fight found so far fails the check \"Loudness\" with this theme. Try another theme.";
    assert_eq!(s.vm.theme_way_out().as_deref(), Some(words));
    assert!(
        s.vm.failed_take_words()
            .is_some_and(|w| w.ends_with("Every fight found so far fails it with this theme. Try another theme.")),
        "{:?}",
        s.vm.failed_take_words()
    );
    // other music (here another chord loop; another theme the same) forgets what failed
    s.dispatch(Action::SetChordLoop(1));
    assert!(s.vm.failed_fits.is_empty());
    assert_eq!(s.vm.theme_way_out(), None);
}

#[test]
fn a_seed_with_no_winner_cannot_be_used() {
    let mut s = ready();
    go(&mut s, View::Desk);
    s.dispatch(Action::UseSeed);
    assert_eq!(s.vm.desk.open, None, "no take yet");
    let take = take_of(&s.dispatch(Action::SelectSeed(902)));
    s.apply(picture(take, story_with(902, 3.6, None)));
    s.dispatch(Action::UseSeed);
    assert_eq!(s.vm.desk.open, None);
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, story_with(18433, 3.6, Some(1))));
    s.dispatch(Action::UseSeed);
    assert_eq!(
        s.vm.desk.open,
        Some(crate::model::desk::RecipeRow::Music),
        "the Music row opens"
    );
    assert_eq!(s.vm.view, View::Desk);
}

#[test]
fn drafted_captions_arrive_until_edited() {
    let mut s = ready();
    s.apply(fight_info(s.generation(), sample::captions()));
    assert_eq!(s.vm.draft.captions, sample::captions());
    assert_eq!(
        s.vm.pair_rules,
        vec!["A live lance knocks a risen cobra flat.".to_string()]
    );
    s.dispatch(Action::SetCaption {
        platform: Platform::Shorts,
        text: "Mine".to_string(),
    });
    assert!(s.vm.draft.captions_edited);
    s.dispatch(Action::SetBars(30));
    let drafted = CaptionTexts {
        instagram: "Other".to_string(),
        tiktok: "Other".to_string(),
        shorts: "Other".to_string(),
    };
    s.apply(fight_info(s.generation(), drafted.clone()));
    assert_eq!(s.vm.draft.captions.shorts, "Mine");
    assert_eq!(s.vm.draft.captions.instagram, sample::captions().instagram);

    // A new fighter forgets the edit, so the next drafted captions arrive.
    s.dispatch(pick(0, "OBOE"));
    s.apply(fight_info(s.generation(), drafted.clone()));
    assert_eq!(s.vm.draft.captions, drafted);
}

#[test]
fn a_description_is_of_the_fighters() {
    // The fighters were described for generation 1; dragging a handicap starts generation 2, and the
    // description is still of these two fighters, so it is not dropped.
    let mut s = ready();
    s.dispatch(handicap(0, 2.0, false));
    assert_eq!(s.generation(), 2);
    s.apply(fight_info(1, sample::captions()));
    assert_eq!(s.vm.draft.captions, sample::captions());
    assert_eq!(s.vm.pair_rules.len(), 1);
}

#[test]
fn the_caption_line_is_shared() {
    let mut s = ready();
    s.apply(fight_info(s.generation(), sample::captions()));
    s.dispatch(Action::SetCaption {
        platform: Platform::TikTok,
        text: "New line\n#fyp".to_string(),
    });
    let c = &s.vm.draft.captions;
    assert_eq!(c.tiktok, "New line\n#fyp");
    let (_, tags) = sample::captions()
        .instagram
        .split_once('\n')
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .unwrap();
    assert_eq!(c.instagram, format!("New line\n{tags}"));
    assert_eq!(c.shorts, sample::captions().shorts);

    s.dispatch(Action::SetCaption {
        platform: Platform::Instagram,
        text: "Other line\n#ig".to_string(),
    });
    assert_eq!(s.vm.draft.captions.tiktok, "Other line\n#fyp");
}

#[test]
fn filters_are_kept_in_bounds_and_sent() {
    let mut s = ready();
    let spec = FilterSpec {
        ko: (60.0, 20.0),
        finish: Finish::Close,
        ..FilterSpec::default()
    };
    let fx = s.dispatch(Action::SetFilters(spec));
    assert_eq!(s.vm.filters.ko, (30.0, 58.0));
    assert_eq!(s.vm.filters.finish, Finish::Close);
    assert!(matches!(&sent(&fx)[..], [Command::SetFilters { r#gen, filters }]
        if *r#gen == s.generation() && *filters == s.vm.filters));
    let fx = s.dispatch(Action::SetFilters(FilterSpec {
        ko: (52.0, 50.0),
        ..FilterSpec::default()
    }));
    assert_eq!(s.vm.filters.ko, (50.0, 52.0));
    assert_eq!(sent(&fx).len(), 1);
}

#[test]
fn a_fight_problem_holds_every_request() {
    let mut s = ready();
    s.apply(Event::FightInfo {
        r#gen: s.generation(),
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: Some("These two cannot fight yet.".to_string()),
        music: None,
    });
    assert_eq!(s.vm.fight_problem.as_deref(), Some("These two cannot fight yet."));
    assert_eq!(s.vm.status, "These two cannot fight yet.");
    assert!(sent(&go(&mut s, View::Desk)).is_empty());
    assert!(sent(&s.dispatch(Action::AutoBalance)).is_empty());
    assert!(sent(&s.dispatch(handicap(0, 2.0, true))).is_empty());
    assert!(sent(&s.dispatch(Action::ResetHandicap)).is_empty());
    assert!(sent(&go(&mut s, View::Desk)).is_empty());
    assert!(sent(&s.dispatch(Action::SearchOn)).is_empty());
    assert!(sent(&s.dispatch(Action::SelectSeed(18433))).is_empty());
    assert_eq!(s.vm.shortlist.state, SearchState::Idle);
    assert_eq!(s.vm.balance.running, None);
    assert_eq!(s.vm.status, "These two cannot fight yet.");
}

#[test]
fn the_title_card_shows_while_there_is_no_take() {
    let mut s = ready();
    let card = sample::title_card(s.vm.colors(), [&sample::mask("FLUTE"), &sample::mask("TROMBONE")]);
    let fx = s.apply(Event::FightInfo {
        r#gen: s.generation(),
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: Some(card.clone()),
        problem: None,
        music: None,
    });
    assert!(matches!(&played(&fx)[..], [PlayerCmd::Still(f)] if *f == card));
    let fx = s.dispatch(handicap(0, 2.0, false));
    assert!(matches!(&played(&fx)[..], [PlayerCmd::Still(f)] if *f == card));
    let fx = s.dispatch(Action::SwapSides);
    assert!(
        matches!(&played(&fx)[..], [PlayerCmd::Clear]),
        "the card shows the other order"
    );
}

#[test]
fn transport_goes_to_the_player_only() {
    let mut s = ready();
    let before = s.vm.clone();
    let fx = s.dispatch(Action::Transport(TransportAction::Step(1)));
    assert!(matches!(
        &fx[..],
        [Effect::Player(PlayerCmd::Transport(TransportAction::Step(1)))]
    ));
    assert_eq!(s.vm, before);
}

#[test]
fn the_view_model_names_its_fighters() {
    let s = ready();
    assert_eq!(s.vm.names(), ["Flute".to_string(), "Trombone".to_string()]);
    assert_eq!(s.vm.colors(), [[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]]);
    assert_eq!(s.vm.theme().map(|t| t.display.as_str()), Some("Big top"));
    assert_eq!(s.vm.fighter(1).map(|f| f.name.as_str()), Some("TROMBONE"));
    assert!(s.vm.fighter(2).is_none());
}

#[test]
fn showing_keeps_the_view_model() {
    let vm = ready().vm;
    let mut s = AppState::showing(vm.clone());
    assert_eq!(s.vm, vm);
    assert_eq!(s.generation(), 1);
    let fx = s.dispatch(Action::SetCaptionTab(Platform::TikTok));
    assert!(fx.is_empty(), "a fixture's fight is not a new one");
    assert_eq!(s.vm.caption_tab, Platform::TikTok);
}

// ---------------------------------------------------------------------------------------------------------------
// Fix round 1
// ---------------------------------------------------------------------------------------------------------------

/// A new app with `roster`.
pub(super) fn ready_with(roster: Roster) -> AppState {
    let (mut s, _) = AppState::new(settings(), queue(), Vec::new(), 8);
    s.apply(Event::Roster(roster));
    s.vm.waiting = false;
    s
}

/// The sample roster with a second theme, "dark_waltz".
pub(super) fn two_themes() -> Roster {
    let mut roster = sample::roster();
    let second = ThemeEntry {
        name: "dark_waltz".to_string(),
        display: "Dark waltz".to_string(),
        chord_loops: vec![vec!["Am".to_string(), "E7".to_string()]],
        ..roster.themes[0].clone()
    };
    roster.themes.push(second);
    roster
}

/// Gives the generation everything it can hold: a search with rows, numbers, a chosen seed with its picture.
pub(super) fn with_everything(s: &mut AppState) {
    go(s, View::Desk);
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: sample_list(),
    });
    s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: sample::stats(),
    });
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    go(s, View::Desk);
}

pub(super) fn assert_cleared(s: &AppState, what: &str) {
    assert_eq!(s.vm.draft.seed, None, "{what}");
    assert!(s.vm.shortlist.rows.is_empty(), "{what}");
    assert_eq!(s.vm.shortlist.state, SearchState::Idle, "{what}");
    assert_eq!(s.vm.balance, BalanceView::default(), "{what}");
    assert_eq!(s.vm.take, TakeView::default(), "{what}");
}

#[test]
fn the_theme_feeds_a_note_weapon_fight() {
    let mut s = ready_with(two_themes());
    s.dispatch(pick(1, "PIANO"));
    with_everything(&mut s);
    let before = s.generation();
    let fx = s.dispatch(Action::SetTheme("dark_waltz".to_string()));
    assert_eq!(s.vm.draft.theme, "dark_waltz");
    assert_eq!(s.generation(), before + 1);
    assert_cleared(&s, "PIANO and a new theme");
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1);

    // With FLUTE and TROMBONE the theme is music only.
    let mut s = ready_with(two_themes());
    with_everything(&mut s);
    let before = s.generation();
    let fx = s.dispatch(Action::SetTheme("dark_waltz".to_string()));
    assert_eq!(s.generation(), before);
    assert_eq!(s.vm.draft.seed, Some(18433));
    assert!(matches!(&sent(&fx)[..], [Command::LoadTake { draft, .. }] if draft.theme == "dark_waltz"));
}

#[test]
fn an_opened_draft_always_begins_a_new_generation() {
    let mut s = ready();
    searching(&mut s);
    let before = s.generation();
    let opened = Draft {
        seed: Some(20418),
        ..s.vm.draft.clone()
    };
    let mut fx = Vec::new();
    s.open_draft(opened, &mut fx);
    assert_eq!(
        s.generation(),
        before + 1,
        "the same fighters, bars and handicap still bump"
    );
    assert_eq!(s.vm.draft.seed, Some(20418), "the seed survives");
    assert_eq!(count(&fx, is_describe), 1);
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1);
    assert_eq!(
        count(&fx, is_fight_work),
        1,
        "only the stop: the new work waits for the fighters' description"
    );
    assert_eq!(
        count(&fx, |c| matches!(c, Command::LoadTake { .. })),
        0,
        "the caller asks for the take"
    );

    // Settling afterwards asks for nothing more; the caller's take request carries the seed.
    let mut more = Vec::new();
    s.settle(&mut more);
    assert!(more.is_empty());
    s.ask_take(&mut more);
    assert!(matches!(&sent(&more)[..], [Command::LoadTake { draft, .. }] if draft.seed == Some(20418)));

    // A description for the generation before the opening is late.
    // (The opened seed's folder check, which this direct call skipped, goes out with the next event: Task 12.)
    // (The status line is worked out again after every event; the direct calls above skipped it.)
    let without_status = |vm: &ViewModel| ViewModel {
        status: String::new(),
        ..vm.clone()
    };
    let before_info = without_status(&s.vm);
    let fx = s.apply(fight_info(before, sample::captions()));
    assert!(matches!(&sent(&fx)[..], [Command::CheckFolder { .. }]), "{fx:?}");
    assert_eq!(fx.len(), 1);
    assert_eq!(without_status(&s.vm), before_info);
}

#[test]
fn a_second_roster_begins_cleanly() {
    let mut s = ready();
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    let before = s.generation();
    let fx = s.apply(Event::Roster(sample::roster()));
    assert_eq!(s.generation(), before + 1);
    assert_cleared(&s, "a second roster");
    assert_eq!(count(&fx, is_describe), 1);
    let after = s.vm.clone();
    assert!(
        s.apply(picture(take, sample::story(18433))).is_empty(),
        "the old take is late"
    );
    assert_eq!(s.vm, after);
}

#[test]
fn a_description_of_the_other_order_is_dropped_after_a_swap_and_back() {
    let mut s = ready();
    assert_eq!(s.generation(), 1);
    s.dispatch(Action::SwapSides);
    s.dispatch(Action::SwapSides);
    assert_eq!(s.generation(), 3);
    for old in [1, 2] {
        let before = s.vm.clone();
        assert!(
            s.apply(fight_info(old, sample::captions())).is_empty(),
            "generation {old}"
        );
        assert_eq!(s.vm, before, "generation {old}");
    }
    s.apply(fight_info(3, sample::captions()));
    assert_eq!(s.vm.draft.captions, sample::captions());
}

#[test]
fn a_late_searching_update_keeps_the_stop() {
    let mut s = ready();
    searching(&mut s);
    s.dispatch(Action::StopSearch);
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: sample_list(),
    });
    assert_eq!(s.vm.shortlist.state, SearchState::Stopped);
    assert_eq!(s.vm.shortlist.rows, sample::stories(), "the rows are taken");
    assert_eq!(s.vm.status, "Balanced on 3,000 fights in 1.4 s");
}

#[test]
fn keep_searching_acts_only_when_no_search_runs() {
    let mut s = ready();
    searching(&mut s);
    assert!(sent(&s.dispatch(Action::SearchOn)).is_empty(), "already searching");
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: Shortlist {
            state: SearchState::Full,
            ..sample_list()
        },
    });
    assert!(sent(&s.dispatch(Action::SearchOn)).is_empty(), "the shortlist is full");
}

#[test]
fn a_fight_problem_stops_what_runs() {
    let mut s = ready();
    searching(&mut s);
    s.dispatch(Action::AutoBalance);
    let fx = s.apply(Event::FightInfo {
        r#gen: s.generation(),
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: Some("These two cannot fight yet.".to_string()),
        music: None,
    });
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1);
    assert_eq!(count(&fx, |c| matches!(c, Command::StopBalance)), 1);
    assert_eq!(s.vm.shortlist.state, SearchState::Stopped);
    assert_eq!(s.vm.balance.running, None);
}

#[test]
fn a_stopped_balance_is_not_restarted_by_itself() {
    let mut s = ready();
    described(&mut s);
    s.dispatch(Action::StopBalance);
    go(&mut s, View::Desk);
    let fx = go(&mut s, View::Desk);
    assert_eq!(count(&fx, is_fight_work), 0, "the owner stopped it: {fx:?}");
    assert_eq!(count(&s.dispatch(Action::AutoBalance), is_auto_balance), 1);
    s.dispatch(Action::StopBalance);
    let fx = s.dispatch(handicap(0, 1.0, true));
    assert_eq!(count(&fx, is_measure), 1, "a release still measures");

    // A new generation forgets the stop.
    let mut s = ready();
    described(&mut s);
    s.dispatch(Action::StopBalance);
    assert_eq!(count(&s.dispatch(Action::SetBars(30)), is_auto_balance), 1);
}

#[test]
fn the_status_follows_one_order() {
    let mut s = ready();
    // 5. Nothing yet.
    assert_eq!(s.vm.status, "Flute vs Trombone, not balanced yet");
    // 4. Numbers.
    s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: sample::stats(),
    });
    assert_eq!(s.vm.status, "Balanced on 3,000 fights in 1.4 s");
    // 3. A take outranks the numbers.
    go(&mut s, View::Desk);
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    assert_eq!(s.vm.status, "Seed 18433 is ready");
    // 2. A running search outranks the take; stopping it gives the take back.
    described(&mut s);
    assert_eq!(s.vm.status, "Searching on 7 cores");
    s.dispatch(Action::StopSearch);
    assert_eq!(s.vm.status, "Seed 18433 is ready");
    // 1. A problem outranks everything: the take's, then the pair's.
    let take = take_of(&s.dispatch(Action::SelectSeed(613)));
    s.apply(Event::TakeFailed {
        take,
        problem: "Seed 613 cannot be made.".to_string(),
    });
    assert_eq!(s.vm.status, "Seed 613 cannot be made.");
    s.apply(Event::FightInfo {
        r#gen: s.generation(),
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: Some("These two cannot fight yet.".to_string()),
        music: None,
    });
    assert_eq!(s.vm.status, "These two cannot fight yet.");

    // A Balanced that begins a new generation restarts the search, and the status says so.
    let mut s = ready();
    described(&mut s);
    s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [2.0, 0.4],
        stats: sample::stats(),
    });
    assert_eq!(s.vm.status, "Searching on 7 cores");

    // Numbers with no real time leave the time out (widget rule 9).
    let mut s = ready();
    s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: BalanceStats {
            seconds: f64::NAN,
            ..sample::stats()
        },
    });
    assert_eq!(s.vm.status, "Balanced on 3,000 fights");
}

#[test]
fn a_handicap_that_is_not_a_number_changes_nothing() {
    let mut s = ready();
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let before = s.vm.clone();
        let generation = s.generation();
        let fx = s.dispatch(handicap(0, value, true));
        assert!(fx.is_empty(), "{value}");
        assert_eq!(s.vm, before, "{value}");
        assert_eq!(s.generation(), generation, "{value}");
    }
}

#[test]
fn the_picture_start_is_kept_in_the_video() {
    for (t_fight, expected) in [
        (f64::NAN, 0),
        (f64::INFINITY, 0),
        (-2.0, 0),
        (3.65, 110),
        (1_000.0, 1_829),
    ] {
        let mut s = ready();
        let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
        let fx = s.apply(picture(take, story_with(18433, t_fight, Some(1))));
        assert!(
            matches!(&played(&fx)[..], [PlayerCmd::Load { start, .. }] if *start == expected),
            "{t_fight}"
        );
    }
}

#[test]
fn a_new_fighter_stops_a_running_balance() {
    let mut s = ready();
    s.dispatch(Action::AutoBalance);
    let fx = s.dispatch(pick(0, "OBOE"));
    assert_eq!(count(&fx, |c| matches!(c, Command::StopBalance)), 1);
    assert_eq!(s.vm.balance.running, None);
}

#[test]
fn the_bars_stay_inside_the_theme() {
    let mut roster = sample::roster();
    roster.themes[0].bars = (24, 30);
    let mut s = ready_with(roster);
    assert_eq!(s.vm.draft.bars, 30, "34 is outside 24 to 30");
    s.dispatch(Action::SetBars(40));
    assert_eq!(s.vm.draft.bars, 30);
    s.dispatch(Action::SetBars(10));
    assert_eq!(s.vm.draft.bars, 24);
}

/// The transport as the player shows it with a take loaded at frame `frame`, with `sound`.
pub(super) fn transport(frame: u32, sound: SoundState) -> TransportView {
    TransportView {
        enabled: true,
        frame,
        playing: false,
        looping: true,
        safe_zone: false,
        sound,
        highlights: false,
        solo: None,
    }
}

#[test]
fn the_players_view_is_copied_and_its_lines_join_the_status_order() {
    let mut s = ready();
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    assert_eq!(s.vm.status, "Seed 18433 is ready");

    s.player_view(transport(942, SoundState::Ready), None);
    assert_eq!(s.vm.transport, transport(942, SoundState::Ready), "the view is copied");
    assert_eq!(s.vm.status, "Seed 18433 is ready");

    // 6. A sound device that is missing or lost stands where the take's own line would.
    s.player_view(transport(942, SoundState::NoDevice), None);
    assert_eq!(s.vm.status, "No sound device was found, so the preview is silent.");

    // 2. A frame that could not be drawn outranks it, and the search, and goes when the player says it is drawn.
    s.player_view(transport(1200, SoundState::NoDevice), Some(1200));
    assert_eq!(s.vm.status, "Frame 1200 could not be drawn. Try another seed.");
    go(&mut s, View::Desk);
    assert_eq!(
        s.vm.status, "Frame 1200 could not be drawn. Try another seed.",
        "it outranks the search"
    );
    s.dispatch(Action::StopSearch);
    s.player_view(transport(1201, SoundState::NoDevice), None);
    assert_eq!(s.vm.status, "No sound device was found, so the preview is silent.");

    // 4. A running search outranks the silent device.
    s.dispatch(Action::SearchOn);
    assert_eq!(s.vm.status, "Searching on 7 cores");
    s.dispatch(Action::StopSearch);

    // 1. A problem outranks the failed frame.
    s.player_view(transport(1201, SoundState::Ready), Some(1201));
    let take = take_of(&s.dispatch(Action::SelectSeed(613)));
    s.apply(Event::TakeFailed {
        take,
        problem: "Seed 613 cannot be made.".to_string(),
    });
    assert_eq!(s.vm.status, "Seed 613 cannot be made.");
}

#[test]
fn the_same_view_again_changes_nothing() {
    let mut s = ready();
    s.player_view(transport(10, SoundState::None), None);
    let before = s.vm.clone();
    s.player_view(transport(10, SoundState::None), None);
    assert_eq!(s.vm, before);
}

/// A new app with the engine's own roster (milestone 3: the 20 kit fighters and 14 themes).
pub(super) fn real() -> AppState {
    ready_with(crate::engine::content::roster())
}

/// Ruling M3-R6: a kit pair starts from the kit's frozen handicap, and the fighter whose part is the bass is on
/// bass; the starting pair is one too. A pair with no kit config starts even.
#[test]
fn a_kit_pair_starts_from_its_kit_handicap() {
    let mut s = real();
    assert_eq!(s.vm.draft.fighters, ["FLUTE".to_string(), "TROMBONE".to_string()]);
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4]);
    assert_eq!(s.vm.draft.bass, Some(1));
    s.dispatch(pick(0, "BASS DRUM"));
    assert_eq!(
        s.vm.draft.handicap,
        [1.0, 1.0],
        "BASS DRUM vs TROMBONE has no kit config"
    );
    s.dispatch(pick(1, "TUBA"));
    assert_eq!(s.vm.draft.handicap, [0.86, 1.0]);
    assert_eq!(s.vm.draft.bass, Some(1), "the TUBA plays the bass");
    // the other order is the same config, swapped
    s.dispatch(pick(0, "CELLO"));
    s.dispatch(pick(1, "BASS DRUM"));
    s.dispatch(pick(0, "TUBA"));
    assert_eq!(s.vm.draft.fighters, ["TUBA".to_string(), "BASS DRUM".to_string()]);
    assert_eq!(s.vm.draft.handicap, [1.0, 0.86]);
    assert_eq!(s.vm.draft.bass, Some(0));
}

/// Note (b) of Task 60: when a new pair cannot play the draft's theme (ruling M3-R2), the draft moves to the pair's
/// starter theme and a notice says so; a theme the new pair can play stays.
#[test]
fn a_theme_the_new_pair_cannot_play_moves_to_the_starters() {
    let mut s = real();
    s.dispatch(pick(1, "CLARINET"));
    s.dispatch(Action::SetTheme("heist".to_string()));
    assert_eq!(s.vm.draft.theme, "heist");
    let before = s.vm.notices.len();
    s.dispatch(pick(1, "TROMBONE"));
    assert_eq!(s.vm.draft.theme, "big_top", "FLUTE vs TROMBONE's own theme");
    assert_eq!(s.vm.notices.len(), before + 1);
    assert_eq!(
        s.vm.notices.last().map(|n| n.text.as_str()),
        Some("Trombone cannot play in Heist, so the theme is now Big top.")
    );
    // a pair with no kit config moves to the theme its starter has: ALTO SAX's home is the dark disco, which
    // ORGAN cannot play, so the ORGAN's home theme
    s.dispatch(pick(0, "ALTO SAX"));
    s.dispatch(pick(1, "TENOR SAX"));
    s.dispatch(Action::SetTheme("dark_disco".to_string()));
    s.dispatch(pick(1, "ORGAN"));
    let starter = bf_content::starter("ALTO SAX", "ORGAN").expect("a starter");
    assert_eq!(s.vm.draft.theme, starter.music.theme);
    assert_eq!(
        s.vm.notices.last().map(|n| n.text.as_str()),
        Some("Organ cannot play in Dark disco, so the theme is now Prog duel.")
    );
    // a theme both can play stays, with no notice
    s.dispatch(Action::SetTheme("dark_tango".to_string()));
    let before = s.vm.notices.len();
    s.dispatch(pick(1, "OBOE"));
    assert_eq!(s.vm.draft.theme, "dark_tango");
    assert_eq!(s.vm.notices.len(), before);
}

/// A new theme starts on its own first loop, whatever loop the old theme was on.
#[test]
fn a_new_theme_starts_on_its_first_loop() {
    let mut s = real();
    s.dispatch(Action::SetTheme("brass_trailer".to_string()));
    s.dispatch(Action::SetChordLoop(1));
    assert_eq!(s.vm.draft.chord_loop, 1);
    s.dispatch(Action::SetTheme("dark_tango".to_string()));
    assert_eq!(s.vm.draft.chord_loop, 0);
}

/// A fight file's own chord loop, one the theme does not have, is offered after the theme's loops: it can be
/// chosen again after one of those was tried. One past the theme's last is no loop when the file has none.
#[test]
fn the_files_own_chord_loop_can_be_chosen_again() {
    let mut s = ready();
    let loops = s.vm.theme().expect("a theme").chord_loops.len();
    let own = vec!["Dm".to_string(), "A7".to_string()];
    let mut music = sample::pair_music(&s.vm.draft);
    s.dispatch(Action::SetChordLoop(loops));
    assert_eq!(s.vm.draft.chord_loop, 0, "the file plays one of the theme's loops");
    music.chord_loop = own.clone();
    s.vm.pair_music = Some(music);
    s.vm.draft.chord_loop = loops;
    assert_eq!(s.vm.own_loop(), Some(&own[..]));
    s.dispatch(Action::SetChordLoop(0));
    assert_eq!(s.vm.draft.chord_loop, 0);
    s.dispatch(Action::SetChordLoop(loops));
    assert_eq!(s.vm.draft.chord_loop, loops, "back to the file's own");
    s.dispatch(Action::SetChordLoop(loops + 1));
    assert_eq!(s.vm.draft.chord_loop, loops, "there is nothing after it");
}

/// HORN against TROMBONE has a kit config for each order: swapping sides starts from the other one (its handicap,
/// its parts and, in its theme, its loop); a pair with one config just swaps.
#[test]
fn swapping_a_pair_with_a_config_for_each_order_starts_from_the_other() {
    let mut s = real();
    s.dispatch(pick(0, "HORN"));
    assert_eq!(s.vm.draft.fighters, ["HORN".to_string(), "TROMBONE".to_string()]);
    let r = crate::engine::content::roster();
    let rematch = r.start_of(&s.vm.draft.fighters.clone()).expect("a start");
    s.dispatch(Action::SetTheme(rematch.theme.clone()));
    s.dispatch(Action::SwapSides);
    let first = r
        .start_of(&["TROMBONE".to_string(), "HORN".to_string()])
        .expect("a start");
    assert_eq!(s.vm.draft.fighters, ["TROMBONE".to_string(), "HORN".to_string()]);
    assert_eq!(s.vm.draft.handicap, first.handicap);
    assert_eq!(s.vm.draft.chord_loop, first.chord_loop);
    assert_ne!(
        rematch.chord_loop, first.chord_loop,
        "the two configs play the two loops"
    );
    // FLUTE vs TROMBONE has one config: a swap keeps each fighter's handicap
    s.dispatch(pick(1, "FLUTE"));
    assert_eq!(s.vm.draft.handicap, [0.4, 2.0]);
    s.dispatch(handicap(0, 1.5, false));
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.handicap, [2.0, 1.5]);
}

/// The way back to a kit pair's own handicap (ruling M3-R6), measured at once; a pair with none ignores it.
#[test]
fn the_series_handicap_comes_back() {
    let mut s = real();
    s.dispatch(handicap(0, 1.0, true));
    assert_eq!(s.vm.draft.handicap, [1.0, 0.4]);
    let fx = s.dispatch(Action::UseSeriesHandicap);
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4]);
    assert!(sent(&fx).iter().any(|c| matches!(c, Command::Measure { .. })));
    s.dispatch(pick(1, "OBOE"));
    s.dispatch(handicap(0, 1.3, true));
    s.dispatch(Action::UseSeriesHandicap);
    assert_eq!(s.vm.draft.handicap, [1.3, 1.0]);
}

/// Review Focus 7: for a PIANO pair a theme (so its key) or loop change is a new fight, so the search starts over;
/// for any other pair it is not.
#[test]
fn only_a_piano_pairs_music_restarts_its_work() {
    let mut s = real();
    let renumbered = |c: &Command| matches!(c, Command::AutoBalance { .. } | Command::Measure { .. });
    for (pair, restarts) in [(["PIANO", "ORGAN"], true), (["FLUTE", "TROMBONE"], false)] {
        s.dispatch(pick(0, pair[0]));
        s.dispatch(pick(1, pair[1]));
        s.dispatch(Action::SetTheme("big_top".to_string()));
        searching(&mut s);
        let generation = s.generation();
        let fx = s.dispatch(Action::SetTheme("brass_trailer".to_string()));
        assert_eq!(s.generation() != generation, restarts, "{pair:?}: another theme");
        assert_eq!(
            count(&fx, |c| matches!(c, Command::StopSearch)),
            usize::from(restarts),
            "{pair:?}: another theme"
        );
        assert_eq!(
            count(&fx, renumbered),
            usize::from(restarts),
            "{pair:?}: another theme is a new fight, whose numbers come first: {fx:?}"
        );
        searching(&mut s);
        let generation = s.generation();
        let fx = s.dispatch(Action::SetChordLoop(1));
        assert_eq!(s.vm.draft.chord_loop, 1);
        assert_eq!(s.generation() != generation, restarts, "{pair:?}: another loop");
        assert_eq!(count(&fx, renumbered), usize::from(restarts), "{pair:?}: another loop");
    }
}

#[test]
fn the_preview_card_says_rematch_for_an_uploaded_pairing() {
    let rematch_of = |fx: &[Effect]| {
        sent(fx).iter().find_map(|c| match c {
            Command::DescribeFight { rematch, .. } => Some(*rematch),
            _ => None,
        })
    };
    let mut s = ready();
    let id =
        s.vm.history
            .record(["TROMBONE".to_string(), "FLUTE".to_string()], 5, None, 1);
    assert_eq!(
        rematch_of(&s.dispatch(Action::SetUploaded { id, uploaded: true })),
        Some(true)
    );
    assert_eq!(
        rematch_of(&s.dispatch(Action::SetRematchText(false))),
        Some(false),
        "the switch off"
    );
    assert_eq!(
        rematch_of(&s.dispatch(Action::SetRematchText(true))),
        Some(true),
        "and on again"
    );
}

#[test]
fn the_request_is_kept_on_the_draft_and_its_pick_follows_a_swap() {
    let mut s = ready();
    let generation = s.generation();
    let mut fx = s.dispatch(Action::SetRequestBy("@a, @b".to_string()));
    fx.extend(s.dispatch(Action::SetRequestComment("do it".to_string())));
    fx.extend(s.dispatch(Action::SetRequestPick(Some(0))));
    fx.extend(s.dispatch(Action::SetRequestCount(Some(3))));
    let asked = sent(&fx);
    assert_eq!(
        asked.len(),
        3,
        "the card is drawn again for the handles, the comment and the pick: {asked:?}"
    );
    assert!(asked.iter().all(is_describe), "and nothing else is asked: {asked:?}");
    assert!(
        s.dispatch(Action::SetRequestBy("@a, @b".to_string())).is_empty(),
        "no change, nothing to do"
    );
    assert_eq!(s.generation(), generation, "and they are no new fight");
    let r = &s.vm.draft.request;
    assert_eq!(
        (r.by.as_str(), r.comment.as_str(), r.pick, r.count),
        ("@a, @b", "do it", Some(0), Some(3))
    );
    assert_eq!(r.handles(), ["@a", "@b"]);
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.request.pick, Some(1), "they picked a fighter, not a corner");
    s.dispatch(Action::SetRequestCount(Some(0)));
    assert_eq!(s.vm.draft.request.count, None);
    s.dispatch(Action::SetRequestPick(Some(2)));
    assert_eq!(s.vm.draft.request.pick, None);
}

#[test]
fn the_preview_card_follows_the_intro_switches_and_the_records() {
    let intro_of = |fx: &[Effect]| {
        sent(fx).iter().find_map(|c| match c {
            Command::DescribeFight { intro, .. } => Some(*intro),
            _ => None,
        })
    };
    let mut s = ready();
    let row = ["TROMBONE".to_string(), "FLUTE".to_string()];
    let id = s.vm.history.record(row, 5, Some("FLUTE".to_string()), 1);
    let plan = intro_of(&s.dispatch(Action::SetUploaded { id, uploaded: true })).expect("the card again");
    assert_eq!(
        plan.records,
        Some([[1, 0], [0, 1]]),
        "the flute's win, the trombone's loss"
    );
    let off = crate::model::IntroCard {
        together: false,
        question: true,
        records: false,
    };
    let fx = s.dispatch(Action::SetIntroCard(off));
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::SaveSettings(set) if set.intro == off))
    );
    let plan = intro_of(&fx).expect("the card again");
    assert_eq!((plan.together, plan.question, plan.records), (false, true, None));
    assert!(
        s.dispatch(Action::SetIntroCard(off)).is_empty(),
        "no change, nothing to do"
    );
}

/// The Match-up screen's "Arena" row (2026-12-09): a new fight starts in the Main Event, purple; an arena or mood
/// word changes the draft, another word changes nothing, and none of it is a new fight.
#[test]
fn the_arena_row_sets_the_drafts_arena() {
    let mut s = ready();
    assert_eq!(
        (s.vm.draft.venue.as_str(), s.vm.draft.venue_mood.as_str()),
        ("main_event", "purple")
    );
    let generation = s.generation();
    s.dispatch(Action::SetVenueMood("black_gold".to_string()));
    s.dispatch(Action::SetVenue("cathedral".to_string()));
    assert_eq!(
        (s.vm.draft.venue.as_str(), s.vm.draft.venue_mood.as_str()),
        ("cathedral", "black_gold")
    );
    s.dispatch(Action::SetVenue("sparkly".to_string()));
    s.dispatch(Action::SetVenueMood("sparkly".to_string()));
    assert_eq!(
        (s.vm.draft.venue.as_str(), s.vm.draft.venue_mood.as_str()),
        ("cathedral", "black_gold")
    );
    assert_eq!(s.generation(), generation, "the arena is no new fight");
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.venue, "cathedral", "a swap keeps the arena");
}

/// With a seed chosen, the take's video carries the preview card's opening and REMATCH, and a change to the request,
/// the switches or the records asks for the take again once a step opens or the player is used, not on each key.
#[test]
fn the_takes_card_carries_the_opening_and_is_made_again_when_it_changes() {
    let take_asked = |fx: &[Effect]| {
        sent(fx).iter().find_map(|c| match c {
            Command::LoadTake {
                take, rematch, intro, ..
            } => Some((*take, *rematch, *intro)),
            _ => None,
        })
    };
    let mut s = ready();
    let row = ["TROMBONE".to_string(), "FLUTE".to_string()];
    let id = s.vm.history.record(row, 5, Some("FLUTE".to_string()), 1);
    s.dispatch(Action::SetUploaded { id, uploaded: true });
    let (first, rematch, intro) = take_asked(&s.dispatch(Action::SelectSeed(18433))).expect("a take");
    assert!(rematch, "the pairing was uploaded before");
    assert_eq!(
        intro.records,
        Some([[1, 0], [0, 1]]),
        "the records, as the preview card has them"
    );
    for action in [
        Action::SetRequestBy("@a".to_string()),
        Action::SetRequestComment("do it".to_string()),
    ] {
        let fx = s.dispatch(action.clone());
        assert!(take_asked(&fx).is_none(), "not on every key: {action:?}");
    }
    let (again, _, _) = take_asked(&go(&mut s, View::Desk)).expect("asked again on opening a step");
    assert!(again > first);
    assert_eq!(s.vm.draft.request.comment, "do it");
    assert!(take_asked(&go(&mut s, View::Desk)).is_none(), "once");
    s.dispatch(Action::SetIntroCard(crate::model::IntroCard {
        together: true,
        question: true,
        records: false,
    }));
    let fx = s.dispatch(Action::Transport(crate::model::take::TransportAction::PlayPause));
    let (_, _, intro) = take_asked(&fx).expect("asked again when the player is used");
    assert_eq!(intro.records, None);
}

// US3: balance and search start as soon as both corners are filled and the fighters are described.

/// The commands that start or stop the fight's background work.
pub(super) fn is_fight_work(c: &Command) -> bool {
    matches!(
        c,
        Command::AutoBalance { .. }
            | Command::Measure { .. }
            | Command::StopBalance
            | Command::StartSearch { .. }
            | Command::StopSearch
    )
}

/// The fighters' description arrives for the current generation, with no problem.
pub(super) fn described(s: &mut AppState) -> Vec<Effect> {
    s.apply(fight_info(s.generation(), sample::captions()))
}

/// The fighters described and the numbers in (the balance's, or the measurement's): the search runs.
pub(super) fn searching(s: &mut AppState) {
    described(s);
    let stats = sample::stats();
    let event = if s.vm.balance.running.is_some() {
        Event::Balanced {
            r#gen: s.generation(),
            handicap: s.vm.draft.handicap,
            stats,
        }
    } else {
        Event::Measured {
            r#gen: s.generation(),
            stats,
        }
    };
    s.apply(event);
    assert_eq!(
        s.vm.shortlist.state,
        SearchState::Searching,
        "{:?}",
        s.vm.draft.fighters
    );
}

#[test]
fn both_corners_start_the_balance() {
    let mut s = ready();
    assert_eq!(s.vm.draft.handicap, [1.0, 1.0]);
    let fx = described(&mut s);
    let balances: Vec<Command> = sent(&fx).into_iter().filter(is_auto_balance).collect();
    assert!(
        matches!(&balances[..], [Command::AutoBalance { r#gen, .. }] if *r#gen == s.generation()),
        "{fx:?}"
    );
    assert_eq!(count(&fx, is_start_search), 0, "the search waits for the numbers");
    assert!(s.vm.balance.running.is_some());
    assert_eq!(s.vm.view, View::Desk);
}

#[test]
fn an_uneven_handicap_is_measured() {
    let mut s = ready();
    let opened = Draft {
        handicap: [0.42, 0.56],
        ..s.vm.draft.clone()
    };
    let mut fx = Vec::new();
    s.open_draft(opened, &mut fx);
    assert_eq!(count(&fx, is_fight_work), 0, "not before the description");
    let fx = described(&mut s);
    let measures: Vec<Command> = sent(&fx).into_iter().filter(is_measure).collect();
    assert!(
        matches!(&measures[..], [Command::Measure { r#gen, draft }]
            if *r#gen == s.generation() && draft.handicap == [0.42, 0.56]),
        "{fx:?}"
    );
    assert_eq!(count(&fx, is_auto_balance), 0);
}

/// The work a fight gets: a balance, a measurement or a search.
fn fight_work(fx: &[Effect]) -> usize {
    count(fx, is_auto_balance) + count(fx, is_measure) + count(fx, is_start_search)
}

#[test]
fn the_opening_pair_waits() {
    let mut s = opened();
    assert!(s.vm.waiting);
    assert_eq!(fight_work(&described(&mut s)), 0);
    // looking around starts nothing
    for view in [View::Episodes, View::Settings, View::Desk] {
        assert_eq!(fight_work(&go(&mut s, view)), 0, "{view:?}");
    }
    assert_eq!(fight_work(&s.dispatch(Action::OpenRow(None))), 0);
    assert!(s.vm.waiting);
    // Find fights starts the pair's work, its balance first
    let fx = s.dispatch(Action::SearchOn);
    assert!(!s.vm.waiting);
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (1, 0),
        "{fx:?}"
    );
}

#[test]
fn picking_a_fighter_ends_the_wait() {
    // another fighter: the new pair's work starts once it is described
    let mut s = opened();
    described(&mut s);
    s.dispatch(pick(1, "TUBA"));
    assert!(!s.vm.waiting);
    assert_eq!(fight_work(&described(&mut s)), 1);
    // the fighter already in the corner is a pick too
    let mut s = opened();
    described(&mut s);
    let name = s.vm.draft.fighters[0].clone();
    assert_eq!(fight_work(&s.dispatch(pick(0, &name))), 1);
    // and so are the corners changed over
    let mut s = opened();
    described(&mut s);
    s.dispatch(Action::SwapSides);
    assert_eq!(fight_work(&described(&mut s)), 1);
}

#[test]
fn balancing_or_a_handicap_ends_the_wait() {
    for action in [Action::AutoBalance, Action::ResetHandicap, handicap(0, 1.5, true)] {
        let mut s = opened();
        described(&mut s);
        assert_eq!(fight_work(&s.dispatch(action.clone())), 1, "{action:?}");
        assert!(!s.vm.waiting, "{action:?}");
    }
}

/// `ready` with the pair at a handicap it did not get by hand, described: it is measured.
fn at_an_old_handicap() -> AppState {
    let mut s = ready();
    let old = Draft {
        handicap: [2.0, 0.4],
        ..s.vm.draft.clone()
    };
    s.open_draft(old, &mut Vec::new());
    assert_eq!(count(&described(&mut s), is_measure), 1);
    s
}

/// The measurement of the current fight: FLUTE wins `win_share`, and `fit_rate` of the fights fit.
fn measured(s: &mut AppState, win_share: f64, fit_rate: f64) -> Vec<Effect> {
    s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: crate::model::balance::BalanceStats {
            win_share,
            fit_rate,
            ..sample::stats()
        },
    })
}

#[test]
fn an_unfair_old_handicap_is_balanced_before_the_search() {
    // one side wins too often, or no fight fits (Can't make)
    for (share, fit) in [(1.0, 0.0), (0.7, 0.05), (0.5, 0.0)] {
        let mut s = at_an_old_handicap();
        let fx = measured(&mut s, share, fit);
        assert_eq!(
            (count(&fx, is_auto_balance), count(&fx, is_start_search)),
            (1, 0),
            "{fx:?}"
        );
        assert!(s.vm.balance.running.is_some());
        // the balance's numbers are taken as they are, also unfair ones: never a second balance
        let stats = crate::model::balance::BalanceStats {
            win_share: 0.7,
            ..sample::stats()
        };
        let fx = s.apply(Event::Balanced {
            r#gen: s.generation(),
            handicap: [1.1, 0.9],
            stats,
        });
        assert_eq!(
            (count(&fx, is_auto_balance), count(&fx, is_start_search)),
            (0, 1),
            "{fx:?}"
        );
    }
}

#[test]
fn a_fair_old_handicap_is_kept() {
    let mut s = at_an_old_handicap();
    let fx = measured(&mut s, 0.47, 0.05);
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (0, 1),
        "{fx:?}"
    );
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4]);
}

#[test]
fn a_handicap_set_by_hand_or_by_a_fight_file_is_never_balanced_away() {
    let mut s = ready();
    described(&mut s);
    s.dispatch(handicap(0, 3.0, true));
    let fx = measured(&mut s, 0.95, 0.0);
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (0, 1),
        "{fx:?}"
    );
    // still by hand at another tempo and with the corners changed over
    s.dispatch(Action::SetBars(36));
    assert_eq!(count(&measured(&mut s, 0.95, 0.0), is_auto_balance), 0);
    s.dispatch(Action::SwapSides);
    described(&mut s);
    assert_eq!(count(&measured(&mut s, 0.05, 0.0), is_auto_balance), 0);

    let mut s = ready();
    let file = Draft {
        handicap: [2.0, 0.4],
        base: Some("format = 2".to_string()),
        ..s.vm.draft.clone()
    };
    s.open_draft(file, &mut Vec::new());
    described(&mut s);
    assert_eq!(count(&measured(&mut s, 1.0, 0.0), is_auto_balance), 0);
}

/// A finished video opened again whose handicap is even: its fight is the file's, so it is measured. Balancing it
/// would change the handicap and drop the chosen seed, and the video made again would be another fight.
#[test]
fn an_opened_files_even_handicap_is_measured_and_its_seed_kept() {
    for (base, seed) in [(true, Some(7)), (true, None), (false, Some(7))] {
        let mut s = ready();
        let file = Draft {
            handicap: [1.0, 1.0],
            base: base.then(|| "format = 2".to_string()),
            seed,
            ..s.vm.draft.clone()
        };
        s.open_draft(file, &mut Vec::new());
        let fx = described(&mut s);
        assert_eq!(
            (count(&fx, is_auto_balance), count(&fx, is_measure)),
            (0, 1),
            "{base} {seed:?}: {fx:?}"
        );
        let fx = measured(&mut s, 0.9, 0.01);
        assert_eq!(
            (count(&fx, is_auto_balance), count(&fx, is_start_search)),
            (0, 1),
            "{base} {seed:?}: {fx:?}"
        );
        assert_eq!((s.vm.draft.handicap, s.vm.draft.seed), ([1.0, 1.0], seed));
    }
}

/// "Reset to even" is a handicap set by hand: it stays even at another tempo and with the corners changed over.
#[test]
fn a_handicap_reset_to_even_by_hand_stays_even() {
    let mut s = at_an_old_handicap();
    s.dispatch(Action::ResetHandicap);
    measured(&mut s, 0.9, 0.01);
    let fx = s.dispatch(Action::SetBars(36));
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_measure)), (0, 1), "{fx:?}");
    measured(&mut s, 0.9, 0.01);
    s.dispatch(Action::SwapSides);
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_measure)), (0, 1), "{fx:?}");
    assert_eq!(s.vm.draft.handicap, [1.0, 1.0]);
}

#[test]
fn numbers_start_the_search() {
    let mut s = ready();
    described(&mut s);
    let old = s.generation();
    let fx = s.apply(Event::Balanced {
        r#gen: old,
        handicap: [0.42, 0.56],
        stats: sample::stats(),
    });
    assert_eq!(s.generation(), old + 1);
    let searches: Vec<Command> = sent(&fx).into_iter().filter(is_start_search).collect();
    assert!(
        matches!(&searches[..], [Command::StartSearch { r#gen, draft, .. }]
            if *r#gen == old + 1 && draft.handicap == [0.42, 0.56]),
        "{fx:?}"
    );
    assert_eq!(
        count(&fx, is_measure),
        0,
        "a balance's own result is not measured again"
    );
    assert_eq!(s.vm.balance.stats, Some(sample::stats()));
    assert_eq!(s.vm.shortlist.state, SearchState::Searching);

    // A measurement's numbers start it too.
    let mut s = ready();
    let opened = Draft {
        handicap: [0.42, 0.56],
        ..s.vm.draft.clone()
    };
    s.open_draft(opened, &mut Vec::new());
    described(&mut s);
    let fx = s.apply(Event::Measured {
        r#gen: s.generation(),
        stats: sample::stats(),
    });
    assert_eq!(count(&fx, is_start_search), 1, "{fx:?}");
}

#[test]
fn a_stopped_balance_searches_with_the_handicap_it_has() {
    let mut s = ready();
    described(&mut s);
    let fx = s.dispatch(Action::StopBalance);
    assert!(
        matches!(&sent(&fx)[..], [Command::StopBalance, Command::StartSearch { r#gen, draft, .. }]
            if *r#gen == s.generation() && draft.handicap == [1.0, 1.0]),
        "{fx:?}"
    );
}

#[test]
fn a_failed_balance_starts_nothing_more() {
    let mut s = ready();
    described(&mut s);
    assert!(s.vm.balance.running.is_some(), "the description started the balance");
    let fx = s.apply(Event::BalanceFailed {
        r#gen: s.generation(),
        text: "The balance could not finish: a fight broke off.".to_string(),
    });
    assert_eq!(count(&fx, is_start_search), 0, "{fx:?}");
    assert_eq!(count(&fx, is_auto_balance), 0, "{fx:?}");
    // Nothing later in this generation starts it again by itself.
    let fx = s.dispatch(Action::SetVenue("concert_hall".to_string()));
    assert_eq!(count(&fx, is_fight_work), 0, "{fx:?}");
}

#[test]
fn show_caption_and_request_changes_start_nothing() {
    let mut s = ready();
    described(&mut s);
    assert!(s.vm.balance.running.is_some(), "the description started the balance");
    let changes = |venue: &str, mood: &str, words: &str| {
        vec![
            Action::SetVenue(venue.to_string()),
            Action::SetVenueMood(mood.to_string()),
            Action::SetCaption {
                platform: Platform::Shorts,
                text: words.to_string(),
            },
            Action::SetRequestBy(format!("@sample_{words}")),
        ]
    };
    for action in changes("concert_hall", "red_hot", "kid") {
        let fx = s.dispatch(action.clone());
        assert_eq!(count(&fx, is_fight_work), 0, "while balancing: {action:?} {fx:?}");
    }
    // And once the numbers are in and the search runs.
    s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [1.0, 1.0],
        stats: sample::stats(),
    });
    assert_eq!(s.vm.shortlist.state, SearchState::Searching);
    for action in changes("jazz_club", "ice_blue", "fan") {
        let fx = s.dispatch(action.clone());
        assert_eq!(count(&fx, is_fight_work), 0, "while searching: {action:?} {fx:?}");
    }
}

#[test]
fn nothing_starts_before_the_fighters_are_described() {
    let (mut s, _) = AppState::new(settings(), queue(), Vec::new(), 8);
    let fx = s.apply(Event::Roster(sample::roster()));
    assert_eq!(count(&fx, is_fight_work), 0, "{fx:?}");
    // A description that says the pair cannot fight starts nothing either.
    let fx = s.apply(Event::FightInfo {
        r#gen: s.generation(),
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: None,
        problem: Some("These two cannot fight yet.".to_string()),
        music: None,
    });
    assert_eq!(count(&fx, is_fight_work), 0, "{fx:?}");
    // A pair that can fight starts once it is described.
    let fx = s.dispatch(pick(1, "OBOE"));
    assert_eq!(count(&fx, is_fight_work), 0, "{fx:?}");
    let fx = described(&mut s);
    assert_eq!(count(&fx, is_auto_balance), 1, "{fx:?}");
}

#[test]
fn a_held_handicap_waits_for_its_release() {
    let mut s = ready();
    described(&mut s);
    s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [1.0, 1.0],
        stats: sample::stats(),
    });
    // Moving a handicap slider stops what runs on the old fight and starts nothing until it is let go.
    for value in [1.2, 1.5, 1.8] {
        let fx = s.dispatch(handicap(0, value, false));
        assert_eq!(
            count(&fx, |c| matches!(
                c,
                Command::AutoBalance { .. } | Command::Measure { .. } | Command::StartSearch { .. }
            )),
            0,
            "{fx:?}"
        );
    }
    let fx = s.dispatch(handicap(0, 1.8, true));
    assert_eq!(count(&fx, is_measure), 1, "{fx:?}");
    assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_start_search), 0, "{fx:?}");
    // Resetting measures the even fight; it does not balance it away from even.
    let fx = s.dispatch(Action::ResetHandicap);
    assert_eq!(count(&fx, is_measure), 1, "{fx:?}");
    assert_eq!(count(&fx, is_auto_balance), 0, "{fx:?}");
}

// US6: the pair's ribbon scale.

/// A shortlist of `n` fits whose biggest lead is `biggest` engine HP.
pub(super) fn fit_list(n: usize, biggest: f32) -> Shortlist {
    let rows = (0..n)
        .map(|i| {
            let mut story = sample::story(1000 + i as u64);
            story.fits = true;
            story.lead = vec![(10.0, 2.0), (20.0, if i == 0 { biggest } else { 1.0 })];
            story
        })
        .collect();
    Shortlist {
        rows,
        fits_total: n as u32,
        ..sample_list()
    }
}

#[test]
fn the_ribbon_scale_is_fixed_at_twenty_fits() {
    let mut s = ready();
    searching(&mut s);
    assert_eq!(s.vm.ribbon, RibbonScale::DEFAULT);
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: fit_list(19, 30.0),
    });
    assert_eq!(s.vm.ribbon, RibbonScale::DEFAULT, "19 fits are not enough");
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: fit_list(20, 24.0),
    });
    assert_eq!(s.vm.ribbon, RibbonScale { full: 24.0 });
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: fit_list(40, 60.0),
    });
    assert_eq!(s.vm.ribbon, RibbonScale { full: 24.0 }, "fixed for the pair");
    // A new handicap is the same pair: the scale stays.
    s.dispatch(handicap(0, 2.0, true));
    assert_eq!(s.vm.ribbon, RibbonScale { full: 24.0 });
}

#[test]
fn new_fighters_reset_the_ribbon_scale() {
    let mut s = ready();
    searching(&mut s);
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: fit_list(20, 24.0),
    });
    assert_eq!(s.vm.ribbon, RibbonScale { full: 24.0 });
    s.dispatch(pick(1, "OBOE"));
    assert_eq!(s.vm.ribbon, RibbonScale::DEFAULT);
}

// UM5: Highlights.

#[test]
fn toggling_highlights_sends_the_takes_moments() {
    let mut s = ready();
    assert!(
        played(&s.dispatch(Action::ToggleHighlights)).is_empty(),
        "no take, no moments"
    );
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    let want = crate::model::story::highlights(&sample::story(18433));
    assert!(!want.is_empty());
    let fx = s.dispatch(Action::ToggleHighlights);
    assert!(
        matches!(&played(&fx)[..], [PlayerCmd::Transport(TransportAction::Highlights(Some(spans)))] if *spans == want),
        "{fx:?}"
    );
    // The player says they play: the same key turns them off.
    s.player_view(
        TransportView {
            highlights: true,
            ..s.vm.transport.clone()
        },
        None,
    );
    let fx = s.dispatch(Action::ToggleHighlights);
    assert!(
        matches!(
            &played(&fx)[..],
            [PlayerCmd::Transport(TransportAction::Highlights(None))]
        ),
        "{fx:?}"
    );
}

#[test]
fn a_new_take_turns_highlights_off() {
    let mut s = ready();
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    s.player_view(
        TransportView {
            highlights: true,
            ..s.vm.transport.clone()
        },
        None,
    );
    assert!(s.vm.transport.highlights);
    let take = take_of(&s.dispatch(Action::SelectSeed(5627)));
    s.apply(picture(take, sample::story(5627)));
    assert!(!s.vm.transport.highlights);
}

// UM4, US15: fight-card frames and arena previews.

/// Searching, with the sample list on screen.
pub(super) fn listed() -> AppState {
    let mut s = ready();
    searching(&mut s);
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: sample_list(),
    });
    s
}

/// The picture commands among `fx`.
pub(super) fn picture_asks(fx: &[Effect]) -> Vec<Command> {
    fx.iter()
        .filter_map(|e| match e {
            Effect::Send(
                c @ (Command::CardFrames { .. }
                | Command::ArenaPreviews { .. }
                | Command::PagePreview { .. }
                | Command::StopPictures),
            ) => Some(c.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn small(w: u32, h: u32) -> Frame {
    Frame {
        w,
        h,
        rgb: vec![9; (w * h * 3) as usize].into(),
    }
}

#[test]
fn only_cards_on_screen_are_asked_for() {
    let mut s = listed();
    let rows = s.vm.shortlist.rows.clone();
    let fx = s.dispatch(Action::CardsShown(vec![rows[0].seed, rows[2].seed]));
    let asks = picture_asks(&fx);
    assert_eq!(asks.len(), 2, "{asks:?}");
    for (ask, row) in asks.iter().zip([&rows[0], &rows[2]]) {
        let Command::CardFrames {
            r#gen,
            draft,
            seed,
            times,
        } = ask
        else {
            panic!("{ask:?}")
        };
        assert_eq!((*r#gen, *seed), (s.vm.pictures.r#gen, row.seed));
        assert_eq!(Some(*times), crate::model::story::card_times(row));
        assert_eq!(draft.fighters, s.vm.draft.fighters);
    }
    assert_eq!(s.vm.pictures.cards.len(), 2);
    assert!(s.vm.pictures.cards.values().all(|c| *c == CardPics::Asked));
    // A seed that is not in the list has no story to time its frames by.
    assert!(picture_asks(&s.dispatch(Action::CardsShown(vec![77]))).is_empty());
}

#[test]
fn a_card_is_asked_for_once() {
    let mut s = listed();
    let [a, b] = [0, 1].map(|i| s.vm.shortlist.rows[i].seed);
    assert_eq!(picture_asks(&s.dispatch(Action::CardsShown(vec![a]))).len(), 1);
    assert!(
        picture_asks(&s.dispatch(Action::CardsShown(vec![a]))).is_empty(),
        "asked already"
    );
    let frames = vec![small(120, 214); 3];
    s.apply(Event::CardFrames {
        r#gen: s.vm.pictures.r#gen,
        seed: a,
        frames: frames.clone(),
    });
    assert_eq!(s.vm.pictures.cards.get(&a), Some(&CardPics::Ready(frames)));
    assert!(
        picture_asks(&s.dispatch(Action::CardsShown(vec![a]))).is_empty(),
        "drawn already"
    );
    s.dispatch(Action::CardsShown(vec![b]));
    s.apply(Event::CardFramesFailed {
        r#gen: s.vm.pictures.r#gen,
        seed: b,
    });
    assert_eq!(s.vm.pictures.cards.get(&b), Some(&CardPics::Failed));
    assert!(
        picture_asks(&s.dispatch(Action::CardsShown(vec![b]))).is_empty(),
        "failed stays failed"
    );
}

#[test]
fn a_new_generation_forgets_the_pictures() {
    let mut s = listed();
    let a = s.vm.shortlist.rows[0].seed;
    s.dispatch(Action::CardsShown(vec![a]));
    s.dispatch(Action::PreviewsWanted);
    let old = s.vm.pictures.r#gen;
    let fx = s.dispatch(Action::SetBars(s.vm.draft.bars + 2));
    assert!(picture_asks(&fx).contains(&Command::StopPictures), "{fx:?}");
    assert!(s.vm.pictures.r#gen > old);
    assert!(s.vm.pictures.cards.is_empty());
    // Late answers for the old pictures are dropped.
    s.apply(Event::CardFrames {
        r#gen: old,
        seed: a,
        frames: vec![small(120, 214); 3],
    });
    s.apply(Event::ArenaPreview {
        r#gen: old,
        venue: "original".to_string(),
        mood: None,
        frame: small(180, 320),
    });
    assert!(s.vm.pictures.cards.is_empty());
    assert!(s.vm.pictures.arenas.is_empty());
    // The new fight's previews are asked for again.
    described(&mut s);
    assert_eq!(picture_asks(&s.dispatch(Action::PreviewsWanted)).len(), 1);
}

/// The draft's game or Bar Fight settings changed (as the desk's Mode and Page rows will change them, Task 22), and the
/// state settled.
fn regame(s: &mut AppState, change: impl FnOnce(&mut Draft)) -> Vec<Effect> {
    change(&mut s.vm.draft);
    let mut fx = Vec::new();
    s.settle(&mut fx);
    fx
}

/// The game feeds the fight, and another game is a new match-up of the same pair (Task 20): it is described again
/// (the captions and the card name the game), the drafted captions take the place of edited ones, and the stars and
/// the pictures are forgotten. A Bar Fight's settings feed a Bar Fight only, and flipping back to boxing keeps them.
#[test]
fn game_change_redescribes() {
    let mut s = listed();
    let a = s.vm.shortlist.rows[0].seed;
    s.dispatch(Action::Star(a));
    s.dispatch(Action::CardsShown(vec![a]));
    s.dispatch(Action::SetCaption {
        platform: Platform::Shorts,
        text: "Mine".to_string(),
    });
    let (before, pictures) = (s.generation(), s.vm.pictures.r#gen);
    let fx = regame(&mut s, |d| d.game = Game::BarFight);
    assert_eq!(s.generation(), before + 1);
    assert_cleared(&s, "Bar Fight");
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1);
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_describe).collect();
    assert!(
        matches!(&asked[..], [Command::DescribeFight { r#gen, draft, .. }]
            if *r#gen == s.generation() && draft.game == Game::BarFight),
        "{asked:?}"
    );
    assert!(s.vm.desk.stars.is_empty());
    assert!(picture_asks(&fx).contains(&Command::StopPictures), "{fx:?}");
    assert!(s.vm.pictures.r#gen > pictures && s.vm.pictures.cards.is_empty());
    assert!(!s.vm.draft.captions_edited);
    // The boxing description comes too late and is dropped; the Bar Fight one brings its captions.
    let drafted = CaptionTexts {
        instagram: "Flute vs Trombone BAR FIGHT".to_string(),
        tiktok: "Flute vs Trombone BAR FIGHT".to_string(),
        shorts: "Flute vs Trombone BAR FIGHT".to_string(),
    };
    s.apply(fight_info(before, sample::captions()));
    assert_eq!(s.vm.draft.captions.shorts, "Mine");
    s.apply(fight_info(s.generation(), drafted.clone()));
    assert_eq!(s.vm.draft.captions, drafted);

    // The settings feed the Bar Fight: a new generation of the same match-up, not described again.
    let before = s.generation();
    let fx = regame(&mut s, |d| d.bar.cover = 0.8);
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 1, 0));

    // Back to boxing: described again, and the settings are kept for the next flip, feeding no boxing fight.
    let fx = regame(&mut s, |d| d.game = Game::Boxing);
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 2, 1));
    assert_eq!(s.vm.draft.bar.cover, 0.8);
    let fx = regame(&mut s, |d| d.bar.balls = 1);
    assert_eq!(s.generation(), before + 2);
    assert!(sent(&fx).is_empty(), "{fx:?}");
}

/// A Bar Fight is never 25 bars, where no turn's first hit lands in the K.O. window (`bf_core::turns::fit_bars`): the
/// desk's 25 bars is the 26-bar fight (the tempo slider stays where the owner left it), a typed tempo goes to the
/// nearest bar count a Bar Fight is played at, and a file whose tempo snaps to 25 bars opens at the bar count the game
/// plays it at. Boxing keeps its 25 bars.
#[test]
fn bar_fight_avoids_25_bars() {
    use bf_core::turns::Clock;

    use crate::engine::convert::{draft_of, fight_file};
    use crate::model::draft::{nearest_bars, tempo_of};

    let mut s = ready();
    regame(&mut s, |d| d.game = Game::BarFight);
    s.dispatch(Action::SetBars(26));
    let before = s.generation();
    let fx = s.dispatch(Action::SetBars(25));
    assert_eq!(s.vm.draft.bars, 25);
    assert_eq!(s.generation(), before, "the 26-bar fight still");
    assert!(sent(&fx).is_empty(), "{fx:?}");
    let d = s.vm.draft.clone();
    assert_eq!((d.game_bars(), d.tempo_bpm()), (26, tempo_of(&d, 26)));
    for bars in 24..=44 {
        let ff = fight_file(&Draft { bars, ..d.clone() }).expect("a Bar Fight");
        let clock = Clock::of_tempo(ff.tempo_bpm);
        assert_eq!(clock.bars, if bars == 25 { 26 } else { bars });
        assert!(!clock.ko_turns().is_empty(), "{bars} bars");
    }
    // 24 bars is 94.4 bpm and 26 bars 102.3
    assert_eq!(nearest_bars(&d, (24, 42), 97.0), 24);
    assert_eq!(nearest_bars(&d, (24, 42), 99.0), 26);
    // bf-barfight plays a 25-bar tempo at 24 bars below the 25-bar tempo (98.36 bpm), else at 26
    let mut file = fight_file(&d).expect("a Bar Fight");
    for (tempo, bars) in [(98.0, 24), (98.5, 26)] {
        file.tempo_bpm = tempo;
        assert_eq!(draft_of(&file, &file.to_toml()).bars, bars, "{tempo} bpm");
    }

    let boxing = Draft {
        game: Game::Boxing,
        ..d
    };
    assert_eq!((boxing.game_bars(), nearest_bars(&boxing, (24, 42), 99.0)), (25, 25));
    assert_eq!(Clock::of_tempo(fight_file(&boxing).expect("boxing").tempo_bpm).bars, 25);
    (file.tempo_bpm, file.game, file.bar) = (98.0, Game::Boxing, BarSettings::DEFAULT);
    assert_eq!(draft_of(&file, &file.to_toml()).bars, 25);
    regame(&mut s, |d| d.game = Game::Boxing);
    let before = s.generation();
    s.dispatch(Action::SetBars(26));
    assert_eq!(s.generation(), before + 1, "in boxing 25 and 26 bars are two fights");
}

/// A Stage Dive's match feeds the fight, and another kind of match or another fighter in a place is a new match-up of
/// the same pair (Task 20): described again, with the stars dropped. The squads' counts, a Free For
/// All's places left as they were, the stage and the start feed the fight without describing it again; the lock and
/// the fill do not feed it. Changes made while the draft is boxing feed nothing.
#[test]
fn kind_change_redescribes() {
    use crate::model::draft::{Fill, Kind, Place, Start};

    let place = |name: &str| Place {
        name: Some(name.to_string()),
        locked: false,
    };
    let mut s = listed();
    regame(&mut s, |d| d.game = Game::StageDive);
    let fed = |s: &AppState| s.fight_key().and_then(|k| k.dive).expect("a Stage Dive's settings");
    assert_eq!(fed(&s).kind, "squads");
    let a = s.vm.shortlist.rows.first().map_or(1, |r| r.seed);
    s.dispatch(Action::Star(a));
    assert!(!s.vm.desk.stars.is_empty());

    // another kind (and the places it brings): described again and the stars dropped
    let before = s.generation();
    let fx = regame(&mut s, |d| {
        d.dive.kind = Kind::Pairs;
        d.dive.places = vec![place("CLARINET"), place("TUBA")];
    });
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 1, 1));
    assert!(s.vm.desk.stars.is_empty());
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_describe).collect();
    assert!(
        matches!(&asked[..], [Command::DescribeFight { r#gen, draft, .. }]
            if *r#gen == s.generation() && draft.dive.kind == Kind::Pairs),
        "{asked:?}"
    );
    assert_eq!(fed(&s).sides[1], ["TROMBONE", "TUBA"]);

    // another fighter in a place: described again
    let fx = regame(&mut s, |d| d.dive.places[1] = place("TRUMPET"));
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 2, 1));

    // the stage and the start: a new fight of the same match-up
    let fx = regame(&mut s, |d| d.dive.stage = Some(7));
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 3, 0));
    let fx = regame(&mut s, |d| {
        d.dive.start = Start::Hand(vec![[1, 1], [1, 3], [5, 1], [5, 3]])
    });
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 4, 0));

    // the lock and the fill feed nothing
    let fx = regame(&mut s, |d| {
        d.dive.places[0].locked = true;
        d.dive.fill = Fill::Fairest;
    });
    assert_eq!(s.generation(), before + 4);
    assert!(sent(&fx).is_empty(), "{fx:?}");

    // squads: the counts are the same match-up, the places unused
    let fx = regame(&mut s, |d| d.dive.kind = Kind::Squads);
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 5, 1));
    let fx = regame(&mut s, |d| d.dive.counts = [4, 3]);
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 6, 0));

    // a Free For All: another head count brings in another place
    let fx = regame(&mut s, |d| {
        d.dive.kind = Kind::FreeForAll;
        d.dive.players = 4;
    });
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 7, 1));
    let fx = regame(&mut s, |d| d.dive.players = 3);
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 8, 1));
    assert_eq!(fed(&s).sides.len(), 3);

    // in boxing the match feeds nothing, and is kept for the flip back
    let fx = regame(&mut s, |d| d.game = Game::Boxing);
    assert_eq!((s.generation(), count(&fx, is_describe)), (before + 9, 1));
    assert_eq!(s.fight_key().and_then(|k| k.dive), None);
    let fx = regame(&mut s, |d| d.dive.kind = Kind::Duel);
    assert_eq!(s.generation(), before + 9);
    assert!(sent(&fx).is_empty(), "{fx:?}");
}

/// A swap moves what belongs to a side with its fighter (fix round 1 of Task 20): mixed pairs' partners and their
/// locks, a squad's counts, and squares set by hand, the blocks swapped and mirrored so each side keeps its
/// formation on its new corner; the swapped line-up is described again, and a second swap gives the draft back. A
/// Free For All's places stay, and the pair's squares go with them as they are.
#[test]
fn a_swap_takes_each_sides_stage_dive_parts() {
    use crate::model::draft::{Kind, Place, Start};

    let place = |name: &str, locked: bool| Place {
        name: Some(name.to_string()),
        locked,
    };
    let names = |side: &[&str]| side.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let fed = |s: &AppState| s.fight_key().and_then(|k| k.dive).expect("a Stage Dive's settings");
    let mut s = listed();

    // mixed pairs, FLUTE+CLARINET vs TROMBONE+TUBA, by hand on Auto's 6 by 6
    regame(&mut s, |d| {
        d.game = Game::StageDive;
        d.dive.kind = Kind::Pairs;
        d.dive.places = vec![place("CLARINET", true), place("TUBA", false)];
        d.dive.start = Start::Hand(vec![[0, 1], [1, 2], [5, 1], [4, 3]]);
    });
    let before = s.vm.draft.dive.clone();
    let generation = s.generation();
    let fx = s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.fighters, ["TROMBONE", "FLUTE"]);
    assert_eq!(s.vm.draft.dive.places, [place("TUBA", false), place("CLARINET", true)]);
    assert_eq!(s.vm.draft.dive.start, Start::Hand(vec![[0, 1], [1, 3], [5, 1], [4, 2]]));
    assert_eq!(
        fed(&s).sides,
        [names(&["TROMBONE", "TUBA"]), names(&["FLUTE", "CLARINET"])]
    );
    assert_eq!((s.generation(), count(&fx, is_describe)), (generation + 1, 1));
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.dive, before);

    // a pairs draft with one partner set: the partner goes to the other side
    regame(&mut s, |d| {
        d.dive.places = vec![place("CLARINET", false)];
        d.dive.start = Start::Arrow;
    });
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.dive.places, [Place::default(), place("CLARINET", false)]);
    assert_eq!(s.vm.draft.dive.start, Start::Arrow, "a preset needs nothing");
    s.dispatch(Action::SwapSides);

    // squads 3 v 2 by hand on Auto's 7 by 7: the 3 stay FLUTE's, each formation on its new corner
    regame(&mut s, |d| {
        d.dive.kind = Kind::Squads;
        d.dive.counts = [3, 2];
        d.dive.start = Start::Hand(vec![[0, 0], [0, 2], [1, 4], [6, 1], [5, 3]]);
    });
    assert_eq!(s.vm.draft.fighters, ["FLUTE", "TROMBONE"]);
    let before = s.vm.draft.dive.clone();
    let generation = s.generation();
    let fx = s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.dive.counts, [2, 3]);
    assert_eq!(
        s.vm.draft.dive.start,
        Start::Hand(vec![[0, 1], [1, 3], [6, 0], [6, 2], [5, 4]])
    );
    assert_eq!(fed(&s).sides, [names(&["TROMBONE"; 2]), names(&["FLUTE"; 3])]);
    assert_eq!((s.generation(), count(&fx, is_describe)), (generation + 1, 1));
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.dive, before);

    // a Free For All is not cornered: the places stay, each of the pair keeps its square
    regame(&mut s, |d| {
        d.dive.kind = Kind::FreeForAll;
        d.dive.players = 3;
        d.dive.places = vec![place("TUBA", false)];
        d.dive.start = Start::Dice(vec![[0, 0], [5, 5], [2, 3]]);
    });
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.dive.places, [place("TUBA", false)]);
    assert_eq!(s.vm.draft.dive.start, Start::Dice(vec![[5, 5], [0, 0], [2, 3]]));
    assert_eq!(
        fed(&s).sides,
        [names(&["TROMBONE"]), names(&["FLUTE"]), names(&["TUBA"])]
    );
}

/// A Stage Dive draft that cannot be built yet (places still saying Add after a switch to pairs or a Free For All,
/// a start that does not fit the kind) is described again like any other, and the real description answers in words:
/// the problem holds every request, and the fight it would kick (a balance, a search) refuses in the same words.
/// Nothing on the way panics.
#[test]
fn a_stage_dive_that_cannot_be_built_is_answered_in_words() {
    use crate::model::draft::{Kind, Place, Start};

    let place = |name: &str| Place {
        name: Some(name.to_string()),
        locked: false,
    };
    let mut s = ready();
    let answer = |s: &mut AppState, change: &dyn Fn(&mut Draft)| -> Option<String> {
        let fx = regame(s, change);
        let asked: Vec<Command> = sent(&fx).into_iter().filter(is_describe).collect();
        let [Command::DescribeFight { r#gen, draft, .. }] = &asked[..] else {
            panic!("described again: {fx:?}");
        };
        let event = crate::engine::content::describe(*r#gen, draft);
        let Event::FightInfo { problem, .. } = &event else {
            panic!("{event:?}");
        };
        let problem = problem.clone();
        // what the fight would kick refuses in the same words
        let built = crate::engine::convert::fight_file(draft);
        assert_eq!(built.as_ref().err(), problem.as_ref(), "{problem:?}");
        let fx = s.apply(event);
        let kicked = fx.iter().filter_map(|e| match e {
            Effect::Send(c) => Some(c),
            _ => None,
        });
        let asked = kicked.filter(|c| is_measure(c) || matches!(c, Command::AutoBalance { .. }));
        assert_eq!(asked.count(), usize::from(problem.is_none()), "{problem:?}");
        problem
    };

    let empty = "This Stage Dive has a place with nobody in it yet: pick a fighter where it says Add.";
    let empties = "This Stage Dive has places with nobody in it yet: pick a fighter where it says Add.";
    let problem = answer(&mut s, &|d| d.game = Game::StageDive);
    assert_eq!(problem, None, "squads of the pair");
    let problem = answer(&mut s, &|d| d.dive.kind = Kind::Pairs);
    assert_eq!(problem.as_deref(), Some(empties));
    let problem = answer(&mut s, &|d| d.dive.places = vec![place("CLARINET")]);
    assert_eq!(problem.as_deref(), Some(empty));
    let problem = answer(&mut s, &|d| d.dive.kind = Kind::FreeForAll);
    assert_eq!(problem.as_deref(), Some(empty), "a Free For All of four, one place set");
    let problem = answer(&mut s, &|d| d.dive.places.push(place("TUBA")));
    let line = problem.expect("Line does not fit a Free For All");
    assert!(line.starts_with("This fight cannot be used: "), "{line}");
    let problem = answer(&mut s, &|d| d.dive.start = Start::Hand(vec![[0, 0]]));
    assert!(problem.is_some(), "one square for four");
    let problem = answer(&mut s, &|d| d.dive.start = Start::Ring);
    assert_eq!(problem, None, "a Free For All of four from Ring");

    // the start set right again before the refusal of the old one came back: that refusal is not this draft's,
    // which is described instead
    regame(&mut s, |d| d.dive.kind = Kind::Duel);
    let fx = regame(&mut s, |d| {
        d.dive.kind = Kind::FreeForAll;
        d.dive.start = Start::Line;
    });
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_describe).collect();
    let [Command::DescribeFight { r#gen, draft, .. }] = &asked[..] else {
        panic!("described again: {fx:?}");
    };
    let fx = regame(&mut s, |d| d.dive.start = Start::Ring);
    assert_eq!((s.generation(), count(&fx, is_describe)), (*r#gen + 1, 0));
    let fx = s.apply(crate::engine::content::describe(*r#gen, draft));
    assert_eq!(s.vm.fight_problem, None);
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_describe).collect();
    assert!(
        matches!(&asked[..], [Command::DescribeFight { r#gen, draft, .. }]
            if *r#gen == s.generation() && draft.dive.start == Start::Ring),
        "{asked:?}"
    );
    let fx = s.apply(crate::engine::content::describe(s.generation(), &s.vm.draft.clone()));
    assert_eq!(s.vm.fight_problem, None);
    assert_eq!(count(&fx, |c| matches!(c, Command::AutoBalance { .. })), 1);
}

/// A Stage Dive is never 25 bars, like a Bar Fight (`bf_core::turns::fit_bars`): the desk's 25 bars is the 26-bar
/// fight, every bar count from 24 to 44 makes a file whose clock has a K.O. turn, a typed tempo goes to a bar count a
/// Stage Dive is played at, and a file whose tempo snaps to 25 bars opens at 24 or 26.
#[test]
fn stage_dive_avoids_25_bars() {
    use bf_core::turns::Clock;

    use crate::engine::convert::{draft_of, fight_file};
    use crate::model::draft::{nearest_bars, tempo_of};

    let mut s = ready();
    regame(&mut s, |d| d.game = Game::StageDive);
    s.dispatch(Action::SetBars(26));
    let before = s.generation();
    let fx = s.dispatch(Action::SetBars(25));
    assert_eq!(s.vm.draft.bars, 25);
    assert_eq!(s.generation(), before, "the 26-bar fight still");
    assert!(sent(&fx).is_empty(), "{fx:?}");
    let d = s.vm.draft.clone();
    assert_eq!((d.game_bars(), d.tempo_bpm()), (26, tempo_of(&d, 26)));
    for bars in 24..=44 {
        let ff = fight_file(&Draft { bars, ..d.clone() }).expect("a Stage Dive");
        assert_eq!(ff.game, Game::StageDive);
        let clock = Clock::of_tempo(ff.tempo_bpm);
        assert_eq!(clock.bars, if bars == 25 { 26 } else { bars });
        assert!(!clock.ko_turns().is_empty(), "{bars} bars");
    }
    assert_eq!(nearest_bars(&d, (24, 42), 97.0), 24);
    assert_eq!(nearest_bars(&d, (24, 42), 99.0), 26);
    let mut file = fight_file(&d).expect("a Stage Dive");
    for (tempo, bars) in [(98.0, 24), (98.5, 26)] {
        file.tempo_bpm = tempo;
        assert_eq!(draft_of(&file, &file.to_toml()).bars, bars, "{tempo} bpm");
    }
}

/// The Mode row (design 8.1): flipping the game starts Balance and Find fights over for the game chosen. The handicap
/// goes back to where the pair starts in that game, as when a fighter is picked: even, or in boxing a kit pair's own.
/// One set by hand or balanced for the other game is not kept, so the new game is balanced, never only measured at
/// the old game's handicap; then the search runs, as for a new pair. The same game again changes nothing. (An opened
/// fight file's own fight comes back with its game: `mode_flip_keeps_an_opened_file`.)
#[test]
fn mode_flip_reruns() {
    let mut s = ready();
    // A boxing handicap set by hand: measured and kept in boxing; its search runs.
    s.dispatch(handicap(0, 1.5, true));
    searching(&mut s);
    let before = s.generation();
    let fx = s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(s.vm.draft.game, Game::BarFight);
    assert_eq!(s.generation(), before + 1, "a new fight");
    assert_eq!((s.vm.draft.handicap, s.vm.draft.base.as_deref()), ([1.0, 1.0], None));
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1, "{fx:?}");
    assert_eq!(
        count(&fx, is_describe),
        1,
        "the new game's match-up is described: {fx:?}"
    );
    let work = |fx: &[Effect]| count(fx, is_auto_balance) + count(fx, is_measure) + count(fx, is_start_search);
    assert_eq!(work(&fx), 0, "nothing before the description: {fx:?}");
    // Described: balanced afresh, in the new game.
    let fx = described(&mut s);
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_auto_balance).collect();
    assert!(
        matches!(&asked[..], [Command::AutoBalance { r#gen, draft }]
            if *r#gen == s.generation() && draft.game == Game::BarFight && draft.handicap == [1.0, 1.0]),
        "{fx:?}"
    );
    assert_eq!(count(&fx, is_measure), 0, "{fx:?}");
    // Balanced: Find fights runs for the new game.
    let fx = s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [1.2, 0.9],
        stats: sample::stats(),
    });
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_start_search).collect();
    assert!(
        matches!(&asked[..], [Command::StartSearch { draft, .. }]
            if draft.game == Game::BarFight && draft.handicap == [1.2, 0.9]),
        "{fx:?}"
    );

    // The same game again: nothing.
    let before = s.generation();
    let fx = s.dispatch(Action::SetGame(Game::BarFight));
    assert!(sent(&fx).is_empty(), "{fx:?}");
    assert_eq!(s.generation(), before);

    // Back to boxing: the Bar Fight's balanced handicap is not kept either; boxing is balanced again.
    let fx = s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!((s.vm.draft.game, s.vm.draft.handicap), (Game::Boxing, [1.0, 1.0]));
    assert_eq!((count(&fx, is_describe), work(&fx)), (1, 0), "{fx:?}");
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_measure)), (1, 0), "{fx:?}");

    // A kit pair starts boxing from its kit's handicap (ruling M3-R6), as a new pick does: measured (and balanced if
    // it is not fair), not the one set by hand; a Bar Fight starts even.
    let mut s = real();
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4]);
    s.dispatch(handicap(1, 0.7, true));
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(s.vm.draft.handicap, [1.0, 1.0]);
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4], "the kit's, not the one set by hand");
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_measure)), (0, 1), "{fx:?}");
}

/// Ruling R56 (design 8.1, "Flipping back to Boxing finds the boxing fights again"): flipping the game of a fight file
/// that was opened (an episode reopened) keeps the file aside. The other game is a new match-up of the pair, balanced
/// afresh, never measured at the file's handicap; flipping back with the same fighters brings the file's fight back
/// as it was opened: its base, handicap, seed and captions, its take asked for, and measured at the file's handicap,
/// never balanced away. A new pick, or another draft opened (a request started, a rematch), clears what was kept.
#[test]
fn mode_flip_keeps_an_opened_file() {
    let mut s = ready();
    let captions = CaptionTexts {
        instagram: "The file's own words.".to_string(),
        ..sample::captions()
    };
    let file = Draft {
        handicap: [1.3, 0.8],
        base: Some("format = 2".to_string()),
        seed: Some(20418),
        captions: captions.clone(),
        captions_edited: true,
        ..s.vm.draft.clone()
    };
    s.open_draft(file.clone(), &mut Vec::new());
    searching(&mut s);

    // A Bar Fight of the pair: new, balanced afresh at its even start, its captions drafted.
    s.dispatch(Action::SetGame(Game::BarFight));
    let d = &s.vm.draft;
    assert_eq!((d.handicap, d.base.as_deref(), d.seed), ([1.0, 1.0], None, None));
    assert!(!d.captions_edited);
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_measure)), (1, 0), "{fx:?}");
    assert_ne!(s.vm.draft.captions, captions);

    // Back to boxing: the file's fight, as when it was opened.
    let before = s.generation();
    let fx = s.dispatch(Action::SetGame(Game::Boxing));
    let d = &s.vm.draft;
    assert_eq!(d.game, Game::Boxing);
    assert_eq!(
        (d.handicap, d.base.as_deref(), d.seed),
        ([1.3, 0.8], Some("format = 2"), Some(20418))
    );
    assert_eq!((&d.captions, d.captions_edited), (&captions, true));
    assert_eq!(s.generation(), before + 1, "a new fight");
    assert_eq!(count(&fx, is_describe), 1, "{fx:?}");
    let takes: Vec<Command> = sent(&fx)
        .into_iter()
        .filter(|c| matches!(c, Command::LoadTake { .. }))
        .collect();
    assert!(
        matches!(&takes[..], [Command::LoadTake { draft, .. }] if draft.seed == Some(20418)),
        "the file's take: {fx:?}"
    );
    let work = |fx: &[Effect]| count(fx, is_auto_balance) + count(fx, is_measure) + count(fx, is_start_search);
    assert_eq!(work(&fx), 0, "nothing before the description: {fx:?}");
    // Described: its first work is a measurement at the file's handicap, and its captions stay the file's.
    let fx = described(&mut s);
    let first = sent(&fx)
        .into_iter()
        .find(|c| is_auto_balance(c) || is_measure(c) || is_start_search(c));
    assert!(
        matches!(&first, Some(Command::Measure { r#gen, draft })
            if *r#gen == s.generation() && draft.handicap == [1.3, 0.8] && draft.seed == Some(20418)
                && draft.base.as_deref() == Some("format = 2")),
        "{fx:?}"
    );
    assert_eq!(s.vm.draft.captions, captions);
    // Unfair numbers keep the file's handicap: the search runs at it.
    let fx = measured(&mut s, 0.95, 0.0);
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (0, 1),
        "{fx:?}"
    );
    assert_eq!((s.vm.draft.handicap, s.vm.draft.seed), ([1.3, 0.8], Some(20418)));

    // Flipped again and back: kept and brought back again.
    s.dispatch(Action::SetGame(Game::BarFight));
    s.dispatch(Action::SetGame(Game::Boxing));
    let d = &s.vm.draft;
    assert_eq!(
        (d.handicap, d.base.as_deref(), d.seed),
        ([1.3, 0.8], Some("format = 2"), Some(20418))
    );

    // A new pick while in Bar Fight clears what was kept, even when the pick comes back to the file's pair.
    s.dispatch(Action::SetGame(Game::BarFight));
    s.dispatch(pick(1, "OBOE"));
    s.dispatch(pick(1, "TROMBONE"));
    s.dispatch(Action::SetGame(Game::Boxing));
    let d = &s.vm.draft;
    assert_eq!(d.fighters, ["FLUTE".to_string(), "TROMBONE".to_string()]);
    assert_eq!((d.handicap, d.base.as_deref(), d.seed), ([1.0, 1.0], None, None));
    assert!(!d.captions_edited);
    let fx = described(&mut s);
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_measure)), (1, 0), "{fx:?}");

    // Another draft opened while in Bar Fight (a request started, a rematch) clears it too.
    let mut s = ready();
    s.open_draft(file.clone(), &mut Vec::new());
    s.dispatch(Action::SetGame(Game::BarFight));
    let new_one = Draft {
        base: None,
        seed: None,
        ..s.vm.draft.clone()
    };
    s.open_draft(new_one, &mut Vec::new());
    s.dispatch(Action::SetGame(Game::Boxing));
    let d = &s.vm.draft;
    assert_eq!((d.handicap, d.base.as_deref(), d.seed), ([1.0, 1.0], None, None));

    // The corners changed over in Bar Fight: the file comes back with them changed over, as a swap in boxing leaves
    // it (each side's handicap goes along); its seed was a fight of the other order.
    let mut s = ready();
    s.open_draft(file, &mut Vec::new());
    s.dispatch(Action::SetGame(Game::BarFight));
    s.dispatch(Action::SwapSides);
    s.dispatch(Action::SetGame(Game::Boxing));
    let d = &s.vm.draft;
    assert_eq!(d.fighters, ["TROMBONE".to_string(), "FLUTE".to_string()]);
    assert_eq!(
        (d.handicap, d.base.as_deref(), d.seed),
        ([0.8, 1.3], Some("format = 2"), None)
    );
    assert_eq!((&d.captions, d.captions_edited), (&captions, true));
}

/// Ruling R56 in Stage Dive's Mode too: an opened Stage Dive file is kept aside when the Mode row leaves Stage Dive,
/// and flipping back with its fighters opens it again as it was (its base, seed, captions and match); an opened
/// boxing file flipped to Stage Dive and back comes back the same way.
#[test]
fn mode_flip_keeps_an_opened_stage_dive_file() {
    let mut s = ready();
    let captions = CaptionTexts {
        instagram: "The file's own words.".to_string(),
        ..sample::captions()
    };
    let mut file = Draft {
        game: Game::StageDive,
        base: Some("format = 2".to_string()),
        seed: Some(39),
        captions: captions.clone(),
        captions_edited: true,
        ..s.vm.draft.clone()
    };
    file.dive.kind = crate::model::draft::Kind::Duel;
    s.open_draft(file.clone(), &mut Vec::new());
    s.dispatch(Action::SetGame(Game::Boxing));
    let d = &s.vm.draft;
    assert_eq!((d.game, d.base.as_deref(), d.seed), (Game::Boxing, None, None));
    let fx = s.dispatch(Action::SetGame(Game::StageDive));
    let d = &s.vm.draft;
    assert_eq!(
        (d.game, d.base.as_deref(), d.seed, d.dive.kind),
        (
            Game::StageDive,
            Some("format = 2"),
            Some(39),
            crate::model::draft::Kind::Duel
        )
    );
    assert_eq!((&d.captions, d.captions_edited), (&captions, true));
    assert!(
        sent(&fx)
            .iter()
            .any(|c| matches!(c, Command::LoadTake { draft, .. } if draft.seed == Some(39))),
        "the file's take: {fx:?}"
    );

    // A boxing file flipped to Stage Dive and back.
    let mut s = ready();
    let boxing = Draft {
        handicap: [1.3, 0.8],
        base: Some("format = 2".to_string()),
        seed: Some(20418),
        ..s.vm.draft.clone()
    };
    s.open_draft(boxing, &mut Vec::new());
    s.dispatch(Action::SetGame(Game::StageDive));
    assert_eq!((s.vm.draft.base.as_deref(), s.vm.draft.seed), (None, None));
    s.dispatch(Action::SetGame(Game::Boxing));
    let d = &s.vm.draft;
    assert_eq!(
        (d.game, d.handicap, d.base.as_deref(), d.seed),
        (Game::Boxing, [1.3, 0.8], Some("format = 2"), Some(20418))
    );
}

/// Ruling R56 with three games on the Mode row: an opened file waits through every game passed on the way back to its
/// own, whichever game it is of and whichever order the row is pressed in; a fighter picked on the way forgets it.
#[test]
fn a_mode_flip_through_every_game_keeps_an_opened_file() {
    let games = [Game::Boxing, Game::BarFight, Game::StageDive];
    for own in games {
        let others: Vec<Game> = games.into_iter().filter(|g| *g != own).collect();
        for way in [[others[0], others[1]], [others[1], others[0]]] {
            let mut s = ready();
            let file = Draft {
                game: own,
                handicap: [1.3, 0.8],
                base: Some("format = 2".to_string()),
                seed: Some(20418),
                ..s.vm.draft.clone()
            };
            s.open_draft(file, &mut Vec::new());
            for game in way {
                s.dispatch(Action::SetGame(game));
                let d = &s.vm.draft;
                assert_eq!(
                    (d.game, d.base.as_deref(), d.seed),
                    (game, None, None),
                    "{own:?} by {way:?}"
                );
            }
            s.dispatch(Action::SetGame(own));
            let d = &s.vm.draft;
            assert_eq!(
                (d.game, d.handicap, d.base.as_deref(), d.seed),
                (own, [1.3, 0.8], Some("format = 2"), Some(20418)),
                "{own:?} by {way:?}"
            );
        }
    }

    // a fighter picked in the third game: the file is another match-up's
    let mut s = ready();
    let file = Draft {
        base: Some("format = 2".to_string()),
        seed: Some(20418),
        ..s.vm.draft.clone()
    };
    s.open_draft(file, &mut Vec::new());
    s.dispatch(Action::SetGame(Game::BarFight));
    s.dispatch(Action::SetGame(Game::StageDive));
    s.dispatch(Action::PickFighter {
        side: 0,
        name: "TUBA".to_string(),
    });
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(s.vm.draft.base, None);
}

/// Ruling R47: a kit pair's series handicap was found for boxing, so a Bar Fight never goes back to it (the
/// balance screen shows no series line); in boxing the way back is there again.
#[test]
fn a_bar_fight_has_no_series_handicap() {
    let mut s = real();
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4]);
    assert_eq!(s.vm.series_handicap(), Some([2.0, 0.4]));
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(s.vm.series_handicap(), None);
    s.dispatch(handicap(0, 1.3, true));
    assert_eq!(s.vm.draft.handicap, [1.3, 1.0]);
    let fx = s.dispatch(Action::UseSeriesHandicap);
    assert_eq!(s.vm.draft.handicap, [1.3, 1.0]);
    assert!(sent(&fx).is_empty(), "{fx:?}");
    s.dispatch(Action::SetGame(Game::Boxing));
    assert_eq!(s.vm.series_handicap(), Some([2.0, 0.4]));
    s.dispatch(handicap(0, 1.3, true));
    s.dispatch(Action::UseSeriesHandicap);
    assert_eq!(s.vm.draft.handicap, [2.0, 0.4]);
}

/// Task 20's decision 5: a Bar Fight's music feeds no fight (every shot is the kit's, whoever plays), so for a PIANO
/// pair too another theme or chord loop is the same Bar Fight: its search goes on.
#[test]
fn a_bar_fights_music_feeds_no_fight() {
    let mut s = real();
    s.dispatch(pick(0, "PIANO"));
    s.dispatch(pick(1, "ORGAN"));
    s.dispatch(Action::SetTheme("big_top".to_string()));
    s.dispatch(Action::SetGame(Game::BarFight));
    searching(&mut s);
    let generation = s.generation();
    let fx = s.dispatch(Action::SetTheme("brass_trailer".to_string()));
    assert_eq!(s.generation(), generation, "another theme");
    assert!(sent(&fx).is_empty(), "{fx:?}");
    let fx = s.dispatch(Action::SetChordLoop(1));
    assert_eq!(s.vm.draft.chord_loop, 1);
    assert_eq!(s.generation(), generation, "another loop");
    assert!(sent(&fx).is_empty(), "{fx:?}");
    assert_eq!(s.vm.shortlist.state, SearchState::Searching);
}

/// Task 20's decision 4: a Bar Fight's card is its line-up card, which shows each side's balls, so another Balls a
/// side draws it again (the new card is taken, as the same match-up's); Cover and Mix are not on it.
#[test]
fn a_bar_fights_card_shows_its_balls() {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::BarFight));
    described(&mut s);
    let bar = s.vm.draft.bar;
    let fx = s.dispatch(Action::SetBarSettings {
        bar: BarSettings { balls: 2, ..bar },
        released: true,
    });
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_describe).collect();
    assert!(
        matches!(&asked[..], [Command::DescribeFight { r#gen, draft, .. }]
            if *r#gen == s.generation() && draft.game == Game::BarFight && draft.bar.balls == 2),
        "{fx:?}"
    );
    let card = sample::title_card(s.vm.colors(), [&sample::mask("FLUTE"), &sample::mask("TROMBONE")]);
    let fx = s.apply(Event::FightInfo {
        r#gen: s.generation(),
        pair_rules: Vec::new(),
        captions: sample::captions(),
        title_card: Some(card.clone()),
        problem: None,
        music: None,
    });
    assert!(
        matches!(&played(&fx)[..], [PlayerCmd::Still(f)] if *f == card),
        "{fx:?}"
    );
    let fx = s.dispatch(Action::SetBarSettings {
        bar: BarSettings {
            cover: 0.8,
            ..s.vm.draft.bar
        },
        released: true,
    });
    assert_eq!(count(&fx, is_describe), 0, "{fx:?}");
}

/// In a Bar Fight "Also accept 1 lead change" is another beat sheet, which the engine searches again
/// (`engine::search`): a search that had stopped is searching again. In boxing the filters only choose among the
/// fights found, so a stopped search stays stopped.
#[test]
fn a_bar_fights_lead_rule_searches_again() {
    for game in [Game::BarFight, Game::Boxing] {
        let mut s = ready();
        s.dispatch(Action::SetGame(game));
        searching(&mut s);
        s.dispatch(Action::StopSearch);
        assert_eq!(s.vm.shortlist.state, SearchState::Stopped);
        let fx = s.dispatch(Action::SetFilters(FilterSpec {
            min_lead_changes: 1,
            ..s.vm.filters.clone()
        }));
        assert_eq!(count(&fx, |c| matches!(c, Command::SetFilters { .. })), 1, "{fx:?}");
        let state = match game {
            Game::BarFight => SearchState::Searching,
            Game::Boxing | Game::StageDive => SearchState::Stopped,
        };
        assert_eq!(s.vm.shortlist.state, state, "{game:?}");
        // the search's lists come in as it runs
        s.apply(Event::Shortlist {
            r#gen: s.generation(),
            list: sample_list(),
        });
        assert_eq!(s.vm.shortlist.state, state, "{game:?}");
    }
}

#[test]
fn previews_are_asked_for_once_per_generation() {
    // Not before the fighters are described.
    let mut s = ready();
    assert!(picture_asks(&s.dispatch(Action::PreviewsWanted)).is_empty());
    described(&mut s);
    let asks = picture_asks(&s.dispatch(Action::PreviewsWanted));
    assert!(
        matches!(&asks[..], [Command::ArenaPreviews { r#gen, seed: 1, .. }] if *r#gen == s.vm.pictures.r#gen),
        "no seed yet: seed 1, {asks:?}"
    );
    assert!(picture_asks(&s.dispatch(Action::PreviewsWanted)).is_empty(), "once");
    s.apply(Event::ArenaPreview {
        r#gen: s.vm.pictures.r#gen,
        venue: "original".to_string(),
        mood: None,
        frame: small(180, 320),
    });
    assert_eq!(s.vm.pictures.arenas.len(), 1);

    // With a list, the first fit; with a seed picked, that seed.
    let mut s = listed();
    let fit =
        s.vm.shortlist
            .rows
            .iter()
            .find(|r| r.fits)
            .map(|r| r.seed)
            .expect("a fit");
    let asks = picture_asks(&s.dispatch(Action::PreviewsWanted));
    assert!(
        matches!(&asks[..], [Command::ArenaPreviews { seed, .. }] if *seed == fit),
        "{asks:?}"
    );
    let mut s = listed();
    let picked = s.vm.shortlist.rows[3].seed;
    s.dispatch(Action::SelectSeed(picked));
    let asks = picture_asks(&s.dispatch(Action::PreviewsWanted));
    assert!(
        matches!(&asks[..], [Command::ArenaPreviews { seed, .. }] if *seed == picked),
        "{asks:?}"
    );
}

#[test]
fn a_new_arena_redraws_the_cards_and_keeps_the_previews() {
    let mut s = listed();
    let a = s.vm.shortlist.rows[0].seed;
    s.dispatch(Action::CardsShown(vec![a]));
    s.dispatch(Action::PreviewsWanted);
    let old = s.vm.pictures.r#gen;
    s.apply(Event::ArenaPreview {
        r#gen: old,
        venue: "original".to_string(),
        mood: None,
        frame: small(180, 320),
    });
    let fx = s.dispatch(Action::SetVenue("ice_rink".to_string()));
    assert!(picture_asks(&fx).contains(&Command::StopPictures), "{fx:?}");
    assert!(s.vm.pictures.r#gen > old);
    assert!(s.vm.pictures.cards.is_empty());
    assert_eq!(s.vm.pictures.arenas.len(), 1, "the previews stay");
    // The cards are drawn again in the new arena, and the previews still to come are asked for again.
    let asks = picture_asks(&s.dispatch(Action::CardsShown(vec![a])));
    assert!(
        matches!(&asks[..], [Command::CardFrames { draft, .. }] if draft.venue == "ice_rink"),
        "{asks:?}"
    );
    assert_eq!(picture_asks(&s.dispatch(Action::PreviewsWanted)).len(), 1);
    // A mood that changes nothing asks for nothing.
    let mood = s.vm.draft.venue_mood.clone();
    assert!(picture_asks(&s.dispatch(Action::SetVenueMood(mood))).is_empty());
}

// ---------------------------------------------------------------------------------------------------------------
// The request list (UF1)
// ---------------------------------------------------------------------------------------------------------------

/// A clock for `s` that the test moves, starting at `at` seconds.
pub(super) fn test_clock(s: &mut AppState, at: u64) -> Arc<std::sync::atomic::AtomicU64> {
    let t = Arc::new(std::sync::atomic::AtomicU64::new(at));
    let read = Arc::clone(&t);
    s.set_clock(requests::Clock::new(move || {
        read.load(std::sync::atomic::Ordering::Relaxed)
    }));
    t
}

/// Gives `s` a sample upkeep whose request list answers `answer`, and the handle that changes the answer.
pub(super) fn requests_upkeep(
    s: &mut AppState,
    answer: Option<Result<String, String>>,
) -> Arc<std::sync::Mutex<crate::seam::upkeep::SampleRequests>> {
    let up = SampleUpkeep::showing(s.vm.update.clone());
    let sample = up.requests_sample();
    sample.lock().unwrap().answer = answer;
    s.set_upkeep(Box::new(up));
    sample
}

pub(super) fn moved(t: &std::sync::atomic::AtomicU64, to: u64) {
    t.store(to, std::sync::atomic::Ordering::Relaxed);
}

pub(super) fn saved(fx: &[Effect]) -> Vec<String> {
    fx.iter()
        .filter_map(|e| match e {
            Effect::SaveRequests(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn row_index(s: &AppState, fight: &str) -> usize {
    s.vm.requests.rows.iter().position(|r| r.fight == fight).unwrap()
}

#[test]
fn requests_are_fetched_at_start_and_every_30_minutes() {
    let sample_list = crate::fixtures::requests::SAMPLE;
    let mut s = ready();
    let t = test_clock(&mut s, 1_000);
    let up = requests_upkeep(&mut s, Some(Ok(sample_list.to_string())));
    let fetches = || up.lock().unwrap().fetches;
    assert_eq!(fetches(), 1, "at start");
    assert_eq!(s.vm.requests.fetched, Some(1_000));
    assert_eq!(s.vm.requests.rows.len(), 13);
    assert_eq!(s.vm.requests.rows[0].fight, "French Horn vs Trombone");
    assert_eq!(s.vm.requests.problem, None);
    // The good answer is saved, with the next effects the state gives.
    let fx = s.dispatch(Action::SetCaptionTab(Platform::TikTok));
    assert_eq!(saved(&fx), [sample_list.to_string()]);
    moved(&t, 1_000 + requests::REFRESH_EVERY - 1);
    s.poll_upkeep();
    assert_eq!(fetches(), 1, "not yet");
    moved(&t, 1_000 + requests::REFRESH_EVERY);
    s.poll_upkeep();
    assert_eq!(fetches(), 2, "30 minutes on");
    assert_eq!(s.vm.requests.fetched, Some(2_800));
    assert!(saved(&s.take_later()).is_empty(), "the same list is not saved again");
    // "Refresh" fetches at once.
    moved(&t, 2_900);
    let fx = s.dispatch(Action::RefreshRequests);
    assert_eq!(fetches(), 3);
    assert!(saved(&fx).is_empty());
    assert_eq!(s.vm.requests.fetched, Some(2_900));
    // While a fetch has not been answered, no other is asked for.
    up.lock().unwrap().answer = None;
    moved(&t, 2_950);
    s.dispatch(Action::RefreshRequests);
    s.dispatch(Action::RefreshRequests);
    moved(&t, 2_950 + requests::REFRESH_EVERY);
    s.poll_upkeep();
    assert_eq!(fetches(), 4);
}

#[test]
fn a_list_fetched_before_the_roster_shows_once_it_arrives() {
    let (mut s, _) = AppState::new(settings(), queue(), Vec::new(), 8);
    test_clock(&mut s, 50);
    requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    assert!(s.vm.requests.rows.is_empty(), "the fighters are not known yet");
    assert_eq!(s.vm.requests.fetched, Some(50));
    s.apply(Event::Roster(sample::roster()));
    assert_eq!(s.vm.requests.rows.len(), 13);
    let horn = &s.vm.requests.rows[0];
    assert_eq!(horn.pair, Pair::Fighters(["HORN".to_string(), "TROMBONE".to_string()]));
}

#[test]
fn a_failed_fetch_keeps_the_last_copy_and_says_so_once() {
    let mut s = ready();
    let t = test_clock(&mut s, 1_000);
    let up = requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    s.take_later();
    let rows = s.vm.requests.rows.clone();
    assert!(!rows.is_empty());
    let notices = s.vm.notices.len();
    let offline = "Git could not fetch the request list. Git said \"could not resolve host\".";
    up.lock().unwrap().answer = Some(Err(offline.to_string()));
    moved(&t, 2_800);
    s.poll_upkeep();
    assert_eq!(s.vm.requests.rows, rows, "the last copy stays");
    assert_eq!(
        s.vm.requests.fetched,
        Some(1_000),
        "it is still the copy fetched at the start"
    );
    assert_eq!(s.vm.requests.problem.as_deref(), Some(offline));
    assert_eq!(s.vm.notices.len(), notices + 1);
    assert_eq!(s.vm.notices.last().unwrap().text, offline);
    moved(&t, 4_600);
    s.poll_upkeep();
    assert_eq!(s.vm.notices.len(), notices + 1, "the same words are not said twice");
    // Other words are said.
    let gone = "The request list is not on GitHub yet. It appears after the next spreadsheet update.";
    up.lock().unwrap().answer = Some(Err(gone.to_string()));
    moved(&t, 6_400);
    s.poll_upkeep();
    assert_eq!(s.vm.notices.len(), notices + 2);
    // Text that is not the list is a failure too: nothing is saved, and the rows stay.
    up.lock().unwrap().answer = Some(Ok("<html>Not found</html>".to_string()));
    moved(&t, 8_200);
    s.poll_upkeep();
    assert_eq!(s.vm.requests.rows, rows);
    assert_eq!(
        s.vm.requests.problem.as_deref(),
        Some(crate::model::requests::NOT_THE_LIST)
    );
    assert!(saved(&s.take_later()).is_empty());
    // A good answer clears the problem.
    up.lock().unwrap().answer = Some(Ok(crate::fixtures::requests::SAMPLE.to_string()));
    moved(&t, 10_000);
    s.poll_upkeep();
    assert_eq!(s.vm.requests.problem, None);
    assert_eq!(s.vm.requests.fetched, Some(10_000));
}

#[test]
fn a_failure_is_said_once_by_its_kind_not_gits_words() {
    let mut s = ready();
    let t = test_clock(&mut s, 1_000);
    let up = requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    let notices = s.vm.notices.len();
    let offline = |ms: u32| {
        format!(
            "Git could not fetch the request list. Git said \"fatal: unable to access 'https://github.com/sample/repo/': \
             Failed to connect to github.com port 443 after {ms} ms: Could not connect to server\"."
        )
    };
    let mut at = 1_000;
    let mut fail = |s: &mut AppState, why: String| {
        up.lock().unwrap().answer = Some(Err(why));
        at += requests::REFRESH_EVERY;
        moved(&t, at);
        s.poll_upkeep();
    };
    fail(&mut s, offline(21_045));
    assert_eq!(s.vm.notices.len(), notices + 1);
    fail(&mut s, offline(21_311));
    assert_eq!(
        s.vm.notices.len(),
        notices + 1,
        "the same failure with other figures is not said again"
    );
    assert_eq!(
        s.vm.requests.problem,
        Some(offline(21_311)),
        "the drawer shows git's newest words"
    );
    // Another kind of failure is said.
    fail(&mut s, crate::update::git::NO_REQUEST_FILE.to_string());
    assert_eq!(s.vm.notices.len(), notices + 2);
    fail(&mut s, crate::update::ANOTHER_COPY.to_string());
    assert_eq!(s.vm.notices.len(), notices + 3);
    // And the first kind again, after another, is said again.
    fail(&mut s, offline(20_998));
    assert_eq!(s.vm.notices.len(), notices + 4);
    // A copy of the source that git cannot make has git's words in it too.
    let no_copy = |ms: u32| {
        format!(
            "The app's copy of the source is not there, and git could not make a new one. Git said \"fatal: unable to \
             access 'https://github.com/sample/repo/': Failed to connect to github.com port 443 after {ms} ms\"."
        )
    };
    fail(&mut s, no_copy(21_045));
    assert_eq!(s.vm.notices.len(), notices + 5);
    fail(&mut s, no_copy(21_311));
    assert_eq!(s.vm.notices.len(), notices + 5, "nor is this one");
}

#[test]
fn starting_a_request_fills_the_draft() {
    let mut s = ready();
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    let i = row_index(&s, "Flute vs Tuba");
    let row = s.vm.requests.rows[i].clone();
    let fx = s.dispatch(Action::StartRequest(i));
    assert_eq!(s.vm.draft.fighters, ["FLUTE".to_string(), "TUBA".to_string()]);
    assert_eq!(s.vm.draft.seed, None);
    assert_eq!(s.vm.requests.selected, Some(i));
    let r = &s.vm.draft.request;
    assert_eq!(r.fight.as_deref(), Some("Flute vs Tuba"));
    assert_eq!(r.by, "@sample_tubatime, @sample_windy, @sample_oompah");
    assert_eq!(r.comment, row.example);
    assert_eq!(r.pick, Some(1), "the example comment picks the tuba");
    assert_eq!(r.count, Some(3));
    assert_eq!(count(&fx, is_describe), 1, "the new pair is described");
    // The draft is the one picking the pair makes (start_pair's rules), with the request on it.
    let mut by_hand = ready();
    by_hand.dispatch(pick(1, "TUBA"));
    let mut want = by_hand.vm.draft.clone();
    want.request = s.vm.draft.request.clone();
    assert_eq!(s.vm.draft, want);
    assert_eq!(
        s.request_draft(&["FLUTE".to_string(), "TUBA".to_string()], Game::Boxing)
            .fighters,
        want.fighters
    );
    // With no example, the first ask's words are the comment, and its pick the pick.
    s.vm.requests.rows[i].example.clear();
    s.dispatch(Action::StartRequest(i));
    assert_eq!(s.vm.draft.request.comment, "Tuba flattens the flute this time");
    assert_eq!(s.vm.draft.request.pick, Some(1));
    // A request whose pair is not in the app, or a row that is not there, starts nothing.
    let before = s.vm.draft.clone();
    let missing = row_index(&s, "Marimba vs Vibraphone");
    s.dispatch(Action::StartRequest(missing));
    s.dispatch(Action::StartRequest(999));
    assert_eq!(s.vm.draft, before);
}

/// Noon UTC on 12 December 2026: a video made then answers every ask of the sample list (the newest is of 11
/// December), on any PC's clock.
pub(super) const AFTER_THE_ASKS: u64 = 1_797_076_800;

#[test]
fn made_and_done_follow_the_history() {
    use crate::model::requests::{RequestState, state_of};
    let mut s = ready();
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    let i = row_index(&s, "Flute vs Tuba");
    s.dispatch(Action::StartRequest(i));
    let link = crate::state::queue_run::video_facts(&s.vm);
    assert_eq!(link.request.as_ref().map(|r| r.fight.as_str()), Some("Flute vs Tuba"));
    let row = s.vm.requests.rows[i].clone();
    assert_eq!(state_of(&row, &s.vm.history), RequestState::Open);
    let id =
        s.vm.history
            .record(["FLUTE".to_string(), "TUBA".to_string()], 7, None, AFTER_THE_ASKS);
    s.vm.history.set_video(id, link);
    assert_eq!(state_of(&row, &s.vm.history), RequestState::Made { fight_id: id });
    s.dispatch(Action::SetUploaded { id, uploaded: true });
    assert_eq!(state_of(&row, &s.vm.history), RequestState::Done { fight_id: id });
}

#[test]
fn a_new_corner_lets_the_request_go_and_a_swap_keeps_it() {
    let mut s = ready();
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    s.dispatch(Action::StartRequest(row_index(&s, "Flute vs Tuba")));
    let shown = s.vm.draft.request.clone();
    assert_eq!(shown.fight.as_deref(), Some("Flute vs Tuba"));
    // Swapping sides is still Flute vs Tuba.
    s.dispatch(Action::SwapSides);
    assert_eq!(s.vm.draft.fighters, pair_of("TUBA", "FLUTE"));
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs Tuba"));
    // Another fighter in a corner is another video: the link to the request row goes, the typed fields stay.
    s.dispatch(Action::PickFighter {
        side: 0,
        name: "HORN".to_string(),
    });
    assert_eq!(s.vm.draft.fighters, pair_of("HORN", "FLUTE"));
    assert_eq!(s.vm.draft.request.fight, None);
    assert_eq!(s.vm.draft.request.by, shown.by);
    assert_eq!(s.vm.draft.request.comment, shown.comment);
    assert_eq!(s.vm.draft.request.count, shown.count);
    assert_eq!(crate::state::queue_run::video_facts(&s.vm).request, None);
    // Back to the request's pair does not bring the link back: only starting the request does.
    s.dispatch(Action::PickFighter {
        side: 0,
        name: "TUBA".to_string(),
    });
    assert_eq!(s.vm.draft.request.fight, None);
}

#[test]
fn a_rematch_asked_after_its_video_is_open_again() {
    use crate::model::requests::{RequestState, state_of};
    use chrono::TimeZone as _;
    let noon = |month: u32, day: u32| {
        let t = chrono::Local
            .with_ymd_and_hms(2026, month, day, 12, 0, 0)
            .single()
            .unwrap();
        u64::try_from(t.timestamp()).unwrap()
    };
    let mut s = ready();
    test_clock(&mut s, noon(12, 12));
    requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    // Flute vs Tuba (last asked 8 November) was made and posted on 7 November.
    let flute_tuba = row_index(&s, "Flute vs Tuba");
    s.dispatch(Action::StartRequest(flute_tuba));
    let facts = crate::state::queue_run::video_facts(&s.vm);
    let id = s.vm.history.record(pair_of("FLUTE", "TUBA"), 1, None, noon(11, 7));
    s.vm.history.set_video(id, facts);
    s.dispatch(Action::SetUploaded { id, uploaded: true });
    let row = s.vm.requests.rows[flute_tuba].clone();
    assert_eq!(state_of(&row, &s.vm.history), RequestState::Open);
    assert_eq!(
        requests::filter_of(&row, &s.vm.history),
        requests::RequestFilter::CanMake
    );
    // Every other request that can be made is made today: N offers Flute vs Tuba.
    for i in 0..s.vm.requests.rows.len() {
        if i == flute_tuba || !matches!(s.vm.requests.rows[i].pair, Pair::Fighters(_)) {
            continue;
        }
        s.dispatch(Action::StartRequest(i));
        let facts = crate::state::queue_run::video_facts(&s.vm);
        let fighters = s.vm.draft.fighters.clone();
        let id = s.vm.history.record(fighters, 1, None, noon(12, 12));
        s.vm.history.set_video(id, facts);
    }
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs Tuba"));
    // Made on the day of the newest ask, it answers it.
    let facts = crate::state::queue_run::video_facts(&s.vm);
    let again = s.vm.history.record(pair_of("FLUTE", "TUBA"), 2, None, noon(11, 8));
    s.vm.history.set_video(again, facts);
    assert_eq!(state_of(&row, &s.vm.history), RequestState::Made { fight_id: again });
}

#[test]
fn next_request_skips_made_and_missing_pairs() {
    let mut s = ready();
    test_clock(&mut s, 1_000);
    requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    // The first rows: Horn vs Trombone (made below), Flute vs Horn (done below), Alto Sax vs Horn (open).
    for (n, fight) in ["French Horn vs Trombone", "Flute vs French Horn"]
        .into_iter()
        .enumerate()
    {
        s.dispatch(Action::StartRequest(row_index(&s, fight)));
        let facts = crate::state::queue_run::video_facts(&s.vm);
        let fighters = s.vm.draft.fighters.clone();
        let id = s.vm.history.record(fighters, 1, None, AFTER_THE_ASKS + n as u64);
        s.vm.history.set_video(id, facts);
        if n == 1 {
            s.vm.history.set_uploaded(id, true);
        }
    }
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Alto Sax vs French Horn"));
    assert_eq!(s.vm.requests.selected, Some(row_index(&s, "Alto Sax vs French Horn")));
    // Rows whose pair is not in the app are passed over: with every pair the app has made, nothing starts.
    let open: Vec<usize> = (0..s.vm.requests.rows.len())
        .filter(|&i| matches!(s.vm.requests.rows[i].pair, Pair::Fighters(_)))
        .collect();
    for i in open {
        s.dispatch(Action::StartRequest(i));
        let facts = crate::state::queue_run::video_facts(&s.vm);
        let fighters = s.vm.draft.fighters.clone();
        let id = s.vm.history.record(fighters, 1, None, AFTER_THE_ASKS + 200 + i as u64);
        s.vm.history.set_video(id, facts);
    }
    let before = s.vm.draft.clone();
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft, before);
}

// The health lane (UF24).

/// The pairs `CheckHealth` asked about among `effects`, in order.
pub(super) fn health_checks(effects: &[Effect]) -> Vec<[String; 2]> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::CheckHealth { pair, .. } => Some(pair),
            _ => None,
        })
        .collect()
}

pub(super) fn is_stop_health(c: &Command) -> bool {
    matches!(c, Command::StopHealth)
}

pub(super) fn pair_of(left: &str, right: &str) -> [String; 2] {
    [left.to_string(), right.to_string()]
}

/// The first request of the sample list.
pub(super) fn horn_trombone() -> [String; 2] {
    pair_of("HORN", "TROMBONE")
}

/// The health books saved among `effects`.
pub(super) fn health_saves(effects: &[Effect]) -> Vec<crate::model::health::HealthBook> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::SaveHealth(book) => Some(book.clone()),
            _ => None,
        })
        .collect()
}

/// The list's pairs that are in the app, in its order, each once.
pub(super) fn listed_pairs(s: &AppState) -> Vec<[String; 2]> {
    let mut pairs: Vec<[String; 2]> = Vec::new();
    for row in &s.vm.requests.rows {
        if let Pair::Fighters(p) = &row.pair
            && p[0] != p[1]
            && !pairs.contains(p)
        {
            pairs.push(p.clone());
        }
    }
    pairs
}

/// A health check's answer: the sample figures with this win share and fit rate, at x1.0 / x0.8.
pub(super) fn health_answer(pair: [String; 2], win_share: f64, fit_rate: f64) -> Event {
    Event::Health {
        pair,
        handicap: [1.0, 0.8],
        stats: BalanceStats {
            win_share,
            fit_rate,
            ..sample::stats()
        },
    }
}

/// Answers the check of `first` with `answer`, then every check that follows, until none does; returns the pairs
/// checked, in order.
pub(super) fn answer_all(
    s: &mut AppState,
    first: [String; 2],
    answer: impl Fn([String; 2]) -> Event,
) -> Vec<[String; 2]> {
    let mut checked = vec![first];
    loop {
        let fx = s.apply(answer(checked.last().unwrap().clone()));
        match &health_checks(&fx)[..] {
            [] => return checked,
            [next] => checked.push(next.clone()),
            more => panic!("one check at a time: {more:?}"),
        }
    }
}

/// An app whose request list arrives while it searches (version "1.25.0"): no health check starts until the
/// search is stopped, then the list's first pair is checked. With the handle that changes the list.
pub(super) fn checking() -> (AppState, Arc<std::sync::Mutex<crate::seam::upkeep::SampleRequests>>) {
    checking_with(sample::roster())
}

/// [`checking`] with `roster`.
pub(super) fn checking_with(roster: Roster) -> (AppState, Arc<std::sync::Mutex<crate::seam::upkeep::SampleRequests>>) {
    let mut s = ready_with(roster);
    s.set_health_version("1.25.0");
    test_clock(&mut s, 1_000);
    searching(&mut s);
    let up = requests_upkeep(&mut s, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    assert_eq!(s.vm.requests.rows.len(), 13);
    assert!(health_checks(&s.take_later()).is_empty(), "not while the search runs");
    assert_eq!(s.vm.health.running, None);
    let fx = s.dispatch(Action::StopSearch);
    assert_eq!(health_checks(&fx), [horn_trombone()]);
    assert_eq!(s.vm.health.running, Some(horn_trombone()));
    (s, up)
}

#[test]
fn health_checks_wait_for_quiet() {
    let (mut s, _) = checking();
    assert_eq!((s.vm.health.done, s.vm.health.total), (0, 8));
    // The check is of the draft that starting the request makes.
    let mut quiet = ready();
    test_clock(&mut quiet, 1_000);
    requests_upkeep(&mut quiet, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    let fx = quiet.take_later();
    let draft = sent(&fx).into_iter().find_map(|c| match c {
        Command::CheckHealth { pair, draft } => Some((pair, draft)),
        _ => None,
    });
    assert_eq!(
        draft,
        Some((horn_trombone(), quiet.request_draft(&horn_trombone(), Game::Boxing))),
        "a quiet app checks as soon as the list arrives"
    );
    // One check at a time: nothing more starts while it runs.
    let fx = s.dispatch(Action::SetCaptionTab(Platform::TikTok));
    assert!(health_checks(&fx).is_empty());
    s.poll_upkeep();
    assert!(health_checks(&s.take_later()).is_empty());
    // Its answer is kept and saved, and the next pair in the list's order is checked.
    let fx = s.apply(health_answer(horn_trombone(), 0.72, 0.0));
    let row = s.vm.health.book.get(&horn_trombone(), "1.25.0").cloned().unwrap();
    assert_eq!(
        (row.handicap, row.stats.win_share, row.failed),
        ([1.0, 0.8], 0.72, None)
    );
    assert_eq!(row.checked, 1_000);
    assert_eq!(health_saves(&fx), [s.vm.health.book.clone()]);
    assert_eq!(health_checks(&fx), [pair_of("FLUTE", "HORN")]);
    assert_eq!(s.vm.health.running, Some(pair_of("FLUTE", "HORN")));
    assert_eq!((s.vm.health.done, s.vm.health.total), (1, 8));
    // A check that could not finish is Can't make, with its words.
    let fx = s.apply(Event::HealthFailed {
        pair: pair_of("FLUTE", "HORN"),
        text: "The health check could not finish: the fight broke off.".to_string(),
    });
    let row =
        s.vm.health
            .book
            .get(&pair_of("FLUTE", "HORN"), "1.25.0")
            .cloned()
            .unwrap();
    assert_eq!(
        row.failed.as_deref(),
        Some("The health check could not finish: the fight broke off.")
    );
    assert_eq!(health_saves(&fx).len(), 1);
    assert_eq!(health_checks(&fx).len(), 1, "the next pair");
}

#[test]
fn foreground_work_stops_the_health_check() {
    // A balance.
    let (mut s, _) = checking();
    let fx = s.dispatch(Action::AutoBalance);
    assert_eq!((count(&fx, is_auto_balance), count(&fx, is_stop_health)), (1, 1));
    // A search.
    let (mut s, _) = checking();
    let fx = s.dispatch(Action::SearchOn);
    assert_eq!((count(&fx, is_start_search), count(&fx, is_stop_health)), (1, 1));
    // A render.
    let (mut s, _) = checking();
    let fx = s.apply(Event::Enqueued {
        spec: crate::model::queue::JobSpec {
            title: "Flute vs Trombone".to_string(),
            colors: [[0xde, 0xe8, 0xf6], [0x78, 0xf0, 0xb8]],
            theme: "Big top".to_string(),
            seed: 9120,
            fight_toml: "seed = 9120\n".to_string(),
            out_root: PathBuf::from("Videos"),
            fighters: None,
            facts: None,
            show: None,
            hold: None,
        },
    });
    assert!(s.vm.queue.rendering().is_some());
    assert_eq!(count(&fx, is_stop_health), 1);
    // Playback: the stop goes out with the effects the app's next frame takes.
    let (mut s, _) = checking();
    let playing = TransportView {
        playing: true,
        ..s.vm.transport.clone()
    };
    s.player_view(playing.clone(), None);
    assert_eq!(count(&s.take_later(), is_stop_health), 1);
    // The stop is sent once, and nothing starts while the work goes on, even once the check has stopped.
    s.poll_upkeep();
    let fx = s.dispatch(Action::SetCaptionTab(Platform::TikTok));
    assert_eq!(count(&fx, is_stop_health) + count(&s.take_later(), is_stop_health), 0);
    let fx = s.apply(Event::HealthStopped { pair: horn_trombone() });
    assert!(health_checks(&fx).is_empty());
    assert_eq!(s.vm.health.running, None);
    assert!(s.vm.health.book.rows.is_empty());
    // Once it is quiet again, the stopped pair is checked first.
    s.player_view(
        TransportView {
            playing: false,
            ..playing
        },
        None,
    );
    assert_eq!(health_checks(&s.take_later()), [horn_trombone()]);
}

#[test]
fn a_late_health_answer_is_dropped() {
    // The pair left the list while it was checked.
    let (mut s, up) = checking();
    let mut list: serde_json::Value = serde_json::from_str(crate::fixtures::requests::SAMPLE).unwrap();
    list["requests"].as_array_mut().unwrap().remove(0);
    up.lock().unwrap().answer = Some(Ok(list.to_string()));
    s.dispatch(Action::RefreshRequests);
    assert!(s.vm.requests.rows.iter().all(|r| r.fight != "French Horn vs Trombone"));
    let fx = s.apply(health_answer(horn_trombone(), 0.72, 0.0));
    assert!(s.vm.health.book.rows.is_empty());
    assert!(health_saves(&fx).is_empty());
    assert_eq!(health_checks(&fx), [pair_of("FLUTE", "HORN")], "the lane is free again");
    // The app's version changed while it was checked.
    let (mut s, _) = checking();
    s.set_health_version("1.26.0");
    let fx = s.apply(health_answer(horn_trombone(), 0.72, 0.0));
    assert!(s.vm.health.book.rows.is_empty());
    assert!(health_saves(&fx).is_empty());
    assert_eq!(
        health_checks(&fx),
        [horn_trombone()],
        "checked again for the new version"
    );
    // An answer about another pair than the one being checked changes nothing.
    let fx = s.apply(health_answer(pair_of("FLUTE", "TUBA"), 0.5, 0.06));
    assert!(s.vm.health.book.rows.is_empty());
    assert_eq!(s.vm.health.running, Some(horn_trombone()));
    assert!(health_checks(&fx).is_empty());
    let fx = s.apply(Event::HealthStopped {
        pair: pair_of("FLUTE", "TUBA"),
    });
    assert_eq!(s.vm.health.running, Some(horn_trombone()));
    assert!(health_checks(&fx).is_empty());
}

#[test]
fn each_pair_is_checked_once_per_version() {
    let (mut s, _) = checking();
    let pairs = listed_pairs(&s);
    assert_eq!(pairs.len(), 8);
    let checked = answer_all(&mut s, horn_trombone(), |pair| health_answer(pair, 0.5, 0.06));
    assert_eq!(checked, pairs, "each pair once, in the list's order");
    assert_eq!((s.vm.health.done, s.vm.health.total), (8, 8));
    assert_eq!(s.vm.health.running, None);
    s.poll_upkeep();
    assert!(
        health_checks(&s.take_later()).is_empty(),
        "nothing more for this version"
    );
    // A book an earlier start saved counts as checked.
    let book = s.vm.health.book.clone();
    let mut again = ready();
    again.set_health_version("1.25.0");
    again.set_health_book(book.clone());
    test_clock(&mut again, 5_000);
    requests_upkeep(&mut again, Some(Ok(crate::fixtures::requests::SAMPLE.to_string())));
    assert!(health_checks(&again.take_later()).is_empty());
    assert_eq!((again.vm.health.done, again.vm.health.total), (8, 8));
    // Under the next version each pair is checked again, from the first; a pair keeps one row.
    s.set_health_version("1.26.0");
    s.poll_upkeep();
    assert_eq!(health_checks(&s.take_later()), [horn_trombone()]);
    assert_eq!(s.vm.health.done, 0);
    let fx = s.apply(health_answer(horn_trombone(), 0.5, 0.06));
    assert_eq!(s.vm.health.book.rows.len(), 8);
    assert!(s.vm.health.book.get(&horn_trombone(), "1.26.0").is_some());
    assert_eq!(health_checks(&fx), [pair_of("FLUTE", "HORN")]);
}

#[test]
fn a_checked_request_goes_straight_to_the_search() {
    let (mut s, _) = checking();
    let stats = BalanceStats {
        win_share: 0.47,
        ..sample::stats()
    };
    answer_all(&mut s, horn_trombone(), |pair| Event::Health {
        pair,
        handicap: [1.0, 0.42],
        stats: stats.clone(),
    });
    let i = row_index(&s, "Flute vs Tuba");
    let mut fx = s.dispatch(Action::StartRequest(i));
    assert_eq!(s.vm.draft.handicap, [1.0, 0.42], "the checked handicap");
    assert_eq!(s.vm.balance.stats.as_ref(), Some(&stats), "and its numbers");
    fx.extend(described(&mut s));
    assert_eq!(count(&fx, is_start_search), 1);
    assert_eq!(count(&fx, is_auto_balance) + count(&fx, is_measure), 0);
    assert_eq!(s.vm.shortlist.state, SearchState::Searching);
    // Checked with other bars than the request's draft has now: the handicap is taken, and measured.
    let bars = s.vm.draft.bars;
    let (lo, hi) = s.vm.theme().unwrap().bars;
    s.dispatch(Action::SetBars(if bars < hi { bars + 1 } else { lo }));
    let mut fx = s.dispatch(Action::StartRequest(i));
    assert_eq!(s.vm.draft.handicap, [1.0, 0.42]);
    assert_eq!(s.vm.balance.stats, None);
    fx.extend(described(&mut s));
    assert_eq!((count(&fx, is_measure), count(&fx, is_start_search)), (1, 0));
}

#[test]
fn next_request_skips_cant_make() {
    let (mut s, _) = checking();
    // French Horn vs Trombone fits no test fight; every other pair is fair.
    answer_all(&mut s, horn_trombone(), |pair| {
        let fit = if pair == horn_trombone() { 0.0 } else { 0.06 };
        health_answer(pair, 0.5, fit)
    });
    s.dispatch(Action::NextRequest);
    assert_eq!(s.vm.draft.request.fight.as_deref(), Some("Flute vs French Horn"));
    // It can still be started by hand.
    s.dispatch(Action::StartRequest(row_index(&s, "French Horn vs Trombone")));
    assert_eq!(s.vm.draft.fighters, horn_trombone());
}

/// The checks `CheckHealth` asked for among `effects`: each pair, and the game it is checked in.
pub(super) fn checks_in(effects: &[Effect]) -> Vec<([String; 2], Game)> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::CheckHealth { pair, draft } => Some((pair, draft.game)),
            _ => None,
        })
        .collect()
}

#[test]
fn request_health_is_checked_in_the_desks_game_first() {
    use crate::model::health::Health;
    let (mut s, _) = checking();
    let pairs = listed_pairs(&s);
    // The desk turns to Bar Fight while the first pair's boxing check runs: the count reads in Bar Fight.
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!((s.vm.health.done, s.vm.health.total), (0, 8));
    // The boxing check is kept. Then each request pair is checked in Bar Fight, in the list's order, then in boxing
    // each one not checked in it yet; the count goes up with the Bar Fight checks only. A Bar Fight check finds the
    // left fighter winning 55 %, a boxing one 50 %.
    let share = |game: Game| if game == Game::BarFight { 0.55 } else { 0.5 };
    let mut order = vec![(horn_trombone(), Game::Boxing)];
    let mut counts = Vec::new();
    let mut fx = s.apply(health_answer(horn_trombone(), share(Game::Boxing), 0.06));
    assert!(s.vm.health.book.get(&horn_trombone(), "1.25.0").is_some());
    loop {
        counts.push((s.vm.health.done, s.vm.health.total));
        let next = match &checks_in(&fx)[..] {
            [] => break,
            [next] => next.clone(),
            more => panic!("one check at a time: {more:?}"),
        };
        order.push(next.clone());
        fx = s.apply(health_answer(next.0, share(next.1), 0.06));
    }
    let want: Vec<([String; 2], Game)> = std::iter::once((horn_trombone(), Game::Boxing))
        .chain(pairs.iter().map(|p| (p.clone(), Game::BarFight)))
        .chain(pairs[1..].iter().map(|p| (p.clone(), Game::Boxing)))
        .collect();
    assert_eq!(order, want);
    let done = (0..=8).chain(std::iter::repeat_n(8, 7));
    assert_eq!(counts, done.map(|n| (n, 8)).collect::<Vec<_>>());
    // The drawer, N and Start read each request in the desk's game: its Bar Fight check.
    let row = s.vm.requests.rows[row_index(&s, "Flute vs Tuba")].clone();
    assert_eq!(s.vm.health_of(&row), Health::Fair { left_share: 0.55 });
    assert_eq!(s.vm.health_in(&row, Game::Boxing), Health::Fair { left_share: 0.5 });
    // Back in boxing, the count reads in boxing, and nothing is left to check.
    let fx = s.dispatch(Action::SetGame(Game::Boxing));
    assert!(checks_in(&fx).is_empty(), "{fx:?}");
    assert_eq!((s.vm.health.done, s.vm.health.total), (8, 8));
    assert_eq!(s.vm.health_of(&row), Health::Fair { left_share: 0.5 });
}

#[test]
fn a_health_check_starts_requests_in_its_own_game_only() {
    let (mut s, _) = checking();
    let boxing_stats = BalanceStats {
        win_share: 0.47,
        ..sample::stats()
    };
    answer_all(&mut s, horn_trombone(), |pair| Event::Health {
        pair,
        handicap: [1.0, 0.42],
        stats: boxing_stats.clone(),
    });
    // A successful boxing check is taken for a boxing draft, never for a Bar Fight one.
    let tuba = pair_of("FLUTE", "TUBA");
    let bar = s.request_draft(&tuba, Game::BarFight);
    let checked = Some(([1.0, 0.42], Some(boxing_stats.clone())));
    assert_eq!(s.checked_start(&tuba, &s.request_draft(&tuba, Game::Boxing)), checked);
    assert_eq!(s.checked_start(&tuba, &bar), None);
    assert_eq!(bar.handicap, [1.0, 1.0], "a Bar Fight starts from even");
    // The desk turns to Bar Fight: the first pair's Bar Fight check is fed and kept as a Bar Fight at the default
    // settings.
    let fx = s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(checks_in(&fx), [(horn_trombone(), Game::BarFight)]);
    let bar_stats = BalanceStats {
        win_share: 0.52,
        ..sample::stats()
    };
    s.apply(Event::Health {
        pair: horn_trombone(),
        handicap: [1.0, 0.9],
        stats: bar_stats.clone(),
    });
    let row =
        s.vm.health
            .book
            .get_in(&horn_trombone(), Game::BarFight, "1.25.0")
            .cloned()
            .unwrap();
    assert_eq!(row.fed, "Bar Fight, 3 a side, cover 0.5, mix 0.5, 34 bars");
    assert_eq!(s.vm.health.book.get(&horn_trombone(), "1.25.0").unwrap().fed, "34 bars");
    let horn_bar = s.request_draft(&horn_trombone(), Game::BarFight);
    assert_eq!(
        s.checked_start(&horn_trombone(), &horn_bar),
        Some(([1.0, 0.9], Some(bar_stats.clone())))
    );
    // Started in Bar Fight, a request takes its Bar Fight check: straight to the search.
    let mut fx = s.dispatch(Action::StartRequest(row_index(&s, "French Horn vs Trombone")));
    assert_eq!((s.vm.draft.game, s.vm.draft.handicap), (Game::BarFight, [1.0, 0.9]));
    assert_eq!(s.vm.balance.stats.as_ref(), Some(&bar_stats));
    fx.extend(described(&mut s));
    assert_eq!(
        (count(&fx, is_start_search), count(&fx, is_auto_balance)),
        (1, 0),
        "{fx:?}"
    );
    // A pair checked in boxing only starts from even, and is balanced first.
    let mut fx = s.dispatch(Action::StartRequest(row_index(&s, "Flute vs Tuba")));
    assert_eq!((s.vm.draft.game, s.vm.draft.handicap), (Game::BarFight, [1.0, 1.0]));
    assert_eq!(s.vm.balance.stats, None);
    fx.extend(described(&mut s));
    assert_eq!(
        (count(&fx, is_auto_balance), count(&fx, is_start_search)),
        (1, 0),
        "{fx:?}"
    );
}
